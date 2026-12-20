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
// From third_party/abseil-cpp/absl/utility/utility.h

use crate::lib::tuple::tuple;
use crate::src::copies::lib::tuple::{tuple_i32_i32, tuple_u16_u16, tuple_u32_u32, tuple_u32_u32_u32};
use crate::test_::unittests::copies::lib::tuple::{
    __Cr_apply_ImplPoisson_i8_ref_tuple_f64_ref_ImplPoisson_i8_ref_tuple_f64_ref_1370_2ec90,
    __Cr_apply_ImplPoisson_i8_ref_tuple_f64_ref_ImplPoisson_i8_ref_tuple_f64_ref_1370_9f7f1,
    __Cr_tuple_IntervalClosedClosedTag_i8_i8_8edf5, __Cr_tuple_IntervalClosedClosedTag_i8_i8_c640f,
    __Cr_tuple_IntervalClosedOpenTag_i8_i8_82e83, __Cr_tuple_IntervalClosedOpenTag_i8_i8_dd3cf,
    __Cr_tuple_IntervalOpenClosedTag_i8_i8_0e879, __Cr_tuple_IntervalOpenClosedTag_i8_i8_254b1,
    __Cr_tuple_IntervalOpenOpenTag_i8_i8_0c318, __Cr_tuple_IntervalOpenOpenTag_i8_i8_374aa,
    __Cr_tuple_i8_f64_f64_e6922, __Cr_tuple_i8_f64_f64_eaddd, __Cr_tuple_i8_i8_82b84, __Cr_tuple_i8_i8_a5fd9,
    __Cr_tuple_i8_i8_i8_bdf5c, __Cr_tuple_i8_i8_i8_fa0d4, apply_0195, apply_0311, apply_04c7, apply_0899, apply_0dcf,
    apply_12a8, apply_12d6, apply_1535, apply_1a18, apply_1be7, apply_1ca7, apply_1db5, apply_2007, apply_2322,
    apply_2456, apply_2923, apply_29bc, apply_2c8e, apply_3365, apply_3766, apply_382c, apply_383a, apply_383f,
    apply_388a, apply_3e56, apply_3e6a, apply_4574, apply_47f0, apply_4ec1, apply_4f70, apply_53a6, apply_54a0,
    apply_54be, apply_55ee, apply_5727, apply_5af4, apply_5c8c, apply_5fe2, apply_6bdc, apply_6ee9, apply_6f05,
    apply_72a1, apply_7a03, apply_7a7b, apply_7c96, apply_7e5a, apply_809e, apply_82a6, apply_8516, apply_8620,
    apply_8998, apply_8aac, apply_8ac4, apply_8b2c, apply_8c5b, apply_8c5f, apply_9072, apply_962e, apply_96d0,
    apply_9808, apply_ImplBeta_f32_ref_46fb, apply_ImplBeta_f64_ref_cb17, apply_ImplZipf_i16_ref_e758,
    apply_ImplZipf_i32_ref_610b, apply_ImplZipf_i64_ref_3d91, apply_ImplZipf_i8_ref_3cff, apply_ImplZipf_i8_ref_d891,
    apply_ImplZipf_u16_ref_2e8d, apply_ImplZipf_u32_ref_5638, apply_ImplZipf_u64_ref_21d3, apply_ImplZipf_u8_ref_b90b,
    apply_ad47, apply_ad77, apply_adaf, apply_adc5, apply_ae2a, apply_ae31, apply_b16f, apply_b2ef, apply_b4b8,
    apply_b5b9, apply_b5e6, apply_b80d, apply_ba4d, apply_bbd5, apply_be26, apply_bf1f, apply_ca5d, apply_caec,
    apply_cb8d, apply_d41a, apply_d4ad, apply_d5ed, apply_d71f, apply_da69, apply_dc7b, apply_e294, apply_e4fc,
    apply_ed55, apply_ef8f, apply_f1cd, tuple_164c, tuple_49f2, tuple_6c09, tuple_7017, tuple_7de6, tuple_974d,
    tuple_IntervalClosedClosedTag_f32_f32, tuple_IntervalClosedClosedTag_f64_f64,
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
use crate::third_party::fuzztest::src::fuzztest::internal::register_absl_fuzzing_mocks::{
    ImplBernoulli, ImplBeta_f32, ImplBeta_f64, ImplExponential_f32, ImplExponential_f64, ImplGaussian_f32,
    ImplGaussian_f64, ImplLogUniform_i16, ImplLogUniform_i32, ImplLogUniform_i64, ImplLogUniform_isize,
    ImplLogUniform_u16, ImplLogUniform_u32, ImplLogUniform_u64, ImplLogUniform_u8, ImplLogUniform_usize,
    ImplPoisson_i16, ImplPoisson_i32, ImplPoisson_i64, ImplPoisson_isize, ImplPoisson_u16, ImplPoisson_u32,
    ImplPoisson_u64, ImplPoisson_u8, ImplPoisson_usize, ImplUniform_f32, ImplUniform_f64, ImplUniform_i16,
    ImplUniform_i32, ImplUniform_i64, ImplUniform_isize, ImplUniform_u16, ImplUniform_u32, ImplUniform_u64,
    ImplUniform_u8, ImplUniform_usize, ImplZipf_i16, ImplZipf_i32, ImplZipf_i64, ImplZipf_isize, ImplZipf_u16,
    ImplZipf_u32, ImplZipf_u64, ImplZipf_u8, ImplZipf_usize, local_ImplLogUniform_i8_2c175,
    local_ImplLogUniform_i8_4b059, local_ImplPoisson_i8_6c566, local_ImplPoisson_i8_ca684, local_ImplUniform_i8_cb550,
    local_ImplUniform_i8_e4ff7, local_ImplZipf_i8_42dd0, local_ImplZipf_i8_9241f,
};

// Historical note: Abseil once provided implementations of these
// abstractions for platforms that had not yet provided them. Those
// platforms are no longer supported. New code should simply use the
// the ones from std directly.
#[inline]
pub unsafe fn apply_ImplBernoulli_ref_tuple_f64_ref(f: *mut ImplBernoulli, t: *mut tuple_f64) -> bool {
    crate::test_::unittests::copies::lib::tuple::apply_ImplBernoulli_ref_tuple_f64_ref(f, t)
}

#[inline]
pub unsafe fn apply_ImplBeta_f64_ref_0811(f: *mut ImplBeta_f64, t: *mut tuple_f64_f64) -> f64 {
    apply_ImplBeta_f64_ref_cb17(f, t)
}

#[inline]
pub unsafe fn apply_ImplBeta_f32_ref_3fb3(f: *mut ImplBeta_f32, t: *mut tuple_f32_f32) -> f32 {
    apply_ImplBeta_f32_ref_46fb(f, t)
}

#[inline]
pub unsafe fn apply_e7c6(f: *mut ImplExponential_f64, t: *mut tuple_f64) -> f64 { apply_2923(f, t) }

#[inline]
pub unsafe fn apply_73b4(f: *mut ImplExponential_f32, t: *mut tuple_f32) -> f32 { apply_8ac4(f, t) }

#[inline]
pub unsafe fn apply_59cb(f: *mut ImplGaussian_f64, t: *mut tuple_f64_f64) -> f64 { apply_0195(f, t) }

#[inline]
pub unsafe fn apply_f92f(f: *mut ImplGaussian_f32, t: *mut tuple_f32_f32) -> f32 { apply_8998(f, t) }

#[inline]
pub unsafe fn apply_d513(f: *mut local_ImplLogUniform_i8_4b059, t: *mut __Cr_tuple_i8_i8_i8_bdf5c) -> i8 {
    apply_54be(f, t)
}

#[inline]
pub unsafe fn apply_5ad9(f: *mut ImplLogUniform_i32, t: *mut tuple_i32_i32_i32) -> i32 { apply_d4ad(f, t) }

#[inline]
pub unsafe fn apply_4638(f: *mut ImplLogUniform_i64, t: *mut tuple_i64_i64_i64) -> i64 { apply_6f05(f, t) }

#[inline]
pub unsafe fn apply_19b1(f: *mut ImplLogUniform_isize, t: *mut tuple_isize_isize_isize) -> isize { apply_9808(f, t) }

#[inline]
pub unsafe fn apply_fa67(f: *mut ImplLogUniform_i16, t: *mut tuple_i16_i16_i16) -> i16 { apply_6ee9(f, t) }

#[inline]
pub unsafe fn apply_8cfb(f: *mut local_ImplLogUniform_i8_2c175, t: *mut __Cr_tuple_i8_i8_i8_fa0d4) -> i8 {
    apply_2c8e(f, t)
}

#[inline]
pub unsafe fn apply_04c2(f: *mut ImplLogUniform_u8, t: *mut tuple_u8_u8_u8) -> u8 { apply_e294(f, t) }

#[inline]
pub unsafe fn apply_5b0d(f: *mut ImplLogUniform_u32, t: *mut tuple_u32_u32_u32) -> u32 { apply_8c5b(f, t) }

#[inline]
pub unsafe fn apply_0354(f: *mut ImplLogUniform_u64, t: *mut tuple_u64_u64_u64) -> u64 { apply_adc5(f, t) }

#[inline]
pub unsafe fn apply_ecdd(f: *mut ImplLogUniform_usize, t: *mut tuple_usize_usize_usize) -> usize { apply_b16f(f, t) }

#[inline]
pub unsafe fn apply_52b1(f: *mut ImplLogUniform_u16, t: *mut tuple_u16_u16_u16) -> u16 { apply_2456(f, t) }

#[inline]
pub unsafe fn absl_apply_ImplPoisson_i8_ref_tuple_f64_ref_ImplPoisson_i8_ref_tuple_f64_ref_43_db357(
    f: *mut local_ImplPoisson_i8_ca684,
    t: *mut tuple_f64,
) -> i8 {
    __Cr_apply_ImplPoisson_i8_ref_tuple_f64_ref_ImplPoisson_i8_ref_tuple_f64_ref_1370_2ec90(f, t)
}

#[inline]
pub unsafe fn apply_424f(f: *mut ImplPoisson_i32, t: *mut tuple_f64) -> i32 { apply_383f(f, t) }

#[inline]
pub unsafe fn apply_7692(f: *mut ImplPoisson_i64, t: *mut tuple_f64) -> i64 { apply_8aac(f, t) }

#[inline]
pub unsafe fn apply_94c1(f: *mut ImplPoisson_isize, t: *mut tuple_f64) -> isize { apply_382c(f, t) }

#[inline]
pub unsafe fn apply_25f1(f: *mut ImplPoisson_i16, t: *mut tuple_f64) -> i16 { apply_12d6(f, t) }

#[inline]
pub unsafe fn absl_apply_ImplPoisson_i8_ref_tuple_f64_ref_ImplPoisson_i8_ref_tuple_f64_ref_43_e9d56(
    f: *mut local_ImplPoisson_i8_6c566,
    t: *mut tuple_f64,
) -> i8 {
    __Cr_apply_ImplPoisson_i8_ref_tuple_f64_ref_ImplPoisson_i8_ref_tuple_f64_ref_1370_9f7f1(f, t)
}

#[inline]
pub unsafe fn apply_ImplPoisson_u8_ref_tuple_f64_ref(f: *mut ImplPoisson_u8, t: *mut tuple_f64) -> u8 {
    crate::test_::unittests::copies::lib::tuple::apply_ImplPoisson_u8_ref_tuple_f64_ref(f, t)
}

#[inline]
pub unsafe fn apply_98ce(f: *mut ImplPoisson_u32, t: *mut tuple_f64) -> u32 { apply_82a6(f, t) }

#[inline]
pub unsafe fn apply_0536(f: *mut ImplPoisson_u64, t: *mut tuple_f64) -> u64 { apply_12a8(f, t) }

#[inline]
pub unsafe fn apply_96e5(f: *mut ImplPoisson_usize, t: *mut tuple_f64) -> usize { apply_8b2c(f, t) }

#[inline]
pub unsafe fn apply_06c7(f: *mut ImplPoisson_u16, t: *mut tuple_f64) -> u16 { apply_3766(f, t) }

#[inline]
pub unsafe fn apply_4c30(
    f: *mut local_ImplUniform_i8_cb550,
    t: *mut __Cr_tuple_IntervalClosedClosedTag_i8_i8_8edf5,
) -> i8 {
    apply_b80d(f, t)
}

#[inline]
pub unsafe fn apply_7c44(
    f: *mut local_ImplUniform_i8_cb550,
    t: *mut __Cr_tuple_IntervalClosedOpenTag_i8_i8_82e83,
) -> i8 {
    apply_cb8d(f, t)
}

#[inline]
pub unsafe fn apply_8f3e(
    f: *mut local_ImplUniform_i8_cb550,
    t: *mut __Cr_tuple_IntervalOpenClosedTag_i8_i8_254b1,
) -> i8 {
    apply_e4fc(f, t)
}

#[inline]
pub unsafe fn apply_dde1(f: *mut local_ImplUniform_i8_cb550, t: *mut __Cr_tuple_IntervalOpenOpenTag_i8_i8_0c318) -> i8 {
    apply_96d0(f, t)
}

#[inline]
pub unsafe fn apply_567d(f: *mut local_ImplUniform_i8_cb550, t: *mut __Cr_tuple_i8_i8_82b84) -> i8 { apply_962e(f, t) }

#[inline]
pub unsafe fn apply_7453(f: *mut ImplUniform_f64, t: *mut tuple_IntervalClosedClosedTag_f64_f64) -> f64 {
    apply_2007(f, t)
}

#[inline]
pub unsafe fn apply_2abe(f: *mut ImplUniform_f64, t: *mut tuple_IntervalClosedOpenTag_f64_f64) -> f64 {
    apply_6bdc(f, t)
}

#[inline]
pub unsafe fn apply_211c(f: *mut ImplUniform_f64, t: *mut tuple_IntervalOpenClosedTag_f64_f64) -> f64 {
    apply_0899(f, t)
}

#[inline]
pub unsafe fn apply_bbfe(f: *mut ImplUniform_f64, t: *mut tuple_IntervalOpenOpenTag_f64_f64) -> f64 { apply_72a1(f, t) }

#[inline]
pub unsafe fn apply_b678(f: *mut ImplUniform_f64, t: *mut tuple_f64_f64) -> f64 { apply_bf1f(f, t) }

#[inline]
pub unsafe fn apply_81d0(f: *mut ImplUniform_f32, t: *mut tuple_IntervalClosedClosedTag_f32_f32) -> f32 {
    apply_b4b8(f, t)
}

#[inline]
pub unsafe fn apply_396f(f: *mut ImplUniform_f32, t: *mut tuple_IntervalClosedOpenTag_f32_f32) -> f32 {
    apply_bbd5(f, t)
}

#[inline]
pub unsafe fn apply_ea99(f: *mut ImplUniform_f32, t: *mut tuple_IntervalOpenClosedTag_f32_f32) -> f32 {
    apply_ad77(f, t)
}

#[inline]
pub unsafe fn apply_3e40(f: *mut ImplUniform_f32, t: *mut tuple_IntervalOpenOpenTag_f32_f32) -> f32 { apply_5727(f, t) }

#[inline]
pub unsafe fn apply_5abb(f: *mut ImplUniform_f32, t: *mut tuple_f32_f32) -> f32 { apply_1ca7(f, t) }

#[inline]
pub unsafe fn apply_7e9a(f: *mut ImplUniform_i32, t: *mut tuple_IntervalClosedClosedTag_i32_i32) -> i32 {
    apply_4f70(f, t)
}

#[inline]
pub unsafe fn apply_5218(f: *mut ImplUniform_i32, t: *mut tuple_IntervalClosedOpenTag_i32_i32) -> i32 {
    apply_ef8f(f, t)
}

#[inline]
pub unsafe fn apply_109c(f: *mut ImplUniform_i32, t: *mut tuple_IntervalOpenClosedTag_i32_i32) -> i32 {
    apply_ca5d(f, t)
}

#[inline]
pub unsafe fn apply_e897(f: *mut ImplUniform_i32, t: *mut tuple_IntervalOpenOpenTag_i32_i32) -> i32 { apply_7e5a(f, t) }

#[inline]
pub unsafe fn apply_e886(f: *mut ImplUniform_i32, t: *mut tuple_i32_i32) -> i32 { apply_4ec1(f, t) }

#[inline]
pub unsafe fn apply_c173(f: *mut ImplUniform_i64, t: *mut tuple_IntervalClosedClosedTag_i64_i64) -> i64 {
    apply_1be7(f, t)
}

#[inline]
pub unsafe fn apply_3eec(f: *mut ImplUniform_i64, t: *mut tuple_IntervalClosedOpenTag_i64_i64) -> i64 {
    apply_ae2a(f, t)
}

#[inline]
pub unsafe fn apply_9483(f: *mut ImplUniform_i64, t: *mut tuple_IntervalOpenClosedTag_i64_i64) -> i64 {
    apply_0311(f, t)
}

#[inline]
pub unsafe fn apply_1c21(f: *mut ImplUniform_i64, t: *mut tuple_IntervalOpenOpenTag_i64_i64) -> i64 { apply_47f0(f, t) }

#[inline]
pub unsafe fn apply_794c(f: *mut ImplUniform_i64, t: *mut tuple_i64_i64) -> i64 { apply_da69(f, t) }

#[inline]
pub unsafe fn apply_309e(f: *mut ImplUniform_isize, t: *mut tuple_164c) -> isize { apply_2322(f, t) }

#[inline]
pub unsafe fn apply_02b6(f: *mut ImplUniform_isize, t: *mut tuple_974d) -> isize { apply_3e56(f, t) }

#[inline]
pub unsafe fn apply_2530(f: *mut ImplUniform_isize, t: *mut tuple_49f2) -> isize { apply_5fe2(f, t) }

#[inline]
pub unsafe fn apply_1fd4(f: *mut ImplUniform_isize, t: *mut tuple_IntervalOpenOpenTag_isize_isize) -> isize {
    apply_1a18(f, t)
}

#[inline]
pub unsafe fn apply_9fcd(f: *mut ImplUniform_isize, t: *mut tuple_isize_isize) -> isize { apply_adaf(f, t) }

#[inline]
pub unsafe fn apply_5ec2(f: *mut ImplUniform_i16, t: *mut tuple_IntervalClosedClosedTag_i16_i16) -> i16 {
    apply_7c96(f, t)
}

#[inline]
pub unsafe fn apply_d439(f: *mut ImplUniform_i16, t: *mut tuple_IntervalClosedOpenTag_i16_i16) -> i16 {
    apply_ae31(f, t)
}

#[inline]
pub unsafe fn apply_defd(f: *mut ImplUniform_i16, t: *mut tuple_IntervalOpenClosedTag_i16_i16) -> i16 {
    apply_04c7(f, t)
}

#[inline]
pub unsafe fn apply_e4ee(f: *mut ImplUniform_i16, t: *mut tuple_IntervalOpenOpenTag_i16_i16) -> i16 { apply_0dcf(f, t) }

#[inline]
pub unsafe fn apply_ef6a(f: *mut ImplUniform_i16, t: *mut tuple_i16_i16) -> i16 { apply_b5e6(f, t) }

#[inline]
pub unsafe fn apply_ecac(
    f: *mut local_ImplUniform_i8_e4ff7,
    t: *mut __Cr_tuple_IntervalClosedClosedTag_i8_i8_c640f,
) -> i8 {
    apply_ad47(f, t)
}

#[inline]
pub unsafe fn apply_0181(
    f: *mut local_ImplUniform_i8_e4ff7,
    t: *mut __Cr_tuple_IntervalClosedOpenTag_i8_i8_dd3cf,
) -> i8 {
    apply_ba4d(f, t)
}

#[inline]
pub unsafe fn apply_77e6(
    f: *mut local_ImplUniform_i8_e4ff7,
    t: *mut __Cr_tuple_IntervalOpenClosedTag_i8_i8_0e879,
) -> i8 {
    apply_809e(f, t)
}

#[inline]
pub unsafe fn apply_d75d(f: *mut local_ImplUniform_i8_e4ff7, t: *mut __Cr_tuple_IntervalOpenOpenTag_i8_i8_374aa) -> i8 {
    apply_8516(f, t)
}

#[inline]
pub unsafe fn apply_1a46(f: *mut local_ImplUniform_i8_e4ff7, t: *mut __Cr_tuple_i8_i8_a5fd9) -> i8 { apply_d71f(f, t) }

#[inline]
pub unsafe fn apply_ImplUniform_u8_ref_tuple_ref(f: *mut ImplUniform_u8, t: tuple) -> u8 {
    crate::test_::unittests::copies::lib::tuple::apply_ImplUniform_u8_ref_tuple_ref(f, t)
}

#[inline]
pub unsafe fn apply_1077(f: *mut ImplUniform_u8, t: *mut tuple_IntervalClosedClosedTag_u8_u8) -> u8 { apply_3365(f, t) }

#[inline]
pub unsafe fn apply_9985(f: *mut ImplUniform_u8, t: *mut tuple_IntervalClosedOpenTag_u8_u8) -> u8 { apply_d5ed(f, t) }

#[inline]
pub unsafe fn apply_317f(f: *mut ImplUniform_u8, t: *mut tuple_IntervalOpenClosedTag_u8_u8) -> u8 { apply_9072(f, t) }

#[inline]
pub unsafe fn apply_9601(f: *mut ImplUniform_u8, t: *mut tuple_IntervalOpenOpenTag_u8_u8) -> u8 { apply_b2ef(f, t) }

#[inline]
pub unsafe fn apply_ec87(f: *mut ImplUniform_u8, t: *mut tuple_u8_u8) -> u8 { apply_3e6a(f, t) }

#[inline]
pub unsafe fn apply_ImplUniform_u32_ref_tuple_ref(f: *mut ImplUniform_u32, t: tuple) -> u32 {
    crate::test_::unittests::copies::lib::tuple::apply_ImplUniform_u32_ref_tuple_ref(f, t)
}

#[inline]
pub unsafe fn apply_05b7(f: *mut ImplUniform_u32, t: *mut tuple_IntervalClosedClosedTag_u32_u32) -> u32 {
    apply_4574(f, t)
}

#[inline]
pub unsafe fn apply_66cd(f: *mut ImplUniform_u32, t: *mut tuple_IntervalClosedOpenTag_u32_u32) -> u32 {
    apply_1535(f, t)
}

#[inline]
pub unsafe fn apply_d1cb(f: *mut ImplUniform_u32, t: *mut tuple_IntervalOpenClosedTag_u32_u32) -> u32 {
    apply_f1cd(f, t)
}

#[inline]
pub unsafe fn apply_214f(f: *mut ImplUniform_u32, t: *mut tuple_IntervalOpenOpenTag_u32_u32) -> u32 { apply_7a7b(f, t) }

#[inline]
pub unsafe fn apply_e032(f: *mut ImplUniform_u32, t: *mut tuple_u32_u32) -> u32 { apply_8620(f, t) }

#[inline]
pub unsafe fn apply_ImplUniform_u64_ref_tuple_ref(f: *mut ImplUniform_u64, t: tuple) -> u64 {
    crate::test_::unittests::copies::lib::tuple::apply_ImplUniform_u64_ref_tuple_ref(f, t)
}

#[inline]
pub unsafe fn apply_7da9(f: *mut ImplUniform_u64, t: *mut tuple_IntervalClosedClosedTag_u64_u64) -> u64 {
    apply_54a0(f, t)
}

#[inline]
pub unsafe fn apply_8b96(f: *mut ImplUniform_u64, t: *mut tuple_IntervalClosedOpenTag_u64_u64) -> u64 {
    apply_be26(f, t)
}

#[inline]
pub unsafe fn apply_6dd4(f: *mut ImplUniform_u64, t: *mut tuple_IntervalOpenClosedTag_u64_u64) -> u64 {
    apply_5af4(f, t)
}

#[inline]
pub unsafe fn apply_8120(f: *mut ImplUniform_u64, t: *mut tuple_IntervalOpenOpenTag_u64_u64) -> u64 { apply_8c5f(f, t) }

#[inline]
pub unsafe fn apply_36f0(f: *mut ImplUniform_u64, t: *mut tuple_u64_u64) -> u64 { apply_caec(f, t) }

#[inline]
pub unsafe fn apply_ImplUniform_usize_ref_tuple_ref(f: *mut ImplUniform_usize, t: tuple) -> usize {
    crate::test_::unittests::copies::lib::tuple::apply_ImplUniform_usize_ref_tuple_ref(f, t)
}

#[inline]
pub unsafe fn apply_721f(f: *mut ImplUniform_usize, t: *mut tuple_7de6) -> usize { apply_29bc(f, t) }

#[inline]
pub unsafe fn apply_409b(f: *mut ImplUniform_usize, t: *mut tuple_6c09) -> usize { apply_5c8c(f, t) }

#[inline]
pub unsafe fn apply_00b9(f: *mut ImplUniform_usize, t: *mut tuple_7017) -> usize { apply_383a(f, t) }

#[inline]
pub unsafe fn apply_5338(f: *mut ImplUniform_usize, t: *mut tuple_IntervalOpenOpenTag_usize_usize) -> usize {
    apply_388a(f, t)
}

#[inline]
pub unsafe fn apply_a7c1(f: *mut ImplUniform_usize, t: *mut tuple_usize_usize) -> usize { apply_53a6(f, t) }

#[inline]
pub unsafe fn apply_ImplUniform_u16_ref_tuple_ref(f: *mut ImplUniform_u16, t: tuple) -> u16 {
    crate::test_::unittests::copies::lib::tuple::apply_ImplUniform_u16_ref_tuple_ref(f, t)
}

#[inline]
pub unsafe fn apply_c2cb(f: *mut ImplUniform_u16, t: *mut tuple_IntervalClosedClosedTag_u16_u16) -> u16 {
    apply_7a03(f, t)
}

#[inline]
pub unsafe fn apply_5666(f: *mut ImplUniform_u16, t: *mut tuple_IntervalClosedOpenTag_u16_u16) -> u16 {
    apply_ed55(f, t)
}

#[inline]
pub unsafe fn apply_c89c(f: *mut ImplUniform_u16, t: *mut tuple_IntervalOpenClosedTag_u16_u16) -> u16 {
    apply_1db5(f, t)
}

#[inline]
pub unsafe fn apply_21b7(f: *mut ImplUniform_u16, t: *mut tuple_IntervalOpenOpenTag_u16_u16) -> u16 { apply_55ee(f, t) }

#[inline]
pub unsafe fn apply_06f7(f: *mut ImplUniform_u16, t: *mut tuple_u16_u16) -> u16 { apply_dc7b(f, t) }

#[inline]
pub unsafe fn apply_ImplZipf_i8_ref_d0f4(f: *mut local_ImplZipf_i8_42dd0, t: *mut __Cr_tuple_i8_f64_f64_e6922) -> i8 {
    apply_ImplZipf_i8_ref_d891(f, t)
}

#[inline]
pub unsafe fn apply_ImplZipf_i32_ref_4fd6(f: *mut ImplZipf_i32, t: *mut tuple_i32_f64_f64) -> i32 {
    apply_ImplZipf_i32_ref_610b(f, t)
}

#[inline]
pub unsafe fn apply_ImplZipf_i64_ref_542b(f: *mut ImplZipf_i64, t: *mut tuple_i64_f64_f64) -> i64 {
    apply_ImplZipf_i64_ref_3d91(f, t)
}

#[inline]
pub unsafe fn apply_553f(f: *mut ImplZipf_isize, t: *mut tuple_isize_f64_f64) -> isize { apply_b5b9(f, t) }

#[inline]
pub unsafe fn apply_ImplZipf_i16_ref_ac84(f: *mut ImplZipf_i16, t: *mut tuple_i16_f64_f64) -> i16 {
    apply_ImplZipf_i16_ref_e758(f, t)
}

#[inline]
pub unsafe fn apply_ImplZipf_i8_ref_4cf2(f: *mut local_ImplZipf_i8_9241f, t: *mut __Cr_tuple_i8_f64_f64_eaddd) -> i8 {
    apply_ImplZipf_i8_ref_3cff(f, t)
}

#[inline]
pub unsafe fn apply_ImplZipf_u8_ref_6314(f: *mut ImplZipf_u8, t: *mut tuple_u8_f64_f64) -> u8 {
    apply_ImplZipf_u8_ref_b90b(f, t)
}

#[inline]
pub unsafe fn apply_ImplZipf_u32_ref_48cf(f: *mut ImplZipf_u32, t: *mut tuple_u32_f64_f64) -> u32 {
    apply_ImplZipf_u32_ref_5638(f, t)
}

#[inline]
pub unsafe fn apply_ImplZipf_u64_ref_6721(f: *mut ImplZipf_u64, t: *mut tuple_u64_f64_f64) -> u64 {
    apply_ImplZipf_u64_ref_21d3(f, t)
}

#[inline]
pub unsafe fn apply_fe83(f: *mut ImplZipf_usize, t: *mut tuple_usize_f64_f64) -> usize { apply_d41a(f, t) }

#[inline]
pub unsafe fn apply_ImplZipf_u16_ref_66bf(f: *mut ImplZipf_u16, t: *mut tuple_u16_f64_f64) -> u16 {
    apply_ImplZipf_u16_ref_2e8d(f, t)
}
