// Copyright 2018 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// This file provides CityHash64() and related functions.
//
// It's probably possible to create even faster hash functions by
// writing a program that systematically explores some of the space of
// possible hash functions, by using SIMD instructions, or by
// compromising on hash quality.
//
// From third_party/abseil-cpp/absl/hash/internal/city.cc

use crate::lib::absl::base::internal::endian::{gbswap_32, gbswap_64};
use crate::lib::absl::base::internal::unaligned_access::{unaligned_load32, unaligned_load64};
use crate::lib::bit::{rotr_u32, rotr_usize};
use crate::lib::utility::{make_pair, pair, swap_ref};

pub unsafe fn fetch64(p: *const i8) -> usize { unaligned_load64(p as *const rt::c_void) }

pub unsafe fn fetch32(p: *const i8) -> u32 { unaligned_load32(p as *const rt::c_void) }

/// Some primes between 2^63 and 2^64 for various uses.
pub const _0: usize = 0xc3a5c85c97cb3127;

pub const _1: usize = 0xb492b66fbe98f273;

pub const _2: usize = 0x9ae16a3b2f90404f;

/// Magic numbers for 32-bit hashing.  Copied from Murmur3.
pub const C1: u32 = 0xcc9e2d51;

pub const C2: u32 = 0x1b873593;

/// A 32-bit to 32-bit integer hash copied from Murmur3.
pub unsafe fn fmix(mut h: u32) -> u32 {
    h ^= h >> 16;
    h = h.wrapping_mul(0x85ebca6b);
    h ^= h >> 13;
    h = h.wrapping_mul(0xc2b2ae35);
    h ^= h >> 16;
    h
}

pub unsafe fn mur(mut a: u32, mut h: u32) -> u32 {
    // Helper from Murmur3 for combining two 32-bit values.
    a = a.wrapping_mul(C1);
    a = rotr_u32(a, 17);
    a = a.wrapping_mul(C2);
    h ^= a;
    h = rotr_u32(h, 19);
    h.wrapping_mul(5).wrapping_add(0xe6546b64)
}

pub unsafe fn hash32_len13to24(s: *const i8, len: usize) -> u32 {
    let a = fetch32(s.sub(4).add(len >> 1));
    let b = fetch32(s.add(4));
    let c = fetch32(s.add(len).sub(8));
    let d = fetch32(s.add(len >> 1));
    let e = fetch32(s);
    let f = fetch32(s.add(len).sub(4));
    let h = len as u32;
    fmix(mur(f, mur(e, mur(d, mur(c, mur(b, mur(a, h)))))))
}

pub unsafe fn hash32_len0to4(s: *const i8, len: usize) -> u32 {
    let mut b: u32 = 0;
    let mut c: u32 = 9;
    for i in 0..len {
        let v = *s.add(i);
        b = b.wrapping_mul(C1).wrapping_add(v as u32);
        c ^= b;
    }
    fmix(mur(b, mur(len as u32, c)))
}

pub unsafe fn hash32_len5to12(s: *const i8, len: usize) -> u32 {
    let mut a = len as u32;
    let mut b = a.wrapping_mul(5);
    let mut c: u32 = 9;
    let d = b;
    a = a.wrapping_add(fetch32(s));
    b = b.wrapping_add(fetch32(s.add(len).sub(4)));
    c = c.wrapping_add(fetch32(s.add((len >> 1) & 4)));
    fmix(mur(c, mur(b, mur(a, d))))
}

/// Hash function for a byte array.  Most useful in 32-bit binaries.
pub unsafe fn city_hash32(mut s: *const i8, len: usize) -> u32 {
    if len <= 24 {
        return if len <= 12 {
            if len <= 4 { hash32_len0to4(s, len) } else { hash32_len5to12(s, len) }
        } else {
            hash32_len13to24(s, len)
        };
    }
    // len > 24
    let mut h = len as u32;
    let mut g = C1.wrapping_mul(h);
    let mut f = g;
    let a0 = rotr_u32(fetch32(s.add(len).sub(4)).wrapping_mul(C1), 17).wrapping_mul(C2);
    let a1 = rotr_u32(fetch32(s.add(len).sub(8)).wrapping_mul(C1), 17).wrapping_mul(C2);
    let a2 = rotr_u32(fetch32(s.add(len).sub(16)).wrapping_mul(C1), 17).wrapping_mul(C2);
    let a3 = rotr_u32(fetch32(s.add(len).sub(12)).wrapping_mul(C1), 17).wrapping_mul(C2);
    let a4 = rotr_u32(fetch32(s.add(len).sub(20)).wrapping_mul(C1), 17).wrapping_mul(C2);
    h ^= a0;
    h = rotr_u32(h, 19);
    h = h.wrapping_mul(5).wrapping_add(0xe6546b64);
    h ^= a2;
    h = rotr_u32(h, 19);
    h = h.wrapping_mul(5).wrapping_add(0xe6546b64);
    g ^= a1;
    g = rotr_u32(g, 19);
    g = g.wrapping_mul(5).wrapping_add(0xe6546b64);
    g ^= a3;
    g = rotr_u32(g, 19);
    g = g.wrapping_mul(5).wrapping_add(0xe6546b64);
    f = f.wrapping_add(a4);
    f = rotr_u32(f, 19);
    f = f.wrapping_mul(5).wrapping_add(0xe6546b64);
    let mut iters = (len - 1) / 20;
    loop {
        let b0 = rotr_u32(fetch32(s).wrapping_mul(C1), 17).wrapping_mul(C2);
        let b1 = fetch32(s.add(4));
        let b2 = rotr_u32(fetch32(s.add(8)).wrapping_mul(C1), 17).wrapping_mul(C2);
        let b3 = rotr_u32(fetch32(s.add(12)).wrapping_mul(C1), 17).wrapping_mul(C2);
        let b4 = fetch32(s.add(16));
        h ^= b0;
        h = rotr_u32(h, 18);
        h = h.wrapping_mul(5).wrapping_add(0xe6546b64);
        f = f.wrapping_add(b1);
        f = rotr_u32(f, 19);
        f = f.wrapping_mul(C1);
        g = g.wrapping_add(b2);
        g = rotr_u32(g, 18);
        g = g.wrapping_mul(5).wrapping_add(0xe6546b64);
        h ^= b3.wrapping_add(b1);
        h = rotr_u32(h, 19);
        h = h.wrapping_mul(5).wrapping_add(0xe6546b64);
        g ^= b4;
        g = gbswap_32(g).wrapping_mul(5);
        h = h.wrapping_add(b4.wrapping_mul(5));
        h = gbswap_32(h);
        f = f.wrapping_add(b0);
        swap_ref::<u32>(&raw mut f, &raw mut h);
        swap_ref::<u32>(&raw mut f, &raw mut g);
        s = s.add(20);
        iters = iters.wrapping_sub(1);
        if iters == 0 {
            break;
        }
    }
    g = rotr_u32(g, 11).wrapping_mul(C1);
    g = rotr_u32(g, 17).wrapping_mul(C1);
    f = rotr_u32(f, 11).wrapping_mul(C1);
    f = rotr_u32(f, 17).wrapping_mul(C1);
    h = rotr_u32(h.wrapping_add(g), 19);
    h = h.wrapping_mul(5).wrapping_add(0xe6546b64);
    h = rotr_u32(h, 17).wrapping_mul(C1);
    h = rotr_u32(h.wrapping_add(f), 19);
    h = h.wrapping_mul(5).wrapping_add(0xe6546b64);
    h = rotr_u32(h, 17).wrapping_mul(C1);
    h
}

pub unsafe fn shift_mix(val: usize) -> usize { val ^ (val >> 47) }

pub unsafe fn hash_len16_with_mul(u: usize, v: usize, mul: usize) -> usize {
    // Murmur-inspired hashing.
    let mut a = (u ^ v).wrapping_mul(mul);
    a ^= a >> 47;
    let mut b = (v ^ a).wrapping_mul(mul);
    b ^= b >> 47;
    b = b.wrapping_mul(mul);
    b
}

pub unsafe fn hash_len16(u: usize, v: usize) -> usize {
    let mul: usize = 0x9ddfea08eb382d69;
    hash_len16_with_mul(u, v, mul)
}

pub unsafe fn hash_len0to16(s: *const i8, len: usize) -> usize {
    if len >= 8 {
        let mul = _2.wrapping_add(len.wrapping_mul(2));
        let a = fetch64(s).wrapping_add(_2);
        let b = fetch64(s.add(len).sub(8));
        let c = rotr_usize(b, 37).wrapping_mul(mul).wrapping_add(a);
        let d = rotr_usize(a, 25).wrapping_add(b).wrapping_mul(mul);
        return hash_len16_with_mul(c, d, mul);
    }
    if len >= 4 {
        let mul = _2 + len * 2;
        let a = fetch32(s) as usize;
        return hash_len16_with_mul(len + (a << 3), fetch32(s.add(len).sub(4)) as usize, mul);
    }
    if len > 0 {
        let a = *s.add(0) as u8;
        let b = *s.add(len >> 1) as u8;
        let c = *s.add(len - 1) as u8;
        let y = a as u32 + ((b as u32) << 8);
        let z = len as u32 + ((c as u32) << 2);
        return shift_mix((y as usize).wrapping_mul(_2) ^ (z as usize).wrapping_mul(_0)).wrapping_mul(_2);
    }
    _2
}

/// This probably works well for 16-byte strings as well, but it may be overkill
/// in that case.
pub unsafe fn hash_len17to32(s: *const i8, len: usize) -> usize {
    let mul = _2.wrapping_add(len.wrapping_mul(2));
    let a = fetch64(s).wrapping_mul(_1);
    let b = fetch64(s.add(8));
    let c = fetch64(s.add(len).sub(8)).wrapping_mul(mul);
    let d = fetch64(s.add(len).sub(16)).wrapping_mul(_2);
    hash_len16_with_mul(
        rotr_usize(a.wrapping_add(b), 43).wrapping_add(rotr_usize(c, 30)).wrapping_add(d),
        a.wrapping_add(rotr_usize(b.wrapping_add(_2), 18)).wrapping_add(c),
        mul,
    )
}

/// Return a 16-byte hash for 48 bytes.  Quick and dirty.
/// Callers do best to use "random-looking" values for a and b.
pub unsafe fn weak_hash_len32_with_seeds_usize(
    w: usize,
    x: usize,
    y: usize,
    z: usize,
    mut a: usize,
    mut b: usize,
) -> pair<usize, usize> {
    a = a.wrapping_add(w);
    b = rotr_usize(b.wrapping_add(a).wrapping_add(z), 21);
    let c = a;
    a = a.wrapping_add(x);
    a = a.wrapping_add(y);
    b = b.wrapping_add(rotr_usize(a, 44));
    make_pair::<usize, usize>(a.wrapping_add(z), b.wrapping_add(c))
}

/// Return a 16-byte hash for s[0] ... s[31], a, and b.  Quick and dirty.
pub unsafe fn weak_hash_len32_with_seeds(s: *const i8, a: usize, b: usize) -> pair<usize, usize> {
    weak_hash_len32_with_seeds_usize(fetch64(s), fetch64(s.add(8)), fetch64(s.add(16)), fetch64(s.add(24)), a, b)
}

/// Return an 8-byte hash for 33 to 64 bytes.
pub unsafe fn hash_len33to64(s: *const i8, len: usize) -> usize {
    let mul = _2.wrapping_add(len.wrapping_mul(2));
    let mut a = fetch64(s).wrapping_mul(_2);
    let mut b = fetch64(s.add(8));
    let c = fetch64(s.add(len).sub(24));
    let d = fetch64(s.add(len).sub(32));
    let e = fetch64(s.add(16)).wrapping_mul(_2);
    let f = fetch64(s.add(24)).wrapping_mul(9);
    let g = fetch64(s.add(len).sub(8));
    let h = fetch64(s.add(len).sub(16)).wrapping_mul(mul);
    let u = rotr_usize(a.wrapping_add(g), 43).wrapping_add(rotr_usize(b, 30).wrapping_add(c).wrapping_mul(9));
    let v = (a.wrapping_add(g) ^ d).wrapping_add(f).wrapping_add(1);
    let w = gbswap_64(u.wrapping_add(v).wrapping_mul(mul)).wrapping_add(h);
    let x = rotr_usize(e.wrapping_add(f), 42).wrapping_add(c);
    let y = gbswap_64(v.wrapping_add(w).wrapping_mul(mul)).wrapping_add(g).wrapping_mul(mul);
    let z = e.wrapping_add(f).wrapping_add(c);
    a = gbswap_64(x.wrapping_add(z).wrapping_mul(mul).wrapping_add(y)).wrapping_add(b);
    b = shift_mix(z.wrapping_add(a).wrapping_mul(mul).wrapping_add(d).wrapping_add(h)).wrapping_mul(mul);
    b.wrapping_add(x)
}

/// Hash function for a byte array.
pub unsafe fn city_hash64(mut s: *const i8, mut len: usize) -> usize {
    if len <= 32 {
        if len <= 16 {
            return hash_len0to16(s, len);
        } else {
            return hash_len17to32(s, len);
        }
    } else if len <= 64 {
        return hash_len33to64(s, len);
    }
    // For strings over 64 bytes we hash the end first, and then as we
    // loop we keep 56 bytes of state: v, w, x, y, and z.
    let mut x = fetch64(s.add(len).sub(40));
    let mut y = fetch64(s.add(len).sub(16)).wrapping_add(fetch64(s.add(len).sub(56)));
    let mut z = hash_len16(fetch64(s.add(len).sub(48)).wrapping_add(len), fetch64(s.add(len).sub(24)));
    let mut v = weak_hash_len32_with_seeds(s.add(len).sub(64), len, z);
    let mut w = weak_hash_len32_with_seeds(s.add(len).sub(32), y.wrapping_add(_1), x);
    x = x.wrapping_mul(_1).wrapping_add(fetch64(s));
    // Decrease len to the nearest multiple of 64, and operate on 64-byte chunks.
    len = len.wrapping_sub(1) & !63;
    loop {
        x = rotr_usize(x.wrapping_add(y).wrapping_add(v.first).wrapping_add(fetch64(s.add(8))), 37).wrapping_mul(_1);
        y = rotr_usize(y.wrapping_add(v.second).wrapping_add(fetch64(s.add(48))), 42).wrapping_mul(_1);
        x ^= w.second;
        y = y.wrapping_add(v.first.wrapping_add(fetch64(s.add(40))));
        z = rotr_usize(z.wrapping_add(w.first), 33).wrapping_mul(_1);
        pair::<usize, usize>::assign_move(
            &raw mut v,
            &mut weak_hash_len32_with_seeds(s, v.second.wrapping_mul(_1), x.wrapping_add(w.first)),
        );
        pair::<usize, usize>::assign_move(
            &raw mut w,
            &mut weak_hash_len32_with_seeds(s.add(32), z.wrapping_add(w.second), y.wrapping_add(fetch64(s.add(16)))),
        );
        swap_ref::<usize>(&raw mut z, &raw mut x);
        s = s.add(64);
        len = len.wrapping_sub(64);
        if len == 0 {
            break;
        }
    }
    hash_len16(
        hash_len16(v.first, w.first).wrapping_add(shift_mix(y).wrapping_mul(_1)).wrapping_add(z),
        hash_len16(v.second, w.second).wrapping_add(x),
    )
}

/// Hash function for a byte array.  For convenience, a 64-bit seed is also
/// hashed into the result.
pub unsafe fn city_hash64_with_seed(s: *const i8, len: usize, seed: usize) -> usize {
    city_hash64_with_seeds(s, len, _2, seed)
}

/// Hash function for a byte array.  For convenience, two seeds are also
/// hashed into the result.
pub unsafe fn city_hash64_with_seeds(s: *const i8, len: usize, seed0: usize, seed1: usize) -> usize {
    hash_len16(city_hash64(s, len).wrapping_sub(seed0), seed1)
}
