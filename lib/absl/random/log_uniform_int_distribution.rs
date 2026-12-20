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

use crate::imports::log_with_x;
use crate::lib::absl::base::macros::hardening_abort;
use crate::lib::absl::random::internal::traits::{bit_width_u16, bit_width_u32, bit_width_u8, bit_width_usize};
use crate::lib::absl::random::uniform_int_distribution::uniform_int_distribution;
use crate::test_::common::copies::lib::math::pow;
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;

/// log_uniform_int_distribution:
///
/// Returns a random variate R in range [min, max] such that
/// floor(log(R-min, base)) is uniformly distributed.
/// We ensure uniformity by discretization using the
/// boundary sets [0, 1, base, base * base, ... min(base*n, max)]
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct log_uniform_int_distribution<IntType, T = IntType> {
    pub param: log_uniform_int_distribution_param_type<IntType, T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct log_uniform_int_distribution_param_type<IntType, T = IntType> {
    pub min: IntType,
    pub max: IntType,
    pub base: IntType,
    /// max - min
    pub range: T,
    /// ceil(logN(range))
    pub log_range: i32,
}

impl log_uniform_int_distribution_param_type<i8, u8> {
    #[inline]
    pub unsafe fn new(min: i8, max: i8, base: i8) -> Self {
        let mut this = Self { min, max, base, range: 0, log_range: 0 };
        this.range = (this.max as u8).wrapping_sub(this.min as u8);
        if !(this.max >= this.min) {
            hardening_abort();
        }
        if !(this.base > 1) {
            hardening_abort();
        }
        if this.base == 2 {
            // Determine where the first set bit is on range(), giving a log2(range)
            // value which can be used to construct bounds.
            this.log_range = bit_width_u8(this.range_2()).min(8);
        } else if this.base > 2 {
            // An out-of-contract base (<= 1) skips this branch entirely so that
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
            let inv_log_base: f64 = 1.0 / log_with_x(this.base as f64);
            let log_range = log_with_x(this.range_2() as f64 + 0.5);
            this.log_range = rt::f64_to_i32(rt::math::ceil(inv_log_base * log_range));
        }
        this
    }
}

impl log_uniform_int_distribution_param_type<i32, u32> {
    #[inline]
    pub unsafe fn new(min: i32, max: i32, base: i32) -> Self {
        let mut this = Self { min, max, base, range: 0, log_range: 0 };
        this.range = (this.max as u32).wrapping_sub(this.min as u32);
        if !(this.max >= this.min) {
            hardening_abort();
        }
        if !(this.base > 1) {
            hardening_abort();
        }
        if this.base == 2 {
            // Determine where the first set bit is on range(), giving a log2(range)
            // value which can be used to construct bounds.
            this.log_range = bit_width_u32(Self::range(&raw const this)).min(32);
        } else if this.base > 2 {
            // An out-of-contract base (<= 1) skips this branch entirely so that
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
            let inv_log_base: f64 = 1.0 / log_with_x(this.base as f64);
            let log_range = log_with_x(Self::range(&raw const this) as f64 + 0.5);
            this.log_range = rt::f64_to_i32(rt::math::ceil(inv_log_base * log_range));
        }
        this
    }
}

impl log_uniform_int_distribution_param_type<i64, usize> {
    #[inline]
    pub unsafe fn new(min: i64, max: i64, base: i64) -> Self {
        let mut this = Self { min, max, base, range: 0, log_range: 0 };
        this.range = (this.max as usize).wrapping_sub(this.min as usize);
        if !(this.max >= this.min) {
            hardening_abort();
        }
        if !(this.base > 1) {
            hardening_abort();
        }
        if this.base == 2 {
            // Determine where the first set bit is on range(), giving a log2(range)
            // value which can be used to construct bounds.
            this.log_range = bit_width_usize(Self::range(&raw const this)).min(64);
        } else if this.base > 2 {
            // An out-of-contract base (<= 1) skips this branch entirely so that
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
            let inv_log_base: f64 = 1.0 / log_with_x(this.base as f64);
            let log_range = log_with_x(Self::range(&raw const this) as f64 + 0.5);
            this.log_range = rt::f64_to_i32(rt::math::ceil(inv_log_base * log_range));
        }
        this
    }
}

impl log_uniform_int_distribution_param_type<isize, usize> {
    #[inline]
    pub unsafe fn new(min: isize, max: isize, base: isize) -> Self {
        let mut this = Self { min, max, base, range: 0, log_range: 0 };
        this.range = (this.max as usize).wrapping_sub(this.min as usize);
        if !(this.max >= this.min) {
            hardening_abort();
        }
        if !(this.base > 1) {
            hardening_abort();
        }
        if this.base == 2 {
            // Determine where the first set bit is on range(), giving a log2(range)
            // value which can be used to construct bounds.
            this.log_range = bit_width_usize(Self::range(&raw const this)).min(64);
        } else if this.base > 2 {
            // An out-of-contract base (<= 1) skips this branch entirely so that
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
            let inv_log_base: f64 = 1.0 / log_with_x(this.base as f64);
            let log_range = log_with_x(Self::range(&raw const this) as f64 + 0.5);
            this.log_range = rt::f64_to_i32(rt::math::ceil(inv_log_base * log_range));
        }
        this
    }
}

impl log_uniform_int_distribution_param_type<i16, u16> {
    #[inline]
    pub unsafe fn new(min: i16, max: i16, base: i16) -> Self {
        let mut this = Self { min, max, base, range: 0, log_range: 0 };
        this.range = (this.max as u16).wrapping_sub(this.min as u16);
        if !(this.max >= this.min) {
            hardening_abort();
        }
        if !(this.base > 1) {
            hardening_abort();
        }
        if this.base == 2 {
            // Determine where the first set bit is on range(), giving a log2(range)
            // value which can be used to construct bounds.
            this.log_range = bit_width_u16(this.range_2()).min(16);
        } else if this.base > 2 {
            // An out-of-contract base (<= 1) skips this branch entirely so that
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
            let inv_log_base: f64 = 1.0 / log_with_x(this.base as f64);
            let log_range = log_with_x(this.range_2() as f64 + 0.5);
            this.log_range = rt::f64_to_i32(rt::math::ceil(inv_log_base * log_range));
        }
        this
    }
}

impl log_uniform_int_distribution_param_type<u8> {
    #[inline]
    pub unsafe fn new(min: u8, max: u8, base: u8) -> Self {
        let mut this = Self { min, max, base, range: 0, log_range: 0 };
        this.range = this.max.wrapping_sub(this.min);
        if !(this.max >= this.min) {
            hardening_abort();
        }
        if !(this.base > 1) {
            hardening_abort();
        }
        if this.base == 2 {
            // Determine where the first set bit is on range(), giving a log2(range)
            // value which can be used to construct bounds.
            this.log_range = bit_width_u8(this.range_2()).min(8);
        } else if this.base > 2 {
            // An out-of-contract base (<= 1) skips this branch entirely so that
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
            let inv_log_base: f64 = 1.0 / log_with_x(this.base as f64);
            let log_range = log_with_x(this.range_2() as f64 + 0.5);
            this.log_range = rt::f64_to_i32(rt::math::ceil(inv_log_base * log_range));
        }
        this
    }
}

impl log_uniform_int_distribution_param_type<u32> {
    #[inline]
    pub unsafe fn new(min: u32, max: u32, base: u32) -> Self {
        let mut this = Self { min, max, base, range: 0, log_range: 0 };
        this.range = this.max.wrapping_sub(this.min);
        if !(this.max >= this.min) {
            hardening_abort();
        }
        if !(this.base > 1) {
            hardening_abort();
        }
        if this.base == 2 {
            // Determine where the first set bit is on range(), giving a log2(range)
            // value which can be used to construct bounds.
            this.log_range = bit_width_u32(Self::range(&raw const this)).min(32);
        } else if this.base > 2 {
            // An out-of-contract base (<= 1) skips this branch entirely so that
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
            let inv_log_base: f64 = 1.0 / log_with_x(this.base as f64);
            let log_range = log_with_x(Self::range(&raw const this) as f64 + 0.5);
            this.log_range = rt::f64_to_i32(rt::math::ceil(inv_log_base * log_range));
        }
        this
    }
}

impl log_uniform_int_distribution_param_type<u64, usize> {
    #[inline]
    pub unsafe fn new(min: u64, max: u64, base: u64) -> Self {
        let mut this = Self { min, max, base, range: 0, log_range: 0 };
        this.range = (this.max as usize).wrapping_sub(this.min as usize);
        if !(this.max >= this.min) {
            hardening_abort();
        }
        if !(this.base > 1) {
            hardening_abort();
        }
        if this.base == 2 {
            // Determine where the first set bit is on range(), giving a log2(range)
            // value which can be used to construct bounds.
            this.log_range = bit_width_usize(Self::range(&raw const this)).min(64);
        } else if this.base > 2 {
            // An out-of-contract base (<= 1) skips this branch entirely so that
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
            let inv_log_base: f64 = 1.0 / log_with_x(this.base as f64);
            let log_range = log_with_x(Self::range(&raw const this) as f64 + 0.5);
            this.log_range = rt::f64_to_i32(rt::math::ceil(inv_log_base * log_range));
        }
        this
    }
}

impl log_uniform_int_distribution_param_type<usize> {
    #[inline]
    pub unsafe fn new(min: usize, max: usize, base: usize) -> Self {
        let mut this = Self { min, max, base, range: 0, log_range: 0 };
        this.range = this.max.wrapping_sub(this.min);
        if !(this.max >= this.min) {
            hardening_abort();
        }
        if !(this.base > 1) {
            hardening_abort();
        }
        if this.base == 2 {
            // Determine where the first set bit is on range(), giving a log2(range)
            // value which can be used to construct bounds.
            this.log_range = bit_width_usize(Self::range(&raw const this)).min(64);
        } else if this.base > 2 {
            // An out-of-contract base (<= 1) skips this branch entirely so that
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
            let inv_log_base: f64 = 1.0 / log_with_x(this.base as f64);
            let log_range = log_with_x(Self::range(&raw const this) as f64 + 0.5);
            this.log_range = rt::f64_to_i32(rt::math::ceil(inv_log_base * log_range));
        }
        this
    }
}

impl log_uniform_int_distribution_param_type<u16> {
    #[inline]
    pub unsafe fn new(min: u16, max: u16, base: u16) -> Self {
        let mut this = Self { min, max, base, range: 0, log_range: 0 };
        this.range = this.max.wrapping_sub(this.min);
        if !(this.max >= this.min) {
            hardening_abort();
        }
        if !(this.base > 1) {
            hardening_abort();
        }
        if this.base == 2 {
            // Determine where the first set bit is on range(), giving a log2(range)
            // value which can be used to construct bounds.
            this.log_range = bit_width_u16(this.range_2()).min(16);
        } else if this.base > 2 {
            // An out-of-contract base (<= 1) skips this branch entirely so that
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
            let inv_log_base: f64 = 1.0 / log_with_x(this.base as f64);
            let log_range = log_with_x(this.range_2() as f64 + 0.5);
            this.log_range = rt::f64_to_i32(rt::math::ceil(inv_log_base * log_range));
        }
        this
    }
}

impl<IntType: Copy, T: Copy> log_uniform_int_distribution_param_type<IntType, T> {
    #[inline]
    pub unsafe fn min_2(self) -> IntType { self.min }

    #[inline]
    pub unsafe fn min(this: *const Self) -> IntType { (*this).min }

    #[inline]
    pub unsafe fn base_2(self) -> IntType { self.base }

    #[inline]
    pub unsafe fn base(this: *const Self) -> IntType { (*this).base }

    #[inline]
    pub unsafe fn log_range_2(self) -> i32 { self.log_range }

    #[inline]
    pub unsafe fn log_range(this: *const Self) -> i32 { (*this).log_range }

    #[inline]
    pub unsafe fn range_2(self) -> T { self.range }

    #[inline]
    pub unsafe fn range(this: *const Self) -> T { (*this).range }
}

impl<IntType: Copy, T: Copy> log_uniform_int_distribution<IntType, T> {
    #[inline]
    pub unsafe fn new(min: IntType, max: IntType, base: IntType) -> Self
    where
        log_uniform_int_distribution_param_type<IntType, T>: New<IntType>,
    {
        Self { param: <log_uniform_int_distribution_param_type<IntType, T> as New<IntType>>::new(min, max, base) }
    }

    /// generating functions
    #[inline]
    pub unsafe fn call(this: *mut Self, g: *mut FuzzingMockStream) -> IntType
    where
        Self: Call<IntType, T>,
    {
        // NOLINT(runtime/references)
        <Self as Call<IntType, T>>::call(this, g, &raw const (*this).param)
    }
}

impl log_uniform_int_distribution<i8, u8> {
    #[inline]
    pub unsafe fn call_with_p(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type<i8, u8>,
    ) -> i8 {
        (*p).min_2().wrapping_add(Self::generate(this, g, p) as i8)
    }

    /// Returns a log-uniform variate in the range [0, p.range()]. The caller
    /// should add min() to shift the result to the correct range.
    pub unsafe fn generate(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type<i8, u8>,
    ) -> u8 {
        // sample e over [0, log_range]. Map the results of e to this:
        // 0 => 0
        // 1 => [1, b-1]
        // 2 => [b, (b^2)-1]
        // n => [b^(n-1)..(b^n)-1]
        let e = uniform_int_distribution::<i32, u32>::call::<FuzzingMockStream>(
            &mut uniform_int_distribution::<i32, u32>::new(0, (*p).log_range_2()),
            g,
        );
        if e == 0 {
            return 0;
        }
        let d = e.wrapping_sub(1);
        let base_e: u8;
        let top_e: u8;
        if (*p).base_2() == 2 {
            base_e = 1i32.wrapping_shl(d as u32) as u8;
            top_e = if e >= 8 { u8::MAX as i32 } else { 1i32.wrapping_shl(e as u32).wrapping_sub(1) } as u8;
        } else {
            let r = pow((*p).base_2() as f64, d);
            let s = r * (*p).base_2() as f64 - 1.0;
            base_e = if r > u8::MAX as f64 { u8::MAX } else { rt::f64_to_u8(r) };
            top_e = if s > u8::MAX as f64 { u8::MAX } else { rt::f64_to_u8(s) };
        }
        let lo: u8 = if base_e >= (*p).range_2() { (*p).range_2() } else { base_e };
        let hi: u8 = if top_e >= (*p).range_2() { (*p).range_2() } else { top_e };
        // choose uniformly over [lo, hi]
        uniform_int_distribution::<i8, u8>::call::<FuzzingMockStream>(
            &mut uniform_int_distribution::<i8, u8>::new(lo as i8, hi as i8),
            g,
        ) as u8
    }
}

impl log_uniform_int_distribution<i32, u32> {
    #[inline]
    pub unsafe fn call_with_p(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type<i32, u32>,
    ) -> i32 {
        log_uniform_int_distribution_param_type::<i32, u32>::min(p).wrapping_add(Self::generate(this, g, p) as i32)
    }

    pub unsafe fn generate(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type<i32, u32>,
    ) -> u32 {
        // sample e over [0, log_range]. Map the results of e to this:
        // 0 => 0
        // 1 => [1, b-1]
        // 2 => [b, (b^2)-1]
        // n => [b^(n-1)..(b^n)-1]
        let e = uniform_int_distribution::<i32, u32>::call::<FuzzingMockStream>(
            &mut uniform_int_distribution::<i32, u32>::new(
                0,
                log_uniform_int_distribution_param_type::<i32, u32>::log_range(p),
            ),
            g,
        );
        if e == 0 {
            return 0;
        }
        let d = e.wrapping_sub(1);
        let base_e: u32;
        let top_e: u32;
        if log_uniform_int_distribution_param_type::<i32, u32>::base(p) == 2 {
            base_e = 1u32.wrapping_shl(d as u32);
            top_e = if e >= 32 { u32::MAX } else { 1u32.wrapping_shl(e as u32).wrapping_sub(1) };
        } else {
            let r = pow(log_uniform_int_distribution_param_type::<i32, u32>::base(p) as f64, d);
            let s = r * log_uniform_int_distribution_param_type::<i32, u32>::base(p) as f64 - 1.0;
            base_e = if r > u32::MAX as f64 { u32::MAX } else { rt::f64_to_u32(r) };
            top_e = if s > u32::MAX as f64 { u32::MAX } else { rt::f64_to_u32(s) };
        }
        let lo: u32 = if base_e >= log_uniform_int_distribution_param_type::<i32, u32>::range(p) {
            log_uniform_int_distribution_param_type::<i32, u32>::range(p)
        } else {
            base_e
        };
        let hi: u32 = if top_e >= log_uniform_int_distribution_param_type::<i32, u32>::range(p) {
            log_uniform_int_distribution_param_type::<i32, u32>::range(p)
        } else {
            top_e
        };
        // choose uniformly over [lo, hi]
        uniform_int_distribution::<i32, u32>::call::<FuzzingMockStream>(
            &mut uniform_int_distribution::<i32, u32>::new(lo as i32, hi as i32),
            g,
        ) as u32
    }
}

impl log_uniform_int_distribution<i64, usize> {
    #[inline]
    pub unsafe fn call_with_p(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type<i64, usize>,
    ) -> i64 {
        log_uniform_int_distribution_param_type::<i64, usize>::min(p).wrapping_add(Self::generate(this, g, p) as i64)
    }

    pub unsafe fn generate(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type<i64, usize>,
    ) -> usize {
        // sample e over [0, log_range]. Map the results of e to this:
        // 0 => 0
        // 1 => [1, b-1]
        // 2 => [b, (b^2)-1]
        // n => [b^(n-1)..(b^n)-1]
        let e = uniform_int_distribution::<i32, u32>::call::<FuzzingMockStream>(
            &mut uniform_int_distribution::<i32, u32>::new(
                0,
                log_uniform_int_distribution_param_type::<i64, usize>::log_range(p),
            ),
            g,
        );
        if e == 0 {
            return 0;
        }
        let d = e.wrapping_sub(1);
        let base_e: usize;
        let top_e: usize;
        if log_uniform_int_distribution_param_type::<i64, usize>::base(p) == 2 {
            base_e = 1usize.wrapping_shl(d as u32);
            top_e = if e >= 64 { usize::MAX } else { 1usize.wrapping_shl(e as u32).wrapping_sub(1) };
        } else {
            let r = pow(log_uniform_int_distribution_param_type::<i64, usize>::base(p) as f64, d);
            let s = r * log_uniform_int_distribution_param_type::<i64, usize>::base(p) as f64 - 1.0;
            base_e = if r > usize::MAX as f64 { usize::MAX } else { rt::f64_to_usize(r) };
            top_e = if s > usize::MAX as f64 { usize::MAX } else { rt::f64_to_usize(s) };
        }
        let lo: usize = if base_e >= log_uniform_int_distribution_param_type::<i64, usize>::range(p) {
            log_uniform_int_distribution_param_type::<i64, usize>::range(p)
        } else {
            base_e
        };
        let hi: usize = if top_e >= log_uniform_int_distribution_param_type::<i64, usize>::range(p) {
            log_uniform_int_distribution_param_type::<i64, usize>::range(p)
        } else {
            top_e
        };
        // choose uniformly over [lo, hi]
        uniform_int_distribution::<i64, usize>::call::<FuzzingMockStream>(
            &mut uniform_int_distribution::<i64, usize>::new(lo as i64, hi as i64),
            g,
        ) as usize
    }
}

impl log_uniform_int_distribution<isize, usize> {
    #[inline]
    pub unsafe fn call_with_p(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type<isize, usize>,
    ) -> isize {
        log_uniform_int_distribution_param_type::<isize, usize>::min(p)
            .wrapping_add(Self::generate(this, g, p) as isize)
    }

    pub unsafe fn generate(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type<isize, usize>,
    ) -> usize {
        // sample e over [0, log_range]. Map the results of e to this:
        // 0 => 0
        // 1 => [1, b-1]
        // 2 => [b, (b^2)-1]
        // n => [b^(n-1)..(b^n)-1]
        let e = uniform_int_distribution::<i32, u32>::call::<FuzzingMockStream>(
            &mut uniform_int_distribution::<i32, u32>::new(
                0,
                log_uniform_int_distribution_param_type::<isize, usize>::log_range(p),
            ),
            g,
        );
        if e == 0 {
            return 0;
        }
        let d = e.wrapping_sub(1);
        let base_e: usize;
        let top_e: usize;
        if log_uniform_int_distribution_param_type::<isize, usize>::base(p) == 2 {
            base_e = 1usize.wrapping_shl(d as u32);
            top_e = if e >= 64 { usize::MAX } else { 1usize.wrapping_shl(e as u32).wrapping_sub(1) };
        } else {
            let r = pow(log_uniform_int_distribution_param_type::<isize, usize>::base(p) as f64, d);
            let s = r * log_uniform_int_distribution_param_type::<isize, usize>::base(p) as f64 - 1.0;
            base_e = if r > usize::MAX as f64 { usize::MAX } else { rt::f64_to_usize(r) };
            top_e = if s > usize::MAX as f64 { usize::MAX } else { rt::f64_to_usize(s) };
        }
        let lo: usize = if base_e >= log_uniform_int_distribution_param_type::<isize, usize>::range(p) {
            log_uniform_int_distribution_param_type::<isize, usize>::range(p)
        } else {
            base_e
        };
        let hi: usize = if top_e >= log_uniform_int_distribution_param_type::<isize, usize>::range(p) {
            log_uniform_int_distribution_param_type::<isize, usize>::range(p)
        } else {
            top_e
        };
        // choose uniformly over [lo, hi]
        uniform_int_distribution::<isize, usize>::call::<FuzzingMockStream>(
            &mut uniform_int_distribution::<isize, usize>::new(lo as isize, hi as isize),
            g,
        ) as usize
    }
}

impl log_uniform_int_distribution<i16, u16> {
    #[inline]
    pub unsafe fn call_with_p(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type<i16, u16>,
    ) -> i16 {
        (*p).min_2().wrapping_add(Self::generate(this, g, p) as i16)
    }

    pub unsafe fn generate(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type<i16, u16>,
    ) -> u16 {
        // sample e over [0, log_range]. Map the results of e to this:
        // 0 => 0
        // 1 => [1, b-1]
        // 2 => [b, (b^2)-1]
        // n => [b^(n-1)..(b^n)-1]
        let e = uniform_int_distribution::<i32, u32>::call::<FuzzingMockStream>(
            &mut uniform_int_distribution::<i32, u32>::new(0, (*p).log_range_2()),
            g,
        );
        if e == 0 {
            return 0;
        }
        let d = e.wrapping_sub(1);
        let base_e: u16;
        let top_e: u16;
        if (*p).base_2() == 2 {
            base_e = 1i32.wrapping_shl(d as u32) as u16;
            top_e = if e >= 16 { u16::MAX as i32 } else { 1i32.wrapping_shl(e as u32).wrapping_sub(1) } as u16;
        } else {
            let r = pow((*p).base_2() as f64, d);
            let s = r * (*p).base_2() as f64 - 1.0;
            base_e = if r > u16::MAX as f64 { u16::MAX } else { rt::f64_to_u16(r) };
            top_e = if s > u16::MAX as f64 { u16::MAX } else { rt::f64_to_u16(s) };
        }
        let lo: u16 = if base_e >= (*p).range_2() { (*p).range_2() } else { base_e };
        let hi: u16 = if top_e >= (*p).range_2() { (*p).range_2() } else { top_e };
        // choose uniformly over [lo, hi]
        uniform_int_distribution::<i16, u16>::call::<FuzzingMockStream>(
            &mut uniform_int_distribution::<i16, u16>::new(lo as i16, hi as i16),
            g,
        ) as u16
    }
}

impl log_uniform_int_distribution<u8> {
    #[inline]
    pub unsafe fn call_with_p(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type<u8>,
    ) -> u8 {
        (*p).min_2().wrapping_add(Self::generate(this, g, p))
    }

    pub unsafe fn generate(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type<u8>,
    ) -> u8 {
        // sample e over [0, log_range]. Map the results of e to this:
        // 0 => 0
        // 1 => [1, b-1]
        // 2 => [b, (b^2)-1]
        // n => [b^(n-1)..(b^n)-1]
        let e = uniform_int_distribution::<i32, u32>::call::<FuzzingMockStream>(
            &mut uniform_int_distribution::<i32, u32>::new(0, (*p).log_range_2()),
            g,
        );
        if e == 0 {
            return 0;
        }
        let d = e.wrapping_sub(1);
        let base_e: u8;
        let top_e: u8;
        if (*p).base_2() == 2 {
            base_e = 1i32.wrapping_shl(d as u32) as u8;
            top_e = if e >= 8 { u8::MAX as i32 } else { 1i32.wrapping_shl(e as u32).wrapping_sub(1) } as u8;
        } else {
            let r = pow((*p).base_2() as f64, d);
            let s = r * (*p).base_2() as f64 - 1.0;
            base_e = if r > u8::MAX as f64 { u8::MAX } else { rt::f64_to_u8(r) };
            top_e = if s > u8::MAX as f64 { u8::MAX } else { rt::f64_to_u8(s) };
        }
        let lo: u8 = if base_e >= (*p).range_2() { (*p).range_2() } else { base_e };
        let hi: u8 = if top_e >= (*p).range_2() { (*p).range_2() } else { top_e };
        // choose uniformly over [lo, hi]
        <uniform_int_distribution<u8>>::call::<FuzzingMockStream>(&mut <uniform_int_distribution<u8>>::new(lo, hi), g)
    }
}

impl log_uniform_int_distribution<u32> {
    #[inline]
    pub unsafe fn call_with_p(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type<u32>,
    ) -> u32 {
        <log_uniform_int_distribution_param_type<u32>>::min(p).wrapping_add(Self::generate(this, g, p))
    }

    pub unsafe fn generate(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type<u32>,
    ) -> u32 {
        // sample e over [0, log_range]. Map the results of e to this:
        // 0 => 0
        // 1 => [1, b-1]
        // 2 => [b, (b^2)-1]
        // n => [b^(n-1)..(b^n)-1]
        let e = uniform_int_distribution::<i32, u32>::call::<FuzzingMockStream>(
            &mut uniform_int_distribution::<i32, u32>::new(
                0,
                <log_uniform_int_distribution_param_type<u32>>::log_range(p),
            ),
            g,
        );
        if e == 0 {
            return 0;
        }
        let d = e.wrapping_sub(1);
        let base_e: u32;
        let top_e: u32;
        if <log_uniform_int_distribution_param_type<u32>>::base(p) == 2 {
            base_e = 1u32.wrapping_shl(d as u32);
            top_e = if e >= 32 { u32::MAX } else { 1u32.wrapping_shl(e as u32).wrapping_sub(1) };
        } else {
            let r = pow(<log_uniform_int_distribution_param_type<u32>>::base(p) as f64, d);
            let s = r * <log_uniform_int_distribution_param_type<u32>>::base(p) as f64 - 1.0;
            base_e = if r > u32::MAX as f64 { u32::MAX } else { rt::f64_to_u32(r) };
            top_e = if s > u32::MAX as f64 { u32::MAX } else { rt::f64_to_u32(s) };
        }
        let lo: u32 = if base_e >= <log_uniform_int_distribution_param_type<u32>>::range(p) {
            <log_uniform_int_distribution_param_type<u32>>::range(p)
        } else {
            base_e
        };
        let hi: u32 = if top_e >= <log_uniform_int_distribution_param_type<u32>>::range(p) {
            <log_uniform_int_distribution_param_type<u32>>::range(p)
        } else {
            top_e
        };
        // choose uniformly over [lo, hi]
        <uniform_int_distribution<u32>>::call::<FuzzingMockStream>(&mut <uniform_int_distribution<u32>>::new(lo, hi), g)
    }
}

impl log_uniform_int_distribution<u64, usize> {
    #[inline]
    pub unsafe fn call_with_p(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type<u64, usize>,
    ) -> u64 {
        log_uniform_int_distribution_param_type::<u64, usize>::min(p).wrapping_add(Self::generate(this, g, p) as u64)
    }

    pub unsafe fn generate(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type<u64, usize>,
    ) -> usize {
        // sample e over [0, log_range]. Map the results of e to this:
        // 0 => 0
        // 1 => [1, b-1]
        // 2 => [b, (b^2)-1]
        // n => [b^(n-1)..(b^n)-1]
        let e = uniform_int_distribution::<i32, u32>::call::<FuzzingMockStream>(
            &mut uniform_int_distribution::<i32, u32>::new(
                0,
                log_uniform_int_distribution_param_type::<u64, usize>::log_range(p),
            ),
            g,
        );
        if e == 0 {
            return 0;
        }
        let d = e.wrapping_sub(1);
        let base_e: usize;
        let top_e: usize;
        if log_uniform_int_distribution_param_type::<u64, usize>::base(p) == 2 {
            base_e = 1usize.wrapping_shl(d as u32);
            top_e = if e >= 64 { usize::MAX } else { 1usize.wrapping_shl(e as u32).wrapping_sub(1) };
        } else {
            let r = pow(log_uniform_int_distribution_param_type::<u64, usize>::base(p) as f64, d);
            let s = r * log_uniform_int_distribution_param_type::<u64, usize>::base(p) as f64 - 1.0;
            base_e = if r > usize::MAX as f64 { usize::MAX } else { rt::f64_to_usize(r) };
            top_e = if s > usize::MAX as f64 { usize::MAX } else { rt::f64_to_usize(s) };
        }
        let lo: usize = if base_e >= log_uniform_int_distribution_param_type::<u64, usize>::range(p) {
            log_uniform_int_distribution_param_type::<u64, usize>::range(p)
        } else {
            base_e
        };
        let hi: usize = if top_e >= log_uniform_int_distribution_param_type::<u64, usize>::range(p) {
            log_uniform_int_distribution_param_type::<u64, usize>::range(p)
        } else {
            top_e
        };
        // choose uniformly over [lo, hi]
        uniform_int_distribution::<u64, usize>::call::<FuzzingMockStream>(
            &mut uniform_int_distribution::<u64, usize>::new(lo as u64, hi as u64),
            g,
        ) as usize
    }
}

impl log_uniform_int_distribution<usize> {
    #[inline]
    pub unsafe fn call_with_p(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type<usize>,
    ) -> usize {
        <log_uniform_int_distribution_param_type<usize>>::min(p).wrapping_add(Self::generate(this, g, p))
    }

    pub unsafe fn generate(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type<usize>,
    ) -> usize {
        // sample e over [0, log_range]. Map the results of e to this:
        // 0 => 0
        // 1 => [1, b-1]
        // 2 => [b, (b^2)-1]
        // n => [b^(n-1)..(b^n)-1]
        let e = uniform_int_distribution::<i32, u32>::call::<FuzzingMockStream>(
            &mut uniform_int_distribution::<i32, u32>::new(
                0,
                <log_uniform_int_distribution_param_type<usize>>::log_range(p),
            ),
            g,
        );
        if e == 0 {
            return 0;
        }
        let d = e.wrapping_sub(1);
        let base_e: usize;
        let top_e: usize;
        if <log_uniform_int_distribution_param_type<usize>>::base(p) == 2 {
            base_e = 1usize.wrapping_shl(d as u32);
            top_e = if e >= 64 { usize::MAX } else { 1usize.wrapping_shl(e as u32).wrapping_sub(1) };
        } else {
            let r = pow(<log_uniform_int_distribution_param_type<usize>>::base(p) as f64, d);
            let s = r * <log_uniform_int_distribution_param_type<usize>>::base(p) as f64 - 1.0;
            base_e = if r > usize::MAX as f64 { usize::MAX } else { rt::f64_to_usize(r) };
            top_e = if s > usize::MAX as f64 { usize::MAX } else { rt::f64_to_usize(s) };
        }
        let lo: usize = if base_e >= <log_uniform_int_distribution_param_type<usize>>::range(p) {
            <log_uniform_int_distribution_param_type<usize>>::range(p)
        } else {
            base_e
        };
        let hi: usize = if top_e >= <log_uniform_int_distribution_param_type<usize>>::range(p) {
            <log_uniform_int_distribution_param_type<usize>>::range(p)
        } else {
            top_e
        };
        // choose uniformly over [lo, hi]
        <uniform_int_distribution<usize>>::call::<FuzzingMockStream>(
            &mut <uniform_int_distribution<usize>>::new(lo, hi),
            g,
        )
    }
}

impl log_uniform_int_distribution<u16> {
    #[inline]
    pub unsafe fn call_with_p(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type<u16>,
    ) -> u16 {
        (*p).min_2().wrapping_add(Self::generate(this, g, p))
    }

    pub unsafe fn generate(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type<u16>,
    ) -> u16 {
        // sample e over [0, log_range]. Map the results of e to this:
        // 0 => 0
        // 1 => [1, b-1]
        // 2 => [b, (b^2)-1]
        // n => [b^(n-1)..(b^n)-1]
        let e = uniform_int_distribution::<i32, u32>::call::<FuzzingMockStream>(
            &mut uniform_int_distribution::<i32, u32>::new(0, (*p).log_range_2()),
            g,
        );
        if e == 0 {
            return 0;
        }
        let d = e.wrapping_sub(1);
        let base_e: u16;
        let top_e: u16;
        if (*p).base_2() == 2 {
            base_e = 1i32.wrapping_shl(d as u32) as u16;
            top_e = if e >= 16 { u16::MAX as i32 } else { 1i32.wrapping_shl(e as u32).wrapping_sub(1) } as u16;
        } else {
            let r = pow((*p).base_2() as f64, d);
            let s = r * (*p).base_2() as f64 - 1.0;
            base_e = if r > u16::MAX as f64 { u16::MAX } else { rt::f64_to_u16(r) };
            top_e = if s > u16::MAX as f64 { u16::MAX } else { rt::f64_to_u16(s) };
        }
        let lo: u16 = if base_e >= (*p).range_2() { (*p).range_2() } else { base_e };
        let hi: u16 = if top_e >= (*p).range_2() { (*p).range_2() } else { top_e };
        // choose uniformly over [lo, hi]
        <uniform_int_distribution<u16>>::call::<FuzzingMockStream>(&mut <uniform_int_distribution<u16>>::new(lo, hi), g)
    }
}

pub trait New<IntType>: Sized {
    unsafe fn new(min: IntType, max: IntType, base: IntType) -> Self;
}

impl New<i8> for log_uniform_int_distribution_param_type<i8, u8> {
    #[inline(always)]
    unsafe fn new(min: i8, max: i8, base: i8) -> Self {
        log_uniform_int_distribution_param_type::<i8, u8>::new(min, max, base)
    }
}

impl New<i32> for log_uniform_int_distribution_param_type<i32, u32> {
    #[inline(always)]
    unsafe fn new(min: i32, max: i32, base: i32) -> Self {
        log_uniform_int_distribution_param_type::<i32, u32>::new(min, max, base)
    }
}

impl New<i64> for log_uniform_int_distribution_param_type<i64, usize> {
    #[inline(always)]
    unsafe fn new(min: i64, max: i64, base: i64) -> Self {
        log_uniform_int_distribution_param_type::<i64, usize>::new(min, max, base)
    }
}

impl New<isize> for log_uniform_int_distribution_param_type<isize, usize> {
    #[inline(always)]
    unsafe fn new(min: isize, max: isize, base: isize) -> Self {
        log_uniform_int_distribution_param_type::<isize, usize>::new(min, max, base)
    }
}

impl New<i16> for log_uniform_int_distribution_param_type<i16, u16> {
    #[inline(always)]
    unsafe fn new(min: i16, max: i16, base: i16) -> Self {
        log_uniform_int_distribution_param_type::<i16, u16>::new(min, max, base)
    }
}

impl New<u8> for log_uniform_int_distribution_param_type<u8> {
    #[inline(always)]
    unsafe fn new(min: u8, max: u8, base: u8) -> Self {
        <log_uniform_int_distribution_param_type<u8>>::new(min, max, base)
    }
}

impl New<u32> for log_uniform_int_distribution_param_type<u32> {
    #[inline(always)]
    unsafe fn new(min: u32, max: u32, base: u32) -> Self {
        <log_uniform_int_distribution_param_type<u32>>::new(min, max, base)
    }
}

impl New<u64> for log_uniform_int_distribution_param_type<u64, usize> {
    #[inline(always)]
    unsafe fn new(min: u64, max: u64, base: u64) -> Self {
        log_uniform_int_distribution_param_type::<u64, usize>::new(min, max, base)
    }
}

impl New<usize> for log_uniform_int_distribution_param_type<usize> {
    #[inline(always)]
    unsafe fn new(min: usize, max: usize, base: usize) -> Self {
        <log_uniform_int_distribution_param_type<usize>>::new(min, max, base)
    }
}

impl New<u16> for log_uniform_int_distribution_param_type<u16> {
    #[inline(always)]
    unsafe fn new(min: u16, max: u16, base: u16) -> Self {
        <log_uniform_int_distribution_param_type<u16>>::new(min, max, base)
    }
}

pub trait Call<IntType, T>: Sized {
    unsafe fn call(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type<IntType, T>,
    ) -> IntType;
}

impl Call<i8, u8> for log_uniform_int_distribution<i8, u8> {
    #[inline(always)]
    unsafe fn call(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type<i8, u8>,
    ) -> i8 {
        log_uniform_int_distribution::<i8, u8>::call_with_p(this, g, p)
    }
}

impl Call<i32, u32> for log_uniform_int_distribution<i32, u32> {
    #[inline(always)]
    unsafe fn call(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type<i32, u32>,
    ) -> i32 {
        log_uniform_int_distribution::<i32, u32>::call_with_p(this, g, p)
    }
}

impl Call<i64, usize> for log_uniform_int_distribution<i64, usize> {
    #[inline(always)]
    unsafe fn call(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type<i64, usize>,
    ) -> i64 {
        log_uniform_int_distribution::<i64, usize>::call_with_p(this, g, p)
    }
}

impl Call<isize, usize> for log_uniform_int_distribution<isize, usize> {
    #[inline(always)]
    unsafe fn call(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type<isize, usize>,
    ) -> isize {
        log_uniform_int_distribution::<isize, usize>::call_with_p(this, g, p)
    }
}

impl Call<i16, u16> for log_uniform_int_distribution<i16, u16> {
    #[inline(always)]
    unsafe fn call(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type<i16, u16>,
    ) -> i16 {
        log_uniform_int_distribution::<i16, u16>::call_with_p(this, g, p)
    }
}

impl Call<u8, u8> for log_uniform_int_distribution<u8> {
    #[inline(always)]
    unsafe fn call(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type<u8>,
    ) -> u8 {
        <log_uniform_int_distribution<u8>>::call_with_p(this, g, p)
    }
}

impl Call<u32, u32> for log_uniform_int_distribution<u32> {
    #[inline(always)]
    unsafe fn call(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type<u32>,
    ) -> u32 {
        <log_uniform_int_distribution<u32>>::call_with_p(this, g, p)
    }
}

impl Call<u64, usize> for log_uniform_int_distribution<u64, usize> {
    #[inline(always)]
    unsafe fn call(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type<u64, usize>,
    ) -> u64 {
        log_uniform_int_distribution::<u64, usize>::call_with_p(this, g, p)
    }
}

impl Call<usize, usize> for log_uniform_int_distribution<usize> {
    #[inline(always)]
    unsafe fn call(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type<usize>,
    ) -> usize {
        <log_uniform_int_distribution<usize>>::call_with_p(this, g, p)
    }
}

impl Call<u16, u16> for log_uniform_int_distribution<u16> {
    #[inline(always)]
    unsafe fn call(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type<u16>,
    ) -> u16 {
        <log_uniform_int_distribution<u16>>::call_with_p(this, g, p)
    }
}
