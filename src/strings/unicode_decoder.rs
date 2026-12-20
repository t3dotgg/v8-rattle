// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/strings/unicode-decoder.cc, src/strings/unicode-decoder.h

use crate::include::v8_internal::kUintptrAllBitsSet;
use crate::src::base::vector::Vector_const_u8;
use crate::src::common::globals::kIntptrSize;
use crate::src::copies::base::macros::IsAligned_isize_i32;
use crate::src::strings::unicode::{Latin1, Utf16, Utf8};
use crate::src::utils::memcopy::{CopyChars_u8_u8, internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_07df9};
use crate::third_party::utf8_decoder::generalized_utf8_decoder::{
    GeneralizedUtf8DfaDecoder, GeneralizedUtf8DfaDecoder_State,
};
use crate::third_party::utf8_decoder::utf8_decoder::{Utf8DfaDecoder, Utf8DfaDecoder_State};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecoderTraits_Utf8Decoder {
    pub _empty: u8,
}

impl DecoderTraits_Utf8Decoder {
    #[inline]
    pub unsafe fn IsInvalidSurrogatePair(lead: u32, trail: u32) -> bool { false }

    pub const kAllowIncompleteSequences: bool = true;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecoderTraits_Wtf8Decoder {
    pub _empty: u8,
}

impl DecoderTraits_Wtf8Decoder {
    #[inline]
    pub unsafe fn IsInvalidSurrogatePair(lead: u32, trail: u32) -> bool {
        Utf16::IsSurrogatePair(lead as i32, trail as i32)
    }

    pub const kAllowIncompleteSequences: bool = false;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecoderTraits_StrictUtf8Decoder {
    pub _empty: u8,
}

impl DecoderTraits_StrictUtf8Decoder {
    #[inline]
    pub unsafe fn IsInvalidSurrogatePair(lead: u32, trail: u32) -> bool { false }

    pub const kAllowIncompleteSequences: bool = false;
}

impl Utf8DecoderBase_StrictUtf8Decoder {
    pub unsafe fn ctor(this: *mut Self, data: Vector_const_u8) {
        (*this).encoding_ = utf8_decoder_base_strict_utf8_decoder_encoding::kAscii;
        (*this).non_ascii_start_ = NonAsciiStart(data.begin(), data.length() as u32) as i32;
        (*this).utf16_length_ = (*this).non_ascii_start_;
        if (*this).non_ascii_start_ == data.length() {
            return;
        }
        let mut is_one_byte: bool = true;
        let mut state: Utf8DfaDecoder_State = Utf8DfaDecoder::kAccept;
        let mut current: u32 = 0;
        let mut previous: u32 = 0;
        let mut cursor: *const u8 = data.begin().offset((*this).non_ascii_start_ as isize);
        let end: *const u8 = data.begin().offset(data.length() as isize);
        while cursor < end {
            if *cursor as u32 <= Utf8::kMaxOneByteChar && state == Utf8DfaDecoder::kAccept {
                previous = *cursor as u32;
                (*this).utf16_length_ = (*this).utf16_length_.wrapping_add(1);
                cursor = cursor.add(1);
                continue;
            }
            let previous_state = state;
            Utf8DfaDecoder::Decode(*cursor, &raw mut state, &raw mut current);
            if state < Utf8DfaDecoder::kAccept {
                if DecoderTraits_StrictUtf8Decoder::kAllowIncompleteSequences {
                    state = Utf8DfaDecoder::kAccept;
                    is_one_byte = false;
                    (*this).utf16_length_ = (*this).utf16_length_.wrapping_add(1);
                    previous = Utf8::kBadChar;
                    current = 0;
                    // If we were trying to continue a multibyte sequence, try this byte
                    // again.
                    if previous_state != Utf8DfaDecoder::kAccept {
                        continue;
                    }
                } else {
                    (*this).encoding_ = utf8_decoder_base_strict_utf8_decoder_encoding::kInvalid;
                    return;
                }
            } else if state == Utf8DfaDecoder::kAccept {
                if DecoderTraits_StrictUtf8Decoder::IsInvalidSurrogatePair(previous, current) {
                    (*this).encoding_ = utf8_decoder_base_strict_utf8_decoder_encoding::kInvalid;
                    return;
                }
                is_one_byte = is_one_byte && current <= Latin1::kMaxChar as u32;
                (*this).utf16_length_ = (*this).utf16_length_.wrapping_add(1);
                if current > Utf16::kMaxNonSurrogateCharCode {
                    (*this).utf16_length_ = (*this).utf16_length_.wrapping_add(1);
                }
                previous = current;
                current = 0;
            }
            cursor = cursor.add(1);
        }
        if state == Utf8DfaDecoder::kAccept {
            (*this).encoding_ = if is_one_byte {
                utf8_decoder_base_strict_utf8_decoder_encoding::kLatin1
            } else {
                utf8_decoder_base_strict_utf8_decoder_encoding::kUtf16
            };
        } else if DecoderTraits_StrictUtf8Decoder::kAllowIncompleteSequences {
            (*this).encoding_ = utf8_decoder_base_strict_utf8_decoder_encoding::kUtf16;
            (*this).utf16_length_ = (*this).utf16_length_.wrapping_add(1);
        } else {
            (*this).encoding_ = utf8_decoder_base_strict_utf8_decoder_encoding::kInvalid;
        }
    }
}

impl Utf8DecoderBase_Utf8Decoder {
    pub unsafe fn ctor(this: *mut Self, data: Vector_const_u8) {
        (*this).encoding_ = utf8_decoder_base_utf8_decoder_encoding::kAscii;
        (*this).non_ascii_start_ = NonAsciiStart(data.begin(), data.length() as u32) as i32;
        (*this).utf16_length_ = (*this).non_ascii_start_;
        if (*this).non_ascii_start_ == data.length() {
            return;
        }
        let mut is_one_byte: bool = true;
        let mut state: Utf8DfaDecoder_State = Utf8DfaDecoder::kAccept;
        let mut current: u32 = 0;
        let mut previous: u32 = 0;
        let mut cursor: *const u8 = data.begin().offset((*this).non_ascii_start_ as isize);
        let end: *const u8 = data.begin().offset(data.length() as isize);
        while cursor < end {
            if *cursor as u32 <= Utf8::kMaxOneByteChar && state == Utf8DfaDecoder::kAccept {
                previous = *cursor as u32;
                (*this).utf16_length_ = (*this).utf16_length_.wrapping_add(1);
                cursor = cursor.add(1);
                continue;
            }
            let previous_state = state;
            Utf8DfaDecoder::Decode(*cursor, &raw mut state, &raw mut current);
            if state < Utf8DfaDecoder::kAccept {
                if DecoderTraits_Utf8Decoder::kAllowIncompleteSequences {
                    state = Utf8DfaDecoder::kAccept;
                    is_one_byte = false;
                    (*this).utf16_length_ = (*this).utf16_length_.wrapping_add(1);
                    previous = Utf8::kBadChar;
                    current = 0;
                    // If we were trying to continue a multibyte sequence, try this byte
                    // again.
                    if previous_state != Utf8DfaDecoder::kAccept {
                        continue;
                    }
                } else {
                    (*this).encoding_ = utf8_decoder_base_utf8_decoder_encoding::kInvalid;
                    return;
                }
            } else if state == Utf8DfaDecoder::kAccept {
                if DecoderTraits_Utf8Decoder::IsInvalidSurrogatePair(previous, current) {
                    (*this).encoding_ = utf8_decoder_base_utf8_decoder_encoding::kInvalid;
                    return;
                }
                is_one_byte = is_one_byte && current <= Latin1::kMaxChar as u32;
                (*this).utf16_length_ = (*this).utf16_length_.wrapping_add(1);
                if current > Utf16::kMaxNonSurrogateCharCode {
                    (*this).utf16_length_ = (*this).utf16_length_.wrapping_add(1);
                }
                previous = current;
                current = 0;
            }
            cursor = cursor.add(1);
        }
        if state == Utf8DfaDecoder::kAccept {
            (*this).encoding_ = if is_one_byte {
                utf8_decoder_base_utf8_decoder_encoding::kLatin1
            } else {
                utf8_decoder_base_utf8_decoder_encoding::kUtf16
            };
        } else if DecoderTraits_Utf8Decoder::kAllowIncompleteSequences {
            (*this).encoding_ = utf8_decoder_base_utf8_decoder_encoding::kUtf16;
            (*this).utf16_length_ = (*this).utf16_length_.wrapping_add(1);
        } else {
            (*this).encoding_ = utf8_decoder_base_utf8_decoder_encoding::kInvalid;
        }
    }
}

impl Utf8DecoderBase_Wtf8Decoder {
    pub unsafe fn ctor(this: *mut Self, data: Vector_const_u8) {
        (*this).encoding_ = utf8_decoder_base_wtf8_decoder_encoding::kAscii;
        (*this).non_ascii_start_ = NonAsciiStart(data.begin(), data.length() as u32) as i32;
        (*this).utf16_length_ = (*this).non_ascii_start_;
        if (*this).non_ascii_start_ == data.length() {
            return;
        }
        let mut is_one_byte: bool = true;
        let mut state: GeneralizedUtf8DfaDecoder_State = GeneralizedUtf8DfaDecoder::kAccept;
        let mut current: u32 = 0;
        let mut previous: u32 = 0;
        let mut cursor: *const u8 = data.begin().offset((*this).non_ascii_start_ as isize);
        let end: *const u8 = data.begin().offset(data.length() as isize);
        while cursor < end {
            if *cursor as u32 <= Utf8::kMaxOneByteChar && state == GeneralizedUtf8DfaDecoder::kAccept {
                previous = *cursor as u32;
                (*this).utf16_length_ = (*this).utf16_length_.wrapping_add(1);
                cursor = cursor.add(1);
                continue;
            }
            let previous_state = state;
            GeneralizedUtf8DfaDecoder::Decode(*cursor, &raw mut state, &raw mut current);
            if state < GeneralizedUtf8DfaDecoder::kAccept {
                if DecoderTraits_Wtf8Decoder::kAllowIncompleteSequences {
                    state = GeneralizedUtf8DfaDecoder::kAccept;
                    is_one_byte = false;
                    (*this).utf16_length_ = (*this).utf16_length_.wrapping_add(1);
                    previous = Utf8::kBadChar;
                    current = 0;
                    // If we were trying to continue a multibyte sequence, try this byte
                    // again.
                    if previous_state != GeneralizedUtf8DfaDecoder::kAccept {
                        continue;
                    }
                } else {
                    (*this).encoding_ = utf8_decoder_base_wtf8_decoder_encoding::kInvalid;
                    return;
                }
            } else if state == GeneralizedUtf8DfaDecoder::kAccept {
                if DecoderTraits_Wtf8Decoder::IsInvalidSurrogatePair(previous, current) {
                    (*this).encoding_ = utf8_decoder_base_wtf8_decoder_encoding::kInvalid;
                    return;
                }
                is_one_byte = is_one_byte && current <= Latin1::kMaxChar as u32;
                (*this).utf16_length_ = (*this).utf16_length_.wrapping_add(1);
                if current > Utf16::kMaxNonSurrogateCharCode {
                    (*this).utf16_length_ = (*this).utf16_length_.wrapping_add(1);
                }
                previous = current;
                current = 0;
            }
            cursor = cursor.add(1);
        }
        if state == GeneralizedUtf8DfaDecoder::kAccept {
            (*this).encoding_ = if is_one_byte {
                utf8_decoder_base_wtf8_decoder_encoding::kLatin1
            } else {
                utf8_decoder_base_wtf8_decoder_encoding::kUtf16
            };
        } else if DecoderTraits_Wtf8Decoder::kAllowIncompleteSequences {
            (*this).encoding_ = utf8_decoder_base_wtf8_decoder_encoding::kUtf16;
            (*this).utf16_length_ = (*this).utf16_length_.wrapping_add(1);
        } else {
            (*this).encoding_ = utf8_decoder_base_wtf8_decoder_encoding::kInvalid;
        }
    }
}

impl Utf8DecoderBase_StrictUtf8Decoder {
    pub unsafe fn Decode_u8(this: *mut Self, mut out: *mut u8, data: Vector_const_u8) {
        CopyChars_u8_u8(out, data.begin(), (*this).non_ascii_start_ as usize);
        out = out.offset((*this).non_ascii_start_ as isize);
        let mut state: Utf8DfaDecoder_State = Utf8DfaDecoder::kAccept;
        let mut current: u32 = 0;
        let mut cursor: *const u8 = data.begin().offset((*this).non_ascii_start_ as isize);
        let end: *const u8 = data.begin().offset(data.length() as isize);
        while cursor < end {
            if *cursor as u32 <= Utf8::kMaxOneByteChar && state == Utf8DfaDecoder::kAccept {
                let v_1 = out;
                out = v_1.add(1);
                *v_1 = *cursor;
                cursor = cursor.add(1);
                continue;
            }
            let previous_state = state;
            Utf8DfaDecoder::Decode(*cursor, &raw mut state, &raw mut current);
            if DecoderTraits_StrictUtf8Decoder::kAllowIncompleteSequences && state < Utf8DfaDecoder::kAccept {
                state = Utf8DfaDecoder::kAccept;
                let v_2 = out;
                out = v_2.add(1);
                *v_2 = Utf8::kBadChar as u8;
                current = 0;
                // If we were trying to continue a multibyte sequence, try this byte
                // again.
                if previous_state != Utf8DfaDecoder::kAccept {
                    continue;
                }
            } else if state == Utf8DfaDecoder::kAccept {
                if size_of::<u8>() == 1 || current <= Utf16::kMaxNonSurrogateCharCode {
                    let v_3 = out;
                    out = v_3.add(1);
                    *v_3 = current as u8;
                } else {
                    let v_4 = out;
                    out = v_4.add(1);
                    *v_4 = Utf16::LeadSurrogate(current) as u8;
                    let v_5 = out;
                    out = v_5.add(1);
                    *v_5 = Utf16::TrailSurrogate(current) as u8;
                }
                current = 0;
            }
            cursor = cursor.add(1);
        }
        if DecoderTraits_StrictUtf8Decoder::kAllowIncompleteSequences && state != Utf8DfaDecoder::kAccept {
            *out = Utf8::kBadChar as u8;
        }
    }

    pub unsafe fn Decode_u16(this: *mut Self, mut out: *mut u16, data: Vector_const_u8) {
        internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_07df9(out, data.begin(), (*this).non_ascii_start_ as usize);
        out = out.offset((*this).non_ascii_start_ as isize);
        let mut state: Utf8DfaDecoder_State = Utf8DfaDecoder::kAccept;
        let mut current: u32 = 0;
        let mut cursor: *const u8 = data.begin().offset((*this).non_ascii_start_ as isize);
        let end: *const u8 = data.begin().offset(data.length() as isize);
        while cursor < end {
            if *cursor as u32 <= Utf8::kMaxOneByteChar && state == Utf8DfaDecoder::kAccept {
                let v_1 = out;
                out = v_1.add(1);
                *v_1 = *cursor as u16;
                cursor = cursor.add(1);
                continue;
            }
            let previous_state = state;
            Utf8DfaDecoder::Decode(*cursor, &raw mut state, &raw mut current);
            if DecoderTraits_StrictUtf8Decoder::kAllowIncompleteSequences && state < Utf8DfaDecoder::kAccept {
                state = Utf8DfaDecoder::kAccept;
                let v_2 = out;
                out = v_2.add(1);
                *v_2 = Utf8::kBadChar as u16;
                current = 0;
                // If we were trying to continue a multibyte sequence, try this byte
                // again.
                if previous_state != Utf8DfaDecoder::kAccept {
                    continue;
                }
            } else if state == Utf8DfaDecoder::kAccept {
                if size_of::<u16>() == 1 || current <= Utf16::kMaxNonSurrogateCharCode {
                    let v_3 = out;
                    out = v_3.add(1);
                    *v_3 = current as u16;
                } else {
                    let v_4 = out;
                    out = v_4.add(1);
                    *v_4 = Utf16::LeadSurrogate(current);
                    let v_5 = out;
                    out = v_5.add(1);
                    *v_5 = Utf16::TrailSurrogate(current);
                }
                current = 0;
            }
            cursor = cursor.add(1);
        }
        if DecoderTraits_StrictUtf8Decoder::kAllowIncompleteSequences && state != Utf8DfaDecoder::kAccept {
            *out = Utf8::kBadChar as u16;
        }
    }
}

impl Utf8DecoderBase_Utf8Decoder {
    pub unsafe fn Decode_u8(this: *mut Self, mut out: *mut u8, data: Vector_const_u8) {
        CopyChars_u8_u8(out, data.begin(), (*this).non_ascii_start_ as usize);
        out = out.offset((*this).non_ascii_start_ as isize);
        let mut state: Utf8DfaDecoder_State = Utf8DfaDecoder::kAccept;
        let mut current: u32 = 0;
        let mut cursor: *const u8 = data.begin().offset((*this).non_ascii_start_ as isize);
        let end: *const u8 = data.begin().offset(data.length() as isize);
        while cursor < end {
            if *cursor as u32 <= Utf8::kMaxOneByteChar && state == Utf8DfaDecoder::kAccept {
                let v_1 = out;
                out = v_1.add(1);
                *v_1 = *cursor;
                cursor = cursor.add(1);
                continue;
            }
            let previous_state = state;
            Utf8DfaDecoder::Decode(*cursor, &raw mut state, &raw mut current);
            if DecoderTraits_Utf8Decoder::kAllowIncompleteSequences && state < Utf8DfaDecoder::kAccept {
                state = Utf8DfaDecoder::kAccept;
                let v_2 = out;
                out = v_2.add(1);
                *v_2 = Utf8::kBadChar as u8;
                current = 0;
                // If we were trying to continue a multibyte sequence, try this byte
                // again.
                if previous_state != Utf8DfaDecoder::kAccept {
                    continue;
                }
            } else if state == Utf8DfaDecoder::kAccept {
                if size_of::<u8>() == 1 || current <= Utf16::kMaxNonSurrogateCharCode {
                    let v_3 = out;
                    out = v_3.add(1);
                    *v_3 = current as u8;
                } else {
                    let v_4 = out;
                    out = v_4.add(1);
                    *v_4 = Utf16::LeadSurrogate(current) as u8;
                    let v_5 = out;
                    out = v_5.add(1);
                    *v_5 = Utf16::TrailSurrogate(current) as u8;
                }
                current = 0;
            }
            cursor = cursor.add(1);
        }
        if DecoderTraits_Utf8Decoder::kAllowIncompleteSequences && state != Utf8DfaDecoder::kAccept {
            *out = Utf8::kBadChar as u8;
        }
    }

    pub unsafe fn Decode_u16(this: *mut Self, mut out: *mut u16, data: Vector_const_u8) {
        internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_07df9(out, data.begin(), (*this).non_ascii_start_ as usize);
        out = out.offset((*this).non_ascii_start_ as isize);
        let mut state: Utf8DfaDecoder_State = Utf8DfaDecoder::kAccept;
        let mut current: u32 = 0;
        let mut cursor: *const u8 = data.begin().offset((*this).non_ascii_start_ as isize);
        let end: *const u8 = data.begin().offset(data.length() as isize);
        while cursor < end {
            if *cursor as u32 <= Utf8::kMaxOneByteChar && state == Utf8DfaDecoder::kAccept {
                let v_1 = out;
                out = v_1.add(1);
                *v_1 = *cursor as u16;
                cursor = cursor.add(1);
                continue;
            }
            let previous_state = state;
            Utf8DfaDecoder::Decode(*cursor, &raw mut state, &raw mut current);
            if DecoderTraits_Utf8Decoder::kAllowIncompleteSequences && state < Utf8DfaDecoder::kAccept {
                state = Utf8DfaDecoder::kAccept;
                let v_2 = out;
                out = v_2.add(1);
                *v_2 = Utf8::kBadChar as u16;
                current = 0;
                // If we were trying to continue a multibyte sequence, try this byte
                // again.
                if previous_state != Utf8DfaDecoder::kAccept {
                    continue;
                }
            } else if state == Utf8DfaDecoder::kAccept {
                if size_of::<u16>() == 1 || current <= Utf16::kMaxNonSurrogateCharCode {
                    let v_3 = out;
                    out = v_3.add(1);
                    *v_3 = current as u16;
                } else {
                    let v_4 = out;
                    out = v_4.add(1);
                    *v_4 = Utf16::LeadSurrogate(current);
                    let v_5 = out;
                    out = v_5.add(1);
                    *v_5 = Utf16::TrailSurrogate(current);
                }
                current = 0;
            }
            cursor = cursor.add(1);
        }
        if DecoderTraits_Utf8Decoder::kAllowIncompleteSequences && state != Utf8DfaDecoder::kAccept {
            *out = Utf8::kBadChar as u16;
        }
    }
}

impl Utf8DecoderBase_Wtf8Decoder {
    pub unsafe fn Decode_u8(this: *mut Self, mut out: *mut u8, data: Vector_const_u8) {
        CopyChars_u8_u8(out, data.begin(), (*this).non_ascii_start_ as usize);
        out = out.offset((*this).non_ascii_start_ as isize);
        let mut state: GeneralizedUtf8DfaDecoder_State = GeneralizedUtf8DfaDecoder::kAccept;
        let mut current: u32 = 0;
        let mut cursor: *const u8 = data.begin().offset((*this).non_ascii_start_ as isize);
        let end: *const u8 = data.begin().offset(data.length() as isize);
        while cursor < end {
            if *cursor as u32 <= Utf8::kMaxOneByteChar && state == GeneralizedUtf8DfaDecoder::kAccept {
                let v_1 = out;
                out = v_1.add(1);
                *v_1 = *cursor;
                cursor = cursor.add(1);
                continue;
            }
            let previous_state = state;
            GeneralizedUtf8DfaDecoder::Decode(*cursor, &raw mut state, &raw mut current);
            if DecoderTraits_Wtf8Decoder::kAllowIncompleteSequences && state < GeneralizedUtf8DfaDecoder::kAccept {
                state = GeneralizedUtf8DfaDecoder::kAccept;
                let v_2 = out;
                out = v_2.add(1);
                *v_2 = Utf8::kBadChar as u8;
                current = 0;
                // If we were trying to continue a multibyte sequence, try this byte
                // again.
                if previous_state != GeneralizedUtf8DfaDecoder::kAccept {
                    continue;
                }
            } else if state == GeneralizedUtf8DfaDecoder::kAccept {
                if size_of::<u8>() == 1 || current <= Utf16::kMaxNonSurrogateCharCode {
                    let v_3 = out;
                    out = v_3.add(1);
                    *v_3 = current as u8;
                } else {
                    let v_4 = out;
                    out = v_4.add(1);
                    *v_4 = Utf16::LeadSurrogate(current) as u8;
                    let v_5 = out;
                    out = v_5.add(1);
                    *v_5 = Utf16::TrailSurrogate(current) as u8;
                }
                current = 0;
            }
            cursor = cursor.add(1);
        }
        if DecoderTraits_Wtf8Decoder::kAllowIncompleteSequences && state != GeneralizedUtf8DfaDecoder::kAccept {
            *out = Utf8::kBadChar as u8;
        }
    }

    pub unsafe fn Decode_u16(this: *mut Self, mut out: *mut u16, data: Vector_const_u8) {
        internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_07df9(out, data.begin(), (*this).non_ascii_start_ as usize);
        out = out.offset((*this).non_ascii_start_ as isize);
        let mut state: GeneralizedUtf8DfaDecoder_State = GeneralizedUtf8DfaDecoder::kAccept;
        let mut current: u32 = 0;
        let mut cursor: *const u8 = data.begin().offset((*this).non_ascii_start_ as isize);
        let end: *const u8 = data.begin().offset(data.length() as isize);
        while cursor < end {
            if *cursor as u32 <= Utf8::kMaxOneByteChar && state == GeneralizedUtf8DfaDecoder::kAccept {
                let v_1 = out;
                out = v_1.add(1);
                *v_1 = *cursor as u16;
                cursor = cursor.add(1);
                continue;
            }
            let previous_state = state;
            GeneralizedUtf8DfaDecoder::Decode(*cursor, &raw mut state, &raw mut current);
            if DecoderTraits_Wtf8Decoder::kAllowIncompleteSequences && state < GeneralizedUtf8DfaDecoder::kAccept {
                state = GeneralizedUtf8DfaDecoder::kAccept;
                let v_2 = out;
                out = v_2.add(1);
                *v_2 = Utf8::kBadChar as u16;
                current = 0;
                // If we were trying to continue a multibyte sequence, try this byte
                // again.
                if previous_state != GeneralizedUtf8DfaDecoder::kAccept {
                    continue;
                }
            } else if state == GeneralizedUtf8DfaDecoder::kAccept {
                if size_of::<u16>() == 1 || current <= Utf16::kMaxNonSurrogateCharCode {
                    let v_3 = out;
                    out = v_3.add(1);
                    *v_3 = current as u16;
                } else {
                    let v_4 = out;
                    out = v_4.add(1);
                    *v_4 = Utf16::LeadSurrogate(current);
                    let v_5 = out;
                    out = v_5.add(1);
                    *v_5 = Utf16::TrailSurrogate(current);
                }
                current = 0;
            }
            cursor = cursor.add(1);
        }
        if DecoderTraits_Wtf8Decoder::kAllowIncompleteSequences && state != GeneralizedUtf8DfaDecoder::kAccept {
            *out = Utf8::kBadChar as u16;
        }
    }
}

// The return value may point to the first aligned word containing the first
// non-one-byte character, rather than directly to the non-one-byte character.
// If the return value is >= the passed length, the entire string was
// one-byte.
#[inline]
pub unsafe fn NonAsciiStart(mut chars: *const u8, length: u32) -> u32 {
    let start = chars;
    let limit: *const u8 = chars.offset(length as isize);
    if length as usize >= kIntptrSize as usize {
        // Check unaligned bytes.
        while !IsAligned_isize_i32(chars as usize as isize, kIntptrSize) {
            if *chars as u32 > Utf8::kMaxOneByteChar {
                return rt::ptr_diff(chars, start) as u32;
            }
            chars = chars.add(1);
        }
        let non_one_byte_mask: usize = kUintptrAllBitsSet / 0xFF * 0x80;
        while chars.add(size_of::<usize>()) <= limit {
            if (*(chars as *const usize) & non_one_byte_mask) != 0 {
                return rt::ptr_diff(chars, start) as u32;
            }
            chars = chars.add(size_of::<usize>());
        }
    }
    // Check remaining unaligned bytes.
    while chars < limit {
        if *chars as u32 > Utf8::kMaxOneByteChar {
            return rt::ptr_diff(chars, start) as u32;
        }
        chars = chars.add(1);
    }
    rt::ptr_diff(chars, start) as u32
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Utf8DecoderBase_StrictUtf8Decoder {
    pub encoding_: Utf8DecoderBase_StrictUtf8Decoder_Encoding,
    pub non_ascii_start_: i32,
    pub utf16_length_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Utf8DecoderBase_Utf8Decoder {
    pub encoding_: Utf8DecoderBase_Utf8Decoder_Encoding,
    pub non_ascii_start_: i32,
    pub utf16_length_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Utf8DecoderBase_Wtf8Decoder {
    pub encoding_: Utf8DecoderBase_Wtf8Decoder_Encoding,
    pub non_ascii_start_: i32,
    pub utf16_length_: i32,
}

pub type Utf8DecoderBase_StrictUtf8Decoder_Encoding = u8;
pub mod utf8_decoder_base_strict_utf8_decoder_encoding {
    pub const kAscii: u8 = 0;
    pub const kLatin1: u8 = 1;
    pub const kUtf16: u8 = 2;
    pub const kInvalid: u8 = 3;
}

pub type Utf8DecoderBase_Utf8Decoder_Encoding = u8;
pub mod utf8_decoder_base_utf8_decoder_encoding {
    pub const kAscii: u8 = 0;
    pub const kLatin1: u8 = 1;
    pub const kUtf16: u8 = 2;
    pub const kInvalid: u8 = 3;
}

pub type Utf8DecoderBase_Wtf8Decoder_Encoding = u8;
pub mod utf8_decoder_base_wtf8_decoder_encoding {
    pub const kAscii: u8 = 0;
    pub const kLatin1: u8 = 1;
    pub const kUtf16: u8 = 2;
    pub const kInvalid: u8 = 3;
}

impl Utf8DecoderBase_Utf8Decoder {
    #[inline]
    pub unsafe fn is_ascii(self) -> bool { self.encoding_ == utf8_decoder_base_utf8_decoder_encoding::kAscii }
}

impl Utf8DecoderBase_StrictUtf8Decoder {
    #[inline]
    pub unsafe fn is_one_byte(self) -> bool {
        self.encoding_ <= utf8_decoder_base_strict_utf8_decoder_encoding::kLatin1
    }
}

impl Utf8DecoderBase_Utf8Decoder {
    #[inline]
    pub unsafe fn is_one_byte(self) -> bool { self.encoding_ <= utf8_decoder_base_utf8_decoder_encoding::kLatin1 }
}

impl Utf8DecoderBase_Wtf8Decoder {
    #[inline]
    pub unsafe fn is_one_byte(self) -> bool { self.encoding_ <= utf8_decoder_base_wtf8_decoder_encoding::kLatin1 }
}

impl Utf8DecoderBase_StrictUtf8Decoder {
    #[inline]
    pub unsafe fn utf16_length(self) -> i32 { self.utf16_length_ }
}

impl Utf8DecoderBase_Utf8Decoder {
    #[inline]
    pub unsafe fn utf16_length(self) -> i32 { self.utf16_length_ }
}

impl Utf8DecoderBase_Wtf8Decoder {
    #[inline]
    pub unsafe fn utf16_length(self) -> i32 { self.utf16_length_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Utf8Decoder {
    pub base: Utf8DecoderBase_Utf8Decoder,
}

impl Utf8Decoder {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: Vector_const_u8) {
        Utf8DecoderBase_Utf8Decoder::ctor(this as *mut Utf8DecoderBase_Utf8Decoder, data);
    }

    // This decoder never fails; an invalid byte sequence decodes to U+FFFD and
    // then the decode continues.
    #[inline]
    pub unsafe fn is_invalid(self) -> bool { false }
}

// Like Utf8Decoder above, except that instead of replacing invalid sequences
// with U+FFFD, we have a separate Encoding::kInvalid state, and we also accept
// isolated surrogates.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Wtf8Decoder {
    pub base: Utf8DecoderBase_Wtf8Decoder,
}

impl Wtf8Decoder {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: Vector_const_u8) {
        Utf8DecoderBase_Wtf8Decoder::ctor(this as *mut Utf8DecoderBase_Wtf8Decoder, data);
    }

    #[inline]
    pub unsafe fn is_invalid(self) -> bool { self.base.encoding_ == utf8_decoder_base_wtf8_decoder_encoding::kInvalid }
}

// Like Utf8Decoder above, except that instead of replacing invalid sequences
// with U+FFFD, we have a separate Encoding::kInvalid state.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictUtf8Decoder {
    pub base: Utf8DecoderBase_StrictUtf8Decoder,
}

impl StrictUtf8Decoder {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: Vector_const_u8) {
        Utf8DecoderBase_StrictUtf8Decoder::ctor(this as *mut Utf8DecoderBase_StrictUtf8Decoder, data);
    }

    #[inline]
    pub unsafe fn is_invalid(self) -> bool {
        self.base.encoding_ == utf8_decoder_base_strict_utf8_decoder_encoding::kInvalid
    }
}
