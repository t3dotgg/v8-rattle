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

use crate::imports::{to_well_formed_utf16, u_isalpha_78, u_isupper_78, validate_utf16, validate_utf8};
use crate::lib::__vector::vector::vector_ElementOfImplCorpusType;
use crate::opaque::SharedFlagTag;
use crate::src::base::bit_field::{
    BitField_Utf8Variant_0_3, BitField_bool_3_1, BitField_bool_4_1, base_kShift_148a0, base_kShift_185f4,
    base_kShift_26d4c,
};
use crate::src::base::logging::{CmpLEImpl_usize_usize, V8_Fatal};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::base_Vector_d161b;
use crate::third_party::highway::src::hwy::ops::generic_ops::Ge_Vec128_i8_16;
use crate::third_party::highway::src::hwy::ops::shared::Simd;
use crate::third_party::highway::src::hwy::ops::x86_128::{AllTrue_Simd_i8_16_0, LoadU, Or, StoreU_Simd_i8_16_0, Zero};
use crate::third_party::utf8_decoder::generalized_utf8_decoder::GeneralizedUtf8DfaDecoder;
use crate::third_party::utf8_decoder::utf8_decoder::{Utf8DfaDecoder, Utf8DfaDecoder_State};

impl Utf16 {
    #[inline]
    pub unsafe fn HasUnpairedSurrogate(code_units: *const u16, length: usize) -> bool {
        !validate_utf16(code_units, length)
    }
}

impl Utf8 {
    /// Decodes UTF-8 bytes incrementally, allowing the decoding of bytes as they
    /// stream in. This **must** be followed by a call to ValueOfIncrementalFinish
    /// when the stream is complete, to ensure incomplete sequences are handled.
    #[inline]
    pub unsafe fn ValueOfIncremental(
        cursor: *mut *const u8,
        state: *mut Utf8DfaDecoder_State,
        buffer: *mut u32,
    ) -> u32 {
        let old_state = *state;
        let next = **cursor;
        *cursor = (*cursor).add(1);
        if next as u32 <= Self::kMaxOneByteChar && old_state == Utf8DfaDecoder::kAccept {
            return next as u32;
        }
        // So we're at the lead byte of a 2/3/4 sequence, or we're at a continuation
        // char in that sequence.
        Utf8DfaDecoder::Decode(next, state, buffer);
        match *state {
            Utf8DfaDecoder::kAccept => {
                let t = *buffer;
                *buffer = 0;
                t
            }
            Utf8DfaDecoder::kReject => {
                *state = Utf8DfaDecoder::kAccept;
                *buffer = 0;
                // If we hit a bad byte, we need to determine if we were trying to start
                // a sequence or continue one. If we were trying to start a sequence,
                // that means it's just an invalid lead byte and we need to continue to
                // the next (which we already did above). If we were already in a
                // sequence, we need to reprocess this same byte after resetting to the
                // initial state.
                if old_state != Utf8DfaDecoder::kAccept {
                    // We were trying to continue a sequence, so let's reprocess this byte
                    // next time.
                    *cursor = (*cursor).sub(1);
                }
                Self::kBadChar
            }
            _ => Self::kIncomplete,
        }
    }

    #[inline]
    pub unsafe fn EncodeOneByte(str_: *mut i8, c: u8) -> u32 {
        if c as u32 <= Self::kMaxOneByteChar {
            *str_.add(0) = c as i8;
            1
        } else {
            *str_.add(0) = (0xC0 | (c as i32 >> 6)) as i8;
            *str_.add(1) = (0x80 | (c as i32 & Utf8_EncodeOneByte_kMask)) as i8;
            2
        }
    }
}

pub const Utf8_EncodeOneByte_kMask: i32 = !(1 << 6);

impl Utf8 {
    /// Encode encodes the UTF-16 code units c and previous into the given str
    /// buffer, and combines surrogate code units into single code points. If
    /// replace_invalid is set to true, orphan surrogate code units will be replaced
    /// with kBadChar.
    #[inline]
    pub unsafe fn Encode(str_: *mut i8, mut c: u32, previous: i32, replace_invalid: bool) -> u32 {
        if c <= Self::kMaxOneByteChar {
            *str_.add(0) = c as i8;
            1
        } else if c <= Self::kMaxTwoByteChar {
            *str_.add(0) = (0xC0 | (c >> 6)) as i8;
            *str_.add(1) = (0x80 | (c & Utf8_Encode_kMask as u32)) as i8;
            2
        } else if c <= Self::kMaxThreeByteChar {
            if Utf16::IsSurrogatePair(previous, c as i32) {
                let kUnmatchedSize = Self::kSizeOfUnmatchedSurrogate as i32;
                return Self::Encode(
                    str_.offset((kUnmatchedSize as isize).wrapping_neg()),
                    Utf16::CombineSurrogatePair(previous as u32, c) as u32,
                    Utf16::kNoPreviousCharacter,
                    replace_invalid,
                )
                .wrapping_sub(kUnmatchedSize as u32);
            } else if replace_invalid && (Utf16::IsLeadSurrogate(c as i32) || Utf16::IsTrailSurrogate(c as i32)) {
                c = Self::kBadChar;
            }
            *str_.add(0) = (0xE0 | (c >> 12)) as i8;
            *str_.add(1) = (0x80 | ((c >> 6) & Utf8_Encode_kMask as u32)) as i8;
            *str_.add(2) = (0x80 | (c & Utf8_Encode_kMask as u32)) as i8;
            3
        } else {
            *str_.add(0) = (0xF0 | (c >> 18)) as i8;
            *str_.add(1) = (0x80 | ((c >> 12) & Utf8_Encode_kMask as u32)) as i8;
            *str_.add(2) = (0x80 | ((c >> 6) & Utf8_Encode_kMask as u32)) as i8;
            *str_.add(3) = (0x80 | (c & Utf8_Encode_kMask as u32)) as i8;
            4
        }
    }
}

pub const Utf8_Encode_kMask: i32 = !(1 << 6);

impl Utf8 {
    #[inline]
    pub unsafe fn ValueOf(bytes: *const u8, length: usize, cursor: *mut usize) -> u32 {
        if length == 0 {
            return Self::kBadChar;
        }
        let first = *bytes.add(0);
        // Characters between 0000 and 007F are encoded as a single character
        if first as u32 <= Self::kMaxOneByteChar {
            *cursor = (*cursor).wrapping_add(1);
            return first as u32;
        }
        Self::CalculateValue(bytes, length, cursor)
    }

    #[inline]
    pub unsafe fn LengthOneByte(c: u8) -> u32 { if c as u32 <= Self::kMaxOneByteChar { 1 } else { 2 } }

    #[inline]
    pub unsafe fn Length(c: u32, previous: i32) -> u32 {
        if c <= Self::kMaxOneByteChar {
            1
        } else if c <= Self::kMaxTwoByteChar {
            2
        } else if c <= Self::kMaxThreeByteChar {
            if Utf16::IsSurrogatePair(previous, c as i32) {
                return Self::kSizeOfUnmatchedSurrogate - Self::kBytesSavedByCombiningSurrogates;
            }
            3
        } else {
            4
        }
    }

    pub unsafe fn Encode_u8(
        string: base_Vector_d161b<u8>,
        buffer: *mut i8,
        capacity: usize,
        write_null: bool,
        mut replace_invalid_utf8: bool,
    ) -> Utf8_EncodingResult {
        let kSourceIsOneByte = size_of::<u8>() == 1;
        // Only 16-bit characters can contain invalid unicode.
        replace_invalid_utf8 = false;
        let mut write_index: usize = 0;
        let characters = string.begin();
        let content_capacity = capacity.wrapping_sub(write_null as usize);
        let _cmp = CmpLEImpl_usize_usize(content_capacity, capacity);
        rt::check!(_cmp, V8_Fatal, c"content_capacity <= capacity");
        let mut read_index: usize = 0;
        if kSourceIsOneByte {
            let writeable = string.size().min(content_capacity);
            let ascii_length = Self::WriteLeadingAscii_u8(characters, buffer, writeable);
            read_index = ascii_length;
            write_index = ascii_length;
        }
        let mut last = Utf16::kNoPreviousCharacter as u16;
        while read_index < string.size() {
            let character = *characters.add(read_index);
            let required_capacity = Self::LengthOneByte(character) as usize;
            let remaining_capacity = content_capacity.wrapping_sub(write_index);
            if remaining_capacity < required_capacity {
                // Not enough space left, so stop here.
                if Utf16::IsSurrogatePair(last as i32, character as i32) {
                    // We're in the middle of a surrogate pair. Delete the first part again.
                    write_index = write_index.wrapping_sub(Self::kSizeOfUnmatchedSurrogate as usize);
                    // We've already read at least one character which is a lead surrogate
                    read_index = read_index.wrapping_sub(1);
                }
                break;
            }
            write_index = write_index.wrapping_add(Self::EncodeOneByte(buffer.add(write_index), character) as usize);
            last = character as u16;
            read_index = read_index.wrapping_add(1);
        }
        if write_null {
            let v_1 = write_index;
            write_index = v_1.wrapping_add(1);
            *buffer.add(v_1) = 0;
        }
        let bytes_written = write_index;
        let characters_processed = read_index;
        Utf8_EncodingResult { bytes_written, characters_processed }
    }

    pub unsafe fn Encode_u16(
        string: base_Vector_d161b<u16>,
        buffer: *mut i8,
        capacity: usize,
        write_null: bool,
        replace_invalid_utf8: bool,
    ) -> Utf8_EncodingResult {
        let kSourceIsOneByte = size_of::<u16>() == 1;
        let mut write_index: usize = 0;
        let characters = string.begin();
        let content_capacity = capacity.wrapping_sub(write_null as usize);
        let _cmp = CmpLEImpl_usize_usize(content_capacity, capacity);
        rt::check!(_cmp, V8_Fatal, c"content_capacity <= capacity");
        let mut read_index: usize = 0;
        if kSourceIsOneByte {
            let writeable = string.size().min(content_capacity);
            let ascii_length = Self::WriteLeadingAscii_u16(characters, buffer, writeable);
            read_index = ascii_length;
            write_index = ascii_length;
        }
        let mut last = Utf16::kNoPreviousCharacter as u16;
        while read_index < string.size() {
            let character = *characters.add(read_index);
            let required_capacity = Self::Length(character as u32, last as i32) as usize;
            let remaining_capacity = content_capacity.wrapping_sub(write_index);
            if remaining_capacity < required_capacity {
                // Not enough space left, so stop here.
                if Utf16::IsSurrogatePair(last as i32, character as i32) {
                    // We're in the middle of a surrogate pair. Delete the first part again.
                    write_index = write_index.wrapping_sub(Self::kSizeOfUnmatchedSurrogate as usize);
                    // We've already read at least one character which is a lead surrogate
                    read_index = read_index.wrapping_sub(1);
                }
                break;
            }
            // Handle the case where we cut off in the middle of a surrogate pair.
            if read_index.wrapping_add(1) < string.size()
                && Utf16::IsSurrogatePair(character as i32, *characters.add(read_index.wrapping_add(1)) as i32)
            {
                write_index = write_index.wrapping_add(Self::kSizeOfUnmatchedSurrogate as usize);
            } else {
                write_index = write_index.wrapping_add(Self::Encode(
                    buffer.add(write_index),
                    character as u32,
                    last as i32,
                    replace_invalid_utf8,
                ) as usize);
            }
            last = character;
            read_index = read_index.wrapping_add(1);
        }
        if write_null {
            let v_1 = write_index;
            write_index = v_1.wrapping_add(1);
            *buffer.add(v_1) = 0;
        }
        let bytes_written = write_index;
        let characters_processed = read_index;
        Utf8_EncodingResult { bytes_written, characters_processed }
    }

    pub unsafe fn WriteLeadingAscii_u8(src: *const u8, dest: *mut i8, length: usize) -> usize {
        let d = rt::room!(Simd<i8, 16>);
        let N: usize = 16;
        // Don't bother with simd if the string isn't long enough. We're using 2
        // registers, so don't enter the loop unless we can iterate 2 times through.
        if length < 4usize.wrapping_mul(N) {
            return 0;
        }
        // We're checking ascii by checking the sign bit so make the strings signed.
        let src_s = src as *const i8;
        let dst_s = dest;
        let mut i: usize = 0;
        while i <= length.wrapping_sub(2usize.wrapping_mul(N)) {
            let v0 = LoadU::<i8, 16>(d, src_s.add(i));
            let v1 = LoadU::<i8, 16>(d, src_s.add(i).add(N));
            let combined = Or::<i8, 16, u8>(v0, v1);
            let is_ascii = AllTrue_Simd_i8_16_0(d, Ge_Vec128_i8_16(combined, Zero::<i8, 16>(d)));
            if is_ascii {
                StoreU_Simd_i8_16_0(v0, d, dst_s.add(i));
                StoreU_Simd_i8_16_0(v1, d, dst_s.add(i).add(N));
            } else {
                break;
            }
            i = i.wrapping_add(2usize.wrapping_mul(N));
        }
        i
    }

    pub unsafe fn WriteLeadingAscii_u16(src: *const u16, dest: *mut i8, size: usize) -> usize {
        // TODO(dcarney): this could be implemented similarly to the one byte variant
        0
    }

    /// This method decodes an UTF-8 value according to RFC 3629 and
    /// https://encoding.spec.whatwg.org/#utf-8-decoder .
    pub unsafe fn CalculateValue(mut str_: *const u8, max_length: usize, cursor: *mut usize) -> u32 {
        let mut state = Utf8DfaDecoder::kAccept;
        let mut buffer: u32 = 0;
        let mut t: u32 = 0;
        let start = str_;
        let end = str_.add(max_length);
        loop {
            t = Self::ValueOfIncremental(&raw mut str_, &raw mut state, &raw mut buffer);
            if !(str_ < end && t == Self::kIncomplete) {
                break;
            }
        }
        *cursor = (*cursor).wrapping_add(rt::ptr_diff(str_, start) as usize);
        if state == Utf8DfaDecoder::kAccept { t } else { Self::kBadChar }
    }

    /// Finishes the incremental decoding, ensuring that if an unfinished sequence
    /// is left that it is replaced by a replacement char.
    pub unsafe fn ValueOfIncrementalFinish(state: *mut Utf8DfaDecoder_State) -> u32 {
        if *state == Utf8DfaDecoder::kAccept {
            Self::kBufferEmpty
        } else {
            *state = Utf8DfaDecoder::kAccept;
            Self::kBadChar
        }
    }

    /// Validate if the input has a valid utf-8 encoding. Unlike JS source code
    /// this validation function will accept any unicode code point, including
    /// kBadChar and BOMs.
    ///
    /// This method checks for:
    /// - valid utf-8 endcoding (e.g. no over-long encodings),
    /// - absence of surrogates,
    /// - valid code point range.
    pub unsafe fn ValidateEncoding(bytes: *const u8, length: usize) -> bool {
        validate_utf8(bytes as *const i8, length)
    }
}

impl Utf16 {
    pub unsafe fn ReplaceUnpairedSurrogates(source_code_units: *const u16, dest_code_units: *mut u16, length: usize) {
        to_well_formed_utf16(source_code_units, length, dest_code_units);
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
    pub unsafe fn ValidateEncoding(bytes: *const u8, length: usize) -> bool {
        let mut state = GeneralizedUtf8DfaDecoder::kAccept;
        let mut current: u32 = 0;
        let mut previous: u32 = 0;
        for i in 0..length {
            GeneralizedUtf8DfaDecoder::Decode(*bytes.add(i), &raw mut state, &raw mut current);
            if state == GeneralizedUtf8DfaDecoder::kReject {
                return false;
            }
            if state == GeneralizedUtf8DfaDecoder::kAccept {
                if Utf16::IsTrailSurrogate(current as i32) && Utf16::IsLeadSurrogate(previous as i32) {
                    return false;
                }
                previous = current;
                current = 0;
            }
        }
        state == GeneralizedUtf8DfaDecoder::kAccept
    }

    /// Precondition: valid WTF-8.
    pub unsafe fn ScanForSurrogates(
        wtf8: base_Vector_d161b<u8>,
        surrogate_offsets: *mut vector_ElementOfImplCorpusType,
    ) {
        // A surrogate codepoint is encoded in a three-byte sequence:
        //
        //   0xED [0xA0,0xBF] [0x80,0xBF]
        //
        // If the first byte is 0xED, you already have a 50% chance of the value being
        // a surrogate; you just have to check the second byte.  (There are
        // three-byte non-surrogates starting with 0xED whose second byte is in
        // [0x80,0x9F].)  Could speed this up with SWAR; most likely case is that no
        // byte in the array is 0xED.
        let kWtf8SurrogateFirstByte: u8 = 0xED;
        let kWtf8SurrogateSecondByteHighBit: u8 = 0x20;
        let mut i: usize = 0;
        while i < wtf8.size() {
            if *wtf8.op_index(i) == kWtf8SurrogateFirstByte
                && (*wtf8.op_index(i.wrapping_add(1)) & kWtf8SurrogateSecondByteHighBit) != 0
            {
                // Record the byte offset of the encoded surrogate.
                vector_ElementOfImplCorpusType::__Cr_push_back_usize_ref_dd770(surrogate_offsets, i);
            }
            i = i.wrapping_add(1);
        }
    }
}

impl Uppercase {
    // Uppercase:            point.category == 'Lu'
    // TODO(jshin): Check if it's ok to exclude Other_Uppercase characters.

    pub unsafe fn Is(c: u32) -> bool { u_isupper_78(c as i32) != 0 }
}

impl Letter {
    // Letter:               point.category in ['Lu', 'Ll', 'Lt', 'Lm', 'Lo', 'Nl']

    pub unsafe fn Is(c: u32) -> bool { u_isalpha_78(c as i32) != 0 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Utf16 {
    pub _empty: u8,
}

impl Utf16 {
    pub const kNoPreviousCharacter: i32 = -1;

    #[inline]
    pub unsafe fn IsSurrogatePair(lead: i32, trail: i32) -> bool {
        Self::IsLeadSurrogate(lead) && Self::IsTrailSurrogate(trail)
    }

    #[inline]
    pub unsafe fn IsLeadSurrogate(code: i32) -> bool { (code & 0x1ffc00) == 0xd800 }

    #[inline]
    pub unsafe fn IsTrailSurrogate(code: i32) -> bool { (code & 0x1ffc00) == 0xdc00 }

    #[inline]
    pub unsafe fn CombineSurrogatePair(lead: u32, trail: u32) -> i32 {
        0x10000u32.wrapping_add((lead & 0x3ff) << 10).wrapping_add(trail & 0x3ff) as i32
    }

    pub const kMaxNonSurrogateCharCode: u32 = 0xffff;

    /// Encoding a single UTF-16 code unit will produce 1, 2 or 3 bytes
    /// of UTF-8 data.  The special case where the unit is a surrogate
    /// trail produces 1 byte net, because the encoding of the pair is
    /// 4 bytes and the 3 bytes that were used to encode the lead surrogate
    /// can be reclaimed.
    pub const kMaxExtraUtf8BytesForOneUtf16CodeUnit: i32 = 3;

    #[inline]
    pub unsafe fn LeadSurrogate(char_code: u32) -> u16 {
        0xd800u32.wrapping_add((char_code.wrapping_sub(0x10000) >> 10) & 0x3ff) as u16
    }

    #[inline]
    pub unsafe fn TrailSurrogate(char_code: u32) -> u16 { 0xdc00u32.wrapping_add(char_code & 0x3ff) as u16 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Latin1 {
    pub _empty: u8,
}

impl Latin1 {
    pub const kMaxChar: u16 = 0xff;
}

pub type Utf8Variant = u8;
pub mod utf8_variant {
    /// UTF-8.  Decoding an invalid byte sequence or encoding a
    /// surrogate codepoint signals an error.
    pub const kUtf8: u8 = 0;
    /// UTF-8.  Decoding an invalid byte sequence or encoding a
    /// surrogate codepoint returns null.
    pub const kUtf8NoTrap: u8 = 1;
    /// WTF-8: like UTF-8, but allows isolated (but not paired)
    /// surrogate codepoints to be encoded and decoded.
    pub const kWtf8: u8 = 2;
    /// Lossy UTF-8: Any byte sequence can be decoded without
    /// error, replacing invalid UTF-8 with the replacement
    /// character (U+FFFD).  Any sequence of codepoints can be
    /// encoded without error, replacing surrogates with U+FFFD.
    pub const kLossyUtf8: u8 = 3;
    pub const kLastUtf8Variant: u8 = kLossyUtf8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Utf8 {
    pub _empty: u8,
}

impl Utf8 {
    /// The unicode replacement character, used to signal invalid unicode
    /// sequences (e.g. an orphan surrogate) when converting to a UTF-8 encoding.
    pub const kBadChar: u32 = 0xFFFD;

    pub const kBufferEmpty: u32 = 0;

    /// any non-valid code point.
    pub const kIncomplete: u32 = 0xFFFFFFFC;

    pub const kMaxEncodedSize: u32 = 4;

    pub const kMaxOneByteChar: u32 = 0x7f;

    pub const kMaxTwoByteChar: u32 = 0x7ff;

    pub const kMaxThreeByteChar: u32 = 0xffff;

    /// A single surrogate is coded as a 3 byte UTF-8 sequence, but two together
    /// that match are coded as a 4 byte UTF-8 sequence.
    pub const kBytesSavedByCombiningSurrogates: u32 = 2;

    pub const kSizeOfUnmatchedSurrogate: u32 = 3;

    /// The maximum size a single UTF-16 code unit may take up when encoded as
    /// UTF-8.
    pub const kMax16BitCodeUnitSize: u32 = 3;

    /// The maximum size a single UTF-16 code unit known to be in the range
    /// [0,0xff] may take up when encoded as UTF-8.
    pub const kMax8BitCodeUnitSize: u32 = 2;
}

/// Encode the given characters as Utf8 into the provided output buffer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Utf8_EncodingResult {
    pub bytes_written: usize,
    pub characters_processed: usize,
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
pub unsafe fn IsLineTerminator(c: u32) -> bool { c == 0x000A || c == 0x000D || c == 0x2028 || c == 0x2029 }

#[inline(always)]
pub unsafe fn IsStringLiteralLineTerminator(c: u32) -> bool { c == 0x000A || c == 0x000D }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToLowercase {
    pub _empty: u8,
}

impl ToLowercase {
    pub const kIsToLower: bool = true;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToUppercase {
    pub _empty: u8,
}

impl ToUppercase {
    pub const kIsToLower: bool = false;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnicodeConfig {
    pub flags_: u32,
}

impl UnicodeConfig {
    #[inline]
    pub unsafe fn new_Utf8Variant(variant: Utf8Variant) -> Self {
        Self::new_Utf8Variant_SharedFlag_SharedFlag(
            variant,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        )
    }

    #[inline]
    pub unsafe fn new_Utf8Variant_SharedFlag_SharedFlag(
        variant: Utf8Variant,
        mut source_shared: StrongAlias<SharedFlagTag, bool>,
        mut dest_shared: StrongAlias<SharedFlagTag, bool>,
    ) -> Self {
        Self {
            flags_: BitField_Utf8Variant_0_3::base_encode_T_32665::<{ base_kShift_185f4 }>(variant)
                | BitField_bool_3_1::base_encode_bool_2f93b::<{ base_kShift_26d4c }>(
                    *StrongAlias::<SharedFlagTag, bool>::base_value_bcff7(&raw mut source_shared),
                )
                | BitField_bool_4_1::base_encode_bool_2f93b::<{ base_kShift_148a0 }>(
                    *StrongAlias::<SharedFlagTag, bool>::base_value_bcff7(&raw mut dest_shared),
                ),
        }
    }

    #[inline]
    pub unsafe fn new_SharedFlag(
        mut source_shared: StrongAlias<SharedFlagTag, bool>,
        mut dest_shared: StrongAlias<SharedFlagTag, bool>,
    ) -> Self {
        Self {
            flags_: BitField_bool_3_1::base_encode_bool_2f93b::<{ base_kShift_26d4c }>(*StrongAlias::<
                SharedFlagTag,
                bool,
            >::base_value_bcff7(
                &raw mut source_shared
            )) | BitField_bool_4_1::base_encode_bool_2f93b::<{ base_kShift_148a0 }>(*StrongAlias::<
                SharedFlagTag,
                bool,
            >::base_value_bcff7(
                &raw mut dest_shared
            )),
        }
    }

    #[inline]
    pub unsafe fn new(raw_flags: u32) -> Self { Self { flags_: raw_flags } }

    #[inline]
    pub unsafe fn variant(self) -> Utf8Variant {
        BitField_Utf8Variant_0_3::base_decode_u32_b9b77::<
            { BitField_Utf8Variant_0_3::base_kMask_5d8c1 },
            { base_kShift_185f4 },
        >(self.flags_)
    }

    #[inline]
    pub unsafe fn source_shared(self) -> bool {
        BitField_bool_3_1::base_decode_u32_37bc9::<{ BitField_bool_3_1::base_kMask_5ca20 }>(self.flags_)
    }

    #[inline]
    pub unsafe fn dest_shared(self) -> bool {
        BitField_bool_4_1::base_decode_u32_37bc9::<{ BitField_bool_4_1::base_kMask_3af7d }>(self.flags_)
    }

    #[inline]
    pub unsafe fn raw_as_int(self) -> i32 { self.flags_ as i32 }
}
