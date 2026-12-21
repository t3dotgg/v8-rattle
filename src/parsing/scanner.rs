// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/scanner-inl.h, src/parsing/scanner.cc, src/parsing/scanner.h

use crate::imports::strncmp;
use crate::lib::algorithm::{find_if_3, find_if_u16};
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::optional::optional_3;
use crate::lib::vector::vector;
use crate::src::ast::ast_value_factory::{AstRawString, AstValueFactory};
use crate::src::base::bounds::{is_in_range_number_kind, is_in_range_token_value};
use crate::src::base::flags::{Flags, bitand_4};
use crate::src::base::logging::{check_ge, unreachable};
use crate::src::base::strings::hex_value;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{Vector, static_one_byte_vector};
use crate::src::base::vlq_base64::vlq_base64_decode;
use crate::src::common::message_template::MessageTemplate;
use crate::src::copies::base::bits::count_trailing_zeros_non_zero_u32;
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
use crate::src::strings::char_predicates::{
    ascii_alpha_to_lower, is_binary_digit, is_carriage_return, is_decimal_digit, is_hex_digit, is_identifier_part,
    is_identifier_start, is_line_feed, is_non_octal_decimal_digit, is_octal_digit, is_white_space,
    is_white_space_or_line_terminator,
};
use crate::src::strings::unicode::{Utf16, is_line_terminator, is_string_literal_line_terminator};
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::test_::unittests::parser::scanner_streams_unittest::{
    ScannerStreamsTestAdvanceMatchAdvanceUntilTestTestBodyClosure,
    ScannerStreamsTestUtf8AdvanceUntilOverChunkBoundariesTestTestBodyClosure,
    ScannerStreamsTestUtf8AdvanceUntilTestTestBodyClosure,
};

/// ---------------------------------------------------------------------
/// Buffered stream of UTF-16 code units, using an internal UTF-16 buffer.
/// A code unit is a 16 bit value representing either a 16 bit code point
/// or one part of a surrogate pair that make a single 21 bit code point.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Utf16CharacterStream {
    pub vptr: Ptr<rt::Table>,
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
    pub buffer_start: Ptr<u16>,
    pub buffer_cursor: Ptr<u16>,
    pub buffer_end: Ptr<u16>,
    pub buffer_pos: usize,
    pub runtime_call_stats: Ptr<RuntimeCallStats>,
    pub has_parser_error: bool,
}

impl Utf16CharacterStream {
    pub const END_OF_INPUT: u32 = u32::MAX;

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<Utf16CharacterStreamVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline(always)]
    pub unsafe fn set_parser_error(&self) {
        // source_pos() returns one previous position of the cursor.
        // Offset 1 cancels this out and makes it return exactly buffer_end.
        self.m().buffer_cursor = self.buffer_end.add(1);
        self.m().has_parser_error = true;
    }

    #[inline(always)]
    pub unsafe fn reset_parser_error_flag(&self) { self.m().has_parser_error = false; }

    #[inline(always)]
    pub unsafe fn has_parser_error(&self) -> bool { self.has_parser_error }

    #[inline]
    pub unsafe fn peek(&self) -> u32 {
        if self.buffer_cursor < self.buffer_end {
            *self.buffer_cursor as u32
        } else if self.read_block_checked(self.pos()) {
            *self.buffer_cursor as u32
        } else {
            Self::END_OF_INPUT
        }
    }

    /// Returns and advances past the next UTF-16 code unit in the input
    /// stream. If there are no more code units it returns END_OF_INPUT.
    #[inline]
    pub unsafe fn advance(&self) -> u32 {
        let result = self.peek();
        self.m().buffer_cursor = self.buffer_cursor.add(1);
        result
    }

    /// Returns and advances past the next UTF-16 code unit in the input stream
    /// that meets the checks requirement. If there are no more code units it
    /// returns END_OF_INPUT.
    #[inline(always)]
    pub unsafe fn advance_until<FunctionType: Copy>(&self, mut check: FunctionType) -> u32
    where
        FindWithClosure<FunctionType>: Call,
    {
        self.advance_to_find_with_closure(Self::find_with(check.p()), |_: Ptr<u16>, _: Ptr<u16>| {})
    }

    /// The same with {find}(start, end), which returns the first code unit that
    /// meets the requirement, or {end}.
    #[inline(always)]
    pub unsafe fn advance_to(
        &self,
        find: impl Fn(Ptr<u16>, Ptr<u16>) -> Ptr<u16> + Copy,
        on_range: impl Fn(Ptr<u16>, Ptr<u16>) + Copy,
    ) -> u32 {
        loop {
            let range_start = self.buffer_cursor;
            let next_cursor_pos: Ptr<u16> = find(range_start, self.buffer_end);
            if next_cursor_pos == self.buffer_end {
                self.m().buffer_cursor = self.buffer_end;
                if !self.read_block_checked(self.pos()) {
                    self.m().buffer_cursor = self.buffer_cursor.add(1);
                    return Self::END_OF_INPUT;
                }
            } else {
                self.m().buffer_cursor = next_cursor_pos.add(1);
                return *next_cursor_pos as u32;
            }
        }
    }

    #[inline(always)]
    pub unsafe fn advance_to_closure(
        &self,
        find: impl Fn(Ptr<u16>, Ptr<u16>) -> Ptr<u16> + Copy,
        on_range: impl Fn(Ptr<u16>, Ptr<u16>) + Copy,
    ) -> u32 {
        loop {
            let range_start = self.buffer_cursor;
            let next_cursor_pos: Ptr<u16> = find(range_start, self.buffer_end);
            if next_cursor_pos != range_start {
                on_range(range_start, next_cursor_pos);
            }
            if next_cursor_pos == self.buffer_end {
                self.m().buffer_cursor = self.buffer_end;
                if !self.read_block_checked(self.pos()) {
                    self.m().buffer_cursor = self.buffer_cursor.add(1);
                    return Self::END_OF_INPUT;
                }
            } else {
                self.m().buffer_cursor = next_cursor_pos.add(1);
                return *next_cursor_pos as u32;
            }
        }
    }

    #[inline(always)]
    pub unsafe fn advance_to_find_with_closure<T: Copy>(
        &self,
        find: FindWithClosure<T>,
        on_range: impl Fn(Ptr<u16>, Ptr<u16>) + Copy,
    ) -> u32
    where
        FindWithClosure<T>: Call,
    {
        loop {
            let range_start = self.buffer_cursor;
            let next_cursor_pos = <FindWithClosure<T> as Call>::call(&find, range_start, self.buffer_end);
            if next_cursor_pos == self.buffer_end {
                self.m().buffer_cursor = self.buffer_end;
                if !self.read_block_checked(self.pos()) {
                    self.m().buffer_cursor = self.buffer_cursor.add(1);
                    return Self::END_OF_INPUT;
                }
            } else {
                self.m().buffer_cursor = next_cursor_pos.add(1);
                return *next_cursor_pos as u32;
            }
        }
    }

    #[inline(always)]
    pub unsafe fn find_with<FunctionType: Copy>(check: Ptr<FunctionType>) -> FindWithClosure<FunctionType> {
        FindWithClosure::<FunctionType> { check }
    }

    /// Like advance_until, but additionally reports each contiguous range of
    /// skipped-over (i.e. {check} returned false) code units via
    /// {on_range}(start, end) before the underlying buffer is refilled and
    /// before returning. The code unit that terminated the scan is not part of
    /// the range. This lets callers bulk-process consumed characters instead of
    /// handling them one by one inside {check}.
    #[inline(always)]
    pub unsafe fn advance_until_range(
        &self,
        mut check: ScanIdentifierOrKeywordInnerClosure,
        on_range: impl Fn(Ptr<u16>, Ptr<u16>) + Copy,
    ) -> u32 {
        self.advance_to_find_with_closure_2(Self::find_with(check.p()), on_range)
    }

    #[inline(always)]
    pub unsafe fn advance_to_find_with_closure_2(
        &self,
        find: FindWithClosure<ScanIdentifierOrKeywordInnerClosure>,
        on_range: impl Fn(Ptr<u16>, Ptr<u16>) + Copy,
    ) -> u32 {
        loop {
            let range_start = self.buffer_cursor;
            let next_cursor_pos = find.call(range_start, self.buffer_end);
            if next_cursor_pos != range_start {
                on_range(range_start, next_cursor_pos);
            }
            if next_cursor_pos == self.buffer_end {
                self.m().buffer_cursor = self.buffer_end;
                if !self.read_block_checked(self.pos()) {
                    self.m().buffer_cursor = self.buffer_cursor.add(1);
                    return Self::END_OF_INPUT;
                }
            } else {
                self.m().buffer_cursor = next_cursor_pos.add(1);
                return *next_cursor_pos as u32;
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindWithClosure<FunctionType> {
    pub check: Ptr<FunctionType>,
}

impl FindWithClosure<ScanIdentifierOrKeywordInnerClosure> {
    #[inline]
    pub unsafe fn call(&self, start: Ptr<u16>, end: Ptr<u16>) -> Ptr<u16> {
        find_if_3(start, end, move |raw_c0_: u16| -> bool {
            let c0_ = raw_c0_ as u32;
            self.check.call(c0_)
        })
    }
}

impl FindWithClosure<SkipWhiteSpaceClosure> {
    #[inline]
    pub unsafe fn call(&self, start: Ptr<u16>, end: Ptr<u16>) -> Ptr<u16> {
        find_if_3(start, end, move |raw_c0_: u16| -> bool {
            let c0_ = raw_c0_ as u32;
            self.check.call(c0_)
        })
    }
}

impl FindWithClosure<ScannerSkipMultiLineCommentClosure> {
    #[inline]
    pub unsafe fn call(&self, start: Ptr<u16>, end: Ptr<u16>) -> Ptr<u16> {
        find_if_u16(start, end, move |raw_c0_: u16| -> bool {
            let c0_ = raw_c0_ as u32;
            self.check.call(c0_)
        })
    }
}

impl Utf16CharacterStream {
    /// Go back one by one character in the input stream.
    /// This undoes the most recent Advance().
    #[inline]
    pub unsafe fn back(&self) {
        // The common case - if the previous character is within
        // buffer_start .. buffer_end will be handles locally.
        // Otherwise, a new block is requested.
        if self.buffer_cursor > self.buffer_start {
            self.m().buffer_cursor = self.buffer_cursor.sub(1);
        } else {
            self.read_block_checked(self.pos().wrapping_sub(1));
        }
    }

    #[inline]
    pub unsafe fn pos(&self) -> usize {
        self.buffer_pos.wrapping_add(rt::ptr_diff(self.buffer_cursor, self.buffer_start) as usize)
    }

    #[inline]
    pub unsafe fn seek(&self, pos: usize) {
        if pos >= self.buffer_pos
            && pos < self.buffer_pos.wrapping_add(rt::ptr_diff(self.buffer_end, self.buffer_start) as usize)
        {
            self.m().buffer_cursor = self.buffer_start.add(pos.wrapping_sub(self.buffer_pos));
        } else {
            self.read_block_checked(pos);
        }
    }

    /// Returns true if the stream could access the V8 heap after construction.
    #[inline]
    pub unsafe fn can_be_cloned_for_parallel_access(&self) -> bool { self.can_be_cloned() && !self.can_access_heap() }

    /// Returns true if the stream can be cloned with Clone.
    /// TODO(rmcilroy): Remove this once ChunkedStreams can be cloned.
    #[inline(always)]
    pub unsafe fn can_be_cloned(&self) -> bool {
        ((*self.p().cast::<Ptr<Utf16CharacterStreamVtable>>()).can_be_cloned)(self.p().raw())
    }

    /// Clones the character stream to enable another independent scanner to access
    /// the same underlying stream.
    #[inline(always)]
    pub unsafe fn clone(&self) -> unique_ptr<Self, default_delete<Self>> {
        ((*self.p().cast::<Ptr<Utf16CharacterStreamVtable>>()).clone)(self.p().raw())
    }

    /// Returns true if the stream could access the V8 heap after construction.
    #[inline(always)]
    pub unsafe fn can_access_heap(&self) -> bool {
        ((*self.p().cast::<Ptr<Utf16CharacterStreamVtable>>()).can_access_heap)(self.p().raw())
    }

    #[inline]
    pub unsafe fn runtime_call_stats(&self) -> Ptr<RuntimeCallStats> { self.runtime_call_stats }

    #[inline]
    pub unsafe fn set_runtime_call_stats(&self, runtime_call_stats: Ptr<RuntimeCallStats>) {
        self.m().runtime_call_stats = runtime_call_stats;
    }

    #[inline]
    pub unsafe fn with_buffer_start(
        buffer_start: Ptr<u16>,
        buffer_cursor: Ptr<u16>,
        buffer_end: Ptr<u16>,
        buffer_pos: usize,
    ) -> Self {
        Self {
            vptr: Ptr::new(rt::table!(UTF16_CHARACTER_STREAM_VTABLE)),
            buffer_start,
            buffer_cursor,
            buffer_end,
            buffer_pos,
            runtime_call_stats: Ptr::null(),
            has_parser_error: false,
        }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self::with_buffer_start(Ptr::null(), Ptr::null(), Ptr::null(), 0) }

    #[inline]
    pub unsafe fn read_block_checked(&self, position: usize) -> bool {
        // The callers of this method (Back/Back2/Seek) should handle the easy
        // case (seeking within the current buffer), and we should only get here
        // if we actually require new data.
        // (This is really an efficiency check, not a correctness invariant.)
        rt::dcheck!(
            position < self.buffer_pos
                || position >= self.buffer_pos.wrapping_add(rt::ptr_diff(self.buffer_end, self.buffer_start) as usize)
        );
        let success = !self.has_parser_error() && self.read_block(position);
        // Post-conditions: 1, We should always be at the right position.
        //                  2, Cursor should be inside the buffer.
        //                  3, We should have more characters available iff success.
        rt::dcheck!(self.pos() == position);
        rt::dcheck!(self.buffer_cursor <= self.buffer_end);
        rt::dcheck!(self.buffer_start <= self.buffer_cursor);
        rt::dcheck!(success == (self.buffer_cursor < self.buffer_end));
        success
    }

    /// Read more data, and update buffer*_ to point to it.
    /// Returns true if more data was available.
    ///
    /// read_block(position) may modify any of the buffer*_ members, but must make
    /// sure that the result of pos() becomes |position|.
    ///
    /// Examples:
    /// - a stream could either fill a separate buffer. Then buffer_start and
    ///   buffer_cursor would point to the beginning of the buffer, and
    ///   buffer_pos would be the old pos().
    /// - a stream with existing buffer chunks would set buffer_start and
    ///   buffer_end to cover the full chunk, and then buffer_cursor would
    ///   point into the middle of the buffer, while buffer_pos would describe
    ///   the start of the buffer.
    #[inline(always)]
    pub unsafe fn read_block(&self, position: usize) -> bool {
        ((*self.p().cast::<Ptr<Utf16CharacterStreamVtable>>()).read_block)(self.p().raw(), position)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Utf16CharacterStreamVtable {
    pub destroy: unsafe fn(*mut Utf16CharacterStream),
    pub delete: unsafe fn(*mut Utf16CharacterStream),
    pub can_be_cloned: unsafe fn(*const Utf16CharacterStream) -> bool,
    pub clone: unsafe fn(
        *const Utf16CharacterStream,
    ) -> unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>,
    pub can_access_heap: unsafe fn(*const Utf16CharacterStream) -> bool,
    pub read_block: unsafe fn(*mut Utf16CharacterStream, usize) -> bool,
}

pub static UTF16_CHARACTER_STREAM_VTABLE: rt::Const<(rt::VTable<Utf16CharacterStreamVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Utf16CharacterStreamVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            can_be_cloned: |p0| rt::pure_virtual(),
            clone: |p0| rt::pure_virtual(),
            can_access_heap: |p0| rt::pure_virtual(),
            read_block: |p0, p1| rt::pure_virtual(),
        },
    },));

pub trait Call: Sized {
    unsafe fn call(&self, start: Ptr<u16>, end: Ptr<u16>) -> Ptr<u16>;
}

rt::forward!(FindWithClosure<SkipWhiteSpaceClosure> as Call: call(&self, start: Ptr<u16>, end: Ptr<u16>) -> Ptr<u16> = Self::call);
rt::forward!(FindWithClosure<ScannerSkipMultiLineCommentClosure> as Call: call(&self, start: Ptr<u16>, end: Ptr<u16>) -> Ptr<u16> = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(FindWithClosure<ScannerStreamsTestUtf8AdvanceUntilTestTestBodyClosure> as Call: call(&self, start: Ptr<u16>, end: Ptr<u16>) -> Ptr<u16> = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(FindWithClosure<ScannerStreamsTestAdvanceMatchAdvanceUntilTestTestBodyClosure> as Call: call(&self, start: Ptr<u16>, end: Ptr<u16>) -> Ptr<u16> = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(FindWithClosure<ScannerStreamsTestUtf8AdvanceUntilOverChunkBoundariesTestTestBodyClosure> as Call: call(&self, start: Ptr<u16>, end: Ptr<u16>) -> Ptr<u16> = Self::call);

// ----------------------------------------------------------------------------
// JavaScript Scanner.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scanner {
    pub flags: UnoptimizedCompileFlags,
    /// desc for current token (as returned by Next())
    pub current: Ptr<TokenDesc>,
    /// desc for next token (one token look-ahead)
    pub next: Ptr<TokenDesc>,
    /// desc for the token after next (after peek())
    pub next_next: Ptr<TokenDesc>,
    /// desc for the token after next of next (after
    /// peek_ahead())
    pub next_next_next: Ptr<TokenDesc>,
    /// Input stream. Must be initialized to an Utf16CharacterStream.
    pub source: Ptr<Utf16CharacterStream>,
    /// One Unicode character look-ahead; c0 < 0 at the end of the input.
    pub c0: u32,
    pub token_storage: [TokenDesc; 4],
    /// Whether this scanner encountered an HTML comment.
    pub found_html_comment: bool,
    pub has_special_comments: bool,
    pub debug_magic_comment_locations: DebugMagicCommentLocations,
    pub saw_source_mapping_url_magic_comment_at_sign: bool,
    pub saw_magic_comment_compile_hints_all: bool,
    pub saw_non_comment: bool,
    pub per_function_compile_hint_positions: vector<i32, allocator<i32>>,
    pub per_function_compile_hint_positions_idx: usize,
    /// Last-seen positions of potentially problematic tokens.
    pub octal_pos: ScannerLocation,
    pub octal_message: MessageTemplate,
    pub scanner_error: MessageTemplate,
    pub scanner_error_location: ScannerLocation,
}

impl Scanner {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.per_function_compile_hint_positions.destroy();
        rt::destroy_array(self.token_storage.p().cast::<TokenDesc>(), rt::len(self.token_storage.p()));
    }
}

/// Scoped helper for a re-settable bookmark.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BookmarkScope {
    pub scanner: Ptr<Scanner>,
    pub bookmark: usize,
    pub had_parser_error: bool,
}

impl BookmarkScope {
    #[inline]
    // DCHECK_NOT_NULL(scanner);
    pub unsafe fn new(scanner: Ptr<Scanner>) -> Self {
        Self { scanner, bookmark: *NO_BOOKMARK.p(), had_parser_error: scanner.has_parser_error() }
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
    pub unsafe fn with_beg_pos(b: i32, e: i32) -> Self { Self { beg_pos: b, end_pos: e } }

    #[inline]
    pub unsafe fn new() -> Self { Self { beg_pos: 0, end_pos: 0 } }

    #[inline]
    pub unsafe fn length(self) -> i32 { self.end_pos.wrapping_sub(self.beg_pos) }

    #[inline]
    pub unsafe fn is_valid(self) -> bool { self.beg_pos >= 0 && self.beg_pos <= self.end_pos }

    #[inline]
    pub unsafe fn invalid() -> Self { Self::with_beg_pos(-1, -1) }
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
    unsafe fn destroy(this: *mut TokenDesc) { TokenDesc::destroy(&*this) }
}

impl Scanner {
    /// Sets the Scanner into an error state to stop further scanning and terminate
    /// the parsing by only returning Illegal tokens after that.
    #[inline(always)]
    pub unsafe fn set_parser_error(&self) {
        if !self.has_parser_error() {
            self.m().c0 = Self::END_OF_INPUT;
            self.source.set_parser_error();
            for desc in rt::each_in(self.token_storage.p()) {
                if !matches!(desc.token, TokenValue::Uninitialized) {
                    desc.m().token = TokenValue::Illegal;
                }
            }
        }
    }

    #[inline(always)]
    pub unsafe fn reset_parser_error_flag(&self) { self.source.reset_parser_error_flag(); }

    #[inline(always)]
    pub unsafe fn has_parser_error(&self) -> bool { self.source.has_parser_error() }

    /// -1 is outside of the range of any real source code.
    pub const END_OF_INPUT: u32 = Utf16CharacterStream::END_OF_INPUT;

    pub const INVALID_SEQUENCE: u32 = u32::MAX;

    #[inline]
    pub unsafe fn invalid() -> u32 { Self::INVALID_SEQUENCE }

    /// Checks the character after peek(); declines if lookahead is buffered.
    #[inline]
    pub unsafe fn has_immediate_comma_or_right_bracket(&self) -> bool {
        matches!(self.next_next().token, TokenValue::Uninitialized)
            && (self.c0 == b',' as u32 || self.c0 == b']' as u32)
    }

    /// Returns the current token again.
    #[inline]
    pub unsafe fn current_token(&self) -> TokenValue { self.current().token }

    /// Returns the location information for the current token
    /// (the token last returned by Next()).
    #[inline]
    pub unsafe fn location(&self) -> Ptr<ScannerLocation> { self.current().location.p() }

    /// This error is specifically an invalid hex or unicode escape sequence.
    #[inline]
    pub unsafe fn has_error(&self) -> bool { !matches!(self.scanner_error, MessageTemplate::None) }

    #[inline]
    pub unsafe fn error(&self) -> MessageTemplate { self.scanner_error }

    #[inline]
    pub unsafe fn error_location(&self) -> Ptr<ScannerLocation> { self.scanner_error_location.p() }

    #[inline]
    pub unsafe fn has_invalid_template_escape(&self) -> bool {
        !matches!(self.current().invalid_template_escape_message, MessageTemplate::None)
    }

    #[inline]
    // DCHECK(has_invalid_template_escape());
    pub unsafe fn invalid_template_escape_message(&self) -> MessageTemplate {
        self.current().invalid_template_escape_message
    }

    #[inline]
    pub unsafe fn clear_invalid_template_escape_message(&self) {
        rt::dcheck!(self.has_invalid_template_escape());
        self.current.m().invalid_template_escape_message = MessageTemplate::None;
    }

    #[inline]
    // DCHECK(has_invalid_template_escape());
    pub unsafe fn invalid_template_escape_location(&self) -> ScannerLocation {
        self.current().invalid_template_escape_location
    }

    // Similar functions for the upcoming token.

    /// One token look-ahead (past the token returned by Next()).
    #[inline]
    pub unsafe fn peek(&self) -> TokenValue { self.next().token }

    #[inline]
    pub unsafe fn peek_location(&self) -> Ptr<ScannerLocation> { self.next().location.p() }

    /// Only valid after peek_ahead().
    #[inline]
    // DCHECK_NE(next_next().token, Token::Uninitialized);
    pub unsafe fn peek_ahead_location(&self) -> Ptr<ScannerLocation> { self.next_next().location.p() }

    #[inline]
    pub unsafe fn literal_contains_escapes(&self) -> bool { Self::literal_contains_escapes_with_token(self.current()) }

    #[inline]
    pub unsafe fn next_literal_contains_escapes(&self) -> bool {
        Self::literal_contains_escapes_with_token(self.next())
    }

    #[inline]
    pub unsafe fn bigint_literal(&self) -> Vector<u8> { self.literal_one_byte_string() }

    #[inline]
    pub unsafe fn next_literal_exactly_equals(&self, s: Ptr<[i8; 11]>) -> bool {
        // DCHECK(next().CanAccessLiteral());
        // The length of the token is used to make sure the literal equals without
        // taking escape sequences (e.g., "use \x73trict") or line continuations
        // (e.g., "use \(newline) strict") into account.
        if !self.is_next_literal_one_byte() {
            return false;
        }
        if self.peek_location().length() as usize != 11 + 1 {
            return false;
        }
        let next = self.next_literal_one_byte_string();
        let chars = next.begin().cast::<i8>();
        next.length() as usize == 11 - 1 && strncmp(s.raw() as *const i8, chars.raw(), 11 - 1) == 0
    }

    #[inline]
    pub unsafe fn current_literal_equals(&self, s: Ptr<[i8; 10]>) -> bool {
        // DCHECK(current().CanAccessLiteral());
        if !self.is_literal_one_byte() {
            return false;
        }
        let current = self.literal_one_byte_string();
        let chars = current.begin().cast::<i8>();
        current.length() as usize == 10 - 1 && strncmp(s.raw() as *const i8, chars.raw(), 10 - 1) == 0
    }

    /// Returns the location of the last seen octal literal.
    #[inline]
    pub unsafe fn octal_position(&self) -> ScannerLocation { self.octal_pos }

    #[inline]
    pub unsafe fn clear_octal_position(&self) {
        self.m().octal_pos = ScannerLocation::invalid();
        self.m().octal_message = MessageTemplate::None;
    }

    #[inline]
    pub unsafe fn octal_message(&self) -> MessageTemplate { self.octal_message }

    /// Returns the value of the last smi that was scanned.
    #[inline]
    pub unsafe fn smi_value(&self) -> u32 { self.current().smi_value }

    /// Returns true if there was a line terminator before the peek'ed token,
    /// possibly inside a multi-line comment.
    #[inline]
    pub unsafe fn has_line_terminator_before_next(&self) -> bool { self.next().after_line_terminator }

    #[inline]
    pub unsafe fn has_line_terminator_after_next(&self) -> bool {
        self.peek_ahead();
        self.next_next().after_line_terminator
    }

    #[inline]
    pub unsafe fn has_line_terminator_after_next_next(&self) -> bool {
        self.peek_ahead_ahead();
        self.next_next_next().after_line_terminator
    }

    /// Scans the input as a template literal
    #[inline]
    // DCHECK_EQ(next().token, Token::RightBrace);
    // DCHECK_EQ(source_pos() - 1, next().location.beg_pos);
    pub unsafe fn scan_template_continuation(&self) -> TokenValue { self.scan_template_span() }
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
    pub unsafe fn debug_magic_comment_locations(&self) -> Ptr<DebugMagicCommentLocations> {
        self.debug_magic_comment_locations.p()
    }

    #[inline]
    pub unsafe fn saw_source_mapping_url_magic_comment_at_sign(&self) -> bool {
        self.saw_source_mapping_url_magic_comment_at_sign
    }

    #[inline]
    pub unsafe fn saw_magic_comment_compile_hints_all(&self) -> bool { self.saw_magic_comment_compile_hints_all }

    #[inline]
    pub unsafe fn found_html_comment(&self) -> bool { self.found_html_comment }

    /// Whether there were HTML comments or magic comments, which mean something
    /// for the whole script, since the last call of forget_special_comments().
    #[inline]
    pub unsafe fn has_special_comments(&self) -> bool { self.has_special_comments }

    #[inline]
    pub unsafe fn forget_special_comments(&self) { self.m().has_special_comments = false; }

    #[inline]
    pub unsafe fn stream(&self) -> Ptr<Utf16CharacterStream> { self.source }
}

impl TokenDesc {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            location: ScannerLocation::with_beg_pos(0, 0),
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
    pub unsafe fn destroy(&self) {
        self.raw_literal_chars.destroy();
        self.literal_chars.destroy();
    }
}

impl Scanner {
    #[inline]
    pub unsafe fn is_valid_bigint_kind(&self, kind: NumberKind) -> bool {
        is_in_range_number_kind(kind, NumberKind::BINARY, NumberKind::DECIMAL)
    }

    #[inline]
    pub unsafe fn is_decimal_number_kind(&self, kind: NumberKind) -> bool {
        is_in_range_number_kind(kind, NumberKind::DECIMAL, NumberKind::DECIMAL_WITH_LEADING_ZERO)
    }

    pub const CHARACTER_LOOKAHEAD_BUFFER_SIZE: i32 = 1;

    pub const MAX_ASCII: i32 = 127;

    /// Call this after setting source to the input.
    #[inline]
    pub unsafe fn init(&self) {
        // Set c0 (one character ahead)
        const { assert!(Self::CHARACTER_LOOKAHEAD_BUFFER_SIZE == 1) };
        self.advance_no_capture_raw();
        self.m().current = self.token_storage[0].p();
        self.m().next = self.token_storage[1].p();
        self.m().next_next = self.token_storage[2].p();
        self.m().next_next_next = self.token_storage[3].p();
        self.m().found_html_comment = false;
        self.m().scanner_error = MessageTemplate::None;
    }

    #[inline]
    pub unsafe fn report_scanner_error(&self, location: Ptr<ScannerLocation>, error: MessageTemplate) {
        if self.has_error() {
            return;
        }
        self.m().scanner_error = error;
        self.m().scanner_error_location = *location;
    }

    #[inline]
    pub unsafe fn report_scanner_error_i32(&self, pos: i32, error: MessageTemplate) {
        if self.has_error() {
            return;
        }
        self.m().scanner_error = error;
        self.m().scanner_error_location = ScannerLocation::with_beg_pos(pos, pos.wrapping_add(1));
    }

    #[inline(always)]
    pub unsafe fn add_literal_char(&self, c: u32) { self.next_mut().literal_chars.add_char_u32(c); }

    #[inline(always)]
    pub unsafe fn add_literal_char_i8(&self, c: i8) { self.next_mut().literal_chars.add_char(c); }

    #[inline(always)]
    pub unsafe fn add_raw_literal_char(&self, c: u32) { self.next_mut().raw_literal_chars.add_char_u32(c); }

    #[inline(always)]
    pub unsafe fn add_literal_char_advance(&self) {
        self.add_literal_char(self.c0);
        self.advance_no_capture_raw();
    }

    /// Low-level scanning support.
    #[inline]
    pub unsafe fn advance_no_capture_raw(&self) { self.m().c0 = self.source.advance(); }

    #[inline]
    pub unsafe fn advance_capture_raw(&self) {
        self.add_raw_literal_char(self.c0);
        self.m().c0 = self.source.advance();
    }

    #[inline(always)]
    pub unsafe fn advance_until<FunctionType: Copy>(&self, check: FunctionType)
    where
        FindWithClosure<FunctionType>: Call,
    {
        self.m().c0 = self.source.advance_until(check);
    }

    #[inline(always)]
    pub unsafe fn advance_to_with_on_range_2(
        &self,
        find: impl Fn(Ptr<u16>, Ptr<u16>) -> Ptr<u16> + Copy,
        on_range: impl Fn(Ptr<u16>, Ptr<u16>) + Copy,
    ) {
        self.m().c0 = self.source.advance_to(find, on_range);
    }

    #[inline(always)]
    pub unsafe fn advance_to_with_on_range(
        &self,
        find: impl Fn(Ptr<u16>, Ptr<u16>) -> Ptr<u16> + Copy,
        on_range: impl Fn(Ptr<u16>, Ptr<u16>) + Copy,
    ) {
        self.m().c0 = self.source.advance_to_closure(find, on_range);
    }

    #[inline(always)]
    pub unsafe fn advance_to(&self, find: impl Fn(Ptr<u16>, Ptr<u16>) -> Ptr<u16> + Copy) {
        self.advance_to_with_on_range_2(find, |_: Ptr<u16>, _: Ptr<u16>| {});
    }

    pub unsafe fn scan_hex_number<const CAPTURE_RAW: bool, const N: i32>(&self, expected_length: i32) -> u32
    where
        Self: Advance<CAPTURE_RAW>,
    {
        // DCHECK_LE(expected_length, 4);  // prevent overflow
        let begin = self.source_pos().wrapping_sub(2);
        let mut x: u32 = 0;
        for _ in 0..expected_length {
            let d = hex_value(self.c0);
            if d < 0 {
                self.report_scanner_error(
                    Ptr::to(&mut ScannerLocation::with_beg_pos(
                        begin,
                        begin.wrapping_add(expected_length).wrapping_add(2),
                    )),
                    MessageTemplate::from_raw(N),
                );
                return Self::invalid();
            }
            x = x.wrapping_mul(16).wrapping_add(d as u32);
            <Self as Advance<CAPTURE_RAW>>::advance(self);
        }
        x
    }

    /// Scan a number of any length but not bigger than max_value. For example, the
    /// number can be 000000001, so it's very long in characters but its value is
    /// small.
    pub unsafe fn scan_unlimited_length_hex_number<const CAPTURE_RAW: bool>(&self, max_value: u32, beg_pos: i32) -> u32
    where
        Self: Advance<CAPTURE_RAW>,
    {
        let mut x: u32 = 0;
        let mut d = hex_value(self.c0);
        if d < 0 {
            return Self::invalid();
        }
        while d >= 0 {
            x = x.wrapping_mul(16).wrapping_add(d as u32);
            if x > max_value {
                self.report_scanner_error(
                    Ptr::to(&mut ScannerLocation::with_beg_pos(beg_pos, self.source_pos().wrapping_add(1))),
                    MessageTemplate::UndefinedUnicodeCodePoint,
                );
                return Self::invalid();
            }
            <Self as Advance<CAPTURE_RAW>>::advance(self);
            d = hex_value(self.c0);
        }
        x
    }

    /// Scans octal escape sequence. Also accepts "\0" decimal escape sequence.
    pub unsafe fn scan_octal_escape<const CAPTURE_RAW: bool, const N: i32>(&self, c: u32, length: i32) -> u32
    where
        Self: Advance<CAPTURE_RAW>,
    {
        // DCHECK('0' <= c && c <= '7');
        let mut x = c.wrapping_sub(b'0' as u32);
        let mut i: i32 = 0;
        while i < length {
            let d = self.c0.wrapping_sub(b'0' as u32) as i32;
            if d < 0 || d > 7 {
                break;
            }
            let nx = (x as i32).wrapping_mul(8).wrapping_add(d);
            if nx >= 256 {
                break;
            }
            x = nx as u32;
            <Self as Advance<CAPTURE_RAW>>::advance(self);
            i += 1;
        }
        // Anything except '\0' is an octal escape sequence, illegal in strict mode.
        // Remember the position of octal escape sequences so that an error
        // can be reported later (in strict mode).
        // We don't report the error immediately, because the octal escape can
        // occur before the "use strict" directive.
        if c != b'0' as u32 || i > 0 || is_non_octal_decimal_digit(self.c0) {
            self.m().octal_pos = ScannerLocation::with_beg_pos(
                self.source_pos().wrapping_sub(i).wrapping_sub(1),
                self.source_pos().wrapping_sub(1),
            );
            self.m().octal_message = MessageTemplate::from_raw(N);
        }
        x
    }

    /// Helper for the above functions.
    pub unsafe fn scan_unicode_escape<const CAPTURE_RAW: bool>(&self) -> u32
    where
        Self: Advance<CAPTURE_RAW>,
    {
        // Accept both \uxxxx and \u{xxxxxx}. In the latter case, the number of
        // hex digits between { } is arbitrary. \ and u have already been read.
        if self.c0 == b'{' as u32 {
            let begin = self.source_pos().wrapping_sub(2);
            <Self as Advance<CAPTURE_RAW>>::advance(self);
            let cp = self.scan_unlimited_length_hex_number::<CAPTURE_RAW>(String::MAX_CODE_POINT, begin);
            if cp == Self::INVALID_SEQUENCE || self.c0 != b'}' as u32 {
                self.report_scanner_error_i32(self.source_pos(), MessageTemplate::InvalidUnicodeEscapeSequence);
                return Self::invalid();
            }
            <Self as Advance<CAPTURE_RAW>>::advance(self);
            return cp;
        }
        self.scan_hex_number::<CAPTURE_RAW, { MessageTemplate::InvalidUnicodeEscapeSequence as i32 }>(4)
    }

    #[inline(always)]
    pub unsafe fn advance_until_range(
        &self,
        check: ScanIdentifierOrKeywordInnerClosure,
        on_range: impl Fn(Ptr<u16>, Ptr<u16>) + Copy,
    ) {
        self.m().c0 = self.source.advance_until_range(check, on_range);
    }

    #[inline]
    pub unsafe fn combine_surrogate_pair(&self) -> bool {
        rt::dcheck!(!Utf16::is_lead_surrogate(Self::END_OF_INPUT as i32));
        if Utf16::is_lead_surrogate(self.c0 as i32) {
            let c1 = self.source.advance();
            rt::dcheck!(!Utf16::is_trail_surrogate(Self::END_OF_INPUT as i32));
            if Utf16::is_trail_surrogate(c1 as i32) {
                self.m().c0 = Utf16::combine_surrogate_pair(self.c0, c1) as u32;
                return true;
            }
            self.source.back();
        }
        false
    }

    #[inline]
    pub unsafe fn push_back(&self, ch: u32) {
        // DCHECK(is_invalid(c0) || base::IsInRange(c0, 0u, unibrow::Utf16::MAX_NON_SURROGATE_CHAR_CODE));
        self.source.back();
        self.m().c0 = ch;
    }

    #[inline]
    pub unsafe fn peek_2(&self) -> u32 { self.source.peek() }

    #[inline]
    pub unsafe fn select(&self, tok: TokenValue) -> TokenValue {
        self.advance_no_capture_raw();
        tok
    }

    #[inline]
    pub unsafe fn select_u32(&self, next: u32, then: TokenValue, else_: TokenValue) -> TokenValue {
        self.advance_no_capture_raw();
        if self.c0 == next {
            self.advance_no_capture_raw();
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
    // DCHECK(current().CanAccessLiteral() || Token::is_keyword(current().token) || current().token ==
    //     Token::EscapedKeyword);
    pub unsafe fn literal_one_byte_string(&self) -> Vector<u8> { self.current().literal_chars.one_byte_literal() }

    #[inline]
    // DCHECK(current().CanAccessLiteral() || Token::is_keyword(current().token) || current().token ==
    //     Token::EscapedKeyword);
    pub unsafe fn literal_two_byte_string(&self) -> Vector<u16> { self.current().literal_chars.two_byte_literal() }

    #[inline]
    // DCHECK(current().CanAccessLiteral() || Token::is_keyword(current().token) || current().token ==
    //     Token::EscapedKeyword);
    pub unsafe fn is_literal_one_byte(&self) -> bool { self.current().literal_chars.is_one_byte() }

    /// Returns the literal string for the next token (the token that
    /// would be returned if Next() were called).
    #[inline]
    // DCHECK(next().CanAccessLiteral());
    pub unsafe fn next_literal_one_byte_string(&self) -> Vector<u8> { self.next().literal_chars.one_byte_literal() }

    #[inline]
    // DCHECK(next().CanAccessLiteral());
    pub unsafe fn next_literal_two_byte_string(&self) -> Vector<u16> { self.next().literal_chars.two_byte_literal() }

    #[inline]
    // DCHECK(next().CanAccessLiteral());
    pub unsafe fn is_next_literal_one_byte(&self) -> bool { self.next().literal_chars.is_one_byte() }

    #[inline]
    // DCHECK(current().CanAccessRawLiteral());
    pub unsafe fn raw_literal_one_byte_string(&self) -> Vector<u8> {
        self.current().raw_literal_chars.one_byte_literal()
    }

    #[inline]
    // DCHECK(current().CanAccessRawLiteral());
    pub unsafe fn raw_literal_two_byte_string(&self) -> Vector<u16> {
        self.current().raw_literal_chars.two_byte_literal()
    }

    #[inline]
    // DCHECK(current().CanAccessRawLiteral());
    pub unsafe fn is_raw_literal_one_byte(&self) -> bool { self.current().raw_literal_chars.is_one_byte() }

    /// Return the current source position.
    #[inline]
    pub unsafe fn source_pos(&self) -> i32 {
        (self.source.pos() as i32).wrapping_sub(Self::CHARACTER_LOOKAHEAD_BUFFER_SIZE)
    }

    #[inline]
    pub unsafe fn literal_contains_escapes_with_token(token: Ptr<TokenDesc>) -> bool {
        let location = token.location;
        let mut source_length = location.end_pos.wrapping_sub(location.beg_pos);
        if matches!(token.token, TokenValue::String) {
            // Subtract delimiters.
            source_length = source_length.wrapping_sub(2);
        }
        token.literal_chars.length() != source_length
    }

    #[inline]
    pub unsafe fn next_mut(&self) -> Ptr<TokenDesc> { self.next }

    #[inline]
    pub unsafe fn current(&self) -> Ptr<TokenDesc> { self.current }

    #[inline]
    pub unsafe fn next(&self) -> Ptr<TokenDesc> { self.next }

    #[inline]
    pub unsafe fn next_next(&self) -> Ptr<TokenDesc> { self.next_next }

    #[inline]
    pub unsafe fn next_next_next(&self) -> Ptr<TokenDesc> { self.next_next_next }
}

impl rt::Destroy for Scanner {
    #[inline(always)]
    unsafe fn destroy(this: *mut Scanner) { Scanner::destroy(&*this) }
}

rt::forward!(Scanner as Advance<false>: advance(&self) = Self::advance_no_capture_raw);
rt::forward!(Scanner as Advance<true>: advance(&self) = Self::advance_capture_raw);

// Include the non-inl header before the rest of the headers.

/// Sixteen characters of the source as bytes, to look at all of them at once.
/// The functions return a mask that has bit i set if character i is what they
/// look for. Characters above 0xFF turn into 0xFF or 0x00.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CharBlock {
    pub bytes: rt::x86::__m128i,
}

impl CharBlock {
    pub const SIZE: i32 = 16;

    #[inline(always)]
    pub unsafe fn new(chars: Ptr<u16>) -> Self {
        Self {
            bytes: rt::x86::_mm_packus_epi16(
                rt::x86::_mm_loadu_si128(chars.raw() as *mut rt::x86::__m128i),
                rt::x86::_mm_loadu_si128(chars.add(8).raw() as *mut rt::x86::__m128i),
            ),
        }
    }

    /// What can be the end of a string, or needs a closer look: the quote, a
    /// backslash, control characters up to \r, or anything that isn't ASCII.
    #[inline(always)]
    pub unsafe fn string_terminators(self, quote: i8) -> u32 {
        rt::x86::_mm_movemask_epi8(rt::x86::_mm_or_si128(
            rt::x86::_mm_or_si128(self.equal(quote), self.equal(92)),
            self.less_or_not_ascii((13i32 + 1) as i8),
        )) as u32
    }

    /// The same for a template.
    #[inline(always)]
    pub unsafe fn template_terminators(self) -> u32 {
        rt::x86::_mm_movemask_epi8(rt::x86::_mm_or_si128(
            rt::x86::_mm_or_si128(self.equal(b'`' as i8), self.equal(b'$' as i8)),
            rt::x86::_mm_or_si128(self.equal(92), self.less_or_not_ascii((13i32 + 1) as i8)),
        )) as u32
    }

    /// The same for a comment of one line.
    #[inline(always)]
    pub unsafe fn line_terminators(self) -> u32 {
        rt::x86::_mm_movemask_epi8(self.less_or_not_ascii((13i32 + 1) as i8)) as u32
    }

    #[inline(always)]
    pub unsafe fn stars(self) -> u32 { rt::x86::_mm_movemask_epi8(self.equal(b'*' as i8)) as u32 }

    #[inline(always)]
    pub unsafe fn equal(self, c: i8) -> rt::x86::__m128i {
        rt::x86::_mm_cmpeq_epi8(self.bytes, rt::x86::_mm_set1_epi8(c))
    }

    /// SSE2 only compares signed bytes, and those above 0x7F are negative.
    #[inline(always)]
    pub unsafe fn less_or_not_ascii(self, c: i8) -> rt::x86::__m128i {
        rt::x86::_mm_cmplt_epi8(self.bytes, rt::x86::_mm_set1_epi8(c))
    }
}

/// Finds the first character from {start} to {end} for which {check} is true.
/// {block_check} returns a mask for a CharBlock, with a bit for each character
/// for which {check} may be true.
#[inline(always)]
pub unsafe fn find_character_skip_single_line_comment_closure(
    mut start: Ptr<u16>,
    end: Ptr<u16>,
    block_check: SkipSingleLineCommentClosure,
    check: impl Fn(u16) -> bool + Copy,
) -> Ptr<u16> {
    while rt::ptr_diff(end, start) >= CharBlock::SIZE as isize {
        let mut candidates = block_check.call(CharBlock::new(start));
        while candidates != 0 {
            let candidate = start.offset(count_trailing_zeros_non_zero_u32(candidates) as isize);
            if check(*candidate) {
                return candidate;
            }
            candidates &= candidates.wrapping_sub(1);
        }
        start = start.offset(CharBlock::SIZE as isize);
    }
    find_if_u16(start, end, check)
}

#[inline(always)]
pub unsafe fn find_character_skip_multi_line_comment_closure(
    mut start: Ptr<u16>,
    end: Ptr<u16>,
    block_check: ScannerSkipMultiLineCommentClosure_2,
    check: impl Fn(u16) -> bool + Copy,
) -> Ptr<u16> {
    while rt::ptr_diff(end, start) >= CharBlock::SIZE as isize {
        let mut candidates = block_check.call(CharBlock::new(start));
        while candidates != 0 {
            let candidate = start.offset(count_trailing_zeros_non_zero_u32(candidates) as isize);
            if check(*candidate) {
                return candidate;
            }
            candidates &= candidates.wrapping_sub(1);
        }
        start = start.offset(CharBlock::SIZE as isize);
    }
    find_if_u16(start, end, check)
}

#[inline(always)]
pub unsafe fn find_character_scan_string_closure(
    mut start: Ptr<u16>,
    end: Ptr<u16>,
    block_check: ScanStringClosure,
    check: impl Fn(u16) -> bool + Copy,
) -> Ptr<u16> {
    while rt::ptr_diff(end, start) >= CharBlock::SIZE as isize {
        let mut candidates = block_check.call(CharBlock::new(start));
        while candidates != 0 {
            let candidate = start.offset(count_trailing_zeros_non_zero_u32(candidates) as isize);
            if check(*candidate) {
                return candidate;
            }
            candidates &= candidates.wrapping_sub(1);
        }
        start = start.offset(CharBlock::SIZE as isize);
    }
    find_if_u16(start, end, check)
}

#[inline(always)]
pub unsafe fn find_character_scan_template_span_closure(
    mut start: Ptr<u16>,
    end: Ptr<u16>,
    block_check: ScanTemplateSpanClosure,
    check: impl Fn(u16) -> bool + Copy,
) -> Ptr<u16> {
    while rt::ptr_diff(end, start) >= CharBlock::SIZE as isize {
        let mut candidates = block_check.call(CharBlock::new(start));
        while candidates != 0 {
            let candidate = start.offset(count_trailing_zeros_non_zero_u32(candidates) as isize);
            if check(*candidate) {
                return candidate;
            }
            candidates &= candidates.wrapping_sub(1);
        }
        start = start.offset(CharBlock::SIZE as isize);
    }
    find_if_u16(start, end, check)
}

#[inline(always)]
// DCHECK_GE(input_length, 1);
pub unsafe fn keyword_or_identifier_token(input: Ptr<u8>, input_length: i32) -> TokenValue {
    PerfectKeywordHash::get_token(input.cast(), input_length)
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
    pub unsafe fn scan_identifier_or_keyword(&self) -> TokenValue {
        self.next_mut().literal_chars.start();
        self.scan_identifier_or_keyword_inner()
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
        && can_be_keyword(*CHARACTER_SCAN_FLAGS.p().cast::<u8>().offset(c as isize))
}

impl Scanner {
    #[inline(always)]
    pub unsafe fn scan_identifier_or_keyword_inner(&self) -> TokenValue {
        rt::dcheck!(is_identifier_start(self.c0));
        let mut escaped = false;
        let mut can_be_keyword = true;
        const { assert!(rt::len(CHARACTER_SCAN_FLAGS.p()) == (Self::MAX_ASCII + 1) as usize) };
        if self.c0 <= Self::MAX_ASCII as u32 {
            if self.c0 != 92 {
                let mut scan_flags = *CHARACTER_SCAN_FLAGS.p().cast::<u8>().offset(self.c0 as isize);
                rt::dcheck!(!terminates_literal(scan_flags));
                const { assert!(scan_flags::CANNOT_BE_KEYWORD_START as i32 == (scan_flags::CANNOT_BE_KEYWORD as i32) << 1) };
                scan_flags >>= 1;
                // Make sure the shifting above doesn't set identifier_needs_slow_path.
                // Otherwise we'll fall into the slow path after scanning the identifier.
                rt::dcheck!(!identifier_needs_slow_path(scan_flags));
                self.add_literal_char_i8(self.c0 as i8);
                // Characters consumed by the scan are bulk-appended to the literal
                // buffer via the range callback, which is considerably faster than
                // adding them one by one inside the per-character check.
                self.advance_until_range(
                    ScanIdentifierOrKeywordInnerClosure { scan_flags: scan_flags.p() },
                    move |start: Ptr<u16>, end: Ptr<u16>| {
                        self.next_mut().literal_chars.add_range_from_utf16(start, end);
                    },
                );
                if !identifier_needs_slow_path(scan_flags) {
                    if !self::can_be_keyword(scan_flags) {
                        return TokenValue::Identifier;
                    }
                    // Could be a keyword or identifier.
                    let chars = self.next_mut().literal_chars.one_byte_literal();
                    return keyword_or_identifier_token(chars.begin(), chars.length());
                }
                can_be_keyword = self::can_be_keyword(scan_flags);
            } else {
                // Special case for escapes at the start of an identifier.
                escaped = true;
                let c = self.scan_identifier_unicode_escape();
                rt::dcheck!(!is_identifier_start(Self::invalid()));
                if c == 92 || !is_identifier_start(c) {
                    return TokenValue::Illegal;
                }
                self.add_literal_char(c);
                can_be_keyword = char_can_be_keyword(c);
            }
        }
        self.scan_identifier_or_keyword_inner_slow(escaped, can_be_keyword)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScanIdentifierOrKeywordInnerClosure {
    pub scan_flags: Ptr<u8>,
}

impl ScanIdentifierOrKeywordInnerClosure {
    #[inline]
    pub unsafe fn call(&self, c0: u32) -> bool {
        if c0 > Scanner::MAX_ASCII as u32 {
            // A non-ascii character means we need to drop through to the
            // slow path.
            // TODO(leszeks): This would be most efficient as a goto to the
            // slow path, check codegen and maybe use a bool instead.
            *self.scan_flags.m() |= scan_flags::IDENTIFIER_NEEDS_SLOW_PATH;
            return true;
        }
        let char_flags = *CHARACTER_SCAN_FLAGS.p().cast::<u8>().offset(c0 as isize);
        *self.scan_flags.m() |= char_flags;
        terminates_literal(char_flags)
    }
}

impl Scanner {
    #[inline(always)]
    pub unsafe fn skip_white_space(&self) -> TokenValue {
        if !is_white_space_or_line_terminator(self.c0) {
            return TokenValue::Illegal;
        }
        if !self.next_mut().after_line_terminator && is_line_terminator(self.c0) {
            self.next_mut().m().after_line_terminator = true;
        }
        // Advance as long as character is a white_space or LineTerminator.
        let mut hint = b' ' as u32;
        self.advance_until(SkipWhiteSpaceClosure { this_: self.p(), hint: hint.p() });
        TokenValue::Whitespace
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SkipWhiteSpaceClosure {
    pub this_: Ptr<Scanner>,
    pub hint: Ptr<u32>,
}

impl SkipWhiteSpaceClosure {
    #[inline]
    pub unsafe fn call(&self, c0: u32) -> bool {
        if c0 == *self.hint {
            return false;
        }
        if is_white_space_or_line_terminator(c0) {
            if !self.this_.next_mut().after_line_terminator && is_line_terminator(c0) {
                self.this_.next_mut().m().after_line_terminator = true;
            }
            *self.hint.m() = c0;
            return false;
        }
        true
    }
}

impl Scanner {
    /// Scans a single JavaScript token.
    #[inline(always)]
    pub unsafe fn scan_single_token(&self) -> TokenValue {
        let old_saw_non_comment = self.saw_non_comment;
        // Assume the token we'll parse is not a comment; if it is, saw_non_comment
        // is restored.
        self.m().saw_non_comment = true;
        let mut token = TokenValue::TemplateSpan;
        loop {
            'next: {
                self.next_mut().m().location.beg_pos = self.source_pos();
                if self.c0 <= Self::MAX_ASCII as u32 {
                    token = *ONE_CHAR_TOKENS.p().cast::<TokenValue>().offset(self.c0 as isize);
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
                            return self.select(token);
                        }
                        TokenValue::Conditional => {
                            // ? ?. ?? ??=
                            self.advance_no_capture_raw();
                            if self.c0 == b'.' as u32 {
                                self.advance_no_capture_raw();
                                if !is_decimal_digit(self.c0) {
                                    return TokenValue::QuestionPeriod;
                                }
                                self.push_back(b'.' as u32);
                            } else if self.c0 == b'?' as u32 {
                                return self.select_u32(b'=' as u32, TokenValue::AssignNullish, TokenValue::Nullish);
                            }
                            return TokenValue::Conditional;
                        }
                        TokenValue::String => return self.scan_string(),
                        TokenValue::LessThan => {
                            // < <= << <<= <!--
                            self.advance_no_capture_raw();
                            if self.c0 == b'=' as u32 {
                                return self.select(TokenValue::LessThanEq);
                            }
                            if self.c0 == b'<' as u32 {
                                return self.select_u32(b'=' as u32, TokenValue::AssignShl, TokenValue::Shl);
                            }
                            if self.c0 == b'!' as u32 {
                                token = self.scan_html_comment();
                                break 'next;
                            }
                            return TokenValue::LessThan;
                        }
                        TokenValue::GreaterThan => {
                            // > >= >> >>= >>> >>>=
                            self.advance_no_capture_raw();
                            if self.c0 == b'=' as u32 {
                                return self.select(TokenValue::GreaterThanEq);
                            }
                            if self.c0 == b'>' as u32 {
                                // >> >>= >>> >>>=
                                self.advance_no_capture_raw();
                                if self.c0 == b'=' as u32 {
                                    return self.select(TokenValue::AssignSar);
                                }
                                if self.c0 == b'>' as u32 {
                                    return self.select_u32(b'=' as u32, TokenValue::AssignShr, TokenValue::Shr);
                                }
                                return TokenValue::Sar;
                            }
                            return TokenValue::GreaterThan;
                        }
                        TokenValue::Assign => {
                            // = == === =>
                            self.advance_no_capture_raw();
                            if self.c0 == b'=' as u32 {
                                return self.select_u32(b'=' as u32, TokenValue::EqStrict, TokenValue::Eq);
                            }
                            if self.c0 == b'>' as u32 {
                                return self.select(TokenValue::Arrow);
                            }
                            return TokenValue::Assign;
                        }
                        TokenValue::Not => {
                            // ! != !==
                            self.advance_no_capture_raw();
                            if self.c0 == b'=' as u32 {
                                return self.select_u32(b'=' as u32, TokenValue::NotEqStrict, TokenValue::NotEq);
                            }
                            return TokenValue::Not;
                        }
                        TokenValue::Add => {
                            // + ++ +=
                            self.advance_no_capture_raw();
                            if self.c0 == b'+' as u32 {
                                return self.select(TokenValue::Inc);
                            }
                            if self.c0 == b'=' as u32 {
                                return self.select(TokenValue::AssignAdd);
                            }
                            return TokenValue::Add;
                        }
                        TokenValue::Sub => {
                            // - -- --> -=
                            self.advance_no_capture_raw();
                            if self.c0 == b'-' as u32 {
                                self.advance_no_capture_raw();
                                if self.c0 == b'>' as u32 && self.next_mut().after_line_terminator {
                                    // For compatibility with SpiderMonkey, we skip lines that
                                    // start with an HTML comment end '-->'.
                                    token = self.skip_single_html_comment();
                                    break 'next;
                                }
                                return TokenValue::Dec;
                            }
                            if self.c0 == b'=' as u32 {
                                return self.select(TokenValue::AssignSub);
                            }
                            return TokenValue::Sub;
                        }
                        TokenValue::Mul => {
                            // * *=
                            self.advance_no_capture_raw();
                            if self.c0 == b'*' as u32 {
                                return self.select_u32(b'=' as u32, TokenValue::AssignExp, TokenValue::Exp);
                            }
                            if self.c0 == b'=' as u32 {
                                return self.select(TokenValue::AssignMul);
                            }
                            return TokenValue::Mul;
                        }
                        TokenValue::Mod => {
                            // % %=
                            return self.select_u32(b'=' as u32, TokenValue::AssignMod, TokenValue::Mod);
                        }
                        TokenValue::Div => {
                            // /  // /* /=
                            self.advance_no_capture_raw();
                            if self.c0 == b'/' as u32 {
                                self.m().saw_non_comment = old_saw_non_comment;
                                let c = self.peek_2();
                                if c == b'#' as u32 || c == b'@' as u32 {
                                    self.advance_no_capture_raw();
                                    self.advance_no_capture_raw();
                                    token = self.skip_magic_comment(c);
                                    break 'next;
                                }
                                token = self.skip_single_line_comment();
                                break 'next;
                            }
                            if self.c0 == b'*' as u32 {
                                self.m().saw_non_comment = old_saw_non_comment;
                                token = self.skip_multi_line_comment();
                                break 'next;
                            }
                            if self.c0 == b'=' as u32 {
                                return self.select(TokenValue::AssignDiv);
                            }
                            return TokenValue::Div;
                        }
                        TokenValue::BitAnd => {
                            // & && &= &&=
                            self.advance_no_capture_raw();
                            if self.c0 == b'&' as u32 {
                                return self.select_u32(b'=' as u32, TokenValue::AssignAnd, TokenValue::And);
                            }
                            if self.c0 == b'=' as u32 {
                                return self.select(TokenValue::AssignBitAnd);
                            }
                            return TokenValue::BitAnd;
                        }
                        TokenValue::BitOr => {
                            // | || |= ||=
                            self.advance_no_capture_raw();
                            if self.c0 == b'|' as u32 {
                                return self.select_u32(b'=' as u32, TokenValue::AssignOr, TokenValue::Or);
                            }
                            if self.c0 == b'=' as u32 {
                                return self.select(TokenValue::AssignBitOr);
                            }
                            return TokenValue::BitOr;
                        }
                        TokenValue::BitXor => {
                            // ^ ^=
                            return self.select_u32(b'=' as u32, TokenValue::AssignBitXor, TokenValue::BitXor);
                        }
                        TokenValue::Period => {
                            // . Number
                            self.advance_no_capture_raw();
                            if is_decimal_digit(self.c0) {
                                return self.scan_number(true);
                            }
                            if self.c0 == b'.' as u32 {
                                if self.peek_2() == b'.' as u32 {
                                    self.advance_no_capture_raw();
                                    self.advance_no_capture_raw();
                                    return TokenValue::Ellipsis;
                                }
                            }
                            return TokenValue::Period;
                        }
                        TokenValue::TemplateSpan => {
                            self.advance_no_capture_raw();
                            return self.scan_template_span();
                        }
                        TokenValue::PrivateName => {
                            if self.source_pos() == 0 && self.peek_2() == b'!' as u32 {
                                token = self.skip_single_line_comment();
                                break 'next;
                            }
                            return self.scan_private_name();
                        }
                        TokenValue::Whitespace => {
                            token = self.skip_white_space();
                            break 'next;
                        }
                        TokenValue::Number => return self.scan_number(false),
                        TokenValue::Identifier => return self.scan_identifier_or_keyword(),
                        _ => {
                            unreachable!();
                        }
                    }
                }
                if is_identifier_start(self.c0) || (self.combine_surrogate_pair() && is_identifier_start(self.c0)) {
                    return self.scan_identifier_or_keyword();
                }
                if self.c0 == Self::END_OF_INPUT {
                    return if self.source.has_parser_error() { TokenValue::Illegal } else { TokenValue::Eos };
                }
                token = self.skip_white_space();
                // Continue scanning for tokens as long as we're just skipping whitespace.
            }
            if !matches!(token, TokenValue::Whitespace) {
                break;
            }
        }
        token
    }
}

/// The keywords in a hash table without collisions, each padded with zeros to
/// the size of a CharBlock, and with its token in the last byte.
#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct KeywordTable {
    pub entries: [[i8; CharBlock::SIZE as usize]; (1i32 << KeywordTable::HASH_BITS) as usize],
}

impl KeywordTable {
    pub const HASH_BITS: i32 = 7;
}

pub static KEYWORD_TABLE: rt::Const<KeywordTable> = rt::Const::new(KeywordTable {
    entries: [
        [0; 16],
        [0; 16],
        [0; 16],
        [110, 101, 119, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 78],
        [0; 16],
        [101, 120, 116, 101, 110, 100, 115, 0, 0, 0, 0, 0, 0, 0, 0, 112],
        [0; 16],
        [0; 16],
        [0; 16],
        [0; 16],
        [121, 105, 101, 108, 100, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 103],
        [105, 102, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 77],
        [0; 16],
        [0; 16],
        [0; 16],
        [0; 16],
        [105, 110, 115, 116, 97, 110, 99, 101, 111, 102, 0, 0, 0, 0, 0, 64],
        [0; 16],
        [0; 16],
        [100, 101, 98, 117, 103, 103, 101, 114, 0, 0, 0, 0, 0, 0, 0, 70],
        [0; 16],
        [110, 117, 108, 108, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 87],
        [0; 16],
        [0; 16],
        [102, 111, 114, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 75],
        [0; 16],
        [0; 16],
        [0; 16],
        [0; 16],
        [119, 104, 105, 108, 101, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 84],
        [112, 97, 99, 107, 97, 103, 101, 0, 0, 0, 0, 0, 0, 0, 0, 106],
        [101, 108, 115, 101, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 73],
        [0; 16],
        [112, 114, 111, 116, 101, 99, 116, 101, 100, 0, 0, 0, 0, 0, 0, 106],
        [102, 117, 110, 99, 116, 105, 111, 110, 0, 0, 0, 0, 0, 0, 0, 76],
        [99, 108, 97, 115, 115, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 109],
        [0; 16],
        [98, 114, 101, 97, 107, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 66],
        [115, 116, 97, 116, 105, 99, 0, 0, 0, 0, 0, 0, 0, 0, 0, 105],
        [0; 16],
        [0; 16],
        [99, 111, 110, 115, 116, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 110],
        [0; 16],
        [0; 16],
        [0; 16],
        [115, 119, 105, 116, 99, 104, 0, 0, 0, 0, 0, 0, 0, 0, 0, 80],
        [0; 16],
        [0; 16],
        [0; 16],
        [0; 16],
        [0; 16],
        [0; 16],
        [0; 16],
        [0; 16],
        [116, 114, 121, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 82],
        [103, 101, 116, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 96],
        [105, 109, 112, 108, 101, 109, 101, 110, 116, 115, 0, 0, 0, 0, 0, 106],
        [115, 101, 116, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 97],
        [0; 16],
        [0; 16],
        [0; 16],
        [0; 16],
        [0; 16],
        [0; 16],
        [0; 16],
        [0; 16],
        [0; 16],
        [0; 16],
        [97, 99, 99, 101, 115, 115, 111, 114, 0, 0, 0, 0, 0, 0, 0, 100],
        [0; 16],
        [99, 97, 115, 101, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 67],
        [0; 16],
        [105, 110, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 65],
        [0; 16],
        [0; 16],
        [117, 115, 105, 110, 103, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 98],
        [111, 102, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 99],
        [0; 16],
        [101, 110, 117, 109, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 108],
        [116, 114, 117, 101, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 88],
        [97, 119, 97, 105, 116, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 102],
        [0; 16],
        [0; 16],
        [0; 16],
        [105, 109, 112, 111, 114, 116, 0, 0, 0, 0, 0, 0, 0, 0, 0, 113],
        [0; 16],
        [0; 16],
        [0; 16],
        [0; 16],
        [0; 16],
        [0; 16],
        [0; 16],
        [119, 105, 116, 104, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 85],
        [112, 117, 98, 108, 105, 99, 0, 0, 0, 0, 0, 0, 0, 0, 0, 106],
        [118, 111, 105, 100, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 53],
        [99, 97, 116, 99, 104, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 68],
        [0; 16],
        [100, 101, 108, 101, 116, 101, 0, 0, 0, 0, 0, 0, 0, 0, 0, 51],
        [0; 16],
        [116, 104, 105, 115, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 86],
        [115, 117, 112, 101, 114, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 94],
        [0; 16],
        [0; 16],
        [116, 121, 112, 101, 111, 102, 0, 0, 0, 0, 0, 0, 0, 0, 0, 52],
        [0; 16],
        [100, 111, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 72],
        [0; 16],
        [0; 16],
        [101, 120, 112, 111, 114, 116, 0, 0, 0, 0, 0, 0, 0, 0, 0, 111],
        [108, 101, 116, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 104],
        [102, 105, 110, 97, 108, 108, 121, 0, 0, 0, 0, 0, 0, 0, 0, 74],
        [112, 114, 105, 118, 97, 116, 101, 0, 0, 0, 0, 0, 0, 0, 0, 106],
        [0; 16],
        [0; 16],
        [97, 115, 121, 110, 99, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 101],
        [0; 16],
        [99, 111, 110, 116, 105, 110, 117, 101, 0, 0, 0, 0, 0, 0, 0, 69],
        [0; 16],
        [0; 16],
        [105, 110, 116, 101, 114, 102, 97, 99, 101, 0, 0, 0, 0, 0, 0, 106],
        [0; 16],
        [114, 101, 116, 117, 114, 110, 0, 0, 0, 0, 0, 0, 0, 0, 0, 79],
        [100, 101, 102, 97, 117, 108, 116, 0, 0, 0, 0, 0, 0, 0, 0, 71],
        [118, 97, 114, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 83],
        [116, 104, 114, 111, 119, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 81],
        [0; 16],
        [0; 16],
        [102, 97, 108, 115, 101, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 89],
    ],
});

/// For scan_short_token: what an ASCII character starts.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ShortTokenStart {
    /// Nothing that scan_short_token knows
    Other,
    /// The token of this one character
    Punctuator,
    /// One that may have more characters
    Operator,
    Identifier,
    Number,
    String,
}

pub static SHORT_TOKEN_STARTS: rt::Const<[ShortTokenStart; 128]> = rt::Const::new([
    ShortTokenStart::Other,
    ShortTokenStart::Other,
    ShortTokenStart::Other,
    ShortTokenStart::Other,
    ShortTokenStart::Other,
    ShortTokenStart::Other,
    ShortTokenStart::Other,
    ShortTokenStart::Other,
    ShortTokenStart::Other,
    ShortTokenStart::Other,
    ShortTokenStart::Other,
    ShortTokenStart::Other,
    ShortTokenStart::Other,
    ShortTokenStart::Other,
    ShortTokenStart::Other,
    ShortTokenStart::Other,
    ShortTokenStart::Other,
    ShortTokenStart::Other,
    ShortTokenStart::Other,
    ShortTokenStart::Other,
    ShortTokenStart::Other,
    ShortTokenStart::Other,
    ShortTokenStart::Other,
    ShortTokenStart::Other,
    ShortTokenStart::Other,
    ShortTokenStart::Other,
    ShortTokenStart::Other,
    ShortTokenStart::Other,
    ShortTokenStart::Other,
    ShortTokenStart::Other,
    ShortTokenStart::Other,
    ShortTokenStart::Other,
    ShortTokenStart::Other,
    ShortTokenStart::Operator,
    ShortTokenStart::String,
    ShortTokenStart::Other,
    ShortTokenStart::Identifier,
    ShortTokenStart::Operator,
    ShortTokenStart::Operator,
    ShortTokenStart::String,
    ShortTokenStart::Punctuator,
    ShortTokenStart::Punctuator,
    ShortTokenStart::Operator,
    ShortTokenStart::Operator,
    ShortTokenStart::Punctuator,
    ShortTokenStart::Operator,
    ShortTokenStart::Operator,
    ShortTokenStart::Operator,
    ShortTokenStart::Number,
    ShortTokenStart::Number,
    ShortTokenStart::Number,
    ShortTokenStart::Number,
    ShortTokenStart::Number,
    ShortTokenStart::Number,
    ShortTokenStart::Number,
    ShortTokenStart::Number,
    ShortTokenStart::Number,
    ShortTokenStart::Number,
    ShortTokenStart::Punctuator,
    ShortTokenStart::Punctuator,
    ShortTokenStart::Operator,
    ShortTokenStart::Operator,
    ShortTokenStart::Operator,
    ShortTokenStart::Operator,
    ShortTokenStart::Other,
    ShortTokenStart::Identifier,
    ShortTokenStart::Identifier,
    ShortTokenStart::Identifier,
    ShortTokenStart::Identifier,
    ShortTokenStart::Identifier,
    ShortTokenStart::Identifier,
    ShortTokenStart::Identifier,
    ShortTokenStart::Identifier,
    ShortTokenStart::Identifier,
    ShortTokenStart::Identifier,
    ShortTokenStart::Identifier,
    ShortTokenStart::Identifier,
    ShortTokenStart::Identifier,
    ShortTokenStart::Identifier,
    ShortTokenStart::Identifier,
    ShortTokenStart::Identifier,
    ShortTokenStart::Identifier,
    ShortTokenStart::Identifier,
    ShortTokenStart::Identifier,
    ShortTokenStart::Identifier,
    ShortTokenStart::Identifier,
    ShortTokenStart::Identifier,
    ShortTokenStart::Identifier,
    ShortTokenStart::Identifier,
    ShortTokenStart::Identifier,
    ShortTokenStart::Identifier,
    ShortTokenStart::Punctuator,
    ShortTokenStart::Other,
    ShortTokenStart::Punctuator,
    ShortTokenStart::Operator,
    ShortTokenStart::Identifier,
    ShortTokenStart::Other,
    ShortTokenStart::Identifier,
    ShortTokenStart::Identifier,
    ShortTokenStart::Identifier,
    ShortTokenStart::Identifier,
    ShortTokenStart::Identifier,
    ShortTokenStart::Identifier,
    ShortTokenStart::Identifier,
    ShortTokenStart::Identifier,
    ShortTokenStart::Identifier,
    ShortTokenStart::Identifier,
    ShortTokenStart::Identifier,
    ShortTokenStart::Identifier,
    ShortTokenStart::Identifier,
    ShortTokenStart::Identifier,
    ShortTokenStart::Identifier,
    ShortTokenStart::Identifier,
    ShortTokenStart::Identifier,
    ShortTokenStart::Identifier,
    ShortTokenStart::Identifier,
    ShortTokenStart::Identifier,
    ShortTokenStart::Identifier,
    ShortTokenStart::Identifier,
    ShortTokenStart::Identifier,
    ShortTokenStart::Identifier,
    ShortTokenStart::Identifier,
    ShortTokenStart::Identifier,
    ShortTokenStart::Punctuator,
    ShortTokenStart::Operator,
    ShortTokenStart::Punctuator,
    ShortTokenStart::Punctuator,
    ShortTokenStart::Other,
]);

/// The operators by their first two characters.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTable {
    pub char_class: [u8; 128],
    pub entries: [OperatorTableEntry; (OperatorTable::CLASSES * OperatorTable::CLASSES) as usize],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTableEntry {
    pub token: TokenValue,
    /// The token if the next character is '=', which then is part of it, too.
    pub token_with_equals: TokenValue,
    /// How many characters {token} has. 0: needs a closer look.
    pub length: u8,
}

impl OperatorTable {
    #[inline(always)]
    pub unsafe fn get(&self, first: u32, second: u32) -> Ptr<OperatorTableEntry> {
        let second_class =
            if second < 128 { *self.char_class.p().cast::<u8>().offset(second as isize) as i32 } else { 0i32 } as u32;
        self.entries.p().cast::<OperatorTableEntry>().offset(
            ((*self.char_class.p().cast::<u8>().offset(first as isize) as i32 * Self::CLASSES) as u32 + second_class)
                as isize,
        )
    }

    pub unsafe fn get_raw(p0: *const Self, p1: u32, p2: u32) -> *const OperatorTableEntry { (*p0).get(p1, p2).raw() }

    pub const CLASSES: i32 = 16;
}

pub static OPERATOR_TABLE: rt::Const<OperatorTable> = rt::Const::new(OperatorTable {
    char_class: [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 6, 0, 0, 0,
        14, 11, 0, 0, 0, 9, 7, 0, 8, 2, 10, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 0, 0, 4, 1, 5, 3, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 13, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 12, 0, 0, 0,
    ],
    entries: [
        OperatorTableEntry { token: TokenValue::Illegal, token_with_equals: TokenValue::Illegal, length: 0 },
        OperatorTableEntry { token: TokenValue::Illegal, token_with_equals: TokenValue::Illegal, length: 0 },
        OperatorTableEntry { token: TokenValue::Illegal, token_with_equals: TokenValue::Illegal, length: 0 },
        OperatorTableEntry { token: TokenValue::Illegal, token_with_equals: TokenValue::Illegal, length: 0 },
        OperatorTableEntry { token: TokenValue::Illegal, token_with_equals: TokenValue::Illegal, length: 0 },
        OperatorTableEntry { token: TokenValue::Illegal, token_with_equals: TokenValue::Illegal, length: 0 },
        OperatorTableEntry { token: TokenValue::Illegal, token_with_equals: TokenValue::Illegal, length: 0 },
        OperatorTableEntry { token: TokenValue::Illegal, token_with_equals: TokenValue::Illegal, length: 0 },
        OperatorTableEntry { token: TokenValue::Illegal, token_with_equals: TokenValue::Illegal, length: 0 },
        OperatorTableEntry { token: TokenValue::Illegal, token_with_equals: TokenValue::Illegal, length: 0 },
        OperatorTableEntry { token: TokenValue::Illegal, token_with_equals: TokenValue::Illegal, length: 0 },
        OperatorTableEntry { token: TokenValue::Illegal, token_with_equals: TokenValue::Illegal, length: 0 },
        OperatorTableEntry { token: TokenValue::Illegal, token_with_equals: TokenValue::Illegal, length: 0 },
        OperatorTableEntry { token: TokenValue::Illegal, token_with_equals: TokenValue::Illegal, length: 0 },
        OperatorTableEntry { token: TokenValue::Illegal, token_with_equals: TokenValue::Illegal, length: 0 },
        OperatorTableEntry { token: TokenValue::Illegal, token_with_equals: TokenValue::Illegal, length: 0 },
        OperatorTableEntry { token: TokenValue::Assign, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Eq, token_with_equals: TokenValue::EqStrict, length: 2 },
        OperatorTableEntry { token: TokenValue::Assign, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Assign, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Assign, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Arrow, token_with_equals: TokenValue::Illegal, length: 2 },
        OperatorTableEntry { token: TokenValue::Assign, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Assign, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Assign, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Assign, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Assign, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Assign, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Assign, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Assign, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Assign, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Assign, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Period, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Period, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Illegal, token_with_equals: TokenValue::Illegal, length: 0 },
        OperatorTableEntry { token: TokenValue::Period, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Period, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Period, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Period, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Period, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Period, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Period, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Period, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Period, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Period, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Period, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Period, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Illegal, token_with_equals: TokenValue::Illegal, length: 0 },
        OperatorTableEntry { token: TokenValue::Conditional, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Conditional, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::QuestionPeriod, token_with_equals: TokenValue::Illegal, length: 2 },
        OperatorTableEntry { token: TokenValue::Nullish, token_with_equals: TokenValue::AssignNullish, length: 2 },
        OperatorTableEntry { token: TokenValue::Conditional, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Conditional, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Conditional, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Conditional, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Conditional, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Conditional, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Conditional, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Conditional, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Conditional, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Conditional, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Conditional, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Conditional, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::LessThan, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::LessThanEq, token_with_equals: TokenValue::Illegal, length: 2 },
        OperatorTableEntry { token: TokenValue::LessThan, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::LessThan, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Shl, token_with_equals: TokenValue::AssignShl, length: 2 },
        OperatorTableEntry { token: TokenValue::LessThan, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Illegal, token_with_equals: TokenValue::Illegal, length: 0 },
        OperatorTableEntry { token: TokenValue::LessThan, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::LessThan, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::LessThan, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::LessThan, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::LessThan, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::LessThan, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::LessThan, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::LessThan, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::LessThan, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::GreaterThan, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::GreaterThanEq, token_with_equals: TokenValue::Illegal, length: 2 },
        OperatorTableEntry { token: TokenValue::GreaterThan, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::GreaterThan, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::GreaterThan, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Illegal, token_with_equals: TokenValue::Illegal, length: 0 },
        OperatorTableEntry { token: TokenValue::GreaterThan, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::GreaterThan, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::GreaterThan, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::GreaterThan, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::GreaterThan, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::GreaterThan, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::GreaterThan, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::GreaterThan, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::GreaterThan, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::GreaterThan, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Not, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::NotEq, token_with_equals: TokenValue::NotEqStrict, length: 2 },
        OperatorTableEntry { token: TokenValue::Not, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Not, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Not, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Not, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Not, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Not, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Not, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Not, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Not, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Not, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Not, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Not, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Not, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Not, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Add, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::AssignAdd, token_with_equals: TokenValue::Illegal, length: 2 },
        OperatorTableEntry { token: TokenValue::Add, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Add, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Add, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Add, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Add, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Inc, token_with_equals: TokenValue::Illegal, length: 2 },
        OperatorTableEntry { token: TokenValue::Add, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Add, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Add, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Add, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Add, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Add, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Add, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Add, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Sub, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::AssignSub, token_with_equals: TokenValue::Illegal, length: 2 },
        OperatorTableEntry { token: TokenValue::Sub, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Sub, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Sub, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Sub, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Sub, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Sub, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Illegal, token_with_equals: TokenValue::Illegal, length: 0 },
        OperatorTableEntry { token: TokenValue::Sub, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Sub, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Sub, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Sub, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Sub, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Sub, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Sub, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Mul, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::AssignMul, token_with_equals: TokenValue::Illegal, length: 2 },
        OperatorTableEntry { token: TokenValue::Mul, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Mul, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Mul, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Mul, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Mul, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Mul, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Mul, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Exp, token_with_equals: TokenValue::AssignExp, length: 2 },
        OperatorTableEntry { token: TokenValue::Mul, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Mul, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Mul, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Mul, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Mul, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Mul, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Div, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::AssignDiv, token_with_equals: TokenValue::Illegal, length: 2 },
        OperatorTableEntry { token: TokenValue::Div, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Div, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Div, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Div, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Div, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Div, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Div, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Illegal, token_with_equals: TokenValue::Illegal, length: 0 },
        OperatorTableEntry { token: TokenValue::Illegal, token_with_equals: TokenValue::Illegal, length: 0 },
        OperatorTableEntry { token: TokenValue::Div, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Div, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Div, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Div, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Div, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::BitAnd, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::AssignBitAnd, token_with_equals: TokenValue::Illegal, length: 2 },
        OperatorTableEntry { token: TokenValue::BitAnd, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::BitAnd, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::BitAnd, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::BitAnd, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::BitAnd, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::BitAnd, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::BitAnd, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::BitAnd, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::BitAnd, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::And, token_with_equals: TokenValue::AssignAnd, length: 2 },
        OperatorTableEntry { token: TokenValue::BitAnd, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::BitAnd, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::BitAnd, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::BitAnd, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::BitOr, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::AssignBitOr, token_with_equals: TokenValue::Illegal, length: 2 },
        OperatorTableEntry { token: TokenValue::BitOr, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::BitOr, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::BitOr, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::BitOr, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::BitOr, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::BitOr, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::BitOr, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::BitOr, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::BitOr, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::BitOr, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Or, token_with_equals: TokenValue::AssignOr, length: 2 },
        OperatorTableEntry { token: TokenValue::BitOr, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::BitOr, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::BitOr, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::BitXor, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::AssignBitXor, token_with_equals: TokenValue::Illegal, length: 2 },
        OperatorTableEntry { token: TokenValue::BitXor, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::BitXor, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::BitXor, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::BitXor, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::BitXor, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::BitXor, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::BitXor, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::BitXor, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::BitXor, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::BitXor, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::BitXor, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::BitXor, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::BitXor, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::BitXor, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Mod, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::AssignMod, token_with_equals: TokenValue::Illegal, length: 2 },
        OperatorTableEntry { token: TokenValue::Mod, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Mod, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Mod, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Mod, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Mod, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Mod, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Mod, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Mod, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Mod, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Mod, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Mod, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Mod, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Mod, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Mod, token_with_equals: TokenValue::Illegal, length: 1 },
        OperatorTableEntry { token: TokenValue::Illegal, token_with_equals: TokenValue::Illegal, length: 0 },
        OperatorTableEntry { token: TokenValue::Illegal, token_with_equals: TokenValue::Illegal, length: 0 },
        OperatorTableEntry { token: TokenValue::Illegal, token_with_equals: TokenValue::Illegal, length: 0 },
        OperatorTableEntry { token: TokenValue::Illegal, token_with_equals: TokenValue::Illegal, length: 0 },
        OperatorTableEntry { token: TokenValue::Illegal, token_with_equals: TokenValue::Illegal, length: 0 },
        OperatorTableEntry { token: TokenValue::Illegal, token_with_equals: TokenValue::Illegal, length: 0 },
        OperatorTableEntry { token: TokenValue::Illegal, token_with_equals: TokenValue::Illegal, length: 0 },
        OperatorTableEntry { token: TokenValue::Illegal, token_with_equals: TokenValue::Illegal, length: 0 },
        OperatorTableEntry { token: TokenValue::Illegal, token_with_equals: TokenValue::Illegal, length: 0 },
        OperatorTableEntry { token: TokenValue::Illegal, token_with_equals: TokenValue::Illegal, length: 0 },
        OperatorTableEntry { token: TokenValue::Illegal, token_with_equals: TokenValue::Illegal, length: 0 },
        OperatorTableEntry { token: TokenValue::Illegal, token_with_equals: TokenValue::Illegal, length: 0 },
        OperatorTableEntry { token: TokenValue::Illegal, token_with_equals: TokenValue::Illegal, length: 0 },
        OperatorTableEntry { token: TokenValue::Illegal, token_with_equals: TokenValue::Illegal, length: 0 },
        OperatorTableEntry { token: TokenValue::Illegal, token_with_equals: TokenValue::Illegal, length: 0 },
        OperatorTableEntry { token: TokenValue::Illegal, token_with_equals: TokenValue::Illegal, length: 0 },
    ],
});

impl Scanner {
    /// Scans the token if it is one of the frequent ones: punctuation, or a short
    /// identifier, keyword, string or integer, all ASCII, in the buffer, and after
    /// nothing but white space. Otherwise returns false, and the scanner is where
    /// it was.
    #[inline(always)]
    pub unsafe fn scan_short_token(this: *mut Self, next_desc: *mut TokenDesc) -> bool {
        let source: *mut Utf16CharacterStream = rt::Pointer::address((*this).source);
        let cursor: *const u16 = rt::Pointer::address((*source).buffer_cursor);
        let end: *const u16 = rt::Pointer::address((*source).buffer_end);
        if cursor <= rt::Pointer::address((*source).buffer_start) as *const u16
            || (end as isize).wrapping_sub(cursor as isize) <= NEEDED
        {
            return false;
        }
        // The character that is in c0_.
        let mut chars = cursor.wrapping_sub(1);
        let mut first = *chars as u32;
        if first <= b' ' as u32 {
            if first == b' ' as u32 && *cursor > b' ' as u16 {
                chars = cursor;
            } else {
                chars = skip_white_space(chars, end, next_desc);
                if chars.is_null() {
                    return false;
                }
            }
            first = *chars as u32;
        }
        if first > MAX_ASCII {
            return false;
        }
        let start = start_of(first);
        let token: TokenValue;
        let length: usize;
        if start == ShortTokenStart::Punctuator {
            token = *ONE_CHAR_TOKENS.p().cast::<TokenValue>().wrapping_add(first as usize);
            length = 1;
        } else if start == ShortTokenStart::Identifier {
            let block = block_at(chars);
            let short = identifier_length(block);
            if short != BLOCK {
                if !has_room(next_desc, BLOCK) {
                    return false;
                }
                rt::x86::_mm_storeu_si128(start_literal(next_desc, short).cast(), block);
                token = keyword_or_identifier(chars, block, short);
                length = short;
            } else {
                length = scan_long_identifier(chars, next_desc);
                if length == 0 {
                    return false;
                }
                token = TokenValue::Identifier;
            }
            let after = *chars.wrapping_add(length) as u32;
            if after > MAX_ASCII || after == b'\\' as u32 {
                return false;
            }
        } else if start == ShortTokenStart::Operator {
            let entry = OperatorTable::get_raw(rt::plain(OPERATOR_TABLE.p()), first, *chars.wrapping_add(1) as u32);
            let without_equals = (*entry).length as usize;
            if without_equals == 0 {
                return false;
            }
            let after = *chars.wrapping_add(without_equals) as u32;
            if after == b'=' as u32 && (*entry).token_with_equals != TokenValue::Illegal {
                token = (*entry).token_with_equals;
                length = without_equals.wrapping_add(1);
            } else {
                token = (*entry).token;
                length = without_equals;
                // `a?.1:b`
                if token == TokenValue::QuestionPeriod && after.wrapping_sub(b'0' as u32) < 10 {
                    return false;
                }
            }
        } else if start as u8 >= ShortTokenStart::Number as u8 {
            // A number or a string, both in one test: of five tests in a row the compiler makes a jump through a table, and the processor guesses that one worse.
            if start == ShortTokenStart::String {
                length = scan_short_string(chars, first, next_desc);
                token = TokenValue::String;
            } else {
                length = scan_short_number(chars, next_desc);
                token = TokenValue::Smi;
            }
            if length == 0 {
                return false;
            }
        } else {
            return false;
        }
        let position = (*source)
            .buffer_pos
            .wrapping_add((chars as usize).wrapping_sub(rt::Pointer::address((*source).buffer_start) as usize) >> 1)
            as i32;
        // Both ends at once: who asks for the location reads them so.
        let ends = position as u32 as u64 | (position.wrapping_add(length as i32) as u32 as u64) << 32;
        (&raw mut (*next_desc).location).cast::<u64>().write_unaligned(ends);
        (*next_desc).token = token;
        let last = chars.wrapping_add(length);
        (*this).c0 = *last as u32;
        (*source).buffer_cursor = last.wrapping_add(1).into();
        (*this).saw_non_comment = true;
        true
    }

    /// Performance hack: pass through a pre-calculated "next()" value to avoid
    /// having to re-calculate it in Scan. You'd think the compiler would be able
    /// to hoist the next() calculation out of the inlined Scan method, but seems
    /// that pointer aliasing analysis fails show that this is safe.
    #[inline(always)]
    pub unsafe fn scan_with_next_desc(&self, next_desc: Ptr<TokenDesc>) {
        rt::dcheck!(next_desc == self.next_mut());
        if !Self::scan_short_token(self.p().raw(), next_desc.raw()) {
            self.scan_any_token(next_desc);
        }
        rt::dcheck!(!self.has_parser_error() || matches!(next_desc.token, TokenValue::Illegal));
    }

    #[inline(always)]
    pub unsafe fn scan(&self) { self.scan_with_next_desc(self.next); }
}

/// The number of characters in a block.
const BLOCK: usize = 16;

/// So many characters have to be left in the stream's buffer: two blocks.
const NEEDED: isize = 2 * BLOCK as isize * size_of::<u16>() as isize;

const MAX_ASCII: u32 = 127;

/// Sixteen characters as bytes. Those above 255 become 255.
#[inline(always)]
unsafe fn block_at(chars: *const u16) -> rt::x86::__m128i {
    unsafe {
        rt::x86::narrow_characters(
            rt::x86::_mm_loadu_si128(chars.cast()),
            rt::x86::_mm_loadu_si128(chars.wrapping_add(BLOCK / 2).cast()),
        )
    }
}

/// The functions below give all ones for the bytes that are what they look for.
#[inline(always)]
unsafe fn equal(block: rt::x86::__m128i, c: u8) -> rt::x86::__m128i {
    unsafe { rt::x86::_mm_cmpeq_epi8(block, rt::x86::_mm_set1_epi8(c as i8)) }
}

/// The comparison is one of signed bytes, so `first` becomes the lowest of them.
#[inline(always)]
unsafe fn in_range(block: rt::x86::__m128i, first: u8, last: u8) -> rt::x86::__m128i {
    unsafe {
        rt::x86::_mm_cmplt_epi8(
            rt::x86::_mm_add_epi8(block, rt::x86::_mm_set1_epi8((-128 - first as i32) as i8)),
            rt::x86::_mm_set1_epi8((-128 + (last as i32 - first as i32) + 1) as i8),
        )
    }
}

/// Bit i says something about character i.
#[inline(always)]
unsafe fn bits(bytes: rt::x86::__m128i) -> u32 { unsafe { rt::x86::_mm_movemask_epi8(bytes) as u32 } }

/// How many characters from the first on are parts of an identifier.
#[inline(always)]
unsafe fn identifier_length(block: rt::x86::__m128i) -> usize {
    unsafe {
        let letters = in_range(rt::x86::_mm_or_si128(block, rt::x86::_mm_set1_epi8(0x20)), b'a', b'z');
        let alphanumeric = rt::x86::_mm_or_si128(letters, in_range(block, b'0', b'9'));
        leading(bits(rt::x86::_mm_or_si128(
            alphanumeric,
            rt::x86::_mm_or_si128(equal(block, b'_'), equal(block, b'$')),
        )))
    }
}

/// For how many characters from the first on the bits are set.
#[inline(always)]
fn leading(set: u32) -> usize { set.wrapping_add(1).trailing_zeros() as usize }

/// A keyword, behind it a byte that no source has where a keyword ends, its length and its token.
#[repr(C, align(16))]
#[derive(Clone, Copy)]
struct Keyword {
    chars: [u8; 14],
    length: u8,
    token: TokenValue,
}

const KEYWORD_PLACES: usize = 128;

const NOT_ASCII: u8 = 128;

/// Where a word of `length` characters is among `KEYWORDS`, in bytes. `first_two` are its first two characters, or its only one and the one behind it.
#[inline(always)]
const fn keyword_place(first_two: u32, length: usize) -> usize {
    // The factor leaves each keyword a place of its own (experiments/scanner/factor.py). `keywords` checks it.
    let hash = first_two.wrapping_add(length as u32 * 4).wrapping_mul(0x40ea_38b9);
    (hash >> 21) as usize & (KEYWORD_PLACES - 1) * size_of::<Keyword>()
}

/// C++'s table in our order.
const fn keywords() -> [Keyword; KEYWORD_PLACES] {
    let mut keywords = [Keyword { chars: [0; 14], length: 0, token: TokenValue::Identifier }; KEYWORD_PLACES];
    let entries = unsafe { &(*rt::plain(KEYWORD_TABLE.p())).entries };
    let mut i = 0;
    while i < entries.len() {
        let entry = &entries[i];
        let mut length = 0;
        while entry[length] != 0 {
            length += 1;
        }
        // Entries without a keyword begin with a zero.
        if length != 0 {
            let place = keyword_place(entry[0] as u32 | (entry[1] as u32) << 16, length) / size_of::<Keyword>();
            assert!(keywords[place].length == 0);
            let mut k = 0;
            while k < length {
                keywords[place].chars[k] = entry[k] as u8;
                k += 1;
            }
            keywords[place].chars[length] = NOT_ASCII;
            keywords[place].length = length as u8;
            // The last byte is the token.
            keywords[place].token = unsafe { core::mem::transmute::<i8, TokenValue>(entry[15]) };
        }
        i += 1;
    }
    keywords
}

static KEYWORDS: [Keyword; KEYWORD_PLACES] = keywords();

/// A word of up to 15 characters is a keyword or an identifier. `block` begins at `chars`.
#[inline(always)]
unsafe fn keyword_or_identifier(chars: *const u16, block: rt::x86::__m128i, length: usize) -> TokenValue {
    unsafe {
        let place = keyword_place(chars.cast::<u32>().read_unaligned(), length);
        let keyword = (&raw const KEYWORDS).cast::<u8>().wrapping_add(place).cast::<Keyword>();
        let same =
            (!bits(rt::x86::_mm_cmpeq_epi8(rt::x86::_mm_load_si128(keyword.cast()), block))).trailing_zeros() as usize;
        // A keyword that only begins like the word differs at the same place.
        if same == length && (*keyword).length as usize == length { (*keyword).token } else { TokenValue::Identifier }
    }
}

/// Is there room for a literal of a block, or of two, that is written at once?
#[inline(always)]
unsafe fn has_room(desc: *mut TokenDesc, capacity: usize) -> bool {
    unsafe { UniqueArray::<u8>::size_raw(&raw const (*desc).literal_chars.backing_store) >= capacity }
}

/// Starts a literal of `length` characters and gives the place for them.
#[inline(always)]
unsafe fn start_literal(desc: *mut TokenDesc, length: usize) -> *mut u8 {
    unsafe {
        (*desc).literal_chars.position = length;
        (*desc).literal_chars.is_one_byte = true;
        UniqueArray::<u8>::begin_raw(&raw const (*desc).literal_chars.backing_store)
    }
}

/// Skips white space of any length. Null if too few characters are left in the buffer.
#[inline(never)]
unsafe fn skip_white_space(mut chars: *const u16, end: *const u16, desc: *mut TokenDesc) -> *const u16 {
    unsafe {
        loop {
            let block = block_at(chars);
            let count = leading(bits(rt::x86::_mm_or_si128(equal(block, b' '), in_range(block, b'\t', b'\r'))));
            let line_ends = bits(rt::x86::_mm_or_si128(equal(block, b'\n'), equal(block, b'\r')));
            if line_ends & (1u32 << count).wrapping_sub(1) != 0 {
                (*desc).after_line_terminator = true;
            }
            chars = chars.wrapping_add(count);
            if (end as isize).wrapping_sub(chars as isize) <= NEEDED {
                return core::ptr::null();
            }
            if count != BLOCK {
                return chars;
            }
        }
    }
}

/// Reads an identifier of more than 15 characters and gives its length. 0 if it is longer than 31. No keyword is that long.
#[inline(never)]
unsafe fn scan_long_identifier(chars: *const u16, desc: *mut TokenDesc) -> usize {
    unsafe {
        let rest = block_at(chars.wrapping_add(BLOCK));
        let more = identifier_length(rest);
        if more == BLOCK || !has_room(desc, 2 * BLOCK) {
            return 0;
        }
        let literal = start_literal(desc, more.wrapping_add(BLOCK));
        rt::x86::_mm_storeu_si128(literal.cast(), block_at(chars));
        rt::x86::_mm_storeu_si128(literal.wrapping_add(BLOCK).cast(), rest);
        more.wrapping_add(BLOCK)
    }
}

/// Reads a string of up to 15 characters without anything special in it, and gives the token's length. 0 if it isn't one.
#[inline(always)]
unsafe fn scan_short_string(chars: *const u16, quote: u32, desc: *mut TokenDesc) -> usize {
    unsafe {
        let block = block_at(chars.wrapping_add(1));
        // The quote, a backslash, control characters up to \r, or anything that isn't ASCII, whose bytes are negative.
        let ends = bits(rt::x86::_mm_or_si128(
            rt::x86::_mm_or_si128(equal(block, quote as u8), equal(block, b'\\')),
            rt::x86::_mm_cmplt_epi8(block, rt::x86::_mm_set1_epi8(b'\r' as i8 + 1)),
        ));
        if ends == 0 {
            return 0;
        }
        let length = ends.trailing_zeros() as usize;
        if *chars.wrapping_add(1).wrapping_add(length) as u32 != quote || !has_room(desc, BLOCK) {
            return 0;
        }
        rt::x86::_mm_storeu_si128(start_literal(desc, length).cast(), block);
        length.wrapping_add(2)
    }
}

/// Reads a number of up to 9 decimal digits and nothing else, which is a Smi, and gives its length. 0 if it isn't one.
#[inline(never)]
unsafe fn scan_short_number(chars: *const u16, desc: *mut TokenDesc) -> usize {
    unsafe {
        let first = *chars as u32;
        let mut value = first.wrapping_sub(b'0' as u32);
        let mut length = 1usize;
        let mut after = *chars.wrapping_add(1) as u32;
        while after.wrapping_sub(b'0' as u32) < 10 {
            // An octal number, or a decimal one that looks like it, or too long.
            if first == b'0' as u32 || length == 9 {
                return 0;
            }
            value = value.wrapping_mul(10).wrapping_add(after.wrapping_sub(b'0' as u32));
            length = length.wrapping_add(1);
            after = *chars.wrapping_add(length) as u32;
        }
        // Not a fraction, an exponent, a separator, a BigInt, hexadecimal ..
        if after > MAX_ASCII
            || after == b'.' as u32
            || after == b'\\' as u32
            || start_of(after) == ShortTokenStart::Identifier
            || !has_room(desc, BLOCK)
        {
            return 0;
        }
        (*desc).smi_value = value;
        rt::x86::_mm_storeu_si128(start_literal(desc, length).cast(), block_at(chars));
        length
    }
}

/// What an ASCII character begins.
#[inline(always)]
unsafe fn start_of(c: u32) -> ShortTokenStart {
    unsafe { *SHORT_TOKEN_STARTS.p().cast::<ShortTokenStart>().wrapping_add(c as usize) }
}

// Features shared by parsing and pre-parsing scanners.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ErrorState {
    pub message_stack: Ptr<MessageTemplate>,
    pub old_message: MessageTemplate,
    pub location_stack: Ptr<ScannerLocation>,
    pub old_location: ScannerLocation,
}

impl ErrorState {
    #[inline]
    pub unsafe fn new(message_stack: Ptr<MessageTemplate>, location_stack: Ptr<ScannerLocation>) -> Self {
        let this = Self { message_stack, old_message: *message_stack, location_stack, old_location: *location_stack };
        *this.message_stack.m() = MessageTemplate::None;
        *this.location_stack.m() = ScannerLocation::invalid();
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        *self.message_stack.m() = self.old_message;
        *self.location_stack.m() = self.old_location;
    }

    #[inline]
    pub unsafe fn move_error_to(&self, dest: Ptr<TokenDesc>) {
        if matches!(*self.message_stack, MessageTemplate::None) {
            return;
        }
        if matches!(dest.invalid_template_escape_message, MessageTemplate::None) {
            dest.m().invalid_template_escape_message = *self.message_stack;
            dest.m().invalid_template_escape_location = *self.location_stack;
        }
        *self.message_stack.m() = MessageTemplate::None;
        *self.location_stack.m() = ScannerLocation::invalid();
    }
}

impl rt::Destroy for ErrorState {
    #[inline(always)]
    unsafe fn destroy(this: *mut ErrorState) { ErrorState::destroy(&*this) }
}

// ----------------------------------------------------------------------------
// Scanner::BookmarkScope

pub static NO_BOOKMARK: rt::Const<usize> = rt::Const::new(usize::MAX - 1);

pub static BOOKMARK_WAS_APPLIED: rt::Const<usize> = rt::Const::new(usize::MAX);

impl BookmarkScope {
    pub unsafe fn set(&self, position: usize) {
        rt::dcheck!(self.bookmark == *NO_BOOKMARK.p());
        self.m().bookmark = position;
    }

    pub unsafe fn apply(&self) {
        rt::dcheck!(self.has_been_set()); // Caller hasn't called SetBookmark.
        if self.had_parser_error {
            self.scanner.set_parser_error();
        } else {
            self.scanner.reset_parser_error_flag();
            self.scanner.seek_next(self.bookmark);
        }
        self.m().bookmark = *BOOKMARK_WAS_APPLIED.p();
    }

    pub unsafe fn has_been_set(&self) -> bool {
        self.bookmark != *NO_BOOKMARK.p() && self.bookmark != *BOOKMARK_WAS_APPLIED.p()
    }

    pub unsafe fn has_been_applied(&self) -> bool { self.bookmark == *BOOKMARK_WAS_APPLIED.p() }
}

impl Scanner {
    // ----------------------------------------------------------------------------
    // Scanner

    pub unsafe fn construct(&self, source: Ptr<Utf16CharacterStream>, flags: UnoptimizedCompileFlags) {
        self.m().flags = flags;
        self.m().source = source;
        rt::construct_array(self.token_storage.p().cast::<TokenDesc>(), rt::len(self.token_storage.p()), |e_1| {
            *e_1.m() = TokenDesc::new()
        });
        self.m().found_html_comment = false;
        self.m().has_special_comments = false;
        self.m().debug_magic_comment_locations = DebugMagicCommentLocations::new();
        self.m().saw_source_mapping_url_magic_comment_at_sign = false;
        self.m().saw_magic_comment_compile_hints_all = false;
        self.m().saw_non_comment = false;
        self.m().per_function_compile_hint_positions = vector::<i32, allocator<i32>>::new();
        self.m().per_function_compile_hint_positions_idx = 0;
        self.m().octal_pos = ScannerLocation::invalid();
        self.m().octal_message = MessageTemplate::None;
        self.m().scanner_error_location = ScannerLocation::new();
        rt::dcheck!(!source.is_null());
    }

    pub unsafe fn initialize(&self) {
        // Need to capture identifiers in order to recognize "get" and "set"
        // in object literals.
        self.init();
        self.next_mut().m().after_line_terminator = true;
        self.scan();
    }

    // DCHECK(c == invalid() || base::IsInRange(c, 0u, String::MAX_CODE_POINT));
    pub unsafe fn is_invalid(c: u32) -> bool { c == Self::invalid() }
}

pub trait Advance<const CAPTURE_RAW: bool>: Sized {
    unsafe fn advance(&self);
}

impl Scanner {
    /// Returns the next token and advances input.
    #[inline(never)]
    pub unsafe fn next_mut_2(&self) -> TokenValue {
        // Rotate through tokens.
        let previous = self.current;
        self.m().current = self.next;
        // Either we already have the next token lined up, in which case next_next
        // simply becomes next. In that case we use current as new next_next and
        // clear its token to indicate that it wasn't scanned yet. Otherwise we use
        // current as next and scan into it, leaving next_next uninitialized.
        if matches!(self.next_next().token, TokenValue::Uninitialized) {
            rt::dcheck!(matches!(self.next_next_next().token, TokenValue::Uninitialized));
            self.m().next = previous;
            // User 'previous' instead of 'next_' because for some reason the compiler
            // thinks 'next_' could be modified before the entry into Scan.
            previous.m().after_line_terminator = false;
            self.scan_with_next_desc(previous);
        } else {
            self.m().next = self.next_next;
            if matches!(self.next_next_next().token, TokenValue::Uninitialized) {
                self.m().next_next = previous;
            } else {
                self.m().next_next = self.next_next_next;
                self.m().next_next_next = previous;
            }
            previous.m().token = TokenValue::Uninitialized;
            rt::dcheck!(!matches!(self.current().token, TokenValue::Uninitialized));
        }
        self.current().token
    }

    /// Scans any token.
    #[inline(never)]
    pub unsafe fn scan_any_token(&self, next_desc: Ptr<TokenDesc>) {
        next_desc.m().token = self.scan_single_token();
        next_desc.m().location.end_pos = self.source_pos();
    }

    /// Returns the token following peek()
    pub unsafe fn peek_ahead(&self) -> TokenValue {
        rt::dcheck!(!matches!(self.next_mut().token, TokenValue::Div));
        rt::dcheck!(!matches!(self.next_mut().token, TokenValue::AssignDiv));
        if !matches!(self.next_next().token, TokenValue::Uninitialized) {
            return self.next_next().token;
        }
        let temp = self.next;
        self.m().next = self.next_next;
        self.next_mut().m().after_line_terminator = false;
        self.scan();
        self.m().next_next = self.next;
        self.m().next = temp;
        self.next_next().token
    }

    /// Returns the token following peek_ahead()
    pub unsafe fn peek_ahead_ahead(&self) -> TokenValue {
        if !matches!(self.next_next_next().token, TokenValue::Uninitialized) {
            return self.next_next_next().token;
        }
        // peek_ahead() must be called first in order to call peek_ahead_ahead().
        rt::dcheck!(!matches!(self.next_next().token, TokenValue::Uninitialized));
        let temp = self.next;
        let temp_next = self.next_next;
        self.m().next = self.next_next_next;
        self.next_mut().m().after_line_terminator = false;
        self.scan();
        self.m().next_next_next = self.next;
        self.m().next_next = temp_next;
        self.m().next = temp;
        self.next_next_next().token
    }

    pub unsafe fn skip_single_html_comment(&self) -> TokenValue {
        if self.flags.is_module() {
            self.report_scanner_error_i32(self.source_pos(), MessageTemplate::HtmlCommentInModule);
            return TokenValue::Illegal;
        }
        self.skip_single_line_comment()
    }

    pub unsafe fn skip_single_line_comment(&self) -> TokenValue {
        // The line terminator at the end of the line is not considered
        // to be part of the single-line comment; it is recognized
        // separately by the lexical grammar and becomes part of the
        // stream of input elements for the syntactic grammar (see
        // ECMA-262, section 7.4).
        self.advance_to(|start: Ptr<u16>, end: Ptr<u16>| {
            find_character_skip_single_line_comment_closure(
                start,
                end,
                SkipSingleLineCommentClosure { _empty: 0 },
                |c: u16| is_line_terminator(c as u32),
            )
        });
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
    pub unsafe fn call(&self, block: CharBlock) -> u32 { block.line_terminators() }
}

impl Scanner {
    pub unsafe fn skip_magic_comment(&self, hash_or_at_sign: u32) -> TokenValue {
        self.m().has_special_comments = true;
        self.try_to_parse_magic_comment(hash_or_at_sign);
        if is_line_terminator(self.c0) || self.c0 == Self::END_OF_INPUT {
            return TokenValue::Whitespace;
        }
        self.skip_single_line_comment()
    }
}

pub unsafe fn process_per_function_compile_hints(
    data: Ptr<Vector<u8>>,
    current_position: i32,
    positions: Ptr<vector<i32, allocator<i32>>>,
) {
    // Compile hints are relative to the position of the comment end.
    let mut last_position = current_position;
    let mut pos: usize = 0;
    let char_data = data.data().cast::<i8>();
    while pos < data.length() as usize {
        let delta = vlq_base64_decode(char_data, data.length() as usize, pos.p());
        if delta == i32::MIN {
            // Invalid data, bail out and clear the data we read so far. (Not using
            // the data until the invalid portion is consistent with 2-byte data not
            // being handled at all.)
            positions.clear();
            return;
        }
        last_position = last_position.wrapping_add(delta);
        positions.push_back_copy(last_position);
    }
    positions.shrink_to_fit();
}

impl Scanner {
    /// Scans the value of a magic comment, starting at the '=', calling on_char
    /// for each value character. Returns the value's location, or
    /// Location::invalid() if anything but whitespace follows the value on the
    /// line.
    pub unsafe fn scan_magic_comment_value(&self, on_char: impl Fn(u32) + Copy) -> ScannerLocation {
        // DCHECK_EQ(c0, '=');
        self.advance_no_capture_raw();
        while is_white_space(self.c0) {
            self.advance_no_capture_raw();
        }
        let value_beg_pos = self.source_pos();
        while self.c0 != Self::END_OF_INPUT && !is_white_space_or_line_terminator(self.c0) {
            self.advance_no_capture_raw();
        }
        let value_location = ScannerLocation::with_beg_pos(value_beg_pos, self.source_pos());
        // Allow whitespace at the end.
        while self.c0 != Self::END_OF_INPUT && !is_line_terminator(self.c0) {
            if !is_white_space(self.c0) {
                return ScannerLocation::invalid();
            }
            self.advance_no_capture_raw();
        }
        value_location
    }

    pub unsafe fn scan_magic_comment_value_2(&self, on_char: impl Fn(u32) + Copy) -> ScannerLocation {
        // DCHECK_EQ(c0, '=');
        self.advance_no_capture_raw();
        while is_white_space(self.c0) {
            self.advance_no_capture_raw();
        }
        let value_beg_pos = self.source_pos();
        while self.c0 != Self::END_OF_INPUT && !is_white_space_or_line_terminator(self.c0) {
            on_char(self.c0);
            self.advance_no_capture_raw();
        }
        let value_location = ScannerLocation::with_beg_pos(value_beg_pos, self.source_pos());
        // Allow whitespace at the end.
        while self.c0 != Self::END_OF_INPUT && !is_line_terminator(self.c0) {
            if !is_white_space(self.c0) {
                return ScannerLocation::invalid();
            }
            self.advance_no_capture_raw();
        }
        value_location
    }

    pub unsafe fn try_to_parse_magic_comment(&self, hash_or_at_sign: u32) {
        // Magic comments are of the form: //[#@]\s<name>=\s*<value>\s*.* and this
        // function will just return if it cannot parse a magic comment.
        rt::dcheck!(!is_white_space_or_line_terminator(Self::END_OF_INPUT));
        if !is_white_space(self.c0) {
            return;
        }
        self.advance_no_capture_raw();
        rt::scoped!(LiteralBuffer, name = LiteralBuffer::new());
        name.start();
        while self.c0 != Self::END_OF_INPUT && !is_white_space_or_line_terminator(self.c0) && self.c0 != b'=' as u32 {
            name.add_char_u32(self.c0);
            self.advance_no_capture_raw();
        }
        if !name.is_one_byte() {
            return;
        }
        let name_literal = name.one_byte_literal();
        // The debug magic comment values are recorded as source locations, so that
        // they can be created as substrings of the source instead of being copied.
        let mut value_location: Ptr<ScannerLocation> = Ptr::null();
        let mut is_compile_hints = false;
        if name_literal.eq_vector(static_one_byte_vector::<10>(Ptr::new(rt::literal(b"sourceURL\0")))) {
            value_location = self.debug_magic_comment_locations.source_url.p();
        } else if name_literal.eq_vector(static_one_byte_vector::<17>(Ptr::new(rt::literal(b"sourceMappingURL\0")))) {
            value_location = self.debug_magic_comment_locations.source_mapping_url.p();
            rt::dcheck!(hash_or_at_sign == b'#' as u32 || hash_or_at_sign == b'@' as u32);
            self.m().saw_source_mapping_url_magic_comment_at_sign = hash_or_at_sign == b'@' as u32;
        } else if !self.saw_non_comment
            && name_literal
                .eq_vector(static_one_byte_vector::<25>(Ptr::new(rt::literal(b"allFunctionsCalledOnLoad\0"))))
            && hash_or_at_sign == b'#' as u32
            && self.c0 != b'=' as u32
        {
            self.m().saw_magic_comment_compile_hints_all = true;
        } else if name_literal
            .eq_vector(static_one_byte_vector::<22>(Ptr::new(rt::literal(b"functionsCalledOnLoad\0"))))
            && hash_or_at_sign == b'#' as u32
        {
            is_compile_hints = true;
        } else if name_literal.eq_vector(static_one_byte_vector::<8>(Ptr::new(rt::literal(b"debugId\0"))))
            && hash_or_at_sign == b'#' as u32
        {
            value_location = self.debug_magic_comment_locations.debug_id.p();
        } else {
            return;
        }
        if self.c0 != b'=' as u32 {
            return;
        }
        if !is_compile_hints {
            rt::dcheck!(!value_location.is_null());
            *value_location.m() = self.scan_magic_comment_value(|_: u32| {});
            return;
        }
        rt::scoped!(LiteralBuffer, value = LiteralBuffer::new());
        value.start();
        let value_location_in_source = self.scan_magic_comment_value_2({
            let value = value.p();
            move |c: u32| {
                value.add_char_u32(c);
            }
        });
        // A value followed by trailing garbage is treated as empty, which clears
        // the previously recorded compile hints.
        if !value_location_in_source.is_valid() {
            value.start();
        }
        if !value.is_one_byte() {
            return;
        }
        self.per_function_compile_hint_positions.clear();
        self.m().per_function_compile_hint_positions_idx = 0;
        process_per_function_compile_hints(
            Ptr::to(&mut value.one_byte_literal()),
            self.source_pos(),
            self.per_function_compile_hint_positions.p(),
        );
    }

    pub unsafe fn has_per_function_compile_hint(&self, position: i32) -> bool {
        // Allow off-by-<slack> in the compile hints positions, to account for adding
        // newlines at the end of the comment, function positions being off-by-one,
        // etc.
        let slack: i32 = 3;
        while self.per_function_compile_hint_positions_idx < self.per_function_compile_hint_positions.size()
            && *self.per_function_compile_hint_positions.index_mut(self.per_function_compile_hint_positions_idx)
                < position.wrapping_sub(slack)
        {
            self.m().per_function_compile_hint_positions_idx =
                self.per_function_compile_hint_positions_idx.wrapping_add(1);
        }
        if self.per_function_compile_hint_positions_idx >= self.per_function_compile_hint_positions.size() {
            return false;
        }
        let hint_position =
            *self.per_function_compile_hint_positions.index_mut(self.per_function_compile_hint_positions_idx);
        hint_position >= position.wrapping_sub(slack) && hint_position <= position.wrapping_add(slack)
    }

    pub unsafe fn skip_multi_line_comment(&self) -> TokenValue {
        rt::dcheck!(self.c0 == b'*' as u32);
        // Until we see the first newline, check for * and newline characters.
        if !self.next_mut().after_line_terminator {
            loop {
                self.advance_until(ScannerSkipMultiLineCommentClosure { _empty: 0 });
                while self.c0 == b'*' as u32 {
                    self.advance_no_capture_raw();
                    if self.c0 == b'/' as u32 {
                        self.advance_no_capture_raw();
                        return TokenValue::Whitespace;
                    }
                }
                if is_line_terminator(self.c0) {
                    self.next_mut().m().after_line_terminator = true;
                    break;
                }
                if self.c0 == Self::END_OF_INPUT {
                    break;
                }
            }
        }
        // After we've seen newline, simply try to find '*/'.
        while self.c0 != Self::END_OF_INPUT {
            self.advance_to(|start: Ptr<u16>, end: Ptr<u16>| {
                find_character_skip_multi_line_comment_closure(
                    start,
                    end,
                    ScannerSkipMultiLineCommentClosure_2 { _empty: 0 },
                    |c: u16| c == b'*' as u16,
                )
            });
            while self.c0 == b'*' as u32 {
                self.advance_no_capture_raw();
                if self.c0 == b'/' as u32 {
                    self.advance_no_capture_raw();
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
    pub unsafe fn call(&self, c0: u32) -> bool {
        if c0 > Scanner::MAX_ASCII as u32 {
            return is_line_terminator(c0);
        }
        let char_flags = *CHARACTER_SCAN_FLAGS.p().cast::<u8>().offset(c0 as isize);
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
    pub unsafe fn call(&self, block: CharBlock) -> u32 { block.stars() }
}

impl Scanner {
    /// Scans a possible HTML comment -- begins with '<!'.
    pub unsafe fn scan_html_comment(&self) -> TokenValue {
        // Check for <!-- comments.
        rt::dcheck!(self.c0 == b'!' as u32);
        self.advance_no_capture_raw();
        if self.c0 != b'-' as u32 || self.peek_2() != b'-' as u32 {
            self.push_back(b'!' as u32); // undo Advance()
            return TokenValue::LessThan;
        }
        self.advance_no_capture_raw();
        self.m().found_html_comment = true;
        self.m().has_special_comments = true;
        self.skip_single_html_comment()
    }

    /// Seek forward to the given position.  This operation does not
    /// work in general, for instance when there are pushed back
    /// characters, but works for seeking forward until simple delimiter
    /// tokens, which is what it is used for.
    pub unsafe fn seek_forward(&self, pos: i32) {
        // After this call, we will have the token at the given position as
        // the "next" token. The "current" token will be invalid.
        if pos == self.next_mut().location.beg_pos {
            return;
        }
        let current_pos = self.source_pos();
        rt::dcheck!(self.next_mut().location.end_pos == current_pos);
        // Positions inside the lookahead token aren't supported.
        check_ge!(pos, current_pos, c"pos >= current_pos");
        if pos != current_pos {
            self.source.seek(pos as usize);
            self.advance_no_capture_raw();
            // This function is only called to seek to the location
            // of the end of a function (at the "}" token). It doesn't matter
            // whether there was a line terminator in the part we skip.
            self.next_mut().m().after_line_terminator = false;
        }
        self.scan();
    }

    /// Scans an escape-sequence which is part of a string and adds the
    /// decoded character to the current literal. Returns true if a pattern
    /// is scanned.
    pub unsafe fn scan_escape_no_capture_raw(&self) -> bool {
        let mut c = self.c0;
        self.advance_no_capture_raw();
        // Skip escaped newlines.
        // DCHECK(!unibrow::is_line_terminator(END_OF_INPUT));
        if is_line_terminator(c) {
            // Allow escaped CR+LF newlines in multiline string literals.
            if is_carriage_return(c) && is_line_feed(self.c0) {
                self.advance_no_capture_raw();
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
                c = self.scan_unicode_escape::<false>();
                if Self::is_invalid(c) {
                    return false;
                }
            }
            118 /* 'v' */ => {
                c = 11;
            }
            120 /* 'x' */ => {
                c = self.scan_hex_number::<false, { MessageTemplate::InvalidHexEscapeSequence as i32 }>(2);
                if Self::is_invalid(c) {
                    return false;
                }
            }
            48 /* '0' */ | 49 /* '1' */ | 50 /* '2' */ | 51 /* '3' */ | 52 /* '4' */ | 53 /* '5' */ | 54 /* '6' */ | 55 /* '7' */ => {
                c = self.scan_octal_escape::<false, { MessageTemplate::StrictOctalEscape as i32 }>(c, 2);
            }
            56 /* '8' */ | 57 /* '9' */ => {
                // '\8' and '\9' are disallowed in strict mode.
                // Reuse the octal error state to propagate the error.
                self.m().octal_pos = ScannerLocation::with_beg_pos(self.source_pos().wrapping_sub(2), self.source_pos().wrapping_sub(1));
                self.m().octal_message = MessageTemplate::Strict8Or9Escape;
            }
            _ => {}
        }
        // Other escaped characters are interpreted as their non-escaped version.
        self.add_literal_char(c);
        true
    }

    pub unsafe fn scan_escape_capture_raw(&self) -> bool {
        let mut c = self.c0;
        self.advance_capture_raw();
        // Skip escaped newlines.
        // DCHECK(!unibrow::is_line_terminator(END_OF_INPUT));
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
                c = self.scan_unicode_escape::<true>();
                if Self::is_invalid(c) {
                    return false;
                }
            }
            118 /* 'v' */ => {
                c = 11;
            }
            120 /* 'x' */ => {
                c = self.scan_hex_number::<true, { MessageTemplate::InvalidHexEscapeSequence as i32 }>(2);
                if Self::is_invalid(c) {
                    return false;
                }
            }
            48 /* '0' */ | 49 /* '1' */ | 50 /* '2' */ | 51 /* '3' */ | 52 /* '4' */ | 53 /* '5' */ | 54 /* '6' */ | 55 /* '7' */ => {
                c = self.scan_octal_escape::<true, { MessageTemplate::TemplateOctalLiteral as i32 }>(c, 2);
            }
            56 /* '8' */ | 57 /* '9' */ => {
                // '\8' and '\9' are disallowed in strict mode.
                // Reuse the octal error state to propagate the error.
                self.m().octal_pos = ScannerLocation::with_beg_pos(self.source_pos().wrapping_sub(2), self.source_pos().wrapping_sub(1));
                self.m().octal_message = MessageTemplate::Template8Or9Escape;
            }
            _ => {}
        }
        // Other escaped characters are interpreted as their non-escaped version.
        self.add_literal_char(c);
        true
    }

    pub unsafe fn scan_string(&self) -> TokenValue {
        let quote = self.c0;
        self.next_mut().literal_chars.start();
        loop {
            // Consumed ASCII characters are bulk-appended to the literal buffer via
            // the range callback. Non-ASCII characters terminate the range scan and
            // are handled by the outer loop below (via the final add_literal_char),
            // which keeps the common all-ASCII scan fast.
            self.advance_to_with_on_range(
                move |start: Ptr<u16>, end: Ptr<u16>| {
                    find_character_scan_string_closure(start, end, ScanStringClosure { quote }, |c: u16| {
                        c as i32 > Self::MAX_ASCII
                            || may_terminate_string(*CHARACTER_SCAN_FLAGS.p().cast::<u8>().offset(c as isize))
                    })
                },
                move |start: Ptr<u16>, end: Ptr<u16>| {
                    self.next_mut().literal_chars.add_range_from_utf16(start, end);
                },
            );
            while self.c0 == 92 {
                self.advance_no_capture_raw();
                // TODO(verwaest): Check whether we can remove the additional check.
                if self.c0 == Self::END_OF_INPUT || !self.scan_escape_no_capture_raw() {
                    return TokenValue::Illegal;
                }
            }
            if self.c0 == quote {
                self.advance_no_capture_raw();
                return TokenValue::String;
            }
            if self.c0 == Self::END_OF_INPUT || is_string_literal_line_terminator(self.c0) {
                return TokenValue::Illegal;
            }
            self.add_literal_char(self.c0);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScanStringClosure {
    pub quote: u32,
}

impl ScanStringClosure {
    #[inline]
    pub unsafe fn call(&self, block: CharBlock) -> u32 { block.string_terminators(self.quote as i8) }
}

impl Scanner {
    pub unsafe fn scan_private_name(&self) -> TokenValue {
        self.next_mut().literal_chars.start();
        rt::dcheck!(self.c0 == b'#' as u32);
        rt::dcheck!(!is_identifier_start(Self::END_OF_INPUT));
        let pos = self.source_pos();
        self.advance_no_capture_raw();
        if is_identifier_start(self.c0) || (self.combine_surrogate_pair() && is_identifier_start(self.c0)) {
            self.add_literal_char_i8(b'#' as i8);
            let token = self.scan_identifier_or_keyword_inner();
            return if matches!(token, TokenValue::Illegal) { TokenValue::Illegal } else { TokenValue::PrivateName };
        }
        self.report_scanner_error_i32(pos, MessageTemplate::InvalidOrUnexpectedToken);
        TokenValue::Illegal
    }

    pub unsafe fn scan_template_span(&self) -> TokenValue {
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
            scanner_error_state = ErrorState::new(self.scanner_error.p(), self.scanner_error_location.p())
        );
        rt::scoped!(ErrorState, octal_error_state = ErrorState::new(self.octal_message.p(), self.octal_pos.p()));
        let mut result = TokenValue::TemplateSpan;
        self.next_mut().literal_chars.start();
        self.next_mut().raw_literal_chars.start();
        let capture_raw = true;
        loop {
            let mut c = self.c0;
            if c == b'`' as u32 {
                self.advance_no_capture_raw(); // Consume '`'
                result = TokenValue::TemplateTail;
                break;
            } else if c == b'$' as u32 && self.peek_2() == b'{' as u32 {
                self.advance_no_capture_raw(); // Consume '$'
                self.advance_no_capture_raw(); // Consume '{'
                break;
            } else if c == 92 {
                self.advance_no_capture_raw(); // Consume '\\'
                rt::dcheck!(!is_line_terminator(Self::END_OF_INPUT));
                if capture_raw {
                    self.add_raw_literal_char(92);
                }
                if is_line_terminator(self.c0) {
                    // The TV of LineContinuation :: \ LineTerminatorSequence is the empty
                    // code unit sequence.
                    let mut last_char = self.c0;
                    self.advance_no_capture_raw();
                    if last_char == 13 {
                        // Also skip \n.
                        if self.c0 == b'\n' as u32 {
                            self.advance_no_capture_raw();
                        }
                        last_char = b'\n' as u32;
                    }
                    if capture_raw {
                        self.add_raw_literal_char(last_char);
                    }
                } else {
                    self.scan_escape_capture_raw();
                    // DCHECK_EQ(!success, has_error());
                    // For templates, invalid escape sequence checking is handled in the
                    // parser.
                    scanner_error_state.move_error_to(self.next);
                    octal_error_state.move_error_to(self.next);
                }
            } else if c == Self::END_OF_INPUT {
                // Unterminated template literal
                break;
            } else if c == 13 {
                self.advance_no_capture_raw(); // Consume c.
                // The TRV of LineTerminatorSequence :: <CR> is the CV 0x000A.
                // The TRV of LineTerminatorSequence :: <CR><LF> is the sequence
                // consisting of the CV 0x000A.
                if self.c0 == b'\n' as u32 {
                    self.advance_no_capture_raw(); // Consume '\n'
                }
                // Not add_literal_char('\n'): the one for a char only works in a literal
                // of one-byte characters.
                c = b'\n' as u32;
                if capture_raw {
                    self.add_raw_literal_char(c);
                }
                self.add_literal_char(c);
            } else {
                if capture_raw {
                    self.add_raw_literal_char(c);
                }
                self.add_literal_char(c);
                // Consume c, and the ASCII characters after it that are ordinary, too.
                self.advance_to_with_on_range(
                    |start: Ptr<u16>, end: Ptr<u16>| {
                        find_character_scan_template_span_closure(
                            start,
                            end,
                            ScanTemplateSpanClosure { _empty: 0 },
                            |c: u16| {
                                c as i32 > Self::MAX_ASCII || c == b'`' as u16 || c == b'$' as u16 || c == 92 || c == 13
                            },
                        )
                    },
                    move |start: Ptr<u16>, end: Ptr<u16>| {
                        if capture_raw {
                            self.next_mut().raw_literal_chars.add_range_from_utf16(start, end);
                        }
                        self.next_mut().literal_chars.add_range_from_utf16(start, end);
                    },
                );
            }
        }
        self.next_mut().m().location.end_pos = self.source_pos();
        self.next_mut().m().token = result;
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScanTemplateSpanClosure {
    pub _empty: u8,
}

impl ScanTemplateSpanClosure {
    #[inline]
    pub unsafe fn call(&self, block: CharBlock) -> u32 { block.template_terminators() }
}

impl Scanner {
    pub unsafe fn scan_digits_with_numeric_separators(
        &self,
        predicate: Option<unsafe fn(u32) -> bool>,
        is_check_first_digit: bool,
    ) -> bool {
        // we must have at least one digit after 'x'/'b'/'o'
        if is_check_first_digit && !rt::known(predicate)(self.c0) {
            return false;
        }
        let mut separator_seen = false;
        while rt::known(predicate)(self.c0) || self.c0 == b'_' as u32 {
            if self.c0 == b'_' as u32 {
                self.advance_no_capture_raw();
                if self.c0 == b'_' as u32 {
                    self.report_scanner_error(
                        Ptr::to(&mut ScannerLocation::with_beg_pos(
                            self.source_pos(),
                            self.source_pos().wrapping_add(1),
                        )),
                        MessageTemplate::ContinuousNumericSeparator,
                    );
                    return false;
                }
                separator_seen = true;
                continue;
            }
            separator_seen = false;
            self.add_literal_char_advance();
        }
        if separator_seen {
            self.report_scanner_error(
                Ptr::to(&mut ScannerLocation::with_beg_pos(self.source_pos(), self.source_pos().wrapping_add(1))),
                MessageTemplate::TrailingNumericSeparator,
            );
            return false;
        }
        true
    }

    pub unsafe fn scan_decimal_digits(&self, allow_numeric_separator: bool) -> bool {
        if allow_numeric_separator {
            return self.scan_digits_with_numeric_separators(Some(is_decimal_digit), false);
        }
        while is_decimal_digit(self.c0) {
            self.add_literal_char_advance();
        }
        if self.c0 == b'_' as u32 {
            self.report_scanner_error(
                Ptr::to(&mut ScannerLocation::with_beg_pos(self.source_pos(), self.source_pos().wrapping_add(1))),
                MessageTemplate::InvalidOrUnexpectedToken,
            );
            return false;
        }
        true
    }

    pub unsafe fn scan_decimal_as_smi_with_numeric_separators(&self, value: Ptr<usize>) -> bool {
        let mut separator_seen = false;
        while is_decimal_digit(self.c0) || self.c0 == b'_' as u32 {
            if self.c0 == b'_' as u32 {
                self.advance_no_capture_raw();
                if self.c0 == b'_' as u32 {
                    self.report_scanner_error(
                        Ptr::to(&mut ScannerLocation::with_beg_pos(
                            self.source_pos(),
                            self.source_pos().wrapping_add(1),
                        )),
                        MessageTemplate::ContinuousNumericSeparator,
                    );
                    return false;
                }
                separator_seen = true;
                continue;
            }
            separator_seen = false;
            *value.m() = 10usize.wrapping_mul(*value).wrapping_add(self.c0.wrapping_sub(b'0' as u32) as usize);
            let first_char = self.c0;
            self.advance_no_capture_raw();
            self.add_literal_char(first_char);
        }
        if separator_seen {
            self.report_scanner_error(
                Ptr::to(&mut ScannerLocation::with_beg_pos(self.source_pos(), self.source_pos().wrapping_add(1))),
                MessageTemplate::TrailingNumericSeparator,
            );
            return false;
        }
        true
    }

    /// Optimized function to scan decimal number as Smi.
    pub unsafe fn scan_decimal_as_smi(&self, value: Ptr<usize>, allow_numeric_separator: bool) -> bool {
        if allow_numeric_separator {
            return self.scan_decimal_as_smi_with_numeric_separators(value);
        }
        while is_decimal_digit(self.c0) {
            *value.m() = 10usize.wrapping_mul(*value).wrapping_add(self.c0.wrapping_sub(b'0' as u32) as usize);
            let first_char = self.c0;
            self.advance_no_capture_raw();
            self.add_literal_char(first_char);
        }
        true
    }

    pub unsafe fn scan_binary_digits(&self) -> bool {
        self.scan_digits_with_numeric_separators(Some(is_binary_digit), true)
    }

    pub unsafe fn scan_octal_digits(&self) -> bool {
        self.scan_digits_with_numeric_separators(Some(is_octal_digit), true)
    }

    pub unsafe fn scan_implicit_octal_digits(&self, start_pos: i32, kind: Ptr<NumberKind>) -> bool {
        rt::dcheck!(matches!(*kind, NumberKind::IMPLICIT_OCTAL));
        loop {
            // (possible) octal number
            if is_non_octal_decimal_digit(self.c0) {
                *kind.m() = NumberKind::DECIMAL_WITH_LEADING_ZERO;
                return true;
            }
            if !is_octal_digit(self.c0) {
                // Octal literal finished.
                self.m().octal_pos = ScannerLocation::with_beg_pos(start_pos, self.source_pos());
                self.m().octal_message = MessageTemplate::StrictOctalLiteral;
                return true;
            }
            self.add_literal_char_advance();
        }
    }

    pub unsafe fn scan_hex_digits(&self) -> bool { self.scan_digits_with_numeric_separators(Some(is_hex_digit), true) }

    pub unsafe fn scan_signed_integer(&self) -> bool {
        if self.c0 == b'+' as u32 || self.c0 == b'-' as u32 {
            self.add_literal_char_advance();
        }
        // we must have at least one decimal digit after 'e'/'E'
        if !is_decimal_digit(self.c0) {
            return false;
        }
        self.scan_decimal_digits(true)
    }

    pub unsafe fn scan_number(&self, mut seen_period: bool) -> TokenValue {
        rt::dcheck!(is_decimal_digit(self.c0)); // the first digit of the number or the fraction
        let mut kind = NumberKind::DECIMAL;
        self.next_mut().literal_chars.start();
        let mut at_start = !seen_period;
        let start_pos = self.source_pos(); // For reporting octal positions.
        if seen_period {
            // we have already seen a decimal point of the float
            self.add_literal_char_i8(b'.' as i8);
            if self.c0 == b'_' as u32 {
                return TokenValue::Illegal;
            }
            // we know we have at least one digit
            if !self.scan_decimal_digits(true) {
                return TokenValue::Illegal;
            }
        } else {
            // if the first character is '0' we must check for octals and hex
            if self.c0 == b'0' as u32 {
                self.add_literal_char_advance();
                // either 0, 0exxx, 0Exxx, 0.xxx, a hex number, a binary number or
                // an octal number.
                if ascii_alpha_to_lower(self.c0) == b'x' as i32 {
                    self.add_literal_char_advance();
                    kind = NumberKind::HEX;
                    if !self.scan_hex_digits() {
                        return TokenValue::Illegal;
                    }
                } else if ascii_alpha_to_lower(self.c0) == b'o' as i32 {
                    self.add_literal_char_advance();
                    kind = NumberKind::OCTAL;
                    if !self.scan_octal_digits() {
                        return TokenValue::Illegal;
                    }
                } else if ascii_alpha_to_lower(self.c0) == b'b' as i32 {
                    self.add_literal_char_advance();
                    kind = NumberKind::BINARY;
                    if !self.scan_binary_digits() {
                        return TokenValue::Illegal;
                    }
                } else if is_octal_digit(self.c0) {
                    kind = NumberKind::IMPLICIT_OCTAL;
                    if !self.scan_implicit_octal_digits(start_pos, kind.p()) {
                        return TokenValue::Illegal;
                    }
                    if matches!(kind, NumberKind::DECIMAL_WITH_LEADING_ZERO) {
                        at_start = false;
                    }
                } else if is_non_octal_decimal_digit(self.c0) {
                    kind = NumberKind::DECIMAL_WITH_LEADING_ZERO;
                } else if self.c0 == b'_' as u32 {
                    self.report_scanner_error(
                        Ptr::to(&mut ScannerLocation::with_beg_pos(
                            self.source_pos(),
                            self.source_pos().wrapping_add(1),
                        )),
                        MessageTemplate::ZeroDigitNumericSeparator,
                    );
                    return TokenValue::Illegal;
                }
            }
            // Parse decimal digits and allow trailing fractional part.
            if self.is_decimal_number_kind(kind) {
                let allow_numeric_separator = !matches!(kind, NumberKind::DECIMAL_WITH_LEADING_ZERO);
                // This is an optimization for parsing Decimal numbers as Smi's.
                if at_start {
                    let mut value: usize = 0;
                    // scan subsequent decimal digits
                    if !self.scan_decimal_as_smi(value.p(), allow_numeric_separator) {
                        return TokenValue::Illegal;
                    }
                    if self.next_mut().literal_chars.one_byte_literal().length() <= 10
                        && value <= Smi::MAX_VALUE as usize
                        && self.c0 != b'.' as u32
                        && !is_identifier_start(self.c0)
                    {
                        self.next_mut().m().smi_value = value as u32;
                        if matches!(kind, NumberKind::DECIMAL_WITH_LEADING_ZERO) {
                            self.m().octal_pos = ScannerLocation::with_beg_pos(start_pos, self.source_pos());
                            self.m().octal_message = MessageTemplate::StrictDecimalWithLeadingZero;
                        }
                        return TokenValue::Smi;
                    }
                }
                if !self.scan_decimal_digits(allow_numeric_separator) {
                    return TokenValue::Illegal;
                }
                if self.c0 == b'.' as u32 {
                    seen_period = true;
                    self.add_literal_char_advance();
                    if self.c0 == b'_' as u32 {
                        return TokenValue::Illegal;
                    }
                    if !self.scan_decimal_digits(true) {
                        return TokenValue::Illegal;
                    }
                }
            }
        }
        let mut is_bigint = false;
        if self.c0 == b'n' as u32 && !seen_period && self.is_valid_bigint_kind(kind) {
            // Check that the literal is within our limits for BigInt length.
            // For simplicity, use 4 bits per character to calculate the maximum
            // allowed literal length.
            let length = self
                .source_pos()
                .wrapping_sub(start_pos)
                .wrapping_sub(if !matches!(kind, NumberKind::DECIMAL) { 2 } else { 0 });
            if length > MAX_BIGINT_CHARACTERS {
                self.report_scanner_error(
                    Ptr::to(&mut ScannerLocation::with_beg_pos(start_pos, self.source_pos())),
                    MessageTemplate::BigIntTooBig,
                );
                return TokenValue::Illegal;
            }
            is_bigint = true;
            self.advance_no_capture_raw();
        } else if ascii_alpha_to_lower(self.c0) == b'e' as i32 {
            // scan exponent, if any
            rt::dcheck!(!matches!(kind, NumberKind::HEX)); // 'e'/'E' must be scanned as part of the hex number
            if !self.is_decimal_number_kind(kind) {
                return TokenValue::Illegal;
            }
            // scan exponent
            self.add_literal_char_advance();
            if !self.scan_signed_integer() {
                return TokenValue::Illegal;
            }
        }
        // The source character immediately following a numeric literal must
        // not be an identifier start or a decimal digit; see ECMA-262
        // section 7.8.3, page 17 (note that we read only one decimal digit
        // if the value is 0).
        if is_decimal_digit(self.c0) || is_identifier_start(self.c0) {
            return TokenValue::Illegal;
        }
        if matches!(kind, NumberKind::DECIMAL_WITH_LEADING_ZERO) {
            self.m().octal_pos = ScannerLocation::with_beg_pos(start_pos, self.source_pos());
            self.m().octal_message = MessageTemplate::StrictDecimalWithLeadingZero;
        }
        self.next_mut().m().number_kind = kind;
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
    pub unsafe fn scan_identifier_unicode_escape(&self) -> u32 {
        self.advance_no_capture_raw();
        if self.c0 != b'u' as u32 {
            return Self::invalid();
        }
        self.advance_no_capture_raw();
        self.scan_unicode_escape::<false>()
    }

    pub unsafe fn scan_identifier_or_keyword_inner_slow(
        &self,
        mut escaped: bool,
        mut can_be_keyword: bool,
    ) -> TokenValue {
        loop {
            if self.c0 == 92 {
                escaped = true;
                let c = self.scan_identifier_unicode_escape();
                // Only allow legal identifier part characters.
                // TODO(verwaest): Make this true.
                // DCHECK(!is_identifier_part('\'));
                rt::dcheck!(!is_identifier_part(Self::invalid()));
                if c == 92 || !is_identifier_part(c) {
                    return TokenValue::Illegal;
                }
                can_be_keyword = can_be_keyword && char_can_be_keyword(c);
                self.add_literal_char(c);
            } else if is_identifier_part(self.c0) || (self.combine_surrogate_pair() && is_identifier_part(self.c0)) {
                can_be_keyword = can_be_keyword && char_can_be_keyword(self.c0);
                self.add_literal_char_advance();
            } else {
                break;
            }
        }
        if can_be_keyword && self.next_mut().literal_chars.is_one_byte() {
            let chars = self.next_mut().literal_chars.one_byte_literal();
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
    pub unsafe fn scan_regexp_pattern(&self) -> bool {
        rt::dcheck!(matches!(self.next_next().token, TokenValue::Uninitialized));
        rt::dcheck!(
            matches!(self.next_mut().token, TokenValue::Div) || matches!(self.next_mut().token, TokenValue::AssignDiv)
        );
        // Scan: ('/' | '/=') RegularExpressionBody '/' RegularExpressionFlags
        let mut in_character_class = false;
        // Scan regular expression body: According to ECMA-262, 3rd, 7.8.5,
        // the scanner should pass uninterpreted bodies to the RegExp
        // constructor.
        self.next_mut().literal_chars.start();
        if matches!(self.next_mut().token, TokenValue::AssignDiv) {
            self.add_literal_char_i8(b'=' as i8);
        }
        while self.c0 != b'/' as u32 || in_character_class {
            if self.c0 == Self::END_OF_INPUT || is_line_terminator(self.c0) {
                return false;
            }
            if self.c0 == 92 {
                // Escape sequence.
                self.add_literal_char_advance();
                if self.c0 == Self::END_OF_INPUT || is_line_terminator(self.c0) {
                    return false;
                }
                self.add_literal_char_advance();
                // If the escape allows more characters, i.e., \x??, \u????, or \c?,
                // only "safe" characters are allowed (letters, digits, underscore),
                // otherwise the escape isn't valid and the invalid character has
                // its normal meaning. I.e., we can just continue scanning without
                // worrying whether the following characters are part of the escape
                // or not, since any '/', '\\' or '[' is guaranteed to not be part
                // of the escape sequence.
            } else {
                // Unescaped character.
                if self.c0 == b'[' as u32 {
                    in_character_class = true;
                }
                if self.c0 == b']' as u32 {
                    in_character_class = false;
                }
                self.add_literal_char_advance();
            }
        }
        self.advance_no_capture_raw(); // consume '/'
        self.next_mut().m().token = TokenValue::RegExpLiteral;
        true
    }

    /// Scans the input as regular expression flags. Returns the flags on success.
    pub unsafe fn scan_regexp_flags(&self) -> optional_3<Flags<i32, i32, i32>> {
        rt::dcheck!(matches!(self.next_mut().token, TokenValue::RegExpLiteral));
        let flags = Flags::<i32, i32, i32>::new();
        self.next_mut().literal_chars.start();
        while is_identifier_part(self.c0) {
            let maybe_flag = JSRegExp::flag_from_char(self.c0 as i8);
            if !maybe_flag.has_value() {
                return optional_3::new();
            }
            let flag = *maybe_flag.value_mut();
            if bitand_4(flags, flag).to_mask_type() != 0 {
                return optional_3::new();
            }
            self.add_literal_char_advance();
            flags.bitor_assign(flag);
        }
        self.next_mut().m().location.end_pos = self.source_pos();
        optional_3::from_value(flags)
    }

    pub unsafe fn current_symbol(&self, ast_value_factory: Ptr<AstValueFactory>) -> Ptr<AstRawString> {
        if self.is_literal_one_byte() {
            return ast_value_factory.get_one_byte_string_from_buffer(self.literal_one_byte_string());
        }
        ast_value_factory.get_two_byte_string(self.literal_two_byte_string())
    }

    pub unsafe fn next_symbol(&self, ast_value_factory: Ptr<AstValueFactory>) -> Ptr<AstRawString> {
        if self.is_next_literal_one_byte() {
            return ast_value_factory.get_one_byte_string_from_buffer(self.next_literal_one_byte_string());
        }
        ast_value_factory.get_two_byte_string(self.next_literal_two_byte_string())
    }

    pub unsafe fn current_raw_symbol(&self, ast_value_factory: Ptr<AstValueFactory>) -> Ptr<AstRawString> {
        if self.is_raw_literal_one_byte() {
            return ast_value_factory.get_one_byte_string_from_buffer(self.raw_literal_one_byte_string());
        }
        ast_value_factory.get_two_byte_string(self.raw_literal_two_byte_string())
    }

    pub unsafe fn double_value(&self) -> f64 {
        rt::dcheck!(self.is_literal_one_byte());
        match self.current().number_kind {
            NumberKind::IMPLICIT_OCTAL => implicit_octal_string_to_double(self.literal_one_byte_string()),
            NumberKind::BINARY => binary_string_to_double(self.literal_one_byte_string()),
            NumberKind::OCTAL => octal_string_to_double(self.literal_one_byte_string()),
            NumberKind::HEX => hex_string_to_double(self.literal_one_byte_string()),
            NumberKind::DECIMAL | NumberKind::DECIMAL_WITH_LEADING_ZERO => {
                string_to_double_u8(self.literal_one_byte_string(), ConversionFlag::NO_CONVERSION_FLAG, 0.0)
            }
        }
    }

    pub unsafe fn current_literal_as_c_string(&self, zone: Ptr<Zone>) -> Ptr<i8> {
        rt::dcheck!(self.is_literal_one_byte());
        let vector = self.literal_one_byte_string();
        let length = vector.length();
        let buffer = zone.allocate_array::<i8>(length.wrapping_add(1) as usize);
        rt::memcpy(buffer.cast::<rt::c_void>(), vector.begin().cast::<rt::c_void>(), length as usize);
        *buffer.offset(length as isize).m() = 0;
        buffer
    }

    /// Seek to the next token at the given position.
    pub unsafe fn seek_next(&self, position: usize) {
        // Use with care: This cleanly resets most, but not all scanner state.
        // TODO(vogelheim): Fix this, or at least DCHECK the relevant conditions.

        // To re-scan from a given character position, we need to:
        // 1, Reset the current, next and next_next tokens
        //    (next + next_next will be overwrittem by Next(),
        //     current will remain unchanged, so overwrite it fully.)
        for token in rt::each_in(self.token_storage.p()) {
            token.m().token = TokenValue::Uninitialized;
            token.m().invalid_template_escape_message = MessageTemplate::None;
        }
        // 2, reset the source to the desired position,
        self.source.seek(position);
        // 3, re-scan, by scanning the look-ahead char + 1 token (next).
        self.m().c0 = self.source.advance();
        self.next_mut().m().after_line_terminator = false;
        self.scan();
        rt::dcheck!(self.next_mut().location.beg_pos == position as i32);
    }
}
