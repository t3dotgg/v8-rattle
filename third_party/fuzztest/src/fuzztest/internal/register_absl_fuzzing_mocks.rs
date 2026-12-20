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

use crate::imports::{log_f64, nexttoward};
use crate::lib::third_party::abseil_cpp::absl::base::fast_type_id::{
    absl_FastTypeId_fn_66_00baa, absl_FastTypeId_fn_66_016c2, absl_FastTypeId_fn_66_040c1, absl_FastTypeId_fn_66_04ce7,
    absl_FastTypeId_fn_66_0c424, absl_FastTypeId_fn_66_0d4ad, absl_FastTypeId_fn_66_11125, absl_FastTypeId_fn_66_147ec,
    absl_FastTypeId_fn_66_1b526, absl_FastTypeId_fn_66_1b640, absl_FastTypeId_fn_66_1cf79, absl_FastTypeId_fn_66_1f1f1,
    absl_FastTypeId_fn_66_210e0, absl_FastTypeId_fn_66_24664, absl_FastTypeId_fn_66_2847a, absl_FastTypeId_fn_66_2cc65,
    absl_FastTypeId_fn_66_2d9c0, absl_FastTypeId_fn_66_2ff9d, absl_FastTypeId_fn_66_317e6, absl_FastTypeId_fn_66_318f1,
    absl_FastTypeId_fn_66_31b07, absl_FastTypeId_fn_66_33f82, absl_FastTypeId_fn_66_34200, absl_FastTypeId_fn_66_3497e,
    absl_FastTypeId_fn_66_39c06, absl_FastTypeId_fn_66_3bf7d, absl_FastTypeId_fn_66_3f298, absl_FastTypeId_fn_66_4c5ba,
    absl_FastTypeId_fn_66_53aa8, absl_FastTypeId_fn_66_540b3, absl_FastTypeId_fn_66_54ecd, absl_FastTypeId_fn_66_55cde,
    absl_FastTypeId_fn_66_562dd, absl_FastTypeId_fn_66_56e51, absl_FastTypeId_fn_66_5746a, absl_FastTypeId_fn_66_593ed,
    absl_FastTypeId_fn_66_60065, absl_FastTypeId_fn_66_609d2, absl_FastTypeId_fn_66_65c1b, absl_FastTypeId_fn_66_6887b,
    absl_FastTypeId_fn_66_68b8a, absl_FastTypeId_fn_66_69d7b, absl_FastTypeId_fn_66_6a4b5, absl_FastTypeId_fn_66_6d62d,
    absl_FastTypeId_fn_66_70cce, absl_FastTypeId_fn_66_712f6, absl_FastTypeId_fn_66_753ec, absl_FastTypeId_fn_66_75ed6,
    absl_FastTypeId_fn_66_7623a, absl_FastTypeId_fn_66_7e4e9, absl_FastTypeId_fn_66_83c2c, absl_FastTypeId_fn_66_83f91,
    absl_FastTypeId_fn_66_84375, absl_FastTypeId_fn_66_87b2d, absl_FastTypeId_fn_66_8a49b, absl_FastTypeId_fn_66_8b395,
    absl_FastTypeId_fn_66_8bb57, absl_FastTypeId_fn_66_8c5cc, absl_FastTypeId_fn_66_8cb9d, absl_FastTypeId_fn_66_99408,
    absl_FastTypeId_fn_66_99800, absl_FastTypeId_fn_66_9d52f, absl_FastTypeId_fn_66_9d675, absl_FastTypeId_fn_66_a2c27,
    absl_FastTypeId_fn_66_a3de6, absl_FastTypeId_fn_66_aa02c, absl_FastTypeId_fn_66_abb4a, absl_FastTypeId_fn_66_ad1f9,
    absl_FastTypeId_fn_66_b022d, absl_FastTypeId_fn_66_b363a, absl_FastTypeId_fn_66_b5582, absl_FastTypeId_fn_66_b6205,
    absl_FastTypeId_fn_66_b8364, absl_FastTypeId_fn_66_bb931, absl_FastTypeId_fn_66_bc634, absl_FastTypeId_fn_66_bd277,
    absl_FastTypeId_fn_66_bd875, absl_FastTypeId_fn_66_bdef7, absl_FastTypeId_fn_66_c0030, absl_FastTypeId_fn_66_c09b9,
    absl_FastTypeId_fn_66_c2615, absl_FastTypeId_fn_66_c2f73, absl_FastTypeId_fn_66_c3379, absl_FastTypeId_fn_66_cb6aa,
    absl_FastTypeId_fn_66_ce723, absl_FastTypeId_fn_66_d6219, absl_FastTypeId_fn_66_d86fc, absl_FastTypeId_fn_66_d8baf,
    absl_FastTypeId_fn_66_da2ef, absl_FastTypeId_fn_66_dd857, absl_FastTypeId_fn_66_df6cf, absl_FastTypeId_fn_66_e00db,
    absl_FastTypeId_fn_66_e050a, absl_FastTypeId_fn_66_e2afa, absl_FastTypeId_fn_66_e4228, absl_FastTypeId_fn_66_e49f4,
    absl_FastTypeId_fn_66_e4dfa, absl_FastTypeId_fn_66_e6662, absl_FastTypeId_fn_66_e7a82, absl_FastTypeId_fn_66_e82f3,
    absl_FastTypeId_fn_66_ed631, absl_FastTypeId_fn_66_eed3a, absl_FastTypeId_fn_66_f19db, absl_FastTypeId_fn_66_f2380,
    absl_FastTypeId_fn_66_f31c6, absl_FastTypeId_fn_66_f3a2b, absl_FastTypeId_fn_66_fbca2, absl_FastTypeId_fn_66_fbf13,
    absl_FastTypeId_fn_66_fd58f, absl_FastTypeId_fn_66_fd6bc,
};
use crate::lib::third_party::abseil_cpp::absl::random::beta_distribution::{beta_distribution, beta_distribution_f32};
use crate::lib::third_party::abseil_cpp::absl::random::distributions::{IntervalClosedClosed, IntervalClosedOpen};
use crate::lib::third_party::abseil_cpp::absl::random::exponential_distribution::{
    exponential_distribution, exponential_distribution_f32,
};
use crate::lib::third_party::abseil_cpp::absl::random::gaussian_distribution::{
    gaussian_distribution, gaussian_distribution_f32,
};
use crate::lib::third_party::abseil_cpp::absl::random::internal::uniform_helper::{
    IntervalClosedClosedTag, IntervalClosedOpenTag, IntervalOpenClosedTag, IntervalOpenOpenTag,
};
use crate::lib::third_party::abseil_cpp::absl::random::log_uniform_int_distribution::{
    absl_log_uniform_int_distribution_i8_58397, absl_log_uniform_int_distribution_i8_b9bb7,
    log_uniform_int_distribution, log_uniform_int_distribution_i16, log_uniform_int_distribution_i64,
    log_uniform_int_distribution_isize, log_uniform_int_distribution_u16, log_uniform_int_distribution_u32,
    log_uniform_int_distribution_u64, log_uniform_int_distribution_u8, log_uniform_int_distribution_usize,
};
use crate::lib::third_party::abseil_cpp::absl::random::poisson_distribution::{
    absl_poisson_distribution_i8_16ec9, absl_poisson_distribution_i8_2c833, poisson_distribution,
    poisson_distribution_i16, poisson_distribution_i64, poisson_distribution_isize, poisson_distribution_u16,
    poisson_distribution_u32, poisson_distribution_u64, poisson_distribution_u8, poisson_distribution_usize,
};
use crate::lib::third_party::abseil_cpp::absl::random::uniform_int_distribution::{
    absl_uniform_int_distribution_i8_03651, absl_uniform_int_distribution_i8_e3019, uniform_int_distribution,
    uniform_int_distribution_i16, uniform_int_distribution_i64, uniform_int_distribution_isize,
    uniform_int_distribution_u16, uniform_int_distribution_u32, uniform_int_distribution_u64,
    uniform_int_distribution_u8, uniform_int_distribution_usize,
};
use crate::lib::third_party::abseil_cpp::absl::random::uniform_real_distribution::{
    uniform_real_distribution, uniform_real_distribution_f32,
};
use crate::lib::third_party::abseil_cpp::absl::random::zipf_distribution::{
    absl_zipf_distribution_i8_81e46, absl_zipf_distribution_i8_ea204, zipf_distribution, zipf_distribution_i16,
    zipf_distribution_i64, zipf_distribution_isize, zipf_distribution_u16, zipf_distribution_u32,
    zipf_distribution_u64, zipf_distribution_u8, zipf_distribution_usize,
};
use crate::lib::third_party::abseil_cpp::absl::utility::utility::{
    absl_apply_ImplPoisson_i8_ref_tuple_f64_ref_ImplPoisson_i8_ref_tuple_f64_ref_43_db357,
    absl_apply_ImplPoisson_i8_ref_tuple_f64_ref_ImplPoisson_i8_ref_tuple_f64_ref_43_e9d56, apply_00b9, apply_0181,
    apply_02b6, apply_0354, apply_04c2, apply_0536, apply_05b7, apply_06c7, apply_06f7, apply_1077, apply_109c,
    apply_19b1, apply_1a46, apply_1c21, apply_1fd4, apply_211c, apply_214f, apply_21b7, apply_2530, apply_25f1,
    apply_2abe, apply_309e, apply_317f, apply_36f0, apply_396f, apply_3e40, apply_3eec, apply_409b, apply_424f,
    apply_4638, apply_4c30, apply_5218, apply_52b1, apply_5338, apply_553f, apply_5666, apply_567d, apply_59cb,
    apply_5abb, apply_5ad9, apply_5b0d, apply_5ec2, apply_66cd, apply_6dd4, apply_721f, apply_73b4, apply_7453,
    apply_7692, apply_77e6, apply_794c, apply_7c44, apply_7da9, apply_7e9a, apply_8120, apply_81d0, apply_8b96,
    apply_8cfb, apply_8f3e, apply_9483, apply_94c1, apply_9601, apply_96e5, apply_98ce, apply_9985, apply_9fcd,
    apply_ImplBernoulli_ref_tuple_f64_ref, apply_ImplBeta_f32_ref_3fb3, apply_ImplBeta_f64_ref_0811,
    apply_ImplPoisson_u8_ref_tuple_f64_ref, apply_ImplUniform_u16_ref_tuple_ref, apply_ImplUniform_u32_ref_tuple_ref,
    apply_ImplUniform_u64_ref_tuple_ref, apply_ImplUniform_u8_ref_tuple_ref, apply_ImplUniform_usize_ref_tuple_ref,
    apply_ImplZipf_i16_ref_ac84, apply_ImplZipf_i32_ref_4fd6, apply_ImplZipf_i64_ref_542b, apply_ImplZipf_i8_ref_4cf2,
    apply_ImplZipf_i8_ref_d0f4, apply_ImplZipf_u16_ref_66bf, apply_ImplZipf_u32_ref_48cf, apply_ImplZipf_u64_ref_6721,
    apply_ImplZipf_u8_ref_6314, apply_a7c1, apply_b678, apply_bbfe, apply_c173, apply_c2cb, apply_c89c, apply_d1cb,
    apply_d439, apply_d513, apply_d75d, apply_dde1, apply_defd, apply_e032, apply_e4ee, apply_e7c6, apply_e886,
    apply_e897, apply_ea99, apply_ec87, apply_ecac, apply_ecdd, apply_ef6a, apply_f92f, apply_fa67, apply_fe83,
};
use crate::lib::tuple::tuple;
use crate::src::copies::lib::tuple::{tuple_i32_i32, tuple_u16_u16, tuple_u32_u32, tuple_u32_u32_u32};
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::functional::function_ref::absl_FunctionRef_fn_f86fb;
use crate::test_::unittests::copies::lib::tuple::{
    __Cr_tuple_IntervalClosedClosedTag_i8_i8_8edf5, __Cr_tuple_IntervalClosedClosedTag_i8_i8_c640f,
    __Cr_tuple_IntervalClosedOpenTag_i8_i8_82e83, __Cr_tuple_IntervalClosedOpenTag_i8_i8_dd3cf,
    __Cr_tuple_IntervalOpenClosedTag_i8_i8_0e879, __Cr_tuple_IntervalOpenClosedTag_i8_i8_254b1,
    __Cr_tuple_IntervalOpenOpenTag_i8_i8_0c318, __Cr_tuple_IntervalOpenOpenTag_i8_i8_374aa,
    __Cr_tuple_i8_f64_f64_e6922, __Cr_tuple_i8_f64_f64_eaddd, __Cr_tuple_i8_i8_82b84, __Cr_tuple_i8_i8_a5fd9,
    __Cr_tuple_i8_i8_i8_bdf5c, __Cr_tuple_i8_i8_i8_fa0d4, tuple_164c, tuple_49f2, tuple_6c09, tuple_7017, tuple_7de6,
    tuple_974d, tuple_IntervalClosedClosedTag_f32_f32, tuple_IntervalClosedClosedTag_f64_f64,
    tuple_IntervalClosedClosedTag_i16_i16, tuple_IntervalClosedClosedTag_i32_i32,
    tuple_IntervalClosedClosedTag_i64_i64, tuple_IntervalClosedClosedTag_u16_u16,
    tuple_IntervalClosedClosedTag_u32_u32, tuple_IntervalClosedClosedTag_u64_u64, tuple_IntervalClosedClosedTag_u8_u8,
    tuple_IntervalClosedOpenTag_f32_f32, tuple_IntervalClosedOpenTag_f64_f64, tuple_IntervalClosedOpenTag_i16_i16,
    tuple_IntervalClosedOpenTag_i32_i32, tuple_IntervalClosedOpenTag_i64_i64, tuple_IntervalClosedOpenTag_u16_u16,
    tuple_IntervalClosedOpenTag_u32_u32, tuple_IntervalClosedOpenTag_u64_u64, tuple_IntervalClosedOpenTag_u8_u8,
    tuple_IntervalOpenClosedTag_f32_f32, tuple_IntervalOpenClosedTag_f64_f64, tuple_IntervalOpenClosedTag_i16_i16,
    tuple_IntervalOpenClosedTag_i32_i32, tuple_IntervalOpenClosedTag_i64_i64, tuple_IntervalOpenClosedTag_u16_u16,
    tuple_IntervalOpenClosedTag_u32_u32, tuple_IntervalOpenClosedTag_u64_u64, tuple_IntervalOpenClosedTag_u8_u8,
    tuple_IntervalOpenOpenTag_f32_f32, tuple_IntervalOpenOpenTag_f64_f64, tuple_IntervalOpenOpenTag_i16_i16,
    tuple_IntervalOpenOpenTag_i32_i32, tuple_IntervalOpenOpenTag_i64_i64, tuple_IntervalOpenOpenTag_isize_isize,
    tuple_IntervalOpenOpenTag_u16_u16, tuple_IntervalOpenOpenTag_u32_u32, tuple_IntervalOpenOpenTag_u64_u64,
    tuple_IntervalOpenOpenTag_u8_u8, tuple_IntervalOpenOpenTag_usize_usize, tuple_f32, tuple_f32_f32, tuple_f64,
    tuple_f64_f64, tuple_i16_f64_f64, tuple_i16_i16, tuple_i16_i16_i16, tuple_i32_f64_f64, tuple_i32_i32_i32,
    tuple_i64_f64_f64, tuple_i64_i64, tuple_i64_i64_i64, tuple_isize_f64_f64, tuple_isize_isize,
    tuple_isize_isize_isize, tuple_u16_f64_f64, tuple_u16_u16_u16, tuple_u32_f64_f64, tuple_u64_f64_f64, tuple_u64_u64,
    tuple_u64_u64_u64, tuple_u8_f64_f64, tuple_u8_u8, tuple_u8_u8_u8, tuple_usize_f64_f64, tuple_usize_usize,
    tuple_usize_usize_usize,
};
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::{
    FuzzingMockStream, fuzzing_mock_stream_instruction,
};

// Bernoulli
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
            fuzzing_mock_stream_instruction::kMin => return false,
            fuzzing_mock_stream_instruction::kMax => return true,
            fuzzing_mock_stream_instruction::kMean => return p >= 0.5,
            _ => {}
        }
        (FuzzingMockStream::get_int_value_u8(&raw mut (*this).urbg) & 1) != 0
    }
}

// Beta
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplBeta_f64 {
    pub urbg: FuzzingMockStream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplBeta_f32 {
    pub urbg: FuzzingMockStream,
}

impl ImplBeta_f64 {
    #[inline]
    pub unsafe fn call(this: *mut Self, a: f64, b: f64) -> f64 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return 0.0,
            fuzzing_mock_stream_instruction::kMax => return 1.0,
            fuzzing_mock_stream_instruction::kMean => return a / (a + b),
            _ => {}
        }
        beta_distribution::call_FuzzingMockStream(&mut beta_distribution::new(a, b), &raw mut (*this).urbg)
    }
}

impl ImplBeta_f32 {
    #[inline]
    pub unsafe fn call(this: *mut Self, a: f32, b: f32) -> f32 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return 0.0f64 as f32,
            fuzzing_mock_stream_instruction::kMax => return 1.0f64 as f32,
            fuzzing_mock_stream_instruction::kMean => return a / (a + b),
            _ => {}
        }
        beta_distribution_f32::call_FuzzingMockStream(&mut beta_distribution_f32::new(a, b), &raw mut (*this).urbg)
    }
}

// Exponential
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplExponential_f64 {
    pub urbg: FuzzingMockStream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplExponential_f32 {
    pub urbg: FuzzingMockStream,
}

impl ImplExponential_f64 {
    #[inline]
    pub unsafe fn call(this: *mut Self, lambda: f64) -> f64 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return 0.0,
            fuzzing_mock_stream_instruction::kMean => return 1.0 / lambda,
            fuzzing_mock_stream_instruction::kMax => return f64::MAX,
            fuzzing_mock_stream_instruction::kAlternateVariate => {
                return uniform_real_distribution::call_FuzzingMockStream(
                    &mut uniform_real_distribution::new_f64(0.0, f64::MAX),
                    &raw mut (*this).urbg,
                );
            }
            _ => {}
        }
        exponential_distribution::call_FuzzingMockStream(
            &mut exponential_distribution::new(lambda),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplExponential_f32 {
    #[inline]
    pub unsafe fn call(this: *mut Self, lambda: f32) -> f32 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return 0.0,
            fuzzing_mock_stream_instruction::kMean => return 1.0 / lambda,
            fuzzing_mock_stream_instruction::kMax => return f32::MAX,
            fuzzing_mock_stream_instruction::kAlternateVariate => {
                return uniform_real_distribution_f32::call_FuzzingMockStream(
                    &mut uniform_real_distribution_f32::new(0.0, f32::MAX),
                    &raw mut (*this).urbg,
                );
            }
            _ => {}
        }
        exponential_distribution_f32::call_FuzzingMockStream(
            &mut exponential_distribution_f32::new(lambda),
            &raw mut (*this).urbg,
        )
    }
}

// Gaussian
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplGaussian_f64 {
    pub urbg: FuzzingMockStream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplGaussian_f32 {
    pub urbg: FuzzingMockStream,
}

impl ImplGaussian_f64 {
    #[inline]
    pub unsafe fn call(this: *mut Self, mean: f64, sigma: f64) -> f64 {
        let ten_sigma: f64 = sigma * 1e01;
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return -f64::MAX,
            fuzzing_mock_stream_instruction::kMax => return f64::MAX,
            fuzzing_mock_stream_instruction::kMean => return mean,
            fuzzing_mock_stream_instruction::kAlternateVariate => {
                // this makes unlikely values much more likely.
                return uniform_real_distribution::call_FuzzingMockStream(
                    &mut uniform_real_distribution::new_f64(mean - ten_sigma, mean + ten_sigma),
                    &raw mut (*this).urbg,
                );
            }
            _ => {}
        }
        gaussian_distribution::call_FuzzingMockStream(
            &mut gaussian_distribution::new(mean, sigma),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplGaussian_f32 {
    #[inline]
    pub unsafe fn call(this: *mut Self, mean: f32, sigma: f32) -> f32 {
        let ten_sigma: f32 = sigma * 1e01;
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return -f32::MAX,
            fuzzing_mock_stream_instruction::kMax => return f32::MAX,
            fuzzing_mock_stream_instruction::kMean => return mean,
            fuzzing_mock_stream_instruction::kAlternateVariate => {
                // this makes unlikely values much more likely.
                return uniform_real_distribution_f32::call_FuzzingMockStream(
                    &mut uniform_real_distribution_f32::new(mean - ten_sigma, mean + ten_sigma),
                    &raw mut (*this).urbg,
                );
            }
            _ => {}
        }
        gaussian_distribution_f32::call_FuzzingMockStream(
            &mut gaussian_distribution_f32::new(mean, sigma),
            &raw mut (*this).urbg,
        )
    }
}

// LogUniform
#[repr(C)]
#[derive(Clone, Copy)]
pub struct local_ImplLogUniform_i8_4b059 {
    pub urbg: FuzzingMockStream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplLogUniform_i32 {
    pub urbg: FuzzingMockStream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplLogUniform_i64 {
    pub urbg: FuzzingMockStream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplLogUniform_isize {
    pub urbg: FuzzingMockStream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplLogUniform_i16 {
    pub urbg: FuzzingMockStream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct local_ImplLogUniform_i8_2c175 {
    pub urbg: FuzzingMockStream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplLogUniform_u8 {
    pub urbg: FuzzingMockStream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplLogUniform_u32 {
    pub urbg: FuzzingMockStream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplLogUniform_u64 {
    pub urbg: FuzzingMockStream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplLogUniform_usize {
    pub urbg: FuzzingMockStream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplLogUniform_u16 {
    pub urbg: FuzzingMockStream,
}

impl local_ImplLogUniform_i8_4b059 {
    #[inline]
    pub unsafe fn call(this: *mut Self, a: i8, b: i8, base: i8) -> i8 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return a,
            fuzzing_mock_stream_instruction::kMax => return b,
            fuzzing_mock_stream_instruction::kMean => {
                if a > 0 && b > a {
                    let log_b_over_a = log_f64(b as f64 / a as i32 as f64);
                    return rt::f64_to_i8((b as i32).wrapping_sub(a as i32) as f64 / log_b_over_a);
                }
            }
            fuzzing_mock_stream_instruction::kAlternateVariate => {
                return FuzzingMockStream::internal_get_int_value_in_range_i8_usize_79_ca4e3(
                    &raw mut (*this).urbg,
                    (b as i32).wrapping_sub(a as i32) as usize,
                )
                .wrapping_add(a);
            }
            _ => {}
        }
        absl_log_uniform_int_distribution_i8_b9bb7::call_FuzzingMockStream(
            &mut absl_log_uniform_int_distribution_i8_b9bb7::new(a, b, base),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplLogUniform_i32 {
    #[inline]
    pub unsafe fn call(this: *mut Self, a: i32, b: i32, base: i32) -> i32 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return a,
            fuzzing_mock_stream_instruction::kMax => return b,
            fuzzing_mock_stream_instruction::kMean => {
                if a > 0 && b > a {
                    let log_b_over_a = log_f64(b as f64 / a as f64);
                    return rt::f64_to_i32(b.wrapping_sub(a) as f64 / log_b_over_a);
                }
            }
            fuzzing_mock_stream_instruction::kAlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_i32(&raw mut (*this).urbg, b.wrapping_sub(a) as usize)
                    .wrapping_add(a);
            }
            _ => {}
        }
        log_uniform_int_distribution::call_FuzzingMockStream(
            &mut log_uniform_int_distribution::new(a, b, base),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplLogUniform_i64 {
    #[inline]
    pub unsafe fn call(this: *mut Self, a: i64, b: i64, base: i64) -> i64 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return a,
            fuzzing_mock_stream_instruction::kMax => return b,
            fuzzing_mock_stream_instruction::kMean => {
                if a > 0 && b > a {
                    let log_b_over_a = log_f64(b as f64 / a as f64);
                    return rt::f64_to_i64(b.wrapping_sub(a) as f64 / log_b_over_a);
                }
            }
            fuzzing_mock_stream_instruction::kAlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_i64(&raw mut (*this).urbg, b.wrapping_sub(a) as usize)
                    .wrapping_add(a);
            }
            _ => {}
        }
        log_uniform_int_distribution_i64::call_FuzzingMockStream(
            &mut log_uniform_int_distribution_i64::new(a, b, base),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplLogUniform_isize {
    #[inline]
    pub unsafe fn call(this: *mut Self, a: isize, b: isize, base: isize) -> isize {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return a,
            fuzzing_mock_stream_instruction::kMax => return b,
            fuzzing_mock_stream_instruction::kMean => {
                if a > 0 && b > a {
                    let log_b_over_a = log_f64(b as f64 / a as f64);
                    return rt::f64_to_isize(b.wrapping_sub(a) as f64 / log_b_over_a);
                }
            }
            fuzzing_mock_stream_instruction::kAlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_isize(
                    &raw mut (*this).urbg,
                    b.wrapping_sub(a) as usize,
                )
                .wrapping_add(a);
            }
            _ => {}
        }
        log_uniform_int_distribution_isize::call_FuzzingMockStream(
            &mut log_uniform_int_distribution_isize::new(a, b, base),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplLogUniform_i16 {
    #[inline]
    pub unsafe fn call(this: *mut Self, a: i16, b: i16, base: i16) -> i16 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return a,
            fuzzing_mock_stream_instruction::kMax => return b,
            fuzzing_mock_stream_instruction::kMean => {
                if a > 0 && b > a {
                    let log_b_over_a = log_f64(b as f64 / a as i32 as f64);
                    return rt::f64_to_i16((b as i32).wrapping_sub(a as i32) as f64 / log_b_over_a);
                }
            }
            fuzzing_mock_stream_instruction::kAlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_i16(
                    &raw mut (*this).urbg,
                    (b as i32).wrapping_sub(a as i32) as usize,
                )
                .wrapping_add(a);
            }
            _ => {}
        }
        log_uniform_int_distribution_i16::call_FuzzingMockStream(
            &mut log_uniform_int_distribution_i16::new(a, b, base),
            &raw mut (*this).urbg,
        )
    }
}

impl local_ImplLogUniform_i8_2c175 {
    #[inline]
    pub unsafe fn call(this: *mut Self, a: i8, b: i8, base: i8) -> i8 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return a,
            fuzzing_mock_stream_instruction::kMax => return b,
            fuzzing_mock_stream_instruction::kMean => {
                if a > 0 && b > a {
                    let log_b_over_a = log_f64(b as f64 / a as i32 as f64);
                    return rt::f64_to_i8((b as i32).wrapping_sub(a as i32) as f64 / log_b_over_a);
                }
            }
            fuzzing_mock_stream_instruction::kAlternateVariate => {
                return FuzzingMockStream::internal_get_int_value_in_range_i8_usize_79_823f1(
                    &raw mut (*this).urbg,
                    (b as i32).wrapping_sub(a as i32) as usize,
                )
                .wrapping_add(a);
            }
            _ => {}
        }
        absl_log_uniform_int_distribution_i8_58397::call_FuzzingMockStream(
            &mut absl_log_uniform_int_distribution_i8_58397::new(a, b, base),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplLogUniform_u8 {
    #[inline]
    pub unsafe fn call(this: *mut Self, a: u8, b: u8, base: u8) -> u8 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return a,
            fuzzing_mock_stream_instruction::kMax => return b,
            fuzzing_mock_stream_instruction::kMean => {
                if a > 0 && b > a {
                    let log_b_over_a = log_f64(b as f64 / a as i32 as f64);
                    return rt::f64_to_u8((b as i32).wrapping_sub(a as i32) as f64 / log_b_over_a);
                }
            }
            fuzzing_mock_stream_instruction::kAlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_u8(
                    &raw mut (*this).urbg,
                    (b as i32).wrapping_sub(a as i32) as usize,
                )
                .wrapping_add(a);
            }
            _ => {}
        }
        log_uniform_int_distribution_u8::call_FuzzingMockStream(
            &mut log_uniform_int_distribution_u8::new(a, b, base),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplLogUniform_u32 {
    #[inline]
    pub unsafe fn call(this: *mut Self, a: u32, b: u32, base: u32) -> u32 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return a,
            fuzzing_mock_stream_instruction::kMax => return b,
            fuzzing_mock_stream_instruction::kMean => {
                if a > 0 && b > a {
                    let log_b_over_a = log_f64(b as f64 / a as f64);
                    return rt::f64_to_u32(b.wrapping_sub(a) as f64 / log_b_over_a);
                }
            }
            fuzzing_mock_stream_instruction::kAlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_u32(&raw mut (*this).urbg, b.wrapping_sub(a) as usize)
                    .wrapping_add(a);
            }
            _ => {}
        }
        log_uniform_int_distribution_u32::call_FuzzingMockStream(
            &mut log_uniform_int_distribution_u32::new(a, b, base),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplLogUniform_u64 {
    #[inline]
    pub unsafe fn call(this: *mut Self, a: u64, b: u64, base: u64) -> u64 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return a,
            fuzzing_mock_stream_instruction::kMax => return b,
            fuzzing_mock_stream_instruction::kMean => {
                if a > 0 && b > a {
                    let log_b_over_a = log_f64(b as f64 / a as f64);
                    return rt::f64_to_u64(b.wrapping_sub(a) as f64 / log_b_over_a);
                }
            }
            fuzzing_mock_stream_instruction::kAlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_u64(&raw mut (*this).urbg, b.wrapping_sub(a) as usize)
                    .wrapping_add(a);
            }
            _ => {}
        }
        log_uniform_int_distribution_u64::call_FuzzingMockStream(
            &mut log_uniform_int_distribution_u64::new(a, b, base),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplLogUniform_usize {
    #[inline]
    pub unsafe fn call(this: *mut Self, a: usize, b: usize, base: usize) -> usize {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return a,
            fuzzing_mock_stream_instruction::kMax => return b,
            fuzzing_mock_stream_instruction::kMean => {
                if a > 0 && b > a {
                    let log_b_over_a = log_f64(b as f64 / a as f64);
                    return rt::f64_to_usize(b.wrapping_sub(a) as f64 / log_b_over_a);
                }
            }
            fuzzing_mock_stream_instruction::kAlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_usize(&raw mut (*this).urbg, b.wrapping_sub(a))
                    .wrapping_add(a);
            }
            _ => {}
        }
        log_uniform_int_distribution_usize::call_FuzzingMockStream(
            &mut log_uniform_int_distribution_usize::new(a, b, base),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplLogUniform_u16 {
    #[inline]
    pub unsafe fn call(this: *mut Self, a: u16, b: u16, base: u16) -> u16 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return a,
            fuzzing_mock_stream_instruction::kMax => return b,
            fuzzing_mock_stream_instruction::kMean => {
                if a > 0 && b > a {
                    let log_b_over_a = log_f64(b as f64 / a as i32 as f64);
                    return rt::f64_to_u16((b as i32).wrapping_sub(a as i32) as f64 / log_b_over_a);
                }
            }
            fuzzing_mock_stream_instruction::kAlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_u16(
                    &raw mut (*this).urbg,
                    (b as i32).wrapping_sub(a as i32) as usize,
                )
                .wrapping_add(a);
            }
            _ => {}
        }
        log_uniform_int_distribution_u16::call_FuzzingMockStream(
            &mut log_uniform_int_distribution_u16::new(a, b, base),
            &raw mut (*this).urbg,
        )
    }
}

// Poisson
#[repr(C)]
#[derive(Clone, Copy)]
pub struct local_ImplPoisson_i8_ca684 {
    pub urbg: FuzzingMockStream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplPoisson_i32 {
    pub urbg: FuzzingMockStream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplPoisson_i64 {
    pub urbg: FuzzingMockStream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplPoisson_isize {
    pub urbg: FuzzingMockStream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplPoisson_i16 {
    pub urbg: FuzzingMockStream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct local_ImplPoisson_i8_6c566 {
    pub urbg: FuzzingMockStream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplPoisson_u8 {
    pub urbg: FuzzingMockStream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplPoisson_u32 {
    pub urbg: FuzzingMockStream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplPoisson_u64 {
    pub urbg: FuzzingMockStream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplPoisson_usize {
    pub urbg: FuzzingMockStream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplPoisson_u16 {
    pub urbg: FuzzingMockStream,
}

impl local_ImplPoisson_i8_ca684 {
    #[inline]
    pub unsafe fn call(this: *mut Self, lambda: f64) -> i8 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return 0,
            fuzzing_mock_stream_instruction::kMax => return i8::MAX,
            fuzzing_mock_stream_instruction::kMean => return rt::f64_to_i8(lambda),
            fuzzing_mock_stream_instruction::kAlternateVariate => {
                return FuzzingMockStream::internal_get_int_value_in_range_i8_usize_79_ca4e3(
                    &raw mut (*this).urbg,
                    i8::MAX as usize,
                );
            }
            _ => {}
        }
        absl_poisson_distribution_i8_16ec9::call_FuzzingMockStream(
            &mut absl_poisson_distribution_i8_16ec9::new(lambda),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplPoisson_i32 {
    #[inline]
    pub unsafe fn call(this: *mut Self, lambda: f64) -> i32 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return 0,
            fuzzing_mock_stream_instruction::kMax => return i32::MAX,
            fuzzing_mock_stream_instruction::kMean => return rt::f64_to_i32(lambda),
            fuzzing_mock_stream_instruction::kAlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_i32(&raw mut (*this).urbg, i32::MAX as usize);
            }
            _ => {}
        }
        poisson_distribution::call_FuzzingMockStream(&mut poisson_distribution::new(lambda), &raw mut (*this).urbg)
    }
}

impl ImplPoisson_i64 {
    #[inline]
    pub unsafe fn call(this: *mut Self, lambda: f64) -> i64 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return 0,
            fuzzing_mock_stream_instruction::kMax => return i64::MAX,
            fuzzing_mock_stream_instruction::kMean => return rt::f64_to_i64(lambda),
            fuzzing_mock_stream_instruction::kAlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_i64(&raw mut (*this).urbg, i64::MAX as usize);
            }
            _ => {}
        }
        poisson_distribution_i64::call_FuzzingMockStream(
            &mut poisson_distribution_i64::new(lambda),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplPoisson_isize {
    #[inline]
    pub unsafe fn call(this: *mut Self, lambda: f64) -> isize {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return 0,
            fuzzing_mock_stream_instruction::kMax => return isize::MAX,
            fuzzing_mock_stream_instruction::kMean => return rt::f64_to_isize(lambda),
            fuzzing_mock_stream_instruction::kAlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_isize(&raw mut (*this).urbg, isize::MAX as usize);
            }
            _ => {}
        }
        poisson_distribution_isize::call_FuzzingMockStream(
            &mut poisson_distribution_isize::new(lambda),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplPoisson_i16 {
    #[inline]
    pub unsafe fn call(this: *mut Self, lambda: f64) -> i16 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return 0,
            fuzzing_mock_stream_instruction::kMax => return i16::MAX,
            fuzzing_mock_stream_instruction::kMean => return rt::f64_to_i16(lambda),
            fuzzing_mock_stream_instruction::kAlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_i16(&raw mut (*this).urbg, i16::MAX as usize);
            }
            _ => {}
        }
        poisson_distribution_i16::call_FuzzingMockStream(
            &mut poisson_distribution_i16::new(lambda),
            &raw mut (*this).urbg,
        )
    }
}

impl local_ImplPoisson_i8_6c566 {
    #[inline]
    pub unsafe fn call(this: *mut Self, lambda: f64) -> i8 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return 0,
            fuzzing_mock_stream_instruction::kMax => return i8::MAX,
            fuzzing_mock_stream_instruction::kMean => return rt::f64_to_i8(lambda),
            fuzzing_mock_stream_instruction::kAlternateVariate => {
                return FuzzingMockStream::internal_get_int_value_in_range_i8_usize_79_823f1(
                    &raw mut (*this).urbg,
                    i8::MAX as usize,
                );
            }
            _ => {}
        }
        absl_poisson_distribution_i8_2c833::call_FuzzingMockStream(
            &mut absl_poisson_distribution_i8_2c833::new(lambda),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplPoisson_u8 {
    #[inline]
    pub unsafe fn call(this: *mut Self, lambda: f64) -> u8 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return 0,
            fuzzing_mock_stream_instruction::kMax => return u8::MAX,
            fuzzing_mock_stream_instruction::kMean => return rt::f64_to_u8(lambda),
            fuzzing_mock_stream_instruction::kAlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_u8(&raw mut (*this).urbg, u8::MAX as usize);
            }
            _ => {}
        }
        poisson_distribution_u8::call_FuzzingMockStream(
            &mut poisson_distribution_u8::new(lambda),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplPoisson_u32 {
    #[inline]
    pub unsafe fn call(this: *mut Self, lambda: f64) -> u32 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return 0,
            fuzzing_mock_stream_instruction::kMax => return u32::MAX,
            fuzzing_mock_stream_instruction::kMean => return rt::f64_to_u32(lambda),
            fuzzing_mock_stream_instruction::kAlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_u32(&raw mut (*this).urbg, u32::MAX as usize);
            }
            _ => {}
        }
        poisson_distribution_u32::call_FuzzingMockStream(
            &mut poisson_distribution_u32::new(lambda),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplPoisson_u64 {
    #[inline]
    pub unsafe fn call(this: *mut Self, lambda: f64) -> u64 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return 0,
            fuzzing_mock_stream_instruction::kMax => return u64::MAX,
            fuzzing_mock_stream_instruction::kMean => return rt::f64_to_u64(lambda),
            fuzzing_mock_stream_instruction::kAlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_u64(&raw mut (*this).urbg, u64::MAX as usize);
            }
            _ => {}
        }
        poisson_distribution_u64::call_FuzzingMockStream(
            &mut poisson_distribution_u64::new(lambda),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplPoisson_usize {
    #[inline]
    pub unsafe fn call(this: *mut Self, lambda: f64) -> usize {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return 0,
            fuzzing_mock_stream_instruction::kMax => return usize::MAX,
            fuzzing_mock_stream_instruction::kMean => return rt::f64_to_usize(lambda),
            fuzzing_mock_stream_instruction::kAlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_usize(&raw mut (*this).urbg, usize::MAX);
            }
            _ => {}
        }
        poisson_distribution_usize::call_FuzzingMockStream(
            &mut poisson_distribution_usize::new(lambda),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplPoisson_u16 {
    #[inline]
    pub unsafe fn call(this: *mut Self, lambda: f64) -> u16 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return 0,
            fuzzing_mock_stream_instruction::kMax => return u16::MAX,
            fuzzing_mock_stream_instruction::kMean => return rt::f64_to_u16(lambda),
            fuzzing_mock_stream_instruction::kAlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_u16(&raw mut (*this).urbg, u16::MAX as usize);
            }
            _ => {}
        }
        poisson_distribution_u16::call_FuzzingMockStream(
            &mut poisson_distribution_u16::new(lambda),
            &raw mut (*this).urbg,
        )
    }
}

// Zipf
#[repr(C)]
#[derive(Clone, Copy)]
pub struct local_ImplZipf_i8_42dd0 {
    pub urbg: FuzzingMockStream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplZipf_i32 {
    pub urbg: FuzzingMockStream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplZipf_i64 {
    pub urbg: FuzzingMockStream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplZipf_isize {
    pub urbg: FuzzingMockStream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplZipf_i16 {
    pub urbg: FuzzingMockStream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct local_ImplZipf_i8_9241f {
    pub urbg: FuzzingMockStream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplZipf_u8 {
    pub urbg: FuzzingMockStream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplZipf_u32 {
    pub urbg: FuzzingMockStream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplZipf_u64 {
    pub urbg: FuzzingMockStream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplZipf_usize {
    pub urbg: FuzzingMockStream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplZipf_u16 {
    pub urbg: FuzzingMockStream,
}

impl local_ImplZipf_i8_42dd0 {
    #[inline]
    pub unsafe fn call(this: *mut Self, k: i8, q: f64, v: f64) -> i8 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return 0,
            fuzzing_mock_stream_instruction::kMax => return k,
            fuzzing_mock_stream_instruction::kAlternateVariate => {
                return FuzzingMockStream::internal_get_int_value_in_range_i8_usize_79_ca4e3(
                    &raw mut (*this).urbg,
                    k as usize,
                );
            }
            _ => {}
        }
        absl_zipf_distribution_i8_81e46::call_FuzzingMockStream(
            &mut absl_zipf_distribution_i8_81e46::new(k, q, v),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplZipf_i32 {
    #[inline]
    pub unsafe fn call(this: *mut Self, k: i32, q: f64, v: f64) -> i32 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return 0,
            fuzzing_mock_stream_instruction::kMax => return k,
            fuzzing_mock_stream_instruction::kAlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_i32(&raw mut (*this).urbg, k as usize);
            }
            _ => {}
        }
        zipf_distribution::call_FuzzingMockStream(&mut zipf_distribution::new(k, q, v), &raw mut (*this).urbg)
    }
}

impl ImplZipf_i64 {
    #[inline]
    pub unsafe fn call(this: *mut Self, k: i64, q: f64, v: f64) -> i64 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return 0,
            fuzzing_mock_stream_instruction::kMax => return k,
            fuzzing_mock_stream_instruction::kAlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_i64(&raw mut (*this).urbg, k as usize);
            }
            _ => {}
        }
        zipf_distribution_i64::call_FuzzingMockStream(&mut zipf_distribution_i64::new(k, q, v), &raw mut (*this).urbg)
    }
}

impl ImplZipf_isize {
    #[inline]
    pub unsafe fn call(this: *mut Self, k: isize, q: f64, v: f64) -> isize {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return 0,
            fuzzing_mock_stream_instruction::kMax => return k,
            fuzzing_mock_stream_instruction::kAlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_isize(&raw mut (*this).urbg, k as usize);
            }
            _ => {}
        }
        zipf_distribution_isize::call_FuzzingMockStream(
            &mut zipf_distribution_isize::new(k, q, v),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplZipf_i16 {
    #[inline]
    pub unsafe fn call(this: *mut Self, k: i16, q: f64, v: f64) -> i16 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return 0,
            fuzzing_mock_stream_instruction::kMax => return k,
            fuzzing_mock_stream_instruction::kAlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_i16(&raw mut (*this).urbg, k as usize);
            }
            _ => {}
        }
        zipf_distribution_i16::call_FuzzingMockStream(&mut zipf_distribution_i16::new(k, q, v), &raw mut (*this).urbg)
    }
}

impl local_ImplZipf_i8_9241f {
    #[inline]
    pub unsafe fn call(this: *mut Self, k: i8, q: f64, v: f64) -> i8 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return 0,
            fuzzing_mock_stream_instruction::kMax => return k,
            fuzzing_mock_stream_instruction::kAlternateVariate => {
                return FuzzingMockStream::internal_get_int_value_in_range_i8_usize_79_823f1(
                    &raw mut (*this).urbg,
                    k as usize,
                );
            }
            _ => {}
        }
        absl_zipf_distribution_i8_ea204::call_FuzzingMockStream(
            &mut absl_zipf_distribution_i8_ea204::new(k, q, v),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplZipf_u8 {
    #[inline]
    pub unsafe fn call(this: *mut Self, k: u8, q: f64, v: f64) -> u8 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return 0,
            fuzzing_mock_stream_instruction::kMax => return k,
            fuzzing_mock_stream_instruction::kAlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_u8(&raw mut (*this).urbg, k as usize);
            }
            _ => {}
        }
        zipf_distribution_u8::call_FuzzingMockStream(&mut zipf_distribution_u8::new(k, q, v), &raw mut (*this).urbg)
    }
}

impl ImplZipf_u32 {
    #[inline]
    pub unsafe fn call(this: *mut Self, k: u32, q: f64, v: f64) -> u32 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return 0,
            fuzzing_mock_stream_instruction::kMax => return k,
            fuzzing_mock_stream_instruction::kAlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_u32(&raw mut (*this).urbg, k as usize);
            }
            _ => {}
        }
        zipf_distribution_u32::call_FuzzingMockStream(&mut zipf_distribution_u32::new(k, q, v), &raw mut (*this).urbg)
    }
}

impl ImplZipf_u64 {
    #[inline]
    pub unsafe fn call(this: *mut Self, k: u64, q: f64, v: f64) -> u64 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return 0,
            fuzzing_mock_stream_instruction::kMax => return k,
            fuzzing_mock_stream_instruction::kAlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_u64(&raw mut (*this).urbg, k as usize);
            }
            _ => {}
        }
        zipf_distribution_u64::call_FuzzingMockStream(&mut zipf_distribution_u64::new(k, q, v), &raw mut (*this).urbg)
    }
}

impl ImplZipf_usize {
    #[inline]
    pub unsafe fn call(this: *mut Self, k: usize, q: f64, v: f64) -> usize {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return 0,
            fuzzing_mock_stream_instruction::kMax => return k,
            fuzzing_mock_stream_instruction::kAlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_usize(&raw mut (*this).urbg, k);
            }
            _ => {}
        }
        zipf_distribution_usize::call_FuzzingMockStream(
            &mut zipf_distribution_usize::new(k, q, v),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplZipf_u16 {
    #[inline]
    pub unsafe fn call(this: *mut Self, k: u16, q: f64, v: f64) -> u16 {
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return 0,
            fuzzing_mock_stream_instruction::kMax => return k,
            fuzzing_mock_stream_instruction::kAlternateVariate => {
                return FuzzingMockStream::get_int_value_in_range_u16(&raw mut (*this).urbg, k as usize);
            }
            _ => {}
        }
        zipf_distribution_u16::call_FuzzingMockStream(&mut zipf_distribution_u16::new(k, q, v), &raw mut (*this).urbg)
    }
}

// Uniform
#[repr(C)]
#[derive(Clone, Copy)]
pub struct local_ImplUniform_i8_cb550 {
    pub urbg: FuzzingMockStream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplUniform_f64 {
    pub urbg: FuzzingMockStream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplUniform_f32 {
    pub urbg: FuzzingMockStream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplUniform_i32 {
    pub urbg: FuzzingMockStream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplUniform_i64 {
    pub urbg: FuzzingMockStream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplUniform_isize {
    pub urbg: FuzzingMockStream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplUniform_i16 {
    pub urbg: FuzzingMockStream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct local_ImplUniform_i8_e4ff7 {
    pub urbg: FuzzingMockStream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplUniform_u8 {
    pub urbg: FuzzingMockStream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplUniform_u32 {
    pub urbg: FuzzingMockStream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplUniform_u64 {
    pub urbg: FuzzingMockStream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplUniform_usize {
    pub urbg: FuzzingMockStream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplUniform_u16 {
    pub urbg: FuzzingMockStream,
}

impl local_ImplUniform_i8_cb550 {
    #[inline]
    pub unsafe fn call_IntervalClosedClosedTag(this: *mut Self, p1: IntervalClosedClosedTag, min: i8, max: i8) -> i8 {
        // Only int-typed calls should reach here.
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return min,
            fuzzing_mock_stream_instruction::kMax => return max,
            fuzzing_mock_stream_instruction::kMean => {
                return min.wrapping_add(((max as i32).wrapping_sub(min as i32) / 2) as i8);
            }
            fuzzing_mock_stream_instruction::kAlternateVariate => {
                // This is non-uniform, but it consumes fewer bytes from data stream.
                return min.wrapping_add(FuzzingMockStream::internal_get_int_value_in_range_i8_usize_79_ca4e3(
                    &raw mut (*this).urbg,
                    (max as usize).wrapping_sub(min as usize),
                ));
            }
            _ => {}
        }
        // Fallback to absl::uniform_int_distribution.
        absl_uniform_int_distribution_i8_e3019::call_FuzzingMockStream(
            &mut absl_uniform_int_distribution_i8_e3019::new(min, max),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplUniform_f64 {
    #[inline]
    pub unsafe fn call_IntervalClosedClosedTag(
        this: *mut Self,
        p1: IntervalClosedClosedTag,
        min: f64,
        max: f64,
    ) -> f64 {
        Self::call_IntervalClosedOpenTag(
            this,
            IntervalClosedOpen,
            min,
            nexttoward(max, rt::same_bytes(rt::f80_from_f64(f64::MAX))),
        )
    }
}

impl ImplUniform_f32 {
    #[inline]
    pub unsafe fn call_IntervalClosedClosedTag(
        this: *mut Self,
        p1: IntervalClosedClosedTag,
        min: f32,
        max: f32,
    ) -> f32 {
        Self::call_IntervalClosedOpenTag(
            this,
            IntervalClosedOpen,
            min,
            crate::lib::__math::rounding_functions::nexttoward(max, rt::f80_from_f64(f32::MAX as f64)),
        )
    }
}

impl ImplUniform_i32 {
    #[inline]
    pub unsafe fn call_IntervalClosedClosedTag(
        this: *mut Self,
        p1: IntervalClosedClosedTag,
        min: i32,
        max: i32,
    ) -> i32 {
        // Only int-typed calls should reach here.
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return min,
            fuzzing_mock_stream_instruction::kMax => return max,
            fuzzing_mock_stream_instruction::kMean => return min.wrapping_add(max.wrapping_sub(min) / 2),
            fuzzing_mock_stream_instruction::kAlternateVariate => {
                // This is non-uniform, but it consumes fewer bytes from data stream.
                return min.wrapping_add(FuzzingMockStream::get_int_value_in_range_i32(
                    &raw mut (*this).urbg,
                    (max as usize).wrapping_sub(min as usize),
                ));
            }
            _ => {}
        }
        // Fallback to absl::uniform_int_distribution.
        uniform_int_distribution::call_FuzzingMockStream(
            &mut uniform_int_distribution::new(min, max),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplUniform_i64 {
    #[inline]
    pub unsafe fn call_IntervalClosedClosedTag(
        this: *mut Self,
        p1: IntervalClosedClosedTag,
        min: i64,
        max: i64,
    ) -> i64 {
        // Only int-typed calls should reach here.
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return min,
            fuzzing_mock_stream_instruction::kMax => return max,
            fuzzing_mock_stream_instruction::kMean => return min.wrapping_add(max.wrapping_sub(min) / 2),
            fuzzing_mock_stream_instruction::kAlternateVariate => {
                // This is non-uniform, but it consumes fewer bytes from data stream.
                return min.wrapping_add(FuzzingMockStream::get_int_value_in_range_i64(
                    &raw mut (*this).urbg,
                    (max as usize).wrapping_sub(min as usize),
                ));
            }
            _ => {}
        }
        // Fallback to absl::uniform_int_distribution.
        uniform_int_distribution_i64::call_FuzzingMockStream(
            &mut uniform_int_distribution_i64::new(min, max),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplUniform_isize {
    #[inline]
    pub unsafe fn call_IntervalClosedClosedTag(
        this: *mut Self,
        p1: IntervalClosedClosedTag,
        min: isize,
        max: isize,
    ) -> isize {
        // Only int-typed calls should reach here.
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return min,
            fuzzing_mock_stream_instruction::kMax => return max,
            fuzzing_mock_stream_instruction::kMean => return min.wrapping_add(max.wrapping_sub(min) / 2),
            fuzzing_mock_stream_instruction::kAlternateVariate => {
                // This is non-uniform, but it consumes fewer bytes from data stream.
                return min.wrapping_add(FuzzingMockStream::get_int_value_in_range_isize(
                    &raw mut (*this).urbg,
                    (max as usize).wrapping_sub(min as usize),
                ));
            }
            _ => {}
        }
        // Fallback to absl::uniform_int_distribution.
        uniform_int_distribution_isize::call_FuzzingMockStream(
            &mut uniform_int_distribution_isize::new(min, max),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplUniform_i16 {
    #[inline]
    pub unsafe fn call_IntervalClosedClosedTag(
        this: *mut Self,
        p1: IntervalClosedClosedTag,
        min: i16,
        max: i16,
    ) -> i16 {
        // Only int-typed calls should reach here.
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return min,
            fuzzing_mock_stream_instruction::kMax => return max,
            fuzzing_mock_stream_instruction::kMean => {
                return min.wrapping_add(((max as i32).wrapping_sub(min as i32) / 2) as i16);
            }
            fuzzing_mock_stream_instruction::kAlternateVariate => {
                // This is non-uniform, but it consumes fewer bytes from data stream.
                return min.wrapping_add(FuzzingMockStream::get_int_value_in_range_i16(
                    &raw mut (*this).urbg,
                    (max as usize).wrapping_sub(min as usize),
                ));
            }
            _ => {}
        }
        // Fallback to absl::uniform_int_distribution.
        uniform_int_distribution_i16::call_FuzzingMockStream(
            &mut uniform_int_distribution_i16::new(min, max),
            &raw mut (*this).urbg,
        )
    }
}

impl local_ImplUniform_i8_e4ff7 {
    #[inline]
    pub unsafe fn call_IntervalClosedClosedTag(this: *mut Self, p1: IntervalClosedClosedTag, min: i8, max: i8) -> i8 {
        // Only int-typed calls should reach here.
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return min,
            fuzzing_mock_stream_instruction::kMax => return max,
            fuzzing_mock_stream_instruction::kMean => {
                return min.wrapping_add(((max as i32).wrapping_sub(min as i32) / 2) as i8);
            }
            fuzzing_mock_stream_instruction::kAlternateVariate => {
                // This is non-uniform, but it consumes fewer bytes from data stream.
                return min.wrapping_add(FuzzingMockStream::internal_get_int_value_in_range_i8_usize_79_823f1(
                    &raw mut (*this).urbg,
                    (max as usize).wrapping_sub(min as usize),
                ));
            }
            _ => {}
        }
        // Fallback to absl::uniform_int_distribution.
        absl_uniform_int_distribution_i8_03651::call_FuzzingMockStream(
            &mut absl_uniform_int_distribution_i8_03651::new(min, max),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplUniform_u8 {
    #[inline]
    pub unsafe fn call_IntervalClosedClosedTag(this: *mut Self, p1: IntervalClosedClosedTag, min: u8, max: u8) -> u8 {
        // Only int-typed calls should reach here.
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return min,
            fuzzing_mock_stream_instruction::kMax => return max,
            fuzzing_mock_stream_instruction::kMean => {
                return min.wrapping_add(((max as i32).wrapping_sub(min as i32) / 2) as u8);
            }
            fuzzing_mock_stream_instruction::kAlternateVariate => {
                // This is non-uniform, but it consumes fewer bytes from data stream.
                return min.wrapping_add(FuzzingMockStream::get_int_value_in_range_u8(
                    &raw mut (*this).urbg,
                    (max as usize).wrapping_sub(min as usize),
                ));
            }
            _ => {}
        }
        // Fallback to absl::uniform_int_distribution.
        uniform_int_distribution_u8::call_FuzzingMockStream(
            &mut uniform_int_distribution_u8::new(min, max),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplUniform_u32 {
    #[inline]
    pub unsafe fn call_IntervalClosedClosedTag(
        this: *mut Self,
        p1: IntervalClosedClosedTag,
        min: u32,
        max: u32,
    ) -> u32 {
        // Only int-typed calls should reach here.
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return min,
            fuzzing_mock_stream_instruction::kMax => return max,
            fuzzing_mock_stream_instruction::kMean => return min.wrapping_add(max.wrapping_sub(min) / 2),
            fuzzing_mock_stream_instruction::kAlternateVariate => {
                // This is non-uniform, but it consumes fewer bytes from data stream.
                return min.wrapping_add(FuzzingMockStream::get_int_value_in_range_u32(
                    &raw mut (*this).urbg,
                    (max as usize).wrapping_sub(min as usize),
                ));
            }
            _ => {}
        }
        // Fallback to absl::uniform_int_distribution.
        uniform_int_distribution_u32::call_FuzzingMockStream(
            &mut uniform_int_distribution_u32::new(min, max),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplUniform_u64 {
    #[inline]
    pub unsafe fn call_IntervalClosedClosedTag(
        this: *mut Self,
        p1: IntervalClosedClosedTag,
        min: u64,
        max: u64,
    ) -> u64 {
        // Only int-typed calls should reach here.
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return min,
            fuzzing_mock_stream_instruction::kMax => return max,
            fuzzing_mock_stream_instruction::kMean => return min.wrapping_add(max.wrapping_sub(min) / 2),
            fuzzing_mock_stream_instruction::kAlternateVariate => {
                // This is non-uniform, but it consumes fewer bytes from data stream.
                return min.wrapping_add(FuzzingMockStream::get_int_value_in_range_u64(
                    &raw mut (*this).urbg,
                    (max as usize).wrapping_sub(min as usize),
                ));
            }
            _ => {}
        }
        // Fallback to absl::uniform_int_distribution.
        uniform_int_distribution_u64::call_FuzzingMockStream(
            &mut uniform_int_distribution_u64::new(min, max),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplUniform_usize {
    #[inline]
    pub unsafe fn call_IntervalClosedClosedTag(
        this: *mut Self,
        p1: IntervalClosedClosedTag,
        min: usize,
        max: usize,
    ) -> usize {
        // Only int-typed calls should reach here.
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return min,
            fuzzing_mock_stream_instruction::kMax => return max,
            fuzzing_mock_stream_instruction::kMean => return min.wrapping_add(max.wrapping_sub(min) / 2),
            fuzzing_mock_stream_instruction::kAlternateVariate => {
                // This is non-uniform, but it consumes fewer bytes from data stream.
                return min.wrapping_add(FuzzingMockStream::get_int_value_in_range_usize(
                    &raw mut (*this).urbg,
                    max.wrapping_sub(min),
                ));
            }
            _ => {}
        }
        // Fallback to absl::uniform_int_distribution.
        uniform_int_distribution_usize::call_FuzzingMockStream(
            &mut uniform_int_distribution_usize::new(min, max),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplUniform_u16 {
    #[inline]
    pub unsafe fn call_IntervalClosedClosedTag(
        this: *mut Self,
        p1: IntervalClosedClosedTag,
        min: u16,
        max: u16,
    ) -> u16 {
        // Only int-typed calls should reach here.
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return min,
            fuzzing_mock_stream_instruction::kMax => return max,
            fuzzing_mock_stream_instruction::kMean => {
                return min.wrapping_add(((max as i32).wrapping_sub(min as i32) / 2) as u16);
            }
            fuzzing_mock_stream_instruction::kAlternateVariate => {
                // This is non-uniform, but it consumes fewer bytes from data stream.
                return min.wrapping_add(FuzzingMockStream::get_int_value_in_range_u16(
                    &raw mut (*this).urbg,
                    (max as usize).wrapping_sub(min as usize),
                ));
            }
            _ => {}
        }
        // Fallback to absl::uniform_int_distribution.
        uniform_int_distribution_u16::call_FuzzingMockStream(
            &mut uniform_int_distribution_u16::new(min, max),
            &raw mut (*this).urbg,
        )
    }
}

impl local_ImplUniform_i8_cb550 {
    #[inline]
    pub unsafe fn call_IntervalClosedOpenTag(this: *mut Self, p1: IntervalClosedOpenTag, min: i8, max: i8) -> i8 {
        Self::call_IntervalClosedClosedTag(this, IntervalClosedClosed, min, max.wrapping_sub(1))
    }
}

impl ImplUniform_f64 {
    #[inline]
    pub unsafe fn call_IntervalClosedOpenTag(this: *mut Self, p1: IntervalClosedOpenTag, min: f64, max: f64) -> f64 {
        // Only real-typed calls should reach here.
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return min,
            fuzzing_mock_stream_instruction::kMax => {
                return nexttoward(max, rt::same_bytes(rt::f80_from_f64(f64::MIN_POSITIVE)));
            }
            fuzzing_mock_stream_instruction::kMean => return min + (max - min) / 2.0,
            _ => {}
        }
        uniform_real_distribution::call_FuzzingMockStream(
            &mut uniform_real_distribution::new_f64(min, max),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplUniform_f32 {
    #[inline]
    pub unsafe fn call_IntervalClosedOpenTag(this: *mut Self, p1: IntervalClosedOpenTag, min: f32, max: f32) -> f32 {
        // Only real-typed calls should reach here.
        match FuzzingMockStream::instruction(&raw mut (*this).urbg) {
            fuzzing_mock_stream_instruction::kMin => return min,
            fuzzing_mock_stream_instruction::kMax => {
                return crate::lib::__math::rounding_functions::nexttoward(
                    max,
                    rt::f80_from_f64(f32::MIN_POSITIVE as f64),
                );
            }
            fuzzing_mock_stream_instruction::kMean => return min + (max - min) / 2.0,
            _ => {}
        }
        uniform_real_distribution_f32::call_FuzzingMockStream(
            &mut uniform_real_distribution_f32::new(min, max),
            &raw mut (*this).urbg,
        )
    }
}

impl ImplUniform_i32 {
    #[inline]
    pub unsafe fn call_IntervalClosedOpenTag(this: *mut Self, p1: IntervalClosedOpenTag, min: i32, max: i32) -> i32 {
        Self::call_IntervalClosedClosedTag(this, IntervalClosedClosed, min, max.wrapping_sub(1))
    }
}

impl ImplUniform_i64 {
    #[inline]
    pub unsafe fn call_IntervalClosedOpenTag(this: *mut Self, p1: IntervalClosedOpenTag, min: i64, max: i64) -> i64 {
        Self::call_IntervalClosedClosedTag(this, IntervalClosedClosed, min, max.wrapping_sub(1))
    }
}

impl ImplUniform_isize {
    #[inline]
    pub unsafe fn call_IntervalClosedOpenTag(
        this: *mut Self,
        p1: IntervalClosedOpenTag,
        min: isize,
        max: isize,
    ) -> isize {
        Self::call_IntervalClosedClosedTag(this, IntervalClosedClosed, min, max.wrapping_sub(1))
    }
}

impl ImplUniform_i16 {
    #[inline]
    pub unsafe fn call_IntervalClosedOpenTag(this: *mut Self, p1: IntervalClosedOpenTag, min: i16, max: i16) -> i16 {
        Self::call_IntervalClosedClosedTag(this, IntervalClosedClosed, min, max.wrapping_sub(1))
    }
}

impl local_ImplUniform_i8_e4ff7 {
    #[inline]
    pub unsafe fn call_IntervalClosedOpenTag(this: *mut Self, p1: IntervalClosedOpenTag, min: i8, max: i8) -> i8 {
        Self::call_IntervalClosedClosedTag(this, IntervalClosedClosed, min, max.wrapping_sub(1))
    }
}

impl ImplUniform_u8 {
    #[inline]
    pub unsafe fn call_IntervalClosedOpenTag(this: *mut Self, p1: IntervalClosedOpenTag, min: u8, max: u8) -> u8 {
        Self::call_IntervalClosedClosedTag(this, IntervalClosedClosed, min, max.wrapping_sub(1))
    }
}

impl ImplUniform_u32 {
    #[inline]
    pub unsafe fn call_IntervalClosedOpenTag(this: *mut Self, p1: IntervalClosedOpenTag, min: u32, max: u32) -> u32 {
        Self::call_IntervalClosedClosedTag(this, IntervalClosedClosed, min, max.wrapping_sub(1))
    }
}

impl ImplUniform_u64 {
    #[inline]
    pub unsafe fn call_IntervalClosedOpenTag(this: *mut Self, p1: IntervalClosedOpenTag, min: u64, max: u64) -> u64 {
        Self::call_IntervalClosedClosedTag(this, IntervalClosedClosed, min, max.wrapping_sub(1))
    }
}

impl ImplUniform_usize {
    #[inline]
    pub unsafe fn call_IntervalClosedOpenTag(
        this: *mut Self,
        p1: IntervalClosedOpenTag,
        min: usize,
        max: usize,
    ) -> usize {
        Self::call_IntervalClosedClosedTag(this, IntervalClosedClosed, min, max.wrapping_sub(1))
    }
}

impl ImplUniform_u16 {
    #[inline]
    pub unsafe fn call_IntervalClosedOpenTag(this: *mut Self, p1: IntervalClosedOpenTag, min: u16, max: u16) -> u16 {
        Self::call_IntervalClosedClosedTag(this, IntervalClosedClosed, min, max.wrapping_sub(1))
    }
}

impl local_ImplUniform_i8_cb550 {
    #[inline]
    pub unsafe fn call_IntervalOpenOpenTag(this: *mut Self, p1: IntervalOpenOpenTag, min: i8, max: i8) -> i8 {
        Self::call_IntervalClosedOpenTag(this, IntervalClosedOpen, min.wrapping_add(1), max)
    }
}

impl ImplUniform_f64 {
    #[inline]
    pub unsafe fn call_IntervalOpenOpenTag(this: *mut Self, p1: IntervalOpenOpenTag, min: f64, max: f64) -> f64 {
        Self::call_IntervalClosedOpenTag(
            this,
            IntervalClosedOpen,
            nexttoward(min, rt::same_bytes(rt::f80_from_f64(max))),
            max,
        )
    }
}

impl ImplUniform_f32 {
    #[inline]
    pub unsafe fn call_IntervalOpenOpenTag(this: *mut Self, p1: IntervalOpenOpenTag, min: f32, max: f32) -> f32 {
        Self::call_IntervalClosedOpenTag(
            this,
            IntervalClosedOpen,
            crate::lib::__math::rounding_functions::nexttoward(min, rt::f80_from_f64(max as f64)),
            max,
        )
    }
}

impl ImplUniform_i32 {
    #[inline]
    pub unsafe fn call_IntervalOpenOpenTag(this: *mut Self, p1: IntervalOpenOpenTag, min: i32, max: i32) -> i32 {
        Self::call_IntervalClosedOpenTag(this, IntervalClosedOpen, min.wrapping_add(1), max)
    }
}

impl ImplUniform_i64 {
    #[inline]
    pub unsafe fn call_IntervalOpenOpenTag(this: *mut Self, p1: IntervalOpenOpenTag, min: i64, max: i64) -> i64 {
        Self::call_IntervalClosedOpenTag(this, IntervalClosedOpen, min.wrapping_add(1), max)
    }
}

impl ImplUniform_isize {
    #[inline]
    pub unsafe fn call_IntervalOpenOpenTag(this: *mut Self, p1: IntervalOpenOpenTag, min: isize, max: isize) -> isize {
        Self::call_IntervalClosedOpenTag(this, IntervalClosedOpen, min.wrapping_add(1), max)
    }
}

impl ImplUniform_i16 {
    #[inline]
    pub unsafe fn call_IntervalOpenOpenTag(this: *mut Self, p1: IntervalOpenOpenTag, min: i16, max: i16) -> i16 {
        Self::call_IntervalClosedOpenTag(this, IntervalClosedOpen, min.wrapping_add(1), max)
    }
}

impl local_ImplUniform_i8_e4ff7 {
    #[inline]
    pub unsafe fn call_IntervalOpenOpenTag(this: *mut Self, p1: IntervalOpenOpenTag, min: i8, max: i8) -> i8 {
        Self::call_IntervalClosedOpenTag(this, IntervalClosedOpen, min.wrapping_add(1), max)
    }
}

impl ImplUniform_u8 {
    #[inline]
    pub unsafe fn call_IntervalOpenOpenTag(this: *mut Self, p1: IntervalOpenOpenTag, min: u8, max: u8) -> u8 {
        Self::call_IntervalClosedOpenTag(this, IntervalClosedOpen, min.wrapping_add(1), max)
    }
}

impl ImplUniform_u32 {
    #[inline]
    pub unsafe fn call_IntervalOpenOpenTag(this: *mut Self, p1: IntervalOpenOpenTag, min: u32, max: u32) -> u32 {
        Self::call_IntervalClosedOpenTag(this, IntervalClosedOpen, min.wrapping_add(1), max)
    }
}

impl ImplUniform_u64 {
    #[inline]
    pub unsafe fn call_IntervalOpenOpenTag(this: *mut Self, p1: IntervalOpenOpenTag, min: u64, max: u64) -> u64 {
        Self::call_IntervalClosedOpenTag(this, IntervalClosedOpen, min.wrapping_add(1), max)
    }
}

impl ImplUniform_usize {
    #[inline]
    pub unsafe fn call_IntervalOpenOpenTag(this: *mut Self, p1: IntervalOpenOpenTag, min: usize, max: usize) -> usize {
        Self::call_IntervalClosedOpenTag(this, IntervalClosedOpen, min.wrapping_add(1), max)
    }
}

impl ImplUniform_u16 {
    #[inline]
    pub unsafe fn call_IntervalOpenOpenTag(this: *mut Self, p1: IntervalOpenOpenTag, min: u16, max: u16) -> u16 {
        Self::call_IntervalClosedOpenTag(this, IntervalClosedOpen, min.wrapping_add(1), max)
    }
}

impl local_ImplUniform_i8_cb550 {
    #[inline]
    pub unsafe fn call_IntervalOpenClosedTag(this: *mut Self, p1: IntervalOpenClosedTag, min: i8, max: i8) -> i8 {
        Self::call_IntervalClosedClosedTag(this, IntervalClosedClosed, min.wrapping_add(1), max)
    }
}

impl ImplUniform_f64 {
    #[inline]
    pub unsafe fn call_IntervalOpenClosedTag(this: *mut Self, p1: IntervalOpenClosedTag, min: f64, max: f64) -> f64 {
        Self::call_IntervalClosedClosedTag(
            this,
            IntervalClosedClosed,
            nexttoward(min, rt::same_bytes(rt::f80_from_f64(max))),
            max,
        )
    }
}

impl ImplUniform_f32 {
    #[inline]
    pub unsafe fn call_IntervalOpenClosedTag(this: *mut Self, p1: IntervalOpenClosedTag, min: f32, max: f32) -> f32 {
        Self::call_IntervalClosedClosedTag(
            this,
            IntervalClosedClosed,
            crate::lib::__math::rounding_functions::nexttoward(min, rt::f80_from_f64(max as f64)),
            max,
        )
    }
}

impl ImplUniform_i32 {
    #[inline]
    pub unsafe fn call_IntervalOpenClosedTag(this: *mut Self, p1: IntervalOpenClosedTag, min: i32, max: i32) -> i32 {
        Self::call_IntervalClosedClosedTag(this, IntervalClosedClosed, min.wrapping_add(1), max)
    }
}

impl ImplUniform_i64 {
    #[inline]
    pub unsafe fn call_IntervalOpenClosedTag(this: *mut Self, p1: IntervalOpenClosedTag, min: i64, max: i64) -> i64 {
        Self::call_IntervalClosedClosedTag(this, IntervalClosedClosed, min.wrapping_add(1), max)
    }
}

impl ImplUniform_isize {
    #[inline]
    pub unsafe fn call_IntervalOpenClosedTag(
        this: *mut Self,
        p1: IntervalOpenClosedTag,
        min: isize,
        max: isize,
    ) -> isize {
        Self::call_IntervalClosedClosedTag(this, IntervalClosedClosed, min.wrapping_add(1), max)
    }
}

impl ImplUniform_i16 {
    #[inline]
    pub unsafe fn call_IntervalOpenClosedTag(this: *mut Self, p1: IntervalOpenClosedTag, min: i16, max: i16) -> i16 {
        Self::call_IntervalClosedClosedTag(this, IntervalClosedClosed, min.wrapping_add(1), max)
    }
}

impl local_ImplUniform_i8_e4ff7 {
    #[inline]
    pub unsafe fn call_IntervalOpenClosedTag(this: *mut Self, p1: IntervalOpenClosedTag, min: i8, max: i8) -> i8 {
        Self::call_IntervalClosedClosedTag(this, IntervalClosedClosed, min.wrapping_add(1), max)
    }
}

impl ImplUniform_u8 {
    #[inline]
    pub unsafe fn call_IntervalOpenClosedTag(this: *mut Self, p1: IntervalOpenClosedTag, min: u8, max: u8) -> u8 {
        Self::call_IntervalClosedClosedTag(this, IntervalClosedClosed, min.wrapping_add(1), max)
    }
}

impl ImplUniform_u32 {
    #[inline]
    pub unsafe fn call_IntervalOpenClosedTag(this: *mut Self, p1: IntervalOpenClosedTag, min: u32, max: u32) -> u32 {
        Self::call_IntervalClosedClosedTag(this, IntervalClosedClosed, min.wrapping_add(1), max)
    }
}

impl ImplUniform_u64 {
    #[inline]
    pub unsafe fn call_IntervalOpenClosedTag(this: *mut Self, p1: IntervalOpenClosedTag, min: u64, max: u64) -> u64 {
        Self::call_IntervalClosedClosedTag(this, IntervalClosedClosed, min.wrapping_add(1), max)
    }
}

impl ImplUniform_usize {
    #[inline]
    pub unsafe fn call_IntervalOpenClosedTag(
        this: *mut Self,
        p1: IntervalOpenClosedTag,
        min: usize,
        max: usize,
    ) -> usize {
        Self::call_IntervalClosedClosedTag(this, IntervalClosedClosed, min.wrapping_add(1), max)
    }
}

impl ImplUniform_u16 {
    #[inline]
    pub unsafe fn call_IntervalOpenClosedTag(this: *mut Self, p1: IntervalOpenClosedTag, min: u16, max: u16) -> u16 {
        Self::call_IntervalClosedClosedTag(this, IntervalClosedClosed, min.wrapping_add(1), max)
    }
}

impl local_ImplUniform_i8_cb550 {
    #[inline]
    pub unsafe fn call(this: *mut Self, min: i8, max: i8) -> i8 {
        Self::call_IntervalClosedOpenTag(this, IntervalClosedOpen, min, max)
    }
}

impl ImplUniform_f64 {
    #[inline]
    pub unsafe fn call(this: *mut Self, min: f64, max: f64) -> f64 {
        Self::call_IntervalClosedOpenTag(this, IntervalClosedOpen, min, max)
    }
}

impl ImplUniform_f32 {
    #[inline]
    pub unsafe fn call(this: *mut Self, min: f32, max: f32) -> f32 {
        Self::call_IntervalClosedOpenTag(this, IntervalClosedOpen, min, max)
    }
}

impl ImplUniform_i32 {
    #[inline]
    pub unsafe fn call(this: *mut Self, min: i32, max: i32) -> i32 {
        Self::call_IntervalClosedOpenTag(this, IntervalClosedOpen, min, max)
    }
}

impl ImplUniform_i64 {
    #[inline]
    pub unsafe fn call(this: *mut Self, min: i64, max: i64) -> i64 {
        Self::call_IntervalClosedOpenTag(this, IntervalClosedOpen, min, max)
    }
}

impl ImplUniform_isize {
    #[inline]
    pub unsafe fn call(this: *mut Self, min: isize, max: isize) -> isize {
        Self::call_IntervalClosedOpenTag(this, IntervalClosedOpen, min, max)
    }
}

impl ImplUniform_i16 {
    #[inline]
    pub unsafe fn call(this: *mut Self, min: i16, max: i16) -> i16 {
        Self::call_IntervalClosedOpenTag(this, IntervalClosedOpen, min, max)
    }
}

impl local_ImplUniform_i8_e4ff7 {
    #[inline]
    pub unsafe fn call(this: *mut Self, min: i8, max: i8) -> i8 {
        Self::call_IntervalClosedOpenTag(this, IntervalClosedOpen, min, max)
    }
}

impl ImplUniform_u8 {
    #[inline]
    pub unsafe fn call_u8(this: *mut Self, min: u8, max: u8) -> u8 {
        Self::call_IntervalClosedOpenTag(this, IntervalClosedOpen, min, max)
    }
}

impl ImplUniform_u32 {
    #[inline]
    pub unsafe fn call_u32(this: *mut Self, min: u32, max: u32) -> u32 {
        Self::call_IntervalClosedOpenTag(this, IntervalClosedOpen, min, max)
    }
}

impl ImplUniform_u64 {
    #[inline]
    pub unsafe fn call_u64(this: *mut Self, min: u64, max: u64) -> u64 {
        Self::call_IntervalClosedOpenTag(this, IntervalClosedOpen, min, max)
    }
}

impl ImplUniform_usize {
    #[inline]
    pub unsafe fn call_usize(this: *mut Self, min: usize, max: usize) -> usize {
        Self::call_IntervalClosedOpenTag(this, IntervalClosedOpen, min, max)
    }
}

impl ImplUniform_u16 {
    #[inline]
    pub unsafe fn call_u16(this: *mut Self, min: u16, max: u16) -> u16 {
        Self::call_IntervalClosedOpenTag(this, IntervalClosedOpen, min, max)
    }
}

impl ImplUniform_u8 {
    #[inline]
    pub unsafe fn call(this: *mut Self) -> u8 {
        Self::call_IntervalClosedClosedTag(this, IntervalClosedClosed, 0, u8::MAX)
    }
}

impl ImplUniform_u32 {
    #[inline]
    pub unsafe fn call(this: *mut Self) -> u32 {
        Self::call_IntervalClosedClosedTag(this, IntervalClosedClosed, 0, u32::MAX)
    }
}

impl ImplUniform_u64 {
    #[inline]
    pub unsafe fn call(this: *mut Self) -> u64 {
        Self::call_IntervalClosedClosedTag(this, IntervalClosedClosed, 0, u64::MAX)
    }
}

impl ImplUniform_usize {
    #[inline]
    pub unsafe fn call(this: *mut Self) -> usize {
        Self::call_IntervalClosedClosedTag(this, IntervalClosedClosed, 0, usize::MAX)
    }
}

impl ImplUniform_u16 {
    #[inline]
    pub unsafe fn call(this: *mut Self) -> u16 {
        Self::call_IntervalClosedClosedTag(this, IntervalClosedClosed, 0, u16::MAX)
    }
}

// InvokeFuzzFunction is a type-erased function pointer which is responsible
// for casting the args_tuple and result parameters to the correct types and
// then invoking the implementation functor. It is important that the
// ArgsTupleT and ResultT types match the types of the distribution and the
// implementation functions, so the HandleFuzzedFunction overloads are used to
// determine the correct types.
pub unsafe fn InvokeFuzzFunction_ImplBernoulli_bool_tuple_f64(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplBernoulli { urbg: stream };
    *(result as *mut bool) = apply_ImplBernoulli_ref_tuple_f64_ref(&raw mut fn_, args_tuple as *mut tuple_f64);
}

pub unsafe fn InvokeFuzzFunction_ImplBeta_f64_f64_tuple_f64_f64(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplBeta_f64 { urbg: stream };
    *(result as *mut f64) = apply_ImplBeta_f64_ref_0811(&raw mut fn_, args_tuple as *mut tuple_f64_f64);
}

pub unsafe fn InvokeFuzzFunction_ImplBeta_f32_f32_tuple_f32_f32(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplBeta_f32 { urbg: stream };
    *(result as *mut f32) = apply_ImplBeta_f32_ref_3fb3(&raw mut fn_, args_tuple as *mut tuple_f32_f32);
}

pub unsafe fn InvokeFuzzFunction_efe5(stream: FuzzingMockStream, args_tuple: *mut rt::c_void, result: *mut rt::c_void) {
    let mut fn_ = ImplExponential_f64 { urbg: stream };
    *(result as *mut f64) = apply_e7c6(&raw mut fn_, args_tuple as *mut tuple_f64);
}

pub unsafe fn InvokeFuzzFunction_5133(stream: FuzzingMockStream, args_tuple: *mut rt::c_void, result: *mut rt::c_void) {
    let mut fn_ = ImplExponential_f32 { urbg: stream };
    *(result as *mut f32) = apply_73b4(&raw mut fn_, args_tuple as *mut tuple_f32);
}

pub unsafe fn InvokeFuzzFunction_ImplGaussian_f64_0a2b(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplGaussian_f64 { urbg: stream };
    *(result as *mut f64) = apply_59cb(&raw mut fn_, args_tuple as *mut tuple_f64_f64);
}

pub unsafe fn InvokeFuzzFunction_ImplGaussian_f32_5d3b(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplGaussian_f32 { urbg: stream };
    *(result as *mut f32) = apply_f92f(&raw mut fn_, args_tuple as *mut tuple_f32_f32);
}

pub unsafe fn InvokeFuzzFunction_2573(stream: FuzzingMockStream, args_tuple: *mut rt::c_void, result: *mut rt::c_void) {
    let mut fn_ = local_ImplLogUniform_i8_4b059 { urbg: stream };
    *(result as *mut i8) = apply_d513(&raw mut fn_, args_tuple as *mut __Cr_tuple_i8_i8_i8_bdf5c);
}

pub unsafe fn InvokeFuzzFunction_3bc6(stream: FuzzingMockStream, args_tuple: *mut rt::c_void, result: *mut rt::c_void) {
    let mut fn_ = ImplLogUniform_i32 { urbg: stream };
    *(result as *mut i32) = apply_5ad9(&raw mut fn_, args_tuple as *mut tuple_i32_i32_i32);
}

pub unsafe fn InvokeFuzzFunction_abe8(stream: FuzzingMockStream, args_tuple: *mut rt::c_void, result: *mut rt::c_void) {
    let mut fn_ = ImplLogUniform_i64 { urbg: stream };
    *(result as *mut i64) = apply_4638(&raw mut fn_, args_tuple as *mut tuple_i64_i64_i64);
}

pub unsafe fn InvokeFuzzFunction_45bb(stream: FuzzingMockStream, args_tuple: *mut rt::c_void, result: *mut rt::c_void) {
    let mut fn_ = ImplLogUniform_isize { urbg: stream };
    *(result as *mut isize) = apply_19b1(&raw mut fn_, args_tuple as *mut tuple_isize_isize_isize);
}

pub unsafe fn InvokeFuzzFunction_652b(stream: FuzzingMockStream, args_tuple: *mut rt::c_void, result: *mut rt::c_void) {
    let mut fn_ = ImplLogUniform_i16 { urbg: stream };
    *(result as *mut i16) = apply_fa67(&raw mut fn_, args_tuple as *mut tuple_i16_i16_i16);
}

pub unsafe fn InvokeFuzzFunction_44c8(stream: FuzzingMockStream, args_tuple: *mut rt::c_void, result: *mut rt::c_void) {
    let mut fn_ = local_ImplLogUniform_i8_2c175 { urbg: stream };
    *(result as *mut i8) = apply_8cfb(&raw mut fn_, args_tuple as *mut __Cr_tuple_i8_i8_i8_fa0d4);
}

pub unsafe fn InvokeFuzzFunction_79d0(stream: FuzzingMockStream, args_tuple: *mut rt::c_void, result: *mut rt::c_void) {
    let mut fn_ = ImplLogUniform_u8 { urbg: stream };
    *(result as *mut u8) = apply_04c2(&raw mut fn_, args_tuple as *mut tuple_u8_u8_u8);
}

pub unsafe fn InvokeFuzzFunction_ab36(stream: FuzzingMockStream, args_tuple: *mut rt::c_void, result: *mut rt::c_void) {
    let mut fn_ = ImplLogUniform_u32 { urbg: stream };
    *(result as *mut u32) = apply_5b0d(&raw mut fn_, args_tuple as *mut tuple_u32_u32_u32);
}

pub unsafe fn InvokeFuzzFunction_1442(stream: FuzzingMockStream, args_tuple: *mut rt::c_void, result: *mut rt::c_void) {
    let mut fn_ = ImplLogUniform_u64 { urbg: stream };
    *(result as *mut u64) = apply_0354(&raw mut fn_, args_tuple as *mut tuple_u64_u64_u64);
}

pub unsafe fn InvokeFuzzFunction_351f(stream: FuzzingMockStream, args_tuple: *mut rt::c_void, result: *mut rt::c_void) {
    let mut fn_ = ImplLogUniform_usize { urbg: stream };
    *(result as *mut usize) = apply_ecdd(&raw mut fn_, args_tuple as *mut tuple_usize_usize_usize);
}

pub unsafe fn InvokeFuzzFunction_36a8(stream: FuzzingMockStream, args_tuple: *mut rt::c_void, result: *mut rt::c_void) {
    let mut fn_ = ImplLogUniform_u16 { urbg: stream };
    *(result as *mut u16) = apply_52b1(&raw mut fn_, args_tuple as *mut tuple_u16_u16_u16);
}

pub unsafe fn local_InvokeFuzzFunction_ImplPoisson_i8_i8_tuple_f64_FuzzingMockStream_void_ptr_void_ptr_332_ac265(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = local_ImplPoisson_i8_ca684 { urbg: stream };
    *(result as *mut i8) = absl_apply_ImplPoisson_i8_ref_tuple_f64_ref_ImplPoisson_i8_ref_tuple_f64_ref_43_db357(
        &raw mut fn_,
        args_tuple as *mut tuple_f64,
    );
}

pub unsafe fn InvokeFuzzFunction_ImplPoisson_i32_i32_tuple_f64(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplPoisson_i32 { urbg: stream };
    *(result as *mut i32) = apply_424f(&raw mut fn_, args_tuple as *mut tuple_f64);
}

pub unsafe fn InvokeFuzzFunction_ImplPoisson_i64_i64_tuple_f64(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplPoisson_i64 { urbg: stream };
    *(result as *mut i64) = apply_7692(&raw mut fn_, args_tuple as *mut tuple_f64);
}

pub unsafe fn InvokeFuzzFunction_cbd8(stream: FuzzingMockStream, args_tuple: *mut rt::c_void, result: *mut rt::c_void) {
    let mut fn_ = ImplPoisson_isize { urbg: stream };
    *(result as *mut isize) = apply_94c1(&raw mut fn_, args_tuple as *mut tuple_f64);
}

pub unsafe fn InvokeFuzzFunction_ImplPoisson_i16_i16_tuple_f64(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplPoisson_i16 { urbg: stream };
    *(result as *mut i16) = apply_25f1(&raw mut fn_, args_tuple as *mut tuple_f64);
}

pub unsafe fn local_InvokeFuzzFunction_ImplPoisson_i8_i8_tuple_f64_FuzzingMockStream_void_ptr_void_ptr_332_3a11d(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = local_ImplPoisson_i8_6c566 { urbg: stream };
    *(result as *mut i8) = absl_apply_ImplPoisson_i8_ref_tuple_f64_ref_ImplPoisson_i8_ref_tuple_f64_ref_43_e9d56(
        &raw mut fn_,
        args_tuple as *mut tuple_f64,
    );
}

pub unsafe fn InvokeFuzzFunction_ImplPoisson_u8_u8_tuple_f64(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplPoisson_u8 { urbg: stream };
    *(result as *mut u8) = apply_ImplPoisson_u8_ref_tuple_f64_ref(&raw mut fn_, args_tuple as *mut tuple_f64);
}

pub unsafe fn InvokeFuzzFunction_ImplPoisson_u32_u32_tuple_f64(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplPoisson_u32 { urbg: stream };
    *(result as *mut u32) = apply_98ce(&raw mut fn_, args_tuple as *mut tuple_f64);
}

pub unsafe fn InvokeFuzzFunction_ImplPoisson_u64_u64_tuple_f64(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplPoisson_u64 { urbg: stream };
    *(result as *mut u64) = apply_0536(&raw mut fn_, args_tuple as *mut tuple_f64);
}

pub unsafe fn InvokeFuzzFunction_4a0e(stream: FuzzingMockStream, args_tuple: *mut rt::c_void, result: *mut rt::c_void) {
    let mut fn_ = ImplPoisson_usize { urbg: stream };
    *(result as *mut usize) = apply_96e5(&raw mut fn_, args_tuple as *mut tuple_f64);
}

pub unsafe fn InvokeFuzzFunction_ImplPoisson_u16_u16_tuple_f64(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplPoisson_u16 { urbg: stream };
    *(result as *mut u16) = apply_06c7(&raw mut fn_, args_tuple as *mut tuple_f64);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_i8_6ca6(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = local_ImplUniform_i8_cb550 { urbg: stream };
    *(result as *mut i8) = apply_4c30(&raw mut fn_, args_tuple as *mut __Cr_tuple_IntervalClosedClosedTag_i8_i8_8edf5);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_i8_70b7(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = local_ImplUniform_i8_cb550 { urbg: stream };
    *(result as *mut i8) = apply_7c44(&raw mut fn_, args_tuple as *mut __Cr_tuple_IntervalClosedOpenTag_i8_i8_82e83);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_i8_2aa1(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = local_ImplUniform_i8_cb550 { urbg: stream };
    *(result as *mut i8) = apply_8f3e(&raw mut fn_, args_tuple as *mut __Cr_tuple_IntervalOpenClosedTag_i8_i8_254b1);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_i8_aea1(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = local_ImplUniform_i8_cb550 { urbg: stream };
    *(result as *mut i8) = apply_dde1(&raw mut fn_, args_tuple as *mut __Cr_tuple_IntervalOpenOpenTag_i8_i8_0c318);
}

pub unsafe fn local_InvokeFuzzFunction_ImplUniform_i8_i8_tuple_i8_i8_FuzzingMockStream_void_ptr_void_ptr_332_3774d(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = local_ImplUniform_i8_cb550 { urbg: stream };
    *(result as *mut i8) = apply_567d(&raw mut fn_, args_tuple as *mut __Cr_tuple_i8_i8_82b84);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_f64_780e(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform_f64 { urbg: stream };
    *(result as *mut f64) = apply_7453(&raw mut fn_, args_tuple as *mut tuple_IntervalClosedClosedTag_f64_f64);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_f64_906f(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform_f64 { urbg: stream };
    *(result as *mut f64) = apply_2abe(&raw mut fn_, args_tuple as *mut tuple_IntervalClosedOpenTag_f64_f64);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_f64_1b25(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform_f64 { urbg: stream };
    *(result as *mut f64) = apply_211c(&raw mut fn_, args_tuple as *mut tuple_IntervalOpenClosedTag_f64_f64);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_f64_afad(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform_f64 { urbg: stream };
    *(result as *mut f64) = apply_bbfe(&raw mut fn_, args_tuple as *mut tuple_IntervalOpenOpenTag_f64_f64);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_f64_7d6f(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform_f64 { urbg: stream };
    *(result as *mut f64) = apply_b678(&raw mut fn_, args_tuple as *mut tuple_f64_f64);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_f32_d6c6(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform_f32 { urbg: stream };
    *(result as *mut f32) = apply_81d0(&raw mut fn_, args_tuple as *mut tuple_IntervalClosedClosedTag_f32_f32);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_f32_18e6(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform_f32 { urbg: stream };
    *(result as *mut f32) = apply_396f(&raw mut fn_, args_tuple as *mut tuple_IntervalClosedOpenTag_f32_f32);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_f32_8c49(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform_f32 { urbg: stream };
    *(result as *mut f32) = apply_ea99(&raw mut fn_, args_tuple as *mut tuple_IntervalOpenClosedTag_f32_f32);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_f32_7993(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform_f32 { urbg: stream };
    *(result as *mut f32) = apply_3e40(&raw mut fn_, args_tuple as *mut tuple_IntervalOpenOpenTag_f32_f32);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_f32_0a61(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform_f32 { urbg: stream };
    *(result as *mut f32) = apply_5abb(&raw mut fn_, args_tuple as *mut tuple_f32_f32);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_i32_29d8(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform_i32 { urbg: stream };
    *(result as *mut i32) = apply_7e9a(&raw mut fn_, args_tuple as *mut tuple_IntervalClosedClosedTag_i32_i32);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_i32_4dad(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform_i32 { urbg: stream };
    *(result as *mut i32) = apply_5218(&raw mut fn_, args_tuple as *mut tuple_IntervalClosedOpenTag_i32_i32);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_i32_dc0d(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform_i32 { urbg: stream };
    *(result as *mut i32) = apply_109c(&raw mut fn_, args_tuple as *mut tuple_IntervalOpenClosedTag_i32_i32);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_i32_2cd1(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform_i32 { urbg: stream };
    *(result as *mut i32) = apply_e897(&raw mut fn_, args_tuple as *mut tuple_IntervalOpenOpenTag_i32_i32);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_i32_82c2(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform_i32 { urbg: stream };
    *(result as *mut i32) = apply_e886(&raw mut fn_, args_tuple as *mut tuple_i32_i32);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_i64_6a19(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform_i64 { urbg: stream };
    *(result as *mut i64) = apply_c173(&raw mut fn_, args_tuple as *mut tuple_IntervalClosedClosedTag_i64_i64);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_i64_c168(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform_i64 { urbg: stream };
    *(result as *mut i64) = apply_3eec(&raw mut fn_, args_tuple as *mut tuple_IntervalClosedOpenTag_i64_i64);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_i64_c1ee(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform_i64 { urbg: stream };
    *(result as *mut i64) = apply_9483(&raw mut fn_, args_tuple as *mut tuple_IntervalOpenClosedTag_i64_i64);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_i64_61b0(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform_i64 { urbg: stream };
    *(result as *mut i64) = apply_1c21(&raw mut fn_, args_tuple as *mut tuple_IntervalOpenOpenTag_i64_i64);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_i64_1bf6(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform_i64 { urbg: stream };
    *(result as *mut i64) = apply_794c(&raw mut fn_, args_tuple as *mut tuple_i64_i64);
}

pub unsafe fn InvokeFuzzFunction_5f0f(stream: FuzzingMockStream, args_tuple: *mut rt::c_void, result: *mut rt::c_void) {
    let mut fn_ = ImplUniform_isize { urbg: stream };
    *(result as *mut isize) = apply_309e(&raw mut fn_, args_tuple as *mut tuple_164c);
}

pub unsafe fn InvokeFuzzFunction_f80b(stream: FuzzingMockStream, args_tuple: *mut rt::c_void, result: *mut rt::c_void) {
    let mut fn_ = ImplUniform_isize { urbg: stream };
    *(result as *mut isize) = apply_02b6(&raw mut fn_, args_tuple as *mut tuple_974d);
}

pub unsafe fn InvokeFuzzFunction_a972(stream: FuzzingMockStream, args_tuple: *mut rt::c_void, result: *mut rt::c_void) {
    let mut fn_ = ImplUniform_isize { urbg: stream };
    *(result as *mut isize) = apply_2530(&raw mut fn_, args_tuple as *mut tuple_49f2);
}

pub unsafe fn InvokeFuzzFunction_8cc3(stream: FuzzingMockStream, args_tuple: *mut rt::c_void, result: *mut rt::c_void) {
    let mut fn_ = ImplUniform_isize { urbg: stream };
    *(result as *mut isize) = apply_1fd4(&raw mut fn_, args_tuple as *mut tuple_IntervalOpenOpenTag_isize_isize);
}

pub unsafe fn InvokeFuzzFunction_bc66(stream: FuzzingMockStream, args_tuple: *mut rt::c_void, result: *mut rt::c_void) {
    let mut fn_ = ImplUniform_isize { urbg: stream };
    *(result as *mut isize) = apply_9fcd(&raw mut fn_, args_tuple as *mut tuple_isize_isize);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_i16_6ea8(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform_i16 { urbg: stream };
    *(result as *mut i16) = apply_5ec2(&raw mut fn_, args_tuple as *mut tuple_IntervalClosedClosedTag_i16_i16);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_i16_b5dc(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform_i16 { urbg: stream };
    *(result as *mut i16) = apply_d439(&raw mut fn_, args_tuple as *mut tuple_IntervalClosedOpenTag_i16_i16);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_i16_ccb4(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform_i16 { urbg: stream };
    *(result as *mut i16) = apply_defd(&raw mut fn_, args_tuple as *mut tuple_IntervalOpenClosedTag_i16_i16);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_i16_6d04(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform_i16 { urbg: stream };
    *(result as *mut i16) = apply_e4ee(&raw mut fn_, args_tuple as *mut tuple_IntervalOpenOpenTag_i16_i16);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_i16_782a(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform_i16 { urbg: stream };
    *(result as *mut i16) = apply_ef6a(&raw mut fn_, args_tuple as *mut tuple_i16_i16);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_i8_54c2(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = local_ImplUniform_i8_e4ff7 { urbg: stream };
    *(result as *mut i8) = apply_ecac(&raw mut fn_, args_tuple as *mut __Cr_tuple_IntervalClosedClosedTag_i8_i8_c640f);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_i8_e506(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = local_ImplUniform_i8_e4ff7 { urbg: stream };
    *(result as *mut i8) = apply_0181(&raw mut fn_, args_tuple as *mut __Cr_tuple_IntervalClosedOpenTag_i8_i8_dd3cf);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_i8_b16d(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = local_ImplUniform_i8_e4ff7 { urbg: stream };
    *(result as *mut i8) = apply_77e6(&raw mut fn_, args_tuple as *mut __Cr_tuple_IntervalOpenClosedTag_i8_i8_0e879);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_i8_865a(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = local_ImplUniform_i8_e4ff7 { urbg: stream };
    *(result as *mut i8) = apply_d75d(&raw mut fn_, args_tuple as *mut __Cr_tuple_IntervalOpenOpenTag_i8_i8_374aa);
}

pub unsafe fn local_InvokeFuzzFunction_ImplUniform_i8_i8_tuple_i8_i8_FuzzingMockStream_void_ptr_void_ptr_332_dde6e(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = local_ImplUniform_i8_e4ff7 { urbg: stream };
    *(result as *mut i8) = apply_1a46(&raw mut fn_, args_tuple as *mut __Cr_tuple_i8_i8_a5fd9);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_u8_u8_tuple(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform_u8 { urbg: stream };
    *(result as *mut u8) = apply_ImplUniform_u8_ref_tuple_ref(&raw mut fn_, *(args_tuple as *mut tuple));
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_u8_ace6(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform_u8 { urbg: stream };
    *(result as *mut u8) = apply_1077(&raw mut fn_, args_tuple as *mut tuple_IntervalClosedClosedTag_u8_u8);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_u8_1c51(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform_u8 { urbg: stream };
    *(result as *mut u8) = apply_9985(&raw mut fn_, args_tuple as *mut tuple_IntervalClosedOpenTag_u8_u8);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_u8_e4eb(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform_u8 { urbg: stream };
    *(result as *mut u8) = apply_317f(&raw mut fn_, args_tuple as *mut tuple_IntervalOpenClosedTag_u8_u8);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_u8_ddf0(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform_u8 { urbg: stream };
    *(result as *mut u8) = apply_9601(&raw mut fn_, args_tuple as *mut tuple_IntervalOpenOpenTag_u8_u8);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_u8_u8_tuple_u8_u8(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform_u8 { urbg: stream };
    *(result as *mut u8) = apply_ec87(&raw mut fn_, args_tuple as *mut tuple_u8_u8);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_u32_u32_tuple(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform_u32 { urbg: stream };
    *(result as *mut u32) = apply_ImplUniform_u32_ref_tuple_ref(&raw mut fn_, *(args_tuple as *mut tuple));
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_u32_ee1d(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform_u32 { urbg: stream };
    *(result as *mut u32) = apply_05b7(&raw mut fn_, args_tuple as *mut tuple_IntervalClosedClosedTag_u32_u32);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_u32_13dd(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform_u32 { urbg: stream };
    *(result as *mut u32) = apply_66cd(&raw mut fn_, args_tuple as *mut tuple_IntervalClosedOpenTag_u32_u32);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_u32_d2d2(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform_u32 { urbg: stream };
    *(result as *mut u32) = apply_d1cb(&raw mut fn_, args_tuple as *mut tuple_IntervalOpenClosedTag_u32_u32);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_u32_c7ef(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform_u32 { urbg: stream };
    *(result as *mut u32) = apply_214f(&raw mut fn_, args_tuple as *mut tuple_IntervalOpenOpenTag_u32_u32);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_u32_a1fa(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform_u32 { urbg: stream };
    *(result as *mut u32) = apply_e032(&raw mut fn_, args_tuple as *mut tuple_u32_u32);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_u64_u64_tuple(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform_u64 { urbg: stream };
    *(result as *mut u64) = apply_ImplUniform_u64_ref_tuple_ref(&raw mut fn_, *(args_tuple as *mut tuple));
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_u64_7a3f(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform_u64 { urbg: stream };
    *(result as *mut u64) = apply_7da9(&raw mut fn_, args_tuple as *mut tuple_IntervalClosedClosedTag_u64_u64);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_u64_73c8(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform_u64 { urbg: stream };
    *(result as *mut u64) = apply_8b96(&raw mut fn_, args_tuple as *mut tuple_IntervalClosedOpenTag_u64_u64);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_u64_d2af(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform_u64 { urbg: stream };
    *(result as *mut u64) = apply_6dd4(&raw mut fn_, args_tuple as *mut tuple_IntervalOpenClosedTag_u64_u64);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_u64_62b1(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform_u64 { urbg: stream };
    *(result as *mut u64) = apply_8120(&raw mut fn_, args_tuple as *mut tuple_IntervalOpenOpenTag_u64_u64);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_u64_daca(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform_u64 { urbg: stream };
    *(result as *mut u64) = apply_36f0(&raw mut fn_, args_tuple as *mut tuple_u64_u64);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_usize_usize_tuple(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform_usize { urbg: stream };
    *(result as *mut usize) = apply_ImplUniform_usize_ref_tuple_ref(&raw mut fn_, *(args_tuple as *mut tuple));
}

pub unsafe fn InvokeFuzzFunction_a0fe(stream: FuzzingMockStream, args_tuple: *mut rt::c_void, result: *mut rt::c_void) {
    let mut fn_ = ImplUniform_usize { urbg: stream };
    *(result as *mut usize) = apply_721f(&raw mut fn_, args_tuple as *mut tuple_7de6);
}

pub unsafe fn InvokeFuzzFunction_2b6a(stream: FuzzingMockStream, args_tuple: *mut rt::c_void, result: *mut rt::c_void) {
    let mut fn_ = ImplUniform_usize { urbg: stream };
    *(result as *mut usize) = apply_409b(&raw mut fn_, args_tuple as *mut tuple_6c09);
}

pub unsafe fn InvokeFuzzFunction_a5c8(stream: FuzzingMockStream, args_tuple: *mut rt::c_void, result: *mut rt::c_void) {
    let mut fn_ = ImplUniform_usize { urbg: stream };
    *(result as *mut usize) = apply_00b9(&raw mut fn_, args_tuple as *mut tuple_7017);
}

pub unsafe fn InvokeFuzzFunction_81a8(stream: FuzzingMockStream, args_tuple: *mut rt::c_void, result: *mut rt::c_void) {
    let mut fn_ = ImplUniform_usize { urbg: stream };
    *(result as *mut usize) = apply_5338(&raw mut fn_, args_tuple as *mut tuple_IntervalOpenOpenTag_usize_usize);
}

pub unsafe fn InvokeFuzzFunction_3edb(stream: FuzzingMockStream, args_tuple: *mut rt::c_void, result: *mut rt::c_void) {
    let mut fn_ = ImplUniform_usize { urbg: stream };
    *(result as *mut usize) = apply_a7c1(&raw mut fn_, args_tuple as *mut tuple_usize_usize);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_u16_u16_tuple(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform_u16 { urbg: stream };
    *(result as *mut u16) = apply_ImplUniform_u16_ref_tuple_ref(&raw mut fn_, *(args_tuple as *mut tuple));
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_u16_4697(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform_u16 { urbg: stream };
    *(result as *mut u16) = apply_c2cb(&raw mut fn_, args_tuple as *mut tuple_IntervalClosedClosedTag_u16_u16);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_u16_4934(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform_u16 { urbg: stream };
    *(result as *mut u16) = apply_5666(&raw mut fn_, args_tuple as *mut tuple_IntervalClosedOpenTag_u16_u16);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_u16_355b(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform_u16 { urbg: stream };
    *(result as *mut u16) = apply_c89c(&raw mut fn_, args_tuple as *mut tuple_IntervalOpenClosedTag_u16_u16);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_u16_496b(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform_u16 { urbg: stream };
    *(result as *mut u16) = apply_21b7(&raw mut fn_, args_tuple as *mut tuple_IntervalOpenOpenTag_u16_u16);
}

pub unsafe fn InvokeFuzzFunction_ImplUniform_u16_71f8(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplUniform_u16 { urbg: stream };
    *(result as *mut u16) = apply_06f7(&raw mut fn_, args_tuple as *mut tuple_u16_u16);
}

pub unsafe fn local_InvokeFuzzFunction_ImplZipf_i8_i8_tuple_i8_f64_f64_FuzzingMockStream_void_ptr_void_ptr_332_0e586(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = local_ImplZipf_i8_42dd0 { urbg: stream };
    *(result as *mut i8) = apply_ImplZipf_i8_ref_d0f4(&raw mut fn_, args_tuple as *mut __Cr_tuple_i8_f64_f64_e6922);
}

pub unsafe fn InvokeFuzzFunction_ImplZipf_i32_i32_4c0f(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplZipf_i32 { urbg: stream };
    *(result as *mut i32) = apply_ImplZipf_i32_ref_4fd6(&raw mut fn_, args_tuple as *mut tuple_i32_f64_f64);
}

pub unsafe fn InvokeFuzzFunction_ImplZipf_i64_i64_2c50(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplZipf_i64 { urbg: stream };
    *(result as *mut i64) = apply_ImplZipf_i64_ref_542b(&raw mut fn_, args_tuple as *mut tuple_i64_f64_f64);
}

pub unsafe fn InvokeFuzzFunction_ImplZipf_isize_e3c2(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplZipf_isize { urbg: stream };
    *(result as *mut isize) = apply_553f(&raw mut fn_, args_tuple as *mut tuple_isize_f64_f64);
}

pub unsafe fn InvokeFuzzFunction_ImplZipf_i16_i16_3fcc(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplZipf_i16 { urbg: stream };
    *(result as *mut i16) = apply_ImplZipf_i16_ref_ac84(&raw mut fn_, args_tuple as *mut tuple_i16_f64_f64);
}

pub unsafe fn local_InvokeFuzzFunction_ImplZipf_i8_i8_tuple_i8_f64_f64_FuzzingMockStream_void_ptr_void_ptr_332_db5e4(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = local_ImplZipf_i8_9241f { urbg: stream };
    *(result as *mut i8) = apply_ImplZipf_i8_ref_4cf2(&raw mut fn_, args_tuple as *mut __Cr_tuple_i8_f64_f64_eaddd);
}

pub unsafe fn InvokeFuzzFunction_ImplZipf_u8_u8_tuple_u8_f64_f64(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplZipf_u8 { urbg: stream };
    *(result as *mut u8) = apply_ImplZipf_u8_ref_6314(&raw mut fn_, args_tuple as *mut tuple_u8_f64_f64);
}

pub unsafe fn InvokeFuzzFunction_ImplZipf_u32_u32_facf(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplZipf_u32 { urbg: stream };
    *(result as *mut u32) = apply_ImplZipf_u32_ref_48cf(&raw mut fn_, args_tuple as *mut tuple_u32_f64_f64);
}

pub unsafe fn InvokeFuzzFunction_ImplZipf_u64_u64_fc00(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplZipf_u64 { urbg: stream };
    *(result as *mut u64) = apply_ImplZipf_u64_ref_6721(&raw mut fn_, args_tuple as *mut tuple_u64_f64_f64);
}

pub unsafe fn InvokeFuzzFunction_ImplZipf_usize_3940(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplZipf_usize { urbg: stream };
    *(result as *mut usize) = apply_fe83(&raw mut fn_, args_tuple as *mut tuple_usize_f64_f64);
}

pub unsafe fn InvokeFuzzFunction_ImplZipf_u16_u16_7f47(
    stream: FuzzingMockStream,
    args_tuple: *mut rt::c_void,
    result: *mut rt::c_void,
) {
    let mut fn_ = ImplZipf_u16 { urbg: stream };
    *(result as *mut u16) = apply_ImplZipf_u16_ref_66bf(&raw mut fn_, args_tuple as *mut tuple_u16_f64_f64);
}

pub unsafe fn HandleFuzzedFunctionX_ImplBernoulli(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_b6205(), Some(InvokeFuzzFunction_ImplBernoulli_bool_tuple_f64));
}

pub unsafe fn HandleFuzzedFunctionX_ImplBeta_f64(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_70cce(), Some(InvokeFuzzFunction_ImplBeta_f64_f64_tuple_f64_f64));
}

pub unsafe fn HandleFuzzedFunctionX_ImplBeta_f32(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_e2afa(), Some(InvokeFuzzFunction_ImplBeta_f32_f32_tuple_f32_f32));
}

pub unsafe fn HandleFuzzedFunctionX_ImplExponential_f64(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_8c5cc(), Some(InvokeFuzzFunction_efe5));
}

pub unsafe fn HandleFuzzedFunctionX_ImplExponential_f32(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_d86fc(), Some(InvokeFuzzFunction_5133));
}

pub unsafe fn HandleFuzzedFunctionX_ImplGaussian_f64(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_bdef7(), Some(InvokeFuzzFunction_ImplGaussian_f64_0a2b));
}

pub unsafe fn HandleFuzzedFunctionX_ImplGaussian_f32(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_3f298(), Some(InvokeFuzzFunction_ImplGaussian_f32_5d3b));
}

pub unsafe fn local_HandleFuzzedFunctionX_ImplLogUniform_i8_FunctionRef_fn_340_db1f0(
    register_fn: absl_FunctionRef_fn_f86fb,
) {
    register_fn.call(absl_FastTypeId_fn_66_b5582(), Some(InvokeFuzzFunction_2573));
}

pub unsafe fn HandleFuzzedFunctionX_ImplLogUniform_i32(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_00baa(), Some(InvokeFuzzFunction_3bc6));
}

pub unsafe fn HandleFuzzedFunctionX_ImplLogUniform_i64(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_2847a(), Some(InvokeFuzzFunction_abe8));
}

pub unsafe fn HandleFuzzedFunctionX_ImplLogUniform_isize(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_dd857(), Some(InvokeFuzzFunction_45bb));
}

pub unsafe fn HandleFuzzedFunctionX_ImplLogUniform_i16(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_65c1b(), Some(InvokeFuzzFunction_652b));
}

pub unsafe fn local_HandleFuzzedFunctionX_ImplLogUniform_i8_FunctionRef_fn_340_566d4(
    register_fn: absl_FunctionRef_fn_f86fb,
) {
    register_fn.call(absl_FastTypeId_fn_66_bc634(), Some(InvokeFuzzFunction_44c8));
}

pub unsafe fn HandleFuzzedFunctionX_ImplLogUniform_u8(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_2ff9d(), Some(InvokeFuzzFunction_79d0));
}

pub unsafe fn HandleFuzzedFunctionX_ImplLogUniform_u32(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_3bf7d(), Some(InvokeFuzzFunction_ab36));
}

pub unsafe fn HandleFuzzedFunctionX_ImplLogUniform_u64(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_68b8a(), Some(InvokeFuzzFunction_1442));
}

pub unsafe fn HandleFuzzedFunctionX_ImplLogUniform_usize(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_c09b9(), Some(InvokeFuzzFunction_351f));
}

pub unsafe fn HandleFuzzedFunctionX_ImplLogUniform_u16(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_ad1f9(), Some(InvokeFuzzFunction_36a8));
}

pub unsafe fn local_HandleFuzzedFunctionX_ImplPoisson_i8_FunctionRef_fn_340_4cecf(
    register_fn: absl_FunctionRef_fn_f86fb,
) {
    register_fn.call(
        absl_FastTypeId_fn_66_609d2(),
        Some(local_InvokeFuzzFunction_ImplPoisson_i8_i8_tuple_f64_FuzzingMockStream_void_ptr_void_ptr_332_ac265),
    );
}

pub unsafe fn HandleFuzzedFunctionX_ImplPoisson_i32(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_d6219(), Some(InvokeFuzzFunction_ImplPoisson_i32_i32_tuple_f64));
}

pub unsafe fn HandleFuzzedFunctionX_ImplPoisson_i64(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_318f1(), Some(InvokeFuzzFunction_ImplPoisson_i64_i64_tuple_f64));
}

pub unsafe fn HandleFuzzedFunctionX_ImplPoisson_isize(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_39c06(), Some(InvokeFuzzFunction_cbd8));
}

pub unsafe fn HandleFuzzedFunctionX_ImplPoisson_i16(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_e4228(), Some(InvokeFuzzFunction_ImplPoisson_i16_i16_tuple_f64));
}

pub unsafe fn local_HandleFuzzedFunctionX_ImplPoisson_i8_FunctionRef_fn_340_0e139(
    register_fn: absl_FunctionRef_fn_f86fb,
) {
    register_fn.call(
        absl_FastTypeId_fn_66_7e4e9(),
        Some(local_InvokeFuzzFunction_ImplPoisson_i8_i8_tuple_f64_FuzzingMockStream_void_ptr_void_ptr_332_3a11d),
    );
}

pub unsafe fn HandleFuzzedFunctionX_ImplPoisson_u8(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_8cb9d(), Some(InvokeFuzzFunction_ImplPoisson_u8_u8_tuple_f64));
}

pub unsafe fn HandleFuzzedFunctionX_ImplPoisson_u32(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_147ec(), Some(InvokeFuzzFunction_ImplPoisson_u32_u32_tuple_f64));
}

pub unsafe fn HandleFuzzedFunctionX_ImplPoisson_u64(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_ed631(), Some(InvokeFuzzFunction_ImplPoisson_u64_u64_tuple_f64));
}

pub unsafe fn HandleFuzzedFunctionX_ImplPoisson_usize(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_fd58f(), Some(InvokeFuzzFunction_4a0e));
}

pub unsafe fn HandleFuzzedFunctionX_ImplPoisson_u16(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_7623a(), Some(InvokeFuzzFunction_ImplPoisson_u16_u16_tuple_f64));
}

pub unsafe fn local_HandleFuzzedFunctionX_ImplZipf_i8_FunctionRef_fn_340_7245e(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(
        absl_FastTypeId_fn_66_e050a(),
        Some(local_InvokeFuzzFunction_ImplZipf_i8_i8_tuple_i8_f64_f64_FuzzingMockStream_void_ptr_void_ptr_332_0e586),
    );
}

pub unsafe fn HandleFuzzedFunctionX_ImplZipf_i32(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_210e0(), Some(InvokeFuzzFunction_ImplZipf_i32_i32_4c0f));
}

pub unsafe fn HandleFuzzedFunctionX_ImplZipf_i64(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_593ed(), Some(InvokeFuzzFunction_ImplZipf_i64_i64_2c50));
}

pub unsafe fn HandleFuzzedFunctionX_ImplZipf_isize(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_99408(), Some(InvokeFuzzFunction_ImplZipf_isize_e3c2));
}

pub unsafe fn HandleFuzzedFunctionX_ImplZipf_i16(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_fbca2(), Some(InvokeFuzzFunction_ImplZipf_i16_i16_3fcc));
}

pub unsafe fn local_HandleFuzzedFunctionX_ImplZipf_i8_FunctionRef_fn_340_05e80(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(
        absl_FastTypeId_fn_66_9d52f(),
        Some(local_InvokeFuzzFunction_ImplZipf_i8_i8_tuple_i8_f64_f64_FuzzingMockStream_void_ptr_void_ptr_332_db5e4),
    );
}

pub unsafe fn HandleFuzzedFunctionX_ImplZipf_u8(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_e49f4(), Some(InvokeFuzzFunction_ImplZipf_u8_u8_tuple_u8_f64_f64));
}

pub unsafe fn HandleFuzzedFunctionX_ImplZipf_u32(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_eed3a(), Some(InvokeFuzzFunction_ImplZipf_u32_u32_facf));
}

pub unsafe fn HandleFuzzedFunctionX_ImplZipf_u64(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_4c5ba(), Some(InvokeFuzzFunction_ImplZipf_u64_u64_fc00));
}

pub unsafe fn HandleFuzzedFunctionX_ImplZipf_usize(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_11125(), Some(InvokeFuzzFunction_ImplZipf_usize_3940));
}

pub unsafe fn HandleFuzzedFunctionX_ImplZipf_u16(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_3497e(), Some(InvokeFuzzFunction_ImplZipf_u16_u16_7f47));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_i8_63a4(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_f3a2b(), Some(InvokeFuzzFunction_ImplUniform_i8_6ca6));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_i8_b1a2(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_8b395(), Some(InvokeFuzzFunction_ImplUniform_i8_70b7));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_i8_430e(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_31b07(), Some(InvokeFuzzFunction_ImplUniform_i8_2aa1));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_i8_3dc0(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_6887b(), Some(InvokeFuzzFunction_ImplUniform_i8_aea1));
}

pub unsafe fn local_HandleFuzzedFunctionU_ImplUniform_i8_i8_i8_FunctionRef_fn_353_9cff9(
    register_fn: absl_FunctionRef_fn_f86fb,
) {
    register_fn.call(
        absl_FastTypeId_fn_66_040c1(),
        Some(local_InvokeFuzzFunction_ImplUniform_i8_i8_tuple_i8_i8_FuzzingMockStream_void_ptr_void_ptr_332_3774d),
    );
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_f64_5f8c(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_c0030(), Some(InvokeFuzzFunction_ImplUniform_f64_780e));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_f64_4c90(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_b8364(), Some(InvokeFuzzFunction_ImplUniform_f64_906f));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_f64_ed04(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_b022d(), Some(InvokeFuzzFunction_ImplUniform_f64_1b25));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_f64_ff8a(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_53aa8(), Some(InvokeFuzzFunction_ImplUniform_f64_afad));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_f64_f64_f64(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_1f1f1(), Some(InvokeFuzzFunction_ImplUniform_f64_7d6f));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_f32_7c06(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_04ce7(), Some(InvokeFuzzFunction_ImplUniform_f32_d6c6));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_f32_8469(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_ce723(), Some(InvokeFuzzFunction_ImplUniform_f32_18e6));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_f32_164a(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_69d7b(), Some(InvokeFuzzFunction_ImplUniform_f32_8c49));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_f32_6e5e(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_753ec(), Some(InvokeFuzzFunction_ImplUniform_f32_7993));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_f32_f32_f32(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_0c424(), Some(InvokeFuzzFunction_ImplUniform_f32_0a61));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_i32_b0c6(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_e6662(), Some(InvokeFuzzFunction_ImplUniform_i32_29d8));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_i32_e406(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_d8baf(), Some(InvokeFuzzFunction_ImplUniform_i32_4dad));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_i32_28af(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_c3379(), Some(InvokeFuzzFunction_ImplUniform_i32_dc0d));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_i32_e177(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_75ed6(), Some(InvokeFuzzFunction_ImplUniform_i32_2cd1));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_i32_i32_i32(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_bd875(), Some(InvokeFuzzFunction_ImplUniform_i32_82c2));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_i64_1065(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_e00db(), Some(InvokeFuzzFunction_ImplUniform_i64_6a19));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_i64_57c1(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_1cf79(), Some(InvokeFuzzFunction_ImplUniform_i64_c168));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_i64_f961(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_b363a(), Some(InvokeFuzzFunction_ImplUniform_i64_c1ee));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_i64_34aa(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_df6cf(), Some(InvokeFuzzFunction_ImplUniform_i64_61b0));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_i64_i64_i64(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_a2c27(), Some(InvokeFuzzFunction_ImplUniform_i64_1bf6));
}

pub unsafe fn HandleFuzzedFunctionU_78e7(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_9d675(), Some(InvokeFuzzFunction_5f0f));
}

pub unsafe fn HandleFuzzedFunctionU_61f5(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_56e51(), Some(InvokeFuzzFunction_f80b));
}

pub unsafe fn HandleFuzzedFunctionU_dae5(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_c2615(), Some(InvokeFuzzFunction_a972));
}

pub unsafe fn HandleFuzzedFunctionU_6f1e(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_6d62d(), Some(InvokeFuzzFunction_8cc3));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_isize_isize_isize(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_2d9c0(), Some(InvokeFuzzFunction_bc66));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_i16_78f4(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_6a4b5(), Some(InvokeFuzzFunction_ImplUniform_i16_6ea8));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_i16_c9f0(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_8a49b(), Some(InvokeFuzzFunction_ImplUniform_i16_b5dc));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_i16_ec37(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_8bb57(), Some(InvokeFuzzFunction_ImplUniform_i16_ccb4));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_i16_1c91(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_562dd(), Some(InvokeFuzzFunction_ImplUniform_i16_6d04));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_i16_i16_i16(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_33f82(), Some(InvokeFuzzFunction_ImplUniform_i16_782a));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_i8_15bf(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_f19db(), Some(InvokeFuzzFunction_ImplUniform_i8_54c2));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_i8_9187(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_34200(), Some(InvokeFuzzFunction_ImplUniform_i8_e506));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_i8_5291(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_da2ef(), Some(InvokeFuzzFunction_ImplUniform_i8_b16d));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_i8_0d95(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_83f91(), Some(InvokeFuzzFunction_ImplUniform_i8_865a));
}

pub unsafe fn local_HandleFuzzedFunctionU_ImplUniform_i8_i8_i8_FunctionRef_fn_353_8f34c(
    register_fn: absl_FunctionRef_fn_f86fb,
) {
    register_fn.call(
        absl_FastTypeId_fn_66_84375(),
        Some(local_InvokeFuzzFunction_ImplUniform_i8_i8_tuple_i8_i8_FuzzingMockStream_void_ptr_void_ptr_332_dde6e),
    );
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_u8_3ed7(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_f31c6(), Some(InvokeFuzzFunction_ImplUniform_u8_ace6));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_u8_d3d6(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_87b2d(), Some(InvokeFuzzFunction_ImplUniform_u8_1c51));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_u8_7ce2(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_0d4ad(), Some(InvokeFuzzFunction_ImplUniform_u8_e4eb));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_u8_462c(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_55cde(), Some(InvokeFuzzFunction_ImplUniform_u8_ddf0));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_u8_u8_u8(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_1b526(), Some(InvokeFuzzFunction_ImplUniform_u8_u8_tuple_u8_u8));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_u8(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_e7a82(), Some(InvokeFuzzFunction_ImplUniform_u8_u8_tuple));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_u32_6ded(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_bb931(), Some(InvokeFuzzFunction_ImplUniform_u32_ee1d));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_u32_c794(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_5746a(), Some(InvokeFuzzFunction_ImplUniform_u32_13dd));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_u32_a01f(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_54ecd(), Some(InvokeFuzzFunction_ImplUniform_u32_d2d2));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_u32_9beb(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_99800(), Some(InvokeFuzzFunction_ImplUniform_u32_c7ef));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_u32_u32_u32(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_60065(), Some(InvokeFuzzFunction_ImplUniform_u32_a1fa));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_u32(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_fd6bc(), Some(InvokeFuzzFunction_ImplUniform_u32_u32_tuple));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_u64_5017(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_abb4a(), Some(InvokeFuzzFunction_ImplUniform_u64_7a3f));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_u64_5cb6(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_24664(), Some(InvokeFuzzFunction_ImplUniform_u64_73c8));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_u64_751c(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_e4dfa(), Some(InvokeFuzzFunction_ImplUniform_u64_d2af));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_u64_325d(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_83c2c(), Some(InvokeFuzzFunction_ImplUniform_u64_62b1));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_u64_u64_u64(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_aa02c(), Some(InvokeFuzzFunction_ImplUniform_u64_daca));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_u64(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_f2380(), Some(InvokeFuzzFunction_ImplUniform_u64_u64_tuple));
}

pub unsafe fn HandleFuzzedFunctionU_5d10(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_317e6(), Some(InvokeFuzzFunction_a0fe));
}

pub unsafe fn HandleFuzzedFunctionU_a69a(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_016c2(), Some(InvokeFuzzFunction_2b6a));
}

pub unsafe fn HandleFuzzedFunctionU_22d4(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_cb6aa(), Some(InvokeFuzzFunction_a5c8));
}

pub unsafe fn HandleFuzzedFunctionU_37eb(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_540b3(), Some(InvokeFuzzFunction_81a8));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_usize_usize_usize(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_e82f3(), Some(InvokeFuzzFunction_3edb));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_usize(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_2cc65(), Some(InvokeFuzzFunction_ImplUniform_usize_usize_tuple));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_u16_0fdb(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_712f6(), Some(InvokeFuzzFunction_ImplUniform_u16_4697));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_u16_3539(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_fbf13(), Some(InvokeFuzzFunction_ImplUniform_u16_4934));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_u16_c590(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_c2f73(), Some(InvokeFuzzFunction_ImplUniform_u16_355b));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_u16_77b4(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_bd277(), Some(InvokeFuzzFunction_ImplUniform_u16_496b));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_u16_u16_u16(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_1b640(), Some(InvokeFuzzFunction_ImplUniform_u16_71f8));
}

pub unsafe fn HandleFuzzedFunctionU_ImplUniform_u16(register_fn: absl_FunctionRef_fn_f86fb) {
    register_fn.call(absl_FastTypeId_fn_66_a3de6(), Some(InvokeFuzzFunction_ImplUniform_u16_u16_tuple));
}

// Registers the fuzzing functions into the fuzztest mock map.
pub unsafe fn RegisterAbslRandomFuzzingMocks(register_fn: absl_FunctionRef_fn_f86fb) {
    HandleFuzzedFunctionX_ImplBernoulli(register_fn);
    HandleFuzzedFunctionX_ImplBeta_f32(register_fn);
    HandleFuzzedFunctionX_ImplBeta_f64(register_fn);
    HandleFuzzedFunctionX_ImplExponential_f32(register_fn);
    HandleFuzzedFunctionX_ImplExponential_f64(register_fn);
    HandleFuzzedFunctionX_ImplGaussian_f32(register_fn);
    HandleFuzzedFunctionX_ImplGaussian_f64(register_fn);
    local_HandleFuzzedFunctionX_ImplLogUniform_i8_FunctionRef_fn_340_db1f0(register_fn);
    local_HandleFuzzedFunctionX_ImplLogUniform_i8_FunctionRef_fn_340_566d4(register_fn);
    HandleFuzzedFunctionX_ImplLogUniform_i16(register_fn);
    HandleFuzzedFunctionX_ImplLogUniform_isize(register_fn);
    HandleFuzzedFunctionX_ImplLogUniform_i64(register_fn);
    HandleFuzzedFunctionX_ImplLogUniform_i32(register_fn);
    HandleFuzzedFunctionX_ImplLogUniform_u8(register_fn);
    HandleFuzzedFunctionX_ImplLogUniform_u16(register_fn);
    HandleFuzzedFunctionX_ImplLogUniform_usize(register_fn);
    HandleFuzzedFunctionX_ImplLogUniform_u64(register_fn);
    HandleFuzzedFunctionX_ImplLogUniform_u32(register_fn);
    local_HandleFuzzedFunctionX_ImplPoisson_i8_FunctionRef_fn_340_4cecf(register_fn);
    local_HandleFuzzedFunctionX_ImplPoisson_i8_FunctionRef_fn_340_0e139(register_fn);
    HandleFuzzedFunctionX_ImplPoisson_i16(register_fn);
    HandleFuzzedFunctionX_ImplPoisson_isize(register_fn);
    HandleFuzzedFunctionX_ImplPoisson_i64(register_fn);
    HandleFuzzedFunctionX_ImplPoisson_i32(register_fn);
    HandleFuzzedFunctionX_ImplPoisson_u8(register_fn);
    HandleFuzzedFunctionX_ImplPoisson_u16(register_fn);
    HandleFuzzedFunctionX_ImplPoisson_usize(register_fn);
    HandleFuzzedFunctionX_ImplPoisson_u64(register_fn);
    HandleFuzzedFunctionX_ImplPoisson_u32(register_fn);
    local_HandleFuzzedFunctionX_ImplZipf_i8_FunctionRef_fn_340_7245e(register_fn);
    local_HandleFuzzedFunctionX_ImplZipf_i8_FunctionRef_fn_340_05e80(register_fn);
    HandleFuzzedFunctionX_ImplZipf_i16(register_fn);
    HandleFuzzedFunctionX_ImplZipf_isize(register_fn);
    HandleFuzzedFunctionX_ImplZipf_i64(register_fn);
    HandleFuzzedFunctionX_ImplZipf_i32(register_fn);
    HandleFuzzedFunctionX_ImplZipf_u8(register_fn);
    HandleFuzzedFunctionX_ImplZipf_u16(register_fn);
    HandleFuzzedFunctionX_ImplZipf_usize(register_fn);
    HandleFuzzedFunctionX_ImplZipf_u64(register_fn);
    HandleFuzzedFunctionX_ImplZipf_u32(register_fn);
    HandleFuzzedFunctionU_ImplUniform_i8_3dc0(register_fn);
    HandleFuzzedFunctionU_ImplUniform_i8_430e(register_fn);
    HandleFuzzedFunctionU_ImplUniform_i8_b1a2(register_fn);
    HandleFuzzedFunctionU_ImplUniform_i8_63a4(register_fn);
    local_HandleFuzzedFunctionU_ImplUniform_i8_i8_i8_FunctionRef_fn_353_9cff9(register_fn);
    HandleFuzzedFunctionU_ImplUniform_i8_0d95(register_fn);
    HandleFuzzedFunctionU_ImplUniform_i8_5291(register_fn);
    HandleFuzzedFunctionU_ImplUniform_i8_9187(register_fn);
    HandleFuzzedFunctionU_ImplUniform_i8_15bf(register_fn);
    local_HandleFuzzedFunctionU_ImplUniform_i8_i8_i8_FunctionRef_fn_353_8f34c(register_fn);
    HandleFuzzedFunctionU_ImplUniform_i16_1c91(register_fn);
    HandleFuzzedFunctionU_ImplUniform_i16_ec37(register_fn);
    HandleFuzzedFunctionU_ImplUniform_i16_c9f0(register_fn);
    HandleFuzzedFunctionU_ImplUniform_i16_78f4(register_fn);
    HandleFuzzedFunctionU_ImplUniform_i16_i16_i16(register_fn);
    HandleFuzzedFunctionU_6f1e(register_fn);
    HandleFuzzedFunctionU_dae5(register_fn);
    HandleFuzzedFunctionU_61f5(register_fn);
    HandleFuzzedFunctionU_78e7(register_fn);
    HandleFuzzedFunctionU_ImplUniform_isize_isize_isize(register_fn);
    HandleFuzzedFunctionU_ImplUniform_i64_34aa(register_fn);
    HandleFuzzedFunctionU_ImplUniform_i64_f961(register_fn);
    HandleFuzzedFunctionU_ImplUniform_i64_57c1(register_fn);
    HandleFuzzedFunctionU_ImplUniform_i64_1065(register_fn);
    HandleFuzzedFunctionU_ImplUniform_i64_i64_i64(register_fn);
    HandleFuzzedFunctionU_ImplUniform_i32_e177(register_fn);
    HandleFuzzedFunctionU_ImplUniform_i32_28af(register_fn);
    HandleFuzzedFunctionU_ImplUniform_i32_e406(register_fn);
    HandleFuzzedFunctionU_ImplUniform_i32_b0c6(register_fn);
    HandleFuzzedFunctionU_ImplUniform_i32_i32_i32(register_fn);
    HandleFuzzedFunctionU_ImplUniform_u8_462c(register_fn);
    HandleFuzzedFunctionU_ImplUniform_u8_7ce2(register_fn);
    HandleFuzzedFunctionU_ImplUniform_u8_d3d6(register_fn);
    HandleFuzzedFunctionU_ImplUniform_u8_3ed7(register_fn);
    HandleFuzzedFunctionU_ImplUniform_u8_u8_u8(register_fn);
    HandleFuzzedFunctionU_ImplUniform_u16_77b4(register_fn);
    HandleFuzzedFunctionU_ImplUniform_u16_c590(register_fn);
    HandleFuzzedFunctionU_ImplUniform_u16_3539(register_fn);
    HandleFuzzedFunctionU_ImplUniform_u16_0fdb(register_fn);
    HandleFuzzedFunctionU_ImplUniform_u16_u16_u16(register_fn);
    HandleFuzzedFunctionU_37eb(register_fn);
    HandleFuzzedFunctionU_22d4(register_fn);
    HandleFuzzedFunctionU_a69a(register_fn);
    HandleFuzzedFunctionU_5d10(register_fn);
    HandleFuzzedFunctionU_ImplUniform_usize_usize_usize(register_fn);
    HandleFuzzedFunctionU_ImplUniform_u64_325d(register_fn);
    HandleFuzzedFunctionU_ImplUniform_u64_751c(register_fn);
    HandleFuzzedFunctionU_ImplUniform_u64_5cb6(register_fn);
    HandleFuzzedFunctionU_ImplUniform_u64_5017(register_fn);
    HandleFuzzedFunctionU_ImplUniform_u64_u64_u64(register_fn);
    HandleFuzzedFunctionU_ImplUniform_u32_9beb(register_fn);
    HandleFuzzedFunctionU_ImplUniform_u32_a01f(register_fn);
    HandleFuzzedFunctionU_ImplUniform_u32_c794(register_fn);
    HandleFuzzedFunctionU_ImplUniform_u32_6ded(register_fn);
    HandleFuzzedFunctionU_ImplUniform_u32_u32_u32(register_fn);
    HandleFuzzedFunctionU_ImplUniform_f32_6e5e(register_fn);
    HandleFuzzedFunctionU_ImplUniform_f32_164a(register_fn);
    HandleFuzzedFunctionU_ImplUniform_f32_8469(register_fn);
    HandleFuzzedFunctionU_ImplUniform_f32_7c06(register_fn);
    HandleFuzzedFunctionU_ImplUniform_f32_f32_f32(register_fn);
    HandleFuzzedFunctionU_ImplUniform_f64_ff8a(register_fn);
    HandleFuzzedFunctionU_ImplUniform_f64_ed04(register_fn);
    HandleFuzzedFunctionU_ImplUniform_f64_4c90(register_fn);
    HandleFuzzedFunctionU_ImplUniform_f64_5f8c(register_fn);
    HandleFuzzedFunctionU_ImplUniform_f64_f64_f64(register_fn);
    HandleFuzzedFunctionU_ImplUniform_u8(register_fn);
    HandleFuzzedFunctionU_ImplUniform_u16(register_fn);
    HandleFuzzedFunctionU_ImplUniform_usize(register_fn);
    HandleFuzzedFunctionU_ImplUniform_u64(register_fn);
    HandleFuzzedFunctionU_ImplUniform_u32(register_fn);
}
