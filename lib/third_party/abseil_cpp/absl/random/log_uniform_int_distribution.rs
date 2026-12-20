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
// From third_party/abseil-cpp/absl/random/log_uniform_int_distribution.h

use crate::imports::log_f64;
use crate::lib::third_party::abseil_cpp::absl::base::macros::HardeningAbort;
use crate::lib::third_party::abseil_cpp::absl::random::internal::traits::{
    BitWidth_u16, BitWidth_u32, BitWidth_u8, BitWidth_usize,
};
use crate::lib::third_party::abseil_cpp::absl::random::uniform_int_distribution::{
    absl_uniform_int_distribution_i8_03651, absl_uniform_int_distribution_i8_e3019, uniform_int_distribution,
    uniform_int_distribution_i16, uniform_int_distribution_i64, uniform_int_distribution_isize,
    uniform_int_distribution_u16, uniform_int_distribution_u32, uniform_int_distribution_u64,
    uniform_int_distribution_u8, uniform_int_distribution_usize,
};
use crate::test_::common::copies::lib::__math::exponential_functions::pow_f64_i32_0;
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;

// log_uniform_int_distribution:
//
// Returns a random variate R in range [min, max] such that
// floor(log(R-min, base)) is uniformly distributed.
// We ensure uniformity by discretization using the
// boundary sets [0, 1, base, base * base, ... min(base*n, max)]
//
#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_log_uniform_int_distribution_i8_b9bb7 {
    pub param_: absl_log_uniform_int_distribution_i8_param_type_c2e7e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct log_uniform_int_distribution {
    pub param_: log_uniform_int_distribution_param_type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct log_uniform_int_distribution_i64 {
    pub param_: log_uniform_int_distribution_i64_param_type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct log_uniform_int_distribution_isize {
    pub param_: log_uniform_int_distribution_isize_param_type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct log_uniform_int_distribution_i16 {
    pub param_: log_uniform_int_distribution_i16_param_type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_log_uniform_int_distribution_i8_58397 {
    pub param_: absl_log_uniform_int_distribution_i8_param_type_18f78,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct log_uniform_int_distribution_u8 {
    pub param_: log_uniform_int_distribution_u8_param_type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct log_uniform_int_distribution_u32 {
    pub param_: log_uniform_int_distribution_u32_param_type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct log_uniform_int_distribution_u64 {
    pub param_: log_uniform_int_distribution_u64_param_type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct log_uniform_int_distribution_usize {
    pub param_: log_uniform_int_distribution_usize_param_type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct log_uniform_int_distribution_u16 {
    pub param_: log_uniform_int_distribution_u16_param_type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_log_uniform_int_distribution_i8_param_type_c2e7e {
    pub min_: i8,
    pub max_: i8,
    pub base_: i8,
    pub range_: u8,
    pub log_range_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct log_uniform_int_distribution_param_type {
    pub min_: i32,
    pub max_: i32,
    pub base_: i32,
    pub range_: u32,
    pub log_range_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct log_uniform_int_distribution_i64_param_type {
    pub min_: i64,
    pub max_: i64,
    pub base_: i64,
    pub range_: usize,
    pub log_range_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct log_uniform_int_distribution_isize_param_type {
    pub min_: isize,
    pub max_: isize,
    pub base_: isize,
    pub range_: usize,
    pub log_range_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct log_uniform_int_distribution_i16_param_type {
    pub min_: i16,
    pub max_: i16,
    pub base_: i16,
    pub range_: u16,
    pub log_range_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_log_uniform_int_distribution_i8_param_type_18f78 {
    pub min_: i8,
    pub max_: i8,
    pub base_: i8,
    pub range_: u8,
    pub log_range_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct log_uniform_int_distribution_u8_param_type {
    pub min_: u8,
    pub max_: u8,
    pub base_: u8,
    pub range_: u8,
    pub log_range_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct log_uniform_int_distribution_u32_param_type {
    pub min_: u32,
    pub max_: u32,
    pub base_: u32,
    pub range_: u32,
    pub log_range_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct log_uniform_int_distribution_u64_param_type {
    pub min_: u64,
    pub max_: u64,
    pub base_: u64,
    pub range_: usize,
    pub log_range_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct log_uniform_int_distribution_usize_param_type {
    pub min_: usize,
    pub max_: usize,
    pub base_: usize,
    pub range_: usize,
    pub log_range_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct log_uniform_int_distribution_u16_param_type {
    pub min_: u16,
    pub max_: u16,
    pub base_: u16,
    pub range_: u16,
    pub log_range_: i32,
}

impl absl_log_uniform_int_distribution_i8_param_type_c2e7e {
    #[inline]
    pub unsafe fn new(min: i8, max: i8, base: i8) -> Self {
        let mut this = Self { min_: min, max_: max, base_: base, range_: 0, log_range_: 0 };
        this.range_ = (this.max_ as u8).wrapping_sub(this.min_ as u8);
        if this.max_ < this.min_ {
            HardeningAbort();
        }
        if this.base_ <= 1 {
            HardeningAbort();
        }
        if this.base_ == 2 {
            // Determine where the first set bit is on range(), giving a log2(range)
            // value which can be used to construct bounds.
            this.log_range_ = BitWidth_u8(this.range()).min(8);
        } else if this.base_ > 2 {
            // An out-of-contract base_ (<= 1) skips this branch entirely so that
            // no floating-point undefined behavior is reached.
            //
            // NOTE: Computing the logN(x) introduces error from 2 sources:
            // 1. Conversion of int to double loses precision for values >=
            // 2^53, which may cause some log() computations to operate on
            // different values.
            // 2. The error introduced by the division will cause the result
            // to differ from the expected value.
            //
            // Thus a result which should equal K may equal K +/- epsilon,
            // which can eliminate some values depending on where the bounds fall.
            let inv_log_base: f64 = 1.0 / log_f64(this.base_ as f64);
            let log_range = log_f64(this.range() as f64 + 0.5);
            this.log_range_ = rt::f64_to_i32(rt::math::ceil(inv_log_base * log_range));
        }
        this
    }
}

impl log_uniform_int_distribution_param_type {
    #[inline]
    pub unsafe fn new(min: i32, max: i32, base: i32) -> Self {
        let mut this = Self { min_: min, max_: max, base_: base, range_: 0, log_range_: 0 };
        this.range_ = (this.max_ as u32).wrapping_sub(this.min_ as u32);
        if this.max_ < this.min_ {
            HardeningAbort();
        }
        if this.base_ <= 1 {
            HardeningAbort();
        }
        if this.base_ == 2 {
            // Determine where the first set bit is on range(), giving a log2(range)
            // value which can be used to construct bounds.
            this.log_range_ = BitWidth_u32(Self::range(&raw const this)).min(32);
        } else if this.base_ > 2 {
            // An out-of-contract base_ (<= 1) skips this branch entirely so that
            // no floating-point undefined behavior is reached.
            //
            // NOTE: Computing the logN(x) introduces error from 2 sources:
            // 1. Conversion of int to double loses precision for values >=
            // 2^53, which may cause some log() computations to operate on
            // different values.
            // 2. The error introduced by the division will cause the result
            // to differ from the expected value.
            //
            // Thus a result which should equal K may equal K +/- epsilon,
            // which can eliminate some values depending on where the bounds fall.
            let inv_log_base: f64 = 1.0 / log_f64(this.base_ as f64);
            let log_range = log_f64(Self::range(&raw const this) as f64 + 0.5);
            this.log_range_ = rt::f64_to_i32(rt::math::ceil(inv_log_base * log_range));
        }
        this
    }
}

impl log_uniform_int_distribution_i64_param_type {
    #[inline]
    pub unsafe fn new(min: i64, max: i64, base: i64) -> Self {
        let mut this = Self { min_: min, max_: max, base_: base, range_: 0, log_range_: 0 };
        this.range_ = (this.max_ as usize).wrapping_sub(this.min_ as usize);
        if this.max_ < this.min_ {
            HardeningAbort();
        }
        if this.base_ <= 1 {
            HardeningAbort();
        }
        if this.base_ == 2 {
            // Determine where the first set bit is on range(), giving a log2(range)
            // value which can be used to construct bounds.
            this.log_range_ = BitWidth_usize(Self::range(&raw const this)).min(64);
        } else if this.base_ > 2 {
            // An out-of-contract base_ (<= 1) skips this branch entirely so that
            // no floating-point undefined behavior is reached.
            //
            // NOTE: Computing the logN(x) introduces error from 2 sources:
            // 1. Conversion of int to double loses precision for values >=
            // 2^53, which may cause some log() computations to operate on
            // different values.
            // 2. The error introduced by the division will cause the result
            // to differ from the expected value.
            //
            // Thus a result which should equal K may equal K +/- epsilon,
            // which can eliminate some values depending on where the bounds fall.
            let inv_log_base: f64 = 1.0 / log_f64(this.base_ as f64);
            let log_range = log_f64(Self::range(&raw const this) as f64 + 0.5);
            this.log_range_ = rt::f64_to_i32(rt::math::ceil(inv_log_base * log_range));
        }
        this
    }
}

impl log_uniform_int_distribution_isize_param_type {
    #[inline]
    pub unsafe fn new(min: isize, max: isize, base: isize) -> Self {
        let mut this = Self { min_: min, max_: max, base_: base, range_: 0, log_range_: 0 };
        this.range_ = (this.max_ as usize).wrapping_sub(this.min_ as usize);
        if this.max_ < this.min_ {
            HardeningAbort();
        }
        if this.base_ <= 1 {
            HardeningAbort();
        }
        if this.base_ == 2 {
            // Determine where the first set bit is on range(), giving a log2(range)
            // value which can be used to construct bounds.
            this.log_range_ = BitWidth_usize(Self::range(&raw const this)).min(64);
        } else if this.base_ > 2 {
            // An out-of-contract base_ (<= 1) skips this branch entirely so that
            // no floating-point undefined behavior is reached.
            //
            // NOTE: Computing the logN(x) introduces error from 2 sources:
            // 1. Conversion of int to double loses precision for values >=
            // 2^53, which may cause some log() computations to operate on
            // different values.
            // 2. The error introduced by the division will cause the result
            // to differ from the expected value.
            //
            // Thus a result which should equal K may equal K +/- epsilon,
            // which can eliminate some values depending on where the bounds fall.
            let inv_log_base: f64 = 1.0 / log_f64(this.base_ as f64);
            let log_range = log_f64(Self::range(&raw const this) as f64 + 0.5);
            this.log_range_ = rt::f64_to_i32(rt::math::ceil(inv_log_base * log_range));
        }
        this
    }
}

impl log_uniform_int_distribution_i16_param_type {
    #[inline]
    pub unsafe fn new(min: i16, max: i16, base: i16) -> Self {
        let mut this = Self { min_: min, max_: max, base_: base, range_: 0, log_range_: 0 };
        this.range_ = (this.max_ as u16).wrapping_sub(this.min_ as u16);
        if this.max_ < this.min_ {
            HardeningAbort();
        }
        if this.base_ <= 1 {
            HardeningAbort();
        }
        if this.base_ == 2 {
            // Determine where the first set bit is on range(), giving a log2(range)
            // value which can be used to construct bounds.
            this.log_range_ = BitWidth_u16(this.range()).min(16);
        } else if this.base_ > 2 {
            // An out-of-contract base_ (<= 1) skips this branch entirely so that
            // no floating-point undefined behavior is reached.
            //
            // NOTE: Computing the logN(x) introduces error from 2 sources:
            // 1. Conversion of int to double loses precision for values >=
            // 2^53, which may cause some log() computations to operate on
            // different values.
            // 2. The error introduced by the division will cause the result
            // to differ from the expected value.
            //
            // Thus a result which should equal K may equal K +/- epsilon,
            // which can eliminate some values depending on where the bounds fall.
            let inv_log_base: f64 = 1.0 / log_f64(this.base_ as f64);
            let log_range = log_f64(this.range() as f64 + 0.5);
            this.log_range_ = rt::f64_to_i32(rt::math::ceil(inv_log_base * log_range));
        }
        this
    }
}

impl absl_log_uniform_int_distribution_i8_param_type_18f78 {
    #[inline]
    pub unsafe fn new(min: i8, max: i8, base: i8) -> Self {
        let mut this = Self { min_: min, max_: max, base_: base, range_: 0, log_range_: 0 };
        this.range_ = (this.max_ as u8).wrapping_sub(this.min_ as u8);
        if this.max_ < this.min_ {
            HardeningAbort();
        }
        if this.base_ <= 1 {
            HardeningAbort();
        }
        if this.base_ == 2 {
            // Determine where the first set bit is on range(), giving a log2(range)
            // value which can be used to construct bounds.
            this.log_range_ = BitWidth_u8(this.range()).min(8);
        } else if this.base_ > 2 {
            // An out-of-contract base_ (<= 1) skips this branch entirely so that
            // no floating-point undefined behavior is reached.
            //
            // NOTE: Computing the logN(x) introduces error from 2 sources:
            // 1. Conversion of int to double loses precision for values >=
            // 2^53, which may cause some log() computations to operate on
            // different values.
            // 2. The error introduced by the division will cause the result
            // to differ from the expected value.
            //
            // Thus a result which should equal K may equal K +/- epsilon,
            // which can eliminate some values depending on where the bounds fall.
            let inv_log_base: f64 = 1.0 / log_f64(this.base_ as f64);
            let log_range = log_f64(this.range() as f64 + 0.5);
            this.log_range_ = rt::f64_to_i32(rt::math::ceil(inv_log_base * log_range));
        }
        this
    }
}

impl log_uniform_int_distribution_u8_param_type {
    #[inline]
    pub unsafe fn new(min: u8, max: u8, base: u8) -> Self {
        let mut this = Self { min_: min, max_: max, base_: base, range_: 0, log_range_: 0 };
        this.range_ = this.max_.wrapping_sub(this.min_);
        if this.max_ < this.min_ {
            HardeningAbort();
        }
        if this.base_ <= 1 {
            HardeningAbort();
        }
        if this.base_ == 2 {
            // Determine where the first set bit is on range(), giving a log2(range)
            // value which can be used to construct bounds.
            this.log_range_ = BitWidth_u8(this.range()).min(8);
        } else if this.base_ > 2 {
            // An out-of-contract base_ (<= 1) skips this branch entirely so that
            // no floating-point undefined behavior is reached.
            //
            // NOTE: Computing the logN(x) introduces error from 2 sources:
            // 1. Conversion of int to double loses precision for values >=
            // 2^53, which may cause some log() computations to operate on
            // different values.
            // 2. The error introduced by the division will cause the result
            // to differ from the expected value.
            //
            // Thus a result which should equal K may equal K +/- epsilon,
            // which can eliminate some values depending on where the bounds fall.
            let inv_log_base: f64 = 1.0 / log_f64(this.base_ as f64);
            let log_range = log_f64(this.range() as f64 + 0.5);
            this.log_range_ = rt::f64_to_i32(rt::math::ceil(inv_log_base * log_range));
        }
        this
    }
}

impl log_uniform_int_distribution_u32_param_type {
    #[inline]
    pub unsafe fn new(min: u32, max: u32, base: u32) -> Self {
        let mut this = Self { min_: min, max_: max, base_: base, range_: 0, log_range_: 0 };
        this.range_ = this.max_.wrapping_sub(this.min_);
        if this.max_ < this.min_ {
            HardeningAbort();
        }
        if this.base_ <= 1 {
            HardeningAbort();
        }
        if this.base_ == 2 {
            // Determine where the first set bit is on range(), giving a log2(range)
            // value which can be used to construct bounds.
            this.log_range_ = BitWidth_u32(Self::range(&raw const this)).min(32);
        } else if this.base_ > 2 {
            // An out-of-contract base_ (<= 1) skips this branch entirely so that
            // no floating-point undefined behavior is reached.
            //
            // NOTE: Computing the logN(x) introduces error from 2 sources:
            // 1. Conversion of int to double loses precision for values >=
            // 2^53, which may cause some log() computations to operate on
            // different values.
            // 2. The error introduced by the division will cause the result
            // to differ from the expected value.
            //
            // Thus a result which should equal K may equal K +/- epsilon,
            // which can eliminate some values depending on where the bounds fall.
            let inv_log_base: f64 = 1.0 / log_f64(this.base_ as f64);
            let log_range = log_f64(Self::range(&raw const this) as f64 + 0.5);
            this.log_range_ = rt::f64_to_i32(rt::math::ceil(inv_log_base * log_range));
        }
        this
    }
}

impl log_uniform_int_distribution_u64_param_type {
    #[inline]
    pub unsafe fn new(min: u64, max: u64, base: u64) -> Self {
        let mut this = Self { min_: min, max_: max, base_: base, range_: 0, log_range_: 0 };
        this.range_ = (this.max_ as usize).wrapping_sub(this.min_ as usize);
        if this.max_ < this.min_ {
            HardeningAbort();
        }
        if this.base_ <= 1 {
            HardeningAbort();
        }
        if this.base_ == 2 {
            // Determine where the first set bit is on range(), giving a log2(range)
            // value which can be used to construct bounds.
            this.log_range_ = BitWidth_usize(Self::range(&raw const this)).min(64);
        } else if this.base_ > 2 {
            // An out-of-contract base_ (<= 1) skips this branch entirely so that
            // no floating-point undefined behavior is reached.
            //
            // NOTE: Computing the logN(x) introduces error from 2 sources:
            // 1. Conversion of int to double loses precision for values >=
            // 2^53, which may cause some log() computations to operate on
            // different values.
            // 2. The error introduced by the division will cause the result
            // to differ from the expected value.
            //
            // Thus a result which should equal K may equal K +/- epsilon,
            // which can eliminate some values depending on where the bounds fall.
            let inv_log_base: f64 = 1.0 / log_f64(this.base_ as f64);
            let log_range = log_f64(Self::range(&raw const this) as f64 + 0.5);
            this.log_range_ = rt::f64_to_i32(rt::math::ceil(inv_log_base * log_range));
        }
        this
    }
}

impl log_uniform_int_distribution_usize_param_type {
    #[inline]
    pub unsafe fn new(min: usize, max: usize, base: usize) -> Self {
        let mut this = Self { min_: min, max_: max, base_: base, range_: 0, log_range_: 0 };
        this.range_ = this.max_.wrapping_sub(this.min_);
        if this.max_ < this.min_ {
            HardeningAbort();
        }
        if this.base_ <= 1 {
            HardeningAbort();
        }
        if this.base_ == 2 {
            // Determine where the first set bit is on range(), giving a log2(range)
            // value which can be used to construct bounds.
            this.log_range_ = BitWidth_usize(Self::range(&raw const this)).min(64);
        } else if this.base_ > 2 {
            // An out-of-contract base_ (<= 1) skips this branch entirely so that
            // no floating-point undefined behavior is reached.
            //
            // NOTE: Computing the logN(x) introduces error from 2 sources:
            // 1. Conversion of int to double loses precision for values >=
            // 2^53, which may cause some log() computations to operate on
            // different values.
            // 2. The error introduced by the division will cause the result
            // to differ from the expected value.
            //
            // Thus a result which should equal K may equal K +/- epsilon,
            // which can eliminate some values depending on where the bounds fall.
            let inv_log_base: f64 = 1.0 / log_f64(this.base_ as f64);
            let log_range = log_f64(Self::range(&raw const this) as f64 + 0.5);
            this.log_range_ = rt::f64_to_i32(rt::math::ceil(inv_log_base * log_range));
        }
        this
    }
}

impl log_uniform_int_distribution_u16_param_type {
    #[inline]
    pub unsafe fn new(min: u16, max: u16, base: u16) -> Self {
        let mut this = Self { min_: min, max_: max, base_: base, range_: 0, log_range_: 0 };
        this.range_ = this.max_.wrapping_sub(this.min_);
        if this.max_ < this.min_ {
            HardeningAbort();
        }
        if this.base_ <= 1 {
            HardeningAbort();
        }
        if this.base_ == 2 {
            // Determine where the first set bit is on range(), giving a log2(range)
            // value which can be used to construct bounds.
            this.log_range_ = BitWidth_u16(this.range()).min(16);
        } else if this.base_ > 2 {
            // An out-of-contract base_ (<= 1) skips this branch entirely so that
            // no floating-point undefined behavior is reached.
            //
            // NOTE: Computing the logN(x) introduces error from 2 sources:
            // 1. Conversion of int to double loses precision for values >=
            // 2^53, which may cause some log() computations to operate on
            // different values.
            // 2. The error introduced by the division will cause the result
            // to differ from the expected value.
            //
            // Thus a result which should equal K may equal K +/- epsilon,
            // which can eliminate some values depending on where the bounds fall.
            let inv_log_base: f64 = 1.0 / log_f64(this.base_ as f64);
            let log_range = log_f64(this.range() as f64 + 0.5);
            this.log_range_ = rt::f64_to_i32(rt::math::ceil(inv_log_base * log_range));
        }
        this
    }
}

impl absl_log_uniform_int_distribution_i8_param_type_c2e7e {
    #[inline]
    pub unsafe fn min(self) -> i8 { self.min_ }
}

impl log_uniform_int_distribution_param_type {
    #[inline]
    pub unsafe fn min(this: *const Self) -> i32 { (*this).min_ }
}

impl log_uniform_int_distribution_i64_param_type {
    #[inline]
    pub unsafe fn min(this: *const Self) -> i64 { (*this).min_ }
}

impl log_uniform_int_distribution_isize_param_type {
    #[inline]
    pub unsafe fn min(this: *const Self) -> isize { (*this).min_ }
}

impl log_uniform_int_distribution_i16_param_type {
    #[inline]
    pub unsafe fn min(self) -> i16 { self.min_ }
}

impl absl_log_uniform_int_distribution_i8_param_type_18f78 {
    #[inline]
    pub unsafe fn min(self) -> i8 { self.min_ }
}

impl log_uniform_int_distribution_u8_param_type {
    #[inline]
    pub unsafe fn min(self) -> u8 { self.min_ }
}

impl log_uniform_int_distribution_u32_param_type {
    #[inline]
    pub unsafe fn min(this: *const Self) -> u32 { (*this).min_ }
}

impl log_uniform_int_distribution_u64_param_type {
    #[inline]
    pub unsafe fn min(this: *const Self) -> u64 { (*this).min_ }
}

impl log_uniform_int_distribution_usize_param_type {
    #[inline]
    pub unsafe fn min(this: *const Self) -> usize { (*this).min_ }
}

impl log_uniform_int_distribution_u16_param_type {
    #[inline]
    pub unsafe fn min(self) -> u16 { self.min_ }
}

impl absl_log_uniform_int_distribution_i8_param_type_c2e7e {
    #[inline]
    pub unsafe fn base(self) -> i8 { self.base_ }
}

impl log_uniform_int_distribution_param_type {
    #[inline]
    pub unsafe fn base(this: *const Self) -> i32 { (*this).base_ }
}

impl log_uniform_int_distribution_i64_param_type {
    #[inline]
    pub unsafe fn base(this: *const Self) -> i64 { (*this).base_ }
}

impl log_uniform_int_distribution_isize_param_type {
    #[inline]
    pub unsafe fn base(this: *const Self) -> isize { (*this).base_ }
}

impl log_uniform_int_distribution_i16_param_type {
    #[inline]
    pub unsafe fn base(self) -> i16 { self.base_ }
}

impl absl_log_uniform_int_distribution_i8_param_type_18f78 {
    #[inline]
    pub unsafe fn base(self) -> i8 { self.base_ }
}

impl log_uniform_int_distribution_u8_param_type {
    #[inline]
    pub unsafe fn base(self) -> u8 { self.base_ }
}

impl log_uniform_int_distribution_u32_param_type {
    #[inline]
    pub unsafe fn base(this: *const Self) -> u32 { (*this).base_ }
}

impl log_uniform_int_distribution_u64_param_type {
    #[inline]
    pub unsafe fn base(this: *const Self) -> u64 { (*this).base_ }
}

impl log_uniform_int_distribution_usize_param_type {
    #[inline]
    pub unsafe fn base(this: *const Self) -> usize { (*this).base_ }
}

impl log_uniform_int_distribution_u16_param_type {
    #[inline]
    pub unsafe fn base(self) -> u16 { self.base_ }
}

impl absl_log_uniform_int_distribution_i8_param_type_c2e7e {
    #[inline]
    pub unsafe fn log_range(self) -> i32 { self.log_range_ }
}

impl log_uniform_int_distribution_param_type {
    #[inline]
    pub unsafe fn log_range(this: *const Self) -> i32 { (*this).log_range_ }
}

impl log_uniform_int_distribution_i64_param_type {
    #[inline]
    pub unsafe fn log_range(this: *const Self) -> i32 { (*this).log_range_ }
}

impl log_uniform_int_distribution_isize_param_type {
    #[inline]
    pub unsafe fn log_range(this: *const Self) -> i32 { (*this).log_range_ }
}

impl log_uniform_int_distribution_i16_param_type {
    #[inline]
    pub unsafe fn log_range(self) -> i32 { self.log_range_ }
}

impl absl_log_uniform_int_distribution_i8_param_type_18f78 {
    #[inline]
    pub unsafe fn log_range(self) -> i32 { self.log_range_ }
}

impl log_uniform_int_distribution_u8_param_type {
    #[inline]
    pub unsafe fn log_range(self) -> i32 { self.log_range_ }
}

impl log_uniform_int_distribution_u32_param_type {
    #[inline]
    pub unsafe fn log_range(this: *const Self) -> i32 { (*this).log_range_ }
}

impl log_uniform_int_distribution_u64_param_type {
    #[inline]
    pub unsafe fn log_range(this: *const Self) -> i32 { (*this).log_range_ }
}

impl log_uniform_int_distribution_usize_param_type {
    #[inline]
    pub unsafe fn log_range(this: *const Self) -> i32 { (*this).log_range_ }
}

impl log_uniform_int_distribution_u16_param_type {
    #[inline]
    pub unsafe fn log_range(self) -> i32 { self.log_range_ }
}

impl absl_log_uniform_int_distribution_i8_param_type_c2e7e {
    #[inline]
    pub unsafe fn range(self) -> u8 { self.range_ }
}

impl log_uniform_int_distribution_param_type {
    #[inline]
    pub unsafe fn range(this: *const Self) -> u32 { (*this).range_ }
}

impl log_uniform_int_distribution_i64_param_type {
    #[inline]
    pub unsafe fn range(this: *const Self) -> usize { (*this).range_ }
}

impl log_uniform_int_distribution_isize_param_type {
    #[inline]
    pub unsafe fn range(this: *const Self) -> usize { (*this).range_ }
}

impl log_uniform_int_distribution_i16_param_type {
    #[inline]
    pub unsafe fn range(self) -> u16 { self.range_ }
}

impl absl_log_uniform_int_distribution_i8_param_type_18f78 {
    #[inline]
    pub unsafe fn range(self) -> u8 { self.range_ }
}

impl log_uniform_int_distribution_u8_param_type {
    #[inline]
    pub unsafe fn range(self) -> u8 { self.range_ }
}

impl log_uniform_int_distribution_u32_param_type {
    #[inline]
    pub unsafe fn range(this: *const Self) -> u32 { (*this).range_ }
}

impl log_uniform_int_distribution_u64_param_type {
    #[inline]
    pub unsafe fn range(this: *const Self) -> usize { (*this).range_ }
}

impl log_uniform_int_distribution_usize_param_type {
    #[inline]
    pub unsafe fn range(this: *const Self) -> usize { (*this).range_ }
}

impl log_uniform_int_distribution_u16_param_type {
    #[inline]
    pub unsafe fn range(self) -> u16 { self.range_ }
}

impl absl_log_uniform_int_distribution_i8_b9bb7 {
    #[inline]
    pub unsafe fn new(min: i8, max: i8, base: i8) -> Self {
        Self { param_: absl_log_uniform_int_distribution_i8_param_type_c2e7e::new(min, max, base) }
    }
}

impl log_uniform_int_distribution {
    #[inline]
    pub unsafe fn new(min: i32, max: i32, base: i32) -> Self {
        Self { param_: log_uniform_int_distribution_param_type::new(min, max, base) }
    }
}

impl log_uniform_int_distribution_i64 {
    #[inline]
    pub unsafe fn new(min: i64, max: i64, base: i64) -> Self {
        Self { param_: log_uniform_int_distribution_i64_param_type::new(min, max, base) }
    }
}

impl log_uniform_int_distribution_isize {
    #[inline]
    pub unsafe fn new(min: isize, max: isize, base: isize) -> Self {
        Self { param_: log_uniform_int_distribution_isize_param_type::new(min, max, base) }
    }
}

impl log_uniform_int_distribution_i16 {
    #[inline]
    pub unsafe fn new(min: i16, max: i16, base: i16) -> Self {
        Self { param_: log_uniform_int_distribution_i16_param_type::new(min, max, base) }
    }
}

impl absl_log_uniform_int_distribution_i8_58397 {
    #[inline]
    pub unsafe fn new(min: i8, max: i8, base: i8) -> Self {
        Self { param_: absl_log_uniform_int_distribution_i8_param_type_18f78::new(min, max, base) }
    }
}

impl log_uniform_int_distribution_u8 {
    #[inline]
    pub unsafe fn new(min: u8, max: u8, base: u8) -> Self {
        Self { param_: log_uniform_int_distribution_u8_param_type::new(min, max, base) }
    }
}

impl log_uniform_int_distribution_u32 {
    #[inline]
    pub unsafe fn new(min: u32, max: u32, base: u32) -> Self {
        Self { param_: log_uniform_int_distribution_u32_param_type::new(min, max, base) }
    }
}

impl log_uniform_int_distribution_u64 {
    #[inline]
    pub unsafe fn new(min: u64, max: u64, base: u64) -> Self {
        Self { param_: log_uniform_int_distribution_u64_param_type::new(min, max, base) }
    }
}

impl log_uniform_int_distribution_usize {
    #[inline]
    pub unsafe fn new(min: usize, max: usize, base: usize) -> Self {
        Self { param_: log_uniform_int_distribution_usize_param_type::new(min, max, base) }
    }
}

impl log_uniform_int_distribution_u16 {
    #[inline]
    pub unsafe fn new(min: u16, max: u16, base: u16) -> Self {
        Self { param_: log_uniform_int_distribution_u16_param_type::new(min, max, base) }
    }
}

impl absl_log_uniform_int_distribution_i8_b9bb7 {
    // generating functions
    #[inline]
    pub unsafe fn call_FuzzingMockStream(this: *mut Self, g: *mut FuzzingMockStream) -> i8 {
        Self::call_FuzzingMockStream_param_type_ref(this, g, &raw const (*this).param_)
    }
}

impl log_uniform_int_distribution {
    #[inline]
    pub unsafe fn call_FuzzingMockStream(this: *mut Self, g: *mut FuzzingMockStream) -> i32 {
        Self::call_FuzzingMockStream_param_type_ref(this, g, &raw const (*this).param_)
    }
}

impl log_uniform_int_distribution_i64 {
    #[inline]
    pub unsafe fn call_FuzzingMockStream(this: *mut Self, g: *mut FuzzingMockStream) -> i64 {
        Self::call_FuzzingMockStream_param_type_ref(this, g, &raw const (*this).param_)
    }
}

impl log_uniform_int_distribution_isize {
    #[inline]
    pub unsafe fn call_FuzzingMockStream(this: *mut Self, g: *mut FuzzingMockStream) -> isize {
        Self::call_FuzzingMockStream_param_type_ref(this, g, &raw const (*this).param_)
    }
}

impl log_uniform_int_distribution_i16 {
    #[inline]
    pub unsafe fn call_FuzzingMockStream(this: *mut Self, g: *mut FuzzingMockStream) -> i16 {
        Self::call_FuzzingMockStream_param_type_ref(this, g, &raw const (*this).param_)
    }
}

impl absl_log_uniform_int_distribution_i8_58397 {
    #[inline]
    pub unsafe fn call_FuzzingMockStream(this: *mut Self, g: *mut FuzzingMockStream) -> i8 {
        Self::call_FuzzingMockStream_param_type_ref(this, g, &raw const (*this).param_)
    }
}

impl log_uniform_int_distribution_u8 {
    #[inline]
    pub unsafe fn call_FuzzingMockStream(this: *mut Self, g: *mut FuzzingMockStream) -> u8 {
        Self::call_FuzzingMockStream_param_type_ref(this, g, &raw const (*this).param_)
    }
}

impl log_uniform_int_distribution_u32 {
    #[inline]
    pub unsafe fn call_FuzzingMockStream(this: *mut Self, g: *mut FuzzingMockStream) -> u32 {
        Self::call_FuzzingMockStream_param_type_ref(this, g, &raw const (*this).param_)
    }
}

impl log_uniform_int_distribution_u64 {
    #[inline]
    pub unsafe fn call_FuzzingMockStream(this: *mut Self, g: *mut FuzzingMockStream) -> u64 {
        Self::call_FuzzingMockStream_param_type_ref(this, g, &raw const (*this).param_)
    }
}

impl log_uniform_int_distribution_usize {
    #[inline]
    pub unsafe fn call_FuzzingMockStream(this: *mut Self, g: *mut FuzzingMockStream) -> usize {
        Self::call_FuzzingMockStream_param_type_ref(this, g, &raw const (*this).param_)
    }
}

impl log_uniform_int_distribution_u16 {
    #[inline]
    pub unsafe fn call_FuzzingMockStream(this: *mut Self, g: *mut FuzzingMockStream) -> u16 {
        Self::call_FuzzingMockStream_param_type_ref(this, g, &raw const (*this).param_)
    }
}

impl absl_log_uniform_int_distribution_i8_b9bb7 {
    #[inline]
    pub unsafe fn call_FuzzingMockStream_param_type_ref(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const absl_log_uniform_int_distribution_i8_param_type_c2e7e,
    ) -> i8 {
        (*p).min().wrapping_add(Self::Generate_FuzzingMockStream(this, g, p) as i8)
    }
}

impl log_uniform_int_distribution {
    #[inline]
    pub unsafe fn call_FuzzingMockStream_param_type_ref(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type,
    ) -> i32 {
        (log_uniform_int_distribution_param_type::min(p) as u32)
            .wrapping_add(Self::Generate_FuzzingMockStream(this, g, p)) as i32
    }
}

impl log_uniform_int_distribution_i64 {
    #[inline]
    pub unsafe fn call_FuzzingMockStream_param_type_ref(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_i64_param_type,
    ) -> i64 {
        (log_uniform_int_distribution_i64_param_type::min(p) as u64)
            .wrapping_add(Self::Generate_FuzzingMockStream(this, g, p) as u64) as i64
    }
}

impl log_uniform_int_distribution_isize {
    #[inline]
    pub unsafe fn call_FuzzingMockStream_param_type_ref(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_isize_param_type,
    ) -> isize {
        (log_uniform_int_distribution_isize_param_type::min(p) as usize)
            .wrapping_add(Self::Generate_FuzzingMockStream(this, g, p)) as isize
    }
}

impl log_uniform_int_distribution_i16 {
    #[inline]
    pub unsafe fn call_FuzzingMockStream_param_type_ref(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_i16_param_type,
    ) -> i16 {
        (*p).min().wrapping_add(Self::Generate_FuzzingMockStream(this, g, p) as i16)
    }
}

impl absl_log_uniform_int_distribution_i8_58397 {
    #[inline]
    pub unsafe fn call_FuzzingMockStream_param_type_ref(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const absl_log_uniform_int_distribution_i8_param_type_18f78,
    ) -> i8 {
        (*p).min().wrapping_add(Self::Generate_FuzzingMockStream(this, g, p) as i8)
    }
}

impl log_uniform_int_distribution_u8 {
    #[inline]
    pub unsafe fn call_FuzzingMockStream_param_type_ref(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_u8_param_type,
    ) -> u8 {
        (*p).min().wrapping_add(Self::Generate_FuzzingMockStream(this, g, p))
    }
}

impl log_uniform_int_distribution_u32 {
    #[inline]
    pub unsafe fn call_FuzzingMockStream_param_type_ref(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_u32_param_type,
    ) -> u32 {
        log_uniform_int_distribution_u32_param_type::min(p).wrapping_add(Self::Generate_FuzzingMockStream(this, g, p))
    }
}

impl log_uniform_int_distribution_u64 {
    #[inline]
    pub unsafe fn call_FuzzingMockStream_param_type_ref(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_u64_param_type,
    ) -> u64 {
        log_uniform_int_distribution_u64_param_type::min(p)
            .wrapping_add(Self::Generate_FuzzingMockStream(this, g, p) as u64)
    }
}

impl log_uniform_int_distribution_usize {
    #[inline]
    pub unsafe fn call_FuzzingMockStream_param_type_ref(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_usize_param_type,
    ) -> usize {
        log_uniform_int_distribution_usize_param_type::min(p).wrapping_add(Self::Generate_FuzzingMockStream(this, g, p))
    }
}

impl log_uniform_int_distribution_u16 {
    #[inline]
    pub unsafe fn call_FuzzingMockStream_param_type_ref(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_u16_param_type,
    ) -> u16 {
        (*p).min().wrapping_add(Self::Generate_FuzzingMockStream(this, g, p))
    }
}

impl absl_log_uniform_int_distribution_i8_b9bb7 {
    pub unsafe fn Generate_FuzzingMockStream(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const absl_log_uniform_int_distribution_i8_param_type_c2e7e,
    ) -> u8 {
        // sample e over [0, log_range]. Map the results of e to this:
        // 0 => 0
        // 1 => [1, b-1]
        // 2 => [b, (b^2)-1]
        // n => [b^(n-1)..(b^n)-1]
        let e = uniform_int_distribution::call_FuzzingMockStream(
            &mut uniform_int_distribution::new(0, (*p).log_range()),
            g,
        );
        if e == 0 {
            return 0;
        }
        let d: i32 = e.wrapping_sub(1);
        let mut base_e: u8 = 0;
        let mut top_e: u8 = 0;
        if (*p).base() == 2 {
            base_e = 1i32.wrapping_shl(d as u32) as u8;
            top_e = if e >= 8 { u8::MAX as i32 } else { 1i32.wrapping_shl(e as u32).wrapping_sub(1) } as u8;
        } else {
            let r = pow_f64_i32_0((*p).base() as f64, d);
            let s: f64 = r * (*p).base() as f64 - 1.0;
            base_e = if r > u8::MAX as f64 { u8::MAX } else { rt::f64_to_u8(r) };
            top_e = if s > u8::MAX as f64 { u8::MAX } else { rt::f64_to_u8(s) };
        }
        let lo: u8 = if base_e >= (*p).range() { (*p).range() } else { base_e };
        let hi: u8 = if top_e >= (*p).range() { (*p).range() } else { top_e };
        // choose uniformly over [lo, hi]
        absl_uniform_int_distribution_i8_e3019::call_FuzzingMockStream(
            &mut absl_uniform_int_distribution_i8_e3019::new(lo as i8, hi as i8),
            g,
        ) as u8
    }
}

impl log_uniform_int_distribution {
    pub unsafe fn Generate_FuzzingMockStream(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type,
    ) -> u32 {
        // sample e over [0, log_range]. Map the results of e to this:
        // 0 => 0
        // 1 => [1, b-1]
        // 2 => [b, (b^2)-1]
        // n => [b^(n-1)..(b^n)-1]
        let e = uniform_int_distribution::call_FuzzingMockStream(
            &mut uniform_int_distribution::new(0, log_uniform_int_distribution_param_type::log_range(p)),
            g,
        );
        if e == 0 {
            return 0;
        }
        let d: i32 = e.wrapping_sub(1);
        let mut base_e: u32 = 0;
        let mut top_e: u32 = 0;
        if log_uniform_int_distribution_param_type::base(p) == 2 {
            base_e = 1u32.wrapping_shl(d as u32);
            top_e = if e >= 32 { u32::MAX } else { 1u32.wrapping_shl(e as u32).wrapping_sub(1) };
        } else {
            let r = pow_f64_i32_0(log_uniform_int_distribution_param_type::base(p) as f64, d);
            let s: f64 = r * log_uniform_int_distribution_param_type::base(p) as f64 - 1.0;
            base_e = if r > u32::MAX as f64 { u32::MAX } else { rt::f64_to_u32(r) };
            top_e = if s > u32::MAX as f64 { u32::MAX } else { rt::f64_to_u32(s) };
        }
        let lo: u32 = if base_e >= log_uniform_int_distribution_param_type::range(p) {
            log_uniform_int_distribution_param_type::range(p)
        } else {
            base_e
        };
        let hi: u32 = if top_e >= log_uniform_int_distribution_param_type::range(p) {
            log_uniform_int_distribution_param_type::range(p)
        } else {
            top_e
        };
        // choose uniformly over [lo, hi]
        uniform_int_distribution::call_FuzzingMockStream(&mut uniform_int_distribution::new(lo as i32, hi as i32), g)
            as u32
    }
}

impl log_uniform_int_distribution_i64 {
    pub unsafe fn Generate_FuzzingMockStream(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_i64_param_type,
    ) -> usize {
        // sample e over [0, log_range]. Map the results of e to this:
        // 0 => 0
        // 1 => [1, b-1]
        // 2 => [b, (b^2)-1]
        // n => [b^(n-1)..(b^n)-1]
        let e = uniform_int_distribution::call_FuzzingMockStream(
            &mut uniform_int_distribution::new(0, log_uniform_int_distribution_i64_param_type::log_range(p)),
            g,
        );
        if e == 0 {
            return 0;
        }
        let d: i32 = e.wrapping_sub(1);
        let mut base_e: usize = 0;
        let mut top_e: usize = 0;
        if log_uniform_int_distribution_i64_param_type::base(p) == 2 {
            base_e = 1usize.wrapping_shl(d as u32);
            top_e = if e >= 64 { usize::MAX } else { 1usize.wrapping_shl(e as u32).wrapping_sub(1) };
        } else {
            let r = pow_f64_i32_0(log_uniform_int_distribution_i64_param_type::base(p) as f64, d);
            let s: f64 = r * log_uniform_int_distribution_i64_param_type::base(p) as f64 - 1.0;
            base_e = if r > usize::MAX as f64 { usize::MAX } else { rt::f64_to_usize(r) };
            top_e = if s > usize::MAX as f64 { usize::MAX } else { rt::f64_to_usize(s) };
        }
        let lo: usize = if base_e >= log_uniform_int_distribution_i64_param_type::range(p) {
            log_uniform_int_distribution_i64_param_type::range(p)
        } else {
            base_e
        };
        let hi: usize = if top_e >= log_uniform_int_distribution_i64_param_type::range(p) {
            log_uniform_int_distribution_i64_param_type::range(p)
        } else {
            top_e
        };
        // choose uniformly over [lo, hi]
        uniform_int_distribution_i64::call_FuzzingMockStream(
            &mut uniform_int_distribution_i64::new(lo as i64, hi as i64),
            g,
        ) as usize
    }
}

impl log_uniform_int_distribution_isize {
    pub unsafe fn Generate_FuzzingMockStream(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_isize_param_type,
    ) -> usize {
        // sample e over [0, log_range]. Map the results of e to this:
        // 0 => 0
        // 1 => [1, b-1]
        // 2 => [b, (b^2)-1]
        // n => [b^(n-1)..(b^n)-1]
        let e = uniform_int_distribution::call_FuzzingMockStream(
            &mut uniform_int_distribution::new(0, log_uniform_int_distribution_isize_param_type::log_range(p)),
            g,
        );
        if e == 0 {
            return 0;
        }
        let d: i32 = e.wrapping_sub(1);
        let mut base_e: usize = 0;
        let mut top_e: usize = 0;
        if log_uniform_int_distribution_isize_param_type::base(p) == 2 {
            base_e = 1usize.wrapping_shl(d as u32);
            top_e = if e >= 64 { usize::MAX } else { 1usize.wrapping_shl(e as u32).wrapping_sub(1) };
        } else {
            let r = pow_f64_i32_0(log_uniform_int_distribution_isize_param_type::base(p) as f64, d);
            let s: f64 = r * log_uniform_int_distribution_isize_param_type::base(p) as f64 - 1.0;
            base_e = if r > usize::MAX as f64 { usize::MAX } else { rt::f64_to_usize(r) };
            top_e = if s > usize::MAX as f64 { usize::MAX } else { rt::f64_to_usize(s) };
        }
        let lo: usize = if base_e >= log_uniform_int_distribution_isize_param_type::range(p) {
            log_uniform_int_distribution_isize_param_type::range(p)
        } else {
            base_e
        };
        let hi: usize = if top_e >= log_uniform_int_distribution_isize_param_type::range(p) {
            log_uniform_int_distribution_isize_param_type::range(p)
        } else {
            top_e
        };
        // choose uniformly over [lo, hi]
        uniform_int_distribution_isize::call_FuzzingMockStream(
            &mut uniform_int_distribution_isize::new(lo as isize, hi as isize),
            g,
        ) as usize
    }
}

impl log_uniform_int_distribution_i16 {
    pub unsafe fn Generate_FuzzingMockStream(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_i16_param_type,
    ) -> u16 {
        // sample e over [0, log_range]. Map the results of e to this:
        // 0 => 0
        // 1 => [1, b-1]
        // 2 => [b, (b^2)-1]
        // n => [b^(n-1)..(b^n)-1]
        let e = uniform_int_distribution::call_FuzzingMockStream(
            &mut uniform_int_distribution::new(0, (*p).log_range()),
            g,
        );
        if e == 0 {
            return 0;
        }
        let d: i32 = e.wrapping_sub(1);
        let mut base_e: u16 = 0;
        let mut top_e: u16 = 0;
        if (*p).base() == 2 {
            base_e = 1i32.wrapping_shl(d as u32) as u16;
            top_e = if e >= 16 { u16::MAX as i32 } else { 1i32.wrapping_shl(e as u32).wrapping_sub(1) } as u16;
        } else {
            let r = pow_f64_i32_0((*p).base() as f64, d);
            let s: f64 = r * (*p).base() as f64 - 1.0;
            base_e = if r > u16::MAX as f64 { u16::MAX } else { rt::f64_to_u16(r) };
            top_e = if s > u16::MAX as f64 { u16::MAX } else { rt::f64_to_u16(s) };
        }
        let lo: u16 = if base_e >= (*p).range() { (*p).range() } else { base_e };
        let hi: u16 = if top_e >= (*p).range() { (*p).range() } else { top_e };
        // choose uniformly over [lo, hi]
        uniform_int_distribution_i16::call_FuzzingMockStream(
            &mut uniform_int_distribution_i16::new(lo as i16, hi as i16),
            g,
        ) as u16
    }
}

impl absl_log_uniform_int_distribution_i8_58397 {
    pub unsafe fn Generate_FuzzingMockStream(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const absl_log_uniform_int_distribution_i8_param_type_18f78,
    ) -> u8 {
        // sample e over [0, log_range]. Map the results of e to this:
        // 0 => 0
        // 1 => [1, b-1]
        // 2 => [b, (b^2)-1]
        // n => [b^(n-1)..(b^n)-1]
        let e = uniform_int_distribution::call_FuzzingMockStream(
            &mut uniform_int_distribution::new(0, (*p).log_range()),
            g,
        );
        if e == 0 {
            return 0;
        }
        let d: i32 = e.wrapping_sub(1);
        let mut base_e: u8 = 0;
        let mut top_e: u8 = 0;
        if (*p).base() == 2 {
            base_e = 1i32.wrapping_shl(d as u32) as u8;
            top_e = if e >= 8 { u8::MAX as i32 } else { 1i32.wrapping_shl(e as u32).wrapping_sub(1) } as u8;
        } else {
            let r = pow_f64_i32_0((*p).base() as f64, d);
            let s: f64 = r * (*p).base() as f64 - 1.0;
            base_e = if r > u8::MAX as f64 { u8::MAX } else { rt::f64_to_u8(r) };
            top_e = if s > u8::MAX as f64 { u8::MAX } else { rt::f64_to_u8(s) };
        }
        let lo: u8 = if base_e >= (*p).range() { (*p).range() } else { base_e };
        let hi: u8 = if top_e >= (*p).range() { (*p).range() } else { top_e };
        // choose uniformly over [lo, hi]
        absl_uniform_int_distribution_i8_03651::call_FuzzingMockStream(
            &mut absl_uniform_int_distribution_i8_03651::new(lo as i8, hi as i8),
            g,
        ) as u8
    }
}

impl log_uniform_int_distribution_u8 {
    pub unsafe fn Generate_FuzzingMockStream(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_u8_param_type,
    ) -> u8 {
        // sample e over [0, log_range]. Map the results of e to this:
        // 0 => 0
        // 1 => [1, b-1]
        // 2 => [b, (b^2)-1]
        // n => [b^(n-1)..(b^n)-1]
        let e = uniform_int_distribution::call_FuzzingMockStream(
            &mut uniform_int_distribution::new(0, (*p).log_range()),
            g,
        );
        if e == 0 {
            return 0;
        }
        let d: i32 = e.wrapping_sub(1);
        let mut base_e: u8 = 0;
        let mut top_e: u8 = 0;
        if (*p).base() == 2 {
            base_e = 1i32.wrapping_shl(d as u32) as u8;
            top_e = if e >= 8 { u8::MAX as i32 } else { 1i32.wrapping_shl(e as u32).wrapping_sub(1) } as u8;
        } else {
            let r = pow_f64_i32_0((*p).base() as f64, d);
            let s: f64 = r * (*p).base() as f64 - 1.0;
            base_e = if r > u8::MAX as f64 { u8::MAX } else { rt::f64_to_u8(r) };
            top_e = if s > u8::MAX as f64 { u8::MAX } else { rt::f64_to_u8(s) };
        }
        let lo: u8 = if base_e >= (*p).range() { (*p).range() } else { base_e };
        let hi: u8 = if top_e >= (*p).range() { (*p).range() } else { top_e };
        // choose uniformly over [lo, hi]
        uniform_int_distribution_u8::call_FuzzingMockStream(&mut uniform_int_distribution_u8::new(lo, hi), g)
    }
}

impl log_uniform_int_distribution_u32 {
    pub unsafe fn Generate_FuzzingMockStream(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_u32_param_type,
    ) -> u32 {
        // sample e over [0, log_range]. Map the results of e to this:
        // 0 => 0
        // 1 => [1, b-1]
        // 2 => [b, (b^2)-1]
        // n => [b^(n-1)..(b^n)-1]
        let e = uniform_int_distribution::call_FuzzingMockStream(
            &mut uniform_int_distribution::new(0, log_uniform_int_distribution_u32_param_type::log_range(p)),
            g,
        );
        if e == 0 {
            return 0;
        }
        let d: i32 = e.wrapping_sub(1);
        let mut base_e: u32 = 0;
        let mut top_e: u32 = 0;
        if log_uniform_int_distribution_u32_param_type::base(p) == 2 {
            base_e = 1u32.wrapping_shl(d as u32);
            top_e = if e >= 32 { u32::MAX } else { 1u32.wrapping_shl(e as u32).wrapping_sub(1) };
        } else {
            let r = pow_f64_i32_0(log_uniform_int_distribution_u32_param_type::base(p) as f64, d);
            let s: f64 = r * log_uniform_int_distribution_u32_param_type::base(p) as f64 - 1.0;
            base_e = if r > u32::MAX as f64 { u32::MAX } else { rt::f64_to_u32(r) };
            top_e = if s > u32::MAX as f64 { u32::MAX } else { rt::f64_to_u32(s) };
        }
        let lo: u32 = if base_e >= log_uniform_int_distribution_u32_param_type::range(p) {
            log_uniform_int_distribution_u32_param_type::range(p)
        } else {
            base_e
        };
        let hi: u32 = if top_e >= log_uniform_int_distribution_u32_param_type::range(p) {
            log_uniform_int_distribution_u32_param_type::range(p)
        } else {
            top_e
        };
        // choose uniformly over [lo, hi]
        uniform_int_distribution_u32::call_FuzzingMockStream(&mut uniform_int_distribution_u32::new(lo, hi), g)
    }
}

impl log_uniform_int_distribution_u64 {
    pub unsafe fn Generate_FuzzingMockStream(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_u64_param_type,
    ) -> usize {
        // sample e over [0, log_range]. Map the results of e to this:
        // 0 => 0
        // 1 => [1, b-1]
        // 2 => [b, (b^2)-1]
        // n => [b^(n-1)..(b^n)-1]
        let e = uniform_int_distribution::call_FuzzingMockStream(
            &mut uniform_int_distribution::new(0, log_uniform_int_distribution_u64_param_type::log_range(p)),
            g,
        );
        if e == 0 {
            return 0;
        }
        let d: i32 = e.wrapping_sub(1);
        let mut base_e: usize = 0;
        let mut top_e: usize = 0;
        if log_uniform_int_distribution_u64_param_type::base(p) == 2 {
            base_e = 1usize.wrapping_shl(d as u32);
            top_e = if e >= 64 { usize::MAX } else { 1usize.wrapping_shl(e as u32).wrapping_sub(1) };
        } else {
            let r = pow_f64_i32_0(log_uniform_int_distribution_u64_param_type::base(p) as f64, d);
            let s: f64 = r * log_uniform_int_distribution_u64_param_type::base(p) as f64 - 1.0;
            base_e = if r > usize::MAX as f64 { usize::MAX } else { rt::f64_to_usize(r) };
            top_e = if s > usize::MAX as f64 { usize::MAX } else { rt::f64_to_usize(s) };
        }
        let lo: usize = if base_e >= log_uniform_int_distribution_u64_param_type::range(p) {
            log_uniform_int_distribution_u64_param_type::range(p)
        } else {
            base_e
        };
        let hi: usize = if top_e >= log_uniform_int_distribution_u64_param_type::range(p) {
            log_uniform_int_distribution_u64_param_type::range(p)
        } else {
            top_e
        };
        // choose uniformly over [lo, hi]
        uniform_int_distribution_u64::call_FuzzingMockStream(
            &mut uniform_int_distribution_u64::new(lo as u64, hi as u64),
            g,
        ) as usize
    }
}

impl log_uniform_int_distribution_usize {
    pub unsafe fn Generate_FuzzingMockStream(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_usize_param_type,
    ) -> usize {
        // sample e over [0, log_range]. Map the results of e to this:
        // 0 => 0
        // 1 => [1, b-1]
        // 2 => [b, (b^2)-1]
        // n => [b^(n-1)..(b^n)-1]
        let e = uniform_int_distribution::call_FuzzingMockStream(
            &mut uniform_int_distribution::new(0, log_uniform_int_distribution_usize_param_type::log_range(p)),
            g,
        );
        if e == 0 {
            return 0;
        }
        let d: i32 = e.wrapping_sub(1);
        let mut base_e: usize = 0;
        let mut top_e: usize = 0;
        if log_uniform_int_distribution_usize_param_type::base(p) == 2 {
            base_e = 1usize.wrapping_shl(d as u32);
            top_e = if e >= 64 { usize::MAX } else { 1usize.wrapping_shl(e as u32).wrapping_sub(1) };
        } else {
            let r = pow_f64_i32_0(log_uniform_int_distribution_usize_param_type::base(p) as f64, d);
            let s: f64 = r * log_uniform_int_distribution_usize_param_type::base(p) as f64 - 1.0;
            base_e = if r > usize::MAX as f64 { usize::MAX } else { rt::f64_to_usize(r) };
            top_e = if s > usize::MAX as f64 { usize::MAX } else { rt::f64_to_usize(s) };
        }
        let lo: usize = if base_e >= log_uniform_int_distribution_usize_param_type::range(p) {
            log_uniform_int_distribution_usize_param_type::range(p)
        } else {
            base_e
        };
        let hi: usize = if top_e >= log_uniform_int_distribution_usize_param_type::range(p) {
            log_uniform_int_distribution_usize_param_type::range(p)
        } else {
            top_e
        };
        // choose uniformly over [lo, hi]
        uniform_int_distribution_usize::call_FuzzingMockStream(&mut uniform_int_distribution_usize::new(lo, hi), g)
    }
}

impl log_uniform_int_distribution_u16 {
    pub unsafe fn Generate_FuzzingMockStream(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_u16_param_type,
    ) -> u16 {
        // sample e over [0, log_range]. Map the results of e to this:
        // 0 => 0
        // 1 => [1, b-1]
        // 2 => [b, (b^2)-1]
        // n => [b^(n-1)..(b^n)-1]
        let e = uniform_int_distribution::call_FuzzingMockStream(
            &mut uniform_int_distribution::new(0, (*p).log_range()),
            g,
        );
        if e == 0 {
            return 0;
        }
        let d: i32 = e.wrapping_sub(1);
        let mut base_e: u16 = 0;
        let mut top_e: u16 = 0;
        if (*p).base() == 2 {
            base_e = 1i32.wrapping_shl(d as u32) as u16;
            top_e = if e >= 16 { u16::MAX as i32 } else { 1i32.wrapping_shl(e as u32).wrapping_sub(1) } as u16;
        } else {
            let r = pow_f64_i32_0((*p).base() as f64, d);
            let s: f64 = r * (*p).base() as f64 - 1.0;
            base_e = if r > u16::MAX as f64 { u16::MAX } else { rt::f64_to_u16(r) };
            top_e = if s > u16::MAX as f64 { u16::MAX } else { rt::f64_to_u16(s) };
        }
        let lo: u16 = if base_e >= (*p).range() { (*p).range() } else { base_e };
        let hi: u16 = if top_e >= (*p).range() { (*p).range() } else { top_e };
        // choose uniformly over [lo, hi]
        uniform_int_distribution_u16::call_FuzzingMockStream(&mut uniform_int_distribution_u16::new(lo, hi), g)
    }
}
