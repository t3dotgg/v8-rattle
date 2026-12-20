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

use crate::imports::{log_with_x, nexttoward};
use crate::lib::math;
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
use crate::lib::absl::functional::function_ref::FunctionRef_12;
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
use crate::lib::absl::utility::utility::{apply, apply_impl_uniform_ref, apply_ref, apply_ref_2};
use crate::lib::tuple::{
    TupleF64I16, TupleF64I32, TupleF64I64, TupleF64I8, TupleF64Isize, TupleF64U16, TupleF64U32, TupleF64U64,
    TupleF64U8, TupleF64Usize, TupleI16, TupleI32I32I32_5, TupleI64, TupleI8, TupleIsizeIsize, TupleU16U16,
    TupleU32U32U32, TupleU64, TupleU8U8U8, TupleUsizeUsize, tuple, tuple_12, tuple_2, tuple_5,
};
use crate::src::api::api;
use crate::src::maglev::maglev_graph_builder;
use crate::src::maglev::maglev_graph_builder::Call_3;
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::{
    FuzzingMockStream, FuzzingMockStreamInstruction,
};

/// Bernoulli
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplBernoulli {
    pub urbg: FuzzingMockStream,
}

impl ImplBernoulli {
    #[inline]
    pub unsafe fn call(this: *mut Self, p: f64) -> bool {
        // Just generate a boolean; mostly ignoring p.
        // The 0/1 cases are special cased to avoid returning false on constants.
        if p <= 0.0 {
            return false;
        } else if p >= 1.0 {
            return true;
        }
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            FuzzingMockStreamInstruction::Min => return false,
            FuzzingMockStreamInstruction::Max => return true,
            FuzzingMockStreamInstruction::Mean => return p >= 0.5,
            _ => {}
        }
        (FuzzingMockStream::get_int_value_u8(&raw mut (*this).urbg) & 1) != 0
    }
}

impl maglev_graph_builder::Call<*mut ImplBernoulli, f64, bool, (), (), (), (), (), (), (), (), (), ()>
    for ImplBernoulli
{
    #[inline(always)]
    unsafe fn call(this: *mut Self, p: f64) -> bool { ImplBernoulli::call(this, p) }
}

/// Beta
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplBeta<RealType> {
    pub urbg: FuzzingMockStream,
    pub _of: std::marker::PhantomData<RealType>,
}

impl ImplBeta<f64> {
    #[inline]
    pub unsafe fn call(this: *mut Self, a: f64, b: f64) -> f64 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            FuzzingMockStreamInstruction::Min => return 0.0,
            FuzzingMockStreamInstruction::Max => return 1.0,
            FuzzingMockStreamInstruction::Mean => {
                // mean
                return a / (a + b);
            }
            _ => {}
        }
        beta_distribution::<f64>::call(&mut beta_distribution::<f64>::new(a, b), &raw mut (*this).urbg)
    }
}

impl ImplBeta<f32> {
    #[inline]
    pub unsafe fn call(this: *mut Self, a: f32, b: f32) -> f32 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            FuzzingMockStreamInstruction::Min => return 0.0f64 as f32,
            FuzzingMockStreamInstruction::Max => return 1.0f64 as f32,
            FuzzingMockStreamInstruction::Mean => {
                // mean
                return a / (a + b);
            }
            _ => {}
        }
        beta_distribution::<f32>::call(&mut beta_distribution::<f32>::new(a, b), &raw mut (*this).urbg)
    }
}

impl Call_3<*mut ImplBeta<f64>, f64, f64> for ImplBeta<f64> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, a: f64, b: f64) -> f64 { ImplBeta::<f64>::call(this, a, b) }
}

impl Call_3<*mut ImplBeta<f32>, f32, f32> for ImplBeta<f32> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, a: f32, b: f32) -> f32 { ImplBeta::<f32>::call(this, a, b) }
}

/// Exponential
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplExponential<RealType> {
    pub urbg: FuzzingMockStream,
    pub _of: std::marker::PhantomData<RealType>,
}

impl ImplExponential<f64> {
    #[inline]
    pub unsafe fn call(this: *mut Self, lambda: f64) -> f64 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            FuzzingMockStreamInstruction::Min => return 0.0,
            FuzzingMockStreamInstruction::Mean => {
                // mean
                return 1.0 / lambda;
            }
            FuzzingMockStreamInstruction::Max => return f64::MAX,
            FuzzingMockStreamInstruction::AlternateVariate => {
                return uniform_real_distribution::<f64>::call::<FuzzingMockStream>(
                    &mut uniform_real_distribution::<f64>::with_lo(0.0, f64::MAX),
                    &raw mut (*this).urbg,
                );
            }
            _ => {}
        }
        exponential_distribution::<f64>::call(&mut exponential_distribution::<f64>::new(lambda), &raw mut (*this).urbg)
    }
}

impl ImplExponential<f32> {
    #[inline]
    pub unsafe fn call(this: *mut Self, lambda: f32) -> f32 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            FuzzingMockStreamInstruction::Min => return 0.0,
            FuzzingMockStreamInstruction::Mean => {
                // mean
                return 1.0 / lambda;
            }
            FuzzingMockStreamInstruction::Max => return f32::MAX,
            FuzzingMockStreamInstruction::AlternateVariate => {
                return uniform_real_distribution::<f32>::call::<FuzzingMockStream>(
                    &mut uniform_real_distribution::<f32>::with_lo(0.0, f32::MAX),
                    &raw mut (*this).urbg,
                );
            }
            _ => {}
        }
        exponential_distribution::<f32>::call(&mut exponential_distribution::<f32>::new(lambda), &raw mut (*this).urbg)
    }
}

impl maglev_graph_builder::Call<*mut ImplExponential<f64>, f64, f64, (), (), (), (), (), (), (), (), (), ()>
    for ImplExponential<f64>
{
    #[inline(always)]
    unsafe fn call(this: *mut Self, lambda: f64) -> f64 { ImplExponential::<f64>::call(this, lambda) }
}

impl maglev_graph_builder::Call<*mut ImplExponential<f32>, f32, f32, (), (), (), (), (), (), (), (), (), ()>
    for ImplExponential<f32>
{
    #[inline(always)]
    unsafe fn call(this: *mut Self, lambda: f32) -> f32 { ImplExponential::<f32>::call(this, lambda) }
}

/// Gaussian
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplGaussian<RealType> {
    pub urbg: FuzzingMockStream,
    pub _of: std::marker::PhantomData<RealType>,
}

impl ImplGaussian<f64> {
    #[inline]
    pub unsafe fn call(this: *mut Self, mean: f64, sigma: f64) -> f64 {
        let ten_sigma = sigma * 1e01;
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            // Technically the min/max are -inf/+inf.
            FuzzingMockStreamInstruction::Min => return -f64::MAX,
            FuzzingMockStreamInstruction::Max => return f64::MAX,
            FuzzingMockStreamInstruction::Mean => return mean,
            FuzzingMockStreamInstruction::AlternateVariate => {
                // this makes unlikely values much more likely.
                return uniform_real_distribution::<f64>::call::<FuzzingMockStream>(
                    &mut uniform_real_distribution::<f64>::with_lo(mean - ten_sigma, mean + ten_sigma),
                    &raw mut (*this).urbg,
                );
            }
            _ => {}
        }
        gaussian_distribution::<f64>::call(&mut gaussian_distribution::<f64>::new(mean, sigma), &raw mut (*this).urbg)
    }
}

impl ImplGaussian<f32> {
    #[inline]
    pub unsafe fn call(this: *mut Self, mean: f32, sigma: f32) -> f32 {
        let ten_sigma = sigma * 1e01;
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            // Technically the min/max are -inf/+inf.
            FuzzingMockStreamInstruction::Min => return -f32::MAX,
            FuzzingMockStreamInstruction::Max => return f32::MAX,
            FuzzingMockStreamInstruction::Mean => return mean,
            FuzzingMockStreamInstruction::AlternateVariate => {
                // this makes unlikely values much more likely.
                return uniform_real_distribution::<f32>::call::<FuzzingMockStream>(
                    &mut uniform_real_distribution::<f32>::with_lo(mean - ten_sigma, mean + ten_sigma),
                    &raw mut (*this).urbg,
                );
            }
            _ => {}
        }
        gaussian_distribution::<f32>::call(&mut gaussian_distribution::<f32>::new(mean, sigma), &raw mut (*this).urbg)
    }
}

impl Call_3<*mut ImplGaussian<f64>, f64, f64> for ImplGaussian<f64> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, mean: f64, sigma: f64) -> f64 { ImplGaussian::<f64>::call(this, mean, sigma) }
}

impl Call_3<*mut ImplGaussian<f32>, f32, f32> for ImplGaussian<f32> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, mean: f32, sigma: f32) -> f32 { ImplGaussian::<f32>::call(this, mean, sigma) }
}

/// LogUniform
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplLogUniform<IntType> {
    pub urbg: FuzzingMockStream,
    pub _of: std::marker::PhantomData<IntType>,
}

impl ImplLogUniform<i8> {
    #[inline]
    pub unsafe fn call(this: *mut Self, a: i8, b: i8, base: i8) -> i8 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            FuzzingMockStreamInstruction::Min => return a,
            FuzzingMockStreamInstruction::Max => return b,
            FuzzingMockStreamInstruction::Mean => {
                if a > 0 && b > a {
                    let log_b_over_a = log_with_x(b as f64 / a as i32 as f64);
                    return rt::f64_to_i8((b as i32 - a as i32) as f64 / log_b_over_a);
                }
            }
            FuzzingMockStreamInstruction::AlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range(&raw mut (*this).urbg, (b as i32 - a as i32) as usize)
                    .wrapping_add(a);
            }
            _ => {}
        }
        log_uniform_int_distribution::<i8, u8>::call(
            &mut log_uniform_int_distribution::<i8, u8>::new(a, b, base),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplLogUniform<i32> {
    #[inline]
    pub unsafe fn call(this: *mut Self, a: i32, b: i32, base: i32) -> i32 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            FuzzingMockStreamInstruction::Min => return a,
            FuzzingMockStreamInstruction::Max => return b,
            FuzzingMockStreamInstruction::Mean => {
                if a > 0 && b > a {
                    let log_b_over_a = log_with_x(b as f64 / a as f64);
                    return rt::f64_to_i32((b - a) as f64 / log_b_over_a);
                }
            }
            FuzzingMockStreamInstruction::AlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_i32(&raw mut (*this).urbg, b.wrapping_sub(a) as usize)
                    .wrapping_add(a);
            }
            _ => {}
        }
        log_uniform_int_distribution::<i32, u32>::call(
            &mut log_uniform_int_distribution::<i32, u32>::new(a, b, base),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplLogUniform<i64> {
    #[inline]
    pub unsafe fn call(this: *mut Self, a: i64, b: i64, base: i64) -> i64 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            FuzzingMockStreamInstruction::Min => return a,
            FuzzingMockStreamInstruction::Max => return b,
            FuzzingMockStreamInstruction::Mean => {
                if a > 0 && b > a {
                    let log_b_over_a = log_with_x(b as f64 / a as f64);
                    return rt::f64_to_i64((b - a) as f64 / log_b_over_a);
                }
            }
            FuzzingMockStreamInstruction::AlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_i64(&raw mut (*this).urbg, b.wrapping_sub(a) as usize)
                    .wrapping_add(a);
            }
            _ => {}
        }
        log_uniform_int_distribution::<i64, usize>::call(
            &mut log_uniform_int_distribution::<i64, usize>::new(a, b, base),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplLogUniform<isize> {
    #[inline]
    pub unsafe fn call(this: *mut Self, a: isize, b: isize, base: isize) -> isize {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            FuzzingMockStreamInstruction::Min => return a,
            FuzzingMockStreamInstruction::Max => return b,
            FuzzingMockStreamInstruction::Mean => {
                if a > 0 && b > a {
                    let log_b_over_a = log_with_x(b as f64 / a as f64);
                    return rt::f64_to_isize((b - a) as f64 / log_b_over_a);
                }
            }
            FuzzingMockStreamInstruction::AlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_isize(
                    &raw mut (*this).urbg,
                    b.wrapping_sub(a) as usize,
                )
                .wrapping_add(a);
            }
            _ => {}
        }
        log_uniform_int_distribution::<isize, usize>::call(
            &mut log_uniform_int_distribution::<isize, usize>::new(a, b, base),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplLogUniform<i16> {
    #[inline]
    pub unsafe fn call(this: *mut Self, a: i16, b: i16, base: i16) -> i16 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            FuzzingMockStreamInstruction::Min => return a,
            FuzzingMockStreamInstruction::Max => return b,
            FuzzingMockStreamInstruction::Mean => {
                if a > 0 && b > a {
                    let log_b_over_a = log_with_x(b as f64 / a as i32 as f64);
                    return rt::f64_to_i16((b as i32 - a as i32) as f64 / log_b_over_a);
                }
            }
            FuzzingMockStreamInstruction::AlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_i16(
                    &raw mut (*this).urbg,
                    (b as i32 - a as i32) as usize,
                )
                .wrapping_add(a);
            }
            _ => {}
        }
        log_uniform_int_distribution::<i16, u16>::call(
            &mut log_uniform_int_distribution::<i16, u16>::new(a, b, base),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplLogUniform<u8> {
    #[inline]
    pub unsafe fn call(this: *mut Self, a: u8, b: u8, base: u8) -> u8 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            FuzzingMockStreamInstruction::Min => return a,
            FuzzingMockStreamInstruction::Max => return b,
            FuzzingMockStreamInstruction::Mean => {
                if a > 0 && b > a {
                    let log_b_over_a = log_with_x(b as f64 / a as i32 as f64);
                    return rt::f64_to_u8((b as i32 - a as i32) as f64 / log_b_over_a);
                }
            }
            FuzzingMockStreamInstruction::AlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_u8(
                    &raw mut (*this).urbg,
                    (b as i32 - a as i32) as usize,
                )
                .wrapping_add(a);
            }
            _ => {}
        }
        <log_uniform_int_distribution<u8>>::call(
            &mut <log_uniform_int_distribution<u8>>::new(a, b, base),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplLogUniform<u32> {
    #[inline]
    pub unsafe fn call(this: *mut Self, a: u32, b: u32, base: u32) -> u32 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            FuzzingMockStreamInstruction::Min => return a,
            FuzzingMockStreamInstruction::Max => return b,
            FuzzingMockStreamInstruction::Mean => {
                if a > 0 && b > a {
                    let log_b_over_a = log_with_x(b as f64 / a as f64);
                    return rt::f64_to_u32(b.wrapping_sub(a) as f64 / log_b_over_a);
                }
            }
            FuzzingMockStreamInstruction::AlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_u32(&raw mut (*this).urbg, b.wrapping_sub(a) as usize)
                    .wrapping_add(a);
            }
            _ => {}
        }
        <log_uniform_int_distribution<u32>>::call(
            &mut <log_uniform_int_distribution<u32>>::new(a, b, base),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplLogUniform<u64> {
    #[inline]
    pub unsafe fn call(this: *mut Self, a: u64, b: u64, base: u64) -> u64 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            FuzzingMockStreamInstruction::Min => return a,
            FuzzingMockStreamInstruction::Max => return b,
            FuzzingMockStreamInstruction::Mean => {
                if a > 0 && b > a {
                    let log_b_over_a = log_with_x(b as f64 / a as f64);
                    return rt::f64_to_u64(b.wrapping_sub(a) as f64 / log_b_over_a);
                }
            }
            FuzzingMockStreamInstruction::AlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_u64(&raw mut (*this).urbg, b.wrapping_sub(a) as usize)
                    .wrapping_add(a);
            }
            _ => {}
        }
        log_uniform_int_distribution::<u64, usize>::call(
            &mut log_uniform_int_distribution::<u64, usize>::new(a, b, base),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplLogUniform<usize> {
    #[inline]
    pub unsafe fn call(this: *mut Self, a: usize, b: usize, base: usize) -> usize {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            FuzzingMockStreamInstruction::Min => return a,
            FuzzingMockStreamInstruction::Max => return b,
            FuzzingMockStreamInstruction::Mean => {
                if a > 0 && b > a {
                    let log_b_over_a = log_with_x(b as f64 / a as f64);
                    return rt::f64_to_usize(b.wrapping_sub(a) as f64 / log_b_over_a);
                }
            }
            FuzzingMockStreamInstruction::AlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_usize(&raw mut (*this).urbg, b.wrapping_sub(a))
                    .wrapping_add(a);
            }
            _ => {}
        }
        <log_uniform_int_distribution<usize>>::call(
            &mut <log_uniform_int_distribution<usize>>::new(a, b, base),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplLogUniform<u16> {
    #[inline]
    pub unsafe fn call(this: *mut Self, a: u16, b: u16, base: u16) -> u16 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            FuzzingMockStreamInstruction::Min => return a,
            FuzzingMockStreamInstruction::Max => return b,
            FuzzingMockStreamInstruction::Mean => {
                if a > 0 && b > a {
                    let log_b_over_a = log_with_x(b as f64 / a as i32 as f64);
                    return rt::f64_to_u16((b as i32 - a as i32) as f64 / log_b_over_a);
                }
            }
            FuzzingMockStreamInstruction::AlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_u16(
                    &raw mut (*this).urbg,
                    (b as i32 - a as i32) as usize,
                )
                .wrapping_add(a);
            }
            _ => {}
        }
        <log_uniform_int_distribution<u16>>::call(
            &mut <log_uniform_int_distribution<u16>>::new(a, b, base),
            &raw mut (*this).urbg,
        )
    }
}

pub trait Call<T, U, IntType>: Sized {
    unsafe fn call(this: *mut Self, a: T, b: U, base: U) -> IntType;
}

impl Call<i8, i8, i8> for ImplLogUniform<i8> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, a: i8, b: i8, base: i8) -> i8 { ImplLogUniform::<i8>::call(this, a, b, base) }
}

impl Call<i32, i32, i32> for ImplLogUniform<i32> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, a: i32, b: i32, base: i32) -> i32 { ImplLogUniform::<i32>::call(this, a, b, base) }
}

impl Call<i64, i64, i64> for ImplLogUniform<i64> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, a: i64, b: i64, base: i64) -> i64 { ImplLogUniform::<i64>::call(this, a, b, base) }
}

impl Call<isize, isize, isize> for ImplLogUniform<isize> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, a: isize, b: isize, base: isize) -> isize {
        ImplLogUniform::<isize>::call(this, a, b, base)
    }
}

impl Call<i16, i16, i16> for ImplLogUniform<i16> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, a: i16, b: i16, base: i16) -> i16 { ImplLogUniform::<i16>::call(this, a, b, base) }
}

impl Call<u8, u8, u8> for ImplLogUniform<u8> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, a: u8, b: u8, base: u8) -> u8 { ImplLogUniform::<u8>::call(this, a, b, base) }
}

impl Call<u32, u32, u32> for ImplLogUniform<u32> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, a: u32, b: u32, base: u32) -> u32 { ImplLogUniform::<u32>::call(this, a, b, base) }
}

impl Call<u64, u64, u64> for ImplLogUniform<u64> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, a: u64, b: u64, base: u64) -> u64 { ImplLogUniform::<u64>::call(this, a, b, base) }
}

impl Call<usize, usize, usize> for ImplLogUniform<usize> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, a: usize, b: usize, base: usize) -> usize {
        ImplLogUniform::<usize>::call(this, a, b, base)
    }
}

impl Call<u16, u16, u16> for ImplLogUniform<u16> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, a: u16, b: u16, base: u16) -> u16 { ImplLogUniform::<u16>::call(this, a, b, base) }
}

/// Poisson
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplPoisson<IntType> {
    pub urbg: FuzzingMockStream,
    pub _of: std::marker::PhantomData<IntType>,
}

impl ImplPoisson<i8> {
    #[inline]
    pub unsafe fn call(this: *mut Self, lambda: f64) -> i8 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            FuzzingMockStreamInstruction::Min => return 0,
            FuzzingMockStreamInstruction::Max => return i8::MAX,
            FuzzingMockStreamInstruction::Mean => return rt::f64_to_i8(lambda),
            FuzzingMockStreamInstruction::AlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range(&raw mut (*this).urbg, i8::MAX as usize);
            }
            _ => {}
        }
        poisson_distribution::<i8>::call::<FuzzingMockStream>(
            &mut poisson_distribution::<i8>::new(lambda),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplPoisson<i32> {
    #[inline]
    pub unsafe fn call(this: *mut Self, lambda: f64) -> i32 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            FuzzingMockStreamInstruction::Min => return 0,
            FuzzingMockStreamInstruction::Max => return i32::MAX,
            FuzzingMockStreamInstruction::Mean => return rt::f64_to_i32(lambda),
            FuzzingMockStreamInstruction::AlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_i32(&raw mut (*this).urbg, i32::MAX as usize);
            }
            _ => {}
        }
        poisson_distribution::<i32>::call::<FuzzingMockStream>(
            &mut poisson_distribution::<i32>::new(lambda),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplPoisson<i64> {
    #[inline]
    pub unsafe fn call(this: *mut Self, lambda: f64) -> i64 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            FuzzingMockStreamInstruction::Min => return 0,
            FuzzingMockStreamInstruction::Max => return i64::MAX,
            FuzzingMockStreamInstruction::Mean => return rt::f64_to_i64(lambda),
            FuzzingMockStreamInstruction::AlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_i64(&raw mut (*this).urbg, i64::MAX as usize);
            }
            _ => {}
        }
        poisson_distribution::<i64>::call::<FuzzingMockStream>(
            &mut poisson_distribution::<i64>::new(lambda),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplPoisson<isize> {
    #[inline]
    pub unsafe fn call(this: *mut Self, lambda: f64) -> isize {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            FuzzingMockStreamInstruction::Min => return 0,
            FuzzingMockStreamInstruction::Max => return isize::MAX,
            FuzzingMockStreamInstruction::Mean => return rt::f64_to_isize(lambda),
            FuzzingMockStreamInstruction::AlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_isize(&raw mut (*this).urbg, isize::MAX as usize);
            }
            _ => {}
        }
        poisson_distribution::<isize>::call::<FuzzingMockStream>(
            &mut poisson_distribution::<isize>::new(lambda),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplPoisson<i16> {
    #[inline]
    pub unsafe fn call(this: *mut Self, lambda: f64) -> i16 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            FuzzingMockStreamInstruction::Min => return 0,
            FuzzingMockStreamInstruction::Max => return i16::MAX,
            FuzzingMockStreamInstruction::Mean => return rt::f64_to_i16(lambda),
            FuzzingMockStreamInstruction::AlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_i16(&raw mut (*this).urbg, i16::MAX as usize);
            }
            _ => {}
        }
        poisson_distribution::<i16>::call::<FuzzingMockStream>(
            &mut poisson_distribution::<i16>::new(lambda),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplPoisson<u8> {
    #[inline]
    pub unsafe fn call(this: *mut Self, lambda: f64) -> u8 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            FuzzingMockStreamInstruction::Min => return 0,
            FuzzingMockStreamInstruction::Max => return u8::MAX,
            FuzzingMockStreamInstruction::Mean => return rt::f64_to_u8(lambda),
            FuzzingMockStreamInstruction::AlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_u8(&raw mut (*this).urbg, u8::MAX as usize);
            }
            _ => {}
        }
        poisson_distribution::<u8>::call::<FuzzingMockStream>(
            &mut poisson_distribution::<u8>::new(lambda),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplPoisson<u32> {
    #[inline]
    pub unsafe fn call(this: *mut Self, lambda: f64) -> u32 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            FuzzingMockStreamInstruction::Min => return 0,
            FuzzingMockStreamInstruction::Max => return u32::MAX,
            FuzzingMockStreamInstruction::Mean => return rt::f64_to_u32(lambda),
            FuzzingMockStreamInstruction::AlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_u32(&raw mut (*this).urbg, u32::MAX as usize);
            }
            _ => {}
        }
        poisson_distribution::<u32>::call::<FuzzingMockStream>(
            &mut poisson_distribution::<u32>::new(lambda),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplPoisson<u64> {
    #[inline]
    pub unsafe fn call(this: *mut Self, lambda: f64) -> u64 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            FuzzingMockStreamInstruction::Min => return 0,
            FuzzingMockStreamInstruction::Max => return u64::MAX,
            FuzzingMockStreamInstruction::Mean => return rt::f64_to_u64(lambda),
            FuzzingMockStreamInstruction::AlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_u64(&raw mut (*this).urbg, u64::MAX as usize);
            }
            _ => {}
        }
        poisson_distribution::<u64>::call::<FuzzingMockStream>(
            &mut poisson_distribution::<u64>::new(lambda),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplPoisson<usize> {
    #[inline]
    pub unsafe fn call(this: *mut Self, lambda: f64) -> usize {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            FuzzingMockStreamInstruction::Min => return 0,
            FuzzingMockStreamInstruction::Max => return usize::MAX,
            FuzzingMockStreamInstruction::Mean => return rt::f64_to_usize(lambda),
            FuzzingMockStreamInstruction::AlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_usize(&raw mut (*this).urbg, usize::MAX);
            }
            _ => {}
        }
        poisson_distribution::<usize>::call::<FuzzingMockStream>(
            &mut poisson_distribution::<usize>::new(lambda),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplPoisson<u16> {
    #[inline]
    pub unsafe fn call(this: *mut Self, lambda: f64) -> u16 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            FuzzingMockStreamInstruction::Min => return 0,
            FuzzingMockStreamInstruction::Max => return u16::MAX,
            FuzzingMockStreamInstruction::Mean => return rt::f64_to_u16(lambda),
            FuzzingMockStreamInstruction::AlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_u16(&raw mut (*this).urbg, u16::MAX as usize);
            }
            _ => {}
        }
        poisson_distribution::<u16>::call::<FuzzingMockStream>(
            &mut poisson_distribution::<u16>::new(lambda),
            &raw mut (*this).urbg,
        )
    }
}

impl maglev_graph_builder::Call<*mut ImplPoisson<i8>, f64, i8, (), (), (), (), (), (), (), (), (), ()>
    for ImplPoisson<i8>
{
    #[inline(always)]
    unsafe fn call(this: *mut Self, lambda: f64) -> i8 { ImplPoisson::<i8>::call(this, lambda) }
}

impl maglev_graph_builder::Call<*mut ImplPoisson<i32>, f64, i32, (), (), (), (), (), (), (), (), (), ()>
    for ImplPoisson<i32>
{
    #[inline(always)]
    unsafe fn call(this: *mut Self, lambda: f64) -> i32 { ImplPoisson::<i32>::call(this, lambda) }
}

impl maglev_graph_builder::Call<*mut ImplPoisson<i64>, f64, i64, (), (), (), (), (), (), (), (), (), ()>
    for ImplPoisson<i64>
{
    #[inline(always)]
    unsafe fn call(this: *mut Self, lambda: f64) -> i64 { ImplPoisson::<i64>::call(this, lambda) }
}

impl maglev_graph_builder::Call<*mut ImplPoisson<isize>, f64, isize, (), (), (), (), (), (), (), (), (), ()>
    for ImplPoisson<isize>
{
    #[inline(always)]
    unsafe fn call(this: *mut Self, lambda: f64) -> isize { ImplPoisson::<isize>::call(this, lambda) }
}

impl maglev_graph_builder::Call<*mut ImplPoisson<i16>, f64, i16, (), (), (), (), (), (), (), (), (), ()>
    for ImplPoisson<i16>
{
    #[inline(always)]
    unsafe fn call(this: *mut Self, lambda: f64) -> i16 { ImplPoisson::<i16>::call(this, lambda) }
}

impl maglev_graph_builder::Call<*mut ImplPoisson<u8>, f64, u8, (), (), (), (), (), (), (), (), (), ()>
    for ImplPoisson<u8>
{
    #[inline(always)]
    unsafe fn call(this: *mut Self, lambda: f64) -> u8 { ImplPoisson::<u8>::call(this, lambda) }
}

impl maglev_graph_builder::Call<*mut ImplPoisson<u32>, f64, u32, (), (), (), (), (), (), (), (), (), ()>
    for ImplPoisson<u32>
{
    #[inline(always)]
    unsafe fn call(this: *mut Self, lambda: f64) -> u32 { ImplPoisson::<u32>::call(this, lambda) }
}

impl maglev_graph_builder::Call<*mut ImplPoisson<u64>, f64, u64, (), (), (), (), (), (), (), (), (), ()>
    for ImplPoisson<u64>
{
    #[inline(always)]
    unsafe fn call(this: *mut Self, lambda: f64) -> u64 { ImplPoisson::<u64>::call(this, lambda) }
}

impl maglev_graph_builder::Call<*mut ImplPoisson<usize>, f64, usize, (), (), (), (), (), (), (), (), (), ()>
    for ImplPoisson<usize>
{
    #[inline(always)]
    unsafe fn call(this: *mut Self, lambda: f64) -> usize { ImplPoisson::<usize>::call(this, lambda) }
}

impl maglev_graph_builder::Call<*mut ImplPoisson<u16>, f64, u16, (), (), (), (), (), (), (), (), (), ()>
    for ImplPoisson<u16>
{
    #[inline(always)]
    unsafe fn call(this: *mut Self, lambda: f64) -> u16 { ImplPoisson::<u16>::call(this, lambda) }
}

/// Zipf
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplZipf<IntType> {
    pub urbg: FuzzingMockStream,
    pub _of: std::marker::PhantomData<IntType>,
}

impl ImplZipf<i8> {
    #[inline]
    pub unsafe fn call(this: *mut Self, k: i8, q: f64, v: f64) -> i8 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            FuzzingMockStreamInstruction::Min => return 0,
            FuzzingMockStreamInstruction::Max => return k,
            FuzzingMockStreamInstruction::AlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range(&raw mut (*this).urbg, k as usize);
            }
            _ => {}
        }
        zipf_distribution::<i8>::call::<FuzzingMockStream>(
            &mut zipf_distribution::<i8>::new(k, q, v),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplZipf<i32> {
    #[inline]
    pub unsafe fn call(this: *mut Self, k: i32, q: f64, v: f64) -> i32 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            FuzzingMockStreamInstruction::Min => return 0,
            FuzzingMockStreamInstruction::Max => return k,
            FuzzingMockStreamInstruction::AlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_i32(&raw mut (*this).urbg, k as usize);
            }
            _ => {}
        }
        zipf_distribution::<i32>::call::<FuzzingMockStream>(
            &mut zipf_distribution::<i32>::new(k, q, v),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplZipf<i64> {
    #[inline]
    pub unsafe fn call(this: *mut Self, k: i64, q: f64, v: f64) -> i64 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            FuzzingMockStreamInstruction::Min => return 0,
            FuzzingMockStreamInstruction::Max => return k,
            FuzzingMockStreamInstruction::AlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_i64(&raw mut (*this).urbg, k as usize);
            }
            _ => {}
        }
        zipf_distribution::<i64>::call::<FuzzingMockStream>(
            &mut zipf_distribution::<i64>::new(k, q, v),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplZipf<isize> {
    #[inline]
    pub unsafe fn call(this: *mut Self, k: isize, q: f64, v: f64) -> isize {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            FuzzingMockStreamInstruction::Min => return 0,
            FuzzingMockStreamInstruction::Max => return k,
            FuzzingMockStreamInstruction::AlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_isize(&raw mut (*this).urbg, k as usize);
            }
            _ => {}
        }
        zipf_distribution::<isize>::call::<FuzzingMockStream>(
            &mut zipf_distribution::<isize>::new(k, q, v),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplZipf<i16> {
    #[inline]
    pub unsafe fn call(this: *mut Self, k: i16, q: f64, v: f64) -> i16 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            FuzzingMockStreamInstruction::Min => return 0,
            FuzzingMockStreamInstruction::Max => return k,
            FuzzingMockStreamInstruction::AlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_i16(&raw mut (*this).urbg, k as usize);
            }
            _ => {}
        }
        zipf_distribution::<i16>::call::<FuzzingMockStream>(
            &mut zipf_distribution::<i16>::new(k, q, v),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplZipf<u8> {
    #[inline]
    pub unsafe fn call(this: *mut Self, k: u8, q: f64, v: f64) -> u8 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            FuzzingMockStreamInstruction::Min => return 0,
            FuzzingMockStreamInstruction::Max => return k,
            FuzzingMockStreamInstruction::AlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_u8(&raw mut (*this).urbg, k as usize);
            }
            _ => {}
        }
        zipf_distribution::<u8>::call::<FuzzingMockStream>(
            &mut zipf_distribution::<u8>::new(k, q, v),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplZipf<u32> {
    #[inline]
    pub unsafe fn call(this: *mut Self, k: u32, q: f64, v: f64) -> u32 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            FuzzingMockStreamInstruction::Min => return 0,
            FuzzingMockStreamInstruction::Max => return k,
            FuzzingMockStreamInstruction::AlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_u32(&raw mut (*this).urbg, k as usize);
            }
            _ => {}
        }
        zipf_distribution::<u32>::call::<FuzzingMockStream>(
            &mut zipf_distribution::<u32>::new(k, q, v),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplZipf<u64> {
    #[inline]
    pub unsafe fn call(this: *mut Self, k: u64, q: f64, v: f64) -> u64 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            FuzzingMockStreamInstruction::Min => return 0,
            FuzzingMockStreamInstruction::Max => return k,
            FuzzingMockStreamInstruction::AlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_u64(&raw mut (*this).urbg, k as usize);
            }
            _ => {}
        }
        zipf_distribution::<u64>::call::<FuzzingMockStream>(
            &mut zipf_distribution::<u64>::new(k, q, v),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplZipf<usize> {
    #[inline]
    pub unsafe fn call(this: *mut Self, k: usize, q: f64, v: f64) -> usize {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            FuzzingMockStreamInstruction::Min => return 0,
            FuzzingMockStreamInstruction::Max => return k,
            FuzzingMockStreamInstruction::AlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_usize(&raw mut (*this).urbg, k);
            }
            _ => {}
        }
        zipf_distribution::<usize>::call::<FuzzingMockStream>(
            &mut zipf_distribution::<usize>::new(k, q, v),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplZipf<u16> {
    #[inline]
    pub unsafe fn call(this: *mut Self, k: u16, q: f64, v: f64) -> u16 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            FuzzingMockStreamInstruction::Min => return 0,
            FuzzingMockStreamInstruction::Max => return k,
            FuzzingMockStreamInstruction::AlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_u16(&raw mut (*this).urbg, k as usize);
            }
            _ => {}
        }
        zipf_distribution::<u16>::call::<FuzzingMockStream>(
            &mut zipf_distribution::<u16>::new(k, q, v),
            &raw mut (*this).urbg,
        )
    }
}

impl Call<i8, f64, i8> for ImplZipf<i8> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, k: i8, q: f64, v: f64) -> i8 { ImplZipf::<i8>::call(this, k, q, v) }
}

impl Call<i32, f64, i32> for ImplZipf<i32> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, k: i32, q: f64, v: f64) -> i32 { ImplZipf::<i32>::call(this, k, q, v) }
}

impl Call<i64, f64, i64> for ImplZipf<i64> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, k: i64, q: f64, v: f64) -> i64 { ImplZipf::<i64>::call(this, k, q, v) }
}

impl Call<isize, f64, isize> for ImplZipf<isize> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, k: isize, q: f64, v: f64) -> isize { ImplZipf::<isize>::call(this, k, q, v) }
}

impl Call<i16, f64, i16> for ImplZipf<i16> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, k: i16, q: f64, v: f64) -> i16 { ImplZipf::<i16>::call(this, k, q, v) }
}

impl Call<u8, f64, u8> for ImplZipf<u8> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, k: u8, q: f64, v: f64) -> u8 { ImplZipf::<u8>::call(this, k, q, v) }
}

impl Call<u32, f64, u32> for ImplZipf<u32> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, k: u32, q: f64, v: f64) -> u32 { ImplZipf::<u32>::call(this, k, q, v) }
}

impl Call<u64, f64, u64> for ImplZipf<u64> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, k: u64, q: f64, v: f64) -> u64 { ImplZipf::<u64>::call(this, k, q, v) }
}

impl Call<usize, f64, usize> for ImplZipf<usize> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, k: usize, q: f64, v: f64) -> usize { ImplZipf::<usize>::call(this, k, q, v) }
}

impl Call<u16, f64, u16> for ImplZipf<u16> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, k: u16, q: f64, v: f64) -> u16 { ImplZipf::<u16>::call(this, k, q, v) }
}

/// Uniform
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplUniform<R> {
    pub urbg: FuzzingMockStream,
    pub _of: std::marker::PhantomData<R>,
}

impl ImplUniform<i8> {
    #[inline]
    pub unsafe fn call_with_interval_closed_closed_tag(
        this: *mut Self,
        p1: IntervalClosedClosedTag,
        min: i8,
        max: i8,
    ) -> i8 {
        // Only int-typed calls should reach here.
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            FuzzingMockStreamInstruction::Min => return min,
            FuzzingMockStreamInstruction::Max => return max,
            FuzzingMockStreamInstruction::Mean => return min.wrapping_add(((max as i32 - min as i32) / 2) as i8),
            FuzzingMockStreamInstruction::AlternateVariate => {
                // This is non-uniform, but it consumes fewer bytes from data stream.
                return min.wrapping_add(FuzzingMockStream::get_int_value_in_range(
                    &raw mut (*this).urbg,
                    (max as usize).wrapping_sub(min as usize),
                ));
            }
            _ => {}
        }
        // Fallback to absl::uniform_int_distribution.
        uniform_int_distribution::<i8, u8>::call::<FuzzingMockStream>(
            &mut uniform_int_distribution::<i8, u8>::new(min, max),
            &raw mut (*this).urbg,
        )
    }

    #[inline]
    pub unsafe fn call_with_interval_closed_open_tag(
        this: *mut Self,
        p1: IntervalClosedOpenTag,
        min: i8,
        max: i8,
    ) -> i8 {
        Self::call_with_interval_closed_closed_tag(this, INTERVAL_CLOSED_CLOSED, min, max.wrapping_sub(1))
    }

    #[inline]
    pub unsafe fn call_with_interval_open_open_tag(this: *mut Self, p1: IntervalOpenOpenTag, min: i8, max: i8) -> i8 {
        Self::call_with_interval_closed_open_tag(this, INTERVAL_CLOSED_OPEN, min.wrapping_add(1), max)
    }

    #[inline]
    pub unsafe fn call_with_interval_open_closed_tag(
        this: *mut Self,
        p1: IntervalOpenClosedTag,
        min: i8,
        max: i8,
    ) -> i8 {
        Self::call_with_interval_closed_closed_tag(this, INTERVAL_CLOSED_CLOSED, min.wrapping_add(1), max)
    }
}

impl ImplUniform<f64> {
    #[inline]
    pub unsafe fn call_with_interval_closed_closed_tag(
        this: *mut Self,
        p1: IntervalClosedClosedTag,
        min: f64,
        max: f64,
    ) -> f64 {
        Self::call_with_interval_closed_open_tag(
            this,
            INTERVAL_CLOSED_OPEN,
            min,
            nexttoward(max, rt::same_bytes(rt::f80_from_f64(f64::MAX))),
        )
    }

    #[inline]
    pub unsafe fn call_with_interval_closed_open_tag(
        this: *mut Self,
        p1: IntervalClosedOpenTag,
        min: f64,
        max: f64,
    ) -> f64 {
        // Only real-typed calls should reach here.
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            FuzzingMockStreamInstruction::Min => return min,
            FuzzingMockStreamInstruction::Max => {
                return nexttoward(max, rt::same_bytes(rt::f80_from_f64(f64::MIN_POSITIVE)));
            }
            FuzzingMockStreamInstruction::Mean => return min + (max - min) / 2.0,
            _ => {}
        }
        uniform_real_distribution::<f64>::call::<FuzzingMockStream>(
            &mut uniform_real_distribution::<f64>::with_lo(min, max),
            &raw mut (*this).urbg,
        )
    }

    #[inline]
    pub unsafe fn call_with_interval_open_open_tag(
        this: *mut Self,
        p1: IntervalOpenOpenTag,
        min: f64,
        max: f64,
    ) -> f64 {
        Self::call_with_interval_closed_open_tag(
            this,
            INTERVAL_CLOSED_OPEN,
            nexttoward(min, rt::same_bytes(rt::f80_from_f64(max))),
            max,
        )
    }

    #[inline]
    pub unsafe fn call_with_interval_open_closed_tag(
        this: *mut Self,
        p1: IntervalOpenClosedTag,
        min: f64,
        max: f64,
    ) -> f64 {
        Self::call_with_interval_closed_closed_tag(
            this,
            INTERVAL_CLOSED_CLOSED,
            nexttoward(min, rt::same_bytes(rt::f80_from_f64(max))),
            max,
        )
    }
}

impl ImplUniform<f32> {
    #[inline]
    pub unsafe fn call_with_interval_closed_closed_tag(
        this: *mut Self,
        p1: IntervalClosedClosedTag,
        min: f32,
        max: f32,
    ) -> f32 {
        Self::call_with_interval_closed_open_tag(
            this,
            INTERVAL_CLOSED_OPEN,
            min,
            math::nexttoward(max, rt::f80_from_f64(f32::MAX as f64)),
        )
    }

    #[inline]
    pub unsafe fn call_with_interval_closed_open_tag(
        this: *mut Self,
        p1: IntervalClosedOpenTag,
        min: f32,
        max: f32,
    ) -> f32 {
        // Only real-typed calls should reach here.
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            FuzzingMockStreamInstruction::Min => return min,
            FuzzingMockStreamInstruction::Max => {
                return math::nexttoward(max, rt::f80_from_f64(f32::MIN_POSITIVE as f64));
            }
            FuzzingMockStreamInstruction::Mean => return min + (max - min) / 2.0,
            _ => {}
        }
        uniform_real_distribution::<f32>::call::<FuzzingMockStream>(
            &mut uniform_real_distribution::<f32>::with_lo(min, max),
            &raw mut (*this).urbg,
        )
    }

    #[inline]
    pub unsafe fn call_with_interval_open_open_tag(
        this: *mut Self,
        p1: IntervalOpenOpenTag,
        min: f32,
        max: f32,
    ) -> f32 {
        Self::call_with_interval_closed_open_tag(
            this,
            INTERVAL_CLOSED_OPEN,
            math::nexttoward(min, rt::f80_from_f64(max as f64)),
            max,
        )
    }

    #[inline]
    pub unsafe fn call_with_interval_open_closed_tag(
        this: *mut Self,
        p1: IntervalOpenClosedTag,
        min: f32,
        max: f32,
    ) -> f32 {
        Self::call_with_interval_closed_closed_tag(
            this,
            INTERVAL_CLOSED_CLOSED,
            math::nexttoward(min, rt::f80_from_f64(max as f64)),
            max,
        )
    }
}

impl ImplUniform<i32> {
    #[inline]
    pub unsafe fn call_with_interval_closed_closed_tag(
        this: *mut Self,
        p1: IntervalClosedClosedTag,
        min: i32,
        max: i32,
    ) -> i32 {
        // Only int-typed calls should reach here.
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            FuzzingMockStreamInstruction::Min => return min,
            FuzzingMockStreamInstruction::Max => return max,
            FuzzingMockStreamInstruction::Mean => return min.wrapping_add(max.wrapping_sub(min) / 2),
            FuzzingMockStreamInstruction::AlternateVariate => {
                // This is non-uniform, but it consumes fewer bytes from data stream.
                return min.wrapping_add(FuzzingMockStream::get_int_value_in_range_i32(
                    &raw mut (*this).urbg,
                    (max as usize).wrapping_sub(min as usize),
                ));
            }
            _ => {}
        }
        // Fallback to absl::uniform_int_distribution.
        uniform_int_distribution::<i32, u32>::call::<FuzzingMockStream>(
            &mut uniform_int_distribution::<i32, u32>::new(min, max),
            &raw mut (*this).urbg,
        )
    }

    #[inline]
    pub unsafe fn call_with_interval_closed_open_tag(
        this: *mut Self,
        p1: IntervalClosedOpenTag,
        min: i32,
        max: i32,
    ) -> i32 {
        Self::call_with_interval_closed_closed_tag(this, INTERVAL_CLOSED_CLOSED, min, max.wrapping_sub(1))
    }

    #[inline]
    pub unsafe fn call_with_interval_open_open_tag(
        this: *mut Self,
        p1: IntervalOpenOpenTag,
        min: i32,
        max: i32,
    ) -> i32 {
        Self::call_with_interval_closed_open_tag(this, INTERVAL_CLOSED_OPEN, min.wrapping_add(1), max)
    }

    #[inline]
    pub unsafe fn call_with_interval_open_closed_tag(
        this: *mut Self,
        p1: IntervalOpenClosedTag,
        min: i32,
        max: i32,
    ) -> i32 {
        Self::call_with_interval_closed_closed_tag(this, INTERVAL_CLOSED_CLOSED, min.wrapping_add(1), max)
    }
}

impl ImplUniform<i64> {
    #[inline]
    pub unsafe fn call_with_interval_closed_closed_tag(
        this: *mut Self,
        p1: IntervalClosedClosedTag,
        min: i64,
        max: i64,
    ) -> i64 {
        // Only int-typed calls should reach here.
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            FuzzingMockStreamInstruction::Min => return min,
            FuzzingMockStreamInstruction::Max => return max,
            FuzzingMockStreamInstruction::Mean => return min.wrapping_add(max.wrapping_sub(min) / 2),
            FuzzingMockStreamInstruction::AlternateVariate => {
                // This is non-uniform, but it consumes fewer bytes from data stream.
                return min.wrapping_add(FuzzingMockStream::get_int_value_in_range_i64(
                    &raw mut (*this).urbg,
                    (max as usize).wrapping_sub(min as usize),
                ));
            }
            _ => {}
        }
        // Fallback to absl::uniform_int_distribution.
        uniform_int_distribution::<i64, usize>::call::<FuzzingMockStream>(
            &mut uniform_int_distribution::<i64, usize>::new(min, max),
            &raw mut (*this).urbg,
        )
    }

    #[inline]
    pub unsafe fn call_with_interval_closed_open_tag(
        this: *mut Self,
        p1: IntervalClosedOpenTag,
        min: i64,
        max: i64,
    ) -> i64 {
        Self::call_with_interval_closed_closed_tag(this, INTERVAL_CLOSED_CLOSED, min, max.wrapping_sub(1))
    }

    #[inline]
    pub unsafe fn call_with_interval_open_open_tag(
        this: *mut Self,
        p1: IntervalOpenOpenTag,
        min: i64,
        max: i64,
    ) -> i64 {
        Self::call_with_interval_closed_open_tag(this, INTERVAL_CLOSED_OPEN, min.wrapping_add(1), max)
    }

    #[inline]
    pub unsafe fn call_with_interval_open_closed_tag(
        this: *mut Self,
        p1: IntervalOpenClosedTag,
        min: i64,
        max: i64,
    ) -> i64 {
        Self::call_with_interval_closed_closed_tag(this, INTERVAL_CLOSED_CLOSED, min.wrapping_add(1), max)
    }
}

impl ImplUniform<isize> {
    #[inline]
    pub unsafe fn call_with_interval_closed_closed_tag(
        this: *mut Self,
        p1: IntervalClosedClosedTag,
        min: isize,
        max: isize,
    ) -> isize {
        // Only int-typed calls should reach here.
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            FuzzingMockStreamInstruction::Min => return min,
            FuzzingMockStreamInstruction::Max => return max,
            FuzzingMockStreamInstruction::Mean => return min.wrapping_add(max.wrapping_sub(min) / 2),
            FuzzingMockStreamInstruction::AlternateVariate => {
                // This is non-uniform, but it consumes fewer bytes from data stream.
                return min.wrapping_add(FuzzingMockStream::get_int_value_in_range_isize(
                    &raw mut (*this).urbg,
                    (max as usize).wrapping_sub(min as usize),
                ));
            }
            _ => {}
        }
        // Fallback to absl::uniform_int_distribution.
        uniform_int_distribution::<isize, usize>::call::<FuzzingMockStream>(
            &mut uniform_int_distribution::<isize, usize>::new(min, max),
            &raw mut (*this).urbg,
        )
    }

    #[inline]
    pub unsafe fn call_with_interval_closed_open_tag(
        this: *mut Self,
        p1: IntervalClosedOpenTag,
        min: isize,
        max: isize,
    ) -> isize {
        Self::call_with_interval_closed_closed_tag(this, INTERVAL_CLOSED_CLOSED, min, max.wrapping_sub(1))
    }

    #[inline]
    pub unsafe fn call_with_interval_open_open_tag(
        this: *mut Self,
        p1: IntervalOpenOpenTag,
        min: isize,
        max: isize,
    ) -> isize {
        Self::call_with_interval_closed_open_tag(this, INTERVAL_CLOSED_OPEN, min.wrapping_add(1), max)
    }

    #[inline]
    pub unsafe fn call_with_interval_open_closed_tag(
        this: *mut Self,
        p1: IntervalOpenClosedTag,
        min: isize,
        max: isize,
    ) -> isize {
        Self::call_with_interval_closed_closed_tag(this, INTERVAL_CLOSED_CLOSED, min.wrapping_add(1), max)
    }
}

impl ImplUniform<i16> {
    #[inline]
    pub unsafe fn call_with_interval_closed_closed_tag(
        this: *mut Self,
        p1: IntervalClosedClosedTag,
        min: i16,
        max: i16,
    ) -> i16 {
        // Only int-typed calls should reach here.
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            FuzzingMockStreamInstruction::Min => return min,
            FuzzingMockStreamInstruction::Max => return max,
            FuzzingMockStreamInstruction::Mean => return min.wrapping_add(((max as i32 - min as i32) / 2) as i16),
            FuzzingMockStreamInstruction::AlternateVariate => {
                // This is non-uniform, but it consumes fewer bytes from data stream.
                return min.wrapping_add(FuzzingMockStream::get_int_value_in_range_i16(
                    &raw mut (*this).urbg,
                    (max as usize).wrapping_sub(min as usize),
                ));
            }
            _ => {}
        }
        // Fallback to absl::uniform_int_distribution.
        uniform_int_distribution::<i16, u16>::call::<FuzzingMockStream>(
            &mut uniform_int_distribution::<i16, u16>::new(min, max),
            &raw mut (*this).urbg,
        )
    }

    #[inline]
    pub unsafe fn call_with_interval_closed_open_tag(
        this: *mut Self,
        p1: IntervalClosedOpenTag,
        min: i16,
        max: i16,
    ) -> i16 {
        Self::call_with_interval_closed_closed_tag(this, INTERVAL_CLOSED_CLOSED, min, max.wrapping_sub(1))
    }

    #[inline]
    pub unsafe fn call_with_interval_open_open_tag(
        this: *mut Self,
        p1: IntervalOpenOpenTag,
        min: i16,
        max: i16,
    ) -> i16 {
        Self::call_with_interval_closed_open_tag(this, INTERVAL_CLOSED_OPEN, min.wrapping_add(1), max)
    }

    #[inline]
    pub unsafe fn call_with_interval_open_closed_tag(
        this: *mut Self,
        p1: IntervalOpenClosedTag,
        min: i16,
        max: i16,
    ) -> i16 {
        Self::call_with_interval_closed_closed_tag(this, INTERVAL_CLOSED_CLOSED, min.wrapping_add(1), max)
    }
}

impl ImplUniform<u8> {
    #[inline]
    pub unsafe fn call_with_interval_closed_closed_tag(
        this: *mut Self,
        p1: IntervalClosedClosedTag,
        min: u8,
        max: u8,
    ) -> u8 {
        // Only int-typed calls should reach here.
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            FuzzingMockStreamInstruction::Min => return min,
            FuzzingMockStreamInstruction::Max => return max,
            FuzzingMockStreamInstruction::Mean => return min.wrapping_add(((max as i32 - min as i32) / 2) as u8),
            FuzzingMockStreamInstruction::AlternateVariate => {
                // This is non-uniform, but it consumes fewer bytes from data stream.
                return min.wrapping_add(FuzzingMockStream::get_int_value_in_range_u8(
                    &raw mut (*this).urbg,
                    (max as usize).wrapping_sub(min as usize),
                ));
            }
            _ => {}
        }
        // Fallback to absl::uniform_int_distribution.
        <uniform_int_distribution<u8>>::call::<FuzzingMockStream>(
            &mut <uniform_int_distribution<u8>>::new(min, max),
            &raw mut (*this).urbg,
        )
    }

    #[inline]
    pub unsafe fn call_with_interval_closed_open_tag(
        this: *mut Self,
        p1: IntervalClosedOpenTag,
        min: u8,
        max: u8,
    ) -> u8 {
        Self::call_with_interval_closed_closed_tag(this, INTERVAL_CLOSED_CLOSED, min, max.wrapping_sub(1))
    }

    #[inline]
    pub unsafe fn call_with_interval_open_open_tag(this: *mut Self, p1: IntervalOpenOpenTag, min: u8, max: u8) -> u8 {
        Self::call_with_interval_closed_open_tag(this, INTERVAL_CLOSED_OPEN, min.wrapping_add(1), max)
    }

    #[inline]
    pub unsafe fn call_with_interval_open_closed_tag(
        this: *mut Self,
        p1: IntervalOpenClosedTag,
        min: u8,
        max: u8,
    ) -> u8 {
        Self::call_with_interval_closed_closed_tag(this, INTERVAL_CLOSED_CLOSED, min.wrapping_add(1), max)
    }

    #[inline]
    pub unsafe fn call(this: *mut Self) -> u8 {
        Self::call_with_interval_closed_closed_tag(this, INTERVAL_CLOSED_CLOSED, 0, u8::MAX)
    }
}

impl ImplUniform<u32> {
    #[inline]
    pub unsafe fn call_with_interval_closed_closed_tag(
        this: *mut Self,
        p1: IntervalClosedClosedTag,
        min: u32,
        max: u32,
    ) -> u32 {
        // Only int-typed calls should reach here.
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            FuzzingMockStreamInstruction::Min => return min,
            FuzzingMockStreamInstruction::Max => return max,
            FuzzingMockStreamInstruction::Mean => return min.wrapping_add(max.wrapping_sub(min) / 2),
            FuzzingMockStreamInstruction::AlternateVariate => {
                // This is non-uniform, but it consumes fewer bytes from data stream.
                return min.wrapping_add(FuzzingMockStream::get_int_value_in_range_u32(
                    &raw mut (*this).urbg,
                    (max as usize).wrapping_sub(min as usize),
                ));
            }
            _ => {}
        }
        // Fallback to absl::uniform_int_distribution.
        <uniform_int_distribution<u32>>::call::<FuzzingMockStream>(
            &mut <uniform_int_distribution<u32>>::new(min, max),
            &raw mut (*this).urbg,
        )
    }

    #[inline]
    pub unsafe fn call_with_interval_closed_open_tag(
        this: *mut Self,
        p1: IntervalClosedOpenTag,
        min: u32,
        max: u32,
    ) -> u32 {
        Self::call_with_interval_closed_closed_tag(this, INTERVAL_CLOSED_CLOSED, min, max.wrapping_sub(1))
    }

    #[inline]
    pub unsafe fn call_with_interval_open_open_tag(
        this: *mut Self,
        p1: IntervalOpenOpenTag,
        min: u32,
        max: u32,
    ) -> u32 {
        Self::call_with_interval_closed_open_tag(this, INTERVAL_CLOSED_OPEN, min.wrapping_add(1), max)
    }

    #[inline]
    pub unsafe fn call_with_interval_open_closed_tag(
        this: *mut Self,
        p1: IntervalOpenClosedTag,
        min: u32,
        max: u32,
    ) -> u32 {
        Self::call_with_interval_closed_closed_tag(this, INTERVAL_CLOSED_CLOSED, min.wrapping_add(1), max)
    }

    #[inline]
    pub unsafe fn call(this: *mut Self) -> u32 {
        Self::call_with_interval_closed_closed_tag(this, INTERVAL_CLOSED_CLOSED, 0, u32::MAX)
    }
}

impl ImplUniform<u64> {
    #[inline]
    pub unsafe fn call_with_interval_closed_closed_tag(
        this: *mut Self,
        p1: IntervalClosedClosedTag,
        min: u64,
        max: u64,
    ) -> u64 {
        // Only int-typed calls should reach here.
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            FuzzingMockStreamInstruction::Min => return min,
            FuzzingMockStreamInstruction::Max => return max,
            FuzzingMockStreamInstruction::Mean => return min.wrapping_add(max.wrapping_sub(min) / 2),
            FuzzingMockStreamInstruction::AlternateVariate => {
                // This is non-uniform, but it consumes fewer bytes from data stream.
                return min.wrapping_add(FuzzingMockStream::get_int_value_in_range_u64(
                    &raw mut (*this).urbg,
                    (max as usize).wrapping_sub(min as usize),
                ));
            }
            _ => {}
        }
        // Fallback to absl::uniform_int_distribution.
        uniform_int_distribution::<u64, usize>::call::<FuzzingMockStream>(
            &mut uniform_int_distribution::<u64, usize>::new(min, max),
            &raw mut (*this).urbg,
        )
    }

    #[inline]
    pub unsafe fn call_with_interval_closed_open_tag(
        this: *mut Self,
        p1: IntervalClosedOpenTag,
        min: u64,
        max: u64,
    ) -> u64 {
        Self::call_with_interval_closed_closed_tag(this, INTERVAL_CLOSED_CLOSED, min, max.wrapping_sub(1))
    }

    #[inline]
    pub unsafe fn call_with_interval_open_open_tag(
        this: *mut Self,
        p1: IntervalOpenOpenTag,
        min: u64,
        max: u64,
    ) -> u64 {
        Self::call_with_interval_closed_open_tag(this, INTERVAL_CLOSED_OPEN, min.wrapping_add(1), max)
    }

    #[inline]
    pub unsafe fn call_with_interval_open_closed_tag(
        this: *mut Self,
        p1: IntervalOpenClosedTag,
        min: u64,
        max: u64,
    ) -> u64 {
        Self::call_with_interval_closed_closed_tag(this, INTERVAL_CLOSED_CLOSED, min.wrapping_add(1), max)
    }

    #[inline]
    pub unsafe fn call(this: *mut Self) -> u64 {
        Self::call_with_interval_closed_closed_tag(this, INTERVAL_CLOSED_CLOSED, 0, u64::MAX)
    }
}

impl ImplUniform<usize> {
    #[inline]
    pub unsafe fn call_with_interval_closed_closed_tag(
        this: *mut Self,
        p1: IntervalClosedClosedTag,
        min: usize,
        max: usize,
    ) -> usize {
        // Only int-typed calls should reach here.
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            FuzzingMockStreamInstruction::Min => return min,
            FuzzingMockStreamInstruction::Max => return max,
            FuzzingMockStreamInstruction::Mean => return min.wrapping_add(max.wrapping_sub(min) / 2),
            FuzzingMockStreamInstruction::AlternateVariate => {
                // This is non-uniform, but it consumes fewer bytes from data stream.
                return min.wrapping_add(FuzzingMockStream::get_int_value_in_range_usize(
                    &raw mut (*this).urbg,
                    max.wrapping_sub(min),
                ));
            }
            _ => {}
        }
        // Fallback to absl::uniform_int_distribution.
        <uniform_int_distribution<usize>>::call::<FuzzingMockStream>(
            &mut <uniform_int_distribution<usize>>::new(min, max),
            &raw mut (*this).urbg,
        )
    }

    #[inline]
    pub unsafe fn call_with_interval_closed_open_tag(
        this: *mut Self,
        p1: IntervalClosedOpenTag,
        min: usize,
        max: usize,
    ) -> usize {
        Self::call_with_interval_closed_closed_tag(this, INTERVAL_CLOSED_CLOSED, min, max.wrapping_sub(1))
    }

    #[inline]
    pub unsafe fn call_with_interval_open_open_tag(
        this: *mut Self,
        p1: IntervalOpenOpenTag,
        min: usize,
        max: usize,
    ) -> usize {
        Self::call_with_interval_closed_open_tag(this, INTERVAL_CLOSED_OPEN, min.wrapping_add(1), max)
    }

    #[inline]
    pub unsafe fn call_with_interval_open_closed_tag(
        this: *mut Self,
        p1: IntervalOpenClosedTag,
        min: usize,
        max: usize,
    ) -> usize {
        Self::call_with_interval_closed_closed_tag(this, INTERVAL_CLOSED_CLOSED, min.wrapping_add(1), max)
    }

    #[inline]
    pub unsafe fn call(this: *mut Self) -> usize {
        Self::call_with_interval_closed_closed_tag(this, INTERVAL_CLOSED_CLOSED, 0, usize::MAX)
    }
}

impl ImplUniform<u16> {
    #[inline]
    pub unsafe fn call_with_interval_closed_closed_tag(
        this: *mut Self,
        p1: IntervalClosedClosedTag,
        min: u16,
        max: u16,
    ) -> u16 {
        // Only int-typed calls should reach here.
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            FuzzingMockStreamInstruction::Min => return min,
            FuzzingMockStreamInstruction::Max => return max,
            FuzzingMockStreamInstruction::Mean => return min.wrapping_add(((max as i32 - min as i32) / 2) as u16),
            FuzzingMockStreamInstruction::AlternateVariate => {
                // This is non-uniform, but it consumes fewer bytes from data stream.
                return min.wrapping_add(FuzzingMockStream::get_int_value_in_range_u16(
                    &raw mut (*this).urbg,
                    (max as usize).wrapping_sub(min as usize),
                ));
            }
            _ => {}
        }
        // Fallback to absl::uniform_int_distribution.
        <uniform_int_distribution<u16>>::call::<FuzzingMockStream>(
            &mut <uniform_int_distribution<u16>>::new(min, max),
            &raw mut (*this).urbg,
        )
    }

    #[inline]
    pub unsafe fn call_with_interval_closed_open_tag(
        this: *mut Self,
        p1: IntervalClosedOpenTag,
        min: u16,
        max: u16,
    ) -> u16 {
        Self::call_with_interval_closed_closed_tag(this, INTERVAL_CLOSED_CLOSED, min, max.wrapping_sub(1))
    }

    #[inline]
    pub unsafe fn call_with_interval_open_open_tag(
        this: *mut Self,
        p1: IntervalOpenOpenTag,
        min: u16,
        max: u16,
    ) -> u16 {
        Self::call_with_interval_closed_open_tag(this, INTERVAL_CLOSED_OPEN, min.wrapping_add(1), max)
    }

    #[inline]
    pub unsafe fn call_with_interval_open_closed_tag(
        this: *mut Self,
        p1: IntervalOpenClosedTag,
        min: u16,
        max: u16,
    ) -> u16 {
        Self::call_with_interval_closed_closed_tag(this, INTERVAL_CLOSED_CLOSED, min.wrapping_add(1), max)
    }

    #[inline]
    pub unsafe fn call(this: *mut Self) -> u16 {
        Self::call_with_interval_closed_closed_tag(this, INTERVAL_CLOSED_CLOSED, 0, u16::MAX)
    }
}

impl<R: Copy> ImplUniform<R> {
    #[inline]
    pub unsafe fn call_with_min(this: *mut Self, min: R, max: R) -> R
    where
        Self: Call<IntervalClosedOpenTag, R, R>,
    {
        <Self as Call<IntervalClosedOpenTag, R, R>>::call(this, INTERVAL_CLOSED_OPEN, min, max)
    }
}

impl Call<IntervalClosedClosedTag, i8, i8> for ImplUniform<i8> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, p1: IntervalClosedClosedTag, min: i8, max: i8) -> i8 {
        ImplUniform::<i8>::call_with_interval_closed_closed_tag(this, p1, min, max)
    }
}

impl Call<IntervalClosedClosedTag, f64, f64> for ImplUniform<f64> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, p1: IntervalClosedClosedTag, min: f64, max: f64) -> f64 {
        ImplUniform::<f64>::call_with_interval_closed_closed_tag(this, p1, min, max)
    }
}

impl Call<IntervalClosedClosedTag, f32, f32> for ImplUniform<f32> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, p1: IntervalClosedClosedTag, min: f32, max: f32) -> f32 {
        ImplUniform::<f32>::call_with_interval_closed_closed_tag(this, p1, min, max)
    }
}

impl Call<IntervalClosedClosedTag, i32, i32> for ImplUniform<i32> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, p1: IntervalClosedClosedTag, min: i32, max: i32) -> i32 {
        ImplUniform::<i32>::call_with_interval_closed_closed_tag(this, p1, min, max)
    }
}

impl Call<IntervalClosedClosedTag, i64, i64> for ImplUniform<i64> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, p1: IntervalClosedClosedTag, min: i64, max: i64) -> i64 {
        ImplUniform::<i64>::call_with_interval_closed_closed_tag(this, p1, min, max)
    }
}

impl Call<IntervalClosedClosedTag, isize, isize> for ImplUniform<isize> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, p1: IntervalClosedClosedTag, min: isize, max: isize) -> isize {
        ImplUniform::<isize>::call_with_interval_closed_closed_tag(this, p1, min, max)
    }
}

impl Call<IntervalClosedClosedTag, i16, i16> for ImplUniform<i16> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, p1: IntervalClosedClosedTag, min: i16, max: i16) -> i16 {
        ImplUniform::<i16>::call_with_interval_closed_closed_tag(this, p1, min, max)
    }
}

impl Call<IntervalClosedClosedTag, u8, u8> for ImplUniform<u8> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, p1: IntervalClosedClosedTag, min: u8, max: u8) -> u8 {
        ImplUniform::<u8>::call_with_interval_closed_closed_tag(this, p1, min, max)
    }
}

impl Call<IntervalClosedClosedTag, u32, u32> for ImplUniform<u32> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, p1: IntervalClosedClosedTag, min: u32, max: u32) -> u32 {
        ImplUniform::<u32>::call_with_interval_closed_closed_tag(this, p1, min, max)
    }
}

impl Call<IntervalClosedClosedTag, u64, u64> for ImplUniform<u64> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, p1: IntervalClosedClosedTag, min: u64, max: u64) -> u64 {
        ImplUniform::<u64>::call_with_interval_closed_closed_tag(this, p1, min, max)
    }
}

impl Call<IntervalClosedClosedTag, usize, usize> for ImplUniform<usize> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, p1: IntervalClosedClosedTag, min: usize, max: usize) -> usize {
        ImplUniform::<usize>::call_with_interval_closed_closed_tag(this, p1, min, max)
    }
}

impl Call<IntervalClosedClosedTag, u16, u16> for ImplUniform<u16> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, p1: IntervalClosedClosedTag, min: u16, max: u16) -> u16 {
        ImplUniform::<u16>::call_with_interval_closed_closed_tag(this, p1, min, max)
    }
}

impl Call<IntervalClosedOpenTag, i8, i8> for ImplUniform<i8> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, p1: IntervalClosedOpenTag, min: i8, max: i8) -> i8 {
        ImplUniform::<i8>::call_with_interval_closed_open_tag(this, p1, min, max)
    }
}

impl Call<IntervalClosedOpenTag, f64, f64> for ImplUniform<f64> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, p1: IntervalClosedOpenTag, min: f64, max: f64) -> f64 {
        ImplUniform::<f64>::call_with_interval_closed_open_tag(this, p1, min, max)
    }
}

impl Call<IntervalClosedOpenTag, f32, f32> for ImplUniform<f32> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, p1: IntervalClosedOpenTag, min: f32, max: f32) -> f32 {
        ImplUniform::<f32>::call_with_interval_closed_open_tag(this, p1, min, max)
    }
}

impl Call<IntervalClosedOpenTag, i32, i32> for ImplUniform<i32> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, p1: IntervalClosedOpenTag, min: i32, max: i32) -> i32 {
        ImplUniform::<i32>::call_with_interval_closed_open_tag(this, p1, min, max)
    }
}

impl Call<IntervalClosedOpenTag, i64, i64> for ImplUniform<i64> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, p1: IntervalClosedOpenTag, min: i64, max: i64) -> i64 {
        ImplUniform::<i64>::call_with_interval_closed_open_tag(this, p1, min, max)
    }
}

impl Call<IntervalClosedOpenTag, isize, isize> for ImplUniform<isize> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, p1: IntervalClosedOpenTag, min: isize, max: isize) -> isize {
        ImplUniform::<isize>::call_with_interval_closed_open_tag(this, p1, min, max)
    }
}

impl Call<IntervalClosedOpenTag, i16, i16> for ImplUniform<i16> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, p1: IntervalClosedOpenTag, min: i16, max: i16) -> i16 {
        ImplUniform::<i16>::call_with_interval_closed_open_tag(this, p1, min, max)
    }
}

impl Call<IntervalClosedOpenTag, u8, u8> for ImplUniform<u8> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, p1: IntervalClosedOpenTag, min: u8, max: u8) -> u8 {
        ImplUniform::<u8>::call_with_interval_closed_open_tag(this, p1, min, max)
    }
}

impl Call<IntervalClosedOpenTag, u32, u32> for ImplUniform<u32> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, p1: IntervalClosedOpenTag, min: u32, max: u32) -> u32 {
        ImplUniform::<u32>::call_with_interval_closed_open_tag(this, p1, min, max)
    }
}

impl Call<IntervalClosedOpenTag, u64, u64> for ImplUniform<u64> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, p1: IntervalClosedOpenTag, min: u64, max: u64) -> u64 {
        ImplUniform::<u64>::call_with_interval_closed_open_tag(this, p1, min, max)
    }
}

impl Call<IntervalClosedOpenTag, usize, usize> for ImplUniform<usize> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, p1: IntervalClosedOpenTag, min: usize, max: usize) -> usize {
        ImplUniform::<usize>::call_with_interval_closed_open_tag(this, p1, min, max)
    }
}

impl Call<IntervalClosedOpenTag, u16, u16> for ImplUniform<u16> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, p1: IntervalClosedOpenTag, min: u16, max: u16) -> u16 {
        ImplUniform::<u16>::call_with_interval_closed_open_tag(this, p1, min, max)
    }
}

impl Call<IntervalOpenOpenTag, i8, i8> for ImplUniform<i8> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, p1: IntervalOpenOpenTag, min: i8, max: i8) -> i8 {
        ImplUniform::<i8>::call_with_interval_open_open_tag(this, p1, min, max)
    }
}

impl Call<IntervalOpenOpenTag, f64, f64> for ImplUniform<f64> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, p1: IntervalOpenOpenTag, min: f64, max: f64) -> f64 {
        ImplUniform::<f64>::call_with_interval_open_open_tag(this, p1, min, max)
    }
}

impl Call<IntervalOpenOpenTag, f32, f32> for ImplUniform<f32> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, p1: IntervalOpenOpenTag, min: f32, max: f32) -> f32 {
        ImplUniform::<f32>::call_with_interval_open_open_tag(this, p1, min, max)
    }
}

impl Call<IntervalOpenOpenTag, i32, i32> for ImplUniform<i32> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, p1: IntervalOpenOpenTag, min: i32, max: i32) -> i32 {
        ImplUniform::<i32>::call_with_interval_open_open_tag(this, p1, min, max)
    }
}

impl Call<IntervalOpenOpenTag, i64, i64> for ImplUniform<i64> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, p1: IntervalOpenOpenTag, min: i64, max: i64) -> i64 {
        ImplUniform::<i64>::call_with_interval_open_open_tag(this, p1, min, max)
    }
}

impl Call<IntervalOpenOpenTag, isize, isize> for ImplUniform<isize> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, p1: IntervalOpenOpenTag, min: isize, max: isize) -> isize {
        ImplUniform::<isize>::call_with_interval_open_open_tag(this, p1, min, max)
    }
}

impl Call<IntervalOpenOpenTag, i16, i16> for ImplUniform<i16> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, p1: IntervalOpenOpenTag, min: i16, max: i16) -> i16 {
        ImplUniform::<i16>::call_with_interval_open_open_tag(this, p1, min, max)
    }
}

impl Call<IntervalOpenOpenTag, u8, u8> for ImplUniform<u8> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, p1: IntervalOpenOpenTag, min: u8, max: u8) -> u8 {
        ImplUniform::<u8>::call_with_interval_open_open_tag(this, p1, min, max)
    }
}

impl Call<IntervalOpenOpenTag, u32, u32> for ImplUniform<u32> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, p1: IntervalOpenOpenTag, min: u32, max: u32) -> u32 {
        ImplUniform::<u32>::call_with_interval_open_open_tag(this, p1, min, max)
    }
}

impl Call<IntervalOpenOpenTag, u64, u64> for ImplUniform<u64> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, p1: IntervalOpenOpenTag, min: u64, max: u64) -> u64 {
        ImplUniform::<u64>::call_with_interval_open_open_tag(this, p1, min, max)
    }
}

impl Call<IntervalOpenOpenTag, usize, usize> for ImplUniform<usize> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, p1: IntervalOpenOpenTag, min: usize, max: usize) -> usize {
        ImplUniform::<usize>::call_with_interval_open_open_tag(this, p1, min, max)
    }
}

impl Call<IntervalOpenOpenTag, u16, u16> for ImplUniform<u16> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, p1: IntervalOpenOpenTag, min: u16, max: u16) -> u16 {
        ImplUniform::<u16>::call_with_interval_open_open_tag(this, p1, min, max)
    }
}

impl Call<IntervalOpenClosedTag, i8, i8> for ImplUniform<i8> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, p1: IntervalOpenClosedTag, min: i8, max: i8) -> i8 {
        ImplUniform::<i8>::call_with_interval_open_closed_tag(this, p1, min, max)
    }
}

impl Call<IntervalOpenClosedTag, f64, f64> for ImplUniform<f64> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, p1: IntervalOpenClosedTag, min: f64, max: f64) -> f64 {
        ImplUniform::<f64>::call_with_interval_open_closed_tag(this, p1, min, max)
    }
}

impl Call<IntervalOpenClosedTag, f32, f32> for ImplUniform<f32> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, p1: IntervalOpenClosedTag, min: f32, max: f32) -> f32 {
        ImplUniform::<f32>::call_with_interval_open_closed_tag(this, p1, min, max)
    }
}

impl Call<IntervalOpenClosedTag, i32, i32> for ImplUniform<i32> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, p1: IntervalOpenClosedTag, min: i32, max: i32) -> i32 {
        ImplUniform::<i32>::call_with_interval_open_closed_tag(this, p1, min, max)
    }
}

impl Call<IntervalOpenClosedTag, i64, i64> for ImplUniform<i64> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, p1: IntervalOpenClosedTag, min: i64, max: i64) -> i64 {
        ImplUniform::<i64>::call_with_interval_open_closed_tag(this, p1, min, max)
    }
}

impl Call<IntervalOpenClosedTag, isize, isize> for ImplUniform<isize> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, p1: IntervalOpenClosedTag, min: isize, max: isize) -> isize {
        ImplUniform::<isize>::call_with_interval_open_closed_tag(this, p1, min, max)
    }
}

impl Call<IntervalOpenClosedTag, i16, i16> for ImplUniform<i16> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, p1: IntervalOpenClosedTag, min: i16, max: i16) -> i16 {
        ImplUniform::<i16>::call_with_interval_open_closed_tag(this, p1, min, max)
    }
}

impl Call<IntervalOpenClosedTag, u8, u8> for ImplUniform<u8> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, p1: IntervalOpenClosedTag, min: u8, max: u8) -> u8 {
        ImplUniform::<u8>::call_with_interval_open_closed_tag(this, p1, min, max)
    }
}

impl Call<IntervalOpenClosedTag, u32, u32> for ImplUniform<u32> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, p1: IntervalOpenClosedTag, min: u32, max: u32) -> u32 {
        ImplUniform::<u32>::call_with_interval_open_closed_tag(this, p1, min, max)
    }
}

impl Call<IntervalOpenClosedTag, u64, u64> for ImplUniform<u64> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, p1: IntervalOpenClosedTag, min: u64, max: u64) -> u64 {
        ImplUniform::<u64>::call_with_interval_open_closed_tag(this, p1, min, max)
    }
}

impl Call<IntervalOpenClosedTag, usize, usize> for ImplUniform<usize> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, p1: IntervalOpenClosedTag, min: usize, max: usize) -> usize {
        ImplUniform::<usize>::call_with_interval_open_closed_tag(this, p1, min, max)
    }
}

impl Call<IntervalOpenClosedTag, u16, u16> for ImplUniform<u16> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, p1: IntervalOpenClosedTag, min: u16, max: u16) -> u16 {
        ImplUniform::<u16>::call_with_interval_open_closed_tag(this, p1, min, max)
    }
}

impl<R: Copy> Call_3<*mut ImplUniform<R>, R, R> for ImplUniform<R>
where
    Self: Call<IntervalClosedOpenTag, R, R>,
{
    #[inline(always)]
    unsafe fn call(this: *mut Self, min: R, max: R) -> R { ImplUniform::<R>::call_with_min(this, min, max) }
}

impl api::Call<*mut ImplUniform<u8>, u8> for ImplUniform<u8> {
    #[inline(always)]
    unsafe fn call(this: *mut Self) -> u8 { ImplUniform::<u8>::call(this) }
}

impl api::Call<*mut ImplUniform<u32>, u32> for ImplUniform<u32> {
    #[inline(always)]
    unsafe fn call(this: *mut Self) -> u32 { ImplUniform::<u32>::call(this) }
}

impl api::Call<*mut ImplUniform<u64>, u64> for ImplUniform<u64> {
    #[inline(always)]
    unsafe fn call(this: *mut Self) -> u64 { ImplUniform::<u64>::call(this) }
}

impl api::Call<*mut ImplUniform<usize>, usize> for ImplUniform<usize> {
    #[inline(always)]
    unsafe fn call(this: *mut Self) -> usize { ImplUniform::<usize>::call(this) }
}

impl api::Call<*mut ImplUniform<u16>, u16> for ImplUniform<u16> {
    #[inline(always)]
    unsafe fn call(this: *mut Self) -> u16 { ImplUniform::<u16>::call(this) }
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
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplBernoulli { urbg: stream };
    *(result as *mut bool) = apply_ref::<ImplBernoulli, f64, bool>(&raw mut fn_, args_tuple as *mut tuple<f64>);
}

pub unsafe fn invoke_fuzz_function_f64_impl_beta(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplBeta::<f64> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut f64) = apply_ref_2::<ImplBeta<f64>, f64>(&raw mut fn_, args_tuple as *mut tuple_2<f64, f64>);
}

pub unsafe fn invoke_fuzz_function_f32_impl_beta(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplBeta::<f32> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut f32) = apply_ref_2::<ImplBeta<f32>, f32>(&raw mut fn_, args_tuple as *mut tuple_2<f32, f32>);
}

pub unsafe fn invoke_fuzz_function_f64_impl_exponential(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplExponential::<f64> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut f64) = apply_ref::<ImplExponential<f64>, f64, f64>(&raw mut fn_, args_tuple as *mut tuple<f64>);
}

pub unsafe fn invoke_fuzz_function_f32_impl_exponential(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplExponential::<f32> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut f32) = apply_ref::<ImplExponential<f32>, f32, f32>(&raw mut fn_, args_tuple as *mut tuple<f32>);
}

pub unsafe fn invoke_fuzz_function_f64_impl_gaussian(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplGaussian::<f64> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut f64) = apply_ref_2::<ImplGaussian<f64>, f64>(&raw mut fn_, args_tuple as *mut tuple_2<f64, f64>);
}

pub unsafe fn invoke_fuzz_function_f32_impl_gaussian(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplGaussian::<f32> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut f32) = apply_ref_2::<ImplGaussian<f32>, f32>(&raw mut fn_, args_tuple as *mut tuple_2<f32, f32>);
}

pub unsafe fn invoke_fuzz_function_i8_impl_log_uniform(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplLogUniform::<i8> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut i8) = apply::<ImplLogUniform<i8>, TupleI8, i8, i8, i8>(&raw mut fn_, args_tuple as *mut TupleI8);
}

pub unsafe fn invoke_fuzz_function_i32_impl_log_uniform(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplLogUniform::<i32> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut i32) = apply::<ImplLogUniform<i32>, TupleI32I32I32_5, i32, i32, i32>(
        &raw mut fn_,
        args_tuple as *mut TupleI32I32I32_5,
    );
}

pub unsafe fn invoke_fuzz_function_i64_impl_log_uniform(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplLogUniform::<i64> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut i64) =
        apply::<ImplLogUniform<i64>, TupleI64, i64, i64, i64>(&raw mut fn_, args_tuple as *mut TupleI64);
}

pub unsafe fn invoke_fuzz_function_isize_impl_log_uniform(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplLogUniform::<isize> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut isize) = apply::<ImplLogUniform<isize>, TupleIsizeIsize, isize, isize, isize>(
        &raw mut fn_,
        args_tuple as *mut TupleIsizeIsize,
    );
}

pub unsafe fn invoke_fuzz_function_i16_impl_log_uniform(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplLogUniform::<i16> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut i16) =
        apply::<ImplLogUniform<i16>, TupleI16, i16, i16, i16>(&raw mut fn_, args_tuple as *mut TupleI16);
}

pub unsafe fn invoke_fuzz_function_i8_impl_log_uniform_2(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplLogUniform::<i8> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut i8) = apply::<ImplLogUniform<i8>, TupleI8, i8, i8, i8>(&raw mut fn_, args_tuple as *mut TupleI8);
}

pub unsafe fn invoke_fuzz_function_u8_impl_log_uniform(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplLogUniform::<u8> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut u8) =
        apply::<ImplLogUniform<u8>, TupleU8U8U8, u8, u8, u8>(&raw mut fn_, args_tuple as *mut TupleU8U8U8);
}

pub unsafe fn invoke_fuzz_function_u32_impl_log_uniform(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplLogUniform::<u32> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut u32) =
        apply::<ImplLogUniform<u32>, TupleU32U32U32, u32, u32, u32>(&raw mut fn_, args_tuple as *mut TupleU32U32U32);
}

pub unsafe fn invoke_fuzz_function_u64_impl_log_uniform(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplLogUniform::<u64> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut u64) =
        apply::<ImplLogUniform<u64>, TupleU64, u64, u64, u64>(&raw mut fn_, args_tuple as *mut TupleU64);
}

pub unsafe fn invoke_fuzz_function_usize_impl_log_uniform(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplLogUniform::<usize> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut usize) = apply::<ImplLogUniform<usize>, TupleUsizeUsize, usize, usize, usize>(
        &raw mut fn_,
        args_tuple as *mut TupleUsizeUsize,
    );
}

pub unsafe fn invoke_fuzz_function_u16_impl_log_uniform(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplLogUniform::<u16> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut u16) =
        apply::<ImplLogUniform<u16>, TupleU16U16, u16, u16, u16>(&raw mut fn_, args_tuple as *mut TupleU16U16);
}

pub unsafe fn invoke_fuzz_function_i8_impl_poisson(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplPoisson::<i8> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut i8) = apply_ref::<ImplPoisson<i8>, f64, i8>(&raw mut fn_, args_tuple as *mut tuple<f64>);
}

pub unsafe fn invoke_fuzz_function_i32_impl_poisson(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplPoisson::<i32> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut i32) = apply_ref::<ImplPoisson<i32>, f64, i32>(&raw mut fn_, args_tuple as *mut tuple<f64>);
}

pub unsafe fn invoke_fuzz_function_i64_impl_poisson(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplPoisson::<i64> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut i64) = apply_ref::<ImplPoisson<i64>, f64, i64>(&raw mut fn_, args_tuple as *mut tuple<f64>);
}

pub unsafe fn invoke_fuzz_function_isize_impl_poisson(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplPoisson::<isize> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut isize) = apply_ref::<ImplPoisson<isize>, f64, isize>(&raw mut fn_, args_tuple as *mut tuple<f64>);
}

pub unsafe fn invoke_fuzz_function_i16_impl_poisson(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplPoisson::<i16> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut i16) = apply_ref::<ImplPoisson<i16>, f64, i16>(&raw mut fn_, args_tuple as *mut tuple<f64>);
}

pub unsafe fn invoke_fuzz_function_i8_impl_poisson_2(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplPoisson::<i8> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut i8) = apply_ref::<ImplPoisson<i8>, f64, i8>(&raw mut fn_, args_tuple as *mut tuple<f64>);
}

pub unsafe fn invoke_fuzz_function_u8_impl_poisson(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplPoisson::<u8> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut u8) = apply_ref::<ImplPoisson<u8>, f64, u8>(&raw mut fn_, args_tuple as *mut tuple<f64>);
}

pub unsafe fn invoke_fuzz_function_u32_impl_poisson(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplPoisson::<u32> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut u32) = apply_ref::<ImplPoisson<u32>, f64, u32>(&raw mut fn_, args_tuple as *mut tuple<f64>);
}

pub unsafe fn invoke_fuzz_function_u64_impl_poisson(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplPoisson::<u64> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut u64) = apply_ref::<ImplPoisson<u64>, f64, u64>(&raw mut fn_, args_tuple as *mut tuple<f64>);
}

pub unsafe fn invoke_fuzz_function_usize_impl_poisson(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplPoisson::<usize> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut usize) = apply_ref::<ImplPoisson<usize>, f64, usize>(&raw mut fn_, args_tuple as *mut tuple<f64>);
}

pub unsafe fn invoke_fuzz_function_u16_impl_poisson(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplPoisson::<u16> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut u16) = apply_ref::<ImplPoisson<u16>, f64, u16>(&raw mut fn_, args_tuple as *mut tuple<f64>);
}

pub unsafe fn invoke_fuzz_function_i8_impl_uniform_interval_closed_closed_tag(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<i8> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut i8) =
        apply::<ImplUniform<i8>, tuple_12<IntervalClosedClosedTag, i8>, i8, IntervalClosedClosedTag, i8>(
            &raw mut fn_,
            args_tuple as *mut tuple_12<IntervalClosedClosedTag, i8>,
        );
}

pub unsafe fn invoke_fuzz_function_i8_impl_uniform_interval_closed_open_tag(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<i8> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut i8) = apply::<ImplUniform<i8>, tuple_12<IntervalClosedOpenTag, i8>, i8, IntervalClosedOpenTag, i8>(
        &raw mut fn_,
        args_tuple as *mut tuple_12<IntervalClosedOpenTag, i8>,
    );
}

pub unsafe fn invoke_fuzz_function_i8_impl_uniform_interval_open_closed_tag(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<i8> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut i8) = apply::<ImplUniform<i8>, tuple_12<IntervalOpenClosedTag, i8>, i8, IntervalOpenClosedTag, i8>(
        &raw mut fn_,
        args_tuple as *mut tuple_12<IntervalOpenClosedTag, i8>,
    );
}

pub unsafe fn invoke_fuzz_function_i8_impl_uniform_interval_open_open_tag(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<i8> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut i8) = apply::<ImplUniform<i8>, tuple_12<IntervalOpenOpenTag, i8>, i8, IntervalOpenOpenTag, i8>(
        &raw mut fn_,
        args_tuple as *mut tuple_12<IntervalOpenOpenTag, i8>,
    );
}

pub unsafe fn invoke_fuzz_function_i8_impl_uniform_i8(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<i8> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut i8) = apply_ref_2::<ImplUniform<i8>, i8>(&raw mut fn_, args_tuple as *mut tuple_2<i8, i8>);
}

pub unsafe fn invoke_fuzz_function_f64_impl_uniform_interval_closed_closed_tag(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<f64> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut f64) =
        apply::<ImplUniform<f64>, tuple_12<IntervalClosedClosedTag, f64>, f64, IntervalClosedClosedTag, f64>(
            &raw mut fn_,
            args_tuple as *mut tuple_12<IntervalClosedClosedTag, f64>,
        );
}

pub unsafe fn invoke_fuzz_function_f64_impl_uniform_interval_closed_open_tag(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<f64> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut f64) =
        apply::<ImplUniform<f64>, tuple_12<IntervalClosedOpenTag, f64>, f64, IntervalClosedOpenTag, f64>(
            &raw mut fn_,
            args_tuple as *mut tuple_12<IntervalClosedOpenTag, f64>,
        );
}

pub unsafe fn invoke_fuzz_function_f64_impl_uniform_interval_open_closed_tag(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<f64> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut f64) =
        apply::<ImplUniform<f64>, tuple_12<IntervalOpenClosedTag, f64>, f64, IntervalOpenClosedTag, f64>(
            &raw mut fn_,
            args_tuple as *mut tuple_12<IntervalOpenClosedTag, f64>,
        );
}

pub unsafe fn invoke_fuzz_function_f64_impl_uniform_interval_open_open_tag(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<f64> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut f64) = apply::<ImplUniform<f64>, tuple_12<IntervalOpenOpenTag, f64>, f64, IntervalOpenOpenTag, f64>(
        &raw mut fn_,
        args_tuple as *mut tuple_12<IntervalOpenOpenTag, f64>,
    );
}

pub unsafe fn invoke_fuzz_function_f64_impl_uniform_f64(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<f64> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut f64) = apply_ref_2::<ImplUniform<f64>, f64>(&raw mut fn_, args_tuple as *mut tuple_2<f64, f64>);
}

pub unsafe fn invoke_fuzz_function_f32_impl_uniform_interval_closed_closed_tag(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<f32> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut f32) =
        apply::<ImplUniform<f32>, tuple_12<IntervalClosedClosedTag, f32>, f32, IntervalClosedClosedTag, f32>(
            &raw mut fn_,
            args_tuple as *mut tuple_12<IntervalClosedClosedTag, f32>,
        );
}

pub unsafe fn invoke_fuzz_function_f32_impl_uniform_interval_closed_open_tag(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<f32> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut f32) =
        apply::<ImplUniform<f32>, tuple_12<IntervalClosedOpenTag, f32>, f32, IntervalClosedOpenTag, f32>(
            &raw mut fn_,
            args_tuple as *mut tuple_12<IntervalClosedOpenTag, f32>,
        );
}

pub unsafe fn invoke_fuzz_function_f32_impl_uniform_interval_open_closed_tag(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<f32> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut f32) =
        apply::<ImplUniform<f32>, tuple_12<IntervalOpenClosedTag, f32>, f32, IntervalOpenClosedTag, f32>(
            &raw mut fn_,
            args_tuple as *mut tuple_12<IntervalOpenClosedTag, f32>,
        );
}

pub unsafe fn invoke_fuzz_function_f32_impl_uniform_interval_open_open_tag(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<f32> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut f32) = apply::<ImplUniform<f32>, tuple_12<IntervalOpenOpenTag, f32>, f32, IntervalOpenOpenTag, f32>(
        &raw mut fn_,
        args_tuple as *mut tuple_12<IntervalOpenOpenTag, f32>,
    );
}

pub unsafe fn invoke_fuzz_function_f32_impl_uniform_f32(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<f32> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut f32) = apply_ref_2::<ImplUniform<f32>, f32>(&raw mut fn_, args_tuple as *mut tuple_2<f32, f32>);
}

pub unsafe fn invoke_fuzz_function_i32_impl_uniform_interval_closed_closed_tag(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<i32> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut i32) =
        apply::<ImplUniform<i32>, tuple_12<IntervalClosedClosedTag, i32>, i32, IntervalClosedClosedTag, i32>(
            &raw mut fn_,
            args_tuple as *mut tuple_12<IntervalClosedClosedTag, i32>,
        );
}

pub unsafe fn invoke_fuzz_function_i32_impl_uniform_interval_closed_open_tag(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<i32> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut i32) =
        apply::<ImplUniform<i32>, tuple_12<IntervalClosedOpenTag, i32>, i32, IntervalClosedOpenTag, i32>(
            &raw mut fn_,
            args_tuple as *mut tuple_12<IntervalClosedOpenTag, i32>,
        );
}

pub unsafe fn invoke_fuzz_function_i32_impl_uniform_interval_open_closed_tag(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<i32> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut i32) =
        apply::<ImplUniform<i32>, tuple_12<IntervalOpenClosedTag, i32>, i32, IntervalOpenClosedTag, i32>(
            &raw mut fn_,
            args_tuple as *mut tuple_12<IntervalOpenClosedTag, i32>,
        );
}

pub unsafe fn invoke_fuzz_function_i32_impl_uniform_interval_open_open_tag(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<i32> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut i32) = apply::<ImplUniform<i32>, tuple_12<IntervalOpenOpenTag, i32>, i32, IntervalOpenOpenTag, i32>(
        &raw mut fn_,
        args_tuple as *mut tuple_12<IntervalOpenOpenTag, i32>,
    );
}

pub unsafe fn invoke_fuzz_function_i32_impl_uniform_i32(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<i32> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut i32) = apply_ref_2::<ImplUniform<i32>, i32>(&raw mut fn_, args_tuple as *mut tuple_2<i32, i32>);
}

pub unsafe fn invoke_fuzz_function_i64_impl_uniform_interval_closed_closed_tag(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<i64> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut i64) =
        apply::<ImplUniform<i64>, tuple_12<IntervalClosedClosedTag, i64>, i64, IntervalClosedClosedTag, i64>(
            &raw mut fn_,
            args_tuple as *mut tuple_12<IntervalClosedClosedTag, i64>,
        );
}

pub unsafe fn invoke_fuzz_function_i64_impl_uniform_interval_closed_open_tag(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<i64> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut i64) =
        apply::<ImplUniform<i64>, tuple_12<IntervalClosedOpenTag, i64>, i64, IntervalClosedOpenTag, i64>(
            &raw mut fn_,
            args_tuple as *mut tuple_12<IntervalClosedOpenTag, i64>,
        );
}

pub unsafe fn invoke_fuzz_function_i64_impl_uniform_interval_open_closed_tag(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<i64> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut i64) =
        apply::<ImplUniform<i64>, tuple_12<IntervalOpenClosedTag, i64>, i64, IntervalOpenClosedTag, i64>(
            &raw mut fn_,
            args_tuple as *mut tuple_12<IntervalOpenClosedTag, i64>,
        );
}

pub unsafe fn invoke_fuzz_function_i64_impl_uniform_interval_open_open_tag(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<i64> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut i64) = apply::<ImplUniform<i64>, tuple_12<IntervalOpenOpenTag, i64>, i64, IntervalOpenOpenTag, i64>(
        &raw mut fn_,
        args_tuple as *mut tuple_12<IntervalOpenOpenTag, i64>,
    );
}

pub unsafe fn invoke_fuzz_function_i64_impl_uniform_i64(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<i64> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut i64) = apply_ref_2::<ImplUniform<i64>, i64>(&raw mut fn_, args_tuple as *mut tuple_2<i64, i64>);
}

pub unsafe fn invoke_fuzz_function_isize_impl_uniform_interval_closed_closed_tag(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<isize> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut isize) =
        apply::<ImplUniform<isize>, tuple_12<IntervalClosedClosedTag, isize>, isize, IntervalClosedClosedTag, isize>(
            &raw mut fn_,
            args_tuple as *mut tuple_12<IntervalClosedClosedTag, isize>,
        );
}

pub unsafe fn invoke_fuzz_function_isize_impl_uniform_interval_closed_open_tag(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<isize> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut isize) =
        apply::<ImplUniform<isize>, tuple_12<IntervalClosedOpenTag, isize>, isize, IntervalClosedOpenTag, isize>(
            &raw mut fn_,
            args_tuple as *mut tuple_12<IntervalClosedOpenTag, isize>,
        );
}

pub unsafe fn invoke_fuzz_function_isize_impl_uniform_interval_open_closed_tag(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<isize> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut isize) =
        apply::<ImplUniform<isize>, tuple_12<IntervalOpenClosedTag, isize>, isize, IntervalOpenClosedTag, isize>(
            &raw mut fn_,
            args_tuple as *mut tuple_12<IntervalOpenClosedTag, isize>,
        );
}

pub unsafe fn invoke_fuzz_function_isize_impl_uniform_interval_open_open_tag(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<isize> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut isize) =
        apply::<ImplUniform<isize>, tuple_12<IntervalOpenOpenTag, isize>, isize, IntervalOpenOpenTag, isize>(
            &raw mut fn_,
            args_tuple as *mut tuple_12<IntervalOpenOpenTag, isize>,
        );
}

pub unsafe fn invoke_fuzz_function_isize_impl_uniform_isize(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<isize> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut isize) =
        apply_ref_2::<ImplUniform<isize>, isize>(&raw mut fn_, args_tuple as *mut tuple_2<isize, isize>);
}

pub unsafe fn invoke_fuzz_function_i16_impl_uniform_interval_closed_closed_tag(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<i16> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut i16) =
        apply::<ImplUniform<i16>, tuple_12<IntervalClosedClosedTag, i16>, i16, IntervalClosedClosedTag, i16>(
            &raw mut fn_,
            args_tuple as *mut tuple_12<IntervalClosedClosedTag, i16>,
        );
}

pub unsafe fn invoke_fuzz_function_i16_impl_uniform_interval_closed_open_tag(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<i16> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut i16) =
        apply::<ImplUniform<i16>, tuple_12<IntervalClosedOpenTag, i16>, i16, IntervalClosedOpenTag, i16>(
            &raw mut fn_,
            args_tuple as *mut tuple_12<IntervalClosedOpenTag, i16>,
        );
}

pub unsafe fn invoke_fuzz_function_i16_impl_uniform_interval_open_closed_tag(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<i16> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut i16) =
        apply::<ImplUniform<i16>, tuple_12<IntervalOpenClosedTag, i16>, i16, IntervalOpenClosedTag, i16>(
            &raw mut fn_,
            args_tuple as *mut tuple_12<IntervalOpenClosedTag, i16>,
        );
}

pub unsafe fn invoke_fuzz_function_i16_impl_uniform_interval_open_open_tag(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<i16> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut i16) = apply::<ImplUniform<i16>, tuple_12<IntervalOpenOpenTag, i16>, i16, IntervalOpenOpenTag, i16>(
        &raw mut fn_,
        args_tuple as *mut tuple_12<IntervalOpenOpenTag, i16>,
    );
}

pub unsafe fn invoke_fuzz_function_i16_impl_uniform_i16(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<i16> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut i16) = apply_ref_2::<ImplUniform<i16>, i16>(&raw mut fn_, args_tuple as *mut tuple_2<i16, i16>);
}

pub unsafe fn invoke_fuzz_function_i8_impl_uniform_interval_closed_closed_tag_2(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<i8> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut i8) =
        apply::<ImplUniform<i8>, tuple_12<IntervalClosedClosedTag, i8>, i8, IntervalClosedClosedTag, i8>(
            &raw mut fn_,
            args_tuple as *mut tuple_12<IntervalClosedClosedTag, i8>,
        );
}

pub unsafe fn invoke_fuzz_function_i8_impl_uniform_interval_closed_open_tag_2(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<i8> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut i8) = apply::<ImplUniform<i8>, tuple_12<IntervalClosedOpenTag, i8>, i8, IntervalClosedOpenTag, i8>(
        &raw mut fn_,
        args_tuple as *mut tuple_12<IntervalClosedOpenTag, i8>,
    );
}

pub unsafe fn invoke_fuzz_function_i8_impl_uniform_interval_open_closed_tag_2(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<i8> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut i8) = apply::<ImplUniform<i8>, tuple_12<IntervalOpenClosedTag, i8>, i8, IntervalOpenClosedTag, i8>(
        &raw mut fn_,
        args_tuple as *mut tuple_12<IntervalOpenClosedTag, i8>,
    );
}

pub unsafe fn invoke_fuzz_function_i8_impl_uniform_interval_open_open_tag_2(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<i8> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut i8) = apply::<ImplUniform<i8>, tuple_12<IntervalOpenOpenTag, i8>, i8, IntervalOpenOpenTag, i8>(
        &raw mut fn_,
        args_tuple as *mut tuple_12<IntervalOpenOpenTag, i8>,
    );
}

pub unsafe fn invoke_fuzz_function_i8_impl_uniform_i8_2(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<i8> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut i8) = apply_ref_2::<ImplUniform<i8>, i8>(&raw mut fn_, args_tuple as *mut tuple_2<i8, i8>);
}

pub unsafe fn invoke_fuzz_function_u8_impl_uniform_tuple(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<u8> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut u8) = apply_impl_uniform_ref::<u8>(&raw mut fn_, *(args_tuple as *mut tuple_5));
}

pub unsafe fn invoke_fuzz_function_u8_impl_uniform_interval_closed_closed_tag(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<u8> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut u8) =
        apply::<ImplUniform<u8>, tuple_12<IntervalClosedClosedTag, u8>, u8, IntervalClosedClosedTag, u8>(
            &raw mut fn_,
            args_tuple as *mut tuple_12<IntervalClosedClosedTag, u8>,
        );
}

pub unsafe fn invoke_fuzz_function_u8_impl_uniform_interval_closed_open_tag(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<u8> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut u8) = apply::<ImplUniform<u8>, tuple_12<IntervalClosedOpenTag, u8>, u8, IntervalClosedOpenTag, u8>(
        &raw mut fn_,
        args_tuple as *mut tuple_12<IntervalClosedOpenTag, u8>,
    );
}

pub unsafe fn invoke_fuzz_function_u8_impl_uniform_interval_open_closed_tag(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<u8> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut u8) = apply::<ImplUniform<u8>, tuple_12<IntervalOpenClosedTag, u8>, u8, IntervalOpenClosedTag, u8>(
        &raw mut fn_,
        args_tuple as *mut tuple_12<IntervalOpenClosedTag, u8>,
    );
}

pub unsafe fn invoke_fuzz_function_u8_impl_uniform_interval_open_open_tag(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<u8> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut u8) = apply::<ImplUniform<u8>, tuple_12<IntervalOpenOpenTag, u8>, u8, IntervalOpenOpenTag, u8>(
        &raw mut fn_,
        args_tuple as *mut tuple_12<IntervalOpenOpenTag, u8>,
    );
}

pub unsafe fn invoke_fuzz_function_u8_impl_uniform_u8(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<u8> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut u8) = apply_ref_2::<ImplUniform<u8>, u8>(&raw mut fn_, args_tuple as *mut tuple_2<u8, u8>);
}

pub unsafe fn invoke_fuzz_function_u32_impl_uniform_tuple(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<u32> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut u32) = apply_impl_uniform_ref::<u32>(&raw mut fn_, *(args_tuple as *mut tuple_5));
}

pub unsafe fn invoke_fuzz_function_u32_impl_uniform_interval_closed_closed_tag(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<u32> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut u32) =
        apply::<ImplUniform<u32>, tuple_12<IntervalClosedClosedTag, u32>, u32, IntervalClosedClosedTag, u32>(
            &raw mut fn_,
            args_tuple as *mut tuple_12<IntervalClosedClosedTag, u32>,
        );
}

pub unsafe fn invoke_fuzz_function_u32_impl_uniform_interval_closed_open_tag(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<u32> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut u32) =
        apply::<ImplUniform<u32>, tuple_12<IntervalClosedOpenTag, u32>, u32, IntervalClosedOpenTag, u32>(
            &raw mut fn_,
            args_tuple as *mut tuple_12<IntervalClosedOpenTag, u32>,
        );
}

pub unsafe fn invoke_fuzz_function_u32_impl_uniform_interval_open_closed_tag(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<u32> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut u32) =
        apply::<ImplUniform<u32>, tuple_12<IntervalOpenClosedTag, u32>, u32, IntervalOpenClosedTag, u32>(
            &raw mut fn_,
            args_tuple as *mut tuple_12<IntervalOpenClosedTag, u32>,
        );
}

pub unsafe fn invoke_fuzz_function_u32_impl_uniform_interval_open_open_tag(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<u32> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut u32) = apply::<ImplUniform<u32>, tuple_12<IntervalOpenOpenTag, u32>, u32, IntervalOpenOpenTag, u32>(
        &raw mut fn_,
        args_tuple as *mut tuple_12<IntervalOpenOpenTag, u32>,
    );
}

pub unsafe fn invoke_fuzz_function_u32_impl_uniform_u32(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<u32> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut u32) = apply_ref_2::<ImplUniform<u32>, u32>(&raw mut fn_, args_tuple as *mut tuple_2<u32, u32>);
}

pub unsafe fn invoke_fuzz_function_u64_impl_uniform_tuple(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<u64> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut u64) = apply_impl_uniform_ref::<u64>(&raw mut fn_, *(args_tuple as *mut tuple_5));
}

pub unsafe fn invoke_fuzz_function_u64_impl_uniform_interval_closed_closed_tag(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<u64> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut u64) =
        apply::<ImplUniform<u64>, tuple_12<IntervalClosedClosedTag, u64>, u64, IntervalClosedClosedTag, u64>(
            &raw mut fn_,
            args_tuple as *mut tuple_12<IntervalClosedClosedTag, u64>,
        );
}

pub unsafe fn invoke_fuzz_function_u64_impl_uniform_interval_closed_open_tag(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<u64> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut u64) =
        apply::<ImplUniform<u64>, tuple_12<IntervalClosedOpenTag, u64>, u64, IntervalClosedOpenTag, u64>(
            &raw mut fn_,
            args_tuple as *mut tuple_12<IntervalClosedOpenTag, u64>,
        );
}

pub unsafe fn invoke_fuzz_function_u64_impl_uniform_interval_open_closed_tag(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<u64> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut u64) =
        apply::<ImplUniform<u64>, tuple_12<IntervalOpenClosedTag, u64>, u64, IntervalOpenClosedTag, u64>(
            &raw mut fn_,
            args_tuple as *mut tuple_12<IntervalOpenClosedTag, u64>,
        );
}

pub unsafe fn invoke_fuzz_function_u64_impl_uniform_interval_open_open_tag(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<u64> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut u64) = apply::<ImplUniform<u64>, tuple_12<IntervalOpenOpenTag, u64>, u64, IntervalOpenOpenTag, u64>(
        &raw mut fn_,
        args_tuple as *mut tuple_12<IntervalOpenOpenTag, u64>,
    );
}

pub unsafe fn invoke_fuzz_function_u64_impl_uniform_u64(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<u64> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut u64) = apply_ref_2::<ImplUniform<u64>, u64>(&raw mut fn_, args_tuple as *mut tuple_2<u64, u64>);
}

pub unsafe fn invoke_fuzz_function_usize_impl_uniform_tuple(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<usize> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut usize) = apply_impl_uniform_ref::<usize>(&raw mut fn_, *(args_tuple as *mut tuple_5));
}

pub unsafe fn invoke_fuzz_function_usize_impl_uniform_interval_closed_closed_tag(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<usize> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut usize) =
        apply::<ImplUniform<usize>, tuple_12<IntervalClosedClosedTag, usize>, usize, IntervalClosedClosedTag, usize>(
            &raw mut fn_,
            args_tuple as *mut tuple_12<IntervalClosedClosedTag, usize>,
        );
}

pub unsafe fn invoke_fuzz_function_usize_impl_uniform_interval_closed_open_tag(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<usize> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut usize) =
        apply::<ImplUniform<usize>, tuple_12<IntervalClosedOpenTag, usize>, usize, IntervalClosedOpenTag, usize>(
            &raw mut fn_,
            args_tuple as *mut tuple_12<IntervalClosedOpenTag, usize>,
        );
}

pub unsafe fn invoke_fuzz_function_usize_impl_uniform_interval_open_closed_tag(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<usize> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut usize) =
        apply::<ImplUniform<usize>, tuple_12<IntervalOpenClosedTag, usize>, usize, IntervalOpenClosedTag, usize>(
            &raw mut fn_,
            args_tuple as *mut tuple_12<IntervalOpenClosedTag, usize>,
        );
}

pub unsafe fn invoke_fuzz_function_usize_impl_uniform_interval_open_open_tag(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<usize> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut usize) =
        apply::<ImplUniform<usize>, tuple_12<IntervalOpenOpenTag, usize>, usize, IntervalOpenOpenTag, usize>(
            &raw mut fn_,
            args_tuple as *mut tuple_12<IntervalOpenOpenTag, usize>,
        );
}

pub unsafe fn invoke_fuzz_function_usize_impl_uniform_usize(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<usize> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut usize) =
        apply_ref_2::<ImplUniform<usize>, usize>(&raw mut fn_, args_tuple as *mut tuple_2<usize, usize>);
}

pub unsafe fn invoke_fuzz_function_u16_impl_uniform_tuple(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<u16> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut u16) = apply_impl_uniform_ref::<u16>(&raw mut fn_, *(args_tuple as *mut tuple_5));
}

pub unsafe fn invoke_fuzz_function_u16_impl_uniform_interval_closed_closed_tag(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<u16> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut u16) =
        apply::<ImplUniform<u16>, tuple_12<IntervalClosedClosedTag, u16>, u16, IntervalClosedClosedTag, u16>(
            &raw mut fn_,
            args_tuple as *mut tuple_12<IntervalClosedClosedTag, u16>,
        );
}

pub unsafe fn invoke_fuzz_function_u16_impl_uniform_interval_closed_open_tag(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<u16> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut u16) =
        apply::<ImplUniform<u16>, tuple_12<IntervalClosedOpenTag, u16>, u16, IntervalClosedOpenTag, u16>(
            &raw mut fn_,
            args_tuple as *mut tuple_12<IntervalClosedOpenTag, u16>,
        );
}

pub unsafe fn invoke_fuzz_function_u16_impl_uniform_interval_open_closed_tag(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<u16> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut u16) =
        apply::<ImplUniform<u16>, tuple_12<IntervalOpenClosedTag, u16>, u16, IntervalOpenClosedTag, u16>(
            &raw mut fn_,
            args_tuple as *mut tuple_12<IntervalOpenClosedTag, u16>,
        );
}

pub unsafe fn invoke_fuzz_function_u16_impl_uniform_interval_open_open_tag(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<u16> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut u16) = apply::<ImplUniform<u16>, tuple_12<IntervalOpenOpenTag, u16>, u16, IntervalOpenOpenTag, u16>(
        &raw mut fn_,
        args_tuple as *mut tuple_12<IntervalOpenOpenTag, u16>,
    );
}

pub unsafe fn invoke_fuzz_function_u16_impl_uniform_u16(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform::<u16> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut u16) = apply_ref_2::<ImplUniform<u16>, u16>(&raw mut fn_, args_tuple as *mut tuple_2<u16, u16>);
}

pub unsafe fn invoke_fuzz_function_i8_impl_zipf(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplZipf::<i8> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut i8) = apply::<ImplZipf<i8>, TupleF64I8, i8, i8, f64>(&raw mut fn_, args_tuple as *mut TupleF64I8);
}

pub unsafe fn invoke_fuzz_function_i32_impl_zipf(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplZipf::<i32> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut i32) =
        apply::<ImplZipf<i32>, TupleF64I32, i32, i32, f64>(&raw mut fn_, args_tuple as *mut TupleF64I32);
}

pub unsafe fn invoke_fuzz_function_i64_impl_zipf(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplZipf::<i64> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut i64) =
        apply::<ImplZipf<i64>, TupleF64I64, i64, i64, f64>(&raw mut fn_, args_tuple as *mut TupleF64I64);
}

pub unsafe fn invoke_fuzz_function_isize_impl_zipf(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplZipf::<isize> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut isize) =
        apply::<ImplZipf<isize>, TupleF64Isize, isize, isize, f64>(&raw mut fn_, args_tuple as *mut TupleF64Isize);
}

pub unsafe fn invoke_fuzz_function_i16_impl_zipf(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplZipf::<i16> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut i16) =
        apply::<ImplZipf<i16>, TupleF64I16, i16, i16, f64>(&raw mut fn_, args_tuple as *mut TupleF64I16);
}

pub unsafe fn invoke_fuzz_function_i8_impl_zipf_2(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplZipf::<i8> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut i8) = apply::<ImplZipf<i8>, TupleF64I8, i8, i8, f64>(&raw mut fn_, args_tuple as *mut TupleF64I8);
}

pub unsafe fn invoke_fuzz_function_u8_impl_zipf(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplZipf::<u8> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut u8) = apply::<ImplZipf<u8>, TupleF64U8, u8, u8, f64>(&raw mut fn_, args_tuple as *mut TupleF64U8);
}

pub unsafe fn invoke_fuzz_function_u32_impl_zipf(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplZipf::<u32> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut u32) =
        apply::<ImplZipf<u32>, TupleF64U32, u32, u32, f64>(&raw mut fn_, args_tuple as *mut TupleF64U32);
}

pub unsafe fn invoke_fuzz_function_u64_impl_zipf(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplZipf::<u64> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut u64) =
        apply::<ImplZipf<u64>, TupleF64U64, u64, u64, f64>(&raw mut fn_, args_tuple as *mut TupleF64U64);
}

pub unsafe fn invoke_fuzz_function_usize_impl_zipf(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplZipf::<usize> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut usize) =
        apply::<ImplZipf<usize>, TupleF64Usize, usize, usize, f64>(&raw mut fn_, args_tuple as *mut TupleF64Usize);
}

pub unsafe fn invoke_fuzz_function_u16_impl_zipf(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplZipf::<u16> { urbg: stream, _of: std::marker::PhantomData };
    *(result as *mut u16) =
        apply::<ImplZipf<u16>, TupleF64U16, u16, u16, f64>(&raw mut fn_, args_tuple as *mut TupleF64U16);
}

pub unsafe fn handle_fuzzed_function_x_impl_bernoulli(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn(), Some(invoke_fuzz_function_impl_bernoulli));
}

pub unsafe fn handle_fuzzed_function_x_f64_impl_beta(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_10(), Some(invoke_fuzz_function_f64_impl_beta));
}

pub unsafe fn handle_fuzzed_function_x_f32_impl_beta(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_18(), Some(invoke_fuzz_function_f32_impl_beta));
}

pub unsafe fn handle_fuzzed_function_x_f64_impl_exponential(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_11(), Some(invoke_fuzz_function_f64_impl_exponential));
}

pub unsafe fn handle_fuzzed_function_x_f32_impl_exponential(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_19(), Some(invoke_fuzz_function_f32_impl_exponential));
}

pub unsafe fn handle_fuzzed_function_x_f64_impl_gaussian(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_12(), Some(invoke_fuzz_function_f64_impl_gaussian));
}

pub unsafe fn handle_fuzzed_function_x_f32_impl_gaussian(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_20(), Some(invoke_fuzz_function_f32_impl_gaussian));
}

pub unsafe fn handle_fuzzed_function_x_i8_impl_log_uniform(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_2(), Some(invoke_fuzz_function_i8_impl_log_uniform));
}

pub unsafe fn handle_fuzzed_function_x_i32_impl_log_uniform(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_26(), Some(invoke_fuzz_function_i32_impl_log_uniform));
}

pub unsafe fn handle_fuzzed_function_x_i64_impl_log_uniform(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_42(), Some(invoke_fuzz_function_i64_impl_log_uniform));
}

pub unsafe fn handle_fuzzed_function_x_isize_impl_log_uniform(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_34(), Some(invoke_fuzz_function_isize_impl_log_uniform));
}

pub unsafe fn handle_fuzzed_function_x_i16_impl_log_uniform(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_50(), Some(invoke_fuzz_function_i16_impl_log_uniform));
}

pub unsafe fn handle_fuzzed_function_x_i8_impl_log_uniform_2(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_58(), Some(invoke_fuzz_function_i8_impl_log_uniform_2));
}

pub unsafe fn handle_fuzzed_function_x_u8_impl_log_uniform(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_66(), Some(invoke_fuzz_function_u8_impl_log_uniform));
}

pub unsafe fn handle_fuzzed_function_x_u32_impl_log_uniform(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_75(), Some(invoke_fuzz_function_u32_impl_log_uniform));
}

pub unsafe fn handle_fuzzed_function_x_u64_impl_log_uniform(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_93(), Some(invoke_fuzz_function_u64_impl_log_uniform));
}

pub unsafe fn handle_fuzzed_function_x_usize_impl_log_uniform(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_84(), Some(invoke_fuzz_function_usize_impl_log_uniform));
}

pub unsafe fn handle_fuzzed_function_x_u16_impl_log_uniform(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_102(), Some(invoke_fuzz_function_u16_impl_log_uniform));
}

pub unsafe fn handle_fuzzed_function_x_i8_impl_poisson(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_3(), Some(invoke_fuzz_function_i8_impl_poisson));
}

pub unsafe fn handle_fuzzed_function_x_i32_impl_poisson(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_27(), Some(invoke_fuzz_function_i32_impl_poisson));
}

pub unsafe fn handle_fuzzed_function_x_i64_impl_poisson(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_43(), Some(invoke_fuzz_function_i64_impl_poisson));
}

pub unsafe fn handle_fuzzed_function_x_isize_impl_poisson(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_35(), Some(invoke_fuzz_function_isize_impl_poisson));
}

pub unsafe fn handle_fuzzed_function_x_i16_impl_poisson(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_51(), Some(invoke_fuzz_function_i16_impl_poisson));
}

pub unsafe fn handle_fuzzed_function_x_i8_impl_poisson_2(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_59(), Some(invoke_fuzz_function_i8_impl_poisson_2));
}

pub unsafe fn handle_fuzzed_function_x_u8_impl_poisson(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_67(), Some(invoke_fuzz_function_u8_impl_poisson));
}

pub unsafe fn handle_fuzzed_function_x_u32_impl_poisson(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_76(), Some(invoke_fuzz_function_u32_impl_poisson));
}

pub unsafe fn handle_fuzzed_function_x_u64_impl_poisson(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_94(), Some(invoke_fuzz_function_u64_impl_poisson));
}

pub unsafe fn handle_fuzzed_function_x_usize_impl_poisson(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_85(), Some(invoke_fuzz_function_usize_impl_poisson));
}

pub unsafe fn handle_fuzzed_function_x_u16_impl_poisson(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_103(), Some(invoke_fuzz_function_u16_impl_poisson));
}

pub unsafe fn handle_fuzzed_function_x_i8_impl_zipf(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_9(), Some(invoke_fuzz_function_i8_impl_zipf));
}

pub unsafe fn handle_fuzzed_function_x_i32_impl_zipf(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_33(), Some(invoke_fuzz_function_i32_impl_zipf));
}

pub unsafe fn handle_fuzzed_function_x_i64_impl_zipf(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_49(), Some(invoke_fuzz_function_i64_impl_zipf));
}

pub unsafe fn handle_fuzzed_function_x_isize_impl_zipf(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_41(), Some(invoke_fuzz_function_isize_impl_zipf));
}

pub unsafe fn handle_fuzzed_function_x_i16_impl_zipf(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_57(), Some(invoke_fuzz_function_i16_impl_zipf));
}

pub unsafe fn handle_fuzzed_function_x_i8_impl_zipf_2(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_65(), Some(invoke_fuzz_function_i8_impl_zipf_2));
}

pub unsafe fn handle_fuzzed_function_x_u8_impl_zipf(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_74(), Some(invoke_fuzz_function_u8_impl_zipf));
}

pub unsafe fn handle_fuzzed_function_x_u32_impl_zipf(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_83(), Some(invoke_fuzz_function_u32_impl_zipf));
}

pub unsafe fn handle_fuzzed_function_x_u64_impl_zipf(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_101(), Some(invoke_fuzz_function_u64_impl_zipf));
}

pub unsafe fn handle_fuzzed_function_x_usize_impl_zipf(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_92(), Some(invoke_fuzz_function_usize_impl_zipf));
}

pub unsafe fn handle_fuzzed_function_x_u16_impl_zipf(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_110(), Some(invoke_fuzz_function_u16_impl_zipf));
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_closed_tag_i8(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_4(),
        Some(invoke_fuzz_function_i8_impl_uniform_interval_closed_closed_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_open_tag_i8(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_5(),
        Some(invoke_fuzz_function_i8_impl_uniform_interval_closed_open_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_closed_tag_i8(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_6(),
        Some(invoke_fuzz_function_i8_impl_uniform_interval_open_closed_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_open_tag_i8(register_fn: FunctionRef_12) {
    register_fn
        .call_fast_type_id_type(fast_type_id_fn_7(), Some(invoke_fuzz_function_i8_impl_uniform_interval_open_open_tag));
}

pub unsafe fn handle_fuzzed_function_u_i8(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_8(), Some(invoke_fuzz_function_i8_impl_uniform_i8));
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_closed_tag_f64(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_13(),
        Some(invoke_fuzz_function_f64_impl_uniform_interval_closed_closed_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_open_tag_f64(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_14(),
        Some(invoke_fuzz_function_f64_impl_uniform_interval_closed_open_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_closed_tag_f64(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_15(),
        Some(invoke_fuzz_function_f64_impl_uniform_interval_open_closed_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_open_tag_f64(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_16(),
        Some(invoke_fuzz_function_f64_impl_uniform_interval_open_open_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_f64(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_17(), Some(invoke_fuzz_function_f64_impl_uniform_f64));
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_closed_tag_f32(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_21(),
        Some(invoke_fuzz_function_f32_impl_uniform_interval_closed_closed_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_open_tag_f32(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_22(),
        Some(invoke_fuzz_function_f32_impl_uniform_interval_closed_open_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_closed_tag_f32(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_23(),
        Some(invoke_fuzz_function_f32_impl_uniform_interval_open_closed_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_open_tag_f32(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_24(),
        Some(invoke_fuzz_function_f32_impl_uniform_interval_open_open_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_f32(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_25(), Some(invoke_fuzz_function_f32_impl_uniform_f32));
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_closed_tag_i32(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_28(),
        Some(invoke_fuzz_function_i32_impl_uniform_interval_closed_closed_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_open_tag_i32(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_29(),
        Some(invoke_fuzz_function_i32_impl_uniform_interval_closed_open_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_closed_tag_i32(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_30(),
        Some(invoke_fuzz_function_i32_impl_uniform_interval_open_closed_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_open_tag_i32(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_31(),
        Some(invoke_fuzz_function_i32_impl_uniform_interval_open_open_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_i32(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_32(), Some(invoke_fuzz_function_i32_impl_uniform_i32));
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_closed_tag_i64(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_44(),
        Some(invoke_fuzz_function_i64_impl_uniform_interval_closed_closed_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_open_tag_i64(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_45(),
        Some(invoke_fuzz_function_i64_impl_uniform_interval_closed_open_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_closed_tag_i64(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_46(),
        Some(invoke_fuzz_function_i64_impl_uniform_interval_open_closed_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_open_tag_i64(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_47(),
        Some(invoke_fuzz_function_i64_impl_uniform_interval_open_open_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_i64(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_48(), Some(invoke_fuzz_function_i64_impl_uniform_i64));
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_closed_tag_isize(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_36(),
        Some(invoke_fuzz_function_isize_impl_uniform_interval_closed_closed_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_open_tag_isize(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_37(),
        Some(invoke_fuzz_function_isize_impl_uniform_interval_closed_open_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_closed_tag_isize(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_38(),
        Some(invoke_fuzz_function_isize_impl_uniform_interval_open_closed_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_open_tag_isize(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_39(),
        Some(invoke_fuzz_function_isize_impl_uniform_interval_open_open_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_isize(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_40(), Some(invoke_fuzz_function_isize_impl_uniform_isize));
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_closed_tag_i16(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_52(),
        Some(invoke_fuzz_function_i16_impl_uniform_interval_closed_closed_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_open_tag_i16(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_53(),
        Some(invoke_fuzz_function_i16_impl_uniform_interval_closed_open_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_closed_tag_i16(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_54(),
        Some(invoke_fuzz_function_i16_impl_uniform_interval_open_closed_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_open_tag_i16(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_55(),
        Some(invoke_fuzz_function_i16_impl_uniform_interval_open_open_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_i16(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_56(), Some(invoke_fuzz_function_i16_impl_uniform_i16));
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_closed_tag_i8_2(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_60(),
        Some(invoke_fuzz_function_i8_impl_uniform_interval_closed_closed_tag_2),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_open_tag_i8_2(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_61(),
        Some(invoke_fuzz_function_i8_impl_uniform_interval_closed_open_tag_2),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_closed_tag_i8_2(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_62(),
        Some(invoke_fuzz_function_i8_impl_uniform_interval_open_closed_tag_2),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_open_tag_i8_2(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_63(),
        Some(invoke_fuzz_function_i8_impl_uniform_interval_open_open_tag_2),
    );
}

pub unsafe fn handle_fuzzed_function_u_i8_2(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_64(), Some(invoke_fuzz_function_i8_impl_uniform_i8_2));
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_closed_tag_u8(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_69(),
        Some(invoke_fuzz_function_u8_impl_uniform_interval_closed_closed_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_open_tag_u8(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_70(),
        Some(invoke_fuzz_function_u8_impl_uniform_interval_closed_open_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_closed_tag_u8(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_71(),
        Some(invoke_fuzz_function_u8_impl_uniform_interval_open_closed_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_open_tag_u8(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_72(),
        Some(invoke_fuzz_function_u8_impl_uniform_interval_open_open_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_u8(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_73(), Some(invoke_fuzz_function_u8_impl_uniform_u8));
}

pub unsafe fn handle_fuzzed_function_u_fn_u8(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_68(), Some(invoke_fuzz_function_u8_impl_uniform_tuple));
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_closed_tag_u32(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_78(),
        Some(invoke_fuzz_function_u32_impl_uniform_interval_closed_closed_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_open_tag_u32(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_79(),
        Some(invoke_fuzz_function_u32_impl_uniform_interval_closed_open_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_closed_tag_u32(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_80(),
        Some(invoke_fuzz_function_u32_impl_uniform_interval_open_closed_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_open_tag_u32(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_81(),
        Some(invoke_fuzz_function_u32_impl_uniform_interval_open_open_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_u32(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_82(), Some(invoke_fuzz_function_u32_impl_uniform_u32));
}

pub unsafe fn handle_fuzzed_function_u_fn_u32(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_77(), Some(invoke_fuzz_function_u32_impl_uniform_tuple));
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_closed_tag_u64(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_96(),
        Some(invoke_fuzz_function_u64_impl_uniform_interval_closed_closed_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_open_tag_u64(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_97(),
        Some(invoke_fuzz_function_u64_impl_uniform_interval_closed_open_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_closed_tag_u64(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_98(),
        Some(invoke_fuzz_function_u64_impl_uniform_interval_open_closed_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_open_tag_u64(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_99(),
        Some(invoke_fuzz_function_u64_impl_uniform_interval_open_open_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_u64(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_100(), Some(invoke_fuzz_function_u64_impl_uniform_u64));
}

pub unsafe fn handle_fuzzed_function_u_fn_u64(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_95(), Some(invoke_fuzz_function_u64_impl_uniform_tuple));
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_closed_tag_usize(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_87(),
        Some(invoke_fuzz_function_usize_impl_uniform_interval_closed_closed_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_open_tag_usize(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_88(),
        Some(invoke_fuzz_function_usize_impl_uniform_interval_closed_open_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_closed_tag_usize(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_89(),
        Some(invoke_fuzz_function_usize_impl_uniform_interval_open_closed_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_open_tag_usize(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_90(),
        Some(invoke_fuzz_function_usize_impl_uniform_interval_open_open_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_usize(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_91(), Some(invoke_fuzz_function_usize_impl_uniform_usize));
}

pub unsafe fn handle_fuzzed_function_u_fn_usize(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_86(), Some(invoke_fuzz_function_usize_impl_uniform_tuple));
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_closed_tag_u16(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_105(),
        Some(invoke_fuzz_function_u16_impl_uniform_interval_closed_closed_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_closed_open_tag_u16(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_106(),
        Some(invoke_fuzz_function_u16_impl_uniform_interval_closed_open_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_closed_tag_u16(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_107(),
        Some(invoke_fuzz_function_u16_impl_uniform_interval_open_closed_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_interval_open_open_tag_u16(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(
        fast_type_id_fn_108(),
        Some(invoke_fuzz_function_u16_impl_uniform_interval_open_open_tag),
    );
}

pub unsafe fn handle_fuzzed_function_u_u16(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_109(), Some(invoke_fuzz_function_u16_impl_uniform_u16));
}

pub unsafe fn handle_fuzzed_function_u_fn_u16(register_fn: FunctionRef_12) {
    register_fn.call_fast_type_id_type(fast_type_id_fn_104(), Some(invoke_fuzz_function_u16_impl_uniform_tuple));
}

/// Registers the fuzzing functions for Abseil distributions.
/// Registers the fuzzing functions into the fuzztest mock map.
pub unsafe fn register_absl_random_fuzzing_mocks(register_fn: FunctionRef_12) {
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
