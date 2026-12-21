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

use crate::lib::utility::pair;
use rt::{Place as _, Ptr, Text as _};

/// Chromium has some local modifications to upstream rapidhash,
/// mostly around the concept of HashReaders (including slightly
/// more comments for ease of understanding). Generally, rapidhash
/// hashes bytes without really caring what these bytes are,
/// but often in Chromium, we want to hash _strings_, and strings
/// can have multiple representations. In particular, the WTF
/// StringImpl class (and by extension, String and AtomicString)
/// can have three different states:
///
///   1. Latin1 (or ASCII) code points, in 8 bits per character (LChar).
///   2. The same code points, in 16 bits per character (UChar).
///   3. Strings actually including non-Latin1 code points, in 16 bits
///      per character (UChar, UTF-16 encoding).
///
/// The problem is that we'd like to hash case #1 and #2 to actually
/// return the same hash. There are several ways we could deal with this:
///
///   a) Just ignore the problem and hash everything as raw bytes;
///      case #2 is fairly rare, and some algorithms (e.g. opportunistic
///      deduplication) could live with some false negatives.
///   b) Expand all strings to UTF-16 before hashing. This was the
///      strategy for the old StringHasher (using SuperFastHash),
///      as it naturally worked in 16-bit increments and it is probably
///      the simplest. However, this both halves the throughput of the
///      hasher and incurs conversion costs.
///   c) Detect #2 and convert those cases to #1 (UTF-16 to Latin1
///      conversion), and apart from that, juts hash bytes.
///
/// b) is used in e.g. CaseFoldingHash, but c) is the one we use the most
/// often. Most strings that we want to hash are 8-bit (e.g. HTML tags), so
/// that makes the common case fast. And for UChar strings, it is fairly fast
/// to make a pre-pass over the string to check for the existence of any
/// non-Latin1 characters. Of course, #1 and #3 can just be hashed as raw
/// bytes, as strings from those groups can never be equal anyway.
///
/// To support these 8-to-16 and 16-to-8 conversions, and also things like
/// lowercasing on the fly, we have modified rapidhash to be templatized
/// on a HashReader, supplying bytes to the hash function. For the default
/// case of just hashing raw bytes, this is simply reading. But for other
/// conversions, the reader is doing slightly more work, such as packing
/// or unpacking. See e.g. ConvertTo8BitHashReader in string_hasher.h.
///
/// Note that this reader could be made constexpr if we needed to evaluate
/// hashes at compile-time.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlainHashReader {
    pub _empty: u8,
}

impl PlainHashReader {
    /// If this is different from 1 (only 1, 2 and 4 are really reasonable
    /// options), it means the reader consumes its input at a faster rate than
    /// would be normally expected. For instance, if it is 2, it means that when
    /// the reader produces 64 bits, it needs to move its input 128 bits
    /// ahead. This is used when e.g. a reader converts from UTF-16 to ASCII,
    /// by removing zeros. The input length must divide the compression factor.
    pub const COMPRESSION_FACTOR: u32 = 1;

    /// This is the opposite of EXPANSION_FACTOR. It does not make sense to have
    /// both COMPRESSION_FACTOR and EXPANSION_FACTOR different from 1.
    /// The output length must divide the expansion factor.
    pub const EXPANSION_FACTOR: u32 = 1;

    /// Read 64 little-endian bits from the input, taking into account
    /// the expansion/compression if relevant. Unaligned reads must be
    /// supported.
    #[inline]
    pub unsafe fn read64(p: Ptr<u8>) -> usize {
        let v: usize = p.cast::<usize>().read_unaligned();
        v
    }

    /// Similarly, read 32 little-endian (unaligned) bits. Note that
    /// this must return uint64_t, _not_ uint32_t, as the hasher assumes
    /// it can freely shift such numbers up and down.
    #[inline]
    pub unsafe fn read32(p: Ptr<u8>) -> usize {
        let v: u32 = p.cast::<u32>().read_unaligned();
        v as usize
    }

    /// Read 1, 2 or 3 bytes from the input, and distribute them somewhat
    /// reasonably across the resulting 64-bit number. Note that this is
    /// done in a branch-free fashion, so that it always reads three bytes
    /// but never reads past the end.
    ///
    /// This is only used in the case where we hash a string of exactly
    /// 1, 2 or 3 bytes; if the hash is e.g. 7 bytes, two overlapping 32-bit
    /// reads will be done instead. Note that if you have COMPRESSION_FACTOR == 2,
    /// this means that this will only ever be called with k = 2.
    #[inline]
    pub unsafe fn read_small(p: Ptr<u8>, k: usize) -> usize {
        ((*p.add(0) as usize) << 56) | ((*p.add(k >> 1) as usize) << 32) | *p.add(k.wrapping_sub(1)) as usize
    }
}

rt::forward!(PlainHashReader as Read64: read64(p: Ptr<u8>) -> usize = Self::read64);
rt::forward!(PlainHashReader as Read32: read32(p: Ptr<u8>) -> usize = Self::read32);
rt::forward!(PlainHashReader as ReadSmall: read_small(p: Ptr<u8>, k: usize) -> usize = Self::read_small);

// Likely and unlikely macros.

/// 64*64 -> 128bit multiply function.
///
/// @param A  Address of 64-bit number.
/// @param B  Address of 64-bit number.
///
/// Calculates 128-bit C = *A * *B.
#[inline]
pub unsafe fn rapid_mul128(a: usize, b: usize) -> pair<usize, usize> {
    let mut r = a as u128;
    r = r.wrapping_mul(b as u128);
    pair::with_u1(r as usize, (r >> 64) as usize)
}

/// Multiply and xor mix function.
///
/// @param A  64-bit number.
/// @param B  64-bit number.
///
/// Calculates 128-bit C = A * B.
/// Returns 64-bit xor between high and low 64 bits of C.
#[inline]
pub unsafe fn rapid_mix(mut a: usize, mut b: usize) -> usize {
    pair { first: a, second: b } = rapid_mul128(a, b);
    a ^ b
}

pub trait Read64: Sized {
    unsafe fn read64(p: Ptr<u8>) -> usize;
}

pub trait Read32: Sized {
    unsafe fn read32(p: Ptr<u8>) -> usize;
}

pub trait ReadSmall: Sized {
    unsafe fn read_small(p: Ptr<u8>, k: usize) -> usize;
}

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
pub unsafe fn rapidhash<Reader: Copy, const N: u32, const M: u32>(
    mut p: Ptr<u8>,
    len: usize,
    mut seed: usize,
    secret: Ptr<usize>,
) -> usize
where
    Reader: Read32 + ReadSmall + Read64,
{
    // For brevity.
    let x = N;
    // DCHECK_EQ(len % y, 0u);
    seed ^= rapid_mix(seed ^ *secret.add(0), *secret.add(1)) ^ len;
    let mut a: usize;
    let mut b: usize;
    if len <= 16 {
        if len >= 4 {
            // Read the first and last 32 bits (they may overlap).
            let plast = p.add((len - 4) * x as usize);
            a = (<Reader as Read32>::read32(p) << 32) | <Reader as Read32>::read32(plast);
            // This is equivalent to: delta = (len >= 8) ? 4 : 0;
            let delta = ((len & 24) >> (len >> 3)) * x as usize;
            b = (<Reader as Read32>::read32(p.add(delta)) << 32)
                | <Reader as Read32>::read32(plast.offset((delta as isize).wrapping_neg()));
        } else if len > 0 {
            // 1, 2 or 3 bytes.
            a = <Reader as ReadSmall>::read_small(p, len);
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
                    <Reader as Read64>::read64(p) ^ *secret.add(0),
                    <Reader as Read64>::read64(p.offset((8 * N / M) as isize)) ^ seed,
                );
                see1 = rapid_mix(
                    <Reader as Read64>::read64(p.offset((16 * N / M) as isize)) ^ *secret.add(1),
                    <Reader as Read64>::read64(p.offset((24 * N / M) as isize)) ^ see1,
                );
                see2 = rapid_mix(
                    <Reader as Read64>::read64(p.offset((32 * N / M) as isize)) ^ *secret.add(2),
                    <Reader as Read64>::read64(p.offset((40 * N / M) as isize)) ^ see2,
                );
                p = p.offset((48 * N / M) as isize);
                i = i.wrapping_sub(48);
                if !(i >= 48) {
                    break;
                }
            }
            seed ^= see1 ^ see2;
        }
        if i > 16 {
            seed = rapid_mix(
                <Reader as Read64>::read64(p) ^ *secret.add(2),
                <Reader as Read64>::read64(p.offset((8 * N / M) as isize)) ^ seed ^ *secret.add(1),
            );
            if i > 32 {
                seed = rapid_mix(
                    <Reader as Read64>::read64(p.offset((16 * N / M) as isize)) ^ *secret.add(2),
                    <Reader as Read64>::read64(p.offset((24 * N / M) as isize)) ^ seed,
                );
            }
        }
        // Read the last 2x64 bits. Note that due to the division by y,
        // this must be a signed quantity (or the division would become
        // unsigned, possibly moving the sign bit down into the address).
        // Similarly for x.
        a = <Reader as Read64>::read64(p.offset((i as isize).wrapping_sub(16).wrapping_mul(x as i32 as isize)));
        b = <Reader as Read64>::read64(p.offset((i as isize).wrapping_sub(8).wrapping_mul(x as i32 as isize)));
    }
    a ^= *secret.add(1);
    b ^= seed;
    pair { first: a, second: b } = rapid_mul128(a, b);
    rapid_mix(a ^ *secret.add(0) ^ len, b ^ *secret.add(1))
}
