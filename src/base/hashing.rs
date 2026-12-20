// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/hashing.h

use crate::include::v8_internal::TagRange;
use crate::lib::__utility::pair::pair;
use crate::lib::span::{__Cr_span_a3ba1, __Cr_span_af3c9};
use crate::opaque::{LazyDeoptOnThrowTag, SharedFlagTag};
use crate::src::base::flags::Flags;
use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::third_party::rapidhash_v8::rapidhash::rapid_mix;
#[cfg(feature = "torque_base")]
use crate::src::torque::earley_parser::Symbol;
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::hashing_unittest::Foo;
#[cfg(feature = "v8")]
use crate::src::base::strong_alias::StrongAlias;
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::ObjectRef;
#[cfg(feature = "v8")]
use crate::src::compiler::node::Node;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{V, WordWithBits};

/// Combine two hash values together. This code was taken from MurmurHash.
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

/// base::Hasher makes it easier to combine multiple fields into one hash and
/// avoids the ambiguity of the different {hash_combine} methods.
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

    /// Retrieve the current hash.
    #[inline]
    pub unsafe fn hash(self) -> usize { self.hash_ }

    /// Combine an existing hash value into this hasher's hash.
    #[inline]
    pub unsafe fn AddHash(this: *mut Self, other_hash: usize) -> *mut Self {
        (*this).hash_ = hash_combine((*this).hash_, other_hash);
        this
    }

    /// Hash a value {t} and combine its hash into this hasher's hash.
    #[inline]
    pub unsafe fn base_Add_T_128_02531<T: Copy>(this: *mut Self, t: *const T) -> *mut Self {
        Self::AddHash(this, hash::<*const T> { _empty: 0, _of: std::marker::PhantomData }.base_call_T_const_3fd89(t))
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn base_Add_T_128_1847d<const N: usize>(
        this: *mut Self,
        t: __Cr_span_a3ba1<f64, N, *mut f64>,
    ) -> *mut Self {
        Self::AddHash(
            this,
            hash::<__Cr_span_a3ba1<f64, N, *mut f64>> { _empty: 0, _of: std::marker::PhantomData }
                .base_call_T_const_9c1df(t),
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn base_Add_T_128_70d87<const N: usize>(
        this: *mut Self,
        t: __Cr_span_a3ba1<f32, N, *mut f32>,
    ) -> *mut Self {
        Self::AddHash(
            this,
            hash::<__Cr_span_a3ba1<f32, N, *mut f32>> { _empty: 0, _of: std::marker::PhantomData }
                .base_call_T_const_b917d(t),
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn base_Add_T_128_5e01b<const N: usize>(
        this: *mut Self,
        t: __Cr_span_a3ba1<i32, N, *mut i32>,
    ) -> *mut Self {
        Self::AddHash(
            this,
            hash::<__Cr_span_a3ba1<i32, N, *mut i32>> { _empty: 0, _of: std::marker::PhantomData }
                .base_call_T_const_40a1d(t),
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn base_Add_T_128_b31c9<const N: usize>(
        this: *mut Self,
        t: __Cr_span_a3ba1<i64, N, *mut i64>,
    ) -> *mut Self {
        Self::AddHash(
            this,
            hash::<__Cr_span_a3ba1<i64, N, *mut i64>> { _empty: 0, _of: std::marker::PhantomData }
                .base_call_T_const_2a21b(t),
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn base_Add_T_128_6db71<const N: usize>(
        this: *mut Self,
        t: __Cr_span_a3ba1<isize, N, *mut isize>,
    ) -> *mut Self {
        Self::AddHash(
            this,
            hash::<__Cr_span_a3ba1<isize, N, *mut isize>> { _empty: 0, _of: std::marker::PhantomData }
                .base_call_T_const_7a84b(t),
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn base_Add_T_128_321c3<const N: usize>(
        this: *mut Self,
        t: __Cr_span_a3ba1<i16, N, *mut i16>,
    ) -> *mut Self {
        Self::AddHash(
            this,
            hash::<__Cr_span_a3ba1<i16, N, *mut i16>> { _empty: 0, _of: std::marker::PhantomData }
                .base_call_T_const_19fd5(t),
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn base_Add_T_128_55137<const N: usize>(
        this: *mut Self,
        t: __Cr_span_a3ba1<i8, N, *mut i8>,
    ) -> *mut Self {
        Self::AddHash(
            this,
            hash::<__Cr_span_a3ba1<i8, N, *mut i8>> { _empty: 0, _of: std::marker::PhantomData }
                .base_call_T_const_af099(t),
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn base_Add_T_128_bff95<const N: usize>(
        this: *mut Self,
        t: __Cr_span_a3ba1<u8, N, *mut u8>,
    ) -> *mut Self {
        Self::AddHash(
            this,
            hash::<__Cr_span_a3ba1<u8, N, *mut u8>> { _empty: 0, _of: std::marker::PhantomData }
                .base_call_T_const_1a17f(t),
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn base_Add_T_128_620e5<const N: usize>(
        this: *mut Self,
        t: __Cr_span_a3ba1<u32, N, *mut u32>,
    ) -> *mut Self {
        Self::AddHash(
            this,
            hash::<__Cr_span_a3ba1<u32, N, *mut u32>> { _empty: 0, _of: std::marker::PhantomData }
                .base_call_T_const_a46b3(t),
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn base_Add_T_128_01b63<const N: usize>(
        this: *mut Self,
        t: __Cr_span_a3ba1<u64, N, *mut u64>,
    ) -> *mut Self {
        Self::AddHash(
            this,
            hash::<__Cr_span_a3ba1<u64, N, *mut u64>> { _empty: 0, _of: std::marker::PhantomData }
                .base_call_T_const_1a025(t),
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn base_Add_T_128_0a823<const N: usize>(
        this: *mut Self,
        t: __Cr_span_a3ba1<usize, N, *mut usize>,
    ) -> *mut Self {
        Self::AddHash(
            this,
            hash::<__Cr_span_a3ba1<usize, N, *mut usize>> { _empty: 0, _of: std::marker::PhantomData }
                .base_call_T_const_1dcc7(t),
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn base_Add_T_128_21d4b<const N: usize>(
        this: *mut Self,
        t: __Cr_span_a3ba1<u16, N, *mut u16>,
    ) -> *mut Self {
        Self::AddHash(
            this,
            hash::<__Cr_span_a3ba1<u16, N, *mut u16>> { _empty: 0, _of: std::marker::PhantomData }
                .base_call_T_const_15b83(t),
        )
    }

    #[inline]
    pub unsafe fn base_Add_T_128_32fbd<T: Copy>(this: *mut Self, t: *mut T) -> *mut Self {
        Self::AddHash(this, hash::<*mut T> { _empty: 0, _of: std::marker::PhantomData }.base_call_T_const_2e019(t))
    }

    #[inline]
    pub unsafe fn base_Add_T_128_b4525(this: *mut Self, t: Flags<u8, u8>) -> *mut Self {
        Self::AddHash(
            this,
            hash_CheckBoundsFlags { _empty: 0, _of: std::marker::PhantomData }.base_call_T_const_0829b(t),
        )
    }

    #[inline]
    pub unsafe fn base_Add_T_128_d0915(this: *mut Self, t: u8) -> *mut Self {
        Self::AddHash(this, hash::<u8> { _empty: 0, _of: std::marker::PhantomData }.base_call_T_const_ca4b5(t))
    }

    #[inline]
    pub unsafe fn base_Add_T_128_23c47(this: *mut Self, t: i32) -> *mut Self {
        Self::AddHash(this, hash::<i32> { _empty: 0, _of: std::marker::PhantomData }.base_call_T_const_c6f27(t))
    }

    #[inline]
    pub unsafe fn base_Add_T_128_d4607(this: *mut Self, t: u32) -> *mut Self {
        Self::AddHash(this, hash::<u32> { _empty: 0, _of: std::marker::PhantomData }.base_call_T_const_1665f(t))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn base_Add_T_128_4464b<T: Copy>(this: *mut Self, t: *const T) -> *mut Self {
        Self::AddHash(this, hash::<T> { _empty: 0, _of: std::marker::PhantomData }.base_call_T_const_21f4f(t))
    }

    /// Hash multiple values and combine their hashes.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn base_Combine_T_151_a3dcf<const N: usize>(ts: __Cr_span_a3ba1<f64, N, *mut f64>) -> usize {
        let mut hasher = Self::new();
        Self::base_Add_T_128_1847d::<N>(&raw mut hasher, ts);
        hasher.hash()
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn base_Combine_T_151_28fbd<const N: usize>(ts: __Cr_span_a3ba1<f32, N, *mut f32>) -> usize {
        let mut hasher = Self::new();
        Self::base_Add_T_128_70d87::<N>(&raw mut hasher, ts);
        hasher.hash()
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn base_Combine_T_151_338d5<const N: usize>(ts: __Cr_span_a3ba1<i32, N, *mut i32>) -> usize {
        let mut hasher = Self::new();
        Self::base_Add_T_128_5e01b::<N>(&raw mut hasher, ts);
        hasher.hash()
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn base_Combine_T_151_10763<const N: usize>(ts: __Cr_span_a3ba1<i64, N, *mut i64>) -> usize {
        let mut hasher = Self::new();
        Self::base_Add_T_128_b31c9::<N>(&raw mut hasher, ts);
        hasher.hash()
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn base_Combine_T_151_70c2b<const N: usize>(ts: __Cr_span_a3ba1<isize, N, *mut isize>) -> usize {
        let mut hasher = Self::new();
        Self::base_Add_T_128_6db71::<N>(&raw mut hasher, ts);
        hasher.hash()
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn base_Combine_T_151_fe499<const N: usize>(ts: __Cr_span_a3ba1<i16, N, *mut i16>) -> usize {
        let mut hasher = Self::new();
        Self::base_Add_T_128_321c3::<N>(&raw mut hasher, ts);
        hasher.hash()
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn base_Combine_T_151_e8ec5<const N: usize>(ts: __Cr_span_a3ba1<i8, N, *mut i8>) -> usize {
        let mut hasher = Self::new();
        Self::base_Add_T_128_55137::<N>(&raw mut hasher, ts);
        hasher.hash()
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn base_Combine_T_151_3bc9b<const N: usize>(ts: __Cr_span_a3ba1<u8, N, *mut u8>) -> usize {
        let mut hasher = Self::new();
        Self::base_Add_T_128_bff95::<N>(&raw mut hasher, ts);
        hasher.hash()
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn base_Combine_T_151_7b06d<const N: usize>(ts: __Cr_span_a3ba1<u32, N, *mut u32>) -> usize {
        let mut hasher = Self::new();
        Self::base_Add_T_128_620e5::<N>(&raw mut hasher, ts);
        hasher.hash()
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn base_Combine_T_151_88183<const N: usize>(ts: __Cr_span_a3ba1<u64, N, *mut u64>) -> usize {
        let mut hasher = Self::new();
        Self::base_Add_T_128_01b63::<N>(&raw mut hasher, ts);
        hasher.hash()
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn base_Combine_T_151_0eda1<const N: usize>(ts: __Cr_span_a3ba1<usize, N, *mut usize>) -> usize {
        let mut hasher = Self::new();
        Self::base_Add_T_128_0a823::<N>(&raw mut hasher, ts);
        hasher.hash()
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn base_Combine_T_151_9a88f<const N: usize>(ts: __Cr_span_a3ba1<u16, N, *mut u16>) -> usize {
        let mut hasher = Self::new();
        Self::base_Add_T_128_21d4b::<N>(&raw mut hasher, ts);
        hasher.hash()
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn Combine_i32_ref<T: Copy>(ts: *mut T, ts_2: *const i32) -> usize {
        let mut hasher = Self::new();
        Self::base_Add_T_128_32fbd::<T>(&raw mut hasher, ts);
        Self::Add_i32(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Add_usize(this: *mut Self, t: usize) -> *mut Self {
        Self::AddHash(this, hash::<usize> { _empty: 0, _of: std::marker::PhantomData }.call_usize_ref(t))
    }
}

/// rapidhash "mum" mixer secrets. Shared with the CSA / Turboshaft
/// integer-hash emitters in builtins-collections-gen.cc and
/// machine-lowering-reducer-inl.h; all implementations must agree
/// bit-for-bit per-target so Map/Set and Dictionary lookups stay consistent
/// between C++ and generated code. Aliased from the vendored rapidhash
/// default secret so there is a single source of truth.
pub const kRapidhashSecret1: usize = 3257665815644502181;

pub const kRapidhashSecret2: usize = 10067880064238660809;

/// Canonical integer hash. Uses the rapidhash "mum" mixer
/// ((key ^ s1) * (key ^ s2) -> high64 ^ low64) on 64-bit targets. On 32-bit
/// targets we fall back to Thomas Wang's integer hash functions to avoid a
/// software 64x64->128 multiply. Distinct names per input width so the
/// caller picks deliberately and no implicit-widening overload binding can
/// silently change the mixer. The CSA mirror in
/// CollectionsBuiltinsAssembler::ComputeUnseededHash and the Turboshaft mirror
/// in MachineLoweringReducer::ComputeUnseededHash must stay in sync with
/// hash32 followed by the kSmiHashMask mask (see SmiHash32 in utils.h).
#[inline(always)]
pub unsafe fn hash64(key: usize) -> usize { rapid_mix(key ^ kRapidhashSecret1, key ^ kRapidhashSecret2) }

#[inline(always)]
pub unsafe fn hash32(key: u32) -> u32 { hash64(key as usize) as u32 }

#[inline(always)]
pub unsafe fn hash_value_bool(v: bool) -> usize { v as usize }

#[inline(always)]
pub unsafe fn hash_value_u8(v: u8) -> usize { v as usize }

/// NOLINT(runtime/int)
#[inline(always)]
pub unsafe fn hash_value_u16(v: u16) -> usize {
    // NOLINT(runtime/int)
    v as usize
}

#[inline(always)]
pub unsafe fn hash_value_u32(v: u32) -> usize { hash32(v) as usize }

#[inline(always)]
pub unsafe fn hash_value_usize(v: usize) -> usize {
    // NOLINT(runtime/int)
    hash64(v)
}

#[inline(always)]
pub unsafe fn hash_value_u64(v: u64) -> usize {
    // NOLINT(runtime/int)
    hash64(v as usize)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn hash_value(v: i8) -> usize { hash_value_u8(base_bit_cast_T_144_2b5b3::<i8, u8>(&raw const v)) }

/// NOLINT(runtime/int)
#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn hash_value_i16(v: i16) -> usize {
    // NOLINT(runtime/int)
    hash_value_u16(base_bit_cast_T_144_2b5b3::<i16, u16>(&raw const v))
}

/// NOLINT(runtime/int)
#[inline(always)]
pub unsafe fn hash_value_i32(v: i32) -> usize {
    // NOLINT(runtime/int)
    hash_value_u32(base_bit_cast_T_144_2b5b3::<i32, u32>(&raw const v))
}

/// NOLINT(runtime/int)
#[inline(always)]
pub unsafe fn hash_value_isize(v: isize) -> usize {
    // NOLINT(runtime/int)
    hash_value_usize(base_bit_cast_T_144_2b5b3::<isize, usize>(&raw const v))
}

/// NOLINT(runtime/int)
#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn hash_value_i64(v: i64) -> usize {
    // NOLINT(runtime/int)
    hash_value_u64(base_bit_cast_T_144_2b5b3::<i64, u64>(&raw const v))
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn hash_value_f32(v: f32) -> usize {
    // 0 and -0 both hash to zero.
    if v != 0.0 { hash_value_u32(base_bit_cast_T_144_2b5b3::<f32, u32>(&raw const v)) } else { 0 }
}

#[inline(always)]
pub unsafe fn hash_value_f64(v: f64) -> usize {
    // 0 and -0 both hash to zero.
    if v != 0.0 { hash_value_usize(base_bit_cast_T_144_2b5b3::<f64, usize>(&raw const v)) } else { 0 }
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn base_hash_value_T_270_a80ad<const N: usize>(v: __Cr_span_a3ba1<f64, N, *mut f64>) -> usize {
    (*Hasher::AddRange___wrap_iter_f64_ptr(&mut Hasher::new(), v.begin(), v.__Cr_end_const_8b7bd())).hash()
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn base_hash_value_T_270_81d91<const N: usize>(v: __Cr_span_a3ba1<f32, N, *mut f32>) -> usize {
    (*Hasher::AddRange___wrap_iter_f32_ptr(&mut Hasher::new(), v.begin(), v.__Cr_end_const_8b7bd())).hash()
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn base_hash_value_T_270_968d9<const N: usize>(v: __Cr_span_a3ba1<i32, N, *mut i32>) -> usize {
    (*Hasher::AddRange___wrap_iter_i32_ptr(&mut Hasher::new(), v.begin(), v.__Cr_end_const_8b7bd())).hash()
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn base_hash_value_T_270_ae78d<const N: usize>(v: __Cr_span_a3ba1<i64, N, *mut i64>) -> usize {
    (*Hasher::AddRange___wrap_iter_i64_ptr(&mut Hasher::new(), v.begin(), v.__Cr_end_const_8b7bd())).hash()
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn base_hash_value_T_270_5c7e9<const N: usize>(v: __Cr_span_a3ba1<isize, N, *mut isize>) -> usize {
    (*Hasher::AddRange___wrap_iter_isize_ptr(&mut Hasher::new(), v.begin(), v.__Cr_end_const_8b7bd())).hash()
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn base_hash_value_T_270_08bc5<const N: usize>(v: __Cr_span_a3ba1<i16, N, *mut i16>) -> usize {
    (*Hasher::AddRange___wrap_iter_i16_ptr(&mut Hasher::new(), v.begin(), v.__Cr_end_const_8b7bd())).hash()
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn base_hash_value_T_270_79f5f<const N: usize>(v: __Cr_span_a3ba1<i8, N, *mut i8>) -> usize {
    (*Hasher::AddRange___wrap_iter_i8_ptr(&mut Hasher::new(), v.begin(), v.__Cr_end_const_8b7bd())).hash()
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn base_hash_value_T_270_3352d<const N: usize>(v: __Cr_span_a3ba1<u8, N, *mut u8>) -> usize {
    (*Hasher::AddRange___wrap_iter_u8_ptr(&mut Hasher::new(), v.begin(), v.__Cr_end_const_8b7bd())).hash()
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn base_hash_value_T_270_96855<const N: usize>(v: __Cr_span_a3ba1<u32, N, *mut u32>) -> usize {
    (*Hasher::AddRange___wrap_iter_u32_ptr(&mut Hasher::new(), v.begin(), v.__Cr_end_const_8b7bd())).hash()
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn base_hash_value_T_270_1ff5b<const N: usize>(v: __Cr_span_a3ba1<u64, N, *mut u64>) -> usize {
    (*Hasher::AddRange___wrap_iter_u64_ptr(&mut Hasher::new(), v.begin(), v.__Cr_end_const_8b7bd())).hash()
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn base_hash_value_T_270_7d3e5<const N: usize>(v: __Cr_span_a3ba1<usize, N, *mut usize>) -> usize {
    (*Hasher::AddRange___wrap_iter_usize_ptr(&mut Hasher::new(), v.begin(), v.__Cr_end_const_8b7bd())).hash()
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn base_hash_value_T_270_98b81<const N: usize>(v: __Cr_span_a3ba1<u16, N, *mut u16>) -> usize {
    (*Hasher::AddRange___wrap_iter_u16_ptr(&mut Hasher::new(), v.begin(), v.__Cr_end_const_8b7bd())).hash()
}

#[inline(always)]
pub unsafe fn base_hash_value_T_275_ea9b3<T: Copy>(v: *const T) -> usize { hash_value_usize(v as usize) }

#[inline(always)]
pub unsafe fn base_hash_value_T_275_5b02b<T: Copy>(v: *mut T) -> usize { hash_value_usize(v as usize) }

#[inline(always)]
pub unsafe fn base_hash_value_T_296_a6b7f(v: u8) -> usize { hash_value_u8(v) }

#[inline(always)]
pub unsafe fn base_hash_value_T_296_8f6ef(v: i32) -> usize { hash_value_i32(v) }

#[inline(always)]
pub unsafe fn base_hash_value_T_296_3a601(v: u32) -> usize { hash_value_u32(v) }

#[inline(always)]
pub unsafe fn base_hash_value_T_296_dce81(v: u16) -> usize { hash_value_u16(v) }

/// Provide a hash_value function for each T with a hash_value member function.
#[inline(always)]
pub unsafe fn base_hash_value_T_307_ff775(v: TagRange) -> usize { v.hash_value() }

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn base_hash_value_T_307_a62fd<T: Copy>(v: *const T) -> usize {
    ObjectRef::hash_value(v as *const ObjectRef)
}

/// Define base::hash to call the hash_value function.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash<A0> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<A0>,
}

pub type hash_pair_i32_i8 = hash<pair<i32, i8>>;

pub type hash_pair_i32_i32 = hash<pair<i32, i32>>;

pub type hash_pair_isize_i8 = hash<pair<isize, i8>>;

#[cfg(feature = "torque_base")]
pub type hash_pair_usize_Symbol_ptr = hash<pair<usize, *mut Symbol>>;

#[cfg(feature = "v8")]
pub type hash_pair_Node_ptr_usize = hash<pair<*mut Node, usize>>;

pub type hash_span_const_f64 = hash<__Cr_span_af3c9<f64, *const f64>>;

pub type hash_span_const_f32 = hash<__Cr_span_af3c9<f32, *const f32>>;

pub type hash_span_const_i32 = hash<__Cr_span_af3c9<i32, *const i32>>;

pub type hash_span_const_i64 = hash<__Cr_span_af3c9<i64, *const i64>>;

pub type hash_span_const_isize = hash<__Cr_span_af3c9<isize, *const isize>>;

pub type hash_span_const_i16 = hash<__Cr_span_af3c9<i16, *const i16>>;

pub type hash_span_const_i8 = hash<__Cr_span_af3c9<i8, *const i8>>;

pub type hash_span_const_u32 = hash<__Cr_span_af3c9<u32, *const u32>>;

pub type hash_span_const_u64 = hash<__Cr_span_af3c9<u64, *const u64>>;

pub type hash_span_const_usize = hash<__Cr_span_af3c9<usize, *const usize>>;

#[cfg(feature = "unittests")]
pub type hash_span_const_Foo = hash<__Cr_span_af3c9<Foo, *const Foo>>;

pub type hash_span_f64 = hash<__Cr_span_af3c9<f64, *mut f64>>;

pub type hash_span_f32 = hash<__Cr_span_af3c9<f32, *mut f32>>;

pub type hash_span_i32 = hash<__Cr_span_af3c9<i32, *mut i32>>;

pub type hash_span_i64 = hash<__Cr_span_af3c9<i64, *mut i64>>;

pub type hash_span_isize = hash<__Cr_span_af3c9<isize, *mut isize>>;

pub type hash_span_i16 = hash<__Cr_span_af3c9<i16, *mut i16>>;

pub type hash_span_i8 = hash<__Cr_span_af3c9<i8, *mut i8>>;

pub type hash_span_u8 = hash<__Cr_span_af3c9<u8, *mut u8>>;

pub type hash_span_u32 = hash<__Cr_span_af3c9<u32, *mut u32>>;

pub type hash_span_u64 = hash<__Cr_span_af3c9<u64, *mut u64>>;

pub type hash_span_usize = hash<__Cr_span_af3c9<usize, *mut usize>>;

pub type hash_span_u16 = hash<__Cr_span_af3c9<u16, *mut u16>>;

pub type hash_Flags_Flag_u32 = hash<Flags<u32, u32>>;

pub type hash_CheckBoundsFlags = hash<Flags<u8, u8>>;

#[cfg(feature = "v8")]
pub type hash_SharedFlag = hash<StrongAlias<SharedFlagTag, bool>>;

#[cfg(feature = "v8")]
pub type hash_LazyDeoptOnThrow = hash<StrongAlias<LazyDeoptOnThrowTag, bool>>;

#[cfg(feature = "v8")]
pub type hash_V_Word32 = hash<V<WordWithBits<32>>>;

impl<T: Copy> hash<*const T> {
    #[inline(always)]
    pub unsafe fn base_call_T_const_3fd89(self, v: *const T) -> usize { base_hash_value_T_275_ea9b3::<T>(v) }
}

impl<T: Copy> hash<*mut T> {
    #[inline(always)]
    pub unsafe fn base_call_T_const_2e019(self, v: *mut T) -> usize { base_hash_value_T_275_5b02b::<T>(v) }
}

impl<const N: usize> hash<__Cr_span_a3ba1<f64, N, *mut f64>> {
    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn base_call_T_const_9c1df(self, v: __Cr_span_a3ba1<f64, N, *mut f64>) -> usize {
        base_hash_value_T_270_a80ad::<N>(v)
    }
}

impl<const N: usize> hash<__Cr_span_a3ba1<f32, N, *mut f32>> {
    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn base_call_T_const_b917d(self, v: __Cr_span_a3ba1<f32, N, *mut f32>) -> usize {
        base_hash_value_T_270_81d91::<N>(v)
    }
}

impl<const N: usize> hash<__Cr_span_a3ba1<i32, N, *mut i32>> {
    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn base_call_T_const_40a1d(self, v: __Cr_span_a3ba1<i32, N, *mut i32>) -> usize {
        base_hash_value_T_270_968d9::<N>(v)
    }
}

impl<const N: usize> hash<__Cr_span_a3ba1<i64, N, *mut i64>> {
    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn base_call_T_const_2a21b(self, v: __Cr_span_a3ba1<i64, N, *mut i64>) -> usize {
        base_hash_value_T_270_ae78d::<N>(v)
    }
}

impl<const N: usize> hash<__Cr_span_a3ba1<isize, N, *mut isize>> {
    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn base_call_T_const_7a84b(self, v: __Cr_span_a3ba1<isize, N, *mut isize>) -> usize {
        base_hash_value_T_270_5c7e9::<N>(v)
    }
}

impl<const N: usize> hash<__Cr_span_a3ba1<i16, N, *mut i16>> {
    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn base_call_T_const_19fd5(self, v: __Cr_span_a3ba1<i16, N, *mut i16>) -> usize {
        base_hash_value_T_270_08bc5::<N>(v)
    }
}

impl<const N: usize> hash<__Cr_span_a3ba1<i8, N, *mut i8>> {
    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn base_call_T_const_af099(self, v: __Cr_span_a3ba1<i8, N, *mut i8>) -> usize {
        base_hash_value_T_270_79f5f::<N>(v)
    }
}

impl<const N: usize> hash<__Cr_span_a3ba1<u8, N, *mut u8>> {
    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn base_call_T_const_1a17f(self, v: __Cr_span_a3ba1<u8, N, *mut u8>) -> usize {
        base_hash_value_T_270_3352d::<N>(v)
    }
}

impl<const N: usize> hash<__Cr_span_a3ba1<u32, N, *mut u32>> {
    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn base_call_T_const_a46b3(self, v: __Cr_span_a3ba1<u32, N, *mut u32>) -> usize {
        base_hash_value_T_270_96855::<N>(v)
    }
}

impl<const N: usize> hash<__Cr_span_a3ba1<u64, N, *mut u64>> {
    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn base_call_T_const_1a025(self, v: __Cr_span_a3ba1<u64, N, *mut u64>) -> usize {
        base_hash_value_T_270_1ff5b::<N>(v)
    }
}

impl<const N: usize> hash<__Cr_span_a3ba1<usize, N, *mut usize>> {
    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn base_call_T_const_1dcc7(self, v: __Cr_span_a3ba1<usize, N, *mut usize>) -> usize {
        base_hash_value_T_270_7d3e5::<N>(v)
    }
}

impl<const N: usize> hash<__Cr_span_a3ba1<u16, N, *mut u16>> {
    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn base_call_T_const_15b83(self, v: __Cr_span_a3ba1<u16, N, *mut u16>) -> usize {
        base_hash_value_T_270_98b81::<N>(v)
    }
}

impl hash<usize> {
    #[inline(always)]
    pub unsafe fn call_usize_ref(self, v: usize) -> usize { hash_value_usize(v) }
}

impl hash_CheckBoundsFlags {
    #[inline(always)]
    pub unsafe fn base_call_T_const_0829b(self, v: Flags<u8, u8>) -> usize { crate::src::base::flags::hash_value(v) }
}

#[cfg(feature = "v8")]
impl<T: Copy> hash<StrongAlias<T, bool>> {
    #[inline(always)]
    pub unsafe fn base_call_T_const_b084d(self, v: *const StrongAlias<T, bool>) -> usize {
        crate::src::base::strong_alias::hash_value::<T>(v)
    }
}

impl hash<u8> {
    #[inline(always)]
    pub unsafe fn base_call_T_const_ca4b5(self, v: u8) -> usize { base_hash_value_T_296_a6b7f(v) }
}

impl hash<i32> {
    #[inline(always)]
    pub unsafe fn base_call_T_const_c6f27(self, v: i32) -> usize { base_hash_value_T_296_8f6ef(v) }
}

impl hash<u32> {
    #[inline(always)]
    pub unsafe fn base_call_T_const_1665f(self, v: u32) -> usize { base_hash_value_T_296_3a601(v) }
}

impl hash<TagRange> {
    #[inline(always)]
    pub unsafe fn base_call_T_const_11a49(self, v: TagRange) -> usize { base_hash_value_T_307_ff775(v) }
}

impl<A0: Copy> hash<A0> {
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn base_call_T_const_21f4f(self, v: *const A0) -> usize { base_hash_value_T_307_a62fd::<A0>(v) }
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

/// NOLINT(runtime/int)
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

/// NOLINT(runtime/int)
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

/// NOLINT(runtime/int)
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

/// NOLINT(runtime/int)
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

/// NOLINT(runtime/int)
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

/// NOLINT(runtime/int)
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
        base_bit_cast_T_144_2b5b3::<f32, u32>(&raw const lhs) == base_bit_cast_T_144_2b5b3::<f32, u32>(&raw const rhs)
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
        let h = rt::room!(hash<u32>);
        h.call_u32_ref(base_bit_cast_T_144_2b5b3::<f32, u32>(&raw const v))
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
        base_bit_cast_T_144_2b5b3::<f64, usize>(&raw const lhs)
            == base_bit_cast_T_144_2b5b3::<f64, usize>(&raw const rhs)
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
        let h = rt::room!(hash<usize>);
        h.call_usize_ref(base_bit_cast_T_144_2b5b3::<f64, usize>(&raw const v))
    }
}
