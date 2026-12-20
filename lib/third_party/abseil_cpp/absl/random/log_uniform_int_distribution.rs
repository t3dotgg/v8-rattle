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
use crate::lib::third_party::abseil_cpp::absl::random::uniform_int_distribution::uniform_int_distribution;
use crate::test_::common::copies::lib::__math::exponential_functions::pow_f64_i32_0;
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
pub struct log_uniform_int_distribution<IntType, T> {
    pub param_: log_uniform_int_distribution_param_type<IntType, T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct log_uniform_int_distribution_param_type<IntType, T> {
    pub min_: IntType,
    pub max_: IntType,
    pub base_: IntType,
    /// max - min
    pub range_: T,
    /// ceil(logN(range_))
    pub log_range_: i32,
}

impl log_uniform_int_distribution_param_type<i8, u8> {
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
            this.log_range_ = BitWidth_u8(this.absl_range_const_606a9()).min(8);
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
            let log_range = log_f64(this.absl_range_const_606a9() as f64 + 0.5);
            this.log_range_ = rt::f64_to_i32(rt::math::ceil(inv_log_base * log_range));
        }
        this
    }
}

impl log_uniform_int_distribution_param_type<i32, u32> {
    #[inline]
    pub unsafe fn new_i32(min: i32, max: i32, base: i32) -> Self {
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
            this.log_range_ = BitWidth_u32(Self::absl_range_const_97e7b(&raw const this)).min(32);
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
            let log_range = log_f64(Self::absl_range_const_97e7b(&raw const this) as f64 + 0.5);
            this.log_range_ = rt::f64_to_i32(rt::math::ceil(inv_log_base * log_range));
        }
        this
    }
}

impl log_uniform_int_distribution_param_type<i64, usize> {
    #[inline]
    pub unsafe fn new_i64(min: i64, max: i64, base: i64) -> Self {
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
            this.log_range_ = BitWidth_usize(Self::absl_range_const_97e7b(&raw const this)).min(64);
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
            let log_range = log_f64(Self::absl_range_const_97e7b(&raw const this) as f64 + 0.5);
            this.log_range_ = rt::f64_to_i32(rt::math::ceil(inv_log_base * log_range));
        }
        this
    }
}

impl log_uniform_int_distribution_param_type<isize, usize> {
    #[inline]
    pub unsafe fn new_isize(min: isize, max: isize, base: isize) -> Self {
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
            this.log_range_ = BitWidth_usize(Self::absl_range_const_97e7b(&raw const this)).min(64);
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
            let log_range = log_f64(Self::absl_range_const_97e7b(&raw const this) as f64 + 0.5);
            this.log_range_ = rt::f64_to_i32(rt::math::ceil(inv_log_base * log_range));
        }
        this
    }
}

impl log_uniform_int_distribution_param_type<i16, u16> {
    #[inline]
    pub unsafe fn new_i16(min: i16, max: i16, base: i16) -> Self {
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
            this.log_range_ = BitWidth_u16(this.absl_range_const_606a9()).min(16);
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
            let log_range = log_f64(this.absl_range_const_606a9() as f64 + 0.5);
            this.log_range_ = rt::f64_to_i32(rt::math::ceil(inv_log_base * log_range));
        }
        this
    }
}

impl log_uniform_int_distribution_param_type<u8, u8> {
    #[inline]
    pub unsafe fn new_u8(min: u8, max: u8, base: u8) -> Self {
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
            this.log_range_ = BitWidth_u8(this.absl_range_const_606a9()).min(8);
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
            let log_range = log_f64(this.absl_range_const_606a9() as f64 + 0.5);
            this.log_range_ = rt::f64_to_i32(rt::math::ceil(inv_log_base * log_range));
        }
        this
    }
}

impl log_uniform_int_distribution_param_type<u32, u32> {
    #[inline]
    pub unsafe fn new_u32(min: u32, max: u32, base: u32) -> Self {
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
            this.log_range_ = BitWidth_u32(Self::absl_range_const_97e7b(&raw const this)).min(32);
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
            let log_range = log_f64(Self::absl_range_const_97e7b(&raw const this) as f64 + 0.5);
            this.log_range_ = rt::f64_to_i32(rt::math::ceil(inv_log_base * log_range));
        }
        this
    }
}

impl log_uniform_int_distribution_param_type<u64, usize> {
    #[inline]
    pub unsafe fn new_u64(min: u64, max: u64, base: u64) -> Self {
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
            this.log_range_ = BitWidth_usize(Self::absl_range_const_97e7b(&raw const this)).min(64);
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
            let log_range = log_f64(Self::absl_range_const_97e7b(&raw const this) as f64 + 0.5);
            this.log_range_ = rt::f64_to_i32(rt::math::ceil(inv_log_base * log_range));
        }
        this
    }
}

impl log_uniform_int_distribution_param_type<usize, usize> {
    #[inline]
    pub unsafe fn new_usize(min: usize, max: usize, base: usize) -> Self {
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
            this.log_range_ = BitWidth_usize(Self::absl_range_const_97e7b(&raw const this)).min(64);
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
            let log_range = log_f64(Self::absl_range_const_97e7b(&raw const this) as f64 + 0.5);
            this.log_range_ = rt::f64_to_i32(rt::math::ceil(inv_log_base * log_range));
        }
        this
    }
}

impl log_uniform_int_distribution_param_type<u16, u16> {
    #[inline]
    pub unsafe fn new_u16(min: u16, max: u16, base: u16) -> Self {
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
            this.log_range_ = BitWidth_u16(this.absl_range_const_606a9()).min(16);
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
            let log_range = log_f64(this.absl_range_const_606a9() as f64 + 0.5);
            this.log_range_ = rt::f64_to_i32(rt::math::ceil(inv_log_base * log_range));
        }
        this
    }
}

impl<IntType: Copy, T: Copy> log_uniform_int_distribution_param_type<IntType, T> {
    #[inline]
    pub unsafe fn absl_min_const_9af01(self) -> IntType { self.min_ }

    #[inline]
    pub unsafe fn absl_min_const_3bd73(this: *const Self) -> IntType { (*this).min_ }

    #[inline]
    pub unsafe fn absl_base_const_9e6c5(self) -> IntType { self.base_ }

    #[inline]
    pub unsafe fn absl_base_const_1ecd7(this: *const Self) -> IntType { (*this).base_ }

    #[inline]
    pub unsafe fn absl_log_range_const_5dd17(self) -> i32 { self.log_range_ }

    #[inline]
    pub unsafe fn absl_log_range_const_52ee3(this: *const Self) -> i32 { (*this).log_range_ }

    #[inline]
    pub unsafe fn absl_range_const_606a9(self) -> T { self.range_ }

    #[inline]
    pub unsafe fn absl_range_const_97e7b(this: *const Self) -> T { (*this).range_ }
}

impl log_uniform_int_distribution<i8, u8> {
    #[inline]
    pub unsafe fn new(min: i8, max: i8, base: i8) -> Self {
        Self { param_: log_uniform_int_distribution_param_type::<i8, u8>::new(min, max, base) }
    }

    /// generating functions
    #[inline]
    pub unsafe fn call(this: *mut Self, g: *mut FuzzingMockStream) -> i8 {
        // NOLINT(runtime/references)
        Self::call_param_type_ref(this, g, &raw const (*this).param_)
    }

    #[inline]
    pub unsafe fn call_param_type_ref(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type<i8, u8>,
    ) -> i8 {
        (*p).absl_min_const_9af01().wrapping_add(Self::Generate(this, g, p) as i8)
    }

    /// Returns a log-uniform variate in the range [0, p.range()]. The caller
    /// should add min() to shift the result to the correct range.
    pub unsafe fn Generate(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type<i8, u8>,
    ) -> u8 {
        // sample e over [0, log_range]. Map the results of e to this:
        // 0 => 0
        // 1 => [1, b-1]
        // 2 => [b, (b^2)-1]
        // n => [b^(n-1)..(b^n)-1]
        let e = uniform_int_distribution::<i32, u32>::absl_call_FuzzingMockStream_FuzzingMockStream_ref_122_b3164(
            &mut uniform_int_distribution::<i32, u32>::new_i32(0, (*p).absl_log_range_const_5dd17()),
            g,
        );
        if e == 0 {
            return 0;
        }
        let d = e.wrapping_sub(1);
        let base_e: u8;
        let top_e: u8;
        if (*p).absl_base_const_9e6c5() == 2 {
            base_e = 1i32.wrapping_shl(d as u32) as u8;
            top_e = if e >= 8 { u8::MAX as i32 } else { 1i32.wrapping_shl(e as u32).wrapping_sub(1) } as u8;
        } else {
            let r = pow_f64_i32_0((*p).absl_base_const_9e6c5() as f64, d);
            let s = r * (*p).absl_base_const_9e6c5() as f64 - 1.0;
            base_e = if r > u8::MAX as f64 { u8::MAX } else { rt::f64_to_u8(r) };
            top_e = if s > u8::MAX as f64 { u8::MAX } else { rt::f64_to_u8(s) };
        }
        let lo: u8 = if base_e >= (*p).absl_range_const_606a9() { (*p).absl_range_const_606a9() } else { base_e };
        let hi: u8 = if top_e >= (*p).absl_range_const_606a9() { (*p).absl_range_const_606a9() } else { top_e };
        // choose uniformly over [lo, hi]
        uniform_int_distribution::<i8, u8>::call(&mut uniform_int_distribution::<i8, u8>::new(lo as i8, hi as i8), g)
            as u8
    }
}

impl log_uniform_int_distribution<i32, u32> {
    #[inline]
    pub unsafe fn new_i32(min: i32, max: i32, base: i32) -> Self {
        Self { param_: log_uniform_int_distribution_param_type::<i32, u32>::new_i32(min, max, base) }
    }

    #[inline]
    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_134_74809(
        this: *mut Self,
        g: *mut FuzzingMockStream,
    ) -> i32 {
        // NOLINT(runtime/references)
        Self::absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_139_1e202(
            this,
            g,
            &raw const (*this).param_,
        )
    }

    #[inline]
    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_139_1e202(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type<i32, u32>,
    ) -> i32 {
        log_uniform_int_distribution_param_type::<i32, u32>::absl_min_const_3bd73(p).wrapping_add(
            Self::absl_Generate_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_173_63ab9(this, g, p) as i32,
        )
    }

    pub unsafe fn absl_Generate_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_173_63ab9(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type<i32, u32>,
    ) -> u32 {
        // sample e over [0, log_range]. Map the results of e to this:
        // 0 => 0
        // 1 => [1, b-1]
        // 2 => [b, (b^2)-1]
        // n => [b^(n-1)..(b^n)-1]
        let e = uniform_int_distribution::<i32, u32>::absl_call_FuzzingMockStream_FuzzingMockStream_ref_122_b3164(
            &mut uniform_int_distribution::<i32, u32>::new_i32(
                0,
                log_uniform_int_distribution_param_type::<i32, u32>::absl_log_range_const_52ee3(p),
            ),
            g,
        );
        if e == 0 {
            return 0;
        }
        let d = e.wrapping_sub(1);
        let base_e: u32;
        let top_e: u32;
        if log_uniform_int_distribution_param_type::<i32, u32>::absl_base_const_1ecd7(p) == 2 {
            base_e = 1u32.wrapping_shl(d as u32);
            top_e = if e >= 32 { u32::MAX } else { 1u32.wrapping_shl(e as u32).wrapping_sub(1) };
        } else {
            let r =
                pow_f64_i32_0(log_uniform_int_distribution_param_type::<i32, u32>::absl_base_const_1ecd7(p) as f64, d);
            let s = r * log_uniform_int_distribution_param_type::<i32, u32>::absl_base_const_1ecd7(p) as f64 - 1.0;
            base_e = if r > u32::MAX as f64 { u32::MAX } else { rt::f64_to_u32(r) };
            top_e = if s > u32::MAX as f64 { u32::MAX } else { rt::f64_to_u32(s) };
        }
        let lo: u32 = if base_e >= log_uniform_int_distribution_param_type::<i32, u32>::absl_range_const_97e7b(p) {
            log_uniform_int_distribution_param_type::<i32, u32>::absl_range_const_97e7b(p)
        } else {
            base_e
        };
        let hi: u32 = if top_e >= log_uniform_int_distribution_param_type::<i32, u32>::absl_range_const_97e7b(p) {
            log_uniform_int_distribution_param_type::<i32, u32>::absl_range_const_97e7b(p)
        } else {
            top_e
        };
        // choose uniformly over [lo, hi]
        uniform_int_distribution::<i32, u32>::absl_call_FuzzingMockStream_FuzzingMockStream_ref_122_b3164(
            &mut uniform_int_distribution::<i32, u32>::new_i32(lo as i32, hi as i32),
            g,
        ) as u32
    }
}

impl log_uniform_int_distribution<i64, usize> {
    #[inline]
    pub unsafe fn new_i64(min: i64, max: i64, base: i64) -> Self {
        Self { param_: log_uniform_int_distribution_param_type::<i64, usize>::new_i64(min, max, base) }
    }

    #[inline]
    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_134_25d62(
        this: *mut Self,
        g: *mut FuzzingMockStream,
    ) -> i64 {
        // NOLINT(runtime/references)
        Self::absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_139_bfcea(
            this,
            g,
            &raw const (*this).param_,
        )
    }

    #[inline]
    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_139_bfcea(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type<i64, usize>,
    ) -> i64 {
        log_uniform_int_distribution_param_type::<i64, usize>::absl_min_const_3bd73(p).wrapping_add(
            Self::absl_Generate_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_173_5cd20(this, g, p) as i64,
        )
    }

    pub unsafe fn absl_Generate_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_173_5cd20(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type<i64, usize>,
    ) -> usize {
        // sample e over [0, log_range]. Map the results of e to this:
        // 0 => 0
        // 1 => [1, b-1]
        // 2 => [b, (b^2)-1]
        // n => [b^(n-1)..(b^n)-1]
        let e = uniform_int_distribution::<i32, u32>::absl_call_FuzzingMockStream_FuzzingMockStream_ref_122_b3164(
            &mut uniform_int_distribution::<i32, u32>::new_i32(
                0,
                log_uniform_int_distribution_param_type::<i64, usize>::absl_log_range_const_52ee3(p),
            ),
            g,
        );
        if e == 0 {
            return 0;
        }
        let d = e.wrapping_sub(1);
        let base_e: usize;
        let top_e: usize;
        if log_uniform_int_distribution_param_type::<i64, usize>::absl_base_const_1ecd7(p) == 2 {
            base_e = 1usize.wrapping_shl(d as u32);
            top_e = if e >= 64 { usize::MAX } else { 1usize.wrapping_shl(e as u32).wrapping_sub(1) };
        } else {
            let r = pow_f64_i32_0(
                log_uniform_int_distribution_param_type::<i64, usize>::absl_base_const_1ecd7(p) as f64,
                d,
            );
            let s = r * log_uniform_int_distribution_param_type::<i64, usize>::absl_base_const_1ecd7(p) as f64 - 1.0;
            base_e = if r > usize::MAX as f64 { usize::MAX } else { rt::f64_to_usize(r) };
            top_e = if s > usize::MAX as f64 { usize::MAX } else { rt::f64_to_usize(s) };
        }
        let lo: usize = if base_e >= log_uniform_int_distribution_param_type::<i64, usize>::absl_range_const_97e7b(p) {
            log_uniform_int_distribution_param_type::<i64, usize>::absl_range_const_97e7b(p)
        } else {
            base_e
        };
        let hi: usize = if top_e >= log_uniform_int_distribution_param_type::<i64, usize>::absl_range_const_97e7b(p) {
            log_uniform_int_distribution_param_type::<i64, usize>::absl_range_const_97e7b(p)
        } else {
            top_e
        };
        // choose uniformly over [lo, hi]
        uniform_int_distribution::<i64, usize>::absl_call_FuzzingMockStream_FuzzingMockStream_ref_122_05a04(
            &mut uniform_int_distribution::<i64, usize>::new_i64(lo as i64, hi as i64),
            g,
        ) as usize
    }
}

impl log_uniform_int_distribution<isize, usize> {
    #[inline]
    pub unsafe fn new_isize(min: isize, max: isize, base: isize) -> Self {
        Self { param_: log_uniform_int_distribution_param_type::<isize, usize>::new_isize(min, max, base) }
    }

    #[inline]
    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_134_3a224(
        this: *mut Self,
        g: *mut FuzzingMockStream,
    ) -> isize {
        // NOLINT(runtime/references)
        Self::absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_139_0630d(
            this,
            g,
            &raw const (*this).param_,
        )
    }

    #[inline]
    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_139_0630d(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type<isize, usize>,
    ) -> isize {
        log_uniform_int_distribution_param_type::<isize, usize>::absl_min_const_3bd73(p).wrapping_add(
            Self::absl_Generate_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_173_09841(this, g, p) as isize,
        )
    }

    pub unsafe fn absl_Generate_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_173_09841(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type<isize, usize>,
    ) -> usize {
        // sample e over [0, log_range]. Map the results of e to this:
        // 0 => 0
        // 1 => [1, b-1]
        // 2 => [b, (b^2)-1]
        // n => [b^(n-1)..(b^n)-1]
        let e = uniform_int_distribution::<i32, u32>::absl_call_FuzzingMockStream_FuzzingMockStream_ref_122_b3164(
            &mut uniform_int_distribution::<i32, u32>::new_i32(
                0,
                log_uniform_int_distribution_param_type::<isize, usize>::absl_log_range_const_52ee3(p),
            ),
            g,
        );
        if e == 0 {
            return 0;
        }
        let d = e.wrapping_sub(1);
        let base_e: usize;
        let top_e: usize;
        if log_uniform_int_distribution_param_type::<isize, usize>::absl_base_const_1ecd7(p) == 2 {
            base_e = 1usize.wrapping_shl(d as u32);
            top_e = if e >= 64 { usize::MAX } else { 1usize.wrapping_shl(e as u32).wrapping_sub(1) };
        } else {
            let r = pow_f64_i32_0(
                log_uniform_int_distribution_param_type::<isize, usize>::absl_base_const_1ecd7(p) as f64,
                d,
            );
            let s = r * log_uniform_int_distribution_param_type::<isize, usize>::absl_base_const_1ecd7(p) as f64 - 1.0;
            base_e = if r > usize::MAX as f64 { usize::MAX } else { rt::f64_to_usize(r) };
            top_e = if s > usize::MAX as f64 { usize::MAX } else { rt::f64_to_usize(s) };
        }
        let lo: usize = if base_e >= log_uniform_int_distribution_param_type::<isize, usize>::absl_range_const_97e7b(p)
        {
            log_uniform_int_distribution_param_type::<isize, usize>::absl_range_const_97e7b(p)
        } else {
            base_e
        };
        let hi: usize = if top_e >= log_uniform_int_distribution_param_type::<isize, usize>::absl_range_const_97e7b(p) {
            log_uniform_int_distribution_param_type::<isize, usize>::absl_range_const_97e7b(p)
        } else {
            top_e
        };
        // choose uniformly over [lo, hi]
        uniform_int_distribution::<isize, usize>::absl_call_FuzzingMockStream_FuzzingMockStream_ref_122_f2b16(
            &mut uniform_int_distribution::<isize, usize>::new_isize(lo as isize, hi as isize),
            g,
        ) as usize
    }
}

impl log_uniform_int_distribution<i16, u16> {
    #[inline]
    pub unsafe fn new_i16(min: i16, max: i16, base: i16) -> Self {
        Self { param_: log_uniform_int_distribution_param_type::<i16, u16>::new_i16(min, max, base) }
    }

    #[inline]
    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_134_5f0ca(
        this: *mut Self,
        g: *mut FuzzingMockStream,
    ) -> i16 {
        // NOLINT(runtime/references)
        Self::absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_139_68b54(
            this,
            g,
            &raw const (*this).param_,
        )
    }

    #[inline]
    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_139_68b54(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type<i16, u16>,
    ) -> i16 {
        (*p).absl_min_const_9af01().wrapping_add(
            Self::absl_Generate_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_173_a0a39(this, g, p) as i16,
        )
    }

    pub unsafe fn absl_Generate_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_173_a0a39(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type<i16, u16>,
    ) -> u16 {
        // sample e over [0, log_range]. Map the results of e to this:
        // 0 => 0
        // 1 => [1, b-1]
        // 2 => [b, (b^2)-1]
        // n => [b^(n-1)..(b^n)-1]
        let e = uniform_int_distribution::<i32, u32>::absl_call_FuzzingMockStream_FuzzingMockStream_ref_122_b3164(
            &mut uniform_int_distribution::<i32, u32>::new_i32(0, (*p).absl_log_range_const_5dd17()),
            g,
        );
        if e == 0 {
            return 0;
        }
        let d = e.wrapping_sub(1);
        let base_e: u16;
        let top_e: u16;
        if (*p).absl_base_const_9e6c5() == 2 {
            base_e = 1i32.wrapping_shl(d as u32) as u16;
            top_e = if e >= 16 { u16::MAX as i32 } else { 1i32.wrapping_shl(e as u32).wrapping_sub(1) } as u16;
        } else {
            let r = pow_f64_i32_0((*p).absl_base_const_9e6c5() as f64, d);
            let s = r * (*p).absl_base_const_9e6c5() as f64 - 1.0;
            base_e = if r > u16::MAX as f64 { u16::MAX } else { rt::f64_to_u16(r) };
            top_e = if s > u16::MAX as f64 { u16::MAX } else { rt::f64_to_u16(s) };
        }
        let lo: u16 = if base_e >= (*p).absl_range_const_606a9() { (*p).absl_range_const_606a9() } else { base_e };
        let hi: u16 = if top_e >= (*p).absl_range_const_606a9() { (*p).absl_range_const_606a9() } else { top_e };
        // choose uniformly over [lo, hi]
        uniform_int_distribution::<i16, u16>::absl_call_FuzzingMockStream_FuzzingMockStream_ref_122_3b3d3(
            &mut uniform_int_distribution::<i16, u16>::new_i16(lo as i16, hi as i16),
            g,
        ) as u16
    }
}

impl log_uniform_int_distribution<u8, u8> {
    #[inline]
    pub unsafe fn new_u8(min: u8, max: u8, base: u8) -> Self {
        Self { param_: log_uniform_int_distribution_param_type::<u8, u8>::new_u8(min, max, base) }
    }

    #[inline]
    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_134_82f58(
        this: *mut Self,
        g: *mut FuzzingMockStream,
    ) -> u8 {
        // NOLINT(runtime/references)
        Self::absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_139_9301b(
            this,
            g,
            &raw const (*this).param_,
        )
    }

    #[inline]
    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_139_9301b(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type<u8, u8>,
    ) -> u8 {
        (*p).absl_min_const_9af01().wrapping_add(
            Self::absl_Generate_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_173_b09e9(this, g, p),
        )
    }

    pub unsafe fn absl_Generate_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_173_b09e9(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type<u8, u8>,
    ) -> u8 {
        // sample e over [0, log_range]. Map the results of e to this:
        // 0 => 0
        // 1 => [1, b-1]
        // 2 => [b, (b^2)-1]
        // n => [b^(n-1)..(b^n)-1]
        let e = uniform_int_distribution::<i32, u32>::absl_call_FuzzingMockStream_FuzzingMockStream_ref_122_b3164(
            &mut uniform_int_distribution::<i32, u32>::new_i32(0, (*p).absl_log_range_const_5dd17()),
            g,
        );
        if e == 0 {
            return 0;
        }
        let d = e.wrapping_sub(1);
        let base_e: u8;
        let top_e: u8;
        if (*p).absl_base_const_9e6c5() == 2 {
            base_e = 1i32.wrapping_shl(d as u32) as u8;
            top_e = if e >= 8 { u8::MAX as i32 } else { 1i32.wrapping_shl(e as u32).wrapping_sub(1) } as u8;
        } else {
            let r = pow_f64_i32_0((*p).absl_base_const_9e6c5() as f64, d);
            let s = r * (*p).absl_base_const_9e6c5() as f64 - 1.0;
            base_e = if r > u8::MAX as f64 { u8::MAX } else { rt::f64_to_u8(r) };
            top_e = if s > u8::MAX as f64 { u8::MAX } else { rt::f64_to_u8(s) };
        }
        let lo: u8 = if base_e >= (*p).absl_range_const_606a9() { (*p).absl_range_const_606a9() } else { base_e };
        let hi: u8 = if top_e >= (*p).absl_range_const_606a9() { (*p).absl_range_const_606a9() } else { top_e };
        // choose uniformly over [lo, hi]
        uniform_int_distribution::<u8, u8>::absl_call_FuzzingMockStream_FuzzingMockStream_ref_122_72d35(
            &mut uniform_int_distribution::<u8, u8>::new_u8(lo, hi),
            g,
        )
    }
}

impl log_uniform_int_distribution<u32, u32> {
    #[inline]
    pub unsafe fn new_u32(min: u32, max: u32, base: u32) -> Self {
        Self { param_: log_uniform_int_distribution_param_type::<u32, u32>::new_u32(min, max, base) }
    }

    #[inline]
    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_134_b7a0a(
        this: *mut Self,
        g: *mut FuzzingMockStream,
    ) -> u32 {
        // NOLINT(runtime/references)
        Self::absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_139_7a0ad(
            this,
            g,
            &raw const (*this).param_,
        )
    }

    #[inline]
    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_139_7a0ad(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type<u32, u32>,
    ) -> u32 {
        log_uniform_int_distribution_param_type::<u32, u32>::absl_min_const_3bd73(p).wrapping_add(
            Self::absl_Generate_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_173_92849(this, g, p),
        )
    }

    pub unsafe fn absl_Generate_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_173_92849(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type<u32, u32>,
    ) -> u32 {
        // sample e over [0, log_range]. Map the results of e to this:
        // 0 => 0
        // 1 => [1, b-1]
        // 2 => [b, (b^2)-1]
        // n => [b^(n-1)..(b^n)-1]
        let e = uniform_int_distribution::<i32, u32>::absl_call_FuzzingMockStream_FuzzingMockStream_ref_122_b3164(
            &mut uniform_int_distribution::<i32, u32>::new_i32(
                0,
                log_uniform_int_distribution_param_type::<u32, u32>::absl_log_range_const_52ee3(p),
            ),
            g,
        );
        if e == 0 {
            return 0;
        }
        let d = e.wrapping_sub(1);
        let base_e: u32;
        let top_e: u32;
        if log_uniform_int_distribution_param_type::<u32, u32>::absl_base_const_1ecd7(p) == 2 {
            base_e = 1u32.wrapping_shl(d as u32);
            top_e = if e >= 32 { u32::MAX } else { 1u32.wrapping_shl(e as u32).wrapping_sub(1) };
        } else {
            let r =
                pow_f64_i32_0(log_uniform_int_distribution_param_type::<u32, u32>::absl_base_const_1ecd7(p) as f64, d);
            let s = r * log_uniform_int_distribution_param_type::<u32, u32>::absl_base_const_1ecd7(p) as f64 - 1.0;
            base_e = if r > u32::MAX as f64 { u32::MAX } else { rt::f64_to_u32(r) };
            top_e = if s > u32::MAX as f64 { u32::MAX } else { rt::f64_to_u32(s) };
        }
        let lo: u32 = if base_e >= log_uniform_int_distribution_param_type::<u32, u32>::absl_range_const_97e7b(p) {
            log_uniform_int_distribution_param_type::<u32, u32>::absl_range_const_97e7b(p)
        } else {
            base_e
        };
        let hi: u32 = if top_e >= log_uniform_int_distribution_param_type::<u32, u32>::absl_range_const_97e7b(p) {
            log_uniform_int_distribution_param_type::<u32, u32>::absl_range_const_97e7b(p)
        } else {
            top_e
        };
        // choose uniformly over [lo, hi]
        uniform_int_distribution::<u32, u32>::absl_call_FuzzingMockStream_FuzzingMockStream_ref_122_e84ea(
            &mut uniform_int_distribution::<u32, u32>::new_u32(lo, hi),
            g,
        )
    }
}

impl log_uniform_int_distribution<u64, usize> {
    #[inline]
    pub unsafe fn new_u64(min: u64, max: u64, base: u64) -> Self {
        Self { param_: log_uniform_int_distribution_param_type::<u64, usize>::new_u64(min, max, base) }
    }

    #[inline]
    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_134_c8169(
        this: *mut Self,
        g: *mut FuzzingMockStream,
    ) -> u64 {
        // NOLINT(runtime/references)
        Self::absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_139_8aae6(
            this,
            g,
            &raw const (*this).param_,
        )
    }

    #[inline]
    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_139_8aae6(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type<u64, usize>,
    ) -> u64 {
        log_uniform_int_distribution_param_type::<u64, usize>::absl_min_const_3bd73(p).wrapping_add(
            Self::absl_Generate_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_173_fdb5f(this, g, p) as u64,
        )
    }

    pub unsafe fn absl_Generate_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_173_fdb5f(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type<u64, usize>,
    ) -> usize {
        // sample e over [0, log_range]. Map the results of e to this:
        // 0 => 0
        // 1 => [1, b-1]
        // 2 => [b, (b^2)-1]
        // n => [b^(n-1)..(b^n)-1]
        let e = uniform_int_distribution::<i32, u32>::absl_call_FuzzingMockStream_FuzzingMockStream_ref_122_b3164(
            &mut uniform_int_distribution::<i32, u32>::new_i32(
                0,
                log_uniform_int_distribution_param_type::<u64, usize>::absl_log_range_const_52ee3(p),
            ),
            g,
        );
        if e == 0 {
            return 0;
        }
        let d = e.wrapping_sub(1);
        let base_e: usize;
        let top_e: usize;
        if log_uniform_int_distribution_param_type::<u64, usize>::absl_base_const_1ecd7(p) == 2 {
            base_e = 1usize.wrapping_shl(d as u32);
            top_e = if e >= 64 { usize::MAX } else { 1usize.wrapping_shl(e as u32).wrapping_sub(1) };
        } else {
            let r = pow_f64_i32_0(
                log_uniform_int_distribution_param_type::<u64, usize>::absl_base_const_1ecd7(p) as f64,
                d,
            );
            let s = r * log_uniform_int_distribution_param_type::<u64, usize>::absl_base_const_1ecd7(p) as f64 - 1.0;
            base_e = if r > usize::MAX as f64 { usize::MAX } else { rt::f64_to_usize(r) };
            top_e = if s > usize::MAX as f64 { usize::MAX } else { rt::f64_to_usize(s) };
        }
        let lo: usize = if base_e >= log_uniform_int_distribution_param_type::<u64, usize>::absl_range_const_97e7b(p) {
            log_uniform_int_distribution_param_type::<u64, usize>::absl_range_const_97e7b(p)
        } else {
            base_e
        };
        let hi: usize = if top_e >= log_uniform_int_distribution_param_type::<u64, usize>::absl_range_const_97e7b(p) {
            log_uniform_int_distribution_param_type::<u64, usize>::absl_range_const_97e7b(p)
        } else {
            top_e
        };
        // choose uniformly over [lo, hi]
        uniform_int_distribution::<u64, usize>::absl_call_FuzzingMockStream_FuzzingMockStream_ref_122_f64e1(
            &mut uniform_int_distribution::<u64, usize>::new_u64(lo as u64, hi as u64),
            g,
        ) as usize
    }
}

impl log_uniform_int_distribution<usize, usize> {
    #[inline]
    pub unsafe fn new_usize(min: usize, max: usize, base: usize) -> Self {
        Self { param_: log_uniform_int_distribution_param_type::<usize, usize>::new_usize(min, max, base) }
    }

    #[inline]
    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_134_db1da(
        this: *mut Self,
        g: *mut FuzzingMockStream,
    ) -> usize {
        // NOLINT(runtime/references)
        Self::absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_139_e4a23(
            this,
            g,
            &raw const (*this).param_,
        )
    }

    #[inline]
    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_139_e4a23(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type<usize, usize>,
    ) -> usize {
        log_uniform_int_distribution_param_type::<usize, usize>::absl_min_const_3bd73(p).wrapping_add(
            Self::absl_Generate_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_173_d09d4(this, g, p),
        )
    }

    pub unsafe fn absl_Generate_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_173_d09d4(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type<usize, usize>,
    ) -> usize {
        // sample e over [0, log_range]. Map the results of e to this:
        // 0 => 0
        // 1 => [1, b-1]
        // 2 => [b, (b^2)-1]
        // n => [b^(n-1)..(b^n)-1]
        let e = uniform_int_distribution::<i32, u32>::absl_call_FuzzingMockStream_FuzzingMockStream_ref_122_b3164(
            &mut uniform_int_distribution::<i32, u32>::new_i32(
                0,
                log_uniform_int_distribution_param_type::<usize, usize>::absl_log_range_const_52ee3(p),
            ),
            g,
        );
        if e == 0 {
            return 0;
        }
        let d = e.wrapping_sub(1);
        let base_e: usize;
        let top_e: usize;
        if log_uniform_int_distribution_param_type::<usize, usize>::absl_base_const_1ecd7(p) == 2 {
            base_e = 1usize.wrapping_shl(d as u32);
            top_e = if e >= 64 { usize::MAX } else { 1usize.wrapping_shl(e as u32).wrapping_sub(1) };
        } else {
            let r = pow_f64_i32_0(
                log_uniform_int_distribution_param_type::<usize, usize>::absl_base_const_1ecd7(p) as f64,
                d,
            );
            let s = r * log_uniform_int_distribution_param_type::<usize, usize>::absl_base_const_1ecd7(p) as f64 - 1.0;
            base_e = if r > usize::MAX as f64 { usize::MAX } else { rt::f64_to_usize(r) };
            top_e = if s > usize::MAX as f64 { usize::MAX } else { rt::f64_to_usize(s) };
        }
        let lo: usize = if base_e >= log_uniform_int_distribution_param_type::<usize, usize>::absl_range_const_97e7b(p)
        {
            log_uniform_int_distribution_param_type::<usize, usize>::absl_range_const_97e7b(p)
        } else {
            base_e
        };
        let hi: usize = if top_e >= log_uniform_int_distribution_param_type::<usize, usize>::absl_range_const_97e7b(p) {
            log_uniform_int_distribution_param_type::<usize, usize>::absl_range_const_97e7b(p)
        } else {
            top_e
        };
        // choose uniformly over [lo, hi]
        uniform_int_distribution::<usize, usize>::absl_call_FuzzingMockStream_FuzzingMockStream_ref_122_5e44d(
            &mut uniform_int_distribution::<usize, usize>::new_usize(lo, hi),
            g,
        )
    }
}

impl log_uniform_int_distribution<u16, u16> {
    #[inline]
    pub unsafe fn new_u16(min: u16, max: u16, base: u16) -> Self {
        Self { param_: log_uniform_int_distribution_param_type::<u16, u16>::new_u16(min, max, base) }
    }

    #[inline]
    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_134_c151e(
        this: *mut Self,
        g: *mut FuzzingMockStream,
    ) -> u16 {
        // NOLINT(runtime/references)
        Self::absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_139_f3018(
            this,
            g,
            &raw const (*this).param_,
        )
    }

    #[inline]
    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_139_f3018(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type<u16, u16>,
    ) -> u16 {
        (*p).absl_min_const_9af01().wrapping_add(
            Self::absl_Generate_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_173_0b0b3(this, g, p),
        )
    }

    pub unsafe fn absl_Generate_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_173_0b0b3(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const log_uniform_int_distribution_param_type<u16, u16>,
    ) -> u16 {
        // sample e over [0, log_range]. Map the results of e to this:
        // 0 => 0
        // 1 => [1, b-1]
        // 2 => [b, (b^2)-1]
        // n => [b^(n-1)..(b^n)-1]
        let e = uniform_int_distribution::<i32, u32>::absl_call_FuzzingMockStream_FuzzingMockStream_ref_122_b3164(
            &mut uniform_int_distribution::<i32, u32>::new_i32(0, (*p).absl_log_range_const_5dd17()),
            g,
        );
        if e == 0 {
            return 0;
        }
        let d = e.wrapping_sub(1);
        let base_e: u16;
        let top_e: u16;
        if (*p).absl_base_const_9e6c5() == 2 {
            base_e = 1i32.wrapping_shl(d as u32) as u16;
            top_e = if e >= 16 { u16::MAX as i32 } else { 1i32.wrapping_shl(e as u32).wrapping_sub(1) } as u16;
        } else {
            let r = pow_f64_i32_0((*p).absl_base_const_9e6c5() as f64, d);
            let s = r * (*p).absl_base_const_9e6c5() as f64 - 1.0;
            base_e = if r > u16::MAX as f64 { u16::MAX } else { rt::f64_to_u16(r) };
            top_e = if s > u16::MAX as f64 { u16::MAX } else { rt::f64_to_u16(s) };
        }
        let lo: u16 = if base_e >= (*p).absl_range_const_606a9() { (*p).absl_range_const_606a9() } else { base_e };
        let hi: u16 = if top_e >= (*p).absl_range_const_606a9() { (*p).absl_range_const_606a9() } else { top_e };
        // choose uniformly over [lo, hi]
        uniform_int_distribution::<u16, u16>::absl_call_FuzzingMockStream_FuzzingMockStream_ref_122_acbf9(
            &mut uniform_int_distribution::<u16, u16>::new_u16(lo, hi),
            g,
        )
    }
}
