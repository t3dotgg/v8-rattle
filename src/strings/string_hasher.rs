// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/strings/string-hasher-inl.h, src/strings/string-hasher.cc, src/strings/string-hasher.h

use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::src::base::bit_field::{BitField_u32_2_24, BitField_u32_2_30, base_kShift_39a91, base_kShift_e82a8};
use crate::src::common::globals::kMaxSafeIntegerUint64;
use crate::src::copies::third_party::rapidhash_v8::rapidhash::{
    rapidhash_ConvertTo8BitHashReader, rapidhash_PlainHashReader,
};
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::name::{Name, name_hash_field_type};
use crate::src::objects::string::String_;
use crate::third_party::highway::src::hwy::ops::generic_ops::Eq_Vec128_u16_8;
use crate::third_party::highway::src::hwy::ops::shared::Simd;
use crate::third_party::highway::src::hwy::ops::x86_128::{AllTrue_Simd_u16_8_0, And, LoadU, Set_Simd_u16_8_0, Zero};

pub unsafe fn ConvertRawHashToUsableHash_u32(raw_hash: u32) -> u32 {
    // Limit to the supported bits.
    let hash = (raw_hash & BitField_u32_2_30::base_kMax_dfe65) as i32;
    // Ensure that the hash is kZeroHash, if the computed value is 0.
    (if hash == 0 { StringHasher::kZeroHash } else { hash }) as u32
}

pub unsafe fn ConvertRawHashToUsableHash_usize(raw_hash: usize) -> u32 {
    // Limit to the supported bits.
    let hash = (raw_hash & BitField_u32_2_30::base_kMax_dfe65 as usize) as i32;
    // Ensure that the hash is kZeroHash, if the computed value is 0.
    (if hash == 0 { StringHasher::kZeroHash } else { hash }) as u32
}

#[inline(always)]
pub unsafe fn IsOnly8Bit(chars: *const u16, len: u32) -> bool {
    // For small strings, use a simple scalar loop to avoid SIMD overhead.
    // Threshold of 16 is chosen to balance setup cost vs benefit.
    if len <= 16 {
        for i in 0..len {
            if *chars.offset(i as isize) > 0xFF {
                return false;
            }
        }
        return true;
    }
    // For larger strings, use the non-inlined SIMD implementation.
    IsOnly8BitSIMD(chars, len)
}

#[inline(always)]
pub unsafe fn GetRapidHash(
    chars: *const u8,
    length: u32,
    seed: usize,
    secret: *const usize,
    out_one_byte_content: *mut bool,
) -> usize {
    if !out_one_byte_content.is_null() {
        *out_one_byte_content = true;
    }
    rapidhash_PlainHashReader(chars, length as usize, seed, secret)
}

#[inline(always)]
pub unsafe fn GetRapidHash_u16_ptr(
    chars: *const u16,
    length: u32,
    seed: usize,
    secret: *const usize,
    out_one_byte_content: *mut bool,
) -> usize {
    // For 2-byte strings we need to preserve the same hash for strings in just
    // the latin-1 range. Reuse the IsOnly8Bit pass to report whether the
    // content fits in one byte; callers (e.g. internalization) use this to
    // canonicalize without a second scan.
    let one_byte = IsOnly8Bit(chars, length);
    if !out_one_byte_content.is_null() {
        *out_one_byte_content = one_byte;
    }
    if one_byte {
        return HashConvertingTo8Bit(chars, length, seed, secret);
    }
    rapidhash_PlainHashReader(chars as *const u8, 2u32.wrapping_mul(length) as usize, seed, secret)
}

#[inline(always)]
pub unsafe fn GetUsableRapidHash_u8(
    chars: *const u8,
    length: u32,
    seed: usize,
    secret: *const usize,
    out_one_byte_content: *mut bool,
) -> u32 {
    ConvertRawHashToUsableHash_usize(GetRapidHash(chars, length, seed, secret, out_one_byte_content))
}

#[inline(always)]
pub unsafe fn GetUsableRapidHash_u16(
    chars: *const u16,
    length: u32,
    seed: usize,
    secret: *const usize,
    out_one_byte_content: *mut bool,
) -> u32 {
    ConvertRawHashToUsableHash_usize(GetRapidHash_u16_ptr(chars, length, seed, secret, out_one_byte_content))
}

impl RunningStringHasher {
    #[inline(always)]
    pub unsafe fn AddCharacter(this: *mut Self, c: u16) {
        (*this).running_hash_ = (*this).running_hash_.wrapping_add(c as u32);
        (*this).running_hash_ = (*this).running_hash_.wrapping_add((*this).running_hash_ << 10);
        (*this).running_hash_ ^= (*this).running_hash_ >> 6;
    }

    #[inline(always)]
    pub unsafe fn Finalize(this: *mut Self) -> u32 {
        (*this).running_hash_ = (*this).running_hash_.wrapping_add((*this).running_hash_ << 3);
        (*this).running_hash_ ^= (*this).running_hash_ >> 11;
        (*this).running_hash_ = (*this).running_hash_.wrapping_add((*this).running_hash_ << 15);
        ConvertRawHashToUsableHash_u32((*this).running_hash_)
    }
}

impl StringHasher {
    #[inline(always)]
    pub unsafe fn GetTrivialHash(length: u32) -> u32 {
        // The hash of a large string is simply computed from the length.
        // Ensure that the max length is small enough to be encoded without losing
        // information.
        const { assert!(String_::kMaxLength <= BitField_u32_2_30::base_kMax_dfe65) };
        let hash = length;
        Name::CreateHashFieldValue(hash, name_hash_field_type::kHash)
    }

    /// Raw encode/decode without seeding. Use the public overloads above.
    #[inline(always)]
    pub unsafe fn MakeArrayIndexHash(mut value: u32, length: u32) -> u32 {
        // For array indexes mix the length into the hash as an array index could
        // be zero.
        value = value.wrapping_shl(base_kShift_e82a8 as u32);
        value |= length.wrapping_shl(base_kShift_39a91 as u32);
        value
    }

    #[inline(always)]
    pub unsafe fn DecodeArrayIndexFromHashField(raw_hash_field: u32) -> u32 {
        BitField_u32_2_24::base_decode_u32_f0a0f::<{ BitField_u32_2_24::base_kMask_54376 }, { base_kShift_e82a8 }>(
            raw_hash_field,
        )
    }

    /// Calculate the hash value for a string consisting of 1 to
    /// String::kMaxArrayIndexSize digits with no leading zeros (except "0").
    ///
    /// The entire hash field consists of (from least significant bit to most):
    ///  - HashFieldType::kIntegerIndex
    ///  - kArrayIndexValueBits::kSize bits containing the hash value
    ///  - The length of the decimal string
    ///
    /// When V8_ENABLE_SEEDED_ARRAY_INDEX_HASH is enabled, the numeric value
    /// is scrambled using secrets derived from the hash seed. When it's disabled
    /// the public overloads ignore the seed, whose retrieval should be optimized
    /// away in common configurations.
    #[inline(always)]
    pub unsafe fn MakeArrayIndexHash_HashSeed(value: u32, length: u32, seed: HashSeed) -> u32 {
        Self::MakeArrayIndexHash(value, length)
    }

    /// Decode array index value from raw hash field and reverse seeding, if any.
    #[inline(always)]
    pub unsafe fn DecodeArrayIndexFromHashField_HashSeed(raw_hash_field: u32, seed: HashSeed) -> u32 {
        let value = Self::DecodeArrayIndexFromHashField(raw_hash_field);
        value
    }
}

pub type IndexParseResult = u32;
pub const kSuccess: IndexParseResult = 0;
pub const kNonIndex: IndexParseResult = 1;
pub const kOverflow: IndexParseResult = 2;

#[inline(always)]
pub unsafe fn TryParseArrayIndex_u8(chars: *const u8, length: u32, i: *mut u32, index: *mut usize) -> IndexParseResult {
    // The leading character can only be a zero for the string "0"; otherwise this
    // isn't a valid index string.
    *index = (*chars.add(0) as i32).wrapping_sub(b'0' as i32) as usize;
    *i = 1;
    if *index > 9 {
        return kNonIndex;
    }
    if *index == 0 {
        if length > 1 {
            return kNonIndex;
        }
        return kSuccess;
    }
    if length > Name::kMaxArrayIndexSize as u32 {
        return kOverflow;
    }
    // TODO(leszeks): Use SIMD for this loop.
    while *i < length {
        let c = *chars.offset(*i as isize);
        let val = (c as u32).wrapping_sub(b'0' as u32);
        if val > 9 {
            return kNonIndex;
        }
        *index = 10usize.wrapping_mul(*index).wrapping_add(val as usize);
        *i = (*i).wrapping_add(1);
    }
    // If we have a large type for index, we'll never overflow it, so we can
    // have a simple comparison for array index overflow.
    if *index > Name::kMaxArrayIndex as usize {
        return kOverflow;
    }
    kSuccess
}

#[inline(always)]
pub unsafe fn TryParseArrayIndex_u16(
    chars: *const u16,
    length: u32,
    i: *mut u32,
    index: *mut usize,
) -> IndexParseResult {
    // The leading character can only be a zero for the string "0"; otherwise this
    // isn't a valid index string.
    *index = (*chars.add(0) as i32).wrapping_sub(b'0' as i32) as usize;
    *i = 1;
    if *index > 9 {
        return kNonIndex;
    }
    if *index == 0 {
        if length > 1 {
            return kNonIndex;
        }
        return kSuccess;
    }
    if length > Name::kMaxArrayIndexSize as u32 {
        return kOverflow;
    }
    // TODO(leszeks): Use SIMD for this loop.
    while *i < length {
        let c = *chars.offset(*i as isize);
        let val = (c as u32).wrapping_sub(b'0' as u32);
        if val > 9 {
            return kNonIndex;
        }
        *index = 10usize.wrapping_mul(*index).wrapping_add(val as usize);
        *i = (*i).wrapping_add(1);
    }
    // If we have a large type for index, we'll never overflow it, so we can
    // have a simple comparison for array index overflow.
    if *index > Name::kMaxArrayIndex as usize {
        return kOverflow;
    }
    kSuccess
}

// The following function wouldn't do anything on 32-bit platforms, because
// kMaxArrayIndexSize == kMaxIntegerIndexSize there.

#[inline(always)]
pub unsafe fn TryParseIntegerIndex_u8(chars: *const u8, length: u32, mut i: u32, mut index: usize) -> IndexParseResult {
    while i < length {
        // We should never be anywhere near overflowing, so we can just do
        // one range check at the end.
        let c = *chars.offset(i as isize);
        let val = (c as u32).wrapping_sub(b'0' as u32);
        if val > 9 {
            return kNonIndex;
        }
        index = 10usize.wrapping_mul(index).wrapping_add(val as usize);
        i = i.wrapping_add(1);
    }
    if index > kMaxSafeIntegerUint64 {
        return kOverflow;
    }
    kSuccess
}

#[inline(always)]
pub unsafe fn TryParseIntegerIndex_u16(
    chars: *const u16,
    length: u32,
    mut i: u32,
    mut index: usize,
) -> IndexParseResult {
    while i < length {
        // We should never be anywhere near overflowing, so we can just do
        // one range check at the end.
        let c = *chars.offset(i as isize);
        let val = (c as u32).wrapping_sub(b'0' as u32);
        if val > 9 {
            return kNonIndex;
        }
        index = 10usize.wrapping_mul(index).wrapping_add(val as usize);
        i = i.wrapping_add(1);
    }
    if index > kMaxSafeIntegerUint64 {
        return kOverflow;
    }
    kSuccess
}

impl StringHasher {
    /// If `out_one_byte_content` is non-null, it is set to whether the input
    /// content fits in one byte; remains untouched when no content scan happens
    /// (trivial-hash for length > kMaxHashCalcLength). Used by internalization
    /// to canonicalize 2-byte-with-1-byte-content without a second pass.
    #[inline]
    pub unsafe fn HashSequentialString_i8(
        chars_raw: *const i8,
        length: u32,
        seed: HashSeed,
        out_one_byte_content: *mut __Cr_optional_15d95<bool>,
    ) -> u32 {
        let chars = chars_raw as *const u8;
        if length >= 1 {
            if length <= Name::kMaxIntegerIndexSize as u32 {
                // Possible array or integer index; try to compute the array index hash.
                let mut index: usize = 0;
                let mut i: u32 = 0;
                match TryParseArrayIndex_u8(chars, length, &raw mut i, &raw mut index) {
                    kSuccess => {
                        if !out_one_byte_content.is_null() {
                            *out_one_byte_content = __Cr_optional_15d95::<bool>::__Cr_new_T_389_124fd(true);
                        }
                        return Self::MakeArrayIndexHash_HashSeed(index as u32, length, seed);
                    }
                    kNonIndex => {
                        // A non-index result from TryParseArrayIndex means we don't need to
                        // check for integer indices.
                    }
                    kOverflow => {
                        // On 64-bit, we might have a valid integer index even if the value
                        // overflowed an array index.
                        match TryParseIntegerIndex_u8(chars, length, i, index) {
                            kSuccess => {
                                let mut hash = Name::CreateHashFieldValue(
                                    GetUsableRapidHash_u8(
                                        chars,
                                        length,
                                        seed.seed(),
                                        seed.secret(),
                                        if !out_one_byte_content.is_null() {
                                            __Cr_optional_15d95::<bool>::__Cr_emplace_0_467_799e1(out_one_byte_content)
                                        } else {
                                            std::ptr::null_mut::<bool>()
                                        },
                                    ),
                                    name_hash_field_type::kIntegerIndex,
                                );
                                if Name::ContainsCachedArrayIndex(hash) {
                                    // The hash accidentally looks like a cached index. Fix that by
                                    // setting a bit that looks like a longer-than-cacheable string
                                    // length.
                                    hash |= ((Name::kMaxCachedArrayIndexLength + 1) << base_kShift_39a91) as u32;
                                }
                                return hash;
                            }
                            kNonIndex | kOverflow => {}
                            _ => {}
                        }
                    }
                    _ => {}
                }
                // If the we failed to compute an index hash, this falls through into the
                // non-index hash case.
            } else if length > String_::kMaxHashCalcLength {
                // We should never go down this path if we might have an index value.
                return Self::GetTrivialHash(length);
            }
        }
        // Non-index hash.
        Name::CreateHashFieldValue(
            GetUsableRapidHash_u8(
                chars,
                length,
                seed.seed(),
                seed.secret(),
                if !out_one_byte_content.is_null() {
                    __Cr_optional_15d95::<bool>::__Cr_emplace_0_467_799e1(out_one_byte_content)
                } else {
                    std::ptr::null_mut::<bool>()
                },
            ),
            name_hash_field_type::kHash,
        )
    }

    #[inline]
    pub unsafe fn HashSequentialString_u8(
        chars_raw: *const u8,
        length: u32,
        seed: HashSeed,
        out_one_byte_content: *mut __Cr_optional_15d95<bool>,
    ) -> u32 {
        let chars = chars_raw;
        if length >= 1 {
            if length <= Name::kMaxIntegerIndexSize as u32 {
                // Possible array or integer index; try to compute the array index hash.
                let mut index: usize = 0;
                let mut i: u32 = 0;
                match TryParseArrayIndex_u8(chars, length, &raw mut i, &raw mut index) {
                    kSuccess => {
                        if !out_one_byte_content.is_null() {
                            *out_one_byte_content = __Cr_optional_15d95::<bool>::__Cr_new_T_389_124fd(true);
                        }
                        return Self::MakeArrayIndexHash_HashSeed(index as u32, length, seed);
                    }
                    kNonIndex => {
                        // A non-index result from TryParseArrayIndex means we don't need to
                        // check for integer indices.
                    }
                    kOverflow => {
                        // On 64-bit, we might have a valid integer index even if the value
                        // overflowed an array index.
                        match TryParseIntegerIndex_u8(chars, length, i, index) {
                            kSuccess => {
                                let mut hash = Name::CreateHashFieldValue(
                                    GetUsableRapidHash_u8(
                                        chars,
                                        length,
                                        seed.seed(),
                                        seed.secret(),
                                        if !out_one_byte_content.is_null() {
                                            __Cr_optional_15d95::<bool>::__Cr_emplace_0_467_799e1(out_one_byte_content)
                                        } else {
                                            std::ptr::null_mut::<bool>()
                                        },
                                    ),
                                    name_hash_field_type::kIntegerIndex,
                                );
                                if Name::ContainsCachedArrayIndex(hash) {
                                    // The hash accidentally looks like a cached index. Fix that by
                                    // setting a bit that looks like a longer-than-cacheable string
                                    // length.
                                    hash |= ((Name::kMaxCachedArrayIndexLength + 1) << base_kShift_39a91) as u32;
                                }
                                return hash;
                            }
                            kNonIndex | kOverflow => {}
                            _ => {}
                        }
                    }
                    _ => {}
                }
                // If the we failed to compute an index hash, this falls through into the
                // non-index hash case.
            } else if length > String_::kMaxHashCalcLength {
                // We should never go down this path if we might have an index value.
                return Self::GetTrivialHash(length);
            }
        }
        // Non-index hash.
        Name::CreateHashFieldValue(
            GetUsableRapidHash_u8(
                chars,
                length,
                seed.seed(),
                seed.secret(),
                if !out_one_byte_content.is_null() {
                    __Cr_optional_15d95::<bool>::__Cr_emplace_0_467_799e1(out_one_byte_content)
                } else {
                    std::ptr::null_mut::<bool>()
                },
            ),
            name_hash_field_type::kHash,
        )
    }

    #[inline]
    pub unsafe fn HashSequentialString_u16(
        chars_raw: *const u16,
        length: u32,
        seed: HashSeed,
        out_one_byte_content: *mut __Cr_optional_15d95<bool>,
    ) -> u32 {
        let chars = chars_raw;
        if length >= 1 {
            if length <= Name::kMaxIntegerIndexSize as u32 {
                // Possible array or integer index; try to compute the array index hash.
                let mut index: usize = 0;
                let mut i: u32 = 0;
                match TryParseArrayIndex_u16(chars, length, &raw mut i, &raw mut index) {
                    kSuccess => {
                        if !out_one_byte_content.is_null() {
                            *out_one_byte_content = __Cr_optional_15d95::<bool>::__Cr_new_T_389_124fd(true);
                        }
                        return Self::MakeArrayIndexHash_HashSeed(index as u32, length, seed);
                    }
                    kNonIndex => {
                        // A non-index result from TryParseArrayIndex means we don't need to
                        // check for integer indices.
                    }
                    kOverflow => {
                        // On 64-bit, we might have a valid integer index even if the value
                        // overflowed an array index.
                        match TryParseIntegerIndex_u16(chars, length, i, index) {
                            kSuccess => {
                                let mut hash = Name::CreateHashFieldValue(
                                    GetUsableRapidHash_u16(
                                        chars,
                                        length,
                                        seed.seed(),
                                        seed.secret(),
                                        if !out_one_byte_content.is_null() {
                                            __Cr_optional_15d95::<bool>::__Cr_emplace_0_467_799e1(out_one_byte_content)
                                        } else {
                                            std::ptr::null_mut::<bool>()
                                        },
                                    ),
                                    name_hash_field_type::kIntegerIndex,
                                );
                                if Name::ContainsCachedArrayIndex(hash) {
                                    // The hash accidentally looks like a cached index. Fix that by
                                    // setting a bit that looks like a longer-than-cacheable string
                                    // length.
                                    hash |= ((Name::kMaxCachedArrayIndexLength + 1) << base_kShift_39a91) as u32;
                                }
                                return hash;
                            }
                            kNonIndex | kOverflow => {}
                            _ => {}
                        }
                    }
                    _ => {}
                }
                // If the we failed to compute an index hash, this falls through into the
                // non-index hash case.
            } else if length > String_::kMaxHashCalcLength {
                // We should never go down this path if we might have an index value.
                return Self::GetTrivialHash(length);
            }
        }
        // Non-index hash.
        Name::CreateHashFieldValue(
            GetUsableRapidHash_u16(
                chars,
                length,
                seed.seed(),
                seed.secret(),
                if !out_one_byte_content.is_null() {
                    __Cr_optional_15d95::<bool>::__Cr_emplace_0_467_799e1(out_one_byte_content)
                } else {
                    std::ptr::null_mut::<bool>()
                },
            ),
            name_hash_field_type::kHash,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConvertTo8BitHashReader {
    pub _empty: u8,
}

impl ConvertTo8BitHashReader {
    pub const kCompressionFactor: u32 = 2;

    pub const kExpansionFactor: u32 = 1;

    #[inline(always)]
    pub unsafe fn Read64(ptr: *const u8) -> usize {
        let p = ptr as *const u16;
        let x: rt::x86::__m128i = rt::x86::_mm_loadu_si128(p as *const rt::x86::__m128i);
        rt::x86::_mm_cvtsi128_si64(rt::x86::_mm_packus_epi16(x, x)) as usize
    }

    #[inline(always)]
    pub unsafe fn Read32(ptr: *const u8) -> usize {
        let p = ptr as *const u16;
        let x: rt::x86::__m128i = rt::x86::_mm_loadu_si64(p as *const rt::c_void);
        rt::x86::_mm_cvtsi128_si64(rt::x86::_mm_packus_epi16(x, x)) as usize
    }

    #[inline(always)]
    pub unsafe fn ReadSmall(ptr: *const u8, k: usize) -> usize {
        let p = ptr as *const u16;
        ((*p.add(0) as usize) << 56) | ((*p.add(k >> 1) as usize) << 32) | *p.add(k.wrapping_sub(1)) as usize
    }
}

pub unsafe fn HashConvertingTo8Bit(chars: *const u16, length: u32, seed: usize, secret: *const usize) -> usize {
    rapidhash_ConvertTo8BitHashReader(chars as *const u8, length as usize, seed, secret)
}

pub unsafe fn IsOnly8BitSIMD(mut chars: *const u16, len: u32) -> bool {
    let tag = rt::room!(Simd<u16, 8>);
    let stride: usize = 8;
    let high_byte_mask = Set_Simd_u16_8_0(tag, 0xFF00);
    let zero = Zero::<u16, 8>(tag);
    let end = chars.offset(len as isize);
    while chars.add(stride) <= end {
        let data = LoadU::<u16, 8>(tag, chars);
        let high_bytes = And::<u16, 8>(data, high_byte_mask);
        let cmp = Eq_Vec128_u16_8(high_bytes, zero);
        if !AllTrue_Simd_u16_8_0(tag, cmp) {
            return false;
        }
        chars = chars.add(stride);
    }
    // Handle remaining characters.
    while chars < end {
        if *chars > 0xFF {
            return false;
        }
        chars = chars.add(1);
    }
    true
}

/// A simple incremental string hasher. Slow but allows for special casing each
/// individual character.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunningStringHasher {
    pub running_hash_: u32,
}

impl RunningStringHasher {
    #[inline]
    pub unsafe fn new(seed: u32) -> Self { Self { running_hash_: seed } }
}

/// Helper class for incrementally calculating string hashes in a form suitable
/// for storing into Name::raw_hash_field.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringHasher {
    pub _empty: u8,
}

impl StringHasher {
    /// No string is allowed to have a hash of zero.  That value is reserved
    /// for internal properties.  If the hash calculation yields zero then we
    /// use 27 instead.
    pub const kZeroHash: i32 = 27;
}
