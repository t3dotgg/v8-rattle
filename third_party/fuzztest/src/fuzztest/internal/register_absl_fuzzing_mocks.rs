// Copyright 2025 Google LLC
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/fuzztest/src/fuzztest/internal/register_absl_fuzzing_mocks.cc

use std::marker::PhantomData;
use crate::imports::{log_with_f64, nexttoward};
use crate::lib::{math, type_traits};
use crate::lib::absl::base::fast_type_id::{
    fast_type_id_fn, fast_type_id_fn_10, fast_type_id_fn_100, fast_type_id_fn_101, fast_type_id_fn_102,
    fast_type_id_fn_103, fast_type_id_fn_104, fast_type_id_fn_105, fast_type_id_fn_106, fast_type_id_fn_107,
    fast_type_id_fn_108, fast_type_id_fn_109, fast_type_id_fn_11, fast_type_id_fn_110, fast_type_id_fn_12,
    fast_type_id_fn_13, fast_type_id_fn_14, fast_type_id_fn_15, fast_type_id_fn_16, fast_type_id_fn_17,
    fast_type_id_fn_18, fast_type_id_fn_19, fast_type_id_fn_2, fast_type_id_fn_20, fast_type_id_fn_21,
    fast_type_id_fn_22, fast_type_id_fn_23, fast_type_id_fn_24, fast_type_id_fn_25, fast_type_id_fn_26,
    fast_type_id_fn_27, fast_type_id_fn_28, fast_type_id_fn_29, fast_type_id_fn_3, fast_type_id_fn_30,
    fast_type_id_fn_31, fast_type_id_fn_32, fast_type_id_fn_33, fast_type_id_fn_34, fast_type_id_fn_35,
    fast_type_id_fn_36, fast_type_id_fn_37, fast_type_id_fn_38, fast_type_id_fn_39, fast_type_id_fn_4,
    fast_type_id_fn_40, fast_type_id_fn_41, fast_type_id_fn_42, fast_type_id_fn_43, fast_type_id_fn_44,
    fast_type_id_fn_45, fast_type_id_fn_46, fast_type_id_fn_47, fast_type_id_fn_48, fast_type_id_fn_49,
    fast_type_id_fn_5, fast_type_id_fn_50, fast_type_id_fn_51, fast_type_id_fn_52, fast_type_id_fn_53,
    fast_type_id_fn_54, fast_type_id_fn_55, fast_type_id_fn_56, fast_type_id_fn_57, fast_type_id_fn_58,
    fast_type_id_fn_59, fast_type_id_fn_6, fast_type_id_fn_60, fast_type_id_fn_61, fast_type_id_fn_62,
    fast_type_id_fn_63, fast_type_id_fn_64, fast_type_id_fn_65, fast_type_id_fn_66, fast_type_id_fn_67,
    fast_type_id_fn_68, fast_type_id_fn_69, fast_type_id_fn_7, fast_type_id_fn_70, fast_type_id_fn_71,
    fast_type_id_fn_72, fast_type_id_fn_73, fast_type_id_fn_74, fast_type_id_fn_75, fast_type_id_fn_76,
    fast_type_id_fn_77, fast_type_id_fn_78, fast_type_id_fn_79, fast_type_id_fn_8, fast_type_id_fn_80,
    fast_type_id_fn_81, fast_type_id_fn_82, fast_type_id_fn_83, fast_type_id_fn_84, fast_type_id_fn_85,
    fast_type_id_fn_86, fast_type_id_fn_87, fast_type_id_fn_88, fast_type_id_fn_89, fast_type_id_fn_9,
    fast_type_id_fn_90, fast_type_id_fn_91, fast_type_id_fn_92, fast_type_id_fn_93, fast_type_id_fn_94,
    fast_type_id_fn_95, fast_type_id_fn_96, fast_type_id_fn_97, fast_type_id_fn_98, fast_type_id_fn_99,
};
use crate::lib::absl::functional::function_ref::FunctionRef_5;
use crate::lib::absl::random::beta_distribution::beta_distribution;
use crate::lib::absl::random::distributions::{INTERVAL_CLOSED_CLOSED, INTERVAL_CLOSED_OPEN};
use crate::lib::absl::random::exponential_distribution::exponential_distribution;
use crate::lib::absl::random::gaussian_distribution::gaussian_distribution;
use crate::lib::absl::random::internal::uniform_helper::{
    IntervalClosedClosedTag, IntervalClosedOpenTag, IntervalOpenClosedTag, IntervalOpenOpenTag,
};
use crate::lib::absl::random::log_uniform_int_distribution::log_uniform_int_distribution;
use crate::lib::absl::random::poisson_distribution::poisson_distribution;
use crate::lib::absl::random::uniform_int_distribution::uniform_int_distribution;
use crate::lib::absl::random::uniform_real_distribution::uniform_real_distribution;
use crate::lib::absl::random::zipf_distribution::zipf_distribution;
use crate::lib::absl::utility::utility::{apply, apply_impl_uniform, apply_ref, apply_ref_2};
use crate::lib::tuple::{
    GetBigint, TupleI16, TupleI32_2, TupleI64, TupleI8, TupleI8I8, TupleIsize, TupleU16, TupleU32_2, TupleU64, TupleU8,
    TupleUsize, tuple, tuple_0,
};
use crate::lib::type_traits::{CallWithF64, CallWithI8, CallWithI8AndValue, CallWithLambda, CallWithLambda_2, CallWithMean};
use crate::src::copies::lib::tuple::{TupleI32I32, TupleU16U16, TupleU32U32};
use crate::src::regexp::regexp_bytecode_generator::{Get, GetI8};
use crate::test_::unittests::copies::lib::tuple::{
    TupleF32, TupleF32F32, TupleF64, TupleF64F64, TupleI16I16, TupleU8U8, TupleUsizeUsize,
};
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::{
    FuzzingMockStream, FuzzingMockStreamInstruction,
};
use rt::{Place as _, Ptr, Text as _};

/// Bernoulli
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplBernoulli {
    pub urbg: FuzzingMockStream,
}

impl ImplBernoulli {
    #[inline]
    pub unsafe fn call(&self, p: f64) -> bool {
        // Just generate a boolean; mostly ignoring p.
        // The 0/1 cases are special cased to avoid returning false on constants.
        if p <= 0.0 {
            return false;
        } else if p >= 1.0 {
            return true;
        }
        match self.urbg.instruction() {
            FuzzingMockStreamInstruction::Min => return false,
            FuzzingMockStreamInstruction::Max => return true,
            FuzzingMockStreamInstruction::Mean => return p >= 0.5,
            _ => {}
        }
        (self.urbg.get_int_value_u8() & 1) != 0
    }
}

/// Beta
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplBeta<RealType> {
    pub urbg: FuzzingMockStream,
    pub _of: PhantomData<RealType>,
}

impl ImplBeta<f64> {
    #[inline]
    pub unsafe fn call(&self, a: f64, b: f64) -> f64 {
        match self.urbg.instruction() {
            FuzzingMockStreamInstruction::Min => return 0.0,
            FuzzingMockStreamInstruction::Max => return 1.0,
            FuzzingMockStreamInstruction::Mean => {
                // mean
                return a / (a + b);
            }
            _ => {}
        }
        Ptr::to(&mut beta_distribution::<f64>::new(a, b)).call(self.urbg.p())
    }
}

impl ImplBeta<f32> {
    #[inline]
    pub unsafe fn call(&self, a: f32, b: f32) -> f32 {
        match self.urbg.instruction() {
            FuzzingMockStreamInstruction::Min => return 0.0f64 as f32,
            FuzzingMockStreamInstruction::Max => return 1.0f64 as f32,
            FuzzingMockStreamInstruction::Mean => {
                // mean
                return a / (a + b);
            }
            _ => {}
        }
        Ptr::to(&mut beta_distribution::<f32>::new(a, b)).call(self.urbg.p())
    }
}

rt::forward!(ImplBeta<f64> as CallWithF64<f64>: call(&self, a: f64, b: f64) -> f64 = Self::call);
rt::forward!(ImplBeta<f32> as CallWithF64<f32>: call(&self, a: f32, b: f32) -> f32 = Self::call);

/// Exponential
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplExponential<RealType> {
    pub urbg: FuzzingMockStream,
    pub _of: PhantomData<RealType>,
}

impl ImplExponential<f64> {
    #[inline]
    pub unsafe fn call(&self, lambda: f64) -> f64 {
        match self.urbg.instruction() {
            FuzzingMockStreamInstruction::Min => return 0.0,
            FuzzingMockStreamInstruction::Mean => {
                // mean
                return 1.0 / lambda;
            }
            FuzzingMockStreamInstruction::Max => return f64::MAX,
            FuzzingMockStreamInstruction::AlternateVariate => {
                return Ptr::to(&mut uniform_real_distribution::<f64>::with_lo(0.0, f64::MAX)).call(self.urbg.p());
            }
            _ => {}
        }
        Ptr::to(&mut exponential_distribution::new(lambda)).call(self.urbg.p())
    }
}

impl ImplExponential<f32> {
    #[inline]
    pub unsafe fn call(&self, lambda: f32) -> f32 {
        match self.urbg.instruction() {
            FuzzingMockStreamInstruction::Min => return 0.0,
            FuzzingMockStreamInstruction::Mean => {
                // mean
                return 1.0 / lambda;
            }
            FuzzingMockStreamInstruction::Max => return f32::MAX,
            FuzzingMockStreamInstruction::AlternateVariate => {
                return Ptr::to(&mut uniform_real_distribution::<f32>::with_lo(0.0, f32::MAX)).call(self.urbg.p());
            }
            _ => {}
        }
        Ptr::to(&mut exponential_distribution::new(lambda)).call(self.urbg.p())
    }
}

rt::forward!(ImplExponential<f64> as CallWithLambda_2<f64>: call(&self, lambda: f64) -> f64 = Self::call);
rt::forward!(ImplExponential<f32> as CallWithLambda_2<f32>: call(&self, lambda: f32) -> f32 = Self::call);

/// Gaussian
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplGaussian<RealType> {
    pub urbg: FuzzingMockStream,
    pub _of: PhantomData<RealType>,
}

impl ImplGaussian<f64> {
    #[inline]
    pub unsafe fn call(&self, mean: f64, sigma: f64) -> f64 {
        let ten_sigma = sigma * 1e01;
        match self.urbg.instruction() {
            // Technically the min/max are -inf/+inf.
            FuzzingMockStreamInstruction::Min => return -f64::MAX,
            FuzzingMockStreamInstruction::Max => return f64::MAX,
            FuzzingMockStreamInstruction::Mean => return mean,
            FuzzingMockStreamInstruction::AlternateVariate => {
                // this makes unlikely values much more likely.
                return Ptr::to(&mut uniform_real_distribution::with_lo(mean - ten_sigma, mean + ten_sigma))
                    .call(self.urbg.p());
            }
            _ => {}
        }
        Ptr::to(&mut gaussian_distribution::new(mean, sigma)).call(self.urbg.p())
    }
}

impl ImplGaussian<f32> {
    #[inline]
    pub unsafe fn call(&self, mean: f32, sigma: f32) -> f32 {
        let ten_sigma = sigma * 1e01;
        match self.urbg.instruction() {
            // Technically the min/max are -inf/+inf.
            FuzzingMockStreamInstruction::Min => return -f32::MAX,
            FuzzingMockStreamInstruction::Max => return f32::MAX,
            FuzzingMockStreamInstruction::Mean => return mean,
            FuzzingMockStreamInstruction::AlternateVariate => {
                // this makes unlikely values much more likely.
                return Ptr::to(&mut uniform_real_distribution::with_lo(mean - ten_sigma, mean + ten_sigma))
                    .call(self.urbg.p());
            }
            _ => {}
        }
        Ptr::to(&mut gaussian_distribution::new(mean, sigma)).call(self.urbg.p())
    }
}

rt::forward!(ImplGaussian<f64> as CallWithMean<f64>: call(&self, mean: f64, sigma: f64) -> f64 = Self::call);
rt::forward!(ImplGaussian<f32> as CallWithMean<f32>: call(&self, mean: f32, sigma: f32) -> f32 = Self::call);

/// LogUniform
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplLogUniform<IntType> {
    pub urbg: FuzzingMockStream,
    pub _of: PhantomData<IntType>,
}

impl ImplLogUniform<i8> {
    #[inline]
    pub unsafe fn call(&self, a: i8, b: i8, base: i8) -> i8 {
        match self.urbg.instruction() {
            FuzzingMockStreamInstruction::Min => return a,
            FuzzingMockStreamInstruction::Max => return b,
            FuzzingMockStreamInstruction::Mean => {
                if a > 0 && b > a {
                    let log_b_over_a = log_with_f64(b as f64 / a as i32 as f64);
                    return rt::f64_to_i8((b as i32 - a as i32) as f64 / log_b_over_a);
                }
            }
            FuzzingMockStreamInstruction::AlternateVariate => {
                return self.urbg.get_int_value_in_range((b as i32 - a as i32) as usize).wrapping_add(a);
            }
            _ => {}
        }
        Ptr::to(&mut log_uniform_int_distribution::<i8, u8>::new(a, b, base)).call(self.urbg.p())
    }
}

impl ImplLogUniform<i32> {
    #[inline]
    pub unsafe fn call(&self, a: i32, b: i32, base: i32) -> i32 {
        match self.urbg.instruction() {
            FuzzingMockStreamInstruction::Min => return a,
            FuzzingMockStreamInstruction::Max => return b,
            FuzzingMockStreamInstruction::Mean => {
                if a > 0 && b > a {
                    let log_b_over_a = log_with_f64(b as f64 / a as f64);
                    return rt::f64_to_i32((b - a) as f64 / log_b_over_a);
                }
            }
            FuzzingMockStreamInstruction::AlternateVariate => {
                return self.urbg.get_int_value_in_range_i32(b.wrapping_sub(a) as usize).wrapping_add(a);
            }
            _ => {}
        }
        Ptr::to(&mut log_uniform_int_distribution::<i32, u32>::new(a, b, base)).call(self.urbg.p())
    }
}

impl ImplLogUniform<i64> {
    #[inline]
    pub unsafe fn call(&self, a: i64, b: i64, base: i64) -> i64 {
        match self.urbg.instruction() {
            FuzzingMockStreamInstruction::Min => return a,
            FuzzingMockStreamInstruction::Max => return b,
            FuzzingMockStreamInstruction::Mean => {
                if a > 0 && b > a {
                    let log_b_over_a = log_with_f64(b as f64 / a as f64);
                    return rt::f64_to_i64((b - a) as f64 / log_b_over_a);
                }
            }
            FuzzingMockStreamInstruction::AlternateVariate => {
                return self.urbg.get_int_value_in_range_i64(b.wrapping_sub(a) as usize).wrapping_add(a);
            }
            _ => {}
        }
        Ptr::to(&mut log_uniform_int_distribution::<i64, usize>::new(a, b, base)).call(self.urbg.p())
    }
}

impl ImplLogUniform<isize> {
    #[inline]
    pub unsafe fn call(&self, a: isize, b: isize, base: isize) -> isize {
        match self.urbg.instruction() {
            FuzzingMockStreamInstruction::Min => return a,
            FuzzingMockStreamInstruction::Max => return b,
            FuzzingMockStreamInstruction::Mean => {
                if a > 0 && b > a {
                    let log_b_over_a = log_with_f64(b as f64 / a as f64);
                    return rt::f64_to_isize((b - a) as f64 / log_b_over_a);
                }
            }
            FuzzingMockStreamInstruction::AlternateVariate => {
                return self.urbg.get_int_value_in_range_isize(b.wrapping_sub(a) as usize).wrapping_add(a);
            }
            _ => {}
        }
        Ptr::to(&mut log_uniform_int_distribution::<isize, usize>::new(a, b, base)).call(self.urbg.p())
    }
}

impl ImplLogUniform<i16> {
    #[inline]
    pub unsafe fn call(&self, a: i16, b: i16, base: i16) -> i16 {
        match self.urbg.instruction() {
            FuzzingMockStreamInstruction::Min => return a,
            FuzzingMockStreamInstruction::Max => return b,
            FuzzingMockStreamInstruction::Mean => {
                if a > 0 && b > a {
                    let log_b_over_a = log_with_f64(b as f64 / a as i32 as f64);
                    return rt::f64_to_i16((b as i32 - a as i32) as f64 / log_b_over_a);
                }
            }
            FuzzingMockStreamInstruction::AlternateVariate => {
                return self.urbg.get_int_value_in_range_i16((b as i32 - a as i32) as usize).wrapping_add(a);
            }
            _ => {}
        }
        Ptr::to(&mut log_uniform_int_distribution::<i16, u16>::new(a, b, base)).call(self.urbg.p())
    }
}

impl ImplLogUniform<u8> {
    #[inline]
    pub unsafe fn call(&self, a: u8, b: u8, base: u8) -> u8 {
        match self.urbg.instruction() {
            FuzzingMockStreamInstruction::Min => return a,
            FuzzingMockStreamInstruction::Max => return b,
            FuzzingMockStreamInstruction::Mean => {
                if a > 0 && b > a {
                    let log_b_over_a = log_with_f64(b as f64 / a as i32 as f64);
                    return rt::f64_to_u8((b as i32 - a as i32) as f64 / log_b_over_a);
                }
            }
            FuzzingMockStreamInstruction::AlternateVariate => {
                return self.urbg.get_int_value_in_range_u8((b as i32 - a as i32) as usize).wrapping_add(a);
            }
            _ => {}
        }
        Ptr::to(&mut <log_uniform_int_distribution<u8>>::new(a, b, base)).call(self.urbg.p())
    }
}

impl ImplLogUniform<u32> {
    #[inline]
    pub unsafe fn call(&self, a: u32, b: u32, base: u32) -> u32 {
        match self.urbg.instruction() {
            FuzzingMockStreamInstruction::Min => return a,
            FuzzingMockStreamInstruction::Max => return b,
            FuzzingMockStreamInstruction::Mean => {
                if a > 0 && b > a {
                    let log_b_over_a = log_with_f64(b as f64 / a as f64);
                    return rt::f64_to_u32(b.wrapping_sub(a) as f64 / log_b_over_a);
                }
            }
            FuzzingMockStreamInstruction::AlternateVariate => {
                return self.urbg.get_int_value_in_range_u32(b.wrapping_sub(a) as usize).wrapping_add(a);
            }
            _ => {}
        }
        Ptr::to(&mut <log_uniform_int_distribution<u32>>::new(a, b, base)).call(self.urbg.p())
    }
}

impl ImplLogUniform<u64> {
    #[inline]
    pub unsafe fn call(&self, a: u64, b: u64, base: u64) -> u64 {
        match self.urbg.instruction() {
            FuzzingMockStreamInstruction::Min => return a,
            FuzzingMockStreamInstruction::Max => return b,
            FuzzingMockStreamInstruction::Mean => {
                if a > 0 && b > a {
                    let log_b_over_a = log_with_f64(b as f64 / a as f64);
                    return rt::f64_to_u64(b.wrapping_sub(a) as f64 / log_b_over_a);
                }
            }
            FuzzingMockStreamInstruction::AlternateVariate => {
                return self.urbg.get_int_value_in_range_u64(b.wrapping_sub(a) as usize).wrapping_add(a);
            }
            _ => {}
        }
        Ptr::to(&mut log_uniform_int_distribution::<u64, usize>::new(a, b, base)).call(self.urbg.p())
    }
}

impl ImplLogUniform<usize> {
    #[inline]
    pub unsafe fn call(&self, a: usize, b: usize, base: usize) -> usize {
        match self.urbg.instruction() {
            FuzzingMockStreamInstruction::Min => return a,
            FuzzingMockStreamInstruction::Max => return b,
            FuzzingMockStreamInstruction::Mean => {
                if a > 0 && b > a {
                    let log_b_over_a = log_with_f64(b as f64 / a as f64);
                    return rt::f64_to_usize(b.wrapping_sub(a) as f64 / log_b_over_a);
                }
            }
            FuzzingMockStreamInstruction::AlternateVariate => {
                return self.urbg.get_int_value_in_range_usize(b.wrapping_sub(a)).wrapping_add(a);
            }
            _ => {}
        }
        Ptr::to(&mut <log_uniform_int_distribution<usize>>::new(a, b, base)).call(self.urbg.p())
    }
}

impl ImplLogUniform<u16> {
    #[inline]
    pub unsafe fn call(&self, a: u16, b: u16, base: u16) -> u16 {
        match self.urbg.instruction() {
            FuzzingMockStreamInstruction::Min => return a,
            FuzzingMockStreamInstruction::Max => return b,
            FuzzingMockStreamInstruction::Mean => {
                if a > 0 && b > a {
                    let log_b_over_a = log_with_f64(b as f64 / a as i32 as f64);
                    return rt::f64_to_u16((b as i32 - a as i32) as f64 / log_b_over_a);
                }
            }
            FuzzingMockStreamInstruction::AlternateVariate => {
                return self.urbg.get_int_value_in_range_u16((b as i32 - a as i32) as usize).wrapping_add(a);
            }
            _ => {}
        }
        Ptr::to(&mut <log_uniform_int_distribution<u16>>::new(a, b, base)).call(self.urbg.p())
    }
}

impl CallWithI8<i8> for ImplLogUniform<i8> {
    #[inline(always)]
    unsafe fn call(&self, a: i8, b: i8, base: i8) -> i8 { ImplLogUniform::<i8>::call(self, a, b, base) }
}

rt::forward!(ImplLogUniform<i32> as CallWithI8<i32>: call(&self, a: i32, b: i32, base: i32) -> i32 = Self::call);
rt::forward!(ImplLogUniform<i64> as CallWithI8<i64>: call(&self, a: i64, b: i64, base: i64) -> i64 = Self::call);
rt::forward!(ImplLogUniform<isize> as CallWithI8<isize>: call(&self, a: isize, b: isize, base: isize) -> isize = Self::call);
rt::forward!(ImplLogUniform<i16> as CallWithI8<i16>: call(&self, a: i16, b: i16, base: i16) -> i16 = Self::call);
rt::forward!(ImplLogUniform<u8> as CallWithI8<u8>: call(&self, a: u8, b: u8, base: u8) -> u8 = Self::call);
rt::forward!(ImplLogUniform<u32> as CallWithI8<u32>: call(&self, a: u32, b: u32, base: u32) -> u32 = Self::call);
rt::forward!(ImplLogUniform<u64> as CallWithI8<u64>: call(&self, a: u64, b: u64, base: u64) -> u64 = Self::call);
rt::forward!(ImplLogUniform<usize> as CallWithI8<usize>: call(&self, a: usize, b: usize, base: usize) -> usize = Self::call);
rt::forward!(ImplLogUniform<u16> as CallWithI8<u16>: call(&self, a: u16, b: u16, base: u16) -> u16 = Self::call);

/// Poisson
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplPoisson<IntType> {
    pub urbg: FuzzingMockStream,
    pub _of: PhantomData<IntType>,
}

impl ImplPoisson<i8> {
    #[inline]
    pub unsafe fn call(&self, lambda: f64) -> i8 {
        match self.urbg.instruction() {
            FuzzingMockStreamInstruction::Min => return 0,
            FuzzingMockStreamInstruction::Max => return i8::MAX,
            FuzzingMockStreamInstruction::Mean => return rt::f64_to_i8(lambda),
            FuzzingMockStreamInstruction::AlternateVariate => {
                return self.urbg.get_int_value_in_range(i8::MAX as usize);
            }
            _ => {}
        }
        Ptr::to(&mut poisson_distribution::<i8>::new(lambda)).call(self.urbg.p())
    }
}

impl ImplPoisson<i32> {
    #[inline]
    pub unsafe fn call(&self, lambda: f64) -> i32 {
        match self.urbg.instruction() {
            FuzzingMockStreamInstruction::Min => return 0,
            FuzzingMockStreamInstruction::Max => return i32::MAX,
            FuzzingMockStreamInstruction::Mean => return rt::f64_to_i32(lambda),
            FuzzingMockStreamInstruction::AlternateVariate => {
                return self.urbg.get_int_value_in_range_i32(i32::MAX as usize);
            }
            _ => {}
        }
        Ptr::to(&mut poisson_distribution::<i32>::new(lambda)).call(self.urbg.p())
    }
}

impl ImplPoisson<i64> {
    #[inline]
    pub unsafe fn call(&self, lambda: f64) -> i64 {
        match self.urbg.instruction() {
            FuzzingMockStreamInstruction::Min => return 0,
            FuzzingMockStreamInstruction::Max => return i64::MAX,
            FuzzingMockStreamInstruction::Mean => return rt::f64_to_i64(lambda),
            FuzzingMockStreamInstruction::AlternateVariate => {
                return self.urbg.get_int_value_in_range_i64(i64::MAX as usize);
            }
            _ => {}
        }
        Ptr::to(&mut poisson_distribution::<i64>::new(lambda)).call(self.urbg.p())
    }
}

impl ImplPoisson<isize> {
    #[inline]
    pub unsafe fn call(&self, lambda: f64) -> isize {
        match self.urbg.instruction() {
            FuzzingMockStreamInstruction::Min => return 0,
            FuzzingMockStreamInstruction::Max => return isize::MAX,
            FuzzingMockStreamInstruction::Mean => return rt::f64_to_isize(lambda),
            FuzzingMockStreamInstruction::AlternateVariate => {
                return self.urbg.get_int_value_in_range_isize(isize::MAX as usize);
            }
            _ => {}
        }
        Ptr::to(&mut poisson_distribution::<isize>::new(lambda)).call(self.urbg.p())
    }
}

impl ImplPoisson<i16> {
    #[inline]
    pub unsafe fn call(&self, lambda: f64) -> i16 {
        match self.urbg.instruction() {
            FuzzingMockStreamInstruction::Min => return 0,
            FuzzingMockStreamInstruction::Max => return i16::MAX,
            FuzzingMockStreamInstruction::Mean => return rt::f64_to_i16(lambda),
            FuzzingMockStreamInstruction::AlternateVariate => {
                return self.urbg.get_int_value_in_range_i16(i16::MAX as usize);
            }
            _ => {}
        }
        Ptr::to(&mut poisson_distribution::<i16>::new(lambda)).call(self.urbg.p())
    }
}

impl ImplPoisson<u8> {
    #[inline]
    pub unsafe fn call(&self, lambda: f64) -> u8 {
        match self.urbg.instruction() {
            FuzzingMockStreamInstruction::Min => return 0,
            FuzzingMockStreamInstruction::Max => return u8::MAX,
            FuzzingMockStreamInstruction::Mean => return rt::f64_to_u8(lambda),
            FuzzingMockStreamInstruction::AlternateVariate => {
                return self.urbg.get_int_value_in_range_u8(u8::MAX as usize);
            }
            _ => {}
        }
        Ptr::to(&mut poisson_distribution::<u8>::new(lambda)).call(self.urbg.p())
    }
}

impl ImplPoisson<u32> {
    #[inline]
    pub unsafe fn call(&self, lambda: f64) -> u32 {
        match self.urbg.instruction() {
            FuzzingMockStreamInstruction::Min => return 0,
            FuzzingMockStreamInstruction::Max => return u32::MAX,
            FuzzingMockStreamInstruction::Mean => return rt::f64_to_u32(lambda),
            FuzzingMockStreamInstruction::AlternateVariate => {
                return self.urbg.get_int_value_in_range_u32(u32::MAX as usize);
            }
            _ => {}
        }
        Ptr::to(&mut poisson_distribution::<u32>::new(lambda)).call(self.urbg.p())
    }
}

impl ImplPoisson<u64> {
    #[inline]
    pub unsafe fn call(&self, lambda: f64) -> u64 {
        match self.urbg.instruction() {
            FuzzingMockStreamInstruction::Min => return 0,
            FuzzingMockStreamInstruction::Max => return u64::MAX,
            FuzzingMockStreamInstruction::Mean => return rt::f64_to_u64(lambda),
            FuzzingMockStreamInstruction::AlternateVariate => {
                return self.urbg.get_int_value_in_range_u64(u64::MAX as usize);
            }
            _ => {}
        }
        Ptr::to(&mut poisson_distribution::<u64>::new(lambda)).call(self.urbg.p())
    }
}

impl ImplPoisson<usize> {
    #[inline]
    pub unsafe fn call(&self, lambda: f64) -> usize {
        match self.urbg.instruction() {
            FuzzingMockStreamInstruction::Min => return 0,
            FuzzingMockStreamInstruction::Max => return usize::MAX,
            FuzzingMockStreamInstruction::Mean => return rt::f64_to_usize(lambda),
            FuzzingMockStreamInstruction::AlternateVariate => {
                return self.urbg.get_int_value_in_range_usize(usize::MAX);
            }
            _ => {}
        }
        Ptr::to(&mut poisson_distribution::<usize>::new(lambda)).call(self.urbg.p())
    }
}

impl ImplPoisson<u16> {
    #[inline]
    pub unsafe fn call(&self, lambda: f64) -> u16 {
        match self.urbg.instruction() {
            FuzzingMockStreamInstruction::Min => return 0,
            FuzzingMockStreamInstruction::Max => return u16::MAX,
            FuzzingMockStreamInstruction::Mean => return rt::f64_to_u16(lambda),
            FuzzingMockStreamInstruction::AlternateVariate => {
                return self.urbg.get_int_value_in_range_u16(u16::MAX as usize);
            }
            _ => {}
        }
        Ptr::to(&mut poisson_distribution::<u16>::new(lambda)).call(self.urbg.p())
    }
}

impl CallWithLambda<i8> for ImplPoisson<i8> {
    #[inline(always)]
    unsafe fn call(&self, lambda: f64) -> i8 { ImplPoisson::<i8>::call(self, lambda) }
}

rt::forward!(ImplPoisson<i32> as CallWithLambda<i32>: call(&self, lambda: f64) -> i32 = Self::call);
rt::forward!(ImplPoisson<i64> as CallWithLambda<i64>: call(&self, lambda: f64) -> i64 = Self::call);
rt::forward!(ImplPoisson<isize> as CallWithLambda<isize>: call(&self, lambda: f64) -> isize = Self::call);
rt::forward!(ImplPoisson<i16> as CallWithLambda<i16>: call(&self, lambda: f64) -> i16 = Self::call);
rt::forward!(ImplPoisson<u8> as CallWithLambda<u8>: call(&self, lambda: f64) -> u8 = Self::call);
rt::forward!(ImplPoisson<u32> as CallWithLambda<u32>: call(&self, lambda: f64) -> u32 = Self::call);
rt::forward!(ImplPoisson<u64> as CallWithLambda<u64>: call(&self, lambda: f64) -> u64 = Self::call);
rt::forward!(ImplPoisson<usize> as CallWithLambda<usize>: call(&self, lambda: f64) -> usize = Self::call);
rt::forward!(ImplPoisson<u16> as CallWithLambda<u16>: call(&self, lambda: f64) -> u16 = Self::call);

/// Zipf
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplZipf<IntType> {
    pub urbg: FuzzingMockStream,
    pub _of: PhantomData<IntType>,
}

impl ImplZipf<i8> {
    #[inline]
    pub unsafe fn call(&self, k: i8, q: f64, v: f64) -> i8 {
        match self.urbg.instruction() {
            FuzzingMockStreamInstruction::Min => return 0,
            FuzzingMockStreamInstruction::Max => return k,
            FuzzingMockStreamInstruction::AlternateVariate => return self.urbg.get_int_value_in_range(k as usize),
            _ => {}
        }
        Ptr::to(&mut zipf_distribution::new(k, q, v)).call(self.urbg.p())
    }
}

impl ImplZipf<i32> {
    #[inline]
    pub unsafe fn call(&self, k: i32, q: f64, v: f64) -> i32 {
        match self.urbg.instruction() {
            FuzzingMockStreamInstruction::Min => return 0,
            FuzzingMockStreamInstruction::Max => return k,
            FuzzingMockStreamInstruction::AlternateVariate => return self.urbg.get_int_value_in_range_i32(k as usize),
            _ => {}
        }
        Ptr::to(&mut zipf_distribution::new(k, q, v)).call(self.urbg.p())
    }
}

impl ImplZipf<i64> {
    #[inline]
    pub unsafe fn call(&self, k: i64, q: f64, v: f64) -> i64 {
        match self.urbg.instruction() {
            FuzzingMockStreamInstruction::Min => return 0,
            FuzzingMockStreamInstruction::Max => return k,
            FuzzingMockStreamInstruction::AlternateVariate => return self.urbg.get_int_value_in_range_i64(k as usize),
            _ => {}
        }
        Ptr::to(&mut zipf_distribution::new(k, q, v)).call(self.urbg.p())
    }
}

impl ImplZipf<isize> {
    #[inline]
    pub unsafe fn call(&self, k: isize, q: f64, v: f64) -> isize {
        match self.urbg.instruction() {
            FuzzingMockStreamInstruction::Min => return 0,
            FuzzingMockStreamInstruction::Max => return k,
            FuzzingMockStreamInstruction::AlternateVariate => {
                return self.urbg.get_int_value_in_range_isize(k as usize);
            }
            _ => {}
        }
        Ptr::to(&mut zipf_distribution::new(k, q, v)).call(self.urbg.p())
    }
}

impl ImplZipf<i16> {
    #[inline]
    pub unsafe fn call(&self, k: i16, q: f64, v: f64) -> i16 {
        match self.urbg.instruction() {
            FuzzingMockStreamInstruction::Min => return 0,
            FuzzingMockStreamInstruction::Max => return k,
            FuzzingMockStreamInstruction::AlternateVariate => return self.urbg.get_int_value_in_range_i16(k as usize),
            _ => {}
        }
        Ptr::to(&mut zipf_distribution::new(k, q, v)).call(self.urbg.p())
    }
}

impl ImplZipf<u8> {
    #[inline]
    pub unsafe fn call(&self, k: u8, q: f64, v: f64) -> u8 {
        match self.urbg.instruction() {
            FuzzingMockStreamInstruction::Min => return 0,
            FuzzingMockStreamInstruction::Max => return k,
            FuzzingMockStreamInstruction::AlternateVariate => return self.urbg.get_int_value_in_range_u8(k as usize),
            _ => {}
        }
        Ptr::to(&mut zipf_distribution::new(k, q, v)).call(self.urbg.p())
    }
}

impl ImplZipf<u32> {
    #[inline]
    pub unsafe fn call(&self, k: u32, q: f64, v: f64) -> u32 {
        match self.urbg.instruction() {
            FuzzingMockStreamInstruction::Min => return 0,
            FuzzingMockStreamInstruction::Max => return k,
            FuzzingMockStreamInstruction::AlternateVariate => return self.urbg.get_int_value_in_range_u32(k as usize),
            _ => {}
        }
        Ptr::to(&mut zipf_distribution::new(k, q, v)).call(self.urbg.p())
    }
}

impl ImplZipf<u64> {
    #[inline]
    pub unsafe fn call(&self, k: u64, q: f64, v: f64) -> u64 {
        match self.urbg.instruction() {
            FuzzingMockStreamInstruction::Min => return 0,
            FuzzingMockStreamInstruction::Max => return k,
            FuzzingMockStreamInstruction::AlternateVariate => return self.urbg.get_int_value_in_range_u64(k as usize),
            _ => {}
        }
        Ptr::to(&mut zipf_distribution::new(k, q, v)).call(self.urbg.p())
    }
}

impl ImplZipf<usize> {
    #[inline]
    pub unsafe fn call(&self, k: usize, q: f64, v: f64) -> usize {
        match self.urbg.instruction() {
            FuzzingMockStreamInstruction::Min => return 0,
            FuzzingMockStreamInstruction::Max => return k,
            FuzzingMockStreamInstruction::AlternateVariate => return self.urbg.get_int_value_in_range_usize(k),
            _ => {}
        }
        Ptr::to(&mut zipf_distribution::new(k, q, v)).call(self.urbg.p())
    }
}

impl ImplZipf<u16> {
    #[inline]
    pub unsafe fn call(&self, k: u16, q: f64, v: f64) -> u16 {
        match self.urbg.instruction() {
            FuzzingMockStreamInstruction::Min => return 0,
            FuzzingMockStreamInstruction::Max => return k,
            FuzzingMockStreamInstruction::AlternateVariate => return self.urbg.get_int_value_in_range_u16(k as usize),
            _ => {}
        }
        Ptr::to(&mut zipf_distribution::new(k, q, v)).call(self.urbg.p())
    }
}

impl CallWithI8AndValue<i8> for ImplZipf<i8> {
    #[inline(always)]
    unsafe fn call(&self, k: i8, q: f64, v: f64) -> i8 { ImplZipf::<i8>::call(self, k, q, v) }
}

rt::forward!(ImplZipf<i32> as CallWithI8AndValue<i32>: call(&self, k: i32, q: f64, v: f64) -> i32 = Self::call);
rt::forward!(ImplZipf<i64> as CallWithI8AndValue<i64>: call(&self, k: i64, q: f64, v: f64) -> i64 = Self::call);
rt::forward!(ImplZipf<isize> as CallWithI8AndValue<isize>: call(&self, k: isize, q: f64, v: f64) -> isize = Self::call);
rt::forward!(ImplZipf<i16> as CallWithI8AndValue<i16>: call(&self, k: i16, q: f64, v: f64) -> i16 = Self::call);
rt::forward!(ImplZipf<u8> as CallWithI8AndValue<u8>: call(&self, k: u8, q: f64, v: f64) -> u8 = Self::call);
rt::forward!(ImplZipf<u32> as CallWithI8AndValue<u32>: call(&self, k: u32, q: f64, v: f64) -> u32 = Self::call);
rt::forward!(ImplZipf<u64> as CallWithI8AndValue<u64>: call(&self, k: u64, q: f64, v: f64) -> u64 = Self::call);
rt::forward!(ImplZipf<usize> as CallWithI8AndValue<usize>: call(&self, k: usize, q: f64, v: f64) -> usize = Self::call);
rt::forward!(ImplZipf<u16> as CallWithI8AndValue<u16>: call(&self, k: u16, q: f64, v: f64) -> u16 = Self::call);

/// Uniform
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplUniform<R> {
    pub urbg: FuzzingMockStream,
    pub _of: PhantomData<R>,
}

impl ImplUniform<i8> {
    #[inline]
    pub unsafe fn call_with_interval_closed_closed_tag(&self, p1: IntervalClosedClosedTag, min: i8, max: i8) -> i8 {
        // Only int-typed calls should reach here.
        match self.urbg.instruction() {
            FuzzingMockStreamInstruction::Min => return min,
            FuzzingMockStreamInstruction::Max => return max,
            FuzzingMockStreamInstruction::Mean => return min.wrapping_add(((max as i32 - min as i32) / 2) as i8),
            FuzzingMockStreamInstruction::AlternateVariate => {
                // This is non-uniform, but it consumes fewer bytes from data stream.
                return min.wrapping_add(self.urbg.get_int_value_in_range((max as usize).wrapping_sub(min as usize)));
            }
            _ => {}
        }
        // Fallback to absl::uniform_int_distribution.
        Ptr::to(&mut uniform_int_distribution::<i8, u8>::new(min, max)).call(self.urbg.p())
    }

    #[inline]
    pub unsafe fn call_with_interval_closed_open_tag(&self, p1: IntervalClosedOpenTag, min: i8, max: i8) -> i8 {
        self.call_with_interval_closed_closed_tag(INTERVAL_CLOSED_CLOSED, min, max.wrapping_sub(1))
    }

    #[inline]
    pub unsafe fn call_with_interval_open_open_tag(&self, p1: IntervalOpenOpenTag, min: i8, max: i8) -> i8 {
        self.call_with_interval_closed_open_tag(INTERVAL_CLOSED_OPEN, min.wrapping_add(1), max)
    }

    #[inline]
    pub unsafe fn call_with_interval_open_closed_tag(&self, p1: IntervalOpenClosedTag, min: i8, max: i8) -> i8 {
        self.call_with_interval_closed_closed_tag(INTERVAL_CLOSED_CLOSED, min.wrapping_add(1), max)
    }
}

impl ImplUniform<f64> {
    #[inline]
    pub unsafe fn call_with_interval_closed_closed_tag(&self, p1: IntervalClosedClosedTag, min: f64, max: f64) -> f64 {
        self.call_with_interval_closed_open_tag(
            INTERVAL_CLOSED_OPEN,
            min,
            nexttoward(max, rt::same_bytes(rt::f80_from_f64(f64::MAX))),
        )
    }

    #[inline]
    pub unsafe fn call_with_interval_closed_open_tag(&self, p1: IntervalClosedOpenTag, min: f64, max: f64) -> f64 {
        // Only real-typed calls should reach here.
        match self.urbg.instruction() {
            FuzzingMockStreamInstruction::Min => return min,
            FuzzingMockStreamInstruction::Max => {
                return nexttoward(max, rt::same_bytes(rt::f80_from_f64(f64::MIN_POSITIVE)));
            }
            FuzzingMockStreamInstruction::Mean => return min + (max - min) / 2.0,
            _ => {}
        }
        Ptr::to(&mut uniform_real_distribution::with_lo(min, max)).call(self.urbg.p())
    }

    #[inline]
    pub unsafe fn call_with_interval_open_open_tag(&self, p1: IntervalOpenOpenTag, min: f64, max: f64) -> f64 {
        self.call_with_interval_closed_open_tag(
            INTERVAL_CLOSED_OPEN,
            nexttoward(min, rt::same_bytes(rt::f80_from_f64(max))),
            max,
        )
    }

    #[inline]
    pub unsafe fn call_with_interval_open_closed_tag(&self, p1: IntervalOpenClosedTag, min: f64, max: f64) -> f64 {
        self.call_with_interval_closed_closed_tag(
            INTERVAL_CLOSED_CLOSED,
            nexttoward(min, rt::same_bytes(rt::f80_from_f64(max))),
            max,
        )
    }
}

impl ImplUniform<f32> {
    #[inline]
    pub unsafe fn call_with_interval_closed_closed_tag(&self, p1: IntervalClosedClosedTag, min: f32, max: f32) -> f32 {
        self.call_with_interval_closed_open_tag(
            INTERVAL_CLOSED_OPEN,
            min,
            math::nexttoward(max, rt::f80_from_f64(f32::MAX as f64)),
        )
    }

    #[inline]
    pub unsafe fn call_with_interval_closed_open_tag(&self, p1: IntervalClosedOpenTag, min: f32, max: f32) -> f32 {
        // Only real-typed calls should reach here.
        match self.urbg.instruction() {
            FuzzingMockStreamInstruction::Min => return min,
            FuzzingMockStreamInstruction::Max => {
                return math::nexttoward(max, rt::f80_from_f64(f32::MIN_POSITIVE as f64));
            }
            FuzzingMockStreamInstruction::Mean => return min + (max - min) / 2.0,
            _ => {}
        }
        Ptr::to(&mut uniform_real_distribution::with_lo(min, max)).call(self.urbg.p())
    }

    #[inline]
    pub unsafe fn call_with_interval_open_open_tag(&self, p1: IntervalOpenOpenTag, min: f32, max: f32) -> f32 {
        self.call_with_interval_closed_open_tag(
            INTERVAL_CLOSED_OPEN,
            math::nexttoward(min, rt::f80_from_f64(max as f64)),
            max,
        )
    }

    #[inline]
    pub unsafe fn call_with_interval_open_closed_tag(&self, p1: IntervalOpenClosedTag, min: f32, max: f32) -> f32 {
        self.call_with_interval_closed_closed_tag(
            INTERVAL_CLOSED_CLOSED,
            math::nexttoward(min, rt::f80_from_f64(max as f64)),
            max,
        )
    }
}

impl ImplUniform<i32> {
    #[inline]
    pub unsafe fn call_with_interval_closed_closed_tag(&self, p1: IntervalClosedClosedTag, min: i32, max: i32) -> i32 {
        // Only int-typed calls should reach here.
        match self.urbg.instruction() {
            FuzzingMockStreamInstruction::Min => return min,
            FuzzingMockStreamInstruction::Max => return max,
            FuzzingMockStreamInstruction::Mean => return min.wrapping_add(max.wrapping_sub(min) / 2),
            FuzzingMockStreamInstruction::AlternateVariate => {
                // This is non-uniform, but it consumes fewer bytes from data stream.
                return min
                    .wrapping_add(self.urbg.get_int_value_in_range_i32((max as usize).wrapping_sub(min as usize)));
            }
            _ => {}
        }
        // Fallback to absl::uniform_int_distribution.
        Ptr::to(&mut uniform_int_distribution::<i32, u32>::new(min, max)).call(self.urbg.p())
    }

    #[inline]
    pub unsafe fn call_with_interval_closed_open_tag(&self, p1: IntervalClosedOpenTag, min: i32, max: i32) -> i32 {
        self.call_with_interval_closed_closed_tag(INTERVAL_CLOSED_CLOSED, min, max.wrapping_sub(1))
    }

    #[inline]
    pub unsafe fn call_with_interval_open_open_tag(&self, p1: IntervalOpenOpenTag, min: i32, max: i32) -> i32 {
        self.call_with_interval_closed_open_tag(INTERVAL_CLOSED_OPEN, min.wrapping_add(1), max)
    }

    #[inline]
    pub unsafe fn call_with_interval_open_closed_tag(&self, p1: IntervalOpenClosedTag, min: i32, max: i32) -> i32 {
        self.call_with_interval_closed_closed_tag(INTERVAL_CLOSED_CLOSED, min.wrapping_add(1), max)
    }
}

impl ImplUniform<i64> {
    #[inline]
    pub unsafe fn call_with_interval_closed_closed_tag(&self, p1: IntervalClosedClosedTag, min: i64, max: i64) -> i64 {
        // Only int-typed calls should reach here.
        match self.urbg.instruction() {
            FuzzingMockStreamInstruction::Min => return min,
            FuzzingMockStreamInstruction::Max => return max,
            FuzzingMockStreamInstruction::Mean => return min.wrapping_add(max.wrapping_sub(min) / 2),
            FuzzingMockStreamInstruction::AlternateVariate => {
                // This is non-uniform, but it consumes fewer bytes from data stream.
                return min
                    .wrapping_add(self.urbg.get_int_value_in_range_i64((max as usize).wrapping_sub(min as usize)));
            }
            _ => {}
        }
        // Fallback to absl::uniform_int_distribution.
        Ptr::to(&mut uniform_int_distribution::<i64, usize>::new(min, max)).call(self.urbg.p())
    }

    #[inline]
    pub unsafe fn call_with_interval_closed_open_tag(&self, p1: IntervalClosedOpenTag, min: i64, max: i64) -> i64 {
        self.call_with_interval_closed_closed_tag(INTERVAL_CLOSED_CLOSED, min, max.wrapping_sub(1))
    }

    #[inline]
    pub unsafe fn call_with_interval_open_open_tag(&self, p1: IntervalOpenOpenTag, min: i64, max: i64) -> i64 {
        self.call_with_interval_closed_open_tag(INTERVAL_CLOSED_OPEN, min.wrapping_add(1), max)
    }

    #[inline]
    pub unsafe fn call_with_interval_open_closed_tag(&self, p1: IntervalOpenClosedTag, min: i64, max: i64) -> i64 {
        self.call_with_interval_closed_closed_tag(INTERVAL_CLOSED_CLOSED, min.wrapping_add(1), max)
    }
}

impl ImplUniform<isize> {
    #[inline]
    pub unsafe fn call_with_interval_closed_closed_tag(
        &self,
        p1: IntervalClosedClosedTag,
        min: isize,
        max: isize,
    ) -> isize {
        // Only int-typed calls should reach here.
        match self.urbg.instruction() {
            FuzzingMockStreamInstruction::Min => return min,
            FuzzingMockStreamInstruction::Max => return max,
            FuzzingMockStreamInstruction::Mean => return min.wrapping_add(max.wrapping_sub(min) / 2),
            FuzzingMockStreamInstruction::AlternateVariate => {
                // This is non-uniform, but it consumes fewer bytes from data stream.
                return min
                    .wrapping_add(self.urbg.get_int_value_in_range_isize((max as usize).wrapping_sub(min as usize)));
            }
            _ => {}
        }
        // Fallback to absl::uniform_int_distribution.
        Ptr::to(&mut uniform_int_distribution::<isize, usize>::new(min, max)).call(self.urbg.p())
    }

    #[inline]
    pub unsafe fn call_with_interval_closed_open_tag(
        &self,
        p1: IntervalClosedOpenTag,
        min: isize,
        max: isize,
    ) -> isize {
        self.call_with_interval_closed_closed_tag(INTERVAL_CLOSED_CLOSED, min, max.wrapping_sub(1))
    }

    #[inline]
    pub unsafe fn call_with_interval_open_open_tag(&self, p1: IntervalOpenOpenTag, min: isize, max: isize) -> isize {
        self.call_with_interval_closed_open_tag(INTERVAL_CLOSED_OPEN, min.wrapping_add(1), max)
    }

    #[inline]
    pub unsafe fn call_with_interval_open_closed_tag(
        &self,
        p1: IntervalOpenClosedTag,
        min: isize,
        max: isize,
    ) -> isize {
        self.call_with_interval_closed_closed_tag(INTERVAL_CLOSED_CLOSED, min.wrapping_add(1), max)
    }
}

impl ImplUniform<i16> {
    #[inline]
    pub unsafe fn call_with_interval_closed_closed_tag(&self, p1: IntervalClosedClosedTag, min: i16, max: i16) -> i16 {
        // Only int-typed calls should reach here.
        match self.urbg.instruction() {
            FuzzingMockStreamInstruction::Min => return min,
            FuzzingMockStreamInstruction::Max => return max,
            FuzzingMockStreamInstruction::Mean => return min.wrapping_add(((max as i32 - min as i32) / 2) as i16),
            FuzzingMockStreamInstruction::AlternateVariate => {
                // This is non-uniform, but it consumes fewer bytes from data stream.
                return min
                    .wrapping_add(self.urbg.get_int_value_in_range_i16((max as usize).wrapping_sub(min as usize)));
            }
            _ => {}
        }
        // Fallback to absl::uniform_int_distribution.
        Ptr::to(&mut uniform_int_distribution::<i16, u16>::new(min, max)).call(self.urbg.p())
    }

    #[inline]
    pub unsafe fn call_with_interval_closed_open_tag(&self, p1: IntervalClosedOpenTag, min: i16, max: i16) -> i16 {
        self.call_with_interval_closed_closed_tag(INTERVAL_CLOSED_CLOSED, min, max.wrapping_sub(1))
    }

    #[inline]
    pub unsafe fn call_with_interval_open_open_tag(&self, p1: IntervalOpenOpenTag, min: i16, max: i16) -> i16 {
        self.call_with_interval_closed_open_tag(INTERVAL_CLOSED_OPEN, min.wrapping_add(1), max)
    }

    #[inline]
    pub unsafe fn call_with_interval_open_closed_tag(&self, p1: IntervalOpenClosedTag, min: i16, max: i16) -> i16 {
        self.call_with_interval_closed_closed_tag(INTERVAL_CLOSED_CLOSED, min.wrapping_add(1), max)
    }
}

impl ImplUniform<u8> {
    #[inline]
    pub unsafe fn call_with_interval_closed_closed_tag(&self, p1: IntervalClosedClosedTag, min: u8, max: u8) -> u8 {
        // Only int-typed calls should reach here.
        match self.urbg.instruction() {
            FuzzingMockStreamInstruction::Min => return min,
            FuzzingMockStreamInstruction::Max => return max,
            FuzzingMockStreamInstruction::Mean => return min.wrapping_add(((max as i32 - min as i32) / 2) as u8),
            FuzzingMockStreamInstruction::AlternateVariate => {
                // This is non-uniform, but it consumes fewer bytes from data stream.
                return min
                    .wrapping_add(self.urbg.get_int_value_in_range_u8((max as usize).wrapping_sub(min as usize)));
            }
            _ => {}
        }
        // Fallback to absl::uniform_int_distribution.
        Ptr::to(&mut <uniform_int_distribution<u8>>::new(min, max)).call(self.urbg.p())
    }

    #[inline]
    pub unsafe fn call_with_interval_closed_open_tag(&self, p1: IntervalClosedOpenTag, min: u8, max: u8) -> u8 {
        self.call_with_interval_closed_closed_tag(INTERVAL_CLOSED_CLOSED, min, max.wrapping_sub(1))
    }

    #[inline]
    pub unsafe fn call_with_interval_open_open_tag(&self, p1: IntervalOpenOpenTag, min: u8, max: u8) -> u8 {
        self.call_with_interval_closed_open_tag(INTERVAL_CLOSED_OPEN, min.wrapping_add(1), max)
    }

    #[inline]
    pub unsafe fn call_with_interval_open_closed_tag(&self, p1: IntervalOpenClosedTag, min: u8, max: u8) -> u8 {
        self.call_with_interval_closed_closed_tag(INTERVAL_CLOSED_CLOSED, min.wrapping_add(1), max)
    }

    #[inline]
    pub unsafe fn call(&self) -> u8 { self.call_with_interval_closed_closed_tag(INTERVAL_CLOSED_CLOSED, 0, u8::MAX) }
}

impl ImplUniform<u32> {
    #[inline]
    pub unsafe fn call_with_interval_closed_closed_tag(&self, p1: IntervalClosedClosedTag, min: u32, max: u32) -> u32 {
        // Only int-typed calls should reach here.
        match self.urbg.instruction() {
            FuzzingMockStreamInstruction::Min => return min,
            FuzzingMockStreamInstruction::Max => return max,
            FuzzingMockStreamInstruction::Mean => return min.wrapping_add(max.wrapping_sub(min) / 2),
            FuzzingMockStreamInstruction::AlternateVariate => {
                // This is non-uniform, but it consumes fewer bytes from data stream.
                return min
                    .wrapping_add(self.urbg.get_int_value_in_range_u32((max as usize).wrapping_sub(min as usize)));
            }
            _ => {}
        }
        // Fallback to absl::uniform_int_distribution.
        Ptr::to(&mut <uniform_int_distribution<u32>>::new(min, max)).call(self.urbg.p())
    }

    #[inline]
    pub unsafe fn call_with_interval_closed_open_tag(&self, p1: IntervalClosedOpenTag, min: u32, max: u32) -> u32 {
        self.call_with_interval_closed_closed_tag(INTERVAL_CLOSED_CLOSED, min, max.wrapping_sub(1))
    }

    #[inline]
    pub unsafe fn call_with_interval_open_open_tag(&self, p1: IntervalOpenOpenTag, min: u32, max: u32) -> u32 {
        self.call_with_interval_closed_open_tag(INTERVAL_CLOSED_OPEN, min.wrapping_add(1), max)
    }

    #[inline]
    pub unsafe fn call_with_interval_open_closed_tag(&self, p1: IntervalOpenClosedTag, min: u32, max: u32) -> u32 {
        self.call_with_interval_closed_closed_tag(INTERVAL_CLOSED_CLOSED, min.wrapping_add(1), max)
    }

    #[inline]
    pub unsafe fn call(&self) -> u32 { self.call_with_interval_closed_closed_tag(INTERVAL_CLOSED_CLOSED, 0, u32::MAX) }
}

impl ImplUniform<u64> {
    #[inline]
    pub unsafe fn call_with_interval_closed_closed_tag(&self, p1: IntervalClosedClosedTag, min: u64, max: u64) -> u64 {
        // Only int-typed calls should reach here.
        match self.urbg.instruction() {
            FuzzingMockStreamInstruction::Min => return min,
            FuzzingMockStreamInstruction::Max => return max,
            FuzzingMockStreamInstruction::Mean => return min.wrapping_add(max.wrapping_sub(min) / 2),
            FuzzingMockStreamInstruction::AlternateVariate => {
                // This is non-uniform, but it consumes fewer bytes from data stream.
                return min
                    .wrapping_add(self.urbg.get_int_value_in_range_u64((max as usize).wrapping_sub(min as usize)));
            }
            _ => {}
        }
        // Fallback to absl::uniform_int_distribution.
        Ptr::to(&mut uniform_int_distribution::<u64, usize>::new(min, max)).call(self.urbg.p())
    }

    #[inline]
    pub unsafe fn call_with_interval_closed_open_tag(&self, p1: IntervalClosedOpenTag, min: u64, max: u64) -> u64 {
        self.call_with_interval_closed_closed_tag(INTERVAL_CLOSED_CLOSED, min, max.wrapping_sub(1))
    }

    #[inline]
    pub unsafe fn call_with_interval_open_open_tag(&self, p1: IntervalOpenOpenTag, min: u64, max: u64) -> u64 {
        self.call_with_interval_closed_open_tag(INTERVAL_CLOSED_OPEN, min.wrapping_add(1), max)
    }

    #[inline]
    pub unsafe fn call_with_interval_open_closed_tag(&self, p1: IntervalOpenClosedTag, min: u64, max: u64) -> u64 {
        self.call_with_interval_closed_closed_tag(INTERVAL_CLOSED_CLOSED, min.wrapping_add(1), max)
    }

    #[inline]
    pub unsafe fn call(&self) -> u64 { self.call_with_interval_closed_closed_tag(INTERVAL_CLOSED_CLOSED, 0, u64::MAX) }
}

impl ImplUniform<usize> {
    #[inline]
    pub unsafe fn call_with_interval_closed_closed_tag(
        &self,
        p1: IntervalClosedClosedTag,
        min: usize,
        max: usize,
    ) -> usize {
        // Only int-typed calls should reach here.
        match self.urbg.instruction() {
            FuzzingMockStreamInstruction::Min => return min,
            FuzzingMockStreamInstruction::Max => return max,
            FuzzingMockStreamInstruction::Mean => return min.wrapping_add(max.wrapping_sub(min) / 2),
            FuzzingMockStreamInstruction::AlternateVariate => {
                // This is non-uniform, but it consumes fewer bytes from data stream.
                return min.wrapping_add(self.urbg.get_int_value_in_range_usize(max.wrapping_sub(min)));
            }
            _ => {}
        }
        // Fallback to absl::uniform_int_distribution.
        Ptr::to(&mut <uniform_int_distribution<usize>>::new(min, max)).call(self.urbg.p())
    }

    #[inline]
    pub unsafe fn call_with_interval_closed_open_tag(
        &self,
        p1: IntervalClosedOpenTag,
        min: usize,
        max: usize,
    ) -> usize {
        self.call_with_interval_closed_closed_tag(INTERVAL_CLOSED_CLOSED, min, max.wrapping_sub(1))
    }

    #[inline]
    pub unsafe fn call_with_interval_open_open_tag(&self, p1: IntervalOpenOpenTag, min: usize, max: usize) -> usize {
        self.call_with_interval_closed_open_tag(INTERVAL_CLOSED_OPEN, min.wrapping_add(1), max)
    }

    #[inline]
    pub unsafe fn call_with_interval_open_closed_tag(
        &self,
        p1: IntervalOpenClosedTag,
        min: usize,
        max: usize,
    ) -> usize {
        self.call_with_interval_closed_closed_tag(INTERVAL_CLOSED_CLOSED, min.wrapping_add(1), max)
    }

    #[inline]
    pub unsafe fn call(&self) -> usize {
        self.call_with_interval_closed_closed_tag(INTERVAL_CLOSED_CLOSED, 0, usize::MAX)
    }
}

impl ImplUniform<u16> {
    #[inline]
    pub unsafe fn call_with_interval_closed_closed_tag(&self, p1: IntervalClosedClosedTag, min: u16, max: u16) -> u16 {
        // Only int-typed calls should reach here.
        match self.urbg.instruction() {
            FuzzingMockStreamInstruction::Min => return min,
            FuzzingMockStreamInstruction::Max => return max,
            FuzzingMockStreamInstruction::Mean => return min.wrapping_add(((max as i32 - min as i32) / 2) as u16),
            FuzzingMockStreamInstruction::AlternateVariate => {
                // This is non-uniform, but it consumes fewer bytes from data stream.
                return min
                    .wrapping_add(self.urbg.get_int_value_in_range_u16((max as usize).wrapping_sub(min as usize)));
            }
            _ => {}
        }
        // Fallback to absl::uniform_int_distribution.
        Ptr::to(&mut <uniform_int_distribution<u16>>::new(min, max)).call(self.urbg.p())
    }

    #[inline]
    pub unsafe fn call_with_interval_closed_open_tag(&self, p1: IntervalClosedOpenTag, min: u16, max: u16) -> u16 {
        self.call_with_interval_closed_closed_tag(INTERVAL_CLOSED_CLOSED, min, max.wrapping_sub(1))
    }

    #[inline]
    pub unsafe fn call_with_interval_open_open_tag(&self, p1: IntervalOpenOpenTag, min: u16, max: u16) -> u16 {
        self.call_with_interval_closed_open_tag(INTERVAL_CLOSED_OPEN, min.wrapping_add(1), max)
    }

    #[inline]
    pub unsafe fn call_with_interval_open_closed_tag(&self, p1: IntervalOpenClosedTag, min: u16, max: u16) -> u16 {
        self.call_with_interval_closed_closed_tag(INTERVAL_CLOSED_CLOSED, min.wrapping_add(1), max)
    }

    #[inline]
    pub unsafe fn call(&self) -> u16 { self.call_with_interval_closed_closed_tag(INTERVAL_CLOSED_CLOSED, 0, u16::MAX) }
}

impl<R: Copy> ImplUniform<R> {
    #[inline]
    pub unsafe fn call_with_min(&self, min: R, max: R) -> R
    where
        Self: Call<IntervalClosedOpenTag, R>,
    {
        <Self as Call<IntervalClosedOpenTag, R>>::call(self, INTERVAL_CLOSED_OPEN, min, max)
    }
}

impl Call<IntervalClosedClosedTag, i8> for ImplUniform<i8> {
    #[inline(always)]
    unsafe fn call(&self, p1: IntervalClosedClosedTag, min: i8, max: i8) -> i8 {
        ImplUniform::<i8>::call_with_interval_closed_closed_tag(self, p1, min, max)
    }
}

rt::forward!(ImplUniform<f64> as Call<IntervalClosedClosedTag, f64>: call(&self, p1: IntervalClosedClosedTag, min: f64, max: f64) -> f64 = Self::call_with_interval_closed_closed_tag);
rt::forward!(ImplUniform<f32> as Call<IntervalClosedClosedTag, f32>: call(&self, p1: IntervalClosedClosedTag, min: f32, max: f32) -> f32 = Self::call_with_interval_closed_closed_tag);
rt::forward!(ImplUniform<i32> as Call<IntervalClosedClosedTag, i32>: call(&self, p1: IntervalClosedClosedTag, min: i32, max: i32) -> i32 = Self::call_with_interval_closed_closed_tag);
rt::forward!(ImplUniform<i64> as Call<IntervalClosedClosedTag, i64>: call(&self, p1: IntervalClosedClosedTag, min: i64, max: i64) -> i64 = Self::call_with_interval_closed_closed_tag);
rt::forward!(ImplUniform<isize> as Call<IntervalClosedClosedTag, isize>: call(&self, p1: IntervalClosedClosedTag, min: isize, max: isize) -> isize = Self::call_with_interval_closed_closed_tag);
rt::forward!(ImplUniform<i16> as Call<IntervalClosedClosedTag, i16>: call(&self, p1: IntervalClosedClosedTag, min: i16, max: i16) -> i16 = Self::call_with_interval_closed_closed_tag);
rt::forward!(ImplUniform<u8> as Call<IntervalClosedClosedTag, u8>: call(&self, p1: IntervalClosedClosedTag, min: u8, max: u8) -> u8 = Self::call_with_interval_closed_closed_tag);
rt::forward!(ImplUniform<u32> as Call<IntervalClosedClosedTag, u32>: call(&self, p1: IntervalClosedClosedTag, min: u32, max: u32) -> u32 = Self::call_with_interval_closed_closed_tag);
rt::forward!(ImplUniform<u64> as Call<IntervalClosedClosedTag, u64>: call(&self, p1: IntervalClosedClosedTag, min: u64, max: u64) -> u64 = Self::call_with_interval_closed_closed_tag);
rt::forward!(ImplUniform<usize> as Call<IntervalClosedClosedTag, usize>: call(&self, p1: IntervalClosedClosedTag, min: usize, max: usize) -> usize = Self::call_with_interval_closed_closed_tag);
rt::forward!(ImplUniform<u16> as Call<IntervalClosedClosedTag, u16>: call(&self, p1: IntervalClosedClosedTag, min: u16, max: u16) -> u16 = Self::call_with_interval_closed_closed_tag);

impl Call<IntervalClosedOpenTag, i8> for ImplUniform<i8> {
    #[inline(always)]
    unsafe fn call(&self, p1: IntervalClosedOpenTag, min: i8, max: i8) -> i8 {
        ImplUniform::<i8>::call_with_interval_closed_open_tag(self, p1, min, max)
    }
}

rt::forward!(ImplUniform<f64> as Call<IntervalClosedOpenTag, f64>: call(&self, p1: IntervalClosedOpenTag, min: f64, max: f64) -> f64 = Self::call_with_interval_closed_open_tag);
rt::forward!(ImplUniform<f32> as Call<IntervalClosedOpenTag, f32>: call(&self, p1: IntervalClosedOpenTag, min: f32, max: f32) -> f32 = Self::call_with_interval_closed_open_tag);
rt::forward!(ImplUniform<i32> as Call<IntervalClosedOpenTag, i32>: call(&self, p1: IntervalClosedOpenTag, min: i32, max: i32) -> i32 = Self::call_with_interval_closed_open_tag);
rt::forward!(ImplUniform<i64> as Call<IntervalClosedOpenTag, i64>: call(&self, p1: IntervalClosedOpenTag, min: i64, max: i64) -> i64 = Self::call_with_interval_closed_open_tag);
rt::forward!(ImplUniform<isize> as Call<IntervalClosedOpenTag, isize>: call(&self, p1: IntervalClosedOpenTag, min: isize, max: isize) -> isize = Self::call_with_interval_closed_open_tag);
rt::forward!(ImplUniform<i16> as Call<IntervalClosedOpenTag, i16>: call(&self, p1: IntervalClosedOpenTag, min: i16, max: i16) -> i16 = Self::call_with_interval_closed_open_tag);
rt::forward!(ImplUniform<u8> as Call<IntervalClosedOpenTag, u8>: call(&self, p1: IntervalClosedOpenTag, min: u8, max: u8) -> u8 = Self::call_with_interval_closed_open_tag);
rt::forward!(ImplUniform<u32> as Call<IntervalClosedOpenTag, u32>: call(&self, p1: IntervalClosedOpenTag, min: u32, max: u32) -> u32 = Self::call_with_interval_closed_open_tag);
rt::forward!(ImplUniform<u64> as Call<IntervalClosedOpenTag, u64>: call(&self, p1: IntervalClosedOpenTag, min: u64, max: u64) -> u64 = Self::call_with_interval_closed_open_tag);
rt::forward!(ImplUniform<usize> as Call<IntervalClosedOpenTag, usize>: call(&self, p1: IntervalClosedOpenTag, min: usize, max: usize) -> usize = Self::call_with_interval_closed_open_tag);
rt::forward!(ImplUniform<u16> as Call<IntervalClosedOpenTag, u16>: call(&self, p1: IntervalClosedOpenTag, min: u16, max: u16) -> u16 = Self::call_with_interval_closed_open_tag);

impl Call<IntervalOpenOpenTag, i8> for ImplUniform<i8> {
    #[inline(always)]
    unsafe fn call(&self, p1: IntervalOpenOpenTag, min: i8, max: i8) -> i8 {
        ImplUniform::<i8>::call_with_interval_open_open_tag(self, p1, min, max)
    }
}

rt::forward!(ImplUniform<f64> as Call<IntervalOpenOpenTag, f64>: call(&self, p1: IntervalOpenOpenTag, min: f64, max: f64) -> f64 = Self::call_with_interval_open_open_tag);
rt::forward!(ImplUniform<f32> as Call<IntervalOpenOpenTag, f32>: call(&self, p1: IntervalOpenOpenTag, min: f32, max: f32) -> f32 = Self::call_with_interval_open_open_tag);
rt::forward!(ImplUniform<i32> as Call<IntervalOpenOpenTag, i32>: call(&self, p1: IntervalOpenOpenTag, min: i32, max: i32) -> i32 = Self::call_with_interval_open_open_tag);
rt::forward!(ImplUniform<i64> as Call<IntervalOpenOpenTag, i64>: call(&self, p1: IntervalOpenOpenTag, min: i64, max: i64) -> i64 = Self::call_with_interval_open_open_tag);
rt::forward!(ImplUniform<isize> as Call<IntervalOpenOpenTag, isize>: call(&self, p1: IntervalOpenOpenTag, min: isize, max: isize) -> isize = Self::call_with_interval_open_open_tag);
rt::forward!(ImplUniform<i16> as Call<IntervalOpenOpenTag, i16>: call(&self, p1: IntervalOpenOpenTag, min: i16, max: i16) -> i16 = Self::call_with_interval_open_open_tag);
rt::forward!(ImplUniform<u8> as Call<IntervalOpenOpenTag, u8>: call(&self, p1: IntervalOpenOpenTag, min: u8, max: u8) -> u8 = Self::call_with_interval_open_open_tag);
rt::forward!(ImplUniform<u32> as Call<IntervalOpenOpenTag, u32>: call(&self, p1: IntervalOpenOpenTag, min: u32, max: u32) -> u32 = Self::call_with_interval_open_open_tag);
rt::forward!(ImplUniform<u64> as Call<IntervalOpenOpenTag, u64>: call(&self, p1: IntervalOpenOpenTag, min: u64, max: u64) -> u64 = Self::call_with_interval_open_open_tag);
rt::forward!(ImplUniform<usize> as Call<IntervalOpenOpenTag, usize>: call(&self, p1: IntervalOpenOpenTag, min: usize, max: usize) -> usize = Self::call_with_interval_open_open_tag);
rt::forward!(ImplUniform<u16> as Call<IntervalOpenOpenTag, u16>: call(&self, p1: IntervalOpenOpenTag, min: u16, max: u16) -> u16 = Self::call_with_interval_open_open_tag);

impl Call<IntervalOpenClosedTag, i8> for ImplUniform<i8> {
    #[inline(always)]
    unsafe fn call(&self, p1: IntervalOpenClosedTag, min: i8, max: i8) -> i8 {
        ImplUniform::<i8>::call_with_interval_open_closed_tag(self, p1, min, max)
    }
}

rt::forward!(ImplUniform<f64> as Call<IntervalOpenClosedTag, f64>: call(&self, p1: IntervalOpenClosedTag, min: f64, max: f64) -> f64 = Self::call_with_interval_open_closed_tag);
rt::forward!(ImplUniform<f32> as Call<IntervalOpenClosedTag, f32>: call(&self, p1: IntervalOpenClosedTag, min: f32, max: f32) -> f32 = Self::call_with_interval_open_closed_tag);
rt::forward!(ImplUniform<i32> as Call<IntervalOpenClosedTag, i32>: call(&self, p1: IntervalOpenClosedTag, min: i32, max: i32) -> i32 = Self::call_with_interval_open_closed_tag);
rt::forward!(ImplUniform<i64> as Call<IntervalOpenClosedTag, i64>: call(&self, p1: IntervalOpenClosedTag, min: i64, max: i64) -> i64 = Self::call_with_interval_open_closed_tag);
rt::forward!(ImplUniform<isize> as Call<IntervalOpenClosedTag, isize>: call(&self, p1: IntervalOpenClosedTag, min: isize, max: isize) -> isize = Self::call_with_interval_open_closed_tag);
rt::forward!(ImplUniform<i16> as Call<IntervalOpenClosedTag, i16>: call(&self, p1: IntervalOpenClosedTag, min: i16, max: i16) -> i16 = Self::call_with_interval_open_closed_tag);
rt::forward!(ImplUniform<u8> as Call<IntervalOpenClosedTag, u8>: call(&self, p1: IntervalOpenClosedTag, min: u8, max: u8) -> u8 = Self::call_with_interval_open_closed_tag);
rt::forward!(ImplUniform<u32> as Call<IntervalOpenClosedTag, u32>: call(&self, p1: IntervalOpenClosedTag, min: u32, max: u32) -> u32 = Self::call_with_interval_open_closed_tag);
rt::forward!(ImplUniform<u64> as Call<IntervalOpenClosedTag, u64>: call(&self, p1: IntervalOpenClosedTag, min: u64, max: u64) -> u64 = Self::call_with_interval_open_closed_tag);
rt::forward!(ImplUniform<usize> as Call<IntervalOpenClosedTag, usize>: call(&self, p1: IntervalOpenClosedTag, min: usize, max: usize) -> usize = Self::call_with_interval_open_closed_tag);
rt::forward!(ImplUniform<u16> as Call<IntervalOpenClosedTag, u16>: call(&self, p1: IntervalOpenClosedTag, min: u16, max: u16) -> u16 = Self::call_with_interval_open_closed_tag);

pub trait Call<T, R>: Sized {
    unsafe fn call(&self, p1: T, min: R, max: R) -> R;
}

rt::forward!(ImplUniform<u8> as type_traits::Call<u8>: call(&self) -> u8 = Self::call);
rt::forward!(ImplUniform<u32> as type_traits::Call<u32>: call(&self) -> u32 = Self::call);
rt::forward!(ImplUniform<u64> as type_traits::Call<u64>: call(&self) -> u64 = Self::call);
rt::forward!(ImplUniform<usize> as type_traits::Call<usize>: call(&self) -> usize = Self::call);
rt::forward!(ImplUniform<u16> as type_traits::Call<u16>: call(&self) -> u16 = Self::call);

pub unsafe fn invoke_fuzz_function_plain_impl_bernoulli(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_bernoulli(p0, Ptr::new(p1), Ptr::new(p2))
}

// -----------------------------------------------------------------------------

/// invoke_fuzz_function is a type-erased function pointer which is responsible
/// for casting the args_tuple and result parameters to the correct types and
/// then invoking the implementation functor. It is important that the
/// ArgsTupleT and ResultT types match the types of the distribution and the
/// implementation functions, so the HandleFuzzedFunction overloads are used to
/// determine the correct types.
pub unsafe fn invoke_fuzz_function_impl_bernoulli(
    stream: FuzzingMockStream,
    args_tuple: Ptr<rt::c_void>,
    result: Ptr<rt::c_void>,
) {
    let mut fn_ = ImplBernoulli { urbg: stream };
    *result.cast::<bool>().m() = apply_ref_2::<_, TupleF64, _, _>(fn_.p(), args_tuple.cast());
}

pub unsafe fn invoke_fuzz_function_plain_f64_impl_beta(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_beta::<f64, TupleF64F64>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_impl_beta<ResultT: Copy, ArgTupleT: Copy>(
    stream: FuzzingMockStream,
    args_tuple: Ptr<rt::c_void>,
    result: Ptr<rt::c_void>,
) where
    ImplBeta<ResultT>: CallWithF64<ResultT>,
    Ptr<ArgTupleT>: Get<ResultT, 0, ResultT, ResultT> + Get<ResultT, 1, ResultT, ResultT>,
{
    let mut fn_ = ImplBeta::<ResultT> { urbg: stream, _of: PhantomData };
    *result.cast::<ResultT>().m() = apply_ref::<_, ArgTupleT, _>(fn_.p(), args_tuple.cast());
}

pub unsafe fn invoke_fuzz_function_plain_f32_impl_beta(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_beta::<f32, TupleF32F32>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_f64_impl_exponential(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_exponential::<f64, TupleF64>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_impl_exponential<ResultT: Copy, ArgTupleT: Copy>(
    stream: FuzzingMockStream,
    args_tuple: Ptr<rt::c_void>,
    result: Ptr<rt::c_void>,
) where
    ImplExponential<ResultT>: CallWithLambda_2<ResultT>,
    Ptr<ArgTupleT>: GetBigint<ResultT>,
{
    let mut fn_ = ImplExponential::<ResultT> { urbg: stream, _of: PhantomData };
    *result.cast::<ResultT>().m() = apply_ref_2::<_, ArgTupleT, _, _>(fn_.p(), args_tuple.cast());
}

pub unsafe fn invoke_fuzz_function_plain_f32_impl_exponential(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_exponential::<f32, TupleF32>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_f64_impl_gaussian(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_gaussian::<f64, TupleF64F64>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_impl_gaussian<ResultT: Copy, ArgTupleT: Copy>(
    stream: FuzzingMockStream,
    args_tuple: Ptr<rt::c_void>,
    result: Ptr<rt::c_void>,
) where
    ImplGaussian<ResultT>: CallWithMean<ResultT>,
    Ptr<ArgTupleT>: Get<ResultT, 0, ResultT, ResultT> + Get<ResultT, 1, ResultT, ResultT>,
{
    let mut fn_ = ImplGaussian::<ResultT> { urbg: stream, _of: PhantomData };
    *result.cast::<ResultT>().m() = apply_ref::<_, ArgTupleT, _>(fn_.p(), args_tuple.cast());
}

pub unsafe fn invoke_fuzz_function_plain_f32_impl_gaussian(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_gaussian::<f32, TupleF32F32>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_i8_impl_log_uniform(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_log_uniform::<i8>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_impl_log_uniform<ResultT: Copy>(
    stream: FuzzingMockStream,
    args_tuple: Ptr<rt::c_void>,
    result: Ptr<rt::c_void>,
) where
    ImplLogUniform<ResultT>: CallWithI8<ResultT>,
{
    let mut fn_ = ImplLogUniform::<ResultT> { urbg: stream, _of: PhantomData };
    *result.cast::<ResultT>().m() = apply::<_, tuple<ResultT, ResultT, ResultT>, _, _, _>(fn_.p(), args_tuple.cast());
}

pub unsafe fn invoke_fuzz_function_plain_i32_impl_log_uniform(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_log_uniform::<i32>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_i64_impl_log_uniform(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_log_uniform::<i64>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_isize_impl_log_uniform(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_log_uniform::<isize>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_i16_impl_log_uniform(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_log_uniform::<i16>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_i8_impl_log_uniform_2(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_log_uniform::<i8>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_u8_impl_log_uniform(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_log_uniform::<u8>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_u32_impl_log_uniform(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_log_uniform::<u32>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_u64_impl_log_uniform(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_log_uniform::<u64>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_usize_impl_log_uniform(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_log_uniform::<usize>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_u16_impl_log_uniform(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_log_uniform::<u16>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_i8_impl_poisson(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_poisson::<i8>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_impl_poisson<ResultT: Copy>(
    stream: FuzzingMockStream,
    args_tuple: Ptr<rt::c_void>,
    result: Ptr<rt::c_void>,
) where
    ImplPoisson<ResultT>: CallWithLambda<ResultT>,
{
    let mut fn_ = ImplPoisson::<ResultT> { urbg: stream, _of: PhantomData };
    *result.cast::<ResultT>().m() = apply_ref_2::<_, TupleF64, _, _>(fn_.p(), args_tuple.cast());
}

pub unsafe fn invoke_fuzz_function_plain_i32_impl_poisson(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_poisson::<i32>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_i64_impl_poisson(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_poisson::<i64>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_isize_impl_poisson(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_poisson::<isize>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_i16_impl_poisson(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_poisson::<i16>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_i8_impl_poisson_2(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_poisson::<i8>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_u8_impl_poisson(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_poisson::<u8>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_u32_impl_poisson(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_poisson::<u32>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_u64_impl_poisson(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_poisson::<u64>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_usize_impl_poisson(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_poisson::<usize>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_u16_impl_poisson(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_poisson::<u16>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_i8_impl_uniform_interval_closed_closed_tag(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<i8, TupleI8<IntervalClosedClosedTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function<ResultT: Copy, ArgTupleT: Copy, T: Copy>(
    stream: FuzzingMockStream,
    args_tuple: Ptr<rt::c_void>,
    result: Ptr<rt::c_void>,
) where
    ImplUniform<ResultT>: Call<T, ResultT>,
    Ptr<ArgTupleT>: GetI8<T, 0, T, ResultT, ResultT>
        + GetI8<ResultT, 1, T, ResultT, ResultT>
        + GetI8<ResultT, 2, T, ResultT, ResultT>,
{
    let mut fn_ = ImplUniform::<ResultT> { urbg: stream, _of: PhantomData };
    *result.cast::<ResultT>().m() = apply::<_, ArgTupleT, _, T, _>(fn_.p(), args_tuple.cast());
}

pub unsafe fn invoke_fuzz_function_plain_i8_impl_uniform_interval_closed_open_tag(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<i8, TupleI8<IntervalClosedOpenTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_i8_impl_uniform_interval_open_closed_tag(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<i8, TupleI8<IntervalOpenClosedTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_i8_impl_uniform_interval_open_open_tag(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<i8, TupleI8<IntervalOpenOpenTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_i8_impl_uniform_i8(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_uniform_tuple::<i8, TupleI8I8>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_impl_uniform_tuple<ResultT: Copy, ArgTupleT: Copy>(
    stream: FuzzingMockStream,
    args_tuple: Ptr<rt::c_void>,
    result: Ptr<rt::c_void>,
) where
    ImplUniform<ResultT>: Call<IntervalClosedOpenTag, ResultT>,
    Ptr<ArgTupleT>: Get<ResultT, 0, ResultT, ResultT> + Get<ResultT, 1, ResultT, ResultT>,
{
    let mut fn_ = ImplUniform::<ResultT> { urbg: stream, _of: PhantomData };
    *result.cast::<ResultT>().m() = apply_ref::<_, ArgTupleT, _>(fn_.p(), args_tuple.cast());
}

pub unsafe fn invoke_fuzz_function_plain_f64_impl_uniform_interval_closed_closed_tag(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<f64, crate::lib::tuple::TupleF64<IntervalClosedClosedTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_f64_impl_uniform_interval_closed_open_tag(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<f64, crate::lib::tuple::TupleF64<IntervalClosedOpenTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_f64_impl_uniform_interval_open_closed_tag(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<f64, crate::lib::tuple::TupleF64<IntervalOpenClosedTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_f64_impl_uniform_interval_open_open_tag(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<f64, crate::lib::tuple::TupleF64<IntervalOpenOpenTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_f64_impl_uniform_f64(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_uniform_tuple::<f64, TupleF64F64>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_f32_impl_uniform_interval_closed_closed_tag(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<f32, crate::lib::tuple::TupleF32<IntervalClosedClosedTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_f32_impl_uniform_interval_closed_open_tag(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<f32, crate::lib::tuple::TupleF32<IntervalClosedOpenTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_f32_impl_uniform_interval_open_closed_tag(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<f32, crate::lib::tuple::TupleF32<IntervalOpenClosedTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_f32_impl_uniform_interval_open_open_tag(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<f32, crate::lib::tuple::TupleF32<IntervalOpenOpenTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_f32_impl_uniform_f32(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_uniform_tuple::<f32, TupleF32F32>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_i32_impl_uniform_interval_closed_closed_tag(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<i32, TupleI32_2<IntervalClosedClosedTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_i32_impl_uniform_interval_closed_open_tag(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<i32, TupleI32_2<IntervalClosedOpenTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_i32_impl_uniform_interval_open_closed_tag(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<i32, TupleI32_2<IntervalOpenClosedTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_i32_impl_uniform_interval_open_open_tag(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<i32, TupleI32_2<IntervalOpenOpenTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_i32_impl_uniform_i32(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_uniform_tuple::<i32, TupleI32I32>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_i64_impl_uniform_interval_closed_closed_tag(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<i64, TupleI64<IntervalClosedClosedTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_i64_impl_uniform_interval_closed_open_tag(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<i64, TupleI64<IntervalClosedOpenTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_i64_impl_uniform_interval_open_closed_tag(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<i64, TupleI64<IntervalOpenClosedTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_i64_impl_uniform_interval_open_open_tag(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<i64, TupleI64<IntervalOpenOpenTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_i64_impl_uniform_i64(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_uniform_tuple::<i64, crate::test_::unittests::copies::lib::tuple::TupleI64>(
        p0,
        Ptr::new(p1),
        Ptr::new(p2),
    )
}

pub unsafe fn invoke_fuzz_function_plain_isize_impl_uniform_interval_closed_closed_tag(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<isize, TupleIsize<IntervalClosedClosedTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_isize_impl_uniform_interval_closed_open_tag(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<isize, TupleIsize<IntervalClosedOpenTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_isize_impl_uniform_interval_open_closed_tag(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<isize, TupleIsize<IntervalOpenClosedTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_isize_impl_uniform_interval_open_open_tag(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<isize, TupleIsize<IntervalOpenOpenTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_isize_impl_uniform_isize(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_uniform_tuple::<isize, crate::test_::unittests::copies::lib::tuple::TupleIsize>(
        p0,
        Ptr::new(p1),
        Ptr::new(p2),
    )
}

pub unsafe fn invoke_fuzz_function_plain_i16_impl_uniform_interval_closed_closed_tag(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<i16, TupleI16<IntervalClosedClosedTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_i16_impl_uniform_interval_closed_open_tag(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<i16, TupleI16<IntervalClosedOpenTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_i16_impl_uniform_interval_open_closed_tag(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<i16, TupleI16<IntervalOpenClosedTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_i16_impl_uniform_interval_open_open_tag(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<i16, TupleI16<IntervalOpenOpenTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_i16_impl_uniform_i16(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_uniform_tuple::<i16, TupleI16I16>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_i8_impl_uniform_interval_closed_closed_tag_2(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<i8, TupleI8<IntervalClosedClosedTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_i8_impl_uniform_interval_closed_open_tag_2(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<i8, TupleI8<IntervalClosedOpenTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_i8_impl_uniform_interval_open_closed_tag_2(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<i8, TupleI8<IntervalOpenClosedTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_i8_impl_uniform_interval_open_open_tag_2(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<i8, TupleI8<IntervalOpenOpenTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_i8_impl_uniform_i8_2(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_uniform_tuple::<i8, TupleI8I8>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_u8_impl_uniform_tuple(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_uniform_tuple_2::<u8>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_impl_uniform_tuple_2<ResultT: Copy>(
    stream: FuzzingMockStream,
    args_tuple: Ptr<rt::c_void>,
    result: Ptr<rt::c_void>,
) where
    ImplUniform<ResultT>: type_traits::Call<ResultT>,
{
    let mut fn_ = ImplUniform::<ResultT> { urbg: stream, _of: PhantomData };
    *result.cast::<ResultT>().m() = apply_impl_uniform(fn_.p(), *args_tuple.cast::<tuple_0>());
}

pub unsafe fn invoke_fuzz_function_plain_u8_impl_uniform_interval_closed_closed_tag(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<u8, TupleU8<IntervalClosedClosedTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_u8_impl_uniform_interval_closed_open_tag(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<u8, TupleU8<IntervalClosedOpenTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_u8_impl_uniform_interval_open_closed_tag(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<u8, TupleU8<IntervalOpenClosedTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_u8_impl_uniform_interval_open_open_tag(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<u8, TupleU8<IntervalOpenOpenTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_u8_impl_uniform_u8(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_uniform_tuple::<u8, TupleU8U8>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_u32_impl_uniform_tuple(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_uniform_tuple_2::<u32>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_u32_impl_uniform_interval_closed_closed_tag(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<u32, TupleU32_2<IntervalClosedClosedTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_u32_impl_uniform_interval_closed_open_tag(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<u32, TupleU32_2<IntervalClosedOpenTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_u32_impl_uniform_interval_open_closed_tag(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<u32, TupleU32_2<IntervalOpenClosedTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_u32_impl_uniform_interval_open_open_tag(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<u32, TupleU32_2<IntervalOpenOpenTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_u32_impl_uniform_u32(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_uniform_tuple::<u32, TupleU32U32>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_u64_impl_uniform_tuple(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_uniform_tuple_2::<u64>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_u64_impl_uniform_interval_closed_closed_tag(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<u64, TupleU64<IntervalClosedClosedTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_u64_impl_uniform_interval_closed_open_tag(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<u64, TupleU64<IntervalClosedOpenTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_u64_impl_uniform_interval_open_closed_tag(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<u64, TupleU64<IntervalOpenClosedTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_u64_impl_uniform_interval_open_open_tag(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<u64, TupleU64<IntervalOpenOpenTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_u64_impl_uniform_u64(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_uniform_tuple::<u64, crate::test_::unittests::copies::lib::tuple::TupleU64>(
        p0,
        Ptr::new(p1),
        Ptr::new(p2),
    )
}

pub unsafe fn invoke_fuzz_function_plain_usize_impl_uniform_tuple(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_uniform_tuple_2::<usize>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_usize_impl_uniform_interval_closed_closed_tag(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<usize, TupleUsize<IntervalClosedClosedTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_usize_impl_uniform_interval_closed_open_tag(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<usize, TupleUsize<IntervalClosedOpenTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_usize_impl_uniform_interval_open_closed_tag(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<usize, TupleUsize<IntervalOpenClosedTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_usize_impl_uniform_interval_open_open_tag(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<usize, TupleUsize<IntervalOpenOpenTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_usize_impl_uniform_usize(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_uniform_tuple::<usize, TupleUsizeUsize>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_u16_impl_uniform_tuple(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_uniform_tuple_2::<u16>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_u16_impl_uniform_interval_closed_closed_tag(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<u16, TupleU16<IntervalClosedClosedTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_u16_impl_uniform_interval_closed_open_tag(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<u16, TupleU16<IntervalClosedOpenTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_u16_impl_uniform_interval_open_closed_tag(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<u16, TupleU16<IntervalOpenClosedTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_u16_impl_uniform_interval_open_open_tag(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function::<u16, TupleU16<IntervalOpenOpenTag>, _>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_u16_impl_uniform_u16(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_uniform_tuple::<u16, TupleU16U16>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_i8_impl_zipf(p0: FuzzingMockStream, p1: *mut rt::c_void, p2: *mut rt::c_void) {
    invoke_fuzz_function_impl_zipf::<i8>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_impl_zipf<ResultT: Copy>(
    stream: FuzzingMockStream,
    args_tuple: Ptr<rt::c_void>,
    result: Ptr<rt::c_void>,
) where
    ImplZipf<ResultT>: CallWithI8AndValue<ResultT>,
{
    let mut fn_ = ImplZipf::<ResultT> { urbg: stream, _of: PhantomData };
    *result.cast::<ResultT>().m() = apply::<_, tuple<ResultT, f64, f64>, _, _, _>(fn_.p(), args_tuple.cast());
}

pub unsafe fn invoke_fuzz_function_plain_i32_impl_zipf(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_zipf::<i32>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_i64_impl_zipf(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_zipf::<i64>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_isize_impl_zipf(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_zipf::<isize>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_i16_impl_zipf(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_zipf::<i16>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_i8_impl_zipf_2(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_zipf::<i8>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_u8_impl_zipf(p0: FuzzingMockStream, p1: *mut rt::c_void, p2: *mut rt::c_void) {
    invoke_fuzz_function_impl_zipf::<u8>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_u32_impl_zipf(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_zipf::<u32>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_u64_impl_zipf(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_zipf::<u64>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_usize_impl_zipf(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_zipf::<usize>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn invoke_fuzz_function_plain_u16_impl_zipf(
    p0: FuzzingMockStream,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
) {
    invoke_fuzz_function_impl_zipf::<u16>(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn handle_fuzzed_function_x_impl_bernoulli(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn(), Some(invoke_fuzz_function_plain_impl_bernoulli));
}

pub unsafe fn handle_fuzzed_function_x_f64_impl_beta(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_10(), Some(invoke_fuzz_function_plain_f64_impl_beta));
}

pub unsafe fn handle_fuzzed_function_x_f32_impl_beta(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_18(), Some(invoke_fuzz_function_plain_f32_impl_beta));
}

pub unsafe fn handle_fuzzed_function_x_f64_impl_exponential(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_11(), Some(invoke_fuzz_function_plain_f64_impl_exponential));
}

pub unsafe fn handle_fuzzed_function_x_f32_impl_exponential(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_19(), Some(invoke_fuzz_function_plain_f32_impl_exponential));
}

pub unsafe fn handle_fuzzed_function_x_f64_impl_gaussian(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_12(), Some(invoke_fuzz_function_plain_f64_impl_gaussian));
}

pub unsafe fn handle_fuzzed_function_x_f32_impl_gaussian(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_20(), Some(invoke_fuzz_function_plain_f32_impl_gaussian));
}

pub unsafe fn handle_fuzzed_function_x_i8_impl_log_uniform(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_2(), Some(invoke_fuzz_function_plain_i8_impl_log_uniform));
}

pub unsafe fn handle_fuzzed_function_x_i32_impl_log_uniform(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_26(), Some(invoke_fuzz_function_plain_i32_impl_log_uniform));
}

pub unsafe fn handle_fuzzed_function_x_i64_impl_log_uniform(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_42(), Some(invoke_fuzz_function_plain_i64_impl_log_uniform));
}

pub unsafe fn handle_fuzzed_function_x_isize_impl_log_uniform(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_34(), Some(invoke_fuzz_function_plain_isize_impl_log_uniform));
}

pub unsafe fn handle_fuzzed_function_x_i16_impl_log_uniform(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_50(), Some(invoke_fuzz_function_plain_i16_impl_log_uniform));
}

pub unsafe fn handle_fuzzed_function_x_i8_impl_log_uniform_2(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_58(), Some(invoke_fuzz_function_plain_i8_impl_log_uniform_2));
}

pub unsafe fn handle_fuzzed_function_x_u8_impl_log_uniform(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_66(), Some(invoke_fuzz_function_plain_u8_impl_log_uniform));
}

pub unsafe fn handle_fuzzed_function_x_u32_impl_log_uniform(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_75(), Some(invoke_fuzz_function_plain_u32_impl_log_uniform));
}

pub unsafe fn handle_fuzzed_function_x_u64_impl_log_uniform(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_93(), Some(invoke_fuzz_function_plain_u64_impl_log_uniform));
}

pub unsafe fn handle_fuzzed_function_x_usize_impl_log_uniform(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_84(), Some(invoke_fuzz_function_plain_usize_impl_log_uniform));
}

pub unsafe fn handle_fuzzed_function_x_u16_impl_log_uniform(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_102(), Some(invoke_fuzz_function_plain_u16_impl_log_uniform));
}

pub unsafe fn handle_fuzzed_function_x_i8_impl_poisson(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_3(), Some(invoke_fuzz_function_plain_i8_impl_poisson));
}

pub unsafe fn handle_fuzzed_function_x_i32_impl_poisson(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_27(), Some(invoke_fuzz_function_plain_i32_impl_poisson));
}

pub unsafe fn handle_fuzzed_function_x_i64_impl_poisson(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_43(), Some(invoke_fuzz_function_plain_i64_impl_poisson));
}

pub unsafe fn handle_fuzzed_function_x_isize_impl_poisson(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_35(), Some(invoke_fuzz_function_plain_isize_impl_poisson));
}

pub unsafe fn handle_fuzzed_function_x_i16_impl_poisson(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_51(), Some(invoke_fuzz_function_plain_i16_impl_poisson));
}

pub unsafe fn handle_fuzzed_function_x_i8_impl_poisson_2(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_59(), Some(invoke_fuzz_function_plain_i8_impl_poisson_2));
}

pub unsafe fn handle_fuzzed_function_x_u8_impl_poisson(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_67(), Some(invoke_fuzz_function_plain_u8_impl_poisson));
}

pub unsafe fn handle_fuzzed_function_x_u32_impl_poisson(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_76(), Some(invoke_fuzz_function_plain_u32_impl_poisson));
}

pub unsafe fn handle_fuzzed_function_x_u64_impl_poisson(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_94(), Some(invoke_fuzz_function_plain_u64_impl_poisson));
}

pub unsafe fn handle_fuzzed_function_x_usize_impl_poisson(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_85(), Some(invoke_fuzz_function_plain_usize_impl_poisson));
}

pub unsafe fn handle_fuzzed_function_x_u16_impl_poisson(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_103(), Some(invoke_fuzz_function_plain_u16_impl_poisson));
}

pub unsafe fn handle_fuzzed_function_x_i8_impl_zipf(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_9(), Some(invoke_fuzz_function_plain_i8_impl_zipf));
}

pub unsafe fn handle_fuzzed_function_x_i32_impl_zipf(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_33(), Some(invoke_fuzz_function_plain_i32_impl_zipf));
}

pub unsafe fn handle_fuzzed_function_x_i64_impl_zipf(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_49(), Some(invoke_fuzz_function_plain_i64_impl_zipf));
}

pub unsafe fn handle_fuzzed_function_x_isize_impl_zipf(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_41(), Some(invoke_fuzz_function_plain_isize_impl_zipf));
}

pub unsafe fn handle_fuzzed_function_x_i16_impl_zipf(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_57(), Some(invoke_fuzz_function_plain_i16_impl_zipf));
}

pub unsafe fn handle_fuzzed_function_x_i8_impl_zipf_2(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_65(), Some(invoke_fuzz_function_plain_i8_impl_zipf_2));
}

pub unsafe fn handle_fuzzed_function_x_u8_impl_zipf(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_74(), Some(invoke_fuzz_function_plain_u8_impl_zipf));
}

pub unsafe fn handle_fuzzed_function_x_u32_impl_zipf(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_83(), Some(invoke_fuzz_function_plain_u32_impl_zipf));
}

pub unsafe fn handle_fuzzed_function_x_u64_impl_zipf(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_101(), Some(invoke_fuzz_function_plain_u64_impl_zipf));
}

pub unsafe fn handle_fuzzed_function_x_usize_impl_zipf(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_92(), Some(invoke_fuzz_function_plain_usize_impl_zipf));
}

pub unsafe fn handle_fuzzed_function_x_u16_impl_zipf(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_110(), Some(invoke_fuzz_function_plain_u16_impl_zipf));
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_closed_tag_i8(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_4(),
        Some(invoke_fuzz_function_plain_i8_impl_uniform_interval_closed_closed_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_open_tag_i8(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_5(),
        Some(invoke_fuzz_function_plain_i8_impl_uniform_interval_closed_open_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_closed_tag_i8(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_6(),
        Some(invoke_fuzz_function_plain_i8_impl_uniform_interval_open_closed_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_open_tag_i8(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_7(),
        Some(invoke_fuzz_function_plain_i8_impl_uniform_interval_open_open_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_i8(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_8(), Some(invoke_fuzz_function_plain_i8_impl_uniform_i8));
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_closed_tag_f64(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_13(),
        Some(invoke_fuzz_function_plain_f64_impl_uniform_interval_closed_closed_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_open_tag_f64(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_14(),
        Some(invoke_fuzz_function_plain_f64_impl_uniform_interval_closed_open_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_closed_tag_f64(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_15(),
        Some(invoke_fuzz_function_plain_f64_impl_uniform_interval_open_closed_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_open_tag_f64(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_16(),
        Some(invoke_fuzz_function_plain_f64_impl_uniform_interval_open_open_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_f64(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_17(), Some(invoke_fuzz_function_plain_f64_impl_uniform_f64));
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_closed_tag_f32(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_21(),
        Some(invoke_fuzz_function_plain_f32_impl_uniform_interval_closed_closed_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_open_tag_f32(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_22(),
        Some(invoke_fuzz_function_plain_f32_impl_uniform_interval_closed_open_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_closed_tag_f32(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_23(),
        Some(invoke_fuzz_function_plain_f32_impl_uniform_interval_open_closed_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_open_tag_f32(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_24(),
        Some(invoke_fuzz_function_plain_f32_impl_uniform_interval_open_open_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_f32(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_25(), Some(invoke_fuzz_function_plain_f32_impl_uniform_f32));
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_closed_tag_i32(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_28(),
        Some(invoke_fuzz_function_plain_i32_impl_uniform_interval_closed_closed_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_open_tag_i32(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_29(),
        Some(invoke_fuzz_function_plain_i32_impl_uniform_interval_closed_open_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_closed_tag_i32(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_30(),
        Some(invoke_fuzz_function_plain_i32_impl_uniform_interval_open_closed_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_open_tag_i32(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_31(),
        Some(invoke_fuzz_function_plain_i32_impl_uniform_interval_open_open_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_i32(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_32(), Some(invoke_fuzz_function_plain_i32_impl_uniform_i32));
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_closed_tag_i64(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_44(),
        Some(invoke_fuzz_function_plain_i64_impl_uniform_interval_closed_closed_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_open_tag_i64(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_45(),
        Some(invoke_fuzz_function_plain_i64_impl_uniform_interval_closed_open_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_closed_tag_i64(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_46(),
        Some(invoke_fuzz_function_plain_i64_impl_uniform_interval_open_closed_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_open_tag_i64(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_47(),
        Some(invoke_fuzz_function_plain_i64_impl_uniform_interval_open_open_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_i64(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_48(), Some(invoke_fuzz_function_plain_i64_impl_uniform_i64));
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_closed_tag_isize(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_36(),
        Some(invoke_fuzz_function_plain_isize_impl_uniform_interval_closed_closed_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_open_tag_isize(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_37(),
        Some(invoke_fuzz_function_plain_isize_impl_uniform_interval_closed_open_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_closed_tag_isize(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_38(),
        Some(invoke_fuzz_function_plain_isize_impl_uniform_interval_open_closed_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_open_tag_isize(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_39(),
        Some(invoke_fuzz_function_plain_isize_impl_uniform_interval_open_open_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_isize(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_40(), Some(invoke_fuzz_function_plain_isize_impl_uniform_isize));
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_closed_tag_i16(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_52(),
        Some(invoke_fuzz_function_plain_i16_impl_uniform_interval_closed_closed_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_open_tag_i16(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_53(),
        Some(invoke_fuzz_function_plain_i16_impl_uniform_interval_closed_open_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_closed_tag_i16(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_54(),
        Some(invoke_fuzz_function_plain_i16_impl_uniform_interval_open_closed_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_open_tag_i16(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_55(),
        Some(invoke_fuzz_function_plain_i16_impl_uniform_interval_open_open_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_i16(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_56(), Some(invoke_fuzz_function_plain_i16_impl_uniform_i16));
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_closed_tag_i8_2(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_60(),
        Some(invoke_fuzz_function_plain_i8_impl_uniform_interval_closed_closed_tag_2),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_open_tag_i8_2(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_61(),
        Some(invoke_fuzz_function_plain_i8_impl_uniform_interval_closed_open_tag_2),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_closed_tag_i8_2(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_62(),
        Some(invoke_fuzz_function_plain_i8_impl_uniform_interval_open_closed_tag_2),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_open_tag_i8_2(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_63(),
        Some(invoke_fuzz_function_plain_i8_impl_uniform_interval_open_open_tag_2),
    );
}

pub unsafe fn handle_fuzzed_function_u_i8_2(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_64(), Some(invoke_fuzz_function_plain_i8_impl_uniform_i8_2));
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_closed_tag_u8(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_69(),
        Some(invoke_fuzz_function_plain_u8_impl_uniform_interval_closed_closed_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_open_tag_u8(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_70(),
        Some(invoke_fuzz_function_plain_u8_impl_uniform_interval_closed_open_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_closed_tag_u8(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_71(),
        Some(invoke_fuzz_function_plain_u8_impl_uniform_interval_open_closed_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_open_tag_u8(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_72(),
        Some(invoke_fuzz_function_plain_u8_impl_uniform_interval_open_open_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_u8(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_73(), Some(invoke_fuzz_function_plain_u8_impl_uniform_u8));
}

pub unsafe fn handle_fuzzed_function_u_fn_u8(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_68(), Some(invoke_fuzz_function_plain_u8_impl_uniform_tuple));
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_closed_tag_u32(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_78(),
        Some(invoke_fuzz_function_plain_u32_impl_uniform_interval_closed_closed_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_open_tag_u32(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_79(),
        Some(invoke_fuzz_function_plain_u32_impl_uniform_interval_closed_open_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_closed_tag_u32(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_80(),
        Some(invoke_fuzz_function_plain_u32_impl_uniform_interval_open_closed_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_open_tag_u32(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_81(),
        Some(invoke_fuzz_function_plain_u32_impl_uniform_interval_open_open_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_u32(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_82(), Some(invoke_fuzz_function_plain_u32_impl_uniform_u32));
}

pub unsafe fn handle_fuzzed_function_u_fn_u32(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_77(), Some(invoke_fuzz_function_plain_u32_impl_uniform_tuple));
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_closed_tag_u64(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_96(),
        Some(invoke_fuzz_function_plain_u64_impl_uniform_interval_closed_closed_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_open_tag_u64(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_97(),
        Some(invoke_fuzz_function_plain_u64_impl_uniform_interval_closed_open_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_closed_tag_u64(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_98(),
        Some(invoke_fuzz_function_plain_u64_impl_uniform_interval_open_closed_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_open_tag_u64(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_99(),
        Some(invoke_fuzz_function_plain_u64_impl_uniform_interval_open_open_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_u64(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_100(), Some(invoke_fuzz_function_plain_u64_impl_uniform_u64));
}

pub unsafe fn handle_fuzzed_function_u_fn_u64(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_95(), Some(invoke_fuzz_function_plain_u64_impl_uniform_tuple));
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_closed_tag_usize(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_87(),
        Some(invoke_fuzz_function_plain_usize_impl_uniform_interval_closed_closed_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_open_tag_usize(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_88(),
        Some(invoke_fuzz_function_plain_usize_impl_uniform_interval_closed_open_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_closed_tag_usize(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_89(),
        Some(invoke_fuzz_function_plain_usize_impl_uniform_interval_open_closed_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_open_tag_usize(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_90(),
        Some(invoke_fuzz_function_plain_usize_impl_uniform_interval_open_open_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_usize(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_91(), Some(invoke_fuzz_function_plain_usize_impl_uniform_usize));
}

pub unsafe fn handle_fuzzed_function_u_fn_usize(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_86(), Some(invoke_fuzz_function_plain_usize_impl_uniform_tuple));
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_closed_tag_u16(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_105(),
        Some(invoke_fuzz_function_plain_u16_impl_uniform_interval_closed_closed_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_open_tag_u16(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_106(),
        Some(invoke_fuzz_function_plain_u16_impl_uniform_interval_closed_open_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_closed_tag_u16(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_107(),
        Some(invoke_fuzz_function_plain_u16_impl_uniform_interval_open_closed_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_open_tag_u16(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_108(),
        Some(invoke_fuzz_function_plain_u16_impl_uniform_interval_open_open_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_u16(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_109(), Some(invoke_fuzz_function_plain_u16_impl_uniform_u16));
}

pub unsafe fn handle_fuzzed_function_u_fn_u16(register_fn: FunctionRef_5) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_104(), Some(invoke_fuzz_function_plain_u16_impl_uniform_tuple));
}

/// Registers the fuzzing functions for Abseil distributions.
/// Registers the fuzzing functions into the fuzztest mock map.
pub unsafe fn register_absl_random_fuzzing_mocks(register_fn: FunctionRef_5) {
    handle_fuzzed_function_x_impl_bernoulli(register_fn);
    handle_fuzzed_function_x_f32_impl_beta(register_fn);
    handle_fuzzed_function_x_f64_impl_beta(register_fn);
    handle_fuzzed_function_x_f32_impl_exponential(register_fn);
    handle_fuzzed_function_x_f64_impl_exponential(register_fn);
    handle_fuzzed_function_x_f32_impl_gaussian(register_fn);
    handle_fuzzed_function_x_f64_impl_gaussian(register_fn);
    handle_fuzzed_function_x_i8_impl_log_uniform(register_fn);
    handle_fuzzed_function_x_i8_impl_log_uniform_2(register_fn);
    handle_fuzzed_function_x_i16_impl_log_uniform(register_fn);
    handle_fuzzed_function_x_isize_impl_log_uniform(register_fn);
    handle_fuzzed_function_x_i64_impl_log_uniform(register_fn);
    handle_fuzzed_function_x_i32_impl_log_uniform(register_fn);
    handle_fuzzed_function_x_u8_impl_log_uniform(register_fn);
    handle_fuzzed_function_x_u16_impl_log_uniform(register_fn);
    handle_fuzzed_function_x_usize_impl_log_uniform(register_fn);
    handle_fuzzed_function_x_u64_impl_log_uniform(register_fn);
    handle_fuzzed_function_x_u32_impl_log_uniform(register_fn);
    handle_fuzzed_function_x_i8_impl_poisson(register_fn);
    handle_fuzzed_function_x_i8_impl_poisson_2(register_fn);
    handle_fuzzed_function_x_i16_impl_poisson(register_fn);
    handle_fuzzed_function_x_isize_impl_poisson(register_fn);
    handle_fuzzed_function_x_i64_impl_poisson(register_fn);
    handle_fuzzed_function_x_i32_impl_poisson(register_fn);
    handle_fuzzed_function_x_u8_impl_poisson(register_fn);
    handle_fuzzed_function_x_u16_impl_poisson(register_fn);
    handle_fuzzed_function_x_usize_impl_poisson(register_fn);
    handle_fuzzed_function_x_u64_impl_poisson(register_fn);
    handle_fuzzed_function_x_u32_impl_poisson(register_fn);
    handle_fuzzed_function_x_i8_impl_zipf(register_fn);
    handle_fuzzed_function_x_i8_impl_zipf_2(register_fn);
    handle_fuzzed_function_x_i16_impl_zipf(register_fn);
    handle_fuzzed_function_x_isize_impl_zipf(register_fn);
    handle_fuzzed_function_x_i64_impl_zipf(register_fn);
    handle_fuzzed_function_x_i32_impl_zipf(register_fn);
    handle_fuzzed_function_x_u8_impl_zipf(register_fn);
    handle_fuzzed_function_x_u16_impl_zipf(register_fn);
    handle_fuzzed_function_x_usize_impl_zipf(register_fn);
    handle_fuzzed_function_x_u64_impl_zipf(register_fn);
    handle_fuzzed_function_x_u32_impl_zipf(register_fn);
    handle_fuzzed_function_u_interval_open_open_tag_i8(register_fn);
    handle_fuzzed_function_u_interval_open_closed_tag_i8(register_fn);
    handle_fuzzed_function_u_interval_closed_open_tag_i8(register_fn);
    handle_fuzzed_function_u_interval_closed_closed_tag_i8(register_fn);
    handle_fuzzed_function_u_i8(register_fn);
    handle_fuzzed_function_u_interval_open_open_tag_i8_2(register_fn);
    handle_fuzzed_function_u_interval_open_closed_tag_i8_2(register_fn);
    handle_fuzzed_function_u_interval_closed_open_tag_i8_2(register_fn);
    handle_fuzzed_function_u_interval_closed_closed_tag_i8_2(register_fn);
    handle_fuzzed_function_u_i8_2(register_fn);
    handle_fuzzed_function_u_interval_open_open_tag_i16(register_fn);
    handle_fuzzed_function_u_interval_open_closed_tag_i16(register_fn);
    handle_fuzzed_function_u_interval_closed_open_tag_i16(register_fn);
    handle_fuzzed_function_u_interval_closed_closed_tag_i16(register_fn);
    handle_fuzzed_function_u_i16(register_fn);
    handle_fuzzed_function_u_interval_open_open_tag_isize(register_fn);
    handle_fuzzed_function_u_interval_open_closed_tag_isize(register_fn);
    handle_fuzzed_function_u_interval_closed_open_tag_isize(register_fn);
    handle_fuzzed_function_u_interval_closed_closed_tag_isize(register_fn);
    handle_fuzzed_function_u_isize(register_fn);
    handle_fuzzed_function_u_interval_open_open_tag_i64(register_fn);
    handle_fuzzed_function_u_interval_open_closed_tag_i64(register_fn);
    handle_fuzzed_function_u_interval_closed_open_tag_i64(register_fn);
    handle_fuzzed_function_u_interval_closed_closed_tag_i64(register_fn);
    handle_fuzzed_function_u_i64(register_fn);
    handle_fuzzed_function_u_interval_open_open_tag_i32(register_fn);
    handle_fuzzed_function_u_interval_open_closed_tag_i32(register_fn);
    handle_fuzzed_function_u_interval_closed_open_tag_i32(register_fn);
    handle_fuzzed_function_u_interval_closed_closed_tag_i32(register_fn);
    handle_fuzzed_function_u_i32(register_fn);
    handle_fuzzed_function_u_interval_open_open_tag_u8(register_fn);
    handle_fuzzed_function_u_interval_open_closed_tag_u8(register_fn);
    handle_fuzzed_function_u_interval_closed_open_tag_u8(register_fn);
    handle_fuzzed_function_u_interval_closed_closed_tag_u8(register_fn);
    handle_fuzzed_function_u_u8(register_fn);
    handle_fuzzed_function_u_interval_open_open_tag_u16(register_fn);
    handle_fuzzed_function_u_interval_open_closed_tag_u16(register_fn);
    handle_fuzzed_function_u_interval_closed_open_tag_u16(register_fn);
    handle_fuzzed_function_u_interval_closed_closed_tag_u16(register_fn);
    handle_fuzzed_function_u_u16(register_fn);
    handle_fuzzed_function_u_interval_open_open_tag_usize(register_fn);
    handle_fuzzed_function_u_interval_open_closed_tag_usize(register_fn);
    handle_fuzzed_function_u_interval_closed_open_tag_usize(register_fn);
    handle_fuzzed_function_u_interval_closed_closed_tag_usize(register_fn);
    handle_fuzzed_function_u_usize(register_fn);
    handle_fuzzed_function_u_interval_open_open_tag_u64(register_fn);
    handle_fuzzed_function_u_interval_open_closed_tag_u64(register_fn);
    handle_fuzzed_function_u_interval_closed_open_tag_u64(register_fn);
    handle_fuzzed_function_u_interval_closed_closed_tag_u64(register_fn);
    handle_fuzzed_function_u_u64(register_fn);
    handle_fuzzed_function_u_interval_open_open_tag_u32(register_fn);
    handle_fuzzed_function_u_interval_open_closed_tag_u32(register_fn);
    handle_fuzzed_function_u_interval_closed_open_tag_u32(register_fn);
    handle_fuzzed_function_u_interval_closed_closed_tag_u32(register_fn);
    handle_fuzzed_function_u_u32(register_fn);
    handle_fuzzed_function_u_interval_open_open_tag_f32(register_fn);
    handle_fuzzed_function_u_interval_open_closed_tag_f32(register_fn);
    handle_fuzzed_function_u_interval_closed_open_tag_f32(register_fn);
    handle_fuzzed_function_u_interval_closed_closed_tag_f32(register_fn);
    handle_fuzzed_function_u_f32(register_fn);
    handle_fuzzed_function_u_interval_open_open_tag_f64(register_fn);
    handle_fuzzed_function_u_interval_open_closed_tag_f64(register_fn);
    handle_fuzzed_function_u_interval_closed_open_tag_f64(register_fn);
    handle_fuzzed_function_u_interval_closed_closed_tag_f64(register_fn);
    handle_fuzzed_function_u_f64(register_fn);
    handle_fuzzed_function_u_fn_u8(register_fn);
    handle_fuzzed_function_u_fn_u16(register_fn);
    handle_fuzzed_function_u_fn_usize(register_fn);
    handle_fuzzed_function_u_fn_u64(register_fn);
    handle_fuzzed_function_u_fn_u32(register_fn);
}
