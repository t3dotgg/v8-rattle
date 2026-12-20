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

use crate::lib::__bit::rotate::{rotr_u32, rotr_usize};
use crate::lib::__utility::pair::{__Cr_make_pair_T_T_525_9be21, pair};
use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::third_party::abseil_cpp::absl::base::internal::endian::{gbswap_32, gbswap_64};
use crate::lib::third_party::abseil_cpp::absl::base::internal::unaligned_access::{UnalignedLoad32, UnalignedLoad64};

pub unsafe fn Fetch64(p: *const i8) -> usize { UnalignedLoad64(p as *const rt::c_void) }

pub unsafe fn Fetch32(p: *const i8) -> u32 { UnalignedLoad32(p as *const rt::c_void) }

/// Some primes between 2^63 and 2^64 for various uses.
pub const k0: usize = 0xc3a5c85c97cb3127;

pub const k1: usize = 0xb492b66fbe98f273;

pub const k2: usize = 0x9ae16a3b2f90404f;

/// Magic numbers for 32-bit hashing.  Copied from Murmur3.
pub const c1: u32 = 0xcc9e2d51;

pub const c2: u32 = 0x1b873593;

/// A 32-bit to 32-bit integer hash copied from Murmur3.
pub unsafe fn fmix(mut h: u32) -> u32 {
    h ^= h >> 16;
    h = h.wrapping_mul(0x85ebca6b);
    h ^= h >> 13;
    h = h.wrapping_mul(0xc2b2ae35);
    h ^= h >> 16;
    h
}

pub unsafe fn Mur(mut a: u32, mut h: u32) -> u32 {
    // Helper from Murmur3 for combining two 32-bit values.
    a = a.wrapping_mul(c1);
    a = rotr_u32(a, 17);
    a = a.wrapping_mul(c2);
    h ^= a;
    h = rotr_u32(h, 19);
    h.wrapping_mul(5).wrapping_add(0xe6546b64)
}

pub unsafe fn Hash32Len13to24(s: *const i8, len: usize) -> u32 {
    let a = Fetch32(s.sub(4).add(len >> 1));
    let b = Fetch32(s.add(4));
    let c = Fetch32(s.add(len).sub(8));
    let d = Fetch32(s.add(len >> 1));
    let e = Fetch32(s);
    let f = Fetch32(s.add(len).sub(4));
    let h = len as u32;
    fmix(Mur(f, Mur(e, Mur(d, Mur(c, Mur(b, Mur(a, h)))))))
}

pub unsafe fn Hash32Len0to4(s: *const i8, len: usize) -> u32 {
    let mut b: u32 = 0;
    let mut c: u32 = 9;
    for i in 0..len {
        let v = *s.add(i);
        b = b.wrapping_mul(c1).wrapping_add(v as u32);
        c ^= b;
    }
    fmix(Mur(b, Mur(len as u32, c)))
}

pub unsafe fn Hash32Len5to12(s: *const i8, len: usize) -> u32 {
    let mut a = len as u32;
    let mut b = a.wrapping_mul(5);
    let mut c: u32 = 9;
    let d = b;
    a = a.wrapping_add(Fetch32(s));
    b = b.wrapping_add(Fetch32(s.add(len).sub(4)));
    c = c.wrapping_add(Fetch32(s.add((len >> 1) & 4)));
    fmix(Mur(c, Mur(b, Mur(a, d))))
}

/// Hash function for a byte array.  Most useful in 32-bit binaries.
pub unsafe fn CityHash32(mut s: *const i8, len: usize) -> u32 {
    if len <= 24 {
        return if len <= 12 {
            if len <= 4 { Hash32Len0to4(s, len) } else { Hash32Len5to12(s, len) }
        } else {
            Hash32Len13to24(s, len)
        };
    }
    // len > 24
    let mut h = len as u32;
    let mut g = c1.wrapping_mul(h);
    let mut f = g;
    let a0 = rotr_u32(Fetch32(s.add(len).sub(4)).wrapping_mul(c1), 17).wrapping_mul(c2);
    let a1 = rotr_u32(Fetch32(s.add(len).sub(8)).wrapping_mul(c1), 17).wrapping_mul(c2);
    let a2 = rotr_u32(Fetch32(s.add(len).sub(16)).wrapping_mul(c1), 17).wrapping_mul(c2);
    let a3 = rotr_u32(Fetch32(s.add(len).sub(12)).wrapping_mul(c1), 17).wrapping_mul(c2);
    let a4 = rotr_u32(Fetch32(s.add(len).sub(20)).wrapping_mul(c1), 17).wrapping_mul(c2);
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
    let mut iters = len.wrapping_sub(1) / 20;
    loop {
        let b0 = rotr_u32(Fetch32(s).wrapping_mul(c1), 17).wrapping_mul(c2);
        let b1 = Fetch32(s.add(4));
        let b2 = rotr_u32(Fetch32(s.add(8)).wrapping_mul(c1), 17).wrapping_mul(c2);
        let b3 = rotr_u32(Fetch32(s.add(12)).wrapping_mul(c1), 17).wrapping_mul(c2);
        let b4 = Fetch32(s.add(16));
        h ^= b0;
        h = rotr_u32(h, 18);
        h = h.wrapping_mul(5).wrapping_add(0xe6546b64);
        f = f.wrapping_add(b1);
        f = rotr_u32(f, 19);
        f = f.wrapping_mul(c1);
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
        __Cr_swap_T_T_41_4e003::<u32>(&raw mut f, &raw mut h);
        __Cr_swap_T_T_41_4e003::<u32>(&raw mut f, &raw mut g);
        s = s.add(20);
        iters = iters.wrapping_sub(1);
        if iters == 0 {
            break;
        }
    }
    g = rotr_u32(g, 11).wrapping_mul(c1);
    g = rotr_u32(g, 17).wrapping_mul(c1);
    f = rotr_u32(f, 11).wrapping_mul(c1);
    f = rotr_u32(f, 17).wrapping_mul(c1);
    h = rotr_u32(h.wrapping_add(g), 19);
    h = h.wrapping_mul(5).wrapping_add(0xe6546b64);
    h = rotr_u32(h, 17).wrapping_mul(c1);
    h = rotr_u32(h.wrapping_add(f), 19);
    h = h.wrapping_mul(5).wrapping_add(0xe6546b64);
    h = rotr_u32(h, 17).wrapping_mul(c1);
    h
}

pub unsafe fn ShiftMix(val: usize) -> usize { val ^ (val >> 47) }

pub unsafe fn HashLen16_usize(u: usize, v: usize, mul: usize) -> usize {
    // Murmur-inspired hashing.
    let mut a = (u ^ v).wrapping_mul(mul);
    a ^= a >> 47;
    let mut b = (v ^ a).wrapping_mul(mul);
    b ^= b >> 47;
    b = b.wrapping_mul(mul);
    b
}

pub unsafe fn HashLen16(u: usize, v: usize) -> usize {
    let kMul: usize = 0x9ddfea08eb382d69;
    HashLen16_usize(u, v, kMul)
}

pub unsafe fn HashLen0to16(s: *const i8, len: usize) -> usize {
    if len >= 8 {
        let mul = k2.wrapping_add(len.wrapping_mul(2));
        let a = Fetch64(s).wrapping_add(k2);
        let b = Fetch64(s.add(len).sub(8));
        let c = rotr_usize(b, 37).wrapping_mul(mul).wrapping_add(a);
        let d = rotr_usize(a, 25).wrapping_add(b).wrapping_mul(mul);
        return HashLen16_usize(c, d, mul);
    }
    if len >= 4 {
        let mul = k2.wrapping_add(len.wrapping_mul(2));
        let a = Fetch32(s) as usize;
        return HashLen16_usize(len.wrapping_add(a << 3), Fetch32(s.add(len).sub(4)) as usize, mul);
    }
    if len > 0 {
        let a = *s.add(0) as u8;
        let b = *s.add(len >> 1) as u8;
        let c = *s.add(len.wrapping_sub(1)) as u8;
        let y = (a as u32).wrapping_add((b as u32) << 8);
        let z = (len as u32).wrapping_add((c as u32) << 2);
        return ShiftMix((y as usize).wrapping_mul(k2) ^ (z as usize).wrapping_mul(k0)).wrapping_mul(k2);
    }
    k2
}

/// This probably works well for 16-byte strings as well, but it may be overkill
/// in that case.
pub unsafe fn HashLen17to32(s: *const i8, len: usize) -> usize {
    let mul = k2.wrapping_add(len.wrapping_mul(2));
    let a = Fetch64(s).wrapping_mul(k1);
    let b = Fetch64(s.add(8));
    let c = Fetch64(s.add(len).sub(8)).wrapping_mul(mul);
    let d = Fetch64(s.add(len).sub(16)).wrapping_mul(k2);
    HashLen16_usize(
        rotr_usize(a.wrapping_add(b), 43).wrapping_add(rotr_usize(c, 30)).wrapping_add(d),
        a.wrapping_add(rotr_usize(b.wrapping_add(k2), 18)).wrapping_add(c),
        mul,
    )
}

/// Return a 16-byte hash for 48 bytes.  Quick and dirty.
/// Callers do best to use "random-looking" values for a and b.
pub unsafe fn WeakHashLen32WithSeeds_usize(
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
    __Cr_make_pair_T_T_525_9be21::<usize, usize>(a.wrapping_add(z), b.wrapping_add(c))
}

/// Return a 16-byte hash for s[0] ... s[31], a, and b.  Quick and dirty.
pub unsafe fn WeakHashLen32WithSeeds(s: *const i8, a: usize, b: usize) -> pair<usize, usize> {
    WeakHashLen32WithSeeds_usize(Fetch64(s), Fetch64(s.add(8)), Fetch64(s.add(16)), Fetch64(s.add(24)), a, b)
}

/// Return an 8-byte hash for 33 to 64 bytes.
pub unsafe fn HashLen33to64(s: *const i8, len: usize) -> usize {
    let mul = k2.wrapping_add(len.wrapping_mul(2));
    let mut a = Fetch64(s).wrapping_mul(k2);
    let mut b = Fetch64(s.add(8));
    let c = Fetch64(s.add(len).sub(24));
    let d = Fetch64(s.add(len).sub(32));
    let e = Fetch64(s.add(16)).wrapping_mul(k2);
    let f = Fetch64(s.add(24)).wrapping_mul(9);
    let g = Fetch64(s.add(len).sub(8));
    let h = Fetch64(s.add(len).sub(16)).wrapping_mul(mul);
    let u = rotr_usize(a.wrapping_add(g), 43).wrapping_add(rotr_usize(b, 30).wrapping_add(c).wrapping_mul(9));
    let v = (a.wrapping_add(g) ^ d).wrapping_add(f).wrapping_add(1);
    let w = gbswap_64(u.wrapping_add(v).wrapping_mul(mul)).wrapping_add(h);
    let x = rotr_usize(e.wrapping_add(f), 42).wrapping_add(c);
    let y = gbswap_64(v.wrapping_add(w).wrapping_mul(mul)).wrapping_add(g).wrapping_mul(mul);
    let z = e.wrapping_add(f).wrapping_add(c);
    a = gbswap_64(x.wrapping_add(z).wrapping_mul(mul).wrapping_add(y)).wrapping_add(b);
    b = ShiftMix(z.wrapping_add(a).wrapping_mul(mul).wrapping_add(d).wrapping_add(h)).wrapping_mul(mul);
    b.wrapping_add(x)
}

/// Hash function for a byte array.
pub unsafe fn CityHash64(mut s: *const i8, mut len: usize) -> usize {
    if len <= 32 {
        if len <= 16 {
            return HashLen0to16(s, len);
        } else {
            return HashLen17to32(s, len);
        }
    } else if len <= 64 {
        return HashLen33to64(s, len);
    }
    // For strings over 64 bytes we hash the end first, and then as we
    // loop we keep 56 bytes of state: v, w, x, y, and z.
    let mut x = Fetch64(s.add(len).sub(40));
    let mut y = Fetch64(s.add(len).sub(16)).wrapping_add(Fetch64(s.add(len).sub(56)));
    let mut z = HashLen16(Fetch64(s.add(len).sub(48)).wrapping_add(len), Fetch64(s.add(len).sub(24)));
    let mut v = WeakHashLen32WithSeeds(s.add(len).sub(64), len, z);
    let mut w = WeakHashLen32WithSeeds(s.add(len).sub(32), y.wrapping_add(k1), x);
    x = x.wrapping_mul(k1).wrapping_add(Fetch64(s));
    // Decrease len to the nearest multiple of 64, and operate on 64-byte chunks.
    len = len.wrapping_sub(1) & !63;
    loop {
        x = rotr_usize(x.wrapping_add(y).wrapping_add(v.first).wrapping_add(Fetch64(s.add(8))), 37).wrapping_mul(k1);
        y = rotr_usize(y.wrapping_add(v.second).wrapping_add(Fetch64(s.add(48))), 42).wrapping_mul(k1);
        x ^= w.second;
        y = y.wrapping_add(v.first.wrapping_add(Fetch64(s.add(40))));
        z = rotr_usize(z.wrapping_add(w.first), 33).wrapping_mul(k1);
        pair::<usize, usize>::__Cr_op_assign_T_a1b69(
            &raw mut v,
            &mut WeakHashLen32WithSeeds(s, v.second.wrapping_mul(k1), x.wrapping_add(w.first)),
        );
        pair::<usize, usize>::__Cr_op_assign_T_a1b69(
            &raw mut w,
            &mut WeakHashLen32WithSeeds(s.add(32), z.wrapping_add(w.second), y.wrapping_add(Fetch64(s.add(16)))),
        );
        __Cr_swap_T_T_41_4e003::<usize>(&raw mut z, &raw mut x);
        s = s.add(64);
        len = len.wrapping_sub(64);
        if len == 0 {
            break;
        }
    }
    HashLen16(
        HashLen16(v.first, w.first).wrapping_add(ShiftMix(y).wrapping_mul(k1)).wrapping_add(z),
        HashLen16(v.second, w.second).wrapping_add(x),
    )
}

/// Hash function for a byte array.  For convenience, a 64-bit seed is also
/// hashed into the result.
pub unsafe fn CityHash64WithSeed(s: *const i8, len: usize, seed: usize) -> usize {
    CityHash64WithSeeds(s, len, k2, seed)
}

/// Hash function for a byte array.  For convenience, two seeds are also
/// hashed into the result.
pub unsafe fn CityHash64WithSeeds(s: *const i8, len: usize, seed0: usize, seed1: usize) -> usize {
    HashLen16(CityHash64(s, len).wrapping_sub(seed0), seed1)
}
