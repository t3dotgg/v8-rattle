// Copyright 2017 The Abseil Authors.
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
// -----------------------------------------------------------------------------
// File: uniform_int_distribution.h
// -----------------------------------------------------------------------------
//
// This header defines a class for representing a uniform integer distribution
// over the closed (inclusive) interval [a,b]. You use this distribution in
// combination with an Abseil random bit generator to produce random values
// according to the rules of the distribution.
//
// `absl::uniform_int_distribution` is a drop-in replacement for the C++11
// `std::uniform_int_distribution` [rand.dist.uni.int] but is considerably
// faster than the libstdc++ implementation.
//
// From third_party/abseil-cpp/absl/random/uniform_int_distribution.h

use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::third_party::abseil_cpp::absl::random::internal::fast_uniform_bits::{
    FastUniformBits, FastUniformBits_u16, FastUniformBits_u32, FastUniformBits_u8,
};
use crate::lib::third_party::abseil_cpp::absl::random::internal::wide_multiply::{
    wide_multiply_u16, wide_multiply_u32, wide_multiply_u8, wide_multiply_usize,
};
use crate::lib::third_party::abseil_cpp::absl::random::random::BitGen;
use crate::test_::common::copies::lib::__random::mersenne_twister_engine::mt19937;
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;

// absl::uniform_int_distribution<T>
//
// This distribution produces random integer values uniformly distributed in the
// closed (inclusive) interval [a, b].
//
// Example:
//
//   absl::BitGen gen;
//
//   // Use the distribution to produce a value between 1 and 6, inclusive.
//   int die_roll = absl::uniform_int_distribution<int>(1, 6)(gen);
//
#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_uniform_int_distribution_i8_e3019 {
    pub param_: absl_uniform_int_distribution_i8_param_type_9a98a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uniform_int_distribution {
    pub param_: uniform_int_distribution_param_type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uniform_int_distribution_i64 {
    pub param_: uniform_int_distribution_i64_param_type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uniform_int_distribution_isize {
    pub param_: uniform_int_distribution_isize_param_type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uniform_int_distribution_i16 {
    pub param_: uniform_int_distribution_i16_param_type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_uniform_int_distribution_i8_03651 {
    pub param_: absl_uniform_int_distribution_i8_param_type_eb9c0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uniform_int_distribution_u8 {
    pub param_: uniform_int_distribution_u8_param_type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uniform_int_distribution_u32 {
    pub param_: uniform_int_distribution_u32_param_type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uniform_int_distribution_u64 {
    pub param_: uniform_int_distribution_u64_param_type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uniform_int_distribution_usize {
    pub param_: uniform_int_distribution_usize_param_type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uniform_int_distribution_u16 {
    pub param_: uniform_int_distribution_u16_param_type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_uniform_int_distribution_i8_param_type_9a98a {
    pub lo_: i8,
    pub range_: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uniform_int_distribution_param_type {
    pub lo_: i32,
    pub range_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uniform_int_distribution_i64_param_type {
    pub lo_: i64,
    pub range_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uniform_int_distribution_isize_param_type {
    pub lo_: isize,
    pub range_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uniform_int_distribution_i16_param_type {
    pub lo_: i16,
    pub range_: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_uniform_int_distribution_i8_param_type_eb9c0 {
    pub lo_: i8,
    pub range_: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uniform_int_distribution_u8_param_type {
    pub lo_: u8,
    pub range_: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uniform_int_distribution_u32_param_type {
    pub lo_: u32,
    pub range_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uniform_int_distribution_u64_param_type {
    pub lo_: u64,
    pub range_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uniform_int_distribution_usize_param_type {
    pub lo_: usize,
    pub range_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uniform_int_distribution_u16_param_type {
    pub lo_: u16,
    pub range_: u16,
}

impl absl_uniform_int_distribution_i8_param_type_9a98a {
    #[inline]
    pub unsafe fn new(lo: i8, hi: i8) -> Self { Self { lo_: lo, range_: (hi as u8).wrapping_sub(lo as u8) } }
}

impl uniform_int_distribution_param_type {
    #[inline]
    pub unsafe fn new(lo: i32, hi: i32) -> Self { Self { lo_: lo, range_: (hi as u32).wrapping_sub(lo as u32) } }
}

impl uniform_int_distribution_i64_param_type {
    #[inline]
    pub unsafe fn new(lo: i64, hi: i64) -> Self { Self { lo_: lo, range_: (hi as usize).wrapping_sub(lo as usize) } }
}

impl uniform_int_distribution_isize_param_type {
    #[inline]
    pub unsafe fn new(lo: isize, hi: isize) -> Self {
        Self { lo_: lo, range_: (hi as usize).wrapping_sub(lo as usize) }
    }
}

impl uniform_int_distribution_i16_param_type {
    #[inline]
    pub unsafe fn new(lo: i16, hi: i16) -> Self { Self { lo_: lo, range_: (hi as u16).wrapping_sub(lo as u16) } }
}

impl absl_uniform_int_distribution_i8_param_type_eb9c0 {
    #[inline]
    pub unsafe fn new(lo: i8, hi: i8) -> Self { Self { lo_: lo, range_: (hi as u8).wrapping_sub(lo as u8) } }
}

impl uniform_int_distribution_u8_param_type {
    #[inline]
    pub unsafe fn new(lo: u8, hi: u8) -> Self { Self { lo_: lo, range_: hi.wrapping_sub(lo) } }
}

impl uniform_int_distribution_u32_param_type {
    #[inline]
    pub unsafe fn new(lo: u32, hi: u32) -> Self { Self { lo_: lo, range_: hi.wrapping_sub(lo) } }
}

impl uniform_int_distribution_u64_param_type {
    #[inline]
    pub unsafe fn new(lo: u64, hi: u64) -> Self { Self { lo_: lo, range_: (hi as usize).wrapping_sub(lo as usize) } }
}

impl uniform_int_distribution_usize_param_type {
    #[inline]
    pub unsafe fn new(lo: usize, hi: usize) -> Self { Self { lo_: lo, range_: hi.wrapping_sub(lo) } }
}

impl uniform_int_distribution_u16_param_type {
    #[inline]
    pub unsafe fn new(lo: u16, hi: u16) -> Self { Self { lo_: lo, range_: hi.wrapping_sub(lo) } }
}

impl absl_uniform_int_distribution_i8_param_type_9a98a {
    #[inline]
    pub unsafe fn a(self) -> i8 { self.lo_ }
}

impl uniform_int_distribution_param_type {
    #[inline]
    pub unsafe fn a(self) -> i32 { self.lo_ }
}

impl uniform_int_distribution_i64_param_type {
    #[inline]
    pub unsafe fn a(self) -> i64 { self.lo_ }
}

impl uniform_int_distribution_isize_param_type {
    #[inline]
    pub unsafe fn a(self) -> isize { self.lo_ }
}

impl uniform_int_distribution_i16_param_type {
    #[inline]
    pub unsafe fn a(self) -> i16 { self.lo_ }
}

impl absl_uniform_int_distribution_i8_param_type_eb9c0 {
    #[inline]
    pub unsafe fn a(self) -> i8 { self.lo_ }
}

impl uniform_int_distribution_u8_param_type {
    #[inline]
    pub unsafe fn a(self) -> u8 { self.lo_ }
}

impl uniform_int_distribution_u32_param_type {
    #[inline]
    pub unsafe fn a(self) -> u32 { self.lo_ }
}

impl uniform_int_distribution_u64_param_type {
    #[inline]
    pub unsafe fn a(self) -> u64 { self.lo_ }
}

impl uniform_int_distribution_usize_param_type {
    #[inline]
    pub unsafe fn a(self) -> usize { self.lo_ }
}

impl uniform_int_distribution_u16_param_type {
    #[inline]
    pub unsafe fn a(self) -> u16 { self.lo_ }
}

impl absl_uniform_int_distribution_i8_param_type_9a98a {
    #[inline]
    pub unsafe fn range(self) -> u8 { self.range_ }
}

impl uniform_int_distribution_param_type {
    #[inline]
    pub unsafe fn range(self) -> u32 { self.range_ }
}

impl uniform_int_distribution_i64_param_type {
    #[inline]
    pub unsafe fn range(self) -> usize { self.range_ }
}

impl uniform_int_distribution_isize_param_type {
    #[inline]
    pub unsafe fn range(self) -> usize { self.range_ }
}

impl uniform_int_distribution_i16_param_type {
    #[inline]
    pub unsafe fn range(self) -> u16 { self.range_ }
}

impl absl_uniform_int_distribution_i8_param_type_eb9c0 {
    #[inline]
    pub unsafe fn range(self) -> u8 { self.range_ }
}

impl uniform_int_distribution_u8_param_type {
    #[inline]
    pub unsafe fn range(self) -> u8 { self.range_ }
}

impl uniform_int_distribution_u32_param_type {
    #[inline]
    pub unsafe fn range(self) -> u32 { self.range_ }
}

impl uniform_int_distribution_u64_param_type {
    #[inline]
    pub unsafe fn range(self) -> usize { self.range_ }
}

impl uniform_int_distribution_usize_param_type {
    #[inline]
    pub unsafe fn range(self) -> usize { self.range_ }
}

impl uniform_int_distribution_u16_param_type {
    #[inline]
    pub unsafe fn range(self) -> u16 { self.range_ }
}

impl absl_uniform_int_distribution_i8_e3019 {
    #[inline]
    pub unsafe fn new(lo: i8, hi: i8) -> Self {
        Self { param_: absl_uniform_int_distribution_i8_param_type_9a98a::new(lo, hi) }
    }
}

impl uniform_int_distribution {
    #[inline]
    pub unsafe fn new(lo: i32, hi: i32) -> Self { Self { param_: uniform_int_distribution_param_type::new(lo, hi) } }
}

impl uniform_int_distribution_i64 {
    #[inline]
    pub unsafe fn new(lo: i64, hi: i64) -> Self {
        Self { param_: uniform_int_distribution_i64_param_type::new(lo, hi) }
    }
}

impl uniform_int_distribution_isize {
    #[inline]
    pub unsafe fn new(lo: isize, hi: isize) -> Self {
        Self { param_: uniform_int_distribution_isize_param_type::new(lo, hi) }
    }
}

impl uniform_int_distribution_i16 {
    #[inline]
    pub unsafe fn new(lo: i16, hi: i16) -> Self {
        Self { param_: uniform_int_distribution_i16_param_type::new(lo, hi) }
    }
}

impl absl_uniform_int_distribution_i8_03651 {
    #[inline]
    pub unsafe fn new(lo: i8, hi: i8) -> Self {
        Self { param_: absl_uniform_int_distribution_i8_param_type_eb9c0::new(lo, hi) }
    }
}

impl uniform_int_distribution_u8 {
    #[inline]
    pub unsafe fn new(lo: u8, hi: u8) -> Self { Self { param_: uniform_int_distribution_u8_param_type::new(lo, hi) } }
}

impl uniform_int_distribution_u32 {
    #[inline]
    pub unsafe fn new(lo: u32, hi: u32) -> Self {
        Self { param_: uniform_int_distribution_u32_param_type::new(lo, hi) }
    }
}

impl uniform_int_distribution_u64 {
    #[inline]
    pub unsafe fn new(lo: u64, hi: u64) -> Self {
        Self { param_: uniform_int_distribution_u64_param_type::new(lo, hi) }
    }
}

impl uniform_int_distribution_usize {
    #[inline]
    pub unsafe fn new(lo: usize, hi: usize) -> Self {
        Self { param_: uniform_int_distribution_usize_param_type::new(lo, hi) }
    }
}

impl uniform_int_distribution_u16 {
    #[inline]
    pub unsafe fn new(lo: u16, hi: u16) -> Self {
        Self { param_: uniform_int_distribution_u16_param_type::new(lo, hi) }
    }
}

impl absl_uniform_int_distribution_i8_e3019 {
    #[inline]
    pub unsafe fn call_BitGenRef(this: *mut Self, gen_: *mut BitGenRef) -> i8 {
        Self::call_BitGenRef_param_type_ref(this, gen_, (*this).param())
    }

    #[inline]
    pub unsafe fn call_FuzzingMockStream(this: *mut Self, gen_: *mut FuzzingMockStream) -> i8 {
        Self::call_FuzzingMockStream_param_type_ref(this, gen_, (*this).param())
    }
}

impl uniform_int_distribution {
    #[inline]
    pub unsafe fn call_BitGenRef(this: *mut Self, gen_: *mut BitGenRef) -> i32 {
        Self::call_BitGenRef_param_type_ref(this, gen_, (*this).param())
    }

    #[inline]
    pub unsafe fn call_FuzzingMockStream(this: *mut Self, gen_: *mut FuzzingMockStream) -> i32 {
        Self::call_FuzzingMockStream_param_type_ref(this, gen_, (*this).param())
    }

    #[inline]
    pub unsafe fn call_mt19937(this: *mut Self, gen_: *mut mt19937) -> i32 {
        Self::call_mt19937_param_type_ref(this, gen_, (*this).param())
    }
}

impl uniform_int_distribution_i64 {
    #[inline]
    pub unsafe fn call_FuzzingMockStream(this: *mut Self, gen_: *mut FuzzingMockStream) -> i64 {
        Self::call_FuzzingMockStream_param_type_ref(this, gen_, (*this).param())
    }
}

impl uniform_int_distribution_isize {
    #[inline]
    pub unsafe fn call_FuzzingMockStream(this: *mut Self, gen_: *mut FuzzingMockStream) -> isize {
        Self::call_FuzzingMockStream_param_type_ref(this, gen_, (*this).param())
    }
}

impl uniform_int_distribution_i16 {
    #[inline]
    pub unsafe fn call_FuzzingMockStream(this: *mut Self, gen_: *mut FuzzingMockStream) -> i16 {
        Self::call_FuzzingMockStream_param_type_ref(this, gen_, (*this).param())
    }
}

impl absl_uniform_int_distribution_i8_03651 {
    #[inline]
    pub unsafe fn call_FuzzingMockStream(this: *mut Self, gen_: *mut FuzzingMockStream) -> i8 {
        Self::call_FuzzingMockStream_param_type_ref(this, gen_, (*this).param())
    }
}

impl uniform_int_distribution_u8 {
    #[inline]
    pub unsafe fn call_BitGenRef(this: *mut Self, gen_: *mut BitGenRef) -> u8 {
        Self::call_BitGenRef_param_type_ref(this, gen_, (*this).param())
    }

    #[inline]
    pub unsafe fn call_FuzzingMockStream(this: *mut Self, gen_: *mut FuzzingMockStream) -> u8 {
        Self::call_FuzzingMockStream_param_type_ref(this, gen_, (*this).param())
    }
}

impl uniform_int_distribution_u32 {
    #[inline]
    pub unsafe fn call_BitGen(this: *mut Self, gen_: *mut BitGen) -> u32 {
        Self::call_BitGen_param_type_ref(this, gen_, (*this).param())
    }

    #[inline]
    pub unsafe fn call_BitGenRef(this: *mut Self, gen_: *mut BitGenRef) -> u32 {
        Self::call_BitGenRef_param_type_ref(this, gen_, (*this).param())
    }

    #[inline]
    pub unsafe fn call_FuzzingMockStream(this: *mut Self, gen_: *mut FuzzingMockStream) -> u32 {
        Self::call_FuzzingMockStream_param_type_ref(this, gen_, (*this).param())
    }
}

impl uniform_int_distribution_u64 {
    #[inline]
    pub unsafe fn call_FuzzingMockStream(this: *mut Self, gen_: *mut FuzzingMockStream) -> u64 {
        Self::call_FuzzingMockStream_param_type_ref(this, gen_, (*this).param())
    }
}

impl uniform_int_distribution_usize {
    #[inline]
    pub unsafe fn call_BitGenRef(this: *mut Self, gen_: *mut BitGenRef) -> usize {
        Self::call_BitGenRef_param_type_ref(this, gen_, (*this).param())
    }

    #[inline]
    pub unsafe fn call_FuzzingMockStream(this: *mut Self, gen_: *mut FuzzingMockStream) -> usize {
        Self::call_FuzzingMockStream_param_type_ref(this, gen_, (*this).param())
    }
}

impl uniform_int_distribution_u16 {
    #[inline]
    pub unsafe fn call_BitGenRef(this: *mut Self, gen_: *mut BitGenRef) -> u16 {
        Self::call_BitGenRef_param_type_ref(this, gen_, (*this).param())
    }

    #[inline]
    pub unsafe fn call_FuzzingMockStream(this: *mut Self, gen_: *mut FuzzingMockStream) -> u16 {
        Self::call_FuzzingMockStream_param_type_ref(this, gen_, (*this).param())
    }
}

impl absl_uniform_int_distribution_i8_e3019 {
    #[inline]
    pub unsafe fn call_BitGenRef_param_type_ref(
        this: *mut Self,
        gen_: *mut BitGenRef,
        param: absl_uniform_int_distribution_i8_param_type_9a98a,
    ) -> i8 {
        param.a().wrapping_add(Self::Generate_BitGenRef(this, gen_, param.range()) as i8)
    }

    #[inline]
    pub unsafe fn call_FuzzingMockStream_param_type_ref(
        this: *mut Self,
        gen_: *mut FuzzingMockStream,
        param: absl_uniform_int_distribution_i8_param_type_9a98a,
    ) -> i8 {
        param.a().wrapping_add(Self::Generate_FuzzingMockStream(this, gen_, param.range()) as i8)
    }
}

impl uniform_int_distribution {
    #[inline]
    pub unsafe fn call_BitGenRef_param_type_ref(
        this: *mut Self,
        gen_: *mut BitGenRef,
        param: uniform_int_distribution_param_type,
    ) -> i32 {
        (param.a() as u32).wrapping_add(Self::Generate_BitGenRef(this, gen_, param.range())) as i32
    }

    #[inline]
    pub unsafe fn call_FuzzingMockStream_param_type_ref(
        this: *mut Self,
        gen_: *mut FuzzingMockStream,
        param: uniform_int_distribution_param_type,
    ) -> i32 {
        (param.a() as u32).wrapping_add(Self::Generate_FuzzingMockStream(this, gen_, param.range())) as i32
    }

    #[inline]
    pub unsafe fn call_mt19937_param_type_ref(
        this: *mut Self,
        gen_: *mut mt19937,
        param: uniform_int_distribution_param_type,
    ) -> i32 {
        (param.a() as u32).wrapping_add(Self::Generate_mt19937(this, gen_, param.range())) as i32
    }
}

impl uniform_int_distribution_i64 {
    #[inline]
    pub unsafe fn call_FuzzingMockStream_param_type_ref(
        this: *mut Self,
        gen_: *mut FuzzingMockStream,
        param: uniform_int_distribution_i64_param_type,
    ) -> i64 {
        (param.a() as u64).wrapping_add(Self::Generate_FuzzingMockStream(this, gen_, param.range()) as u64) as i64
    }
}

impl uniform_int_distribution_isize {
    #[inline]
    pub unsafe fn call_FuzzingMockStream_param_type_ref(
        this: *mut Self,
        gen_: *mut FuzzingMockStream,
        param: uniform_int_distribution_isize_param_type,
    ) -> isize {
        (param.a() as usize).wrapping_add(Self::Generate_FuzzingMockStream(this, gen_, param.range())) as isize
    }
}

impl uniform_int_distribution_i16 {
    #[inline]
    pub unsafe fn call_FuzzingMockStream_param_type_ref(
        this: *mut Self,
        gen_: *mut FuzzingMockStream,
        param: uniform_int_distribution_i16_param_type,
    ) -> i16 {
        param.a().wrapping_add(Self::Generate_FuzzingMockStream(this, gen_, param.range()) as i16)
    }
}

impl absl_uniform_int_distribution_i8_03651 {
    #[inline]
    pub unsafe fn call_FuzzingMockStream_param_type_ref(
        this: *mut Self,
        gen_: *mut FuzzingMockStream,
        param: absl_uniform_int_distribution_i8_param_type_eb9c0,
    ) -> i8 {
        param.a().wrapping_add(Self::Generate_FuzzingMockStream(this, gen_, param.range()) as i8)
    }
}

impl uniform_int_distribution_u8 {
    #[inline]
    pub unsafe fn call_BitGenRef_param_type_ref(
        this: *mut Self,
        gen_: *mut BitGenRef,
        param: uniform_int_distribution_u8_param_type,
    ) -> u8 {
        param.a().wrapping_add(Self::Generate_BitGenRef(this, gen_, param.range()))
    }

    #[inline]
    pub unsafe fn call_FuzzingMockStream_param_type_ref(
        this: *mut Self,
        gen_: *mut FuzzingMockStream,
        param: uniform_int_distribution_u8_param_type,
    ) -> u8 {
        param.a().wrapping_add(Self::Generate_FuzzingMockStream(this, gen_, param.range()))
    }
}

impl uniform_int_distribution_u32 {
    #[inline]
    pub unsafe fn call_BitGen_param_type_ref(
        this: *mut Self,
        gen_: *mut BitGen,
        param: uniform_int_distribution_u32_param_type,
    ) -> u32 {
        param.a().wrapping_add(Self::Generate_BitGen(this, gen_, param.range()))
    }

    #[inline]
    pub unsafe fn call_BitGenRef_param_type_ref(
        this: *mut Self,
        gen_: *mut BitGenRef,
        param: uniform_int_distribution_u32_param_type,
    ) -> u32 {
        param.a().wrapping_add(Self::Generate_BitGenRef(this, gen_, param.range()))
    }

    #[inline]
    pub unsafe fn call_FuzzingMockStream_param_type_ref(
        this: *mut Self,
        gen_: *mut FuzzingMockStream,
        param: uniform_int_distribution_u32_param_type,
    ) -> u32 {
        param.a().wrapping_add(Self::Generate_FuzzingMockStream(this, gen_, param.range()))
    }
}

impl uniform_int_distribution_u64 {
    #[inline]
    pub unsafe fn call_FuzzingMockStream_param_type_ref(
        this: *mut Self,
        gen_: *mut FuzzingMockStream,
        param: uniform_int_distribution_u64_param_type,
    ) -> u64 {
        param.a().wrapping_add(Self::Generate_FuzzingMockStream(this, gen_, param.range()) as u64)
    }
}

impl uniform_int_distribution_usize {
    #[inline]
    pub unsafe fn call_BitGenRef_param_type_ref(
        this: *mut Self,
        gen_: *mut BitGenRef,
        param: uniform_int_distribution_usize_param_type,
    ) -> usize {
        param.a().wrapping_add(Self::Generate_BitGenRef(this, gen_, param.range()))
    }

    #[inline]
    pub unsafe fn call_FuzzingMockStream_param_type_ref(
        this: *mut Self,
        gen_: *mut FuzzingMockStream,
        param: uniform_int_distribution_usize_param_type,
    ) -> usize {
        param.a().wrapping_add(Self::Generate_FuzzingMockStream(this, gen_, param.range()))
    }
}

impl uniform_int_distribution_u16 {
    #[inline]
    pub unsafe fn call_BitGenRef_param_type_ref(
        this: *mut Self,
        gen_: *mut BitGenRef,
        param: uniform_int_distribution_u16_param_type,
    ) -> u16 {
        param.a().wrapping_add(Self::Generate_BitGenRef(this, gen_, param.range()))
    }

    #[inline]
    pub unsafe fn call_FuzzingMockStream_param_type_ref(
        this: *mut Self,
        gen_: *mut FuzzingMockStream,
        param: uniform_int_distribution_u16_param_type,
    ) -> u16 {
        param.a().wrapping_add(Self::Generate_FuzzingMockStream(this, gen_, param.range()))
    }
}

impl absl_uniform_int_distribution_i8_e3019 {
    #[inline]
    pub unsafe fn param(self) -> absl_uniform_int_distribution_i8_param_type_9a98a { self.param_ }
}

impl uniform_int_distribution {
    #[inline]
    pub unsafe fn param(self) -> uniform_int_distribution_param_type { self.param_ }
}

impl uniform_int_distribution_i64 {
    #[inline]
    pub unsafe fn param(self) -> uniform_int_distribution_i64_param_type { self.param_ }
}

impl uniform_int_distribution_isize {
    #[inline]
    pub unsafe fn param(self) -> uniform_int_distribution_isize_param_type { self.param_ }
}

impl uniform_int_distribution_i16 {
    #[inline]
    pub unsafe fn param(self) -> uniform_int_distribution_i16_param_type { self.param_ }
}

impl absl_uniform_int_distribution_i8_03651 {
    #[inline]
    pub unsafe fn param(self) -> absl_uniform_int_distribution_i8_param_type_eb9c0 { self.param_ }
}

impl uniform_int_distribution_u8 {
    #[inline]
    pub unsafe fn param(self) -> uniform_int_distribution_u8_param_type { self.param_ }
}

impl uniform_int_distribution_u32 {
    #[inline]
    pub unsafe fn param(self) -> uniform_int_distribution_u32_param_type { self.param_ }
}

impl uniform_int_distribution_u64 {
    #[inline]
    pub unsafe fn param(self) -> uniform_int_distribution_u64_param_type { self.param_ }
}

impl uniform_int_distribution_usize {
    #[inline]
    pub unsafe fn param(self) -> uniform_int_distribution_usize_param_type { self.param_ }
}

impl uniform_int_distribution_u16 {
    #[inline]
    pub unsafe fn param(self) -> uniform_int_distribution_u16_param_type { self.param_ }
}

impl absl_uniform_int_distribution_i8_e3019 {
    pub unsafe fn Generate_BitGenRef(this: *mut Self, g: *mut BitGenRef, R: u8) -> u8 {
        let mut fast_bits = rt::room!(FastUniformBits_u8);
        let mut bits = FastUniformBits_u8::call_BitGenRef(&raw mut fast_bits, g);
        let Lim: u8 = R.wrapping_add(1);
        if (R & Lim) == 0 {
            // If the interval's length is a power of two range, just take the low bits.
            return bits & R;
        }
        let mut product = wide_multiply_u8::multiply(bits, Lim);
        // Two optimizations here:
        // * Rejection occurs with some probability less than 1/2, and for reasonable
        //   ranges considerably less (in particular, less than 1/(F+1)), so
        //   ABSL_PREDICT_FALSE is apt.
        // * `Lim` is an overestimate of `threshold`, and doesn't require a divide.
        if wide_multiply_u8::lo(product) < Lim {
            // This quantity is exactly equal to `2^N % Lim`, but does not require high
            // precision calculations: `2^N % Lim` is congruent to `(2^N - Lim) % Lim`.
            // Ideally this could be expressed simply as `-X` rather than `2^N - X`, but
            // for types smaller than int, this calculation is incorrect due to integer
            // promotion rules.
            let threshold = rt::rem((u8::MAX as i32).wrapping_sub(Lim as i32).wrapping_add(1), Lim as i32) as u8;
            while wide_multiply_u8::lo(product) < threshold {
                bits = FastUniformBits_u8::call_BitGenRef(&raw mut fast_bits, g);
                product = wide_multiply_u8::multiply(bits, Lim);
            }
        }
        wide_multiply_u8::hi(product)
    }

    pub unsafe fn Generate_FuzzingMockStream(this: *mut Self, g: *mut FuzzingMockStream, R: u8) -> u8 {
        let mut fast_bits = rt::room!(FastUniformBits_u8);
        let mut bits = FastUniformBits_u8::call_FuzzingMockStream(&raw mut fast_bits, g);
        let Lim: u8 = R.wrapping_add(1);
        if (R & Lim) == 0 {
            // If the interval's length is a power of two range, just take the low bits.
            return bits & R;
        }
        let mut product = wide_multiply_u8::multiply(bits, Lim);
        // Two optimizations here:
        // * Rejection occurs with some probability less than 1/2, and for reasonable
        //   ranges considerably less (in particular, less than 1/(F+1)), so
        //   ABSL_PREDICT_FALSE is apt.
        // * `Lim` is an overestimate of `threshold`, and doesn't require a divide.
        if wide_multiply_u8::lo(product) < Lim {
            // This quantity is exactly equal to `2^N % Lim`, but does not require high
            // precision calculations: `2^N % Lim` is congruent to `(2^N - Lim) % Lim`.
            // Ideally this could be expressed simply as `-X` rather than `2^N - X`, but
            // for types smaller than int, this calculation is incorrect due to integer
            // promotion rules.
            let threshold = rt::rem((u8::MAX as i32).wrapping_sub(Lim as i32).wrapping_add(1), Lim as i32) as u8;
            while wide_multiply_u8::lo(product) < threshold {
                bits = FastUniformBits_u8::call_FuzzingMockStream(&raw mut fast_bits, g);
                product = wide_multiply_u8::multiply(bits, Lim);
            }
        }
        wide_multiply_u8::hi(product)
    }
}

impl uniform_int_distribution {
    pub unsafe fn Generate_BitGenRef(this: *mut Self, g: *mut BitGenRef, R: u32) -> u32 {
        let mut fast_bits = rt::room!(FastUniformBits_u32);
        let mut bits = FastUniformBits_u32::call_BitGenRef(&raw mut fast_bits, g);
        let Lim: u32 = R.wrapping_add(1);
        if (R & Lim) == 0 {
            // If the interval's length is a power of two range, just take the low bits.
            return bits & R;
        }
        let mut product = wide_multiply_u32::multiply(bits, Lim);
        // Two optimizations here:
        // * Rejection occurs with some probability less than 1/2, and for reasonable
        //   ranges considerably less (in particular, less than 1/(F+1)), so
        //   ABSL_PREDICT_FALSE is apt.
        // * `Lim` is an overestimate of `threshold`, and doesn't require a divide.
        if wide_multiply_u32::lo(product) < Lim {
            // This quantity is exactly equal to `2^N % Lim`, but does not require high
            // precision calculations: `2^N % Lim` is congruent to `(2^N - Lim) % Lim`.
            // Ideally this could be expressed simply as `-X` rather than `2^N - X`, but
            // for types smaller than int, this calculation is incorrect due to integer
            // promotion rules.
            let threshold: u32 = rt::rem(u32::MAX.wrapping_sub(Lim).wrapping_add(1), Lim);
            while wide_multiply_u32::lo(product) < threshold {
                bits = FastUniformBits_u32::call_BitGenRef(&raw mut fast_bits, g);
                product = wide_multiply_u32::multiply(bits, Lim);
            }
        }
        wide_multiply_u32::hi(product)
    }

    pub unsafe fn Generate_FuzzingMockStream(this: *mut Self, g: *mut FuzzingMockStream, R: u32) -> u32 {
        let mut fast_bits = rt::room!(FastUniformBits_u32);
        let mut bits = FastUniformBits_u32::call_FuzzingMockStream(&raw mut fast_bits, g);
        let Lim: u32 = R.wrapping_add(1);
        if (R & Lim) == 0 {
            // If the interval's length is a power of two range, just take the low bits.
            return bits & R;
        }
        let mut product = wide_multiply_u32::multiply(bits, Lim);
        // Two optimizations here:
        // * Rejection occurs with some probability less than 1/2, and for reasonable
        //   ranges considerably less (in particular, less than 1/(F+1)), so
        //   ABSL_PREDICT_FALSE is apt.
        // * `Lim` is an overestimate of `threshold`, and doesn't require a divide.
        if wide_multiply_u32::lo(product) < Lim {
            // This quantity is exactly equal to `2^N % Lim`, but does not require high
            // precision calculations: `2^N % Lim` is congruent to `(2^N - Lim) % Lim`.
            // Ideally this could be expressed simply as `-X` rather than `2^N - X`, but
            // for types smaller than int, this calculation is incorrect due to integer
            // promotion rules.
            let threshold: u32 = rt::rem(u32::MAX.wrapping_sub(Lim).wrapping_add(1), Lim);
            while wide_multiply_u32::lo(product) < threshold {
                bits = FastUniformBits_u32::call_FuzzingMockStream(&raw mut fast_bits, g);
                product = wide_multiply_u32::multiply(bits, Lim);
            }
        }
        wide_multiply_u32::hi(product)
    }

    pub unsafe fn Generate_mt19937(this: *mut Self, g: *mut mt19937, R: u32) -> u32 {
        let mut fast_bits = rt::room!(FastUniformBits_u32);
        let mut bits = FastUniformBits_u32::call_mt19937(&raw mut fast_bits, g);
        let Lim: u32 = R.wrapping_add(1);
        if (R & Lim) == 0 {
            // If the interval's length is a power of two range, just take the low bits.
            return bits & R;
        }
        let mut product = wide_multiply_u32::multiply(bits, Lim);
        // Two optimizations here:
        // * Rejection occurs with some probability less than 1/2, and for reasonable
        //   ranges considerably less (in particular, less than 1/(F+1)), so
        //   ABSL_PREDICT_FALSE is apt.
        // * `Lim` is an overestimate of `threshold`, and doesn't require a divide.
        if wide_multiply_u32::lo(product) < Lim {
            // This quantity is exactly equal to `2^N % Lim`, but does not require high
            // precision calculations: `2^N % Lim` is congruent to `(2^N - Lim) % Lim`.
            // Ideally this could be expressed simply as `-X` rather than `2^N - X`, but
            // for types smaller than int, this calculation is incorrect due to integer
            // promotion rules.
            let threshold: u32 = rt::rem(u32::MAX.wrapping_sub(Lim).wrapping_add(1), Lim);
            while wide_multiply_u32::lo(product) < threshold {
                bits = FastUniformBits_u32::call_mt19937(&raw mut fast_bits, g);
                product = wide_multiply_u32::multiply(bits, Lim);
            }
        }
        wide_multiply_u32::hi(product)
    }
}

impl uniform_int_distribution_i64 {
    pub unsafe fn Generate_FuzzingMockStream(this: *mut Self, g: *mut FuzzingMockStream, R: usize) -> usize {
        let mut fast_bits = rt::room!(FastUniformBits);
        let mut bits = FastUniformBits::call_FuzzingMockStream(&raw mut fast_bits, g);
        let Lim: usize = R.wrapping_add(1);
        if (R & Lim) == 0 {
            // If the interval's length is a power of two range, just take the low bits.
            return bits & R;
        }
        let mut product = wide_multiply_usize::multiply(bits, Lim);
        // Two optimizations here:
        // * Rejection occurs with some probability less than 1/2, and for reasonable
        //   ranges considerably less (in particular, less than 1/(F+1)), so
        //   ABSL_PREDICT_FALSE is apt.
        // * `Lim` is an overestimate of `threshold`, and doesn't require a divide.
        if wide_multiply_usize::lo(product) < Lim {
            // This quantity is exactly equal to `2^N % Lim`, but does not require high
            // precision calculations: `2^N % Lim` is congruent to `(2^N - Lim) % Lim`.
            // Ideally this could be expressed simply as `-X` rather than `2^N - X`, but
            // for types smaller than int, this calculation is incorrect due to integer
            // promotion rules.
            let threshold: usize = rt::rem(usize::MAX.wrapping_sub(Lim).wrapping_add(1), Lim);
            while wide_multiply_usize::lo(product) < threshold {
                bits = FastUniformBits::call_FuzzingMockStream(&raw mut fast_bits, g);
                product = wide_multiply_usize::multiply(bits, Lim);
            }
        }
        wide_multiply_usize::hi(product)
    }
}

impl uniform_int_distribution_isize {
    pub unsafe fn Generate_FuzzingMockStream(this: *mut Self, g: *mut FuzzingMockStream, R: usize) -> usize {
        let mut fast_bits = rt::room!(FastUniformBits);
        let mut bits = FastUniformBits::call_FuzzingMockStream(&raw mut fast_bits, g);
        let Lim: usize = R.wrapping_add(1);
        if (R & Lim) == 0 {
            // If the interval's length is a power of two range, just take the low bits.
            return bits & R;
        }
        let mut product = wide_multiply_usize::multiply(bits, Lim);
        // Two optimizations here:
        // * Rejection occurs with some probability less than 1/2, and for reasonable
        //   ranges considerably less (in particular, less than 1/(F+1)), so
        //   ABSL_PREDICT_FALSE is apt.
        // * `Lim` is an overestimate of `threshold`, and doesn't require a divide.
        if wide_multiply_usize::lo(product) < Lim {
            // This quantity is exactly equal to `2^N % Lim`, but does not require high
            // precision calculations: `2^N % Lim` is congruent to `(2^N - Lim) % Lim`.
            // Ideally this could be expressed simply as `-X` rather than `2^N - X`, but
            // for types smaller than int, this calculation is incorrect due to integer
            // promotion rules.
            let threshold: usize = rt::rem(usize::MAX.wrapping_sub(Lim).wrapping_add(1), Lim);
            while wide_multiply_usize::lo(product) < threshold {
                bits = FastUniformBits::call_FuzzingMockStream(&raw mut fast_bits, g);
                product = wide_multiply_usize::multiply(bits, Lim);
            }
        }
        wide_multiply_usize::hi(product)
    }
}

impl uniform_int_distribution_i16 {
    pub unsafe fn Generate_FuzzingMockStream(this: *mut Self, g: *mut FuzzingMockStream, R: u16) -> u16 {
        let mut fast_bits = rt::room!(FastUniformBits_u16);
        let mut bits = FastUniformBits_u16::call_FuzzingMockStream(&raw mut fast_bits, g);
        let Lim: u16 = R.wrapping_add(1);
        if (R & Lim) == 0 {
            // If the interval's length is a power of two range, just take the low bits.
            return bits & R;
        }
        let mut product = wide_multiply_u16::multiply(bits, Lim);
        // Two optimizations here:
        // * Rejection occurs with some probability less than 1/2, and for reasonable
        //   ranges considerably less (in particular, less than 1/(F+1)), so
        //   ABSL_PREDICT_FALSE is apt.
        // * `Lim` is an overestimate of `threshold`, and doesn't require a divide.
        if wide_multiply_u16::lo(product) < Lim {
            // This quantity is exactly equal to `2^N % Lim`, but does not require high
            // precision calculations: `2^N % Lim` is congruent to `(2^N - Lim) % Lim`.
            // Ideally this could be expressed simply as `-X` rather than `2^N - X`, but
            // for types smaller than int, this calculation is incorrect due to integer
            // promotion rules.
            let threshold = rt::rem((u16::MAX as i32).wrapping_sub(Lim as i32).wrapping_add(1), Lim as i32) as u16;
            while wide_multiply_u16::lo(product) < threshold {
                bits = FastUniformBits_u16::call_FuzzingMockStream(&raw mut fast_bits, g);
                product = wide_multiply_u16::multiply(bits, Lim);
            }
        }
        wide_multiply_u16::hi(product)
    }
}

impl absl_uniform_int_distribution_i8_03651 {
    pub unsafe fn Generate_FuzzingMockStream(this: *mut Self, g: *mut FuzzingMockStream, R: u8) -> u8 {
        let mut fast_bits = rt::room!(FastUniformBits_u8);
        let mut bits = FastUniformBits_u8::call_FuzzingMockStream(&raw mut fast_bits, g);
        let Lim: u8 = R.wrapping_add(1);
        if (R & Lim) == 0 {
            // If the interval's length is a power of two range, just take the low bits.
            return bits & R;
        }
        let mut product = wide_multiply_u8::multiply(bits, Lim);
        // Two optimizations here:
        // * Rejection occurs with some probability less than 1/2, and for reasonable
        //   ranges considerably less (in particular, less than 1/(F+1)), so
        //   ABSL_PREDICT_FALSE is apt.
        // * `Lim` is an overestimate of `threshold`, and doesn't require a divide.
        if wide_multiply_u8::lo(product) < Lim {
            // This quantity is exactly equal to `2^N % Lim`, but does not require high
            // precision calculations: `2^N % Lim` is congruent to `(2^N - Lim) % Lim`.
            // Ideally this could be expressed simply as `-X` rather than `2^N - X`, but
            // for types smaller than int, this calculation is incorrect due to integer
            // promotion rules.
            let threshold = rt::rem((u8::MAX as i32).wrapping_sub(Lim as i32).wrapping_add(1), Lim as i32) as u8;
            while wide_multiply_u8::lo(product) < threshold {
                bits = FastUniformBits_u8::call_FuzzingMockStream(&raw mut fast_bits, g);
                product = wide_multiply_u8::multiply(bits, Lim);
            }
        }
        wide_multiply_u8::hi(product)
    }
}

impl uniform_int_distribution_u8 {
    pub unsafe fn Generate_BitGenRef(this: *mut Self, g: *mut BitGenRef, R: u8) -> u8 {
        let mut fast_bits = rt::room!(FastUniformBits_u8);
        let mut bits = FastUniformBits_u8::call_BitGenRef(&raw mut fast_bits, g);
        let Lim: u8 = R.wrapping_add(1);
        if (R & Lim) == 0 {
            // If the interval's length is a power of two range, just take the low bits.
            return bits & R;
        }
        let mut product = wide_multiply_u8::multiply(bits, Lim);
        // Two optimizations here:
        // * Rejection occurs with some probability less than 1/2, and for reasonable
        //   ranges considerably less (in particular, less than 1/(F+1)), so
        //   ABSL_PREDICT_FALSE is apt.
        // * `Lim` is an overestimate of `threshold`, and doesn't require a divide.
        if wide_multiply_u8::lo(product) < Lim {
            // This quantity is exactly equal to `2^N % Lim`, but does not require high
            // precision calculations: `2^N % Lim` is congruent to `(2^N - Lim) % Lim`.
            // Ideally this could be expressed simply as `-X` rather than `2^N - X`, but
            // for types smaller than int, this calculation is incorrect due to integer
            // promotion rules.
            let threshold = rt::rem((u8::MAX as i32).wrapping_sub(Lim as i32).wrapping_add(1), Lim as i32) as u8;
            while wide_multiply_u8::lo(product) < threshold {
                bits = FastUniformBits_u8::call_BitGenRef(&raw mut fast_bits, g);
                product = wide_multiply_u8::multiply(bits, Lim);
            }
        }
        wide_multiply_u8::hi(product)
    }

    pub unsafe fn Generate_FuzzingMockStream(this: *mut Self, g: *mut FuzzingMockStream, R: u8) -> u8 {
        let mut fast_bits = rt::room!(FastUniformBits_u8);
        let mut bits = FastUniformBits_u8::call_FuzzingMockStream(&raw mut fast_bits, g);
        let Lim: u8 = R.wrapping_add(1);
        if (R & Lim) == 0 {
            // If the interval's length is a power of two range, just take the low bits.
            return bits & R;
        }
        let mut product = wide_multiply_u8::multiply(bits, Lim);
        // Two optimizations here:
        // * Rejection occurs with some probability less than 1/2, and for reasonable
        //   ranges considerably less (in particular, less than 1/(F+1)), so
        //   ABSL_PREDICT_FALSE is apt.
        // * `Lim` is an overestimate of `threshold`, and doesn't require a divide.
        if wide_multiply_u8::lo(product) < Lim {
            // This quantity is exactly equal to `2^N % Lim`, but does not require high
            // precision calculations: `2^N % Lim` is congruent to `(2^N - Lim) % Lim`.
            // Ideally this could be expressed simply as `-X` rather than `2^N - X`, but
            // for types smaller than int, this calculation is incorrect due to integer
            // promotion rules.
            let threshold = rt::rem((u8::MAX as i32).wrapping_sub(Lim as i32).wrapping_add(1), Lim as i32) as u8;
            while wide_multiply_u8::lo(product) < threshold {
                bits = FastUniformBits_u8::call_FuzzingMockStream(&raw mut fast_bits, g);
                product = wide_multiply_u8::multiply(bits, Lim);
            }
        }
        wide_multiply_u8::hi(product)
    }
}

impl uniform_int_distribution_u32 {
    pub unsafe fn Generate_BitGen(this: *mut Self, g: *mut BitGen, R: u32) -> u32 {
        let mut fast_bits = rt::room!(FastUniformBits_u32);
        let mut bits = FastUniformBits_u32::call_BitGen(&raw mut fast_bits, g);
        let Lim: u32 = R.wrapping_add(1);
        if (R & Lim) == 0 {
            // If the interval's length is a power of two range, just take the low bits.
            return bits & R;
        }
        let mut product = wide_multiply_u32::multiply(bits, Lim);
        // Two optimizations here:
        // * Rejection occurs with some probability less than 1/2, and for reasonable
        //   ranges considerably less (in particular, less than 1/(F+1)), so
        //   ABSL_PREDICT_FALSE is apt.
        // * `Lim` is an overestimate of `threshold`, and doesn't require a divide.
        if wide_multiply_u32::lo(product) < Lim {
            // This quantity is exactly equal to `2^N % Lim`, but does not require high
            // precision calculations: `2^N % Lim` is congruent to `(2^N - Lim) % Lim`.
            // Ideally this could be expressed simply as `-X` rather than `2^N - X`, but
            // for types smaller than int, this calculation is incorrect due to integer
            // promotion rules.
            let threshold: u32 = rt::rem(u32::MAX.wrapping_sub(Lim).wrapping_add(1), Lim);
            while wide_multiply_u32::lo(product) < threshold {
                bits = FastUniformBits_u32::call_BitGen(&raw mut fast_bits, g);
                product = wide_multiply_u32::multiply(bits, Lim);
            }
        }
        wide_multiply_u32::hi(product)
    }

    pub unsafe fn Generate_BitGenRef(this: *mut Self, g: *mut BitGenRef, R: u32) -> u32 {
        let mut fast_bits = rt::room!(FastUniformBits_u32);
        let mut bits = FastUniformBits_u32::call_BitGenRef(&raw mut fast_bits, g);
        let Lim: u32 = R.wrapping_add(1);
        if (R & Lim) == 0 {
            // If the interval's length is a power of two range, just take the low bits.
            return bits & R;
        }
        let mut product = wide_multiply_u32::multiply(bits, Lim);
        // Two optimizations here:
        // * Rejection occurs with some probability less than 1/2, and for reasonable
        //   ranges considerably less (in particular, less than 1/(F+1)), so
        //   ABSL_PREDICT_FALSE is apt.
        // * `Lim` is an overestimate of `threshold`, and doesn't require a divide.
        if wide_multiply_u32::lo(product) < Lim {
            // This quantity is exactly equal to `2^N % Lim`, but does not require high
            // precision calculations: `2^N % Lim` is congruent to `(2^N - Lim) % Lim`.
            // Ideally this could be expressed simply as `-X` rather than `2^N - X`, but
            // for types smaller than int, this calculation is incorrect due to integer
            // promotion rules.
            let threshold: u32 = rt::rem(u32::MAX.wrapping_sub(Lim).wrapping_add(1), Lim);
            while wide_multiply_u32::lo(product) < threshold {
                bits = FastUniformBits_u32::call_BitGenRef(&raw mut fast_bits, g);
                product = wide_multiply_u32::multiply(bits, Lim);
            }
        }
        wide_multiply_u32::hi(product)
    }

    pub unsafe fn Generate_FuzzingMockStream(this: *mut Self, g: *mut FuzzingMockStream, R: u32) -> u32 {
        let mut fast_bits = rt::room!(FastUniformBits_u32);
        let mut bits = FastUniformBits_u32::call_FuzzingMockStream(&raw mut fast_bits, g);
        let Lim: u32 = R.wrapping_add(1);
        if (R & Lim) == 0 {
            // If the interval's length is a power of two range, just take the low bits.
            return bits & R;
        }
        let mut product = wide_multiply_u32::multiply(bits, Lim);
        // Two optimizations here:
        // * Rejection occurs with some probability less than 1/2, and for reasonable
        //   ranges considerably less (in particular, less than 1/(F+1)), so
        //   ABSL_PREDICT_FALSE is apt.
        // * `Lim` is an overestimate of `threshold`, and doesn't require a divide.
        if wide_multiply_u32::lo(product) < Lim {
            // This quantity is exactly equal to `2^N % Lim`, but does not require high
            // precision calculations: `2^N % Lim` is congruent to `(2^N - Lim) % Lim`.
            // Ideally this could be expressed simply as `-X` rather than `2^N - X`, but
            // for types smaller than int, this calculation is incorrect due to integer
            // promotion rules.
            let threshold: u32 = rt::rem(u32::MAX.wrapping_sub(Lim).wrapping_add(1), Lim);
            while wide_multiply_u32::lo(product) < threshold {
                bits = FastUniformBits_u32::call_FuzzingMockStream(&raw mut fast_bits, g);
                product = wide_multiply_u32::multiply(bits, Lim);
            }
        }
        wide_multiply_u32::hi(product)
    }
}

impl uniform_int_distribution_u64 {
    pub unsafe fn Generate_FuzzingMockStream(this: *mut Self, g: *mut FuzzingMockStream, R: usize) -> usize {
        let mut fast_bits = rt::room!(FastUniformBits);
        let mut bits = FastUniformBits::call_FuzzingMockStream(&raw mut fast_bits, g);
        let Lim: usize = R.wrapping_add(1);
        if (R & Lim) == 0 {
            // If the interval's length is a power of two range, just take the low bits.
            return bits & R;
        }
        let mut product = wide_multiply_usize::multiply(bits, Lim);
        // Two optimizations here:
        // * Rejection occurs with some probability less than 1/2, and for reasonable
        //   ranges considerably less (in particular, less than 1/(F+1)), so
        //   ABSL_PREDICT_FALSE is apt.
        // * `Lim` is an overestimate of `threshold`, and doesn't require a divide.
        if wide_multiply_usize::lo(product) < Lim {
            // This quantity is exactly equal to `2^N % Lim`, but does not require high
            // precision calculations: `2^N % Lim` is congruent to `(2^N - Lim) % Lim`.
            // Ideally this could be expressed simply as `-X` rather than `2^N - X`, but
            // for types smaller than int, this calculation is incorrect due to integer
            // promotion rules.
            let threshold: usize = rt::rem(usize::MAX.wrapping_sub(Lim).wrapping_add(1), Lim);
            while wide_multiply_usize::lo(product) < threshold {
                bits = FastUniformBits::call_FuzzingMockStream(&raw mut fast_bits, g);
                product = wide_multiply_usize::multiply(bits, Lim);
            }
        }
        wide_multiply_usize::hi(product)
    }
}

impl uniform_int_distribution_usize {
    pub unsafe fn Generate_BitGenRef(this: *mut Self, g: *mut BitGenRef, R: usize) -> usize {
        let mut fast_bits = rt::room!(FastUniformBits);
        let mut bits = FastUniformBits::call_BitGenRef(&raw mut fast_bits, g);
        let Lim: usize = R.wrapping_add(1);
        if (R & Lim) == 0 {
            // If the interval's length is a power of two range, just take the low bits.
            return bits & R;
        }
        let mut product = wide_multiply_usize::multiply(bits, Lim);
        // Two optimizations here:
        // * Rejection occurs with some probability less than 1/2, and for reasonable
        //   ranges considerably less (in particular, less than 1/(F+1)), so
        //   ABSL_PREDICT_FALSE is apt.
        // * `Lim` is an overestimate of `threshold`, and doesn't require a divide.
        if wide_multiply_usize::lo(product) < Lim {
            // This quantity is exactly equal to `2^N % Lim`, but does not require high
            // precision calculations: `2^N % Lim` is congruent to `(2^N - Lim) % Lim`.
            // Ideally this could be expressed simply as `-X` rather than `2^N - X`, but
            // for types smaller than int, this calculation is incorrect due to integer
            // promotion rules.
            let threshold: usize = rt::rem(usize::MAX.wrapping_sub(Lim).wrapping_add(1), Lim);
            while wide_multiply_usize::lo(product) < threshold {
                bits = FastUniformBits::call_BitGenRef(&raw mut fast_bits, g);
                product = wide_multiply_usize::multiply(bits, Lim);
            }
        }
        wide_multiply_usize::hi(product)
    }

    pub unsafe fn Generate_FuzzingMockStream(this: *mut Self, g: *mut FuzzingMockStream, R: usize) -> usize {
        let mut fast_bits = rt::room!(FastUniformBits);
        let mut bits = FastUniformBits::call_FuzzingMockStream(&raw mut fast_bits, g);
        let Lim: usize = R.wrapping_add(1);
        if (R & Lim) == 0 {
            // If the interval's length is a power of two range, just take the low bits.
            return bits & R;
        }
        let mut product = wide_multiply_usize::multiply(bits, Lim);
        // Two optimizations here:
        // * Rejection occurs with some probability less than 1/2, and for reasonable
        //   ranges considerably less (in particular, less than 1/(F+1)), so
        //   ABSL_PREDICT_FALSE is apt.
        // * `Lim` is an overestimate of `threshold`, and doesn't require a divide.
        if wide_multiply_usize::lo(product) < Lim {
            // This quantity is exactly equal to `2^N % Lim`, but does not require high
            // precision calculations: `2^N % Lim` is congruent to `(2^N - Lim) % Lim`.
            // Ideally this could be expressed simply as `-X` rather than `2^N - X`, but
            // for types smaller than int, this calculation is incorrect due to integer
            // promotion rules.
            let threshold: usize = rt::rem(usize::MAX.wrapping_sub(Lim).wrapping_add(1), Lim);
            while wide_multiply_usize::lo(product) < threshold {
                bits = FastUniformBits::call_FuzzingMockStream(&raw mut fast_bits, g);
                product = wide_multiply_usize::multiply(bits, Lim);
            }
        }
        wide_multiply_usize::hi(product)
    }
}

impl uniform_int_distribution_u16 {
    pub unsafe fn Generate_BitGenRef(this: *mut Self, g: *mut BitGenRef, R: u16) -> u16 {
        let mut fast_bits = rt::room!(FastUniformBits_u16);
        let mut bits = FastUniformBits_u16::call_BitGenRef(&raw mut fast_bits, g);
        let Lim: u16 = R.wrapping_add(1);
        if (R & Lim) == 0 {
            // If the interval's length is a power of two range, just take the low bits.
            return bits & R;
        }
        let mut product = wide_multiply_u16::multiply(bits, Lim);
        // Two optimizations here:
        // * Rejection occurs with some probability less than 1/2, and for reasonable
        //   ranges considerably less (in particular, less than 1/(F+1)), so
        //   ABSL_PREDICT_FALSE is apt.
        // * `Lim` is an overestimate of `threshold`, and doesn't require a divide.
        if wide_multiply_u16::lo(product) < Lim {
            // This quantity is exactly equal to `2^N % Lim`, but does not require high
            // precision calculations: `2^N % Lim` is congruent to `(2^N - Lim) % Lim`.
            // Ideally this could be expressed simply as `-X` rather than `2^N - X`, but
            // for types smaller than int, this calculation is incorrect due to integer
            // promotion rules.
            let threshold = rt::rem((u16::MAX as i32).wrapping_sub(Lim as i32).wrapping_add(1), Lim as i32) as u16;
            while wide_multiply_u16::lo(product) < threshold {
                bits = FastUniformBits_u16::call_BitGenRef(&raw mut fast_bits, g);
                product = wide_multiply_u16::multiply(bits, Lim);
            }
        }
        wide_multiply_u16::hi(product)
    }

    pub unsafe fn Generate_FuzzingMockStream(this: *mut Self, g: *mut FuzzingMockStream, R: u16) -> u16 {
        let mut fast_bits = rt::room!(FastUniformBits_u16);
        let mut bits = FastUniformBits_u16::call_FuzzingMockStream(&raw mut fast_bits, g);
        let Lim: u16 = R.wrapping_add(1);
        if (R & Lim) == 0 {
            // If the interval's length is a power of two range, just take the low bits.
            return bits & R;
        }
        let mut product = wide_multiply_u16::multiply(bits, Lim);
        // Two optimizations here:
        // * Rejection occurs with some probability less than 1/2, and for reasonable
        //   ranges considerably less (in particular, less than 1/(F+1)), so
        //   ABSL_PREDICT_FALSE is apt.
        // * `Lim` is an overestimate of `threshold`, and doesn't require a divide.
        if wide_multiply_u16::lo(product) < Lim {
            // This quantity is exactly equal to `2^N % Lim`, but does not require high
            // precision calculations: `2^N % Lim` is congruent to `(2^N - Lim) % Lim`.
            // Ideally this could be expressed simply as `-X` rather than `2^N - X`, but
            // for types smaller than int, this calculation is incorrect due to integer
            // promotion rules.
            let threshold = rt::rem((u16::MAX as i32).wrapping_sub(Lim as i32).wrapping_add(1), Lim as i32) as u16;
            while wide_multiply_u16::lo(product) < threshold {
                bits = FastUniformBits_u16::call_FuzzingMockStream(&raw mut fast_bits, g);
                product = wide_multiply_u16::multiply(bits, Lim);
            }
        }
        wide_multiply_u16::hi(product)
    }
}
