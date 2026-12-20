// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/hashing.h

use crate::src::base::macros::{bit_cast_u32_i32, bit_cast_usize_f64, bit_cast_usize_isize};
use crate::third_party::rapidhash_v8::rapidhash::rapid_mix;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::base::macros::{bit_cast_u16_i16, bit_cast_u64_i64};
#[cfg(feature = "v8")]
use crate::src::copies::base::hashing::hash_u32;
#[cfg(feature = "v8")]
use crate::src::copies::base::macros::{bit_cast_u32_f32, bit_cast_u8_i8};

#[inline(always)]
pub unsafe fn hash_combine(mut seed: usize, mut hash: usize) -> usize {
    let m: usize = 0xC6A4A7935BD1E995;
    let r: u32 = 47;
    hash = hash.wrapping_mul(m);
    hash ^= hash.wrapping_shr(r);
    hash = hash.wrapping_mul(m);
    seed ^= hash;
    seed = seed.wrapping_mul(m);
    seed
}

pub const kCollidingHash: i32 = 1234;

// base::Hasher makes it easier to combine multiple fields into one hash and
// avoids the ambiguity of the different {hash_combine} methods.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Hasher {
    pub hash_: usize,
}

impl Hasher {
    #[inline]
    pub unsafe fn new() -> Self { Self { hash_: 0 } }

    #[inline]
    pub unsafe fn new_usize(seed: usize) -> Self { Self { hash_: seed } }

    // Retrieve the current hash.
    #[inline]
    pub unsafe fn hash(self) -> usize { self.hash_ }

    // Combine an existing hash value into this hasher's hash.
    #[inline]
    pub unsafe fn AddHash(this: *mut Self, other_hash: usize) -> *mut Self {
        (*this).hash_ = hash_combine((*this).hash_, other_hash);
        this
    }

    // Hash a value {t} and combine its hash into this hasher's hash.
    #[inline]
    pub unsafe fn Add_usize(this: *mut Self, t: usize) -> *mut Self {
        Self::AddHash(this, hash_usize { _empty: 0 }.call(t))
    }
}

// rapidhash "mum" mixer secrets. Shared with the CSA / Turboshaft
// integer-hash emitters in builtins-collections-gen.cc and
// machine-lowering-reducer-inl.h; all implementations must agree
// bit-for-bit per-target so Map/Set and Dictionary lookups stay consistent
// between C++ and generated code. Aliased from the vendored rapidhash
// default secret so there is a single source of truth.
pub const kRapidhashSecret1: usize = 3257665815644502181;

pub const kRapidhashSecret2: usize = 10067880064238660809;

#[inline(always)]
pub unsafe fn hash64(key: usize) -> usize { rapid_mix(key ^ kRapidhashSecret1, key ^ kRapidhashSecret2) }

#[inline(always)]
pub unsafe fn hash32(key: u32) -> u32 { hash64(key as usize) as u32 }

#[inline(always)]
pub unsafe fn hash_value_bool(v: bool) -> usize { v as usize }

#[inline(always)]
pub unsafe fn hash_value_u8(v: u8) -> usize { v as usize }

#[inline(always)]
pub unsafe fn hash_value_u16(v: u16) -> usize { v as usize }

#[inline(always)]
pub unsafe fn hash_value_u32(v: u32) -> usize { hash32(v) as usize }

#[inline(always)]
pub unsafe fn hash_value_usize(v: usize) -> usize { hash64(v) }

#[inline(always)]
pub unsafe fn hash_value_u64(v: u64) -> usize { hash64(v as usize) }

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn hash_value(v: i8) -> usize { hash_value_u8(bit_cast_u8_i8(&raw const v)) }

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn hash_value_i16(v: i16) -> usize { hash_value_u16(bit_cast_u16_i16(&raw const v)) }

#[inline(always)]
pub unsafe fn hash_value_i32(v: i32) -> usize { hash_value_u32(bit_cast_u32_i32(&raw const v)) }

#[inline(always)]
pub unsafe fn hash_value_isize(v: isize) -> usize { hash_value_usize(bit_cast_usize_isize(&raw const v)) }

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn hash_value_i64(v: i64) -> usize { hash_value_u64(bit_cast_u64_i64(&raw const v)) }

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn hash_value_f32(v: f32) -> usize {
    // 0 and -0 both hash to zero.
    if v != 0.0 { hash_value_u32(bit_cast_u32_f32(&raw const v)) } else { 0 }
}

#[inline(always)]
pub unsafe fn hash_value_f64(v: f64) -> usize {
    // 0 and -0 both hash to zero.
    if v != 0.0 { hash_value_usize(bit_cast_usize_f64(&raw const v)) } else { 0 }
}

// Define base::hash to call the hash_value function.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_usize {
    pub _empty: u8,
}

impl hash_usize {
    #[inline(always)]
    pub unsafe fn call(self, v: usize) -> usize { hash_value_usize(v) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bit_equal_to_i8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bit_hash_i8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bit_equal_to_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bit_hash_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bit_equal_to_i16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bit_hash_i16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bit_equal_to_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bit_hash_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bit_equal_to_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bit_hash_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bit_equal_to_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bit_hash_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bit_equal_to_isize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bit_hash_isize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bit_equal_to_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bit_hash_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bit_equal_to_i64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bit_hash_i64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bit_equal_to_u64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bit_hash_u64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bit_equal_to_f32 {
    pub _empty: u8,
}

impl bit_equal_to_f32 {
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn call(self, lhs: f32, rhs: f32) -> bool {
        bit_cast_u32_f32(&raw const lhs) == bit_cast_u32_f32(&raw const rhs)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bit_hash_f32 {
    pub _empty: u8,
}

impl bit_hash_f32 {
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn call(self, v: f32) -> usize {
        let h = rt::room!(hash_u32);
        h.call(bit_cast_u32_f32(&raw const v))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bit_equal_to_f64 {
    pub _empty: u8,
}

impl bit_equal_to_f64 {
    #[inline(always)]
    pub unsafe fn call(self, lhs: f64, rhs: f64) -> bool {
        bit_cast_usize_f64(&raw const lhs) == bit_cast_usize_f64(&raw const rhs)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bit_hash_f64 {
    pub _empty: u8,
}

impl bit_hash_f64 {
    #[inline(always)]
    pub unsafe fn call(self, v: f64) -> usize {
        let h = rt::room!(hash_usize);
        h.call(bit_cast_usize_f64(&raw const v))
    }
}
