// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/scanner-inl.h, src/parsing/scanner.cc, src/parsing/scanner.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::commands::minimize_command;
use crate::imports::strncmp;
use crate::lib::algorithm::{find_if, find_if_2};
use crate::lib::memory::UniquePtrUtf16CharacterStream;
use crate::lib::optional::optional;
use crate::lib::vector::VectorI32Allocator;
use crate::src::ast::ast_value_factory::{AstRawString, AstValueFactory};
use crate::src::base::bounds::{is_in_range_number_kind, is_in_range_token_value};
use crate::src::base::flags::{FlagsPropertyHandlerFlags, bitand_4};
use crate::src::base::logging::{check_ge, unreachable};
use crate::src::base::strings::hex_value;
use crate::src::base::vector::{ConstVector, static_one_byte_vector};
use crate::src::base::vlq_base64::vlq_base64_decode;
use crate::src::common::message_template::MessageTemplate;
use crate::src::logging::runtime_call_stats::RuntimeCallStats;
use crate::src::numbers::conversions::{
    ConversionFlag, binary_string_to_double, hex_string_to_double, implicit_octal_string_to_double,
    octal_string_to_double, string_to_double_u8,
};
use crate::src::objects::bigint::BigIntBase;
use crate::src::objects::js_regexp::JSRegExp;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::parsing::keywords_gen::PerfectKeywordHash;
use crate::src::parsing::literal_buffer::LiteralBuffer;
use crate::src::parsing::parse_info::UnoptimizedCompileFlags;
use crate::src::parsing::token::TokenValue;
use crate::src::regexp::regexp_flags::Flag;
use crate::src::strings::char_predicates::{
    ascii_alpha_to_lower, is_binary_digit, is_carriage_return, is_decimal_digit, is_hex_digit, is_identifier_part,
    is_identifier_start, is_line_feed, is_non_octal_decimal_digit, is_octal_digit, is_white_space,
    is_white_space_or_line_terminator,
};
use crate::src::strings::unicode::{Utf16, is_line_terminator, is_string_literal_line_terminator};
use crate::src::zone::zone::Zone;
#[cfg(feature = "unittests")]
use crate::lib::algorithm::find_if_u16;
#[cfg(feature = "unittests")]
use crate::test_::unittests::parser::scanner_streams_unittest;

/// ---------------------------------------------------------------------
/// Buffered stream of UTF-16 code units, using an internal UTF-16 buffer.
/// A code unit is a 16 bit value representing either a 16 bit code point
/// or one part of a surrogate pair that make a single 21 bit code point.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Utf16CharacterStream {
    pub vptr: *const rt::Table,
    /// Fields describing the location of the current buffer physically in memory,
    /// and semantically within the source string.
    ///
    ///                  0              buffer_pos   pos()
    ///                  |                        |   |
    ///                  v________________________v___v_____________
    ///                  |                        |        |        |
    ///   Source string: |                        | Buffer |        |
    ///                  |________________________|________|________|
    ///                                           ^   ^    ^
    ///                                           |   |    |
    ///                   Pointers:   buffer_start   |    buffer_end
    ///                                         buffer_cursor
    pub buffer_start: *const u16,
    pub buffer_cursor: *const u16,
    pub buffer_end: *const u16,
    pub buffer_pos: usize,
    pub runtime_call_stats: *mut RuntimeCallStats,
    pub has_parser_error: bool,
}

impl Utf16CharacterStream {
    pub const END_OF_INPUT: u32 = u32::MAX;

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline(always)]
    pub unsafe fn set_parser_error(this: *mut Self) {
        // source_pos() returns one previous position of the cursor.
        // Offset 1 cancels this out and makes it return exactly buffer_end.
        (*this).buffer_cursor = (*this).buffer_end.add(1);
        (*this).has_parser_error = true;
    }

    #[inline(always)]
    pub unsafe fn reset_parser_error_flag(this: *mut Self) { (*this).has_parser_error = false; }

    #[inline(always)]
    pub unsafe fn has_parser_error(this: *const Self) -> bool { (*this).has_parser_error }

    #[inline]
    pub unsafe fn peek(this: *mut Self) -> u32 {
        if (*this).buffer_cursor < (*this).buffer_end {
            *(*this).buffer_cursor as u32
        } else if Self::read_block_checked(this, Self::pos(this)) {
            *(*this).buffer_cursor as u32
        } else {
            Self::END_OF_INPUT
        }
    }

    /// Returns and advances past the next UTF-16 code unit in the input
    /// stream. If there are no more code units it returns END_OF_INPUT.
    #[inline]
    pub unsafe fn advance(this: *mut Self) -> u32 {
        let result = Self::peek(this);
        (*this).buffer_cursor = (*this).buffer_cursor.add(1);
        result
    }

    /// Returns and advances past the next UTF-16 code unit in the input stream
    /// that meets the checks requirement. If there are no more code units it
    /// returns END_OF_INPUT.
    #[inline(always)]
    pub unsafe fn advance_until_skip_white_space_closure(this: *mut Self, mut check: SkipWhiteSpaceClosure) -> u32 {
        loop {
            let next_cursor_pos = find_if_2::<u16, AdvanceUntilClosure<SkipWhiteSpaceClosure>>(
                (*this).buffer_cursor,
                (*this).buffer_end,
                AdvanceUntilClosure::<SkipWhiteSpaceClosure> { check: &raw mut check },
            );
            if next_cursor_pos == (*this).buffer_end {
                (*this).buffer_cursor = (*this).buffer_end;
                if !Self::read_block_checked(this, Self::pos(this)) {
                    (*this).buffer_cursor = (*this).buffer_cursor.add(1);
                    return Self::END_OF_INPUT;
                }
            } else {
                (*this).buffer_cursor = next_cursor_pos.add(1);
                return *next_cursor_pos as u32;
            }
        }
    }

    #[inline(always)]
    pub unsafe fn advance_until<FunctionType: Copy>(this: *mut Self, mut check: FunctionType) -> u32
    where
        FunctionType: Call,
    {
        loop {
            let next_cursor_pos = find_if::<*const u16, AdvanceUntilClosure<FunctionType>, 0>(
                (*this).buffer_cursor,
                (*this).buffer_end,
                AdvanceUntilClosure::<FunctionType> { check: &raw mut check },
            );
            if next_cursor_pos == (*this).buffer_end {
                (*this).buffer_cursor = (*this).buffer_end;
                if !Self::read_block_checked(this, Self::pos(this)) {
                    (*this).buffer_cursor = (*this).buffer_cursor.add(1);
                    return Self::END_OF_INPUT;
                }
            } else {
                (*this).buffer_cursor = next_cursor_pos.add(1);
                return *next_cursor_pos as u32;
            }
        }
    }

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn advance_until_test_body_closure<FunctionType: Copy>(this: *mut Self, mut check: FunctionType) -> u32
    where
        FunctionType: scanner_streams_unittest::Call,
    {
        loop {
            let next_cursor_pos = find_if_u16::<FunctionType>(
                (*this).buffer_cursor,
                (*this).buffer_end,
                AdvanceUntilClosure::<FunctionType> { check: &raw mut check },
            );
            if next_cursor_pos == (*this).buffer_end {
                (*this).buffer_cursor = (*this).buffer_end;
                if !Self::read_block_checked(this, Self::pos(this)) {
                    (*this).buffer_cursor = (*this).buffer_cursor.add(1);
                    return Self::END_OF_INPUT;
                }
            } else {
                (*this).buffer_cursor = next_cursor_pos.add(1);
                return *next_cursor_pos as u32;
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvanceUntilClosure<FunctionType> {
    pub check: *mut FunctionType,
}

impl<FunctionType: Copy> AdvanceUntilClosure<FunctionType> {
    #[inline]
    pub unsafe fn call(this: *const Self, raw_c0_: u16) -> bool
    where
        FunctionType: Call,
    {
        let c0_ = raw_c0_ as u32;
        <FunctionType as Call>::call((*this).check, c0_)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_2(this: *const Self, raw_c0_: u16) -> bool
    where
        FunctionType: scanner_streams_unittest::Call,
    {
        let c0_ = raw_c0_ as u32;
        <FunctionType as scanner_streams_unittest::Call>::call((*this).check, c0_ as i32)
    }
}

impl Utf16CharacterStream {
    /// Like advance_until, but additionally reports each contiguous range of
    /// skipped-over (i.e. {check} returned false) code units via
    /// {on_range}(start, end) before the underlying buffer is refilled and
    /// before returning. The code unit that terminated the scan is not part of
    /// the range. This lets callers bulk-process consumed characters instead of
    /// handling them one by one inside {check}.
    #[inline(always)]
    pub unsafe fn advance_until_range_scan_identifier_or_keyword_inner_closure(
        this: *mut Self,
        mut check: ScannerScanIdentifierOrKeywordInnerClosure,
        on_range: ScannerScanIdentifierOrKeywordInnerClosure_2,
    ) -> u32 {
        loop {
            let range_start = (*this).buffer_cursor;
            let next_cursor_pos = find_if_2::<
                u16,
                AdvanceUntilRangeClosure<
                    ScannerScanIdentifierOrKeywordInnerClosure,
                    ScannerScanIdentifierOrKeywordInnerClosure_2,
                >,
            >(
                (*this).buffer_cursor,
                (*this).buffer_end,
                AdvanceUntilRangeClosure::<
                    ScannerScanIdentifierOrKeywordInnerClosure,
                    ScannerScanIdentifierOrKeywordInnerClosure_2,
                > {
                    check: &raw mut check,
                    _of: std::marker::PhantomData,
                },
            );
            if next_cursor_pos != range_start {
                ScannerScanIdentifierOrKeywordInnerClosure_2::call(&raw const on_range, range_start, next_cursor_pos);
            }
            if next_cursor_pos == (*this).buffer_end {
                (*this).buffer_cursor = (*this).buffer_end;
                if !Self::read_block_checked(this, Self::pos(this)) {
                    (*this).buffer_cursor = (*this).buffer_cursor.add(1);
                    return Self::END_OF_INPUT;
                }
            } else {
                (*this).buffer_cursor = next_cursor_pos.add(1);
                return *next_cursor_pos as u32;
            }
        }
    }

    #[inline(always)]
    pub unsafe fn advance_until_range_scan_string_closure(
        this: *mut Self,
        mut check: ScannerScanStringClosure,
        on_range: ScannerScanStringClosure_2,
    ) -> u32 {
        loop {
            let range_start = (*this).buffer_cursor;
            let next_cursor_pos = find_if::<
                *const u16,
                AdvanceUntilRangeClosure<ScannerScanStringClosure, ScannerScanStringClosure_2>,
                0,
            >(
                (*this).buffer_cursor,
                (*this).buffer_end,
                AdvanceUntilRangeClosure::<ScannerScanStringClosure, ScannerScanStringClosure_2> {
                    check: &raw mut check,
                    _of: std::marker::PhantomData,
                },
            );
            if next_cursor_pos != range_start {
                ScannerScanStringClosure_2::call(&raw const on_range, range_start, next_cursor_pos);
            }
            if next_cursor_pos == (*this).buffer_end {
                (*this).buffer_cursor = (*this).buffer_end;
                if !Self::read_block_checked(this, Self::pos(this)) {
                    (*this).buffer_cursor = (*this).buffer_cursor.add(1);
                    return Self::END_OF_INPUT;
                }
            } else {
                (*this).buffer_cursor = next_cursor_pos.add(1);
                return *next_cursor_pos as u32;
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvanceUntilRangeClosure<FunctionType, RangeCallback> {
    pub check: *mut FunctionType,
    pub _of: std::marker::PhantomData<RangeCallback>,
}

impl<FunctionType: Copy, RangeCallback: Copy> AdvanceUntilRangeClosure<FunctionType, RangeCallback> {
    #[inline]
    pub unsafe fn call(this: *const Self, raw_c0_: u16) -> bool
    where
        FunctionType: Call_2,
    {
        let c0_ = raw_c0_ as u32;
        <FunctionType as Call_2>::call((*this).check, c0_)
    }
}

impl Utf16CharacterStream {
    /// Go back one by one character in the input stream.
    /// This undoes the most recent Advance().
    #[inline]
    pub unsafe fn back(this: *mut Self) {
        // The common case - if the previous character is within
        // buffer_start .. buffer_end will be handles locally.
        // Otherwise, a new block is requested.
        if (*this).buffer_cursor > (*this).buffer_start {
            (*this).buffer_cursor = (*this).buffer_cursor.sub(1);
        } else {
            Self::read_block_checked(this, Self::pos(this).wrapping_sub(1));
        }
    }

    #[inline]
    pub unsafe fn pos(this: *const Self) -> usize {
        (*this).buffer_pos.wrapping_add(rt::ptr_diff((*this).buffer_cursor, (*this).buffer_start) as usize)
    }

    #[inline]
    pub unsafe fn seek(this: *mut Self, pos: usize) {
        if pos >= (*this).buffer_pos
            && pos < (*this).buffer_pos.wrapping_add(rt::ptr_diff((*this).buffer_end, (*this).buffer_start) as usize)
        {
            (*this).buffer_cursor = (*this).buffer_start.add(pos.wrapping_sub((*this).buffer_pos));
        } else {
            Self::read_block_checked(this, pos);
        }
    }

    /// Returns true if the stream could access the V8 heap after construction.
    #[inline]
    pub unsafe fn can_be_cloned_for_parallel_access(this: *const Self) -> bool {
        ((**(this as *const *const Utf16CharacterStreamVtable)).can_be_cloned)(this)
            && !((**(this as *const *const Utf16CharacterStreamVtable)).can_access_heap)(this)
    }

    #[inline]
    pub unsafe fn runtime_call_stats(this: *const Self) -> *mut RuntimeCallStats { (*this).runtime_call_stats }

    #[inline]
    pub unsafe fn set_runtime_call_stats(this: *mut Self, runtime_call_stats: *mut RuntimeCallStats) {
        (*this).runtime_call_stats = runtime_call_stats;
    }

    #[inline]
    pub unsafe fn with_buffer_start(
        buffer_start: *const u16,
        buffer_cursor: *const u16,
        buffer_end: *const u16,
        buffer_pos: usize,
    ) -> Self {
        Self {
            vptr: &raw const UTF16_CHARACTER_STREAM_VTABLE.0.0.slots as *const rt::Table,
            buffer_start,
            buffer_cursor,
            buffer_end,
            buffer_pos,
            runtime_call_stats: std::ptr::null_mut::<RuntimeCallStats>(),
            has_parser_error: false,
        }
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self::with_buffer_start(std::ptr::null::<u16>(), std::ptr::null::<u16>(), std::ptr::null::<u16>(), 0)
    }

    #[inline]
    pub unsafe fn read_block_checked(this: *mut Self, position: usize) -> bool {
        // The callers of this method (Back/Back2/Seek) should handle the easy
        // case (seeking within the current buffer), and we should only get here
        // if we actually require new data.
        // (This is really an efficiency check, not a correctness invariant.)
        let success = !Self::has_parser_error(this)
            && ((**(this as *const *const Utf16CharacterStreamVtable)).read_block)(this, position);
        // Post-conditions: 1, We should always be at the right position.
        //                  2, Cursor should be inside the buffer.
        //                  3, We should have more characters available iff success.
        success
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Utf16CharacterStreamVtable {
    pub destroy: unsafe fn(*mut Utf16CharacterStream),
    pub delete: unsafe fn(*mut Utf16CharacterStream),
    pub can_be_cloned: unsafe fn(*const Utf16CharacterStream) -> bool,
    pub clone: unsafe fn(*const Utf16CharacterStream) -> UniquePtrUtf16CharacterStream,
    pub can_access_heap: unsafe fn(*const Utf16CharacterStream) -> bool,
    pub read_block: unsafe fn(*mut Utf16CharacterStream, usize) -> bool,
}

pub static UTF16_CHARACTER_STREAM_VTABLE: rt::Const<(rt::VTable<Utf16CharacterStreamVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Utf16CharacterStreamVtable {
            destroy: Utf16CharacterStream::destroy,
            delete: |p0| unsafe {
                Utf16CharacterStream::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            can_be_cloned: |p0| rt::pure_virtual(),
            clone: |p0| rt::pure_virtual(),
            can_access_heap: |p0| rt::pure_virtual(),
            read_block: |p0, p1| rt::pure_virtual(),
        },
    },));

impl<FunctionType: Copy> minimize_command::Call<u16, bool, 0, (), 0> for AdvanceUntilClosure<FunctionType>
where
    FunctionType: Call,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, raw_c0_: u16) -> bool { AdvanceUntilClosure::<FunctionType>::call(this, raw_c0_) }
}

pub trait AdvanceUntilRange<FunctionType, RangeCallback>: Sized {
    unsafe fn advance_until_range(this: *mut Utf16CharacterStream, check: FunctionType, on_range: RangeCallback)
    -> u32;
}

impl AdvanceUntilRange<ScannerScanIdentifierOrKeywordInnerClosure, ScannerScanIdentifierOrKeywordInnerClosure_2>
    for Utf16CharacterStream
{
    #[inline(always)]
    unsafe fn advance_until_range(
        this: *mut Self,
        check: ScannerScanIdentifierOrKeywordInnerClosure,
        on_range: ScannerScanIdentifierOrKeywordInnerClosure_2,
    ) -> u32 {
        Utf16CharacterStream::advance_until_range_scan_identifier_or_keyword_inner_closure(this, check, on_range)
    }
}

impl AdvanceUntilRange<ScannerScanStringClosure, ScannerScanStringClosure_2> for Utf16CharacterStream {
    #[inline(always)]
    unsafe fn advance_until_range(
        this: *mut Self,
        check: ScannerScanStringClosure,
        on_range: ScannerScanStringClosure_2,
    ) -> u32 {
        Utf16CharacterStream::advance_until_range_scan_string_closure(this, check, on_range)
    }
}

impl<FunctionType: Copy, RangeCallback: Copy> minimize_command::Call<u16, bool, 0, (), 0>
    for AdvanceUntilRangeClosure<FunctionType, RangeCallback>
where
    FunctionType: Call_2,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, raw_c0_: u16) -> bool {
        AdvanceUntilRangeClosure::<FunctionType, RangeCallback>::call(this, raw_c0_)
    }
}

// ----------------------------------------------------------------------------
// JavaScript Scanner.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scanner {
    pub flags: UnoptimizedCompileFlags,
    /// desc for current token (as returned by Next())
    pub current: *mut TokenDesc,
    /// desc for next token (one token look-ahead)
    pub next: *mut TokenDesc,
    /// desc for the token after next (after peek())
    pub next_next: *mut TokenDesc,
    /// desc for the token after next of next (after
    /// peek_ahead())
    pub next_next_next: *mut TokenDesc,
    /// Input stream. Must be initialized to an Utf16CharacterStream.
    pub source: *mut Utf16CharacterStream,
    /// One Unicode character look-ahead; c0 < 0 at the end of the input.
    pub c0: u32,
    pub token_storage: [TokenDesc; 4],
    /// Whether this scanner encountered an HTML comment.
    pub found_html_comment: bool,
    pub debug_magic_comment_locations: DebugMagicCommentLocations,
    pub saw_source_mapping_url_magic_comment_at_sign: bool,
    pub saw_magic_comment_compile_hints_all: bool,
    pub saw_non_comment: bool,
    pub per_function_compile_hint_positions: VectorI32Allocator,
    pub per_function_compile_hint_positions_idx: usize,
    /// Last-seen positions of potentially problematic tokens.
    pub octal_pos: ScannerLocation,
    pub octal_message: MessageTemplate,
    pub scanner_error: MessageTemplate,
    pub scanner_error_location: ScannerLocation,
}

impl Scanner {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorI32Allocator::destroy(&raw mut (*this).per_function_compile_hint_positions);
        rt::destroy_array(&raw mut (*this).token_storage as *mut TokenDesc, rt::len(&raw const (*this).token_storage));
    }
}

impl Destroy<(), (), (), 0, 0, 0> for Scanner {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Scanner::destroy(this) }
}

/// Scoped helper for a re-settable bookmark.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BookmarkScope {
    pub scanner: *mut Scanner,
    pub bookmark: usize,
    pub had_parser_error: bool,
}

impl BookmarkScope {
    #[inline]
    pub unsafe fn new(scanner: *mut Scanner) -> Self {
        Self { scanner, bookmark: *NO_BOOKMARK.p(), had_parser_error: Scanner::has_parser_error(scanner) }
    }
}

/// Representation of an interval of source positions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerLocation {
    pub beg_pos: i32,
    pub end_pos: i32,
}

impl ScannerLocation {
    #[inline]
    pub unsafe fn with_b(b: i32, e: i32) -> Self { Self { beg_pos: b, end_pos: e } }

    #[inline]
    pub unsafe fn new() -> Self { Self { beg_pos: 0, end_pos: 0 } }

    #[inline]
    pub unsafe fn length(self) -> i32 { self.end_pos.wrapping_sub(self.beg_pos) }

    #[inline]
    pub unsafe fn is_valid(self) -> bool { self.beg_pos >= 0 && self.beg_pos <= self.end_pos }

    #[inline]
    pub unsafe fn invalid() -> Self { Self::with_b(-1, -1) }
}

/// Source locations of the values of the debug magic comments. A location is
/// invalid if there was no such comment, or if the last one was malformed; it
/// is empty if the last one had an empty value. In both cases there is no
/// value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugMagicCommentLocations {
    pub source_url: ScannerLocation,
    pub source_mapping_url: ScannerLocation,
    pub debug_id: ScannerLocation,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NumberKind {
    IMPLICIT_OCTAL,
    BINARY,
    OCTAL,
    HEX,
    DECIMAL,
    DECIMAL_WITH_LEADING_ZERO,
}

/// The current and look-ahead tokens.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TokenDesc {
    pub location: ScannerLocation,
    pub literal_chars: LiteralBuffer,
    pub raw_literal_chars: LiteralBuffer,
    pub token: TokenValue,
    pub invalid_template_escape_message: MessageTemplate,
    pub invalid_template_escape_location: ScannerLocation,
    pub number_kind: NumberKind,
    pub smi_value: u32,
    pub after_line_terminator: bool,
}

impl rt::Destroy for TokenDesc {
    #[inline(always)]
    unsafe fn destroy(this: *mut TokenDesc) { TokenDesc::destroy(this) }
}

impl Scanner {
    /// Sets the Scanner into an error state to stop further scanning and terminate
    /// the parsing by only returning Illegal tokens after that.
    #[inline(always)]
    pub unsafe fn set_parser_error(this: *mut Self) {
        if !Self::has_parser_error(this) {
            (*this).c0 = Self::END_OF_INPUT;
            Utf16CharacterStream::set_parser_error((*this).source);
            for desc in rt::each_in(&raw mut (*this).token_storage) {
                if !matches!((*desc).token, TokenValue::Uninitialized) {
                    (*desc).token = TokenValue::Illegal;
                }
            }
        }
    }

    #[inline(always)]
    pub unsafe fn reset_parser_error_flag(this: *mut Self) {
        Utf16CharacterStream::reset_parser_error_flag((*this).source);
    }

    #[inline(always)]
    pub unsafe fn has_parser_error(this: *const Self) -> bool { Utf16CharacterStream::has_parser_error((*this).source) }

    /// -1 is outside of the range of any real source code.
    pub const END_OF_INPUT: u32 = Utf16CharacterStream::END_OF_INPUT;

    pub const INVALID_SEQUENCE: u32 = u32::MAX;

    #[inline]
    pub unsafe fn invalid() -> u32 { Self::INVALID_SEQUENCE }

    /// Checks the character after peek(); declines if lookahead is buffered.
    #[inline]
    pub unsafe fn has_immediate_comma_or_right_bracket(this: *const Self) -> bool {
        matches!((*Self::next_next(this)).token, TokenValue::Uninitialized)
            && ((*this).c0 == b',' as u32 || (*this).c0 == b']' as u32)
    }

    /// Returns the current token again.
    #[inline]
    pub unsafe fn current_token(this: *const Self) -> TokenValue { (*Self::current(this)).token }

    /// Returns the location information for the current token
    /// (the token last returned by Next()).
    #[inline]
    pub unsafe fn location(this: *const Self) -> *const ScannerLocation { &raw const (*Self::current(this)).location }

    /// This error is specifically an invalid hex or unicode escape sequence.
    #[inline]
    pub unsafe fn has_error(this: *const Self) -> bool { !matches!((*this).scanner_error, MessageTemplate::None) }

    #[inline]
    pub unsafe fn error(this: *const Self) -> MessageTemplate { (*this).scanner_error }

    #[inline]
    pub unsafe fn error_location(this: *const Self) -> *const ScannerLocation {
        &raw const (*this).scanner_error_location
    }

    #[inline]
    pub unsafe fn has_invalid_template_escape(this: *const Self) -> bool {
        !matches!((*Self::current(this)).invalid_template_escape_message, MessageTemplate::None)
    }

    #[inline]
    pub unsafe fn invalid_template_escape_message(this: *const Self) -> MessageTemplate {
        (*Self::current(this)).invalid_template_escape_message
    }

    #[inline]
    pub unsafe fn clear_invalid_template_escape_message(this: *mut Self) {
        (*(*this).current).invalid_template_escape_message = MessageTemplate::None;
    }

    #[inline]
    pub unsafe fn invalid_template_escape_location(this: *const Self) -> ScannerLocation {
        (*Self::current(this)).invalid_template_escape_location
    }

    // Similar functions for the upcoming token.

    /// One token look-ahead (past the token returned by Next()).
    #[inline]
    pub unsafe fn peek(this: *const Self) -> TokenValue { (*Self::next_const(this)).token }

    #[inline]
    pub unsafe fn peek_location(this: *const Self) -> *const ScannerLocation {
        &raw const (*Self::next_const(this)).location
    }

    #[inline]
    pub unsafe fn literal_contains_escapes(this: *const Self) -> bool {
        Self::literal_contains_escapes_with_token(Self::current(this))
    }

    #[inline]
    pub unsafe fn next_literal_contains_escapes(this: *const Self) -> bool {
        Self::literal_contains_escapes_with_token(Self::next_const(this))
    }

    #[inline]
    pub unsafe fn bigint_literal(this: *const Self) -> ConstVector<u8> { Self::literal_one_byte_string(this) }

    #[inline]
    pub unsafe fn next_literal_exactly_equals(this: *mut Self, s: *const [i8; 11]) -> bool {
        // The length of the token is used to make sure the literal equals without
        // taking escape sequences (e.g., "use \x73trict") or line continuations
        // (e.g., "use \(newline) strict") into account.
        if !Self::is_next_literal_one_byte(this) {
            return false;
        }
        if (*Self::peek_location(this)).length() as usize != 11 + 1 {
            return false;
        }
        let next = Self::next_literal_one_byte_string(this);
        let chars = next.begin() as *const i8;
        next.length() as usize == 11 - 1 && strncmp(s as *const i8, chars, 11 - 1) == 0
    }

    #[inline]
    pub unsafe fn current_literal_equals(this: *mut Self, s: *const [i8; 10]) -> bool {
        if !Self::is_literal_one_byte(this) {
            return false;
        }
        let current = Self::literal_one_byte_string(this);
        let chars = current.begin() as *const i8;
        current.length() as usize == 10 - 1 && strncmp(s as *const i8, chars, 10 - 1) == 0
    }

    /// Returns the location of the last seen octal literal.
    #[inline]
    pub unsafe fn octal_position(this: *const Self) -> ScannerLocation { (*this).octal_pos }

    #[inline]
    pub unsafe fn clear_octal_position(this: *mut Self) {
        (*this).octal_pos = ScannerLocation::invalid();
        (*this).octal_message = MessageTemplate::None;
    }

    #[inline]
    pub unsafe fn octal_message(this: *const Self) -> MessageTemplate { (*this).octal_message }

    /// Returns the value of the last smi that was scanned.
    #[inline]
    pub unsafe fn smi_value(this: *const Self) -> u32 { (*Self::current(this)).smi_value }

    /// Returns true if there was a line terminator before the peek'ed token,
    /// possibly inside a multi-line comment.
    #[inline]
    pub unsafe fn has_line_terminator_before_next(this: *const Self) -> bool {
        (*Self::next_const(this)).after_line_terminator
    }

    #[inline]
    pub unsafe fn has_line_terminator_after_next(this: *mut Self) -> bool {
        Self::peek_ahead(this);
        (*Self::next_next(this)).after_line_terminator
    }

    #[inline]
    pub unsafe fn has_line_terminator_after_next_next(this: *mut Self) -> bool {
        Self::peek_ahead_ahead(this);
        (*Self::next_next_next(this)).after_line_terminator
    }

    /// Scans the input as a template literal
    #[inline]
    pub unsafe fn scan_template_continuation(this: *mut Self) -> TokenValue { Self::scan_template_span(this) }
}

impl DebugMagicCommentLocations {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            source_url: ScannerLocation::invalid(),
            source_mapping_url: ScannerLocation::invalid(),
            debug_id: ScannerLocation::invalid(),
        }
    }
}

impl Scanner {
    #[inline]
    pub unsafe fn debug_magic_comment_locations(this: *const Self) -> *const DebugMagicCommentLocations {
        &raw const (*this).debug_magic_comment_locations
    }

    #[inline]
    pub unsafe fn saw_source_mapping_url_magic_comment_at_sign(this: *const Self) -> bool {
        (*this).saw_source_mapping_url_magic_comment_at_sign
    }

    #[inline]
    pub unsafe fn saw_magic_comment_compile_hints_all(this: *const Self) -> bool {
        (*this).saw_magic_comment_compile_hints_all
    }

    #[inline]
    pub unsafe fn found_html_comment(this: *const Self) -> bool { (*this).found_html_comment }

    #[inline]
    pub unsafe fn stream(this: *const Self) -> *const Utf16CharacterStream { (*this).source }
}

impl TokenDesc {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            location: ScannerLocation::with_b(0, 0),
            literal_chars: LiteralBuffer::new(),
            raw_literal_chars: LiteralBuffer::new(),
            token: TokenValue::Uninitialized,
            invalid_template_escape_message: MessageTemplate::None,
            invalid_template_escape_location: ScannerLocation::new(),
            number_kind: NumberKind::IMPLICIT_OCTAL,
            smi_value: 0,
            after_line_terminator: false,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LiteralBuffer::destroy(&raw mut (*this).raw_literal_chars);
        LiteralBuffer::destroy(&raw mut (*this).literal_chars);
    }
}

impl Scanner {
    #[inline]
    pub unsafe fn is_valid_bigint_kind(this: *mut Self, kind: NumberKind) -> bool {
        is_in_range_number_kind(kind, NumberKind::BINARY, NumberKind::DECIMAL)
    }

    #[inline]
    pub unsafe fn is_decimal_number_kind(this: *mut Self, kind: NumberKind) -> bool {
        is_in_range_number_kind(kind, NumberKind::DECIMAL, NumberKind::DECIMAL_WITH_LEADING_ZERO)
    }

    pub const CHARACTER_LOOKAHEAD_BUFFER_SIZE: i32 = 1;

    pub const MAX_ASCII: i32 = 127;

    /// Call this after setting source to the input.
    #[inline]
    pub unsafe fn init(this: *mut Self) {
        // Set c0 (one character ahead)
        const { assert!(Self::CHARACTER_LOOKAHEAD_BUFFER_SIZE == 1) };
        Self::advance_no_capture_raw(this);
        (*this).current = &raw mut (*this).token_storage[0];
        (*this).next = &raw mut (*this).token_storage[1];
        (*this).next_next = &raw mut (*this).token_storage[2];
        (*this).next_next_next = &raw mut (*this).token_storage[3];
        (*this).found_html_comment = false;
        (*this).scanner_error = MessageTemplate::None;
    }

    #[inline]
    pub unsafe fn report_scanner_error(this: *mut Self, location: *const ScannerLocation, error: MessageTemplate) {
        if Self::has_error(this) {
            return;
        }
        (*this).scanner_error = error;
        (*this).scanner_error_location = *location;
    }

    #[inline]
    pub unsafe fn report_scanner_error_i32(this: *mut Self, pos: i32, error: MessageTemplate) {
        if Self::has_error(this) {
            return;
        }
        (*this).scanner_error = error;
        (*this).scanner_error_location = ScannerLocation::with_b(pos, pos.wrapping_add(1));
    }

    #[inline(always)]
    pub unsafe fn add_literal_char(this: *mut Self, c: u32) {
        LiteralBuffer::add_char_u32(&raw mut (*Self::next(this)).literal_chars, c);
    }

    #[inline(always)]
    pub unsafe fn add_literal_char_i8(this: *mut Self, c: i8) {
        LiteralBuffer::add_char(&raw mut (*Self::next(this)).literal_chars, c);
    }

    #[inline(always)]
    pub unsafe fn add_raw_literal_char(this: *mut Self, c: u32) {
        LiteralBuffer::add_char_u32(&raw mut (*Self::next(this)).raw_literal_chars, c);
    }

    #[inline(always)]
    pub unsafe fn add_literal_char_advance(this: *mut Self) {
        Self::add_literal_char(this, (*this).c0);
        Self::advance_no_capture_raw(this);
    }

    /// Low-level scanning support.
    #[inline]
    pub unsafe fn advance_no_capture_raw(this: *mut Self) {
        (*this).c0 = Utf16CharacterStream::advance((*this).source);
    }

    #[inline]
    pub unsafe fn advance_capture_raw(this: *mut Self) {
        Self::add_raw_literal_char(this, (*this).c0);
        (*this).c0 = Utf16CharacterStream::advance((*this).source);
    }

    #[inline(always)]
    pub unsafe fn advance_until_skip_white_space_closure(this: *mut Self, check: SkipWhiteSpaceClosure) {
        (*this).c0 = Utf16CharacterStream::advance_until_skip_white_space_closure((*this).source, check);
    }

    #[inline(always)]
    pub unsafe fn advance_until<FunctionType: Copy>(this: *mut Self, check: FunctionType)
    where
        FunctionType: Call,
    {
        (*this).c0 = Utf16CharacterStream::advance_until::<FunctionType>((*this).source, check);
    }

    #[inline(always)]
    pub unsafe fn advance_until_range<FunctionType: Copy, RangeCallback: Copy>(
        this: *mut Self,
        check: FunctionType,
        on_range: RangeCallback,
    ) where
        Utf16CharacterStream: AdvanceUntilRange<FunctionType, RangeCallback>,
    {
        (*this).c0 = <Utf16CharacterStream as AdvanceUntilRange<FunctionType, RangeCallback>>::advance_until_range(
            (*this).source,
            check,
            on_range,
        );
    }

    pub unsafe fn scan_hex_number<const N: i32, const CAPTURE_RAW: bool>(this: *mut Self, expected_length: i32) -> u32
    where
        Self: Advance<CAPTURE_RAW>,
    {
        let begin = Self::source_pos(this).wrapping_sub(2);
        let mut x: u32 = 0;
        for _ in 0..expected_length {
            let d = hex_value((*this).c0);
            if d < 0 {
                Self::report_scanner_error(
                    this,
                    &ScannerLocation::with_b(begin, begin.wrapping_add(expected_length).wrapping_add(2)),
                    MessageTemplate::message_template(N),
                );
                return Self::invalid();
            }
            x = x.wrapping_mul(16).wrapping_add(d as u32);
            <Self as Advance<CAPTURE_RAW>>::advance(this);
        }
        x
    }

    /// Scan a number of any length but not bigger than max_value. For example, the
    /// number can be 000000001, so it's very long in characters but its value is
    /// small.
    pub unsafe fn scan_unlimited_length_hex_number<const CAPTURE_RAW: bool>(
        this: *mut Self,
        max_value: u32,
        beg_pos: i32,
    ) -> u32
    where
        Self: Advance<CAPTURE_RAW>,
    {
        let mut x: u32 = 0;
        let mut d = hex_value((*this).c0);
        if d < 0 {
            return Self::invalid();
        }
        while d >= 0 {
            x = x.wrapping_mul(16).wrapping_add(d as u32);
            if x > max_value {
                Self::report_scanner_error(
                    this,
                    &ScannerLocation::with_b(beg_pos, Self::source_pos(this).wrapping_add(1)),
                    MessageTemplate::UndefinedUnicodeCodePoint,
                );
                return Self::invalid();
            }
            <Self as Advance<CAPTURE_RAW>>::advance(this);
            d = hex_value((*this).c0);
        }
        x
    }

    /// Scans octal escape sequence. Also accepts "\0" decimal escape sequence.
    pub unsafe fn scan_octal_escape<const CAPTURE_RAW: bool, const N: i32>(this: *mut Self, c: u32, length: i32) -> u32
    where
        Self: Advance<CAPTURE_RAW>,
    {
        let mut x = c.wrapping_sub(b'0' as u32);
        let mut i: i32 = 0;
        while i < length {
            let d = (*this).c0.wrapping_sub(b'0' as u32) as i32;
            if d < 0 || d > 7 {
                break;
            }
            let nx = (x as i32).wrapping_mul(8).wrapping_add(d);
            if nx >= 256 {
                break;
            }
            x = nx as u32;
            <Self as Advance<CAPTURE_RAW>>::advance(this);
            i += 1;
        }
        // Anything except '\0' is an octal escape sequence, illegal in strict mode.
        // Remember the position of octal escape sequences so that an error
        // can be reported later (in strict mode).
        // We don't report the error immediately, because the octal escape can
        // occur before the "use strict" directive.
        if c != b'0' as u32 || i > 0 || is_non_octal_decimal_digit((*this).c0) {
            (*this).octal_pos = ScannerLocation::with_b(
                Self::source_pos(this).wrapping_sub(i).wrapping_sub(1),
                Self::source_pos(this).wrapping_sub(1),
            );
            (*this).octal_message = MessageTemplate::message_template(N);
        }
        x
    }

    /// Helper for the above functions.
    pub unsafe fn scan_unicode_escape<const CAPTURE_RAW: bool>(this: *mut Self) -> u32
    where
        Self: Advance<CAPTURE_RAW>,
    {
        // Accept both \uxxxx and \u{xxxxxx}. In the latter case, the number of
        // hex digits between { } is arbitrary. \ and u have already been read.
        if (*this).c0 == b'{' as u32 {
            let begin = Self::source_pos(this).wrapping_sub(2);
            <Self as Advance<CAPTURE_RAW>>::advance(this);
            let cp = Self::scan_unlimited_length_hex_number::<CAPTURE_RAW>(this, String::MAX_CODE_POINT, begin);
            if cp == Self::INVALID_SEQUENCE || (*this).c0 != b'}' as u32 {
                Self::report_scanner_error_i32(
                    this,
                    Self::source_pos(this),
                    MessageTemplate::InvalidUnicodeEscapeSequence,
                );
                return Self::invalid();
            }
            <Self as Advance<CAPTURE_RAW>>::advance(this);
            return cp;
        }
        Self::scan_hex_number::<{ MessageTemplate::InvalidUnicodeEscapeSequence as i32 }, CAPTURE_RAW>(this, 4)
    }

    #[inline]
    pub unsafe fn combine_surrogate_pair(this: *mut Self) -> bool {
        if Utf16::is_lead_surrogate((*this).c0 as i32) {
            let c1 = Utf16CharacterStream::advance((*this).source);
            if Utf16::is_trail_surrogate(c1 as i32) {
                (*this).c0 = Utf16::combine_surrogate_pair((*this).c0, c1) as u32;
                return true;
            }
            Utf16CharacterStream::back((*this).source);
        }
        false
    }

    #[inline]
    pub unsafe fn push_back(this: *mut Self, ch: u32) {
        Utf16CharacterStream::back((*this).source);
        (*this).c0 = ch;
    }

    #[inline]
    pub unsafe fn peek_2(this: *const Self) -> u32 { Utf16CharacterStream::peek((*this).source) }

    #[inline]
    pub unsafe fn select(this: *mut Self, tok: TokenValue) -> TokenValue {
        Self::advance_no_capture_raw(this);
        tok
    }

    #[inline]
    pub unsafe fn select_u32(this: *mut Self, next: u32, then: TokenValue, else_: TokenValue) -> TokenValue {
        Self::advance_no_capture_raw(this);
        if (*this).c0 == next {
            Self::advance_no_capture_raw(this);
            then
        } else {
            else_
        }
    }

    /// Returns the literal string, if any, for the current token (the
    /// token last returned by Next()). The string is 0-terminated.
    /// Literal strings are collected for identifiers, strings, numbers as well
    /// as for template literals. For template literals we also collect the raw
    /// form.
    /// These functions only give the correct result if the literal was scanned
    /// when a LiteralScope object is alive.
    ///
    /// Current usage of these functions is unfortunately a little undisciplined,
    /// and is_literal_one_byte() + is_literal_one_byte_string() is also
    /// requested for tokens that do not have a literal. Hence, we treat any
    /// token as a one-byte literal. E.g. Token::Function pretends to have a
    /// literal "function".
    #[inline]
    pub unsafe fn literal_one_byte_string(this: *const Self) -> ConstVector<u8> {
        LiteralBuffer::one_byte_literal(&raw const (*Self::current(this)).literal_chars)
    }

    #[inline]
    pub unsafe fn literal_two_byte_string(this: *const Self) -> ConstVector<u16> {
        LiteralBuffer::two_byte_literal(&raw const (*Self::current(this)).literal_chars)
    }

    #[inline]
    pub unsafe fn is_literal_one_byte(this: *const Self) -> bool {
        LiteralBuffer::is_one_byte(&raw const (*Self::current(this)).literal_chars)
    }

    /// Returns the literal string for the next token (the token that
    /// would be returned if Next() were called).
    #[inline]
    pub unsafe fn next_literal_one_byte_string(this: *const Self) -> ConstVector<u8> {
        LiteralBuffer::one_byte_literal(&raw const (*Self::next_const(this)).literal_chars)
    }

    #[inline]
    pub unsafe fn next_literal_two_byte_string(this: *const Self) -> ConstVector<u16> {
        LiteralBuffer::two_byte_literal(&raw const (*Self::next_const(this)).literal_chars)
    }

    #[inline]
    pub unsafe fn is_next_literal_one_byte(this: *const Self) -> bool {
        LiteralBuffer::is_one_byte(&raw const (*Self::next_const(this)).literal_chars)
    }

    #[inline]
    pub unsafe fn raw_literal_one_byte_string(this: *const Self) -> ConstVector<u8> {
        LiteralBuffer::one_byte_literal(&raw const (*Self::current(this)).raw_literal_chars)
    }

    #[inline]
    pub unsafe fn raw_literal_two_byte_string(this: *const Self) -> ConstVector<u16> {
        LiteralBuffer::two_byte_literal(&raw const (*Self::current(this)).raw_literal_chars)
    }

    #[inline]
    pub unsafe fn is_raw_literal_one_byte(this: *const Self) -> bool {
        LiteralBuffer::is_one_byte(&raw const (*Self::current(this)).raw_literal_chars)
    }

    /// Return the current source position.
    #[inline]
    pub unsafe fn source_pos(this: *mut Self) -> i32 {
        (Utf16CharacterStream::pos((*this).source) as i32).wrapping_sub(Self::CHARACTER_LOOKAHEAD_BUFFER_SIZE)
    }

    #[inline]
    pub unsafe fn literal_contains_escapes_with_token(token: *const TokenDesc) -> bool {
        let location = (*token).location;
        let mut source_length = location.end_pos.wrapping_sub(location.beg_pos);
        if matches!((*token).token, TokenValue::String) {
            // Subtract delimiters.
            source_length = source_length.wrapping_sub(2);
        }
        LiteralBuffer::length(&raw const (*token).literal_chars) != source_length
    }

    #[inline]
    pub unsafe fn next(this: *mut Self) -> *mut TokenDesc { (*this).next }

    #[inline]
    pub unsafe fn current(this: *const Self) -> *const TokenDesc { (*this).current }

    #[inline]
    pub unsafe fn next_const(this: *const Self) -> *const TokenDesc { (*this).next }

    #[inline]
    pub unsafe fn next_next(this: *const Self) -> *const TokenDesc { (*this).next_next }

    #[inline]
    pub unsafe fn next_next_next(this: *const Self) -> *const TokenDesc { (*this).next_next_next }
}

impl rt::Destroy for Scanner {
    #[inline(always)]
    unsafe fn destroy(this: *mut Scanner) { Scanner::destroy(this) }
}

pub trait Advance<const CAPTURE_RAW: bool>: Sized {
    unsafe fn advance(this: *mut Scanner);
}

impl Advance<false> for Scanner {
    #[inline(always)]
    unsafe fn advance(this: *mut Self) { Scanner::advance_no_capture_raw(this) }
}

impl Advance<true> for Scanner {
    #[inline(always)]
    unsafe fn advance(this: *mut Self) { Scanner::advance_capture_raw(this) }
}

#[inline(always)]
pub unsafe fn keyword_or_identifier_token(input: *const u8, input_length: i32) -> TokenValue {
    PerfectKeywordHash::get_token(input as *const i8, input_length)
}

// Make sure tokens are stored as a single byte.
const _: () = assert!(size_of::<TokenValue>() == 1);

/// Table of one-character tokens, by character (0x00..0x7F only).
pub static ONE_CHAR_TOKENS: rt::Const<[TokenValue; 128]> = rt::Const::new([
    TokenValue::Illegal,
    TokenValue::Illegal,
    TokenValue::Illegal,
    TokenValue::Illegal,
    TokenValue::Illegal,
    TokenValue::Illegal,
    TokenValue::Illegal,
    TokenValue::Illegal,
    TokenValue::Illegal,
    TokenValue::Whitespace,
    TokenValue::Whitespace,
    TokenValue::Whitespace,
    TokenValue::Whitespace,
    TokenValue::Whitespace,
    TokenValue::Illegal,
    TokenValue::Illegal,
    TokenValue::Illegal,
    TokenValue::Illegal,
    TokenValue::Illegal,
    TokenValue::Illegal,
    TokenValue::Illegal,
    TokenValue::Illegal,
    TokenValue::Illegal,
    TokenValue::Illegal,
    TokenValue::Illegal,
    TokenValue::Illegal,
    TokenValue::Illegal,
    TokenValue::Illegal,
    TokenValue::Illegal,
    TokenValue::Illegal,
    TokenValue::Illegal,
    TokenValue::Illegal,
    TokenValue::Whitespace,
    TokenValue::Not,
    TokenValue::String,
    TokenValue::PrivateName,
    TokenValue::Identifier,
    TokenValue::Mod,
    TokenValue::BitAnd,
    TokenValue::String,
    TokenValue::LeftParen,
    TokenValue::RightParen,
    TokenValue::Mul,
    TokenValue::Add,
    TokenValue::Comma,
    TokenValue::Sub,
    TokenValue::Period,
    TokenValue::Div,
    TokenValue::Number,
    TokenValue::Number,
    TokenValue::Number,
    TokenValue::Number,
    TokenValue::Number,
    TokenValue::Number,
    TokenValue::Number,
    TokenValue::Number,
    TokenValue::Number,
    TokenValue::Number,
    TokenValue::Colon,
    TokenValue::Semicolon,
    TokenValue::LessThan,
    TokenValue::Assign,
    TokenValue::GreaterThan,
    TokenValue::Conditional,
    TokenValue::Illegal,
    TokenValue::Identifier,
    TokenValue::Identifier,
    TokenValue::Identifier,
    TokenValue::Identifier,
    TokenValue::Identifier,
    TokenValue::Identifier,
    TokenValue::Identifier,
    TokenValue::Identifier,
    TokenValue::Identifier,
    TokenValue::Identifier,
    TokenValue::Identifier,
    TokenValue::Identifier,
    TokenValue::Identifier,
    TokenValue::Identifier,
    TokenValue::Identifier,
    TokenValue::Identifier,
    TokenValue::Identifier,
    TokenValue::Identifier,
    TokenValue::Identifier,
    TokenValue::Identifier,
    TokenValue::Identifier,
    TokenValue::Identifier,
    TokenValue::Identifier,
    TokenValue::Identifier,
    TokenValue::Identifier,
    TokenValue::Identifier,
    TokenValue::LeftBracket,
    TokenValue::Identifier,
    TokenValue::RightBracket,
    TokenValue::BitXor,
    TokenValue::Identifier,
    TokenValue::TemplateSpan,
    TokenValue::Identifier,
    TokenValue::Identifier,
    TokenValue::Identifier,
    TokenValue::Identifier,
    TokenValue::Identifier,
    TokenValue::Identifier,
    TokenValue::Identifier,
    TokenValue::Identifier,
    TokenValue::Identifier,
    TokenValue::Identifier,
    TokenValue::Identifier,
    TokenValue::Identifier,
    TokenValue::Identifier,
    TokenValue::Identifier,
    TokenValue::Identifier,
    TokenValue::Identifier,
    TokenValue::Identifier,
    TokenValue::Identifier,
    TokenValue::Identifier,
    TokenValue::Identifier,
    TokenValue::Identifier,
    TokenValue::Identifier,
    TokenValue::Identifier,
    TokenValue::Identifier,
    TokenValue::Identifier,
    TokenValue::Identifier,
    TokenValue::LeftBrace,
    TokenValue::BitOr,
    TokenValue::RightBrace,
    TokenValue::BitNot,
    TokenValue::Illegal,
]);

impl Scanner {
    #[inline(always)]
    pub unsafe fn scan_identifier_or_keyword(this: *mut Self) -> TokenValue {
        LiteralBuffer::start(&raw mut (*Self::next(this)).literal_chars);
        Self::scan_identifier_or_keyword_inner(this)
    }
}

/// Character flags for the fast path of scanning a keyword or identifier token.
pub type ScanFlags = u8;
pub mod scan_flags {
    pub const TERMINATES_LITERAL: u8 = 1 << 0;
    /// "Cannot" rather than "can" so that this flag can be ORed together across
    /// multiple characters.
    pub const CANNOT_BE_KEYWORD: u8 = 1 << 1;
    pub const CANNOT_BE_KEYWORD_START: u8 = 1 << 2;
    pub const STRING_TERMINATOR: u8 = 1 << 3;
    pub const IDENTIFIER_NEEDS_SLOW_PATH: u8 = 1 << 4;
    pub const MULTILINE_COMMENT_CHARACTER_NEEDS_SLOW_PATH: u8 = 1 << 5;
}

#[inline]
pub unsafe fn terminates_literal(scan_flags: u8) -> bool { (scan_flags & scan_flags::TERMINATES_LITERAL) != 0 }

#[inline]
pub unsafe fn can_be_keyword(scan_flags: u8) -> bool { (scan_flags & scan_flags::CANNOT_BE_KEYWORD) == 0 }

#[inline]
pub unsafe fn identifier_needs_slow_path(scan_flags: u8) -> bool {
    (scan_flags & scan_flags::IDENTIFIER_NEEDS_SLOW_PATH) != 0
}

#[inline]
pub unsafe fn multiline_comment_character_needs_slow_path(scan_flags: u8) -> bool {
    (scan_flags & scan_flags::MULTILINE_COMMENT_CHARACTER_NEEDS_SLOW_PATH) != 0
}

#[inline]
pub unsafe fn may_terminate_string(scan_flags: u8) -> bool { (scan_flags & scan_flags::STRING_TERMINATOR) != 0 }

/// Table of precomputed scan flags for the 128 ASCII characters, for branchless
/// flag calculation during the scan.
pub static CHARACTER_SCAN_FLAGS: rt::Const<[u8; 128]> = rt::Const::new([
    5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 45, 5, 5, 45, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 13, 5, 6,
    5, 5, 13, 5, 5, 37, 5, 5, 5, 5, 5, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 5, 5, 5, 5, 5, 5, 5, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6,
    6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 5, 29, 5, 5, 6, 5, 0, 0, 0, 0, 0, 0, 0, 4, 0, 6, 4, 0, 4, 0, 0, 0,
    6, 0, 0, 0, 0, 0, 0, 4, 0, 6, 5, 5, 5, 5, 5,
]);

#[inline]
pub unsafe fn char_can_be_keyword(c: u32) -> bool {
    (c as usize) < rt::len(CHARACTER_SCAN_FLAGS.p())
        && can_be_keyword(*(CHARACTER_SCAN_FLAGS.p() as *const u8).offset(c as isize))
}

impl Scanner {
    #[inline(always)]
    pub unsafe fn scan_identifier_or_keyword_inner(this: *mut Self) -> TokenValue {
        let mut escaped = false;
        let mut can_be_keyword = true;
        const { assert!(rt::len(CHARACTER_SCAN_FLAGS.p()) == (Self::MAX_ASCII + 1) as usize) };
        if (*this).c0 <= Self::MAX_ASCII as u32 {
            if (*this).c0 != 92 {
                let mut scan_flags = *(CHARACTER_SCAN_FLAGS.p() as *const u8).offset((*this).c0 as isize);
                const { assert!(scan_flags::CANNOT_BE_KEYWORD_START as i32 == (scan_flags::CANNOT_BE_KEYWORD as i32) << 1) };
                scan_flags >>= 1;
                // Make sure the shifting above doesn't set identifier_needs_slow_path.
                // Otherwise we'll fall into the slow path after scanning the identifier.
                Self::add_literal_char_i8(this, (*this).c0 as i8);
                // Characters consumed by the scan are bulk-appended to the literal
                // buffer via the range callback, which is considerably faster than
                // adding them one by one inside the per-character check.
                Self::advance_until_range::<
                    ScannerScanIdentifierOrKeywordInnerClosure,
                    ScannerScanIdentifierOrKeywordInnerClosure_2,
                >(
                    this,
                    ScannerScanIdentifierOrKeywordInnerClosure { scan_flags: &raw mut scan_flags },
                    ScannerScanIdentifierOrKeywordInnerClosure_2 { this_: this },
                );
                if !identifier_needs_slow_path(scan_flags) {
                    if !self::can_be_keyword(scan_flags) {
                        return TokenValue::Identifier;
                    }
                    // Could be a keyword or identifier.
                    let chars = LiteralBuffer::one_byte_literal(&raw const (*Self::next(this)).literal_chars);
                    return keyword_or_identifier_token(chars.begin(), chars.length());
                }
                can_be_keyword = self::can_be_keyword(scan_flags);
            } else {
                // Special case for escapes at the start of an identifier.
                escaped = true;
                let c = Self::scan_identifier_unicode_escape(this);
                if c == 92 || !is_identifier_start(c) {
                    return TokenValue::Illegal;
                }
                Self::add_literal_char(this, c);
                can_be_keyword = char_can_be_keyword(c);
            }
        }
        Self::scan_identifier_or_keyword_inner_slow(this, escaped, can_be_keyword)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerScanIdentifierOrKeywordInnerClosure {
    pub scan_flags: *mut u8,
}

impl ScannerScanIdentifierOrKeywordInnerClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, c0: u32) -> bool {
        if c0 > Scanner::MAX_ASCII as u32 {
            // A non-ascii character means we need to drop through to the
            // slow path.
            // TODO(leszeks): This would be most efficient as a goto to the
            // slow path, check codegen and maybe use a bool instead.
            *(*this).scan_flags |= scan_flags::IDENTIFIER_NEEDS_SLOW_PATH;
            return true;
        }
        let char_flags = *(CHARACTER_SCAN_FLAGS.p() as *const u8).offset(c0 as isize);
        *(*this).scan_flags |= char_flags;
        terminates_literal(char_flags)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerScanIdentifierOrKeywordInnerClosure_2 {
    pub this_: *mut Scanner,
}

impl ScannerScanIdentifierOrKeywordInnerClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, start: *const u16, end: *const u16) {
        LiteralBuffer::add_range_from_utf16(&raw mut (*Scanner::next((*this).this_)).literal_chars, start, end);
    }
}

pub trait Call_2: Sized {
    unsafe fn call(this: *const Self, c0: u32) -> bool;
}

impl Call_2 for ScannerScanIdentifierOrKeywordInnerClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, c0: u32) -> bool { ScannerScanIdentifierOrKeywordInnerClosure::call(this, c0) }
}

impl Scanner {
    #[inline(always)]
    pub unsafe fn skip_white_space(this: *mut Self) -> TokenValue {
        if !is_white_space_or_line_terminator((*this).c0) {
            return TokenValue::Illegal;
        }
        if !(*Self::next(this)).after_line_terminator && is_line_terminator((*this).c0) {
            (*Self::next(this)).after_line_terminator = true;
        }
        // Advance as long as character is a white_space or LineTerminator.
        let mut hint = b' ' as u32;
        Self::advance_until_skip_white_space_closure(this, SkipWhiteSpaceClosure { this_: this, hint: &raw mut hint });
        TokenValue::Whitespace
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SkipWhiteSpaceClosure {
    pub this_: *mut Scanner,
    pub hint: *mut u32,
}

impl SkipWhiteSpaceClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, c0: u32) -> bool {
        if c0 == *(*this).hint {
            return false;
        }
        if is_white_space_or_line_terminator(c0) {
            if !(*Scanner::next((*this).this_)).after_line_terminator && is_line_terminator(c0) {
                (*Scanner::next((*this).this_)).after_line_terminator = true;
            }
            *(*this).hint = c0;
            return false;
        }
        true
    }
}

pub trait Call: Sized {
    unsafe fn call(this: *const Self, c0: u32) -> bool;
}

impl Call for SkipWhiteSpaceClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, c0: u32) -> bool { SkipWhiteSpaceClosure::call(this, c0) }
}

impl Scanner {
    /// Scans a single JavaScript token.
    #[inline(always)]
    pub unsafe fn scan_single_token(this: *mut Self) -> TokenValue {
        let old_saw_non_comment = (*this).saw_non_comment;
        // Assume the token we'll parse is not a comment; if it is, saw_non_comment
        // is restored.
        (*this).saw_non_comment = true;
        let mut token = TokenValue::TemplateSpan;
        loop {
            'next: {
                (*Self::next(this)).location.beg_pos = Self::source_pos(this);
                if (*this).c0 <= Self::MAX_ASCII as u32 {
                    token = *(ONE_CHAR_TOKENS.p() as *const TokenValue).offset((*this).c0 as isize);
                    match token {
                        TokenValue::LeftParen
                        | TokenValue::RightParen
                        | TokenValue::LeftBrace
                        | TokenValue::RightBrace
                        | TokenValue::LeftBracket
                        | TokenValue::RightBracket
                        | TokenValue::Colon
                        | TokenValue::Semicolon
                        | TokenValue::Comma
                        | TokenValue::BitNot
                        | TokenValue::Illegal => {
                            // One character tokens.
                            return Self::select(this, token);
                        }
                        TokenValue::Conditional => {
                            // ? ?. ?? ??=
                            Self::advance_no_capture_raw(this);
                            if (*this).c0 == b'.' as u32 {
                                Self::advance_no_capture_raw(this);
                                if !is_decimal_digit((*this).c0) {
                                    return TokenValue::QuestionPeriod;
                                }
                                Self::push_back(this, b'.' as u32);
                            } else if (*this).c0 == b'?' as u32 {
                                return Self::select_u32(
                                    this,
                                    b'=' as u32,
                                    TokenValue::AssignNullish,
                                    TokenValue::Nullish,
                                );
                            }
                            return TokenValue::Conditional;
                        }
                        TokenValue::String => return Self::scan_string(this),
                        TokenValue::LessThan => {
                            // < <= << <<= <!--
                            Self::advance_no_capture_raw(this);
                            if (*this).c0 == b'=' as u32 {
                                return Self::select(this, TokenValue::LessThanEq);
                            }
                            if (*this).c0 == b'<' as u32 {
                                return Self::select_u32(this, b'=' as u32, TokenValue::AssignShl, TokenValue::Shl);
                            }
                            if (*this).c0 == b'!' as u32 {
                                token = Self::scan_html_comment(this);
                                break 'next;
                            }
                            return TokenValue::LessThan;
                        }
                        TokenValue::GreaterThan => {
                            // > >= >> >>= >>> >>>=
                            Self::advance_no_capture_raw(this);
                            if (*this).c0 == b'=' as u32 {
                                return Self::select(this, TokenValue::GreaterThanEq);
                            }
                            if (*this).c0 == b'>' as u32 {
                                // >> >>= >>> >>>=
                                Self::advance_no_capture_raw(this);
                                if (*this).c0 == b'=' as u32 {
                                    return Self::select(this, TokenValue::AssignSar);
                                }
                                if (*this).c0 == b'>' as u32 {
                                    return Self::select_u32(this, b'=' as u32, TokenValue::AssignShr, TokenValue::Shr);
                                }
                                return TokenValue::Sar;
                            }
                            return TokenValue::GreaterThan;
                        }
                        TokenValue::Assign => {
                            // = == === =>
                            Self::advance_no_capture_raw(this);
                            if (*this).c0 == b'=' as u32 {
                                return Self::select_u32(this, b'=' as u32, TokenValue::EqStrict, TokenValue::Eq);
                            }
                            if (*this).c0 == b'>' as u32 {
                                return Self::select(this, TokenValue::Arrow);
                            }
                            return TokenValue::Assign;
                        }
                        TokenValue::Not => {
                            // ! != !==
                            Self::advance_no_capture_raw(this);
                            if (*this).c0 == b'=' as u32 {
                                return Self::select_u32(this, b'=' as u32, TokenValue::NotEqStrict, TokenValue::NotEq);
                            }
                            return TokenValue::Not;
                        }
                        TokenValue::Add => {
                            // + ++ +=
                            Self::advance_no_capture_raw(this);
                            if (*this).c0 == b'+' as u32 {
                                return Self::select(this, TokenValue::Inc);
                            }
                            if (*this).c0 == b'=' as u32 {
                                return Self::select(this, TokenValue::AssignAdd);
                            }
                            return TokenValue::Add;
                        }
                        TokenValue::Sub => {
                            // - -- --> -=
                            Self::advance_no_capture_raw(this);
                            if (*this).c0 == b'-' as u32 {
                                Self::advance_no_capture_raw(this);
                                if (*this).c0 == b'>' as u32 && (*Self::next(this)).after_line_terminator {
                                    // For compatibility with SpiderMonkey, we skip lines that
                                    // start with an HTML comment end '-->'.
                                    token = Self::skip_single_html_comment(this);
                                    break 'next;
                                }
                                return TokenValue::Dec;
                            }
                            if (*this).c0 == b'=' as u32 {
                                return Self::select(this, TokenValue::AssignSub);
                            }
                            return TokenValue::Sub;
                        }
                        TokenValue::Mul => {
                            // * *=
                            Self::advance_no_capture_raw(this);
                            if (*this).c0 == b'*' as u32 {
                                return Self::select_u32(this, b'=' as u32, TokenValue::AssignExp, TokenValue::Exp);
                            }
                            if (*this).c0 == b'=' as u32 {
                                return Self::select(this, TokenValue::AssignMul);
                            }
                            return TokenValue::Mul;
                        }
                        TokenValue::Mod => {
                            // % %=
                            return Self::select_u32(this, b'=' as u32, TokenValue::AssignMod, TokenValue::Mod);
                        }
                        TokenValue::Div => {
                            // /  // /* /=
                            Self::advance_no_capture_raw(this);
                            if (*this).c0 == b'/' as u32 {
                                (*this).saw_non_comment = old_saw_non_comment;
                                let c = Self::peek_2(this);
                                if c == b'#' as u32 || c == b'@' as u32 {
                                    Self::advance_no_capture_raw(this);
                                    Self::advance_no_capture_raw(this);
                                    token = Self::skip_magic_comment(this, c);
                                    break 'next;
                                }
                                token = Self::skip_single_line_comment(this);
                                break 'next;
                            }
                            if (*this).c0 == b'*' as u32 {
                                (*this).saw_non_comment = old_saw_non_comment;
                                token = Self::skip_multi_line_comment(this);
                                break 'next;
                            }
                            if (*this).c0 == b'=' as u32 {
                                return Self::select(this, TokenValue::AssignDiv);
                            }
                            return TokenValue::Div;
                        }
                        TokenValue::BitAnd => {
                            // & && &= &&=
                            Self::advance_no_capture_raw(this);
                            if (*this).c0 == b'&' as u32 {
                                return Self::select_u32(this, b'=' as u32, TokenValue::AssignAnd, TokenValue::And);
                            }
                            if (*this).c0 == b'=' as u32 {
                                return Self::select(this, TokenValue::AssignBitAnd);
                            }
                            return TokenValue::BitAnd;
                        }
                        TokenValue::BitOr => {
                            // | || |= ||=
                            Self::advance_no_capture_raw(this);
                            if (*this).c0 == b'|' as u32 {
                                return Self::select_u32(this, b'=' as u32, TokenValue::AssignOr, TokenValue::Or);
                            }
                            if (*this).c0 == b'=' as u32 {
                                return Self::select(this, TokenValue::AssignBitOr);
                            }
                            return TokenValue::BitOr;
                        }
                        TokenValue::BitXor => {
                            // ^ ^=
                            return Self::select_u32(this, b'=' as u32, TokenValue::AssignBitXor, TokenValue::BitXor);
                        }
                        TokenValue::Period => {
                            // . Number
                            Self::advance_no_capture_raw(this);
                            if is_decimal_digit((*this).c0) {
                                return Self::scan_number(this, true);
                            }
                            if (*this).c0 == b'.' as u32 {
                                if Self::peek_2(this) == b'.' as u32 {
                                    Self::advance_no_capture_raw(this);
                                    Self::advance_no_capture_raw(this);
                                    return TokenValue::Ellipsis;
                                }
                            }
                            return TokenValue::Period;
                        }
                        TokenValue::TemplateSpan => {
                            Self::advance_no_capture_raw(this);
                            return Self::scan_template_span(this);
                        }
                        TokenValue::PrivateName => {
                            if Self::source_pos(this) == 0 && Self::peek_2(this) == b'!' as u32 {
                                token = Self::skip_single_line_comment(this);
                                break 'next;
                            }
                            return Self::scan_private_name(this);
                        }
                        TokenValue::Whitespace => {
                            token = Self::skip_white_space(this);
                            break 'next;
                        }
                        TokenValue::Number => return Self::scan_number(this, false),
                        TokenValue::Identifier => return Self::scan_identifier_or_keyword(this),
                        _ => {
                            unreachable!();
                        }
                    }
                }
                if is_identifier_start((*this).c0)
                    || (Self::combine_surrogate_pair(this) && is_identifier_start((*this).c0))
                {
                    return Self::scan_identifier_or_keyword(this);
                }
                if (*this).c0 == Self::END_OF_INPUT {
                    return if Utf16CharacterStream::has_parser_error((*this).source) {
                        TokenValue::Illegal
                    } else {
                        TokenValue::Eos
                    };
                }
                token = Self::skip_white_space(this);
                // Continue scanning for tokens as long as we're just skipping whitespace.
            }
            if !matches!(token, TokenValue::Whitespace) {
                break;
            }
        }
        token
    }

    /// Performance hack: pass through a pre-calculated "next()" value to avoid
    /// having to re-calculate it in Scan. You'd think the compiler would be able
    /// to hoist the next() calculation out of the inlined Scan method, but seems
    /// that pointer aliasing analysis fails show that this is safe.
    #[inline(always)]
    pub unsafe fn scan_with_next_desc(this: *mut Self, next_desc: *mut TokenDesc) {
        (*next_desc).token = Self::scan_single_token(this);
        (*next_desc).location.end_pos = Self::source_pos(this);
    }

    #[inline(always)]
    pub unsafe fn scan(this: *mut Self) { Self::scan_with_next_desc(this, (*this).next); }
}

// Features shared by parsing and pre-parsing scanners.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ErrorState {
    pub message_stack: *mut MessageTemplate,
    pub old_message: MessageTemplate,
    pub location_stack: *mut ScannerLocation,
    pub old_location: ScannerLocation,
}

impl ErrorState {
    #[inline]
    pub unsafe fn new(message_stack: *mut MessageTemplate, location_stack: *mut ScannerLocation) -> Self {
        let this = Self { message_stack, old_message: *message_stack, location_stack, old_location: *location_stack };
        *this.message_stack = MessageTemplate::None;
        *this.location_stack = ScannerLocation::invalid();
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(*this).message_stack = (*this).old_message;
        *(*this).location_stack = (*this).old_location;
    }

    #[inline]
    pub unsafe fn move_error_to(this: *mut Self, dest: *mut TokenDesc) {
        if matches!(*(*this).message_stack, MessageTemplate::None) {
            return;
        }
        if matches!((*dest).invalid_template_escape_message, MessageTemplate::None) {
            (*dest).invalid_template_escape_message = *(*this).message_stack;
            (*dest).invalid_template_escape_location = *(*this).location_stack;
        }
        *(*this).message_stack = MessageTemplate::None;
        *(*this).location_stack = ScannerLocation::invalid();
    }
}

impl rt::Destroy for ErrorState {
    #[inline(always)]
    unsafe fn destroy(this: *mut ErrorState) { ErrorState::destroy(this) }
}

// ----------------------------------------------------------------------------
// Scanner::BookmarkScope

pub static NO_BOOKMARK: rt::Const<usize> = rt::Const::new(usize::MAX - 1);

pub static BOOKMARK_WAS_APPLIED: rt::Const<usize> = rt::Const::new(usize::MAX);

impl BookmarkScope {
    pub unsafe fn set(this: *mut Self, position: usize) { (*this).bookmark = position; }

    pub unsafe fn apply(this: *mut Self) {
        if (*this).had_parser_error {
            Scanner::set_parser_error((*this).scanner);
        } else {
            Scanner::reset_parser_error_flag((*this).scanner);
            Scanner::seek_next((*this).scanner, (*this).bookmark);
        }
        (*this).bookmark = *BOOKMARK_WAS_APPLIED.p();
    }

    pub unsafe fn has_been_set(this: *const Self) -> bool {
        (*this).bookmark != *NO_BOOKMARK.p() && (*this).bookmark != *BOOKMARK_WAS_APPLIED.p()
    }

    pub unsafe fn has_been_applied(this: *const Self) -> bool { (*this).bookmark == *BOOKMARK_WAS_APPLIED.p() }
}

impl Scanner {
    // ----------------------------------------------------------------------------
    // Scanner

    pub unsafe fn construct(this: *mut Self, source: *mut Utf16CharacterStream, flags: UnoptimizedCompileFlags) {
        (*this).flags = flags;
        (*this).source = source;
        rt::construct_array(
            &raw mut (*this).token_storage as *mut TokenDesc,
            rt::len(&raw const (*this).token_storage),
            |e_1| *e_1 = TokenDesc::new(),
        );
        (*this).found_html_comment = false;
        (*this).debug_magic_comment_locations = DebugMagicCommentLocations::new();
        (*this).saw_source_mapping_url_magic_comment_at_sign = false;
        (*this).saw_magic_comment_compile_hints_all = false;
        (*this).saw_non_comment = false;
        (*this).per_function_compile_hint_positions = VectorI32Allocator::new();
        (*this).per_function_compile_hint_positions_idx = 0;
        (*this).octal_pos = ScannerLocation::invalid();
        (*this).octal_message = MessageTemplate::None;
        (*this).scanner_error_location = ScannerLocation::new();
    }

    pub unsafe fn initialize(this: *mut Self) {
        // Need to capture identifiers in order to recognize "get" and "set"
        // in object literals.
        Self::init(this);
        (*Self::next(this)).after_line_terminator = true;
        Self::scan(this);
    }

    pub unsafe fn is_invalid(c: u32) -> bool { c == Self::invalid() }

    /// Returns the next token and advances input.
    #[inline(never)]
    pub unsafe fn next_2(this: *mut Self) -> TokenValue {
        // Rotate through tokens.
        let previous = (*this).current;
        (*this).current = (*this).next;
        // Either we already have the next token lined up, in which case next_next
        // simply becomes next. In that case we use current as new next_next and
        // clear its token to indicate that it wasn't scanned yet. Otherwise we use
        // current as next and scan into it, leaving next_next uninitialized.
        if matches!((*Self::next_next(this)).token, TokenValue::Uninitialized) {
            (*this).next = previous;
            // User 'previous' instead of 'next_' because for some reason the compiler
            // thinks 'next_' could be modified before the entry into Scan.
            (*previous).after_line_terminator = false;
            Self::scan_with_next_desc(this, previous);
        } else {
            (*this).next = (*this).next_next;
            if matches!((*Self::next_next_next(this)).token, TokenValue::Uninitialized) {
                (*this).next_next = previous;
            } else {
                (*this).next_next = (*this).next_next_next;
                (*this).next_next_next = previous;
            }
            (*previous).token = TokenValue::Uninitialized;
        }
        (*Self::current(this)).token
    }

    /// Returns the token following peek()
    pub unsafe fn peek_ahead(this: *mut Self) -> TokenValue {
        if !matches!((*Self::next_next(this)).token, TokenValue::Uninitialized) {
            return (*Self::next_next(this)).token;
        }
        let temp = (*this).next;
        (*this).next = (*this).next_next;
        (*Self::next(this)).after_line_terminator = false;
        Self::scan(this);
        (*this).next_next = (*this).next;
        (*this).next = temp;
        (*Self::next_next(this)).token
    }

    /// Returns the token following peek_ahead()
    pub unsafe fn peek_ahead_ahead(this: *mut Self) -> TokenValue {
        if !matches!((*Self::next_next_next(this)).token, TokenValue::Uninitialized) {
            return (*Self::next_next_next(this)).token;
        }
        // peek_ahead() must be called first in order to call peek_ahead_ahead().
        let temp = (*this).next;
        let temp_next = (*this).next_next;
        (*this).next = (*this).next_next_next;
        (*Self::next(this)).after_line_terminator = false;
        Self::scan(this);
        (*this).next_next_next = (*this).next;
        (*this).next_next = temp_next;
        (*this).next = temp;
        (*Self::next_next_next(this)).token
    }

    pub unsafe fn skip_single_html_comment(this: *mut Self) -> TokenValue {
        if (*this).flags.is_module() {
            Self::report_scanner_error_i32(this, Self::source_pos(this), MessageTemplate::HtmlCommentInModule);
            return TokenValue::Illegal;
        }
        Self::skip_single_line_comment(this)
    }

    pub unsafe fn skip_single_line_comment(this: *mut Self) -> TokenValue {
        // The line terminator at the end of the line is not considered
        // to be part of the single-line comment; it is recognized
        // separately by the lexical grammar and becomes part of the
        // stream of input elements for the syntactic grammar (see
        // ECMA-262, section 7.4).
        Self::advance_until::<SkipSingleLineCommentClosure>(this, SkipSingleLineCommentClosure { _empty: 0 });
        TokenValue::Whitespace
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SkipSingleLineCommentClosure {
    pub _empty: u8,
}

impl SkipSingleLineCommentClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, c0: u32) -> bool { is_line_terminator(c0) }
}

impl Call for SkipSingleLineCommentClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, c0: u32) -> bool { SkipSingleLineCommentClosure::call(this, c0) }
}

impl Scanner {
    pub unsafe fn skip_magic_comment(this: *mut Self, hash_or_at_sign: u32) -> TokenValue {
        Self::try_to_parse_magic_comment(this, hash_or_at_sign);
        if is_line_terminator((*this).c0) || (*this).c0 == Self::END_OF_INPUT {
            return TokenValue::Whitespace;
        }
        Self::skip_single_line_comment(this)
    }
}

pub unsafe fn process_per_function_compile_hints(
    data: *const ConstVector<u8>,
    current_position: i32,
    positions: *mut VectorI32Allocator,
) {
    // Compile hints are relative to the position of the comment end.
    let mut last_position = current_position;
    let mut pos: usize = 0;
    let char_data = (*data).data() as *const i8;
    while pos < (*data).length() as usize {
        let delta = vlq_base64_decode(char_data, (*data).length() as usize, &raw mut pos);
        if delta == i32::MIN {
            // Invalid data, bail out and clear the data we read so far. (Not using
            // the data until the invalid portion is consistent with 2-byte data not
            // being handled at all.)
            VectorI32Allocator::clear(positions);
            return;
        }
        last_position = last_position.wrapping_add(delta);
        VectorI32Allocator::push_back(positions, last_position);
    }
    VectorI32Allocator::shrink_to_fit(positions);
}

impl Scanner {
    /// Scans the value of a magic comment, starting at the '=', calling on_char
    /// for each value character. Returns the value's location, or
    /// Location::invalid() if anything but whitespace follows the value on the
    /// line.
    pub unsafe fn scan_magic_comment_value(
        this: *mut Self,
        on_char: ScannerTryToParseMagicCommentClosure_2,
    ) -> ScannerLocation {
        Self::advance_no_capture_raw(this);
        while is_white_space((*this).c0) {
            Self::advance_no_capture_raw(this);
        }
        let value_beg_pos = Self::source_pos(this);
        while (*this).c0 != Self::END_OF_INPUT && !is_white_space_or_line_terminator((*this).c0) {
            Self::advance_no_capture_raw(this);
        }
        let value_location = ScannerLocation::with_b(value_beg_pos, Self::source_pos(this));
        // Allow whitespace at the end.
        while (*this).c0 != Self::END_OF_INPUT && !is_line_terminator((*this).c0) {
            if !is_white_space((*this).c0) {
                return ScannerLocation::invalid();
            }
            Self::advance_no_capture_raw(this);
        }
        value_location
    }

    pub unsafe fn scan_magic_comment_value_2(
        this: *mut Self,
        on_char: ScannerTryToParseMagicCommentClosure,
    ) -> ScannerLocation {
        Self::advance_no_capture_raw(this);
        while is_white_space((*this).c0) {
            Self::advance_no_capture_raw(this);
        }
        let value_beg_pos = Self::source_pos(this);
        while (*this).c0 != Self::END_OF_INPUT && !is_white_space_or_line_terminator((*this).c0) {
            ScannerTryToParseMagicCommentClosure::call(&raw const on_char, (*this).c0);
            Self::advance_no_capture_raw(this);
        }
        let value_location = ScannerLocation::with_b(value_beg_pos, Self::source_pos(this));
        // Allow whitespace at the end.
        while (*this).c0 != Self::END_OF_INPUT && !is_line_terminator((*this).c0) {
            if !is_white_space((*this).c0) {
                return ScannerLocation::invalid();
            }
            Self::advance_no_capture_raw(this);
        }
        value_location
    }

    pub unsafe fn try_to_parse_magic_comment(this: *mut Self, hash_or_at_sign: u32) {
        // Magic comments are of the form: //[#@]\s<name>=\s*<value>\s*.* and this
        // function will just return if it cannot parse a magic comment.
        if !is_white_space((*this).c0) {
            return;
        }
        Self::advance_no_capture_raw(this);
        rt::scoped!(LiteralBuffer, name = LiteralBuffer::new());
        LiteralBuffer::start(&raw mut name);
        while (*this).c0 != Self::END_OF_INPUT
            && !is_white_space_or_line_terminator((*this).c0)
            && (*this).c0 != b'=' as u32
        {
            LiteralBuffer::add_char_u32(&raw mut name, (*this).c0);
            Self::advance_no_capture_raw(this);
        }
        if !LiteralBuffer::is_one_byte(&raw const name) {
            return;
        }
        let name_literal = LiteralBuffer::one_byte_literal(&raw const name);
        // The debug magic comment values are recorded as source locations, so that
        // they can be created as substrings of the source instead of being copied.
        let mut value_location: *mut ScannerLocation = std::ptr::null_mut::<ScannerLocation>();
        let mut is_compile_hints = false;
        if name_literal.eq_vector(static_one_byte_vector::<10>(rt::literal(b"sourceURL\0"))) {
            value_location = &raw mut (*this).debug_magic_comment_locations.source_url;
        } else if name_literal.eq_vector(static_one_byte_vector::<17>(rt::literal(b"sourceMappingURL\0"))) {
            value_location = &raw mut (*this).debug_magic_comment_locations.source_mapping_url;
            (*this).saw_source_mapping_url_magic_comment_at_sign = hash_or_at_sign == b'@' as u32;
        } else if !(*this).saw_non_comment
            && name_literal.eq_vector(static_one_byte_vector::<25>(rt::literal(b"allFunctionsCalledOnLoad\0")))
            && hash_or_at_sign == b'#' as u32
            && (*this).c0 != b'=' as u32
        {
            (*this).saw_magic_comment_compile_hints_all = true;
        } else if name_literal.eq_vector(static_one_byte_vector::<22>(rt::literal(b"functionsCalledOnLoad\0")))
            && hash_or_at_sign == b'#' as u32
        {
            is_compile_hints = true;
        } else if name_literal.eq_vector(static_one_byte_vector::<8>(rt::literal(b"debugId\0")))
            && hash_or_at_sign == b'#' as u32
        {
            value_location = &raw mut (*this).debug_magic_comment_locations.debug_id;
        } else {
            return;
        }
        if (*this).c0 != b'=' as u32 {
            return;
        }
        if !is_compile_hints {
            *value_location =
                Self::scan_magic_comment_value(this, ScannerTryToParseMagicCommentClosure_2 { _empty: 0 });
            return;
        }
        rt::scoped!(LiteralBuffer, value = LiteralBuffer::new());
        LiteralBuffer::start(&raw mut value);
        let value_location_in_source =
            Self::scan_magic_comment_value_2(this, ScannerTryToParseMagicCommentClosure { value: &raw mut value });
        // A value followed by trailing garbage is treated as empty, which clears
        // the previously recorded compile hints.
        if !value_location_in_source.is_valid() {
            LiteralBuffer::start(&raw mut value);
        }
        if !LiteralBuffer::is_one_byte(&raw const value) {
            return;
        }
        VectorI32Allocator::clear(&raw mut (*this).per_function_compile_hint_positions);
        (*this).per_function_compile_hint_positions_idx = 0;
        process_per_function_compile_hints(
            &LiteralBuffer::one_byte_literal(&raw const value),
            Self::source_pos(this),
            &raw mut (*this).per_function_compile_hint_positions,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerTryToParseMagicCommentClosure_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerTryToParseMagicCommentClosure {
    pub value: *mut LiteralBuffer,
}

impl ScannerTryToParseMagicCommentClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, c: u32) { LiteralBuffer::add_char_u32((*this).value, c); }
}

impl Scanner {
    pub unsafe fn has_per_function_compile_hint(this: *mut Self, position: i32) -> bool {
        // Allow off-by-<slack> in the compile hints positions, to account for adding
        // newlines at the end of the comment, function positions being off-by-one,
        // etc.
        let slack: i32 = 3;
        while (*this).per_function_compile_hint_positions_idx
            < VectorI32Allocator::size(&raw const (*this).per_function_compile_hint_positions)
            && *VectorI32Allocator::index(
                &raw mut (*this).per_function_compile_hint_positions,
                (*this).per_function_compile_hint_positions_idx,
            ) < position.wrapping_sub(slack)
        {
            (*this).per_function_compile_hint_positions_idx =
                (*this).per_function_compile_hint_positions_idx.wrapping_add(1);
        }
        if (*this).per_function_compile_hint_positions_idx
            >= VectorI32Allocator::size(&raw const (*this).per_function_compile_hint_positions)
        {
            return false;
        }
        let hint_position = *VectorI32Allocator::index(
            &raw mut (*this).per_function_compile_hint_positions,
            (*this).per_function_compile_hint_positions_idx,
        );
        hint_position >= position.wrapping_sub(slack) && hint_position <= position.wrapping_add(slack)
    }

    pub unsafe fn skip_multi_line_comment(this: *mut Self) -> TokenValue {
        // Until we see the first newline, check for * and newline characters.
        if !(*Self::next(this)).after_line_terminator {
            loop {
                Self::advance_until::<ScannerSkipMultiLineCommentClosure>(
                    this,
                    ScannerSkipMultiLineCommentClosure { _empty: 0 },
                );
                while (*this).c0 == b'*' as u32 {
                    Self::advance_no_capture_raw(this);
                    if (*this).c0 == b'/' as u32 {
                        Self::advance_no_capture_raw(this);
                        return TokenValue::Whitespace;
                    }
                }
                if is_line_terminator((*this).c0) {
                    (*Self::next(this)).after_line_terminator = true;
                    break;
                }
                if (*this).c0 == Self::END_OF_INPUT {
                    break;
                }
            }
        }
        // After we've seen newline, simply try to find '*/'.
        while (*this).c0 != Self::END_OF_INPUT {
            Self::advance_until::<ScannerSkipMultiLineCommentClosure_2>(
                this,
                ScannerSkipMultiLineCommentClosure_2 { _empty: 0 },
            );
            while (*this).c0 == b'*' as u32 {
                Self::advance_no_capture_raw(this);
                if (*this).c0 == b'/' as u32 {
                    Self::advance_no_capture_raw(this);
                    return TokenValue::Whitespace;
                }
            }
        }
        TokenValue::Illegal
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerSkipMultiLineCommentClosure {
    pub _empty: u8,
}

impl ScannerSkipMultiLineCommentClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, c0: u32) -> bool {
        if c0 > Scanner::MAX_ASCII as u32 {
            return is_line_terminator(c0);
        }
        let char_flags = *(CHARACTER_SCAN_FLAGS.p() as *const u8).offset(c0 as isize);
        multiline_comment_character_needs_slow_path(char_flags)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerSkipMultiLineCommentClosure_2 {
    pub _empty: u8,
}

impl ScannerSkipMultiLineCommentClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, c0: u32) -> bool { c0 == b'*' as u32 }
}

impl Call for ScannerSkipMultiLineCommentClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, c0: u32) -> bool { ScannerSkipMultiLineCommentClosure::call(this, c0) }
}

impl Call for ScannerSkipMultiLineCommentClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, c0: u32) -> bool { ScannerSkipMultiLineCommentClosure_2::call(this, c0) }
}

impl Scanner {
    /// Scans a possible HTML comment -- begins with '<!'.
    pub unsafe fn scan_html_comment(this: *mut Self) -> TokenValue {
        // Check for <!-- comments.
        Self::advance_no_capture_raw(this);
        if (*this).c0 != b'-' as u32 || Self::peek_2(this) != b'-' as u32 {
            Self::push_back(this, b'!' as u32); // undo Advance()
            return TokenValue::LessThan;
        }
        Self::advance_no_capture_raw(this);
        (*this).found_html_comment = true;
        Self::skip_single_html_comment(this)
    }

    /// Seek forward to the given position.  This operation does not
    /// work in general, for instance when there are pushed back
    /// characters, but works for seeking forward until simple delimiter
    /// tokens, which is what it is used for.
    pub unsafe fn seek_forward(this: *mut Self, pos: i32) {
        // After this call, we will have the token at the given position as
        // the "next" token. The "current" token will be invalid.
        if pos == (*Self::next(this)).location.beg_pos {
            return;
        }
        let current_pos = Self::source_pos(this);
        // Positions inside the lookahead token aren't supported.
        check_ge!(pos, current_pos, c"pos >= current_pos");
        if pos != current_pos {
            Utf16CharacterStream::seek((*this).source, pos as usize);
            Self::advance_no_capture_raw(this);
            // This function is only called to seek to the location
            // of the end of a function (at the "}" token). It doesn't matter
            // whether there was a line terminator in the part we skip.
            (*Self::next(this)).after_line_terminator = false;
        }
        Self::scan(this);
    }

    /// Scans an escape-sequence which is part of a string and adds the
    /// decoded character to the current literal. Returns true if a pattern
    /// is scanned.
    pub unsafe fn scan_escape_no_capture_raw(this: *mut Self) -> bool {
        let mut c = (*this).c0;
        Self::advance_no_capture_raw(this);
        // Skip escaped newlines.
        if is_line_terminator(c) {
            // Allow escaped CR+LF newlines in multiline string literals.
            if is_carriage_return(c) && is_line_feed((*this).c0) {
                Self::advance_no_capture_raw(this);
            }
            return true;
        }
        match c {
            98 /* 'b' */ => {
                c = 8;
            }
            102 /* 'f' */ => {
                c = 12;
            }
            110 /* 'n' */ => {
                c = b'\n' as u32;
            }
            114 /* 'r' */ => {
                c = 13;
            }
            116 /* 't' */ => {
                c = 9;
            }
            117 /* 'u' */ => {
                c = Self::scan_unicode_escape::<false>(this);
                if Self::is_invalid(c) {
                    return false;
                }
            }
            118 /* 'v' */ => {
                c = 11;
            }
            120 /* 'x' */ => {
                c = Self::scan_hex_number::<{ MessageTemplate::InvalidHexEscapeSequence as i32 }, false>(this, 2);
                if Self::is_invalid(c) {
                    return false;
                }
            }
            48 /* '0' */ | 49 /* '1' */ | 50 /* '2' */ | 51 /* '3' */ | 52 /* '4' */ | 53 /* '5' */ | 54 /* '6' */ | 55 /* '7' */ => {
                c = Self::scan_octal_escape::<false, { MessageTemplate::StrictOctalEscape as i32 }>(this, c, 2);
            }
            56 /* '8' */ | 57 /* '9' */ => {
                // '\8' and '\9' are disallowed in strict mode.
                // Reuse the octal error state to propagate the error.
                (*this).octal_pos = ScannerLocation::with_b(Self::source_pos(this).wrapping_sub(2), Self::source_pos(this).wrapping_sub(1));
                (*this).octal_message = MessageTemplate::Strict8Or9Escape;
            }
            _ => {}
        }
        // Other escaped characters are interpreted as their non-escaped version.
        Self::add_literal_char(this, c);
        true
    }

    pub unsafe fn scan_escape_capture_raw(this: *mut Self) -> bool {
        let mut c = (*this).c0;
        Self::advance_capture_raw(this);
        // Skip escaped newlines.
        match c {
            98 /* 'b' */ => {
                c = 8;
            }
            102 /* 'f' */ => {
                c = 12;
            }
            110 /* 'n' */ => {
                c = b'\n' as u32;
            }
            114 /* 'r' */ => {
                c = 13;
            }
            116 /* 't' */ => {
                c = 9;
            }
            117 /* 'u' */ => {
                c = Self::scan_unicode_escape::<true>(this);
                if Self::is_invalid(c) {
                    return false;
                }
            }
            118 /* 'v' */ => {
                c = 11;
            }
            120 /* 'x' */ => {
                c = Self::scan_hex_number::<{ MessageTemplate::InvalidHexEscapeSequence as i32 }, true>(this, 2);
                if Self::is_invalid(c) {
                    return false;
                }
            }
            48 /* '0' */ | 49 /* '1' */ | 50 /* '2' */ | 51 /* '3' */ | 52 /* '4' */ | 53 /* '5' */ | 54 /* '6' */ | 55 /* '7' */ => {
                c = Self::scan_octal_escape::<true, { MessageTemplate::TemplateOctalLiteral as i32 }>(this, c, 2);
            }
            56 /* '8' */ | 57 /* '9' */ => {
                // '\8' and '\9' are disallowed in strict mode.
                // Reuse the octal error state to propagate the error.
                (*this).octal_pos = ScannerLocation::with_b(Self::source_pos(this).wrapping_sub(2), Self::source_pos(this).wrapping_sub(1));
                (*this).octal_message = MessageTemplate::Template8Or9Escape;
            }
            _ => {}
        }
        // Other escaped characters are interpreted as their non-escaped version.
        Self::add_literal_char(this, c);
        true
    }

    pub unsafe fn scan_string(this: *mut Self) -> TokenValue {
        let quote = (*this).c0;
        LiteralBuffer::start(&raw mut (*Self::next(this)).literal_chars);
        loop {
            // Consumed ASCII characters are bulk-appended to the literal buffer via
            // the range callback. Non-ASCII characters terminate the range scan and
            // are handled by the outer loop below (via the final add_literal_char),
            // which keeps the common all-ASCII scan fast.
            Self::advance_until_range::<ScannerScanStringClosure, ScannerScanStringClosure_2>(
                this,
                ScannerScanStringClosure { _empty: 0 },
                ScannerScanStringClosure_2 { this_: this },
            );
            while (*this).c0 == 92 {
                Self::advance_no_capture_raw(this);
                // TODO(verwaest): Check whether we can remove the additional check.
                if (*this).c0 == Self::END_OF_INPUT || !Self::scan_escape_no_capture_raw(this) {
                    return TokenValue::Illegal;
                }
            }
            if (*this).c0 == quote {
                Self::advance_no_capture_raw(this);
                return TokenValue::String;
            }
            if (*this).c0 == Self::END_OF_INPUT || is_string_literal_line_terminator((*this).c0) {
                return TokenValue::Illegal;
            }
            Self::add_literal_char(this, (*this).c0);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerScanStringClosure {
    pub _empty: u8,
}

impl ScannerScanStringClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, c0: u32) -> bool {
        if c0 > Scanner::MAX_ASCII as u32 {
            return true;
        }
        may_terminate_string(*(CHARACTER_SCAN_FLAGS.p() as *const u8).offset(c0 as isize))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerScanStringClosure_2 {
    pub this_: *mut Scanner,
}

impl ScannerScanStringClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, start: *const u16, end: *const u16) {
        LiteralBuffer::add_range_from_utf16(&raw mut (*Scanner::next((*this).this_)).literal_chars, start, end);
    }
}

impl Call_2 for ScannerScanStringClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, c0: u32) -> bool { ScannerScanStringClosure::call(this, c0) }
}

impl Scanner {
    pub unsafe fn scan_private_name(this: *mut Self) -> TokenValue {
        LiteralBuffer::start(&raw mut (*Self::next(this)).literal_chars);
        let pos = Self::source_pos(this);
        Self::advance_no_capture_raw(this);
        if is_identifier_start((*this).c0) || (Self::combine_surrogate_pair(this) && is_identifier_start((*this).c0)) {
            Self::add_literal_char_i8(this, b'#' as i8);
            let token = Self::scan_identifier_or_keyword_inner(this);
            return if matches!(token, TokenValue::Illegal) { TokenValue::Illegal } else { TokenValue::PrivateName };
        }
        Self::report_scanner_error_i32(this, pos, MessageTemplate::InvalidOrUnexpectedToken);
        TokenValue::Illegal
    }

    pub unsafe fn scan_template_span(this: *mut Self) -> TokenValue {
        // When scanning a TemplateSpan, we are looking for the following construct:
        // TemplateSpan ::
        //     ` LiteralChars* ${
        //   | } LiteralChars* ${
        //
        // TemplateTail ::
        //     ` LiteralChars* `
        //   | } LiteralChar* `
        //
        // A TemplateSpan should always be followed by an Expression, while a
        // TemplateTail terminates a TemplateLiteral and does not need to be
        // followed by an Expression.

        // These scoped helpers save and restore the original error state, so that we
        // can specially treat invalid escape sequences in templates (which are
        // handled by the parser).
        rt::scoped!(
            ErrorState,
            scanner_error_state =
                ErrorState::new(&raw mut (*this).scanner_error, &raw mut (*this).scanner_error_location)
        );
        rt::scoped!(
            ErrorState,
            octal_error_state = ErrorState::new(&raw mut (*this).octal_message, &raw mut (*this).octal_pos)
        );
        let mut result = TokenValue::TemplateSpan;
        LiteralBuffer::start(&raw mut (*Self::next(this)).literal_chars);
        LiteralBuffer::start(&raw mut (*Self::next(this)).raw_literal_chars);
        let capture_raw = true;
        loop {
            let mut c = (*this).c0;
            if c == b'`' as u32 {
                Self::advance_no_capture_raw(this); // Consume '`'
                result = TokenValue::TemplateTail;
                break;
            } else if c == b'$' as u32 && Self::peek_2(this) == b'{' as u32 {
                Self::advance_no_capture_raw(this); // Consume '$'
                Self::advance_no_capture_raw(this); // Consume '{'
                break;
            } else if c == 92 {
                Self::advance_no_capture_raw(this); // Consume '\\'
                if capture_raw {
                    Self::add_raw_literal_char(this, 92);
                }
                if is_line_terminator((*this).c0) {
                    // The TV of LineContinuation :: \ LineTerminatorSequence is the empty
                    // code unit sequence.
                    let mut last_char = (*this).c0;
                    Self::advance_no_capture_raw(this);
                    if last_char == 13 {
                        // Also skip \n.
                        if (*this).c0 == b'\n' as u32 {
                            Self::advance_no_capture_raw(this);
                        }
                        last_char = b'\n' as u32;
                    }
                    if capture_raw {
                        Self::add_raw_literal_char(this, last_char);
                    }
                } else {
                    Self::scan_escape_capture_raw(this);
                    // For templates, invalid escape sequence checking is handled in the
                    // parser.
                    ErrorState::move_error_to(&raw mut scanner_error_state, (*this).next);
                    ErrorState::move_error_to(&raw mut octal_error_state, (*this).next);
                }
            } else if c == Self::END_OF_INPUT {
                // Unterminated template literal
                break;
            } else {
                Self::advance_no_capture_raw(this); // Consume c.
                // The TRV of LineTerminatorSequence :: <CR> is the CV 0x000A.
                // The TRV of LineTerminatorSequence :: <CR><LF> is the sequence
                // consisting of the CV 0x000A.
                if c == 13 {
                    if (*this).c0 == b'\n' as u32 {
                        Self::advance_no_capture_raw(this); // Consume '\n'
                    }
                    c = b'\n' as u32;
                }
                if capture_raw {
                    Self::add_raw_literal_char(this, c);
                }
                Self::add_literal_char(this, c);
            }
        }
        (*Self::next(this)).location.end_pos = Self::source_pos(this);
        (*Self::next(this)).token = result;
        result
    }

    pub unsafe fn scan_digits_with_numeric_separators(
        this: *mut Self,
        predicate: Option<unsafe fn(u32) -> bool>,
        is_check_first_digit: bool,
    ) -> bool {
        // we must have at least one digit after 'x'/'b'/'o'
        if is_check_first_digit && !rt::known(predicate)((*this).c0) {
            return false;
        }
        let mut separator_seen = false;
        while rt::known(predicate)((*this).c0) || (*this).c0 == b'_' as u32 {
            if (*this).c0 == b'_' as u32 {
                Self::advance_no_capture_raw(this);
                if (*this).c0 == b'_' as u32 {
                    Self::report_scanner_error(
                        this,
                        &ScannerLocation::with_b(Self::source_pos(this), Self::source_pos(this).wrapping_add(1)),
                        MessageTemplate::ContinuousNumericSeparator,
                    );
                    return false;
                }
                separator_seen = true;
                continue;
            }
            separator_seen = false;
            Self::add_literal_char_advance(this);
        }
        if separator_seen {
            Self::report_scanner_error(
                this,
                &ScannerLocation::with_b(Self::source_pos(this), Self::source_pos(this).wrapping_add(1)),
                MessageTemplate::TrailingNumericSeparator,
            );
            return false;
        }
        true
    }

    pub unsafe fn scan_decimal_digits(this: *mut Self, allow_numeric_separator: bool) -> bool {
        if allow_numeric_separator {
            return Self::scan_digits_with_numeric_separators(this, Some(is_decimal_digit), false);
        }
        while is_decimal_digit((*this).c0) {
            Self::add_literal_char_advance(this);
        }
        if (*this).c0 == b'_' as u32 {
            Self::report_scanner_error(
                this,
                &ScannerLocation::with_b(Self::source_pos(this), Self::source_pos(this).wrapping_add(1)),
                MessageTemplate::InvalidOrUnexpectedToken,
            );
            return false;
        }
        true
    }

    pub unsafe fn scan_decimal_as_smi_with_numeric_separators(this: *mut Self, value: *mut usize) -> bool {
        let mut separator_seen = false;
        while is_decimal_digit((*this).c0) || (*this).c0 == b'_' as u32 {
            if (*this).c0 == b'_' as u32 {
                Self::advance_no_capture_raw(this);
                if (*this).c0 == b'_' as u32 {
                    Self::report_scanner_error(
                        this,
                        &ScannerLocation::with_b(Self::source_pos(this), Self::source_pos(this).wrapping_add(1)),
                        MessageTemplate::ContinuousNumericSeparator,
                    );
                    return false;
                }
                separator_seen = true;
                continue;
            }
            separator_seen = false;
            *value = 10usize.wrapping_mul(*value).wrapping_add((*this).c0.wrapping_sub(b'0' as u32) as usize);
            let first_char = (*this).c0;
            Self::advance_no_capture_raw(this);
            Self::add_literal_char(this, first_char);
        }
        if separator_seen {
            Self::report_scanner_error(
                this,
                &ScannerLocation::with_b(Self::source_pos(this), Self::source_pos(this).wrapping_add(1)),
                MessageTemplate::TrailingNumericSeparator,
            );
            return false;
        }
        true
    }

    /// Optimized function to scan decimal number as Smi.
    pub unsafe fn scan_decimal_as_smi(this: *mut Self, value: *mut usize, allow_numeric_separator: bool) -> bool {
        if allow_numeric_separator {
            return Self::scan_decimal_as_smi_with_numeric_separators(this, value);
        }
        while is_decimal_digit((*this).c0) {
            *value = 10usize.wrapping_mul(*value).wrapping_add((*this).c0.wrapping_sub(b'0' as u32) as usize);
            let first_char = (*this).c0;
            Self::advance_no_capture_raw(this);
            Self::add_literal_char(this, first_char);
        }
        true
    }

    pub unsafe fn scan_binary_digits(this: *mut Self) -> bool {
        Self::scan_digits_with_numeric_separators(this, Some(is_binary_digit), true)
    }

    pub unsafe fn scan_octal_digits(this: *mut Self) -> bool {
        Self::scan_digits_with_numeric_separators(this, Some(is_octal_digit), true)
    }

    pub unsafe fn scan_implicit_octal_digits(this: *mut Self, start_pos: i32, kind: *mut NumberKind) -> bool {
        loop {
            // (possible) octal number
            if is_non_octal_decimal_digit((*this).c0) {
                *kind = NumberKind::DECIMAL_WITH_LEADING_ZERO;
                return true;
            }
            if !is_octal_digit((*this).c0) {
                // Octal literal finished.
                (*this).octal_pos = ScannerLocation::with_b(start_pos, Self::source_pos(this));
                (*this).octal_message = MessageTemplate::StrictOctalLiteral;
                return true;
            }
            Self::add_literal_char_advance(this);
        }
    }

    pub unsafe fn scan_hex_digits(this: *mut Self) -> bool {
        Self::scan_digits_with_numeric_separators(this, Some(is_hex_digit), true)
    }

    pub unsafe fn scan_signed_integer(this: *mut Self) -> bool {
        if (*this).c0 == b'+' as u32 || (*this).c0 == b'-' as u32 {
            Self::add_literal_char_advance(this);
        }
        // we must have at least one decimal digit after 'e'/'E'
        if !is_decimal_digit((*this).c0) {
            return false;
        }
        Self::scan_decimal_digits(this, true)
    }

    pub unsafe fn scan_number(this: *mut Self, mut seen_period: bool) -> TokenValue {
        let mut kind = NumberKind::DECIMAL;
        LiteralBuffer::start(&raw mut (*Self::next(this)).literal_chars);
        let mut at_start = !seen_period;
        let start_pos = Self::source_pos(this); // For reporting octal positions.
        if seen_period {
            // we have already seen a decimal point of the float
            Self::add_literal_char_i8(this, b'.' as i8);
            if (*this).c0 == b'_' as u32 {
                return TokenValue::Illegal;
            }
            // we know we have at least one digit
            if !Self::scan_decimal_digits(this, true) {
                return TokenValue::Illegal;
            }
        } else {
            // if the first character is '0' we must check for octals and hex
            if (*this).c0 == b'0' as u32 {
                Self::add_literal_char_advance(this);
                // either 0, 0exxx, 0Exxx, 0.xxx, a hex number, a binary number or
                // an octal number.
                if ascii_alpha_to_lower((*this).c0) == b'x' as i32 {
                    Self::add_literal_char_advance(this);
                    kind = NumberKind::HEX;
                    if !Self::scan_hex_digits(this) {
                        return TokenValue::Illegal;
                    }
                } else if ascii_alpha_to_lower((*this).c0) == b'o' as i32 {
                    Self::add_literal_char_advance(this);
                    kind = NumberKind::OCTAL;
                    if !Self::scan_octal_digits(this) {
                        return TokenValue::Illegal;
                    }
                } else if ascii_alpha_to_lower((*this).c0) == b'b' as i32 {
                    Self::add_literal_char_advance(this);
                    kind = NumberKind::BINARY;
                    if !Self::scan_binary_digits(this) {
                        return TokenValue::Illegal;
                    }
                } else if is_octal_digit((*this).c0) {
                    kind = NumberKind::IMPLICIT_OCTAL;
                    if !Self::scan_implicit_octal_digits(this, start_pos, &raw mut kind) {
                        return TokenValue::Illegal;
                    }
                    if matches!(kind, NumberKind::DECIMAL_WITH_LEADING_ZERO) {
                        at_start = false;
                    }
                } else if is_non_octal_decimal_digit((*this).c0) {
                    kind = NumberKind::DECIMAL_WITH_LEADING_ZERO;
                } else if (*this).c0 == b'_' as u32 {
                    Self::report_scanner_error(
                        this,
                        &ScannerLocation::with_b(Self::source_pos(this), Self::source_pos(this).wrapping_add(1)),
                        MessageTemplate::ZeroDigitNumericSeparator,
                    );
                    return TokenValue::Illegal;
                }
            }
            // Parse decimal digits and allow trailing fractional part.
            if Self::is_decimal_number_kind(this, kind) {
                let allow_numeric_separator = !matches!(kind, NumberKind::DECIMAL_WITH_LEADING_ZERO);
                // This is an optimization for parsing Decimal numbers as Smi's.
                if at_start {
                    let mut value: usize = 0;
                    // scan subsequent decimal digits
                    if !Self::scan_decimal_as_smi(this, &raw mut value, allow_numeric_separator) {
                        return TokenValue::Illegal;
                    }
                    if LiteralBuffer::one_byte_literal(&raw const (*Self::next(this)).literal_chars).length() <= 10
                        && value <= Smi::MAX_VALUE as usize
                        && (*this).c0 != b'.' as u32
                        && !is_identifier_start((*this).c0)
                    {
                        (*Self::next(this)).smi_value = value as u32;
                        if matches!(kind, NumberKind::DECIMAL_WITH_LEADING_ZERO) {
                            (*this).octal_pos = ScannerLocation::with_b(start_pos, Self::source_pos(this));
                            (*this).octal_message = MessageTemplate::StrictDecimalWithLeadingZero;
                        }
                        return TokenValue::Smi;
                    }
                }
                if !Self::scan_decimal_digits(this, allow_numeric_separator) {
                    return TokenValue::Illegal;
                }
                if (*this).c0 == b'.' as u32 {
                    seen_period = true;
                    Self::add_literal_char_advance(this);
                    if (*this).c0 == b'_' as u32 {
                        return TokenValue::Illegal;
                    }
                    if !Self::scan_decimal_digits(this, true) {
                        return TokenValue::Illegal;
                    }
                }
            }
        }
        let mut is_bigint = false;
        if (*this).c0 == b'n' as u32 && !seen_period && Self::is_valid_bigint_kind(this, kind) {
            // Check that the literal is within our limits for BigInt length.
            // For simplicity, use 4 bits per character to calculate the maximum
            // allowed literal length.
            let length = Self::source_pos(this)
                .wrapping_sub(start_pos)
                .wrapping_sub(if !matches!(kind, NumberKind::DECIMAL) { 2 } else { 0 });
            if length > MAX_BIGINT_CHARACTERS {
                Self::report_scanner_error(
                    this,
                    &ScannerLocation::with_b(start_pos, Self::source_pos(this)),
                    MessageTemplate::BigIntTooBig,
                );
                return TokenValue::Illegal;
            }
            is_bigint = true;
            Self::advance_no_capture_raw(this);
        } else if ascii_alpha_to_lower((*this).c0) == b'e' as i32 {
            // scan exponent, if any
            if !Self::is_decimal_number_kind(this, kind) {
                return TokenValue::Illegal;
            }
            // scan exponent
            Self::add_literal_char_advance(this);
            if !Self::scan_signed_integer(this) {
                return TokenValue::Illegal;
            }
        }
        // The source character immediately following a numeric literal must
        // not be an identifier start or a decimal digit; see ECMA-262
        // section 7.8.3, page 17 (note that we read only one decimal digit
        // if the value is 0).
        if is_decimal_digit((*this).c0) || is_identifier_start((*this).c0) {
            return TokenValue::Illegal;
        }
        if matches!(kind, NumberKind::DECIMAL_WITH_LEADING_ZERO) {
            (*this).octal_pos = ScannerLocation::with_b(start_pos, Self::source_pos(this));
            (*this).octal_message = MessageTemplate::StrictDecimalWithLeadingZero;
        }
        (*Self::next(this)).number_kind = kind;
        if is_bigint { TokenValue::BigInt } else { TokenValue::Number }
    }
}

/// Check that the literal is within our limits for BigInt length.
/// For simplicity, use 4 bits per character to calculate the maximum
/// allowed literal length.
pub const MAX_BIGINT_CHARACTERS: i32 = (BigIntBase::MAX_BITS / 4) as i32;

impl Scanner {
    /// Decodes a Unicode escape-sequence which is part of an identifier.
    /// If the escape sequence cannot be decoded the result is BAD_CHAR.
    pub unsafe fn scan_identifier_unicode_escape(this: *mut Self) -> u32 {
        Self::advance_no_capture_raw(this);
        if (*this).c0 != b'u' as u32 {
            return Self::invalid();
        }
        Self::advance_no_capture_raw(this);
        Self::scan_unicode_escape::<false>(this)
    }

    pub unsafe fn scan_identifier_or_keyword_inner_slow(
        this: *mut Self,
        mut escaped: bool,
        mut can_be_keyword: bool,
    ) -> TokenValue {
        loop {
            if (*this).c0 == 92 {
                escaped = true;
                let c = Self::scan_identifier_unicode_escape(this);
                // Only allow legal identifier part characters.
                // TODO(verwaest): Make this true.
                // DCHECK(!is_identifier_part('\'));
                if c == 92 || !is_identifier_part(c) {
                    return TokenValue::Illegal;
                }
                can_be_keyword = can_be_keyword && char_can_be_keyword(c);
                Self::add_literal_char(this, c);
            } else if is_identifier_part((*this).c0)
                || (Self::combine_surrogate_pair(this) && is_identifier_part((*this).c0))
            {
                can_be_keyword = can_be_keyword && char_can_be_keyword((*this).c0);
                Self::add_literal_char_advance(this);
            } else {
                break;
            }
        }
        if can_be_keyword && LiteralBuffer::is_one_byte(&raw const (*Self::next(this)).literal_chars) {
            let chars = LiteralBuffer::one_byte_literal(&raw const (*Self::next(this)).literal_chars);
            let token = keyword_or_identifier_token(chars.begin(), chars.length());
            if !escaped {
                return token;
            }
            if is_in_range_token_value(token, TokenValue::Identifier, TokenValue::Async) {
                return TokenValue::Identifier;
            }
            if is_in_range_token_value(token, TokenValue::Await, TokenValue::Yield) {
                return token;
            }
            const { assert!(TokenValue::Let as i32 + 1 == TokenValue::Static as i32) };
            const { assert!(TokenValue::Static as i32 + 1 == TokenValue::FutureStrictReservedWord as i32) };
            if is_in_range_token_value(token, TokenValue::Let, TokenValue::FutureStrictReservedWord) {
                return TokenValue::EscapedStrictReservedWord;
            }
            return TokenValue::EscapedKeyword;
        }
        TokenValue::Identifier
    }

    /// Scans the input as a regular expression pattern, next token must be /(=).
    /// Returns true if a pattern is scanned.
    pub unsafe fn scan_regexp_pattern(this: *mut Self) -> bool {
        // Scan: ('/' | '/=') RegularExpressionBody '/' RegularExpressionFlags
        let mut in_character_class = false;
        // Scan regular expression body: According to ECMA-262, 3rd, 7.8.5,
        // the scanner should pass uninterpreted bodies to the RegExp
        // constructor.
        LiteralBuffer::start(&raw mut (*Self::next(this)).literal_chars);
        if matches!((*Self::next(this)).token, TokenValue::AssignDiv) {
            Self::add_literal_char_i8(this, b'=' as i8);
        }
        while (*this).c0 != b'/' as u32 || in_character_class {
            if (*this).c0 == Self::END_OF_INPUT || is_line_terminator((*this).c0) {
                return false;
            }
            if (*this).c0 == 92 {
                // Escape sequence.
                Self::add_literal_char_advance(this);
                if (*this).c0 == Self::END_OF_INPUT || is_line_terminator((*this).c0) {
                    return false;
                }
                Self::add_literal_char_advance(this);
                // If the escape allows more characters, i.e., \x??, \u????, or \c?,
                // only "safe" characters are allowed (letters, digits, underscore),
                // otherwise the escape isn't valid and the invalid character has
                // its normal meaning. I.e., we can just continue scanning without
                // worrying whether the following characters are part of the escape
                // or not, since any '/', '\\' or '[' is guaranteed to not be part
                // of the escape sequence.
            } else {
                // Unescaped character.
                if (*this).c0 == b'[' as u32 {
                    in_character_class = true;
                }
                if (*this).c0 == b']' as u32 {
                    in_character_class = false;
                }
                Self::add_literal_char_advance(this);
            }
        }
        Self::advance_no_capture_raw(this); // consume '/'
        (*Self::next(this)).token = TokenValue::RegExpLiteral;
        true
    }

    /// Scans the input as regular expression flags. Returns the flags on success.
    pub unsafe fn scan_regexp_flags(this: *mut Self) -> optional<FlagsPropertyHandlerFlags> {
        let mut flags = FlagsPropertyHandlerFlags::new_2();
        LiteralBuffer::start(&raw mut (*Self::next(this)).literal_chars);
        while is_identifier_part((*this).c0) {
            let mut maybe_flag = JSRegExp::flag_from_char((*this).c0 as i8);
            if !maybe_flag.base.base.base.base.base.has_value() {
                return optional::new();
            }
            let flag = *optional::<i32>::value_mut(&raw mut maybe_flag);
            if bitand_4::<Flag, i32>(flags, flag).to_i32() != 0 {
                return optional::new();
            }
            Self::add_literal_char_advance(this);
            FlagsPropertyHandlerFlags::bitor_assign(&raw mut flags, flag);
        }
        (*Self::next(this)).location.end_pos = Self::source_pos(this);
        optional::from_v(flags)
    }

    pub unsafe fn current_symbol(this: *const Self, ast_value_factory: *mut AstValueFactory) -> *const AstRawString {
        if Self::is_literal_one_byte(this) {
            return AstValueFactory::get_one_byte_string(ast_value_factory, Self::literal_one_byte_string(this));
        }
        AstValueFactory::get_two_byte_string(ast_value_factory, Self::literal_two_byte_string(this))
    }

    pub unsafe fn next_symbol(this: *const Self, ast_value_factory: *mut AstValueFactory) -> *const AstRawString {
        if Self::is_next_literal_one_byte(this) {
            return AstValueFactory::get_one_byte_string(ast_value_factory, Self::next_literal_one_byte_string(this));
        }
        AstValueFactory::get_two_byte_string(ast_value_factory, Self::next_literal_two_byte_string(this))
    }

    pub unsafe fn current_raw_symbol(
        this: *const Self,
        ast_value_factory: *mut AstValueFactory,
    ) -> *const AstRawString {
        if Self::is_raw_literal_one_byte(this) {
            return AstValueFactory::get_one_byte_string(ast_value_factory, Self::raw_literal_one_byte_string(this));
        }
        AstValueFactory::get_two_byte_string(ast_value_factory, Self::raw_literal_two_byte_string(this))
    }

    pub unsafe fn double_value(this: *mut Self) -> f64 {
        match (*Self::current(this)).number_kind {
            NumberKind::IMPLICIT_OCTAL => implicit_octal_string_to_double(Self::literal_one_byte_string(this)),
            NumberKind::BINARY => binary_string_to_double(Self::literal_one_byte_string(this)),
            NumberKind::OCTAL => octal_string_to_double(Self::literal_one_byte_string(this)),
            NumberKind::HEX => hex_string_to_double(Self::literal_one_byte_string(this)),
            NumberKind::DECIMAL | NumberKind::DECIMAL_WITH_LEADING_ZERO => {
                string_to_double_u8(Self::literal_one_byte_string(this), ConversionFlag::NO_CONVERSION_FLAG, 0.0)
            }
        }
    }

    pub unsafe fn current_literal_as_c_string(this: *const Self, zone: *mut Zone) -> *const i8 {
        let vector = Self::literal_one_byte_string(this);
        let length = vector.length();
        let buffer = Zone::allocate_array_2::<i8>(zone, length.wrapping_add(1) as usize);
        rt::memcpy(buffer as *mut rt::c_void, vector.begin() as *const rt::c_void, length as usize);
        *buffer.offset(length as isize) = 0;
        buffer
    }

    /// Seek to the next token at the given position.
    pub unsafe fn seek_next(this: *mut Self, position: usize) {
        // Use with care: This cleanly resets most, but not all scanner state.
        // TODO(vogelheim): Fix this, or at least DCHECK the relevant conditions.

        // To re-scan from a given character position, we need to:
        // 1, Reset the current, next and next_next tokens
        //    (next + next_next will be overwrittem by Next(),
        //     current will remain unchanged, so overwrite it fully.)
        for token in rt::each_in(&raw mut (*this).token_storage) {
            (*token).token = TokenValue::Uninitialized;
            (*token).invalid_template_escape_message = MessageTemplate::None;
        }
        // 2, reset the source to the desired position,
        Utf16CharacterStream::seek((*this).source, position);
        // 3, re-scan, by scanning the look-ahead char + 1 token (next).
        (*this).c0 = Utf16CharacterStream::advance((*this).source);
        (*Self::next(this)).after_line_terminator = false;
        Self::scan(this);
    }
}
