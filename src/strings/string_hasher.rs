// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/strings/string-hasher-inl.h, src/strings/string-hasher.cc, src/strings/string-hasher.h

use std::ptr;
use crate::lib::optional::optional;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_2, BIT_FIELD_SHIFT_26, BitField};
use crate::src::common::globals::MAX_SAFE_INTEGER_UINT64;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::name::{HashFieldType, Name};
use crate::src::objects::string::String;
use crate::third_party::highway::src::hwy::ops::x86_128;
use crate::third_party::highway::src::hwy::ops::generic_ops::eq;
use crate::third_party::highway::src::hwy::ops::shared::Simd;
use crate::third_party::highway::src::hwy::ops::x86_128::{all_true, and, load_u, set_u16};
use crate::third_party::rapidhash_v8::rapidhash::{PlainHashReader, Read32, Read64, ReadSmall, rapidhash};

/// A simple incremental string hasher. Slow but allows for special casing each
/// individual character.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunningStringHasher {
    pub running_hash: u32,
}

impl RunningStringHasher {
    #[inline]
    pub unsafe fn new(seed: u32) -> Self { Self { running_hash: seed } }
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
    pub const ZERO_HASH: i32 = 27;
}

pub unsafe fn convert_raw_hash_to_usable_hash_u32(raw_hash: u32) -> u32 {
    // Limit to the supported bits.
    let hash = (raw_hash & BitField::<u32, 2, 30, u32>::MAX) as i32;
    // Ensure that the hash is ZERO_HASH, if the computed value is 0.
    (if hash == 0 { StringHasher::ZERO_HASH } else { hash }) as u32
}

pub unsafe fn convert_raw_hash_to_usable_hash_usize(raw_hash: usize) -> u32 {
    // Limit to the supported bits.
    let hash = (raw_hash & BitField::<u32, 2, 30, u32>::MAX as usize) as i32;
    // Ensure that the hash is ZERO_HASH, if the computed value is 0.
    (if hash == 0 { StringHasher::ZERO_HASH } else { hash }) as u32
}

#[inline(always)]
pub unsafe fn is_only8_bit(chars: *const u16, len: u32) -> bool {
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
    is_only8_bit_simd(chars, len)
}

#[inline(always)]
pub unsafe fn get_rapid_hash(
    chars: *const u8,
    length: u32,
    seed: usize,
    secret: *const usize,
    out_one_byte_content: *mut bool,
) -> usize {
    if !out_one_byte_content.is_null() {
        *out_one_byte_content = true;
    }
    rapidhash::<PlainHashReader, { PlainHashReader::COMPRESSION_FACTOR }, { PlainHashReader::EXPANSION_FACTOR }>(
        chars,
        length as usize,
        seed,
        secret,
    )
}

rt::forward!(*const u8 as GetRapidHash: get_rapid_hash(chars: Self, length: u32, seed: usize, secret: *const usize, out_one_byte_content: *mut bool) -> usize = get_rapid_hash);

#[inline(always)]
pub unsafe fn get_rapid_hash_u16(
    chars: *const u16,
    length: u32,
    seed: usize,
    secret: *const usize,
    out_one_byte_content: *mut bool,
) -> usize {
    // For 2-byte strings we need to preserve the same hash for strings in just
    // the latin-1 range. Reuse the is_only8_bit pass to report whether the
    // content fits in one byte; callers (e.g. internalization) use this to
    // canonicalize without a second scan.
    let one_byte = is_only8_bit(chars, length);
    if !out_one_byte_content.is_null() {
        *out_one_byte_content = one_byte;
    }
    if one_byte {
        return hash_converting_to8_bit(chars, length, seed, secret);
    }
    rapidhash::<PlainHashReader, { PlainHashReader::COMPRESSION_FACTOR }, { PlainHashReader::EXPANSION_FACTOR }>(
        chars as *const u8,
        2u32.wrapping_mul(length) as usize,
        seed,
        secret,
    )
}

rt::forward!(*const u16 as GetRapidHash: get_rapid_hash(chars: Self, length: u32, seed: usize, secret: *const usize, out_one_byte_content: *mut bool) -> usize = get_rapid_hash_u16);

pub trait GetRapidHash: Sized {
    unsafe fn get_rapid_hash(
        chars: Self,
        length: u32,
        seed: usize,
        secret: *const usize,
        out_one_byte_content: *mut bool,
    ) -> usize;
}

#[inline(always)]
pub unsafe fn get_usable_rapid_hash<uchar: Copy>(
    chars: *const uchar,
    length: u32,
    seed: usize,
    secret: *const usize,
    out_one_byte_content: *mut bool,
) -> u32
where
    *const uchar: GetRapidHash,
{
    convert_raw_hash_to_usable_hash_usize(<*const uchar as GetRapidHash>::get_rapid_hash(
        chars,
        length,
        seed,
        secret,
        out_one_byte_content,
    ))
}

impl RunningStringHasher {
    #[inline(always)]
    pub unsafe fn add_character(this: *mut Self, c: u16) {
        (*this).running_hash = (*this).running_hash.wrapping_add(c as u32);
        (*this).running_hash = (*this).running_hash.wrapping_add((*this).running_hash << 10);
        (*this).running_hash ^= (*this).running_hash >> 6;
    }

    #[inline(always)]
    pub unsafe fn finalize(this: *mut Self) -> u32 {
        (*this).running_hash = (*this).running_hash.wrapping_add((*this).running_hash << 3);
        (*this).running_hash ^= (*this).running_hash >> 11;
        (*this).running_hash = (*this).running_hash.wrapping_add((*this).running_hash << 15);
        convert_raw_hash_to_usable_hash_u32((*this).running_hash)
    }
}

impl StringHasher {
    #[inline(always)]
    pub unsafe fn get_trivial_hash(length: u32) -> u32 {
        rt::dcheck!(length > String::MAX_HASH_CALC_LENGTH);
        // The hash of a large string is simply computed from the length.
        // Ensure that the max length is small enough to be encoded without losing
        // information.
        const { assert!(String::MAX_LENGTH <= BitField::<u32, 2, 30, u32>::MAX) };
        let hash = length;
        Name::create_hash_field_value(hash, HashFieldType::Hash)
    }

    /// Raw encode/decode without seeding. Use the public overloads above.
    #[inline(always)]
    pub unsafe fn make_array_index_hash(mut value: u32, length: u32) -> u32 {
        // For array indexes mix the length into the hash as an array index could
        // be zero.
        rt::dcheck!(length <= Name::MAX_ARRAY_INDEX_SIZE as u32);
        // DCHECK(TenToThe(String::MAX_CACHED_ARRAY_INDEX_LENGTH) < (1 << String::ARRAY_INDEX_VALUE_BITS));
        value = value.wrapping_shl(BIT_FIELD_SHIFT_2 as u32);
        value |= length.wrapping_shl(BIT_FIELD_SHIFT_26 as u32);
        rt::dcheck!(Name::is_integer_index(value));
        rt::dcheck!((length <= Name::MAX_CACHED_ARRAY_INDEX_LENGTH as u32) == Name::contains_cached_array_index(value));
        value
    }

    #[inline(always)]
    // DCHECK(String::contains_cached_array_index(raw_hash_field) || String::is_integer_index(raw_hash_field));
    pub unsafe fn decode_array_index_from_hash_field(raw_hash_field: u32) -> u32 {
        BitField::<u32, 2, 24, u32>::decode::<{ BitField::<u32, 2, 24, u32>::MASK_U32 }, { BIT_FIELD_SHIFT_2 }>(
            raw_hash_field,
        )
    }

    /// Calculate the hash value for a string consisting of 1 to
    /// String::MAX_ARRAY_INDEX_SIZE digits with no leading zeros (except "0").
    ///
    /// The entire hash field consists of (from least significant bit to most):
    ///  - HashFieldType::IntegerIndex
    ///  - ARRAY_INDEX_VALUE_BITS::kSize bits containing the hash value
    ///  - The length of the decimal string
    ///
    /// When V8_ENABLE_SEEDED_ARRAY_INDEX_HASH is enabled, the numeric value
    /// is scrambled using secrets derived from the hash seed. When it's disabled
    /// the public overloads ignore the seed, whose retrieval should be optimized
    /// away in common configurations.
    #[inline(always)]
    pub unsafe fn make_array_index_hash_with_seed(value: u32, length: u32, seed: HashSeed) -> u32 {
        Self::make_array_index_hash(value, length)
    }

    /// Decode array index value from raw hash field and reverse seeding, if any.
    #[inline(always)]
    pub unsafe fn decode_array_index_from_hash_field_with_seed(raw_hash_field: u32, seed: HashSeed) -> u32 {
        let value = Self::decode_array_index_from_hash_field(raw_hash_field);
        value
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IndexParseResult {
    Success,
    NonIndex,
    Overflow,
}

#[inline(always)]
pub unsafe fn try_parse_array_index_u8(
    chars: *const u8,
    length: u32,
    i: *mut u32,
    index: *mut usize,
) -> IndexParseResult {
    // DCHECK_GT(length, 0);
    // DCHECK_LE(length, String::MAX_INTEGER_INDEX_SIZE);
    // The leading character can only be a zero for the string "0"; otherwise this
    // isn't a valid index string.
    *index = (*chars.add(0) as i32 - b'0' as i32) as usize;
    *i = 1;
    if *index > 9 {
        return IndexParseResult::NonIndex;
    }
    if *index == 0 {
        if length > 1 {
            return IndexParseResult::NonIndex;
        }
        // DCHECK_EQ(length, 1);
        return IndexParseResult::Success;
    }
    if length > Name::MAX_ARRAY_INDEX_SIZE as u32 {
        return IndexParseResult::Overflow;
    }
    // TODO(leszeks): Use SIMD for this loop.
    while *i < length {
        let c = *chars.offset(*i as isize);
        let val = (c as u32).wrapping_sub(b'0' as u32);
        if val > 9 {
            return IndexParseResult::NonIndex;
        }
        *index = 10usize.wrapping_mul(*index).wrapping_add(val as usize);
        *i = (*i).wrapping_add(1);
    }
    // If we have a large type for index, we'll never overflow it, so we can
    // have a simple comparison for array index overflow.
    if *index > Name::MAX_ARRAY_INDEX as usize {
        return IndexParseResult::Overflow;
    }
    // DCHECK_LT(index, TenToThe(length));
    // DCHECK_GE(index, TenToThe(length - 1));
    IndexParseResult::Success
}

#[inline(always)]
pub unsafe fn try_parse_array_index_u16(
    chars: *const u16,
    length: u32,
    i: *mut u32,
    index: *mut usize,
) -> IndexParseResult {
    // DCHECK_GT(length, 0);
    // DCHECK_LE(length, String::MAX_INTEGER_INDEX_SIZE);
    // The leading character can only be a zero for the string "0"; otherwise this
    // isn't a valid index string.
    *index = (*chars.add(0) as i32 - b'0' as i32) as usize;
    *i = 1;
    if *index > 9 {
        return IndexParseResult::NonIndex;
    }
    if *index == 0 {
        if length > 1 {
            return IndexParseResult::NonIndex;
        }
        // DCHECK_EQ(length, 1);
        return IndexParseResult::Success;
    }
    if length > Name::MAX_ARRAY_INDEX_SIZE as u32 {
        return IndexParseResult::Overflow;
    }
    // TODO(leszeks): Use SIMD for this loop.
    while *i < length {
        let c = *chars.offset(*i as isize);
        let val = (c as u32).wrapping_sub(b'0' as u32);
        if val > 9 {
            return IndexParseResult::NonIndex;
        }
        *index = 10usize.wrapping_mul(*index).wrapping_add(val as usize);
        *i = (*i).wrapping_add(1);
    }
    // If we have a large type for index, we'll never overflow it, so we can
    // have a simple comparison for array index overflow.
    if *index > Name::MAX_ARRAY_INDEX as usize {
        return IndexParseResult::Overflow;
    }
    // DCHECK_LT(index, TenToThe(length));
    // DCHECK_GE(index, TenToThe(length - 1));
    IndexParseResult::Success
}

rt::forward!(*const u8 as TryParseArrayIndex: try_parse_array_index(chars: Self, length: u32, i: *mut u32, index: *mut usize) -> IndexParseResult = try_parse_array_index_u8);
rt::forward!(*const u16 as TryParseArrayIndex: try_parse_array_index(chars: Self, length: u32, i: *mut u32, index: *mut usize) -> IndexParseResult = try_parse_array_index_u16);

// The following function wouldn't do anything on 32-bit platforms, because
// MAX_ARRAY_INDEX_SIZE == MAX_INTEGER_INDEX_SIZE there.

#[inline(always)]
pub unsafe fn try_parse_integer_index_u8(
    chars: *const u8,
    length: u32,
    mut i: u32,
    mut index: usize,
) -> IndexParseResult {
    // DCHECK_GT(length, 0);
    // DCHECK_LE(length, String::MAX_INTEGER_INDEX_SIZE);
    // DCHECK_GT(i, 0);
    // DCHECK_GT(index, 0);
    // DCHECK_LT(index, MAX_SAFE_INTEGER_UINT64);
    while i < length {
        // We should never be anywhere near overflowing, so we can just do
        // one range check at the end.
        // DCHECK_LT(index, MAX_UINT64 / 100);
        let c = *chars.offset(i as isize);
        let val = (c as u32).wrapping_sub(b'0' as u32);
        if val > 9 {
            return IndexParseResult::NonIndex;
        }
        index = 10usize.wrapping_mul(index).wrapping_add(val as usize);
        i += 1;
    }
    if index > MAX_SAFE_INTEGER_UINT64 {
        return IndexParseResult::Overflow;
    }
    IndexParseResult::Success
}

#[inline(always)]
pub unsafe fn try_parse_integer_index_u16(
    chars: *const u16,
    length: u32,
    mut i: u32,
    mut index: usize,
) -> IndexParseResult {
    // DCHECK_GT(length, 0);
    // DCHECK_LE(length, String::MAX_INTEGER_INDEX_SIZE);
    // DCHECK_GT(i, 0);
    // DCHECK_GT(index, 0);
    // DCHECK_LT(index, MAX_SAFE_INTEGER_UINT64);
    while i < length {
        // We should never be anywhere near overflowing, so we can just do
        // one range check at the end.
        // DCHECK_LT(index, MAX_UINT64 / 100);
        let c = *chars.offset(i as isize);
        let val = (c as u32).wrapping_sub(b'0' as u32);
        if val > 9 {
            return IndexParseResult::NonIndex;
        }
        index = 10usize.wrapping_mul(index).wrapping_add(val as usize);
        i += 1;
    }
    if index > MAX_SAFE_INTEGER_UINT64 {
        return IndexParseResult::Overflow;
    }
    IndexParseResult::Success
}

rt::forward!(*const u8 as TryParseIntegerIndex: try_parse_integer_index(chars: Self, length: u32, i: u32, index: usize) -> IndexParseResult = try_parse_integer_index_u8);
rt::forward!(*const u16 as TryParseIntegerIndex: try_parse_integer_index(chars: Self, length: u32, i: u32, index: usize) -> IndexParseResult = try_parse_integer_index_u16);

pub trait TryParseArrayIndex: Sized {
    unsafe fn try_parse_array_index(chars: Self, length: u32, i: *mut u32, index: *mut usize) -> IndexParseResult;
}

pub trait TryParseIntegerIndex: Sized {
    unsafe fn try_parse_integer_index(chars: Self, length: u32, i: u32, index: usize) -> IndexParseResult;
}

impl StringHasher {
    /// If `out_one_byte_content` is non-null, it is set to whether the input
    /// content fits in one byte; remains untouched when no content scan happens
    /// (trivial-hash for length > MAX_HASH_CALC_LENGTH). Used by internalization
    /// to canonicalize 2-byte-with-1-byte-content without a second pass.
    #[inline]
    pub unsafe fn hash_sequential_string_i8(
        chars_raw: *const i8,
        length: u32,
        seed: HashSeed,
        out_one_byte_content: *mut optional<bool>,
    ) -> u32 {
        let chars = chars_raw as *const u8;
        // DCHECK_IMPLIES(length > 0, chars != nullptr);
        if length >= 1 {
            if length <= Name::MAX_INTEGER_INDEX_SIZE as u32 {
                // Possible array or integer index; try to compute the array index hash.
                let mut index: usize = 0;
                let mut i: u32 = 0;
                match try_parse_array_index_u8(chars, length, &raw mut i, &raw mut index) {
                    IndexParseResult::Success => {
                        // DCHECK_LE(index, String::MAX_ARRAY_INDEX);
                        if !out_one_byte_content.is_null() {
                            *out_one_byte_content = optional::from_value(true);
                        }
                        return Self::make_array_index_hash_with_seed(index as u32, length, seed);
                    }
                    IndexParseResult::NonIndex => {
                        // A non-index result from TryParseArrayIndex means we don't need to
                        // check for integer indices.
                    }
                    IndexParseResult::Overflow => {
                        // On 64-bit, we might have a valid integer index even if the value
                        // overflowed an array index.
                        match try_parse_integer_index_u8(chars, length, i, index) {
                            IndexParseResult::Success => {
                                let mut hash = Name::create_hash_field_value(
                                    get_usable_rapid_hash(
                                        chars,
                                        length,
                                        seed.seed(),
                                        seed.secret(),
                                        if !out_one_byte_content.is_null() {
                                            optional::<bool>::emplace_0_bool(out_one_byte_content)
                                        } else {
                                            ptr::null_mut()
                                        },
                                    ),
                                    HashFieldType::IntegerIndex,
                                );
                                if Name::contains_cached_array_index(hash) {
                                    // The hash accidentally looks like a cached index. Fix that by
                                    // setting a bit that looks like a longer-than-cacheable string
                                    // length.
                                    hash |= ((Name::MAX_CACHED_ARRAY_INDEX_LENGTH + 1) << BIT_FIELD_SHIFT_26) as u32;
                                }
                                // DCHECK(!Name::contains_cached_array_index(hash));
                                return hash;
                            }
                            IndexParseResult::NonIndex | IndexParseResult::Overflow => {}
                        }
                    }
                }
                // If the we failed to compute an index hash, this falls through into the
                // non-index hash case.
            } else if length > String::MAX_HASH_CALC_LENGTH {
                // We should never go down this path if we might have an index value.
                return Self::get_trivial_hash(length);
            }
        }
        // Non-index hash.
        Name::create_hash_field_value(
            get_usable_rapid_hash(
                chars,
                length,
                seed.seed(),
                seed.secret(),
                if !out_one_byte_content.is_null() {
                    optional::<bool>::emplace_0_bool(out_one_byte_content)
                } else {
                    ptr::null_mut()
                },
            ),
            HashFieldType::Hash,
        )
    }

    #[inline]
    pub unsafe fn hash_sequential_string<char_t: Copy>(
        chars_raw: *const char_t,
        length: u32,
        seed: HashSeed,
        out_one_byte_content: *mut optional<bool>,
    ) -> u32
    where
        *const char_t: TryParseArrayIndex + TryParseIntegerIndex + GetRapidHash,
    {
        let chars = chars_raw;
        // DCHECK_IMPLIES(length > 0, chars != nullptr);
        if length >= 1 {
            if length <= Name::MAX_INTEGER_INDEX_SIZE as u32 {
                // Possible array or integer index; try to compute the array index hash.
                let mut index: usize = 0;
                let mut i: u32 = 0;
                match <*const char_t as TryParseArrayIndex>::try_parse_array_index(
                    chars,
                    length,
                    &raw mut i,
                    &raw mut index,
                ) {
                    IndexParseResult::Success => {
                        // DCHECK_LE(index, String::MAX_ARRAY_INDEX);
                        if !out_one_byte_content.is_null() {
                            *out_one_byte_content = optional::from_value(true);
                        }
                        return Self::make_array_index_hash_with_seed(index as u32, length, seed);
                    }
                    IndexParseResult::NonIndex => {
                        // A non-index result from TryParseArrayIndex means we don't need to
                        // check for integer indices.
                    }
                    IndexParseResult::Overflow => {
                        // On 64-bit, we might have a valid integer index even if the value
                        // overflowed an array index.
                        match <*const char_t as TryParseIntegerIndex>::try_parse_integer_index(chars, length, i, index)
                        {
                            IndexParseResult::Success => {
                                let mut hash = Name::create_hash_field_value(
                                    get_usable_rapid_hash(
                                        chars,
                                        length,
                                        seed.seed(),
                                        seed.secret(),
                                        if !out_one_byte_content.is_null() {
                                            optional::<bool>::emplace_0_bool(out_one_byte_content)
                                        } else {
                                            ptr::null_mut()
                                        },
                                    ),
                                    HashFieldType::IntegerIndex,
                                );
                                if Name::contains_cached_array_index(hash) {
                                    // The hash accidentally looks like a cached index. Fix that by
                                    // setting a bit that looks like a longer-than-cacheable string
                                    // length.
                                    hash |= ((Name::MAX_CACHED_ARRAY_INDEX_LENGTH + 1) << BIT_FIELD_SHIFT_26) as u32;
                                }
                                // DCHECK(!Name::contains_cached_array_index(hash));
                                return hash;
                            }
                            IndexParseResult::NonIndex | IndexParseResult::Overflow => {}
                        }
                    }
                }
                // If the we failed to compute an index hash, this falls through into the
                // non-index hash case.
            } else if length > String::MAX_HASH_CALC_LENGTH {
                // We should never go down this path if we might have an index value.
                return Self::get_trivial_hash(length);
            }
        }
        // Non-index hash.
        Name::create_hash_field_value(
            get_usable_rapid_hash(
                chars,
                length,
                seed.seed(),
                seed.secret(),
                if !out_one_byte_content.is_null() {
                    optional::<bool>::emplace_0_bool(out_one_byte_content)
                } else {
                    ptr::null_mut()
                },
            ),
            HashFieldType::Hash,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConvertTo8BitHashReader {
    pub _empty: u8,
}

impl ConvertTo8BitHashReader {
    pub const COMPRESSION_FACTOR: u32 = 2;

    pub const EXPANSION_FACTOR: u32 = 1;

    #[inline(always)]
    pub unsafe fn read64(ptr: *const u8) -> usize {
        let p = ptr as *const u16;
        rt::dcheck!(*p.add(0) <= 0xff);
        rt::dcheck!(*p.add(1) <= 0xff);
        rt::dcheck!(*p.add(2) <= 0xff);
        rt::dcheck!(*p.add(3) <= 0xff);
        rt::dcheck!(*p.add(4) <= 0xff);
        rt::dcheck!(*p.add(5) <= 0xff);
        rt::dcheck!(*p.add(6) <= 0xff);
        rt::dcheck!(*p.add(7) <= 0xff);
        let x: rt::x86::__m128i = rt::x86::_mm_loadu_si128(p as *const rt::x86::__m128i);
        rt::x86::_mm_cvtsi128_si64(rt::x86::_mm_packus_epi16(x, x)) as usize
    }

    #[inline(always)]
    pub unsafe fn read32(ptr: *const u8) -> usize {
        let p = ptr as *const u16;
        rt::dcheck!(*p.add(0) <= 0xff);
        rt::dcheck!(*p.add(1) <= 0xff);
        rt::dcheck!(*p.add(2) <= 0xff);
        rt::dcheck!(*p.add(3) <= 0xff);
        let x: rt::x86::__m128i = rt::x86::_mm_loadu_si64(p as *const rt::c_void);
        rt::x86::_mm_cvtsi128_si64(rt::x86::_mm_packus_epi16(x, x)) as usize
    }

    #[inline(always)]
    pub unsafe fn read_small(ptr: *const u8, k: usize) -> usize {
        let p = ptr as *const u16;
        rt::dcheck!(*p.add(0) <= 0xff);
        rt::dcheck!(*p.add(k >> 1) <= 0xff);
        rt::dcheck!(*p.add(k.wrapping_sub(1)) <= 0xff);
        ((*p.add(0) as usize) << 56) | ((*p.add(k >> 1) as usize) << 32) | *p.add(k.wrapping_sub(1)) as usize
    }
}

rt::forward!(ConvertTo8BitHashReader as Read64: read64(ptr: *const u8) -> usize = Self::read64);
rt::forward!(ConvertTo8BitHashReader as Read32: read32(ptr: *const u8) -> usize = Self::read32);
rt::forward!(ConvertTo8BitHashReader as ReadSmall: read_small(ptr: *const u8, k: usize) -> usize = Self::read_small);

pub unsafe fn hash_converting_to8_bit(chars: *const u16, length: u32, seed: usize, secret: *const usize) -> usize {
    rapidhash::<
        ConvertTo8BitHashReader,
        { ConvertTo8BitHashReader::COMPRESSION_FACTOR },
        { ConvertTo8BitHashReader::EXPANSION_FACTOR },
    >(chars as *const u8, length as usize, seed, secret)
}

pub unsafe fn is_only8_bit_simd(mut chars: *const u16, len: u32) -> bool {
    let tag = rt::room!(Simd<u16, 8>);
    let stride: usize = 8;
    let high_byte_mask = set_u16(tag, 0xFF00);
    let zero = x86_128::zero(tag);
    let end = chars.offset(len as isize);
    while chars.add(stride) <= end {
        let data = load_u(tag, chars);
        let high_bytes = and(data, high_byte_mask);
        let cmp = eq(high_bytes, zero);
        if !all_true::<_, _, 255>(tag, cmp) {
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
