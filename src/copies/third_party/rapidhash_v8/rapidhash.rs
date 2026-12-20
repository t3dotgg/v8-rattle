//
// rapidhash - Very fast, high quality, platform-independent hashing algorithm.
// Copyright (C) 2024 Nicolas De Carli
//
// Based on 'wyhash', by Wang Yi <godspeed_china@yeah.net>
//
// BSD 2-Clause License (https://www.opensource.org/licenses/bsd-license.php)
//
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//    * Redistributions of source code must retain the above copyright
//      notice, this list of conditions and the following disclaimer.
//    * Redistributions in binary form must reproduce the above
//      copyright notice, this list of conditions and the following disclaimer
//      in the documentation and/or other materials provided with the
//      distribution.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// You can contact the author at:
//   - rapidhash source repository: https://github.com/Nicoshev/rapidhash
//
// From third_party/rapidhash-v8/rapidhash.h

use crate::lib::tuple::{tie_usize_ref_usize_ref_1142, tuple_usize_ref_usize_ref};
use crate::src::strings::string_hasher::ConvertTo8BitHashReader;
use crate::third_party::rapidhash_v8::rapidhash::{PlainHashReader, rapid_mix, rapid_mul128};

/// rapidhash main function.
///
/// @param key     Buffer to be hashed.
/// @param len     Number of input bytes coming from the reader.
/// @param seed    64-bit seed used to alter the hash result predictably.
/// @param secret  Triplet of 64-bit secrets used to alter hash result
///                predictably.
///
/// Returns a 64-bit hash.
///
/// The data flow is separated so that we never mix input data with pointers;
///
/// a, b, seed, secret[0], secret[1], secret[2], see1 and see2 are affected
/// by the input data.
///
/// p is only ever indexed by len, delta (comes from len only), i (comes from
/// len only) or integral constants. len is const, so no data can flow into it.
///
/// No other reads from memory take place. No writes to memory take place.
#[inline(always)]
pub unsafe fn rapidhash_PlainHashReader(mut p: *const u8, len: usize, mut seed: usize, secret: *const usize) -> usize {
    // For brevity.
    let x = PlainHashReader::kCompressionFactor;
    seed ^= rapid_mix(seed ^ *secret.add(0), *secret.add(1)) ^ len;
    let mut a: usize;
    let mut b: usize;
    if len <= 16 {
        if len >= 4 {
            // Read the first and last 32 bits (they may overlap).
            let plast = p.add(len.wrapping_sub(4).wrapping_mul(x as usize));
            a = (PlainHashReader::Read32(p) << 32) | PlainHashReader::Read32(plast);
            // This is equivalent to: delta = (len >= 8) ? 4 : 0;
            let delta = (len & 24).wrapping_shr((len >> 3) as u32).wrapping_mul(x as usize);
            b = (PlainHashReader::Read32(p.add(delta)) << 32)
                | PlainHashReader::Read32(plast.offset((delta as isize).wrapping_neg()));
        } else if len > 0 {
            // 1, 2 or 3 bytes.
            a = PlainHashReader::ReadSmall(p, len);
            b = 0;
        } else {
            b = 0;
            a = 0;
        }
    } else {
        let mut i = len;
        if i > 48 {
            let mut see1 = seed;
            let mut see2 = seed;
            loop {
                seed = rapid_mix(
                    PlainHashReader::Read64(p) ^ *secret.add(0),
                    PlainHashReader::Read64(p.offset(
                        (8 * PlainHashReader::kCompressionFactor / PlainHashReader::kExpansionFactor) as isize,
                    )) ^ seed,
                );
                see1 = rapid_mix(
                    PlainHashReader::Read64(p.offset(
                        (16 * PlainHashReader::kCompressionFactor / PlainHashReader::kExpansionFactor) as isize,
                    )) ^ *secret.add(1),
                    PlainHashReader::Read64(p.offset(
                        (24 * PlainHashReader::kCompressionFactor / PlainHashReader::kExpansionFactor) as isize,
                    )) ^ see1,
                );
                see2 = rapid_mix(
                    PlainHashReader::Read64(p.offset(
                        (32 * PlainHashReader::kCompressionFactor / PlainHashReader::kExpansionFactor) as isize,
                    )) ^ *secret.add(2),
                    PlainHashReader::Read64(p.offset(
                        (40 * PlainHashReader::kCompressionFactor / PlainHashReader::kExpansionFactor) as isize,
                    )) ^ see2,
                );
                p = p.offset((48 * PlainHashReader::kCompressionFactor / PlainHashReader::kExpansionFactor) as isize);
                i = i.wrapping_sub(48);
                if i < 48 {
                    break;
                }
            }
            seed ^= see1 ^ see2;
        }
        if i > 16 {
            seed = rapid_mix(
                PlainHashReader::Read64(p) ^ *secret.add(2),
                PlainHashReader::Read64(
                    p.offset((8 * PlainHashReader::kCompressionFactor / PlainHashReader::kExpansionFactor) as isize),
                ) ^ seed
                    ^ *secret.add(1),
            );
            if i > 32 {
                seed = rapid_mix(
                    PlainHashReader::Read64(p.offset(
                        (16 * PlainHashReader::kCompressionFactor / PlainHashReader::kExpansionFactor) as isize,
                    )) ^ *secret.add(2),
                    PlainHashReader::Read64(p.offset(
                        (24 * PlainHashReader::kCompressionFactor / PlainHashReader::kExpansionFactor) as isize,
                    )) ^ seed,
                );
            }
        }
        // Read the last 2x64 bits. Note that due to the division by y,
        // this must be a signed quantity (or the division would become
        // unsigned, possibly moving the sign bit down into the address).
        // Similarly for x.
        a = PlainHashReader::Read64(p.offset((i as isize).wrapping_sub(16).wrapping_mul(x as i32 as isize)));
        b = PlainHashReader::Read64(p.offset((i as isize).wrapping_sub(8).wrapping_mul(x as i32 as isize)));
    }
    a ^= *secret.add(1);
    b ^= seed;
    tuple_usize_ref_usize_ref::op_assign_pair_usize_usize_ref(
        &mut tie_usize_ref_usize_ref_1142(&raw mut a, &raw mut b),
        &mut rapid_mul128(a, b),
    );
    rapid_mix(a ^ *secret.add(0) ^ len, b ^ *secret.add(1))
}

#[inline(always)]
pub unsafe fn rapidhash_ConvertTo8BitHashReader(
    mut p: *const u8,
    len: usize,
    mut seed: usize,
    secret: *const usize,
) -> usize {
    // For brevity.
    let x = ConvertTo8BitHashReader::kCompressionFactor;
    seed ^= rapid_mix(seed ^ *secret.add(0), *secret.add(1)) ^ len;
    let mut a: usize;
    let mut b: usize;
    if len <= 16 {
        if len >= 4 {
            // Read the first and last 32 bits (they may overlap).
            let plast = p.add(len.wrapping_sub(4).wrapping_mul(x as usize));
            a = (ConvertTo8BitHashReader::Read32(p) << 32) | ConvertTo8BitHashReader::Read32(plast);
            // This is equivalent to: delta = (len >= 8) ? 4 : 0;
            let delta = (len & 24).wrapping_shr((len >> 3) as u32).wrapping_mul(x as usize);
            b = (ConvertTo8BitHashReader::Read32(p.add(delta)) << 32)
                | ConvertTo8BitHashReader::Read32(plast.offset((delta as isize).wrapping_neg()));
        } else if len > 0 {
            // 1, 2 or 3 bytes.
            a = ConvertTo8BitHashReader::ReadSmall(p, len);
            b = 0;
        } else {
            b = 0;
            a = 0;
        }
    } else {
        let mut i = len;
        if i > 48 {
            let mut see1 = seed;
            let mut see2 = seed;
            loop {
                seed = rapid_mix(
                    ConvertTo8BitHashReader::Read64(p) ^ *secret.add(0),
                    ConvertTo8BitHashReader::Read64(p.offset(
                        (8 * ConvertTo8BitHashReader::kCompressionFactor / ConvertTo8BitHashReader::kExpansionFactor)
                            as isize,
                    )) ^ seed,
                );
                see1 = rapid_mix(
                    ConvertTo8BitHashReader::Read64(p.offset(
                        (16 * ConvertTo8BitHashReader::kCompressionFactor / ConvertTo8BitHashReader::kExpansionFactor)
                            as isize,
                    )) ^ *secret.add(1),
                    ConvertTo8BitHashReader::Read64(p.offset(
                        (24 * ConvertTo8BitHashReader::kCompressionFactor / ConvertTo8BitHashReader::kExpansionFactor)
                            as isize,
                    )) ^ see1,
                );
                see2 = rapid_mix(
                    ConvertTo8BitHashReader::Read64(p.offset(
                        (32 * ConvertTo8BitHashReader::kCompressionFactor / ConvertTo8BitHashReader::kExpansionFactor)
                            as isize,
                    )) ^ *secret.add(2),
                    ConvertTo8BitHashReader::Read64(p.offset(
                        (40 * ConvertTo8BitHashReader::kCompressionFactor / ConvertTo8BitHashReader::kExpansionFactor)
                            as isize,
                    )) ^ see2,
                );
                p = p.offset(
                    (48 * ConvertTo8BitHashReader::kCompressionFactor / ConvertTo8BitHashReader::kExpansionFactor)
                        as isize,
                );
                i = i.wrapping_sub(48);
                if i < 48 {
                    break;
                }
            }
            seed ^= see1 ^ see2;
        }
        if i > 16 {
            seed = rapid_mix(
                ConvertTo8BitHashReader::Read64(p) ^ *secret.add(2),
                ConvertTo8BitHashReader::Read64(p.offset(
                    (8 * ConvertTo8BitHashReader::kCompressionFactor / ConvertTo8BitHashReader::kExpansionFactor)
                        as isize,
                )) ^ seed
                    ^ *secret.add(1),
            );
            if i > 32 {
                seed = rapid_mix(
                    ConvertTo8BitHashReader::Read64(p.offset(
                        (16 * ConvertTo8BitHashReader::kCompressionFactor / ConvertTo8BitHashReader::kExpansionFactor)
                            as isize,
                    )) ^ *secret.add(2),
                    ConvertTo8BitHashReader::Read64(p.offset(
                        (24 * ConvertTo8BitHashReader::kCompressionFactor / ConvertTo8BitHashReader::kExpansionFactor)
                            as isize,
                    )) ^ seed,
                );
            }
        }
        // Read the last 2x64 bits. Note that due to the division by y,
        // this must be a signed quantity (or the division would become
        // unsigned, possibly moving the sign bit down into the address).
        // Similarly for x.
        a = ConvertTo8BitHashReader::Read64(p.offset((i as isize).wrapping_sub(16).wrapping_mul(x as i32 as isize)));
        b = ConvertTo8BitHashReader::Read64(p.offset((i as isize).wrapping_sub(8).wrapping_mul(x as i32 as isize)));
    }
    a ^= *secret.add(1);
    b ^= seed;
    tuple_usize_ref_usize_ref::op_assign_pair_usize_usize_ref(
        &mut tie_usize_ref_usize_ref_1142(&raw mut a, &raw mut b),
        &mut rapid_mul128(a, b),
    );
    rapid_mix(a ^ *secret.add(0) ^ len, b ^ *secret.add(1))
}
