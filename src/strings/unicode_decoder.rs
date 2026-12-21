// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/strings/unicode-decoder.cc, src/strings/unicode-decoder.h

use std::marker::PhantomData;
use crate::include::v8_internal::UINTPTR_ALL_BITS_SET;
use crate::src::base::vector::Vector;
use crate::src::common::globals::INTPTR_SIZE;
use crate::src::copies::base::macros::is_aligned_isize_i32;
use crate::src::strings::unicode::{Latin1, Utf16, Utf8};
use crate::src::utils::memcopy::{copy_chars_u8_u16_2, copy_chars_u8_u8};
use crate::third_party::utf8_decoder::generalized_utf8_decoder::GeneralizedUtf8DfaDecoder;
use crate::third_party::utf8_decoder::utf8_decoder::Utf8DfaDecoder;
use rt::{Place as _, Ptr, Text as _};

/// The return value may point to the first aligned word containing the first
/// non-one-byte character, rather than directly to the non-one-byte character.
/// If the return value is >= the passed length, the entire string was
/// one-byte.
#[inline]
pub unsafe fn non_ascii_start(mut chars: Ptr<u8>, length: u32) -> u32 {
    let start = chars;
    let limit = chars.offset(length as isize);
    if length as usize >= INTPTR_SIZE as usize {
        // Check unaligned bytes.
        while !is_aligned_isize_i32(chars.raw() as usize as isize, INTPTR_SIZE) {
            if *chars as u32 > Utf8::MAX_ONE_BYTE_CHAR {
                return rt::ptr_diff(chars, start) as u32;
            }
            chars = chars.add(1);
        }
        // Check aligned words.
        rt::dcheck!(Utf8::MAX_ONE_BYTE_CHAR == 0x7F);
        let non_one_byte_mask = UINTPTR_ALL_BITS_SET / 0xFF * 0x80;
        while chars.add(size_of::<usize>()) <= limit {
            if (*chars.cast::<usize>() & non_one_byte_mask) != 0 {
                return rt::ptr_diff(chars, start) as u32;
            }
            chars = chars.add(size_of::<usize>());
        }
    }
    // Check remaining unaligned bytes.
    while chars < limit {
        if *chars as u32 > Utf8::MAX_ONE_BYTE_CHAR {
            return rt::ptr_diff(chars, start) as u32;
        }
        chars = chars.add(1);
    }
    rt::ptr_diff(chars, start) as u32
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Utf8DecoderBase<Decoder> {
    pub encoding: Utf8DecoderBaseEncoding,
    pub non_ascii_start: i32,
    pub utf16_length: i32,
    pub _of: PhantomData<Decoder>,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Utf8DecoderBaseEncoding {
    Ascii,
    Latin1,
    Utf16,
    Invalid,
}

impl Utf8DecoderBase<Utf8Decoder> {
    #[inline]
    pub unsafe fn is_ascii(self) -> bool { matches!(self.encoding, Utf8DecoderBaseEncoding::Ascii) }
}

impl<Decoder: Copy> Utf8DecoderBase<Decoder> {
    #[inline]
    pub unsafe fn is_one_byte(self) -> bool { self.encoding as u8 <= Utf8DecoderBaseEncoding::Latin1 as u8 }

    #[inline]
    // DCHECK(!is_invalid());
    pub unsafe fn utf16_length(self) -> i32 { self.utf16_length }

    pub unsafe fn construct<const N: u8, T: Copy, const M: bool, U: Copy>(&self, data: Vector<u8>)
    where
        T: Decode,
        U: IsInvalidSurrogatePair,
    {
        self.m().encoding = Utf8DecoderBaseEncoding::Ascii;
        self.m().non_ascii_start = non_ascii_start(data.begin(), data.length() as u32) as i32;
        self.m().utf16_length = self.non_ascii_start;
        if self.non_ascii_start == data.length() {
            return;
        }
        let mut is_one_byte = true;
        let mut state = N;
        let mut current: u32 = 0;
        let mut previous: u32 = 0;
        let mut cursor = data.begin().offset(self.non_ascii_start as isize);
        let end = data.begin().offset(data.length() as isize);
        while cursor < end {
            if *cursor as u32 <= Utf8::MAX_ONE_BYTE_CHAR && state == N {
                // DCHECK_EQ(0u, current);
                // DCHECK(!Traits::IsInvalidSurrogatePair(previous, *cursor));
                previous = *cursor as u32;
                self.m().utf16_length = self.utf16_length.wrapping_add(1);
                cursor = cursor.add(1);
                continue;
            }
            let previous_state = state;
            <T as Decode>::decode(*cursor, state.p(), current.p());
            if state < N {
                // DCHECK_EQ(state, Traits::DfaDecoder::kReject);
                if M {
                    state = N;
                    is_one_byte = false;
                    self.m().utf16_length = self.utf16_length.wrapping_add(1);
                    previous = Utf8::BAD_CHAR;
                    current = 0;
                    // If we were trying to continue a multibyte sequence, try this byte
                    // again.
                    if previous_state != N {
                        continue;
                    }
                } else {
                    self.m().encoding = Utf8DecoderBaseEncoding::Invalid;
                    return;
                }
            } else if state == N {
                if <U as IsInvalidSurrogatePair>::is_invalid_surrogate_pair(previous, current) {
                    self.m().encoding = Utf8DecoderBaseEncoding::Invalid;
                    return;
                }
                is_one_byte = is_one_byte && current <= Latin1::MAX_CHAR as u32;
                self.m().utf16_length = self.utf16_length.wrapping_add(1);
                if current > Utf16::MAX_NON_SURROGATE_CHAR_CODE {
                    self.m().utf16_length = self.utf16_length.wrapping_add(1);
                }
                previous = current;
                current = 0;
            }
            cursor = cursor.add(1);
        }
        if state == N {
            self.m().encoding =
                if is_one_byte { Utf8DecoderBaseEncoding::Latin1 } else { Utf8DecoderBaseEncoding::Utf16 };
        } else if M {
            self.m().encoding = Utf8DecoderBaseEncoding::Utf16;
            self.m().utf16_length = self.utf16_length.wrapping_add(1);
        } else {
            self.m().encoding = Utf8DecoderBaseEncoding::Invalid;
        }
    }

    pub unsafe fn decode<const N: u8, T: Copy, const M: bool>(&self, mut out: Ptr<u8>, data: Vector<u8>)
    where
        T: Decode,
    {
        // DCHECK(!is_invalid());
        copy_chars_u8_u8(out.raw(), data.begin().raw(), self.non_ascii_start as usize);
        out = out.offset(self.non_ascii_start as isize);
        let mut state = N;
        let mut current: u32 = 0;
        let mut cursor = data.begin().offset(self.non_ascii_start as isize);
        let end = data.begin().offset(data.length() as isize);
        while cursor < end {
            if *cursor as u32 <= Utf8::MAX_ONE_BYTE_CHAR && state == N {
                // DCHECK_EQ(0u, current);
                let v = out;
                out = v.add(1);
                *v.m() = *cursor;
                cursor = cursor.add(1);
                continue;
            }
            let previous_state = state;
            <T as Decode>::decode(*cursor, state.p(), current.p());
            if M && state < N {
                state = N;
                let v = out;
                out = v.add(1);
                *v.m() = Utf8::BAD_CHAR as u8;
                current = 0;
                // If we were trying to continue a multibyte sequence, try this byte
                // again.
                if previous_state != N {
                    continue;
                }
            } else if state == N {
                if size_of::<u8>() == 1 || current <= Utf16::MAX_NON_SURROGATE_CHAR_CODE {
                    let v = out;
                    out = v.add(1);
                    *v.m() = current as u8;
                } else {
                    let v = out;
                    out = v.add(1);
                    *v.m() = Utf16::lead_surrogate(current) as u8;
                    let v_2 = out;
                    out = v_2.add(1);
                    *v_2.m() = Utf16::trail_surrogate(current) as u8;
                }
                current = 0;
            }
            cursor = cursor.add(1);
        }
        if M && state != N {
            *out.m() = Utf8::BAD_CHAR as u8;
            // DCHECK_EQ(state, Traits::DfaDecoder::ACCEPT);
        }
    }

    pub unsafe fn decode_u16<const N: u8, T: Copy, const M: bool>(&self, mut out: Ptr<u16>, data: Vector<u8>)
    where
        T: Decode,
    {
        // DCHECK(!is_invalid());
        copy_chars_u8_u16_2(out.raw(), data.begin().raw(), self.non_ascii_start as usize);
        out = out.offset(self.non_ascii_start as isize);
        let mut state = N;
        let mut current: u32 = 0;
        let mut cursor = data.begin().offset(self.non_ascii_start as isize);
        let end = data.begin().offset(data.length() as isize);
        while cursor < end {
            if *cursor as u32 <= Utf8::MAX_ONE_BYTE_CHAR && state == N {
                // DCHECK_EQ(0u, current);
                let v = out;
                out = v.add(1);
                *v.m() = *cursor as u16;
                cursor = cursor.add(1);
                continue;
            }
            let previous_state = state;
            <T as Decode>::decode(*cursor, state.p(), current.p());
            if M && state < N {
                state = N;
                let v = out;
                out = v.add(1);
                *v.m() = Utf8::BAD_CHAR as u16;
                current = 0;
                // If we were trying to continue a multibyte sequence, try this byte
                // again.
                if previous_state != N {
                    continue;
                }
            } else if state == N {
                if size_of::<u16>() == 1 || current <= Utf16::MAX_NON_SURROGATE_CHAR_CODE {
                    let v = out;
                    out = v.add(1);
                    *v.m() = current as u16;
                } else {
                    let v = out;
                    out = v.add(1);
                    *v.m() = Utf16::lead_surrogate(current);
                    let v_2 = out;
                    out = v_2.add(1);
                    *v_2.m() = Utf16::trail_surrogate(current);
                }
                current = 0;
            }
            cursor = cursor.add(1);
        }
        if M && state != N {
            *out.m() = Utf8::BAD_CHAR as u16;
            // DCHECK_EQ(state, Traits::DfaDecoder::ACCEPT);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Utf8Decoder {
    pub base: Utf8DecoderBase<Utf8Decoder>,
}

rt::derives!(Utf8Decoder, base: Utf8DecoderBase<Utf8Decoder>);

impl Utf8Decoder {
    #[inline]
    pub unsafe fn construct(&self, data: Vector<u8>) {
        Utf8DecoderBase::<Self>::construct::<
            { Utf8DfaDecoder::ACCEPT },
            Utf8DfaDecoder,
            { DecoderTraitsUtf8Decoder::ALLOW_INCOMPLETE_SEQUENCES },
            DecoderTraitsUtf8Decoder,
        >(self, data);
    }

    /// This decoder never fails; an invalid byte sequence decodes to U+FFFD and
    /// then the decode continues.
    #[inline]
    // DCHECK_NE(encoding, Encoding::kInvalid);
    pub unsafe fn is_invalid(self) -> bool { false }
}

/// Like Utf8Decoder above, except that instead of replacing invalid sequences
/// with U+FFFD, we have a separate Encoding::kInvalid state, and we also accept
/// isolated surrogates.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Wtf8Decoder {
    pub base: Utf8DecoderBase<Wtf8Decoder>,
}

rt::derives!(Wtf8Decoder, base: Utf8DecoderBase<Wtf8Decoder>);

impl Wtf8Decoder {
    #[inline]
    pub unsafe fn construct(&self, data: Vector<u8>) {
        Utf8DecoderBase::<Self>::construct::<
            { GeneralizedUtf8DfaDecoder::ACCEPT },
            GeneralizedUtf8DfaDecoder,
            { DecoderTraitsWtf8Decoder::ALLOW_INCOMPLETE_SEQUENCES },
            DecoderTraitsWtf8Decoder,
        >(self, data);
    }

    #[inline]
    pub unsafe fn is_invalid(self) -> bool { matches!(self.encoding, Utf8DecoderBaseEncoding::Invalid) }
}

/// Like Utf8Decoder above, except that instead of replacing invalid sequences
/// with U+FFFD, we have a separate Encoding::kInvalid state.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictUtf8Decoder {
    pub base: Utf8DecoderBase<StrictUtf8Decoder>,
}

rt::derives!(StrictUtf8Decoder, base: Utf8DecoderBase<StrictUtf8Decoder>);

impl StrictUtf8Decoder {
    #[inline]
    pub unsafe fn construct(&self, data: Vector<u8>) {
        Utf8DecoderBase::<Self>::construct::<
            { Utf8DfaDecoder::ACCEPT },
            Utf8DfaDecoder,
            { DecoderTraitsStrictUtf8Decoder::ALLOW_INCOMPLETE_SEQUENCES },
            DecoderTraitsStrictUtf8Decoder,
        >(self, data);
    }

    #[inline]
    pub unsafe fn is_invalid(self) -> bool { matches!(self.encoding, Utf8DecoderBaseEncoding::Invalid) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecoderTraitsUtf8Decoder {
    pub _empty: u8,
}

impl DecoderTraitsUtf8Decoder {
    #[inline]
    pub unsafe fn is_invalid_surrogate_pair(lead: u32, trail: u32) -> bool {
        // The DfaDecoder will only ever decode Unicode scalar values, and all
        // sequences of USVs are valid.
        rt::dcheck!(!Utf16::is_lead_surrogate(trail as i32));
        rt::dcheck!(!Utf16::is_trail_surrogate(trail as i32));
        false
    }

    pub const ALLOW_INCOMPLETE_SEQUENCES: bool = true;
}

rt::forward!(DecoderTraitsUtf8Decoder as IsInvalidSurrogatePair: is_invalid_surrogate_pair(lead: u32, trail: u32) -> bool = Self::is_invalid_surrogate_pair);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecoderTraitsWtf8Decoder {
    pub _empty: u8,
}

impl DecoderTraitsWtf8Decoder {
    #[inline]
    pub unsafe fn is_invalid_surrogate_pair(lead: u32, trail: u32) -> bool {
        Utf16::is_surrogate_pair(lead as i32, trail as i32)
    }

    pub const ALLOW_INCOMPLETE_SEQUENCES: bool = false;
}

rt::forward!(DecoderTraitsWtf8Decoder as IsInvalidSurrogatePair: is_invalid_surrogate_pair(lead: u32, trail: u32) -> bool = Self::is_invalid_surrogate_pair);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecoderTraitsStrictUtf8Decoder {
    pub _empty: u8,
}

impl DecoderTraitsStrictUtf8Decoder {
    #[inline]
    pub unsafe fn is_invalid_surrogate_pair(lead: u32, trail: u32) -> bool {
        // The DfaDecoder will only ever decode Unicode scalar values, and all
        // sequences of USVs are valid.
        rt::dcheck!(!Utf16::is_lead_surrogate(trail as i32));
        rt::dcheck!(!Utf16::is_trail_surrogate(trail as i32));
        false
    }

    pub const ALLOW_INCOMPLETE_SEQUENCES: bool = false;
}

rt::forward!(DecoderTraitsStrictUtf8Decoder as IsInvalidSurrogatePair: is_invalid_surrogate_pair(lead: u32, trail: u32) -> bool = Self::is_invalid_surrogate_pair);

pub trait IsInvalidSurrogatePair: Sized {
    unsafe fn is_invalid_surrogate_pair(lead: u32, trail: u32) -> bool;
}

pub trait Decode: Sized {
    unsafe fn decode(byte: u8, state: Ptr<u8>, buffer: Ptr<u32>);
}
