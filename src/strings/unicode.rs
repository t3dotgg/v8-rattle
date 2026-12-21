// Copyright 2007-2010 the V8 project authors. All rights reserved.
// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// This file was generated at 2014-10-08 15:25:47.940335
//
// From src/strings/unicode-inl.h, src/strings/unicode.cc, src/strings/unicode.h

use crate::imports::{
    convert_utf16_to_utf8_with_errors, to_well_formed_utf16, u_isalpha_78, u_isupper_78, validate_utf16, validate_utf8,
};
use crate::lib::memory::allocator;
use crate::lib::third_party::simdutf::simdutf::SUCCESS;
use crate::lib::vector::vector;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_3, BIT_FIELD_SHIFT_4, BitField};
use crate::src::base::logging::check_le;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::base::vector::Vector;
use crate::src::runtime::runtime_wasm::Encode;
use crate::third_party::highway::src::hwy::ops::generic_ops::ge;
use crate::third_party::highway::src::hwy::ops::shared::Simd;
use crate::third_party::highway::src::hwy::ops::x86_128::{all_true, load_u, or, store_u, zero};
use crate::third_party::utf8_decoder::generalized_utf8_decoder::GeneralizedUtf8DfaDecoder;
use crate::third_party::utf8_decoder::utf8_decoder::{Utf8DfaDecoder, Utf8DfaDecoderState};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Utf16 {
    pub _empty: u8,
}

impl Utf16 {
    pub const NO_PREVIOUS_CHARACTER: i32 = -1;

    #[inline]
    pub unsafe fn is_surrogate_pair(lead: i32, trail: i32) -> bool {
        Self::is_lead_surrogate(lead) && Self::is_trail_surrogate(trail)
    }

    #[inline]
    pub unsafe fn is_lead_surrogate(code: i32) -> bool { (code & 0x1ffc00) == 0xd800 }

    #[inline]
    pub unsafe fn is_trail_surrogate(code: i32) -> bool { (code & 0x1ffc00) == 0xdc00 }

    #[inline]
    pub unsafe fn combine_surrogate_pair(lead: u32, trail: u32) -> i32 {
        (0x10000 + ((lead & 0x3ff) << 10) + (trail & 0x3ff)) as i32
    }

    pub const MAX_NON_SURROGATE_CHAR_CODE: u32 = 0xffff;

    /// Encoding a single UTF-16 code unit will produce 1, 2 or 3 bytes
    /// of UTF-8 data.  The special case where the unit is a surrogate
    /// trail produces 1 byte net, because the encoding of the pair is
    /// 4 bytes and the 3 bytes that were used to encode the lead surrogate
    /// can be reclaimed.
    pub const MAX_EXTRA_UTF8_BYTES_FOR_ONE_UTF16_CODE_UNIT: i32 = 3;

    #[inline]
    pub unsafe fn lead_surrogate(char_code: u32) -> u16 {
        (0xd800 + ((char_code.wrapping_sub(0x10000) >> 10) & 0x3ff)) as u16
    }

    #[inline]
    pub unsafe fn trail_surrogate(char_code: u32) -> u16 { (0xdc00 + (char_code & 0x3ff)) as u16 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Latin1 {
    pub _empty: u8,
}

impl Latin1 {
    pub const MAX_CHAR: u16 = 0xff;
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Utf8Variant {
    /// UTF-8.  Decoding an invalid byte sequence or encoding a
    /// surrogate codepoint signals an error.
    Utf8,
    /// UTF-8.  Decoding an invalid byte sequence or encoding a
    /// surrogate codepoint returns null.
    Utf8NoTrap,
    /// WTF-8: like UTF-8, but allows isolated (but not paired)
    /// surrogate codepoints to be encoded and decoded.
    Wtf8,
    /// Lossy UTF-8: Any byte sequence can be decoded without
    /// error, replacing invalid UTF-8 with the replacement
    /// character (U+FFFD).  Any sequence of codepoints can be
    /// encoded without error, replacing surrogates with U+FFFD.
    LossyUtf8,
}

impl Utf8Variant {
    pub const LAST_UTF8_VARIANT: Self = Self::LossyUtf8;
}

impl Utf8Variant {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::LAST_UTF8_VARIANT as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Utf8 {
    pub _empty: u8,
}

/// Encode the given characters as Utf8 into the provided output buffer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodingResult {
    pub bytes_written: usize,
    pub characters_processed: usize,
}

impl Utf8 {
    /// The unicode replacement character, used to signal invalid unicode
    /// sequences (e.g. an orphan surrogate) when converting to a UTF-8 encoding.
    pub const BAD_CHAR: u32 = 0xFFFD;

    pub const BUFFER_EMPTY: u32 = 0;

    /// any non-valid code point.
    pub const INCOMPLETE: u32 = 0xFFFFFFFC;

    pub const MAX_ENCODED_SIZE: u32 = 4;

    pub const MAX_ONE_BYTE_CHAR: u32 = 0x7f;

    pub const MAX_TWO_BYTE_CHAR: u32 = 0x7ff;

    pub const MAX_THREE_BYTE_CHAR: u32 = 0xffff;

    /// A single surrogate is coded as a 3 byte UTF-8 sequence, but two together
    /// that match are coded as a 4 byte UTF-8 sequence.
    pub const BYTES_SAVED_BY_COMBINING_SURROGATES: u32 = 2;

    pub const SIZE_OF_UNMATCHED_SURROGATE: u32 = 3;

    /// The maximum size a single UTF-16 code unit may take up when encoded as
    /// UTF-8.
    pub const MAX16_BIT_CODE_UNIT_SIZE: u32 = 3;

    /// The maximum size a single UTF-16 code unit known to be in the range
    /// [0,0xff] may take up when encoded as UTF-8.
    pub const MAX8_BIT_CODE_UNIT_SIZE: u32 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Wtf8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Uppercase {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Letter {
    pub _empty: u8,
}

/// LineTerminator:       'JS_Line_Terminator' in point.properties
/// https://tc39.es/ecma262/#sec-line-terminators lists exactly 4 code points:
/// LF (U+000A), CR (U+000D), LS(U+2028), PS(U+2029)
#[inline(always)]
pub unsafe fn is_line_terminator(c: u32) -> bool { c == 0x000A || c == 0x000D || c == 0x2028 || c == 0x2029 }

#[inline(always)]
pub unsafe fn is_string_literal_line_terminator(c: u32) -> bool { c == 0x000A || c == 0x000D }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToLowercase {
    pub _empty: u8,
}

impl ToLowercase {
    pub const IS_TO_LOWER: bool = true;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToUppercase {
    pub _empty: u8,
}

impl ToUppercase {
    pub const IS_TO_LOWER: bool = false;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnicodeConfig {
    pub flags: u32,
}

impl UnicodeConfig {
    #[inline]
    pub unsafe fn new(variant: Utf8Variant) -> Self {
        Self::with_source_shared_and_variant(variant, SharedFlag::new(false), SharedFlag::new(false))
    }

    #[inline]
    pub unsafe fn with_source_shared_and_variant(
        variant: Utf8Variant,
        source_shared: SharedFlag,
        dest_shared: SharedFlag,
    ) -> Self {
        Self {
            flags: <BitField<Utf8Variant, 0, 3>>::encode(variant)
                | <BitField<bool, 3, 1>>::encode::<{ BIT_FIELD_SHIFT_3 }>(*source_shared.value_mut())
                | <BitField<bool, 4, 1>>::encode::<{ BIT_FIELD_SHIFT_4 }>(*dest_shared.value_mut()),
        }
    }

    #[inline]
    pub unsafe fn with_source_shared(source_shared: SharedFlag, dest_shared: SharedFlag) -> Self {
        Self {
            flags: <BitField<bool, 3, 1>>::encode::<{ BIT_FIELD_SHIFT_3 }>(*source_shared.value_mut())
                | <BitField<bool, 4, 1>>::encode::<{ BIT_FIELD_SHIFT_4 }>(*dest_shared.value_mut()),
        }
    }

    #[inline]
    pub unsafe fn from_u32(raw_flags: u32) -> Self { Self { flags: raw_flags } }

    #[inline]
    pub unsafe fn variant(self) -> Utf8Variant { <BitField<Utf8Variant, 0, 3>>::decode(self.flags) }

    #[inline]
    pub unsafe fn source_shared(self) -> bool {
        <BitField<bool, 3, 1>>::decode::<{ <BitField<bool, 3, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn dest_shared(self) -> bool {
        <BitField<bool, 4, 1>>::decode::<{ <BitField<bool, 4, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn raw_as_int(self) -> i32 { self.flags as i32 }
}

impl Utf16 {
    #[inline]
    pub unsafe fn has_unpaired_surrogate(code_units: Ptr<u16>, length: usize) -> bool {
        !validate_utf16(code_units.raw(), length)
    }
}

impl Utf8 {
    /// Decodes UTF-8 bytes incrementally, allowing the decoding of bytes as they
    /// stream in. This **must** be followed by a call to value_of_incremental_finish
    /// when the stream is complete, to ensure incomplete sequences are handled.
    #[inline]
    pub unsafe fn value_of_incremental(cursor: Ptr<Ptr<u8>>, state: Ptr<Utf8DfaDecoderState>, buffer: Ptr<u32>) -> u32 {
        rt::dcheck!(!buffer.is_null());
        let old_state = *state;
        let next = **cursor;
        *cursor.m() = (*cursor).add(1);
        if next as u32 <= Self::MAX_ONE_BYTE_CHAR && old_state == Utf8DfaDecoder::ACCEPT {
            rt::dcheck!(0 == *buffer);
            return next as u32;
        }
        // So we're at the lead byte of a 2/3/4 sequence, or we're at a continuation
        // char in that sequence.
        Utf8DfaDecoder::decode(next, state, buffer);
        match *state {
            Utf8DfaDecoder::ACCEPT => {
                let t = *buffer;
                *buffer.m() = 0;
                t
            }
            Utf8DfaDecoder::REJECT => {
                *state.m() = Utf8DfaDecoder::ACCEPT;
                *buffer.m() = 0;
                // If we hit a bad byte, we need to determine if we were trying to start
                // a sequence or continue one. If we were trying to start a sequence,
                // that means it's just an invalid lead byte and we need to continue to
                // the next (which we already did above). If we were already in a
                // sequence, we need to reprocess this same byte after resetting to the
                // initial state.
                if old_state != Utf8DfaDecoder::ACCEPT {
                    // We were trying to continue a sequence, so let's reprocess this byte
                    // next time.
                    *cursor.m() = (*cursor).sub(1);
                }
                Self::BAD_CHAR
            }
            _ => Self::INCOMPLETE,
        }
    }

    #[inline]
    pub unsafe fn encode_one_byte(str_: Ptr<i8>, c: u8) -> u32 {
        if c as u32 <= Self::MAX_ONE_BYTE_CHAR {
            *str_.add(0).m() = c as i8;
            1
        } else {
            *str_.add(0).m() = (0xC0 | (c as i32 >> 6)) as i8;
            *str_.add(1).m() = (0x80 | (c as i32 & ENCODE_ONE_BYTE_MASK)) as i8;
            2
        }
    }
}

pub const ENCODE_ONE_BYTE_MASK: i32 = !(1 << 6);

impl Utf8 {
    /// Encode encodes the UTF-16 code units c and previous into the given str
    /// buffer, and combines surrogate code units into single code points. If
    /// replace_invalid is set to true, orphan surrogate code units will be replaced
    /// with BAD_CHAR.
    #[inline]
    pub unsafe fn encode(str_: Ptr<i8>, mut c: u32, previous: i32, replace_invalid: bool) -> u32 {
        if c <= Self::MAX_ONE_BYTE_CHAR {
            *str_.add(0).m() = c as i8;
            1
        } else if c <= Self::MAX_TWO_BYTE_CHAR {
            *str_.add(0).m() = (0xC0 | (c >> 6)) as i8;
            *str_.add(1).m() = (0x80 | (c & ENCODE_MASK as u32)) as i8;
            2
        } else if c <= Self::MAX_THREE_BYTE_CHAR {
            rt::dcheck!(!Utf16::is_lead_surrogate(Utf16::NO_PREVIOUS_CHARACTER));
            if Utf16::is_surrogate_pair(previous, c as i32) {
                let unmatched_size = Self::SIZE_OF_UNMATCHED_SURROGATE as i32;
                return Self::encode(
                    str_.offset((unmatched_size as isize).wrapping_neg()),
                    Utf16::combine_surrogate_pair(previous as u32, c) as u32,
                    Utf16::NO_PREVIOUS_CHARACTER,
                    replace_invalid,
                )
                .wrapping_sub(unmatched_size as u32);
            } else if replace_invalid && (Utf16::is_lead_surrogate(c as i32) || Utf16::is_trail_surrogate(c as i32)) {
                c = Self::BAD_CHAR;
            }
            *str_.add(0).m() = (0xE0 | (c >> 12)) as i8;
            *str_.add(1).m() = (0x80 | ((c >> 6) & ENCODE_MASK as u32)) as i8;
            *str_.add(2).m() = (0x80 | (c & ENCODE_MASK as u32)) as i8;
            3
        } else {
            *str_.add(0).m() = (0xF0 | (c >> 18)) as i8;
            *str_.add(1).m() = (0x80 | ((c >> 12) & ENCODE_MASK as u32)) as i8;
            *str_.add(2).m() = (0x80 | ((c >> 6) & ENCODE_MASK as u32)) as i8;
            *str_.add(3).m() = (0x80 | (c & ENCODE_MASK as u32)) as i8;
            4
        }
    }
}

pub const ENCODE_MASK: i32 = !(1 << 6);

impl Utf8 {
    #[inline]
    pub unsafe fn value_of(bytes: Ptr<u8>, length: usize, cursor: Ptr<usize>) -> u32 {
        if length == 0 {
            return Self::BAD_CHAR;
        }
        let first = *bytes.add(0);
        // Characters between 0000 and 007F are encoded as a single character
        if first as u32 <= Self::MAX_ONE_BYTE_CHAR {
            *cursor.m() = (*cursor).wrapping_add(1);
            return first as u32;
        }
        Self::calculate_value(bytes, length, cursor)
    }

    #[inline]
    pub unsafe fn length_one_byte(c: u8) -> u32 { if c as u32 <= Self::MAX_ONE_BYTE_CHAR { 1 } else { 2 } }

    #[inline]
    pub unsafe fn length(c: u32, previous: i32) -> u32 {
        if c <= Self::MAX_ONE_BYTE_CHAR {
            1
        } else if c <= Self::MAX_TWO_BYTE_CHAR {
            2
        } else if c <= Self::MAX_THREE_BYTE_CHAR {
            rt::dcheck!(!Utf16::is_lead_surrogate(Utf16::NO_PREVIOUS_CHARACTER));
            if Utf16::is_surrogate_pair(previous, c as i32) {
                return Self::SIZE_OF_UNMATCHED_SURROGATE - Self::BYTES_SAVED_BY_COMBINING_SURROGATES;
            }
            3
        } else {
            4
        }
    }

    pub unsafe fn encode_vector_u8(
        string: Vector<u8>,
        buffer: Ptr<i8>,
        capacity: usize,
        write_null: bool,
        mut replace_invalid_utf8: bool,
    ) -> EncodingResult {
        // Only 16-bit characters can contain invalid unicode.
        replace_invalid_utf8 = false;
        let characters = string.begin();
        let content_capacity = capacity.wrapping_sub(write_null as usize);
        check_le!(content_capacity, capacity, c"content_capacity <= capacity");
        let writeable = string.size().min(content_capacity);
        let ascii_length = Self::write_leading_ascii(characters, buffer, writeable);
        let mut read_index = ascii_length;
        let mut write_index = ascii_length;
        let mut last = Utf16::NO_PREVIOUS_CHARACTER as u16;
        while read_index < string.size() {
            let character = *characters.add(read_index);
            let required_capacity = Self::length_one_byte(character) as usize;
            let remaining_capacity = content_capacity.wrapping_sub(write_index);
            if remaining_capacity < required_capacity {
                // Not enough space left, so stop here.
                if Utf16::is_surrogate_pair(last as i32, character as i32) {
                    // DCHECK_GE(write_index, Utf8::SIZE_OF_UNMATCHED_SURROGATE);
                    // We're in the middle of a surrogate pair. Delete the first part again.
                    write_index = write_index.wrapping_sub(Self::SIZE_OF_UNMATCHED_SURROGATE as usize);
                    // We've already read at least one character which is a lead surrogate
                    // DCHECK_NE(read_index, 0);
                    read_index = read_index.wrapping_sub(1);
                }
                break;
            }
            write_index = write_index.wrapping_add(Self::encode_one_byte(buffer.add(write_index), character) as usize);
            last = character as u16;
            read_index = read_index.wrapping_add(1);
        }
        // DCHECK_LE(write_index, capacity);
        if write_null {
            // DCHECK_LT(write_index, capacity);
            let v = write_index;
            write_index = v.wrapping_add(1);
            *buffer.add(v).m() = 0;
        }
        let bytes_written = write_index;
        let characters_processed = read_index;
        EncodingResult { bytes_written, characters_processed }
    }

    pub unsafe fn encode_vector_u16(
        string: Vector<u16>,
        buffer: Ptr<i8>,
        capacity: usize,
        write_null: bool,
        replace_invalid_utf8: bool,
    ) -> EncodingResult {
        let mut write_index: usize = 0;
        let characters = string.begin();
        let content_capacity = capacity.wrapping_sub(write_null as usize);
        check_le!(content_capacity, capacity, c"content_capacity <= capacity");
        let mut read_index: usize = 0;
        // simdutf doesn't know the buffer's capacity. So each step takes only as
        // much of the string as fits whatever it holds: a length computed before
        // wouldn't do, since with the sandbox an attacker can change the string at
        // any time. Of a buffer that is just large enough for ASCII, each step
        // fills a third of what is left. The loop below does the rest, and
        // everything from an unpaired surrogate on.
        let max_bytes_per_character: usize = 3;
        let min_length: usize = 32; // Shorter ones aren't worth the call.
        loop {
            let source = characters.add(read_index);
            let mut length = string
                .size()
                .wrapping_sub(read_index)
                .min(content_capacity.wrapping_sub(write_index) / max_bytes_per_character);
            if length < min_length {
                break;
            }
            // Leave a surrogate pair in one piece.
            if Utf16::is_lead_surrogate(*source.add(length.wrapping_sub(1)) as i32) {
                length -= 1;
            }
            let result = convert_utf16_to_utf8_with_errors(source.raw(), length, buffer.add(write_index).raw());
            if result.error != SUCCESS {
                break;
            }
            // MSan doesn't know all vector instructions that simdutf stores with.
            read_index = read_index.wrapping_add(length);
            write_index = write_index.wrapping_add(result.count);
        }
        let mut last = Utf16::NO_PREVIOUS_CHARACTER as u16;
        while read_index < string.size() {
            let character = *characters.add(read_index);
            let required_capacity = Self::length(character as u32, last as i32) as usize;
            let remaining_capacity = content_capacity.wrapping_sub(write_index);
            if remaining_capacity < required_capacity {
                // Not enough space left, so stop here.
                if Utf16::is_surrogate_pair(last as i32, character as i32) {
                    // DCHECK_GE(write_index, Utf8::SIZE_OF_UNMATCHED_SURROGATE);
                    // We're in the middle of a surrogate pair. Delete the first part again.
                    write_index = write_index.wrapping_sub(Self::SIZE_OF_UNMATCHED_SURROGATE as usize);
                    // We've already read at least one character which is a lead surrogate
                    // DCHECK_NE(read_index, 0);
                    read_index = read_index.wrapping_sub(1);
                }
                break;
            }
            // Handle the case where we cut off in the middle of a surrogate pair.
            if read_index.wrapping_add(1) < string.size()
                && Utf16::is_surrogate_pair(character as i32, *characters.add(read_index.wrapping_add(1)) as i32)
            {
                write_index = write_index.wrapping_add(Self::SIZE_OF_UNMATCHED_SURROGATE as usize);
            } else {
                write_index = write_index.wrapping_add(Self::encode(
                    buffer.add(write_index),
                    character as u32,
                    last as i32,
                    replace_invalid_utf8,
                ) as usize);
            }
            last = character;
            read_index = read_index.wrapping_add(1);
        }
        // DCHECK_LE(write_index, capacity);
        if write_null {
            // DCHECK_LT(write_index, capacity);
            let v = write_index;
            write_index = v.wrapping_add(1);
            *buffer.add(v).m() = 0;
        }
        let bytes_written = write_index;
        let characters_processed = read_index;
        EncodingResult { bytes_written, characters_processed }
    }
}

rt::forward!(Utf8 as Encode<u8>: encode(string: Vector<u8>, buffer: Ptr<i8>, capacity: usize, write_null: bool, replace_invalid_utf8: bool) -> EncodingResult = Self::encode_vector_u8);
rt::forward!(Utf8 as Encode<u16>: encode(string: Vector<u16>, buffer: Ptr<i8>, capacity: usize, write_null: bool, replace_invalid_utf8: bool) -> EncodingResult = Self::encode_vector_u16);

impl Utf8 {
    pub unsafe fn write_leading_ascii(src: Ptr<u8>, dest: Ptr<i8>, length: usize) -> usize {
        let d = rt::room!(Simd<i8, 16>);
        let n: usize = 16;
        // Don't bother with simd if the string isn't long enough. We're using 2
        // registers, so don't enter the loop unless we can iterate 2 times through.
        if length < 4 * n {
            return 0;
        }
        // We're checking ascii by checking the sign bit so make the strings signed.
        let src_s = src.cast::<i8>();
        let dst_s = dest;
        let mut i: usize = 0;
        rt::dcheck!(length >= 2 * n);
        while i <= length - 2 * n {
            let v0 = load_u(d, src_s.add(i));
            let v1 = load_u(d, src_s.add(i).add(n));
            let combined = or::<_, _, u8>(v0, v1);
            let is_ascii = all_true::<_, _, 65535>(d, ge(combined, zero(d)));
            if is_ascii {
                store_u(v0, d, dst_s.add(i));
                store_u(v1, d, dst_s.add(i).add(n));
            } else {
                break;
            }
            i += 2 * n;
        }
        i
    }

    pub unsafe fn write_leading_ascii_u16(src: Ptr<u16>, dest: Ptr<i8>, size: usize) -> usize {
        // TODO(dcarney): this could be implemented similarly to the one byte variant
        0
    }

    /// This method decodes an UTF-8 value according to RFC 3629 and
    /// https://encoding.spec.whatwg.org/#utf-8-decoder .
    pub unsafe fn calculate_value(mut str_: Ptr<u8>, max_length: usize, cursor: Ptr<usize>) -> u32 {
        rt::dcheck!(max_length > 0);
        rt::dcheck!(*str_.add(0) as u32 > Self::MAX_ONE_BYTE_CHAR);
        let mut state = Utf8DfaDecoder::ACCEPT;
        let mut buffer: u32 = 0;
        let mut t: u32 = 0;
        let start = str_;
        let end = str_.add(max_length);
        loop {
            t = Self::value_of_incremental(str_.p(), state.p(), buffer.p());
            if !(str_ < end && t == Self::INCOMPLETE) {
                break;
            }
        }
        *cursor.m() = (*cursor).wrapping_add(rt::ptr_diff(str_, start) as usize);
        if state == Utf8DfaDecoder::ACCEPT { t } else { Self::BAD_CHAR }
    }

    /// Finishes the incremental decoding, ensuring that if an unfinished sequence
    /// is left that it is replaced by a replacement char.
    pub unsafe fn value_of_incremental_finish(state: Ptr<Utf8DfaDecoderState>) -> u32 {
        if *state == Utf8DfaDecoder::ACCEPT {
            Self::BUFFER_EMPTY
        } else {
            rt::dcheck!(*state > Utf8DfaDecoder::ACCEPT);
            *state.m() = Utf8DfaDecoder::ACCEPT;
            Self::BAD_CHAR
        }
    }

    /// Validate if the input has a valid utf-8 encoding. Unlike JS source code
    /// this validation function will accept any unicode code point, including
    /// BAD_CHAR and BOMs.
    ///
    /// This method checks for:
    /// - valid utf-8 endcoding (e.g. no over-long encodings),
    /// - absence of surrogates,
    /// - valid code point range.
    pub unsafe fn validate_encoding(bytes: Ptr<u8>, length: usize) -> bool {
        validate_utf8(bytes.raw() as *const i8, length)
    }
}

impl Utf16 {
    pub unsafe fn replace_unpaired_surrogates(source_code_units: Ptr<u16>, dest_code_units: Ptr<u16>, length: usize) {
        to_well_formed_utf16(source_code_units.raw(), length, dest_code_units.raw());
    }
}

impl Wtf8 {
    /// Validate that the input has a valid WTF-8 encoding.
    ///
    /// This method checks for:
    /// - valid utf-8 endcoding (e.g. no over-long encodings),
    /// - absence of surrogate pairs,
    /// - valid code point range.
    ///
    /// In terms of the WTF-8 specification (https://simonsapin.github.io/wtf-8/),
    /// this function checks for a valid "generalized UTF-8" sequence, with the
    /// additional constraint that surrogate pairs are not allowed.
    pub unsafe fn validate_encoding(bytes: Ptr<u8>, length: usize) -> bool {
        let mut state = GeneralizedUtf8DfaDecoder::ACCEPT;
        let mut current: u32 = 0;
        let mut previous: u32 = 0;
        for i in 0..length {
            GeneralizedUtf8DfaDecoder::decode(*bytes.add(i), state.p(), current.p());
            if state == GeneralizedUtf8DfaDecoder::REJECT {
                return false;
            }
            if state == GeneralizedUtf8DfaDecoder::ACCEPT {
                if Utf16::is_trail_surrogate(current as i32) && Utf16::is_lead_surrogate(previous as i32) {
                    return false;
                }
                previous = current;
                current = 0;
            }
        }
        state == GeneralizedUtf8DfaDecoder::ACCEPT
    }

    /// Precondition: valid WTF-8.
    pub unsafe fn scan_for_surrogates(wtf8: Vector<u8>, surrogate_offsets: Ptr<vector<usize, allocator<usize>>>) {
        // A surrogate codepoint is encoded in a three-byte sequence:
        //
        //   0xED [0xA0,0xBF] [0x80,0xBF]
        //
        // If the first byte is 0xED, you already have a 50% chance of the value being
        // a surrogate; you just have to check the second byte.  (There are
        // three-byte non-surrogates starting with 0xED whose second byte is in
        // [0x80,0x9F].)  Could speed this up with SWAR; most likely case is that no
        // byte in the array is 0xED.
        let wtf8_surrogate_first_byte: u8 = 0xED;
        let wtf8_surrogate_second_byte_high_bit: u8 = 0x20;
        let mut i: usize = 0;
        while i < wtf8.size() {
            if *wtf8.index(i) == wtf8_surrogate_first_byte
                && (*wtf8.index(i.wrapping_add(1)) & wtf8_surrogate_second_byte_high_bit) != 0
            {
                // Record the byte offset of the encoded surrogate.
                surrogate_offsets.push_back_copy_usize_2(i);
            }
            i = i.wrapping_add(1);
        }
    }
}

impl Uppercase {
    // Uppercase:            point.category == 'Lu'
    // TODO(jshin): Check if it's ok to exclude Other_Uppercase characters.

    pub unsafe fn is(c: u32) -> bool { u_isupper_78(c as i32) != 0 }
}

impl Letter {
    // Letter:               point.category in ['Lu', 'Ll', 'Lt', 'Lm', 'Lo', 'Nl']

    pub unsafe fn is(c: u32) -> bool { u_isalpha_78(c as i32) != 0 }
}
