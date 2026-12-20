// Copyright 2022 Google LLC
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
// From third_party/fuzztest/src/fuzztest/internal/domains/value_mutation_helpers.h

use crate::lib::__bit::bit_width::bit_width_u8;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__vector::vector::{vector_BigO, vector_JsType, vector_i32, vector_i8, vector_u16};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::string::basic_string;
use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::third_party::abseil_cpp::absl::random::distributions::{
    IntervalClosedClosed, IntervalClosedOpen, IntervalOpenClosed, Uniform_f64_1e3e, Uniform_f64_40d2, Uniform_i32_5156,
    Uniform_i32_9d20, Uniform_i32_BitGenRef_ref, Uniform_i32_f09d, Uniform_i8_5775, Uniform_i8_79ee, Uniform_i8_bf4f,
    Uniform_u16_18be, Uniform_u16_2120, Uniform_u16_f8c1, Uniform_u32_4419, Uniform_u32_58d6, Uniform_u32_a270,
    Uniform_u8_0590, Uniform_u8_506e, Uniform_u8_d103, Uniform_usize_1748, Uniform_void_BitGenRef_ref_u32_usize,
};
use crate::test_::unittests::copies::lib::__bit::bit_width::bit_width_u32;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImpl_Init_Lambda, ArbitraryImpl_f64_Init_Lambda, ArbitraryImpl_f64_Mutate_Lambda_298,
    ArbitraryImpl_f64_Mutate_Lambda_299, ArbitraryImpl_f64_Mutate_Lambda_300, ArbitraryImpl_f64_Mutate_Lambda_301,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_mutation_helpers::{
    ApplyDictionaryMutationAndSavePermanentCandidate_Lambda_191,
    ApplyDictionaryMutationAndSavePermanentCandidate_Lambda_196, MemoryDictionaryMutation_Lambda_235,
    MemoryDictionaryMutation_Lambda_240,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl_Init_Lambda_101;
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{
    internal_ApplyIndex_2_Lambda_Lambda_54_1992f, internal_ApplyIndex_2_Lambda_Lambda_54_1bec6,
    internal_ApplyIndex_2_Lambda_Lambda_54_66fab, internal_ApplyIndex_2_Lambda_Lambda_54_a083b,
    internal_ApplyIndex_2_Lambda_Lambda_54_b06a5, internal_ApplyIndex_2_Lambda_Lambda_54_c706d,
    internal_ApplyIndex_2_Lambda_Lambda_54_cc184, internal_ApplyIndex_2_Lambda_Lambda_54_d6339,
    internal_ApplyIndex_3_Lambda_Lambda_54_0d9a1, internal_ApplyIndex_3_Lambda_Lambda_54_79df0,
    internal_ApplyIndex_3_Lambda_Lambda_54_a90ee, internal_ApplyIndex_3_Lambda_Lambda_54_d2ec7,
    internal_ApplyIndex_3_Lambda_Lambda_54_efd46, internal_ApplyIndex_4_Lambda_Lambda_54_0870f,
};
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    IntegerDictionary, TablesOfRecentCompares,
};

/// Random bit flip: minimal mutation to a field, it will converge
/// the hamming distance of a value to its target in constant steps.
pub unsafe fn RandomBitFlip_i8(mut prng: BitGenRef, val: *mut i8, range: usize) {
    let mut u = *val as u8;
    u ^= 1i32.wrapping_shl(Uniform_void_BitGenRef_ref_u32_usize(&raw mut prng, 0, range) as u32) as u8;
    *val = u as i8;
}

pub unsafe fn RandomBitFlip_i32(mut prng: BitGenRef, val: *mut i32, range: usize) {
    let mut u = *val as u32;
    u ^= 1u32.wrapping_shl(Uniform_void_BitGenRef_ref_u32_usize(&raw mut prng, 0, range) as u32);
    *val = u as i32;
}

pub unsafe fn RandomBitFlip_u8(mut prng: BitGenRef, val: *mut u8, range: usize) {
    let mut u = *val;
    u ^= 1i32.wrapping_shl(Uniform_void_BitGenRef_ref_u32_usize(&raw mut prng, 0, range) as u32) as u8;
    *val = u;
}

pub unsafe fn RandomBitFlip_u32(mut prng: BitGenRef, val: *mut u32, range: usize) {
    let mut u = *val;
    u ^= 1u32.wrapping_shl(Uniform_void_BitGenRef_ref_u32_usize(&raw mut prng, 0, range) as u32);
    *val = u;
}

pub unsafe fn RandomBitFlip_u16(mut prng: BitGenRef, val: *mut u16, range: usize) {
    let mut u = *val;
    u ^= 1i32.wrapping_shl(Uniform_void_BitGenRef_ref_u32_usize(&raw mut prng, 0, range) as u32) as u16;
    *val = u;
}

/// BitWidth of the value of val, specially handle uint12 and int128, because
/// they don't have overloads in absl::bit_width.
pub unsafe fn BitWidth_i8(val: i8) -> usize { bit_width_u8(val as u8) as usize }

pub unsafe fn BitWidth_i32(val: i32) -> usize { bit_width_u32(val as u32) as usize }

pub unsafe fn BitWidth_u32(val: u32) -> usize { bit_width_u32(val) as usize }

/// Given a parameter pack of functions `f`, run exactly one of the functions.
pub unsafe fn RunOne_Lambda_Lambda_Lambda_Lambda_BitGenRef_Lambda_Lambda_Lambda_Lambda_59(
    mut prng: BitGenRef,
    mut f: ArbitraryImpl_f64_Mutate_Lambda_298,
    mut f_3: ArbitraryImpl_f64_Mutate_Lambda_299,
    mut f_4: ArbitraryImpl_f64_Mutate_Lambda_300,
    mut f_5: ArbitraryImpl_f64_Mutate_Lambda_301,
) {
    internal_ApplyIndex_4_Lambda_Lambda_54_0870f(RunOne_Lambda_Lambda_Lambda_Lambda_Lambda {
        prng: &raw mut prng,
        f_1: &raw mut f,
        f_2: &raw mut f_3,
        f_3: &raw mut f_4,
        f_4: &raw mut f_5,
    });
}

pub unsafe fn internal_RunOne_Lambda_Lambda_BitGenRef_Lambda_Lambda_59_f83ac(
    mut prng: BitGenRef,
    mut f: ApplyDictionaryMutationAndSavePermanentCandidate_Lambda_191<vector_JsType>,
    mut f_3: ApplyDictionaryMutationAndSavePermanentCandidate_Lambda_196<vector_JsType>,
) {
    internal_ApplyIndex_2_Lambda_Lambda_54_a083b(internal_RunOne_Lambda_Lambda_Lambda_60_b2ab0 {
        prng: &raw mut prng,
        f_1: &raw mut f,
        f_2: &raw mut f_3,
    });
}

pub unsafe fn internal_RunOne_Lambda_Lambda_BitGenRef_Lambda_Lambda_59_10b96(
    mut prng: BitGenRef,
    mut f: ApplyDictionaryMutationAndSavePermanentCandidate_Lambda_191<vector_u16>,
    mut f_3: ApplyDictionaryMutationAndSavePermanentCandidate_Lambda_196<vector_u16>,
) {
    internal_ApplyIndex_2_Lambda_Lambda_54_c706d(internal_RunOne_Lambda_Lambda_Lambda_60_92cb1 {
        prng: &raw mut prng,
        f_1: &raw mut f,
        f_2: &raw mut f_3,
    });
}

pub unsafe fn internal_RunOne_Lambda_Lambda_BitGenRef_Lambda_Lambda_59_edc4d(
    mut prng: BitGenRef,
    mut f: ApplyDictionaryMutationAndSavePermanentCandidate_Lambda_191<vector_i32>,
    mut f_3: ApplyDictionaryMutationAndSavePermanentCandidate_Lambda_196<vector_i32>,
) {
    internal_ApplyIndex_2_Lambda_Lambda_54_1bec6(internal_RunOne_Lambda_Lambda_Lambda_60_89848 {
        prng: &raw mut prng,
        f_1: &raw mut f,
        f_2: &raw mut f_3,
    });
}

pub unsafe fn internal_RunOne_Lambda_Lambda_BitGenRef_Lambda_Lambda_59_a0668(
    mut prng: BitGenRef,
    mut f: ApplyDictionaryMutationAndSavePermanentCandidate_Lambda_191<basic_string<i8>>,
    mut f_3: ApplyDictionaryMutationAndSavePermanentCandidate_Lambda_196<basic_string<i8>>,
) {
    internal_ApplyIndex_2_Lambda_Lambda_54_d6339(internal_RunOne_Lambda_Lambda_Lambda_60_244e2 {
        prng: &raw mut prng,
        f_1: &raw mut f,
        f_2: &raw mut f_3,
    });
}

pub unsafe fn internal_RunOne_Lambda_Lambda_BitGenRef_Lambda_Lambda_59_cb9b6(
    mut prng: BitGenRef,
    mut f: MemoryDictionaryMutation_Lambda_235<vector_i32>,
    mut f_3: MemoryDictionaryMutation_Lambda_240<vector_i32>,
) {
    internal_ApplyIndex_2_Lambda_Lambda_54_66fab(internal_RunOne_Lambda_Lambda_Lambda_60_842a2 {
        prng: &raw mut prng,
        f_1: &raw mut f,
        f_2: &raw mut f_3,
    });
}

pub unsafe fn internal_RunOne_Lambda_Lambda_BitGenRef_Lambda_Lambda_59_2f932(
    mut prng: BitGenRef,
    mut f: MemoryDictionaryMutation_Lambda_235<vector_JsType>,
    mut f_3: MemoryDictionaryMutation_Lambda_240<vector_JsType>,
) {
    internal_ApplyIndex_2_Lambda_Lambda_54_1992f(internal_RunOne_Lambda_Lambda_Lambda_60_4a526 {
        prng: &raw mut prng,
        f_1: &raw mut f,
        f_2: &raw mut f_3,
    });
}

pub unsafe fn internal_RunOne_Lambda_Lambda_BitGenRef_Lambda_Lambda_59_6c49a(
    mut prng: BitGenRef,
    mut f: MemoryDictionaryMutation_Lambda_235<vector_u16>,
    mut f_3: MemoryDictionaryMutation_Lambda_240<vector_u16>,
) {
    internal_ApplyIndex_2_Lambda_Lambda_54_cc184(internal_RunOne_Lambda_Lambda_Lambda_60_767cd {
        prng: &raw mut prng,
        f_1: &raw mut f,
        f_2: &raw mut f_3,
    });
}

pub unsafe fn internal_RunOne_Lambda_Lambda_BitGenRef_Lambda_Lambda_59_5c936(
    mut prng: BitGenRef,
    mut f: MemoryDictionaryMutation_Lambda_235<basic_string<i8>>,
    mut f_3: MemoryDictionaryMutation_Lambda_240<basic_string<i8>>,
) {
    internal_ApplyIndex_2_Lambda_Lambda_54_b06a5(internal_RunOne_Lambda_Lambda_Lambda_60_270e9 {
        prng: &raw mut prng,
        f_1: &raw mut f,
        f_2: &raw mut f_3,
    });
}

pub unsafe fn internal_RunOne_Lambda_Lambda_Lambda_BitGenRef_Lambda_Lambda_Lambda_59_3d8b1(
    mut prng: BitGenRef,
    mut f: RandomWalkOrUniformOrDict_Lambda_129<u8>,
    mut f_3: RandomWalkOrUniformOrDict_Lambda_137<u8>,
    mut f_4: RandomWalkOrUniformOrDict_Lambda_144<u8>,
) {
    internal_ApplyIndex_3_Lambda_Lambda_54_0d9a1(internal_RunOne_Lambda_Lambda_Lambda_Lambda_60_a123f {
        prng: &raw mut prng,
        f_1: &raw mut f,
        f_2: &raw mut f_3,
        f_3: &raw mut f_4,
    });
}

pub unsafe fn internal_RunOne_Lambda_Lambda_Lambda_BitGenRef_Lambda_Lambda_Lambda_59_fd021(
    mut prng: BitGenRef,
    mut f: RandomWalkOrUniformOrDict_Lambda_129<u32>,
    mut f_3: RandomWalkOrUniformOrDict_Lambda_137<u32>,
    mut f_4: RandomWalkOrUniformOrDict_Lambda_144<u32>,
) {
    internal_ApplyIndex_3_Lambda_Lambda_54_79df0(internal_RunOne_Lambda_Lambda_Lambda_Lambda_60_c15ea {
        prng: &raw mut prng,
        f_1: &raw mut f,
        f_2: &raw mut f_3,
        f_3: &raw mut f_4,
    });
}

pub unsafe fn internal_RunOne_Lambda_Lambda_Lambda_BitGenRef_Lambda_Lambda_Lambda_59_5bc3a(
    mut prng: BitGenRef,
    mut f: RandomWalkOrUniformOrDict_Lambda_129<u16>,
    mut f_3: RandomWalkOrUniformOrDict_Lambda_137<u16>,
    mut f_4: RandomWalkOrUniformOrDict_Lambda_144<u16>,
) {
    internal_ApplyIndex_3_Lambda_Lambda_54_a90ee(internal_RunOne_Lambda_Lambda_Lambda_Lambda_60_373d5 {
        prng: &raw mut prng,
        f_1: &raw mut f,
        f_2: &raw mut f_3,
        f_3: &raw mut f_4,
    });
}

pub unsafe fn internal_RunOne_Lambda_Lambda_Lambda_BitGenRef_Lambda_Lambda_Lambda_59_e8a75(
    mut prng: BitGenRef,
    mut f: RandomWalkOrUniformOrDict_Lambda_129<i32>,
    mut f_3: RandomWalkOrUniformOrDict_Lambda_137<i32>,
    mut f_4: RandomWalkOrUniformOrDict_Lambda_144<i32>,
) {
    internal_ApplyIndex_3_Lambda_Lambda_54_d2ec7(internal_RunOne_Lambda_Lambda_Lambda_Lambda_60_aaf9f {
        prng: &raw mut prng,
        f_1: &raw mut f,
        f_2: &raw mut f_3,
        f_3: &raw mut f_4,
    });
}

pub unsafe fn internal_RunOne_Lambda_Lambda_Lambda_BitGenRef_Lambda_Lambda_Lambda_59_a950f(
    mut prng: BitGenRef,
    mut f: RandomWalkOrUniformOrDict_Lambda_129<i8>,
    mut f_3: RandomWalkOrUniformOrDict_Lambda_137<i8>,
    mut f_4: RandomWalkOrUniformOrDict_Lambda_144<i8>,
) {
    internal_ApplyIndex_3_Lambda_Lambda_54_efd46(internal_RunOne_Lambda_Lambda_Lambda_Lambda_60_61351 {
        prng: &raw mut prng,
        f_1: &raw mut f,
        f_2: &raw mut f_3,
        f_3: &raw mut f_4,
    });
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunOne_Lambda_Lambda_Lambda_Lambda_Lambda {
    pub prng: *mut BitGenRef,
    pub f_1: *mut ArbitraryImpl_f64_Mutate_Lambda_298,
    pub f_2: *mut ArbitraryImpl_f64_Mutate_Lambda_299,
    pub f_3: *mut ArbitraryImpl_f64_Mutate_Lambda_300,
    pub f_4: *mut ArbitraryImpl_f64_Mutate_Lambda_301,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RunOne_Lambda_60_2f3c7<F0, F1, F2> {
    pub prng: *mut BitGenRef,
    pub f_1: *mut F0,
    pub f_2: *mut F1,
    pub f_3: *mut F2,
}

pub type internal_RunOne_Lambda_Lambda_Lambda_Lambda_60_a123f = internal_RunOne_Lambda_60_2f3c7<
    RandomWalkOrUniformOrDict_Lambda_129<u8>,
    RandomWalkOrUniformOrDict_Lambda_137<u8>,
    RandomWalkOrUniformOrDict_Lambda_144<u8>,
>;

pub type internal_RunOne_Lambda_Lambda_Lambda_Lambda_60_c15ea = internal_RunOne_Lambda_60_2f3c7<
    RandomWalkOrUniformOrDict_Lambda_129<u32>,
    RandomWalkOrUniformOrDict_Lambda_137<u32>,
    RandomWalkOrUniformOrDict_Lambda_144<u32>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RunOne_Lambda_60_22d17<F0, F1> {
    pub prng: *mut BitGenRef,
    pub f_1: *mut F0,
    pub f_2: *mut F1,
}

pub type internal_RunOne_Lambda_Lambda_Lambda_60_b2ab0 = internal_RunOne_Lambda_60_22d17<
    ApplyDictionaryMutationAndSavePermanentCandidate_Lambda_191<vector_JsType>,
    ApplyDictionaryMutationAndSavePermanentCandidate_Lambda_196<vector_JsType>,
>;

pub type internal_RunOne_Lambda_Lambda_Lambda_60_842a2 = internal_RunOne_Lambda_60_22d17<
    MemoryDictionaryMutation_Lambda_235<vector_i32>,
    MemoryDictionaryMutation_Lambda_240<vector_i32>,
>;

pub type internal_RunOne_Lambda_Lambda_Lambda_60_92cb1 = internal_RunOne_Lambda_60_22d17<
    ApplyDictionaryMutationAndSavePermanentCandidate_Lambda_191<vector_u16>,
    ApplyDictionaryMutationAndSavePermanentCandidate_Lambda_196<vector_u16>,
>;

pub type internal_RunOne_Lambda_Lambda_Lambda_60_4a526 = internal_RunOne_Lambda_60_22d17<
    MemoryDictionaryMutation_Lambda_235<vector_JsType>,
    MemoryDictionaryMutation_Lambda_240<vector_JsType>,
>;

pub type internal_RunOne_Lambda_Lambda_Lambda_Lambda_60_373d5 = internal_RunOne_Lambda_60_2f3c7<
    RandomWalkOrUniformOrDict_Lambda_129<u16>,
    RandomWalkOrUniformOrDict_Lambda_137<u16>,
    RandomWalkOrUniformOrDict_Lambda_144<u16>,
>;

pub type internal_RunOne_Lambda_Lambda_Lambda_60_89848 = internal_RunOne_Lambda_60_22d17<
    ApplyDictionaryMutationAndSavePermanentCandidate_Lambda_191<vector_i32>,
    ApplyDictionaryMutationAndSavePermanentCandidate_Lambda_196<vector_i32>,
>;

pub type internal_RunOne_Lambda_Lambda_Lambda_60_767cd = internal_RunOne_Lambda_60_22d17<
    MemoryDictionaryMutation_Lambda_235<vector_u16>,
    MemoryDictionaryMutation_Lambda_240<vector_u16>,
>;

pub type internal_RunOne_Lambda_Lambda_Lambda_Lambda_60_aaf9f = internal_RunOne_Lambda_60_2f3c7<
    RandomWalkOrUniformOrDict_Lambda_129<i32>,
    RandomWalkOrUniformOrDict_Lambda_137<i32>,
    RandomWalkOrUniformOrDict_Lambda_144<i32>,
>;

pub type internal_RunOne_Lambda_Lambda_Lambda_60_270e9 = internal_RunOne_Lambda_60_22d17<
    MemoryDictionaryMutation_Lambda_235<basic_string<i8>>,
    MemoryDictionaryMutation_Lambda_240<basic_string<i8>>,
>;

pub type internal_RunOne_Lambda_Lambda_Lambda_60_244e2 = internal_RunOne_Lambda_60_22d17<
    ApplyDictionaryMutationAndSavePermanentCandidate_Lambda_191<basic_string<i8>>,
    ApplyDictionaryMutationAndSavePermanentCandidate_Lambda_196<basic_string<i8>>,
>;

pub type internal_RunOne_Lambda_Lambda_Lambda_Lambda_60_61351 = internal_RunOne_Lambda_60_2f3c7<
    RandomWalkOrUniformOrDict_Lambda_129<i8>,
    RandomWalkOrUniformOrDict_Lambda_137<i8>,
    RandomWalkOrUniformOrDict_Lambda_144<i8>,
>;

impl RunOne_Lambda_Lambda_Lambda_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_2dba(
        this: *const Self,
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
        I_4: integral_constant<usize>,
    ) {
        let i = Uniform_i32_BitGenRef_ref((*this).prng, 0, 4);
        if i as usize == I.to_usize::<0>() {
            ArbitraryImpl_f64_Mutate_Lambda_298::call((*this).f_1);
        }
        if i as usize == I_2.to_usize::<1>() {
            ArbitraryImpl_f64_Mutate_Lambda_299::call((*this).f_2);
        }
        if i as usize == I_3.to_usize::<2>() {
            ArbitraryImpl_f64_Mutate_Lambda_300::call((*this).f_3);
        }
        if i as usize == I_4.to_usize::<3>() {
            ArbitraryImpl_f64_Mutate_Lambda_301::call((*this).f_4);
        }
    }
}

impl internal_RunOne_Lambda_Lambda_Lambda_60_b2ab0 {
    #[inline]
    pub unsafe fn call_0412(this: *const Self, I: integral_constant<usize>, I_2: integral_constant<usize>) {
        let i = Uniform_i32_BitGenRef_ref((*this).prng, 0, 2);
        if i as usize == I.to_usize::<0>() {
            ApplyDictionaryMutationAndSavePermanentCandidate_Lambda_191::<vector_JsType>::internal_call_const_12976(
                (*this).f_1,
            );
        }
        if i as usize == I_2.to_usize::<1>() {
            ApplyDictionaryMutationAndSavePermanentCandidate_Lambda_196::<vector_JsType>::internal_call_const_b2f85(
                (*this).f_2,
            );
        }
    }
}

impl internal_RunOne_Lambda_Lambda_Lambda_60_92cb1 {
    #[inline]
    pub unsafe fn call_cf71(this: *const Self, I: integral_constant<usize>, I_2: integral_constant<usize>) {
        let i = Uniform_i32_BitGenRef_ref((*this).prng, 0, 2);
        if i as usize == I.to_usize::<0>() {
            ApplyDictionaryMutationAndSavePermanentCandidate_Lambda_191::<vector_u16>::internal_call_const_a3792(
                (*this).f_1,
            );
        }
        if i as usize == I_2.to_usize::<1>() {
            ApplyDictionaryMutationAndSavePermanentCandidate_Lambda_196::<vector_u16>::internal_call_const_b2f85(
                (*this).f_2,
            );
        }
    }
}

impl internal_RunOne_Lambda_Lambda_Lambda_60_89848 {
    #[inline]
    pub unsafe fn call_1055(this: *const Self, I: integral_constant<usize>, I_2: integral_constant<usize>) {
        let i = Uniform_i32_BitGenRef_ref((*this).prng, 0, 2);
        if i as usize == I.to_usize::<0>() {
            ApplyDictionaryMutationAndSavePermanentCandidate_Lambda_191::<vector_i32>::internal_call_const_fc560(
                (*this).f_1,
            );
        }
        if i as usize == I_2.to_usize::<1>() {
            ApplyDictionaryMutationAndSavePermanentCandidate_Lambda_196::<vector_i32>::internal_call_const_b2f85(
                (*this).f_2,
            );
        }
    }
}

impl internal_RunOne_Lambda_Lambda_Lambda_60_244e2 {
    #[inline]
    pub unsafe fn call_2395(this: *const Self, I: integral_constant<usize>, I_2: integral_constant<usize>) {
        let i = Uniform_i32_BitGenRef_ref((*this).prng, 0, 2);
        if i as usize == I.to_usize::<0>() {
            ApplyDictionaryMutationAndSavePermanentCandidate_Lambda_191::<basic_string<i8>>::internal_call_const_dff34(
                (*this).f_1,
            );
        }
        if i as usize == I_2.to_usize::<1>() {
            ApplyDictionaryMutationAndSavePermanentCandidate_Lambda_196::<basic_string<i8>>::internal_call_const_e5e11(
                (*this).f_2,
            );
        }
    }
}

impl internal_RunOne_Lambda_Lambda_Lambda_60_4a526 {
    #[inline]
    pub unsafe fn call_f6ec(this: *const Self, I: integral_constant<usize>, I_2: integral_constant<usize>) {
        let i = Uniform_i32_BitGenRef_ref((*this).prng, 0, 2);
        if i as usize == I.to_usize::<0>() {
            MemoryDictionaryMutation_Lambda_235::<vector_JsType>::internal_call_const_0757a((*this).f_1);
        }
        if i as usize == I_2.to_usize::<1>() {
            MemoryDictionaryMutation_Lambda_240::<vector_JsType>::internal_call_const_d9dad((*this).f_2);
        }
    }
}

impl internal_RunOne_Lambda_Lambda_Lambda_60_767cd {
    #[inline]
    pub unsafe fn call_2931(this: *const Self, I: integral_constant<usize>, I_2: integral_constant<usize>) {
        let i = Uniform_i32_BitGenRef_ref((*this).prng, 0, 2);
        if i as usize == I.to_usize::<0>() {
            MemoryDictionaryMutation_Lambda_235::<vector_u16>::internal_call_const_42660((*this).f_1);
        }
        if i as usize == I_2.to_usize::<1>() {
            MemoryDictionaryMutation_Lambda_240::<vector_u16>::internal_call_const_d9dad((*this).f_2);
        }
    }
}

impl internal_RunOne_Lambda_Lambda_Lambda_60_270e9 {
    #[inline]
    pub unsafe fn call_08aa(this: *const Self, I: integral_constant<usize>, I_2: integral_constant<usize>) {
        let i = Uniform_i32_BitGenRef_ref((*this).prng, 0, 2);
        if i as usize == I.to_usize::<0>() {
            MemoryDictionaryMutation_Lambda_235::<basic_string<i8>>::internal_call_const_70e79((*this).f_1);
        }
        if i as usize == I_2.to_usize::<1>() {
            MemoryDictionaryMutation_Lambda_240::<basic_string<i8>>::internal_call_const_1ef36((*this).f_2);
        }
    }
}

impl internal_RunOne_Lambda_Lambda_Lambda_60_842a2 {
    #[inline]
    pub unsafe fn call_0788(this: *const Self, I: integral_constant<usize>, I_2: integral_constant<usize>) {
        let i = Uniform_i32_BitGenRef_ref((*this).prng, 0, 2);
        if i as usize == I.to_usize::<0>() {
            MemoryDictionaryMutation_Lambda_235::<vector_i32>::internal_call_const_610fa((*this).f_1);
        }
        if i as usize == I_2.to_usize::<1>() {
            MemoryDictionaryMutation_Lambda_240::<vector_i32>::internal_call_const_d9dad((*this).f_2);
        }
    }
}

impl internal_RunOne_Lambda_Lambda_Lambda_Lambda_60_61351 {
    #[inline]
    pub unsafe fn call_90df(
        this: *const Self,
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
    ) {
        let i = Uniform_i32_BitGenRef_ref((*this).prng, 0, 3);
        if i as usize == I.to_usize::<0>() {
            RandomWalkOrUniformOrDict_Lambda_129::<i8>::internal_call_const_33cec((*this).f_1);
        }
        if i as usize == I_2.to_usize::<1>() {
            RandomWalkOrUniformOrDict_Lambda_137::<i8>::internal_call_const_5c0c1((*this).f_2);
        }
        if i as usize == I_3.to_usize::<2>() {
            RandomWalkOrUniformOrDict_Lambda_144::<i8>::internal_call_const_6331f((*this).f_3);
        }
    }
}

impl internal_RunOne_Lambda_Lambda_Lambda_Lambda_60_aaf9f {
    #[inline]
    pub unsafe fn call_c55c(
        this: *const Self,
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
    ) {
        let i = Uniform_i32_BitGenRef_ref((*this).prng, 0, 3);
        if i as usize == I.to_usize::<0>() {
            RandomWalkOrUniformOrDict_Lambda_129::<i32>::internal_call_const_78a7e((*this).f_1);
        }
        if i as usize == I_2.to_usize::<1>() {
            RandomWalkOrUniformOrDict_Lambda_137::<i32>::internal_call_const_ce618((*this).f_2);
        }
        if i as usize == I_3.to_usize::<2>() {
            RandomWalkOrUniformOrDict_Lambda_144::<i32>::internal_call_const_984d1((*this).f_3);
        }
    }
}

impl internal_RunOne_Lambda_Lambda_Lambda_Lambda_60_c15ea {
    #[inline]
    pub unsafe fn call_a265(
        this: *const Self,
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
    ) {
        let i = Uniform_i32_BitGenRef_ref((*this).prng, 0, 3);
        if i as usize == I.to_usize::<0>() {
            RandomWalkOrUniformOrDict_Lambda_129::<u32>::internal_call_const_153dd((*this).f_1);
        }
        if i as usize == I_2.to_usize::<1>() {
            RandomWalkOrUniformOrDict_Lambda_137::<u32>::internal_call_const_67ec6((*this).f_2);
        }
        if i as usize == I_3.to_usize::<2>() {
            RandomWalkOrUniformOrDict_Lambda_144::<u32>::internal_call_const_91af1((*this).f_3);
        }
    }
}

impl internal_RunOne_Lambda_Lambda_Lambda_Lambda_60_a123f {
    #[inline]
    pub unsafe fn call_a0df(
        this: *const Self,
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
    ) {
        let i = Uniform_i32_BitGenRef_ref((*this).prng, 0, 3);
        if i as usize == I.to_usize::<0>() {
            RandomWalkOrUniformOrDict_Lambda_129::<u8>::internal_call_const_35daa((*this).f_1);
        }
        if i as usize == I_2.to_usize::<1>() {
            RandomWalkOrUniformOrDict_Lambda_137::<u8>::internal_call_const_17bb1((*this).f_2);
        }
        if i as usize == I_3.to_usize::<2>() {
            RandomWalkOrUniformOrDict_Lambda_144::<u8>::internal_call_const_36565((*this).f_3);
        }
    }
}

impl internal_RunOne_Lambda_Lambda_Lambda_Lambda_60_373d5 {
    #[inline]
    pub unsafe fn call_b732(
        this: *const Self,
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
    ) {
        let i = Uniform_i32_BitGenRef_ref((*this).prng, 0, 3);
        if i as usize == I.to_usize::<0>() {
            RandomWalkOrUniformOrDict_Lambda_129::<u16>::internal_call_const_18c3e((*this).f_1);
        }
        if i as usize == I_2.to_usize::<1>() {
            RandomWalkOrUniformOrDict_Lambda_137::<u16>::internal_call_const_67972((*this).f_2);
        }
        if i as usize == I_3.to_usize::<2>() {
            RandomWalkOrUniformOrDict_Lambda_144::<u16>::internal_call_const_38dd7((*this).f_3);
        }
    }
}

pub unsafe fn ChooseOneOr_array_f64_8_Lambda(
    values: *const __Cr_array_b7f31<f64, 8>,
    mut prng: BitGenRef,
    f: ArbitraryImpl_f64_Init_Lambda,
) -> f64 {
    let i = Uniform_usize_1748(
        IntervalClosedClosed,
        &raw mut prng,
        0,
        __Cr_array_b7f31::<f64, 8>::__Cr_size_const_4e757(values),
    );
    if i < __Cr_array_b7f31::<f64, 8>::__Cr_size_const_4e757(values) {
        *__Cr_array_b7f31::<f64, 8>::op_index_const(values, i)
    } else {
        ArbitraryImpl_f64_Init_Lambda::call(&raw const f)
    }
}

pub unsafe fn ChooseOneOr_array_i32_4_Lambda(
    values: *const __Cr_array_b7f31<i32, 4>,
    mut prng: BitGenRef,
    f: ArbitraryImpl_Init_Lambda<i32>,
) -> i32 {
    let i = Uniform_usize_1748(IntervalClosedClosed, &raw mut prng, 0, (*values).__Cr_size_const_2ee19());
    if i < (*values).__Cr_size_const_2ee19() {
        *__Cr_array_b7f31::<i32, 4>::op_index_const(values, i)
    } else {
        ArbitraryImpl_Init_Lambda::<i32>::internal_call_const_7f9c4(&raw const f)
    }
}

pub unsafe fn ChooseOneOr_array_u32_4_Lambda(
    values: *const __Cr_array_b7f31<u32, 4>,
    mut prng: BitGenRef,
    f: ArbitraryImpl_Init_Lambda<u32>,
) -> u32 {
    let i = Uniform_usize_1748(IntervalClosedClosed, &raw mut prng, 0, (*values).__Cr_size_const_2ee19());
    if i < (*values).__Cr_size_const_2ee19() {
        *__Cr_array_b7f31::<u32, 4>::op_index_const(values, i)
    } else {
        ArbitraryImpl_Init_Lambda::<u32>::internal_call_const_59244(&raw const f)
    }
}

pub unsafe fn ChooseOneOr_array_u16_4_Lambda(
    values: *const __Cr_array_b7f31<u16, 4>,
    mut prng: BitGenRef,
    f: ArbitraryImpl_Init_Lambda<u16>,
) -> u16 {
    let i = Uniform_usize_1748(IntervalClosedClosed, &raw mut prng, 0, (*values).__Cr_size_const_2ee19());
    if i < (*values).__Cr_size_const_2ee19() {
        *__Cr_array_b7f31::<u16, 4>::op_index_const(values, i)
    } else {
        ArbitraryImpl_Init_Lambda::<u16>::internal_call_const_845d1(&raw const f)
    }
}

pub unsafe fn ChooseOneOr_vector_i8_Lambda(
    values: *const vector_i8,
    mut prng: BitGenRef,
    f: InRangeImpl_Init_Lambda_101<i8>,
) -> i8 {
    let i = Uniform_usize_1748(IntervalClosedClosed, &raw mut prng, 0, vector_i8::size(values));
    if i < vector_i8::size(values) {
        *vector_i8::op_index_const(values, i)
    } else {
        InRangeImpl_Init_Lambda_101::<i8>::internal_call_const_e4ccd(&raw const f)
    }
}

pub unsafe fn ChooseOneOr_vector_i32_Lambda(
    values: *const vector_i32,
    mut prng: BitGenRef,
    f: InRangeImpl_Init_Lambda_101<i32>,
) -> i32 {
    let i = Uniform_usize_1748(IntervalClosedClosed, &raw mut prng, 0, vector_i32::size(values));
    if i < vector_i32::size(values) {
        *vector_i32::op_index_const(values, i)
    } else {
        InRangeImpl_Init_Lambda_101::<i32>::internal_call_const_49f2b(&raw const f)
    }
}

pub unsafe fn ChooseOneOr_vector_u8_Lambda(
    values: *const vector_JsType,
    mut prng: BitGenRef,
    f: InRangeImpl_Init_Lambda_101<u8>,
) -> u8 {
    let i = Uniform_usize_1748(IntervalClosedClosed, &raw mut prng, 0, vector_JsType::size(values));
    if i < vector_JsType::size(values) {
        *vector_JsType::op_index_const(values, i)
    } else {
        InRangeImpl_Init_Lambda_101::<u8>::internal_call_const_757aa(&raw const f)
    }
}

pub unsafe fn ChooseOneOr_vector_u32_Lambda(
    values: *const vector_BigO,
    mut prng: BitGenRef,
    f: InRangeImpl_Init_Lambda_101<u32>,
) -> u32 {
    let i = Uniform_usize_1748(IntervalClosedClosed, &raw mut prng, 0, vector_BigO::size(values));
    if i < vector_BigO::size(values) {
        *vector_BigO::op_index_const(values, i)
    } else {
        InRangeImpl_Init_Lambda_101::<u32>::internal_call_const_f266b(&raw const f)
    }
}

pub unsafe fn SampleFromUniformRange_i8(mut prng: BitGenRef, min: i8, max: i8) -> i8 {
    Uniform_i8_5775(IntervalClosedClosed, &raw mut prng, min, max)
}

pub unsafe fn SampleFromUniformRange_i32(mut prng: BitGenRef, min: i32, max: i32) -> i32 {
    Uniform_i32_9d20(IntervalClosedClosed, &raw mut prng, min, max)
}

pub unsafe fn SampleFromUniformRange_u8(mut prng: BitGenRef, min: u8, max: u8) -> u8 {
    Uniform_u8_506e(IntervalClosedClosed, &raw mut prng, min, max)
}

pub unsafe fn SampleFromUniformRange_u32(mut prng: BitGenRef, min: u32, max: u32) -> u32 {
    Uniform_u32_a270(IntervalClosedClosed, &raw mut prng, min, max)
}

pub unsafe fn SampleFromUniformRange_u16(mut prng: BitGenRef, min: u16, max: u16) -> u16 {
    Uniform_u16_2120(IntervalClosedClosed, &raw mut prng, min, max)
}

/// Randomly apply Randomwalk or Uniform distribution or dictionary to mutate
/// the val:
///  RandomWalk: converge the absolute distance of a value to its target
///  more efficiently.
///  Uniform Distribution: go across some non-linear boundary that cannot
///  be solved by bit flipping or randomwalk.
///  Dictionary: if applicable, choose randomly from the dictionary. if
///  dictionary fails to mutate, fall back to uniform.
pub unsafe fn RandomWalkOrUniformOrDict_5_i8_IntegerDictionary_i8(
    mut prng: BitGenRef,
    val: *mut i8,
    mut min: i8,
    mut max: i8,
    mut cmp_tables: *const TablesOfRecentCompares,
    temporary_dict: *const IntegerDictionary<i8>,
    permanent_dict: *const IntegerDictionary<i8>,
    permanent_dict_candidate: *mut __Cr_optional_15d95<i8>,
) {
    let is_memory_dictionary_compatible_integer =
        size_of::<i8>() == 1 || size_of::<i8>() == 2 || size_of::<i8>() == 4 || size_of::<i8>() == 8;
    let can_use_memory_dictionary = is_memory_dictionary_compatible_integer && !cmp_tables.is_null();
    let action_count: i32 = 2i32.wrapping_add(can_use_memory_dictionary as i32);
    let mut action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, action_count);
    // Random walk.
    let is_1 = action == 0;
    action = action.wrapping_sub(1);
    if is_1 {
        if (max as i32 / 2).wrapping_sub(min as i32 / 2) <= 5 {
            *val = SampleFromUniformRange_i8(prng, min, max);
        } else {
            let mut lo = min;
            let mut hi = max;
            if *val as i32 > (lo as i32).wrapping_add(5) {
                lo = (*val).wrapping_sub(5);
            }
            if (*val as i32) < (hi as i32).wrapping_sub(5) {
                hi = (*val).wrapping_add(5);
            }
            *val = SampleFromUniformRange_i8(prng, lo, hi);
        }
        return;
    }
    // Random choose.
    let is_2 = action == 0;
    action = action.wrapping_sub(1);
    if is_2 {
        *val = SampleFromUniformRange_i8(prng, min, max);
        return;
    }
    // Dictionary
    if can_use_memory_dictionary {
        let is_3 = action == 0;
        action = action.wrapping_sub(1);
        if is_3 {
            internal_RunOne_Lambda_Lambda_Lambda_BitGenRef_Lambda_Lambda_Lambda_59_a950f(
                prng,
                RandomWalkOrUniformOrDict_Lambda_129::<i8> {
                    temporary_dict,
                    val,
                    prng: &raw mut prng,
                    min: &raw mut min,
                    max: &raw mut max,
                    permanent_dict_candidate,
                },
                RandomWalkOrUniformOrDict_Lambda_137::<i8> {
                    permanent_dict,
                    val,
                    prng: &raw mut prng,
                    min: &raw mut min,
                    max: &raw mut max,
                },
                RandomWalkOrUniformOrDict_Lambda_144::<i8> {
                    val,
                    prng: &raw mut prng,
                    cmp_tables: &raw mut cmp_tables,
                    min: &raw mut min,
                    max: &raw mut max,
                },
            );
        }
    }
}

pub unsafe fn RandomWalkOrUniformOrDict_5_i32_IntegerDictionary_i32(
    mut prng: BitGenRef,
    val: *mut i32,
    mut min: i32,
    mut max: i32,
    mut cmp_tables: *const TablesOfRecentCompares,
    temporary_dict: *const IntegerDictionary<i32>,
    permanent_dict: *const IntegerDictionary<i32>,
    permanent_dict_candidate: *mut __Cr_optional_15d95<i32>,
) {
    let is_memory_dictionary_compatible_integer =
        size_of::<i32>() == 1 || size_of::<i32>() == 2 || size_of::<i32>() == 4 || size_of::<i32>() == 8;
    let can_use_memory_dictionary = is_memory_dictionary_compatible_integer && !cmp_tables.is_null();
    let action_count: i32 = 2i32.wrapping_add(can_use_memory_dictionary as i32);
    let mut action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, action_count);
    // Random walk.
    let is_1 = action == 0;
    action = action.wrapping_sub(1);
    if is_1 {
        if (max / 2).wrapping_sub(min / 2) <= 5 {
            *val = SampleFromUniformRange_i32(prng, min, max);
        } else {
            let mut lo = min;
            let mut hi = max;
            if *val > lo.wrapping_add(5) {
                lo = (*val).wrapping_sub(5);
            }
            if *val < hi.wrapping_sub(5) {
                hi = (*val).wrapping_add(5);
            }
            *val = SampleFromUniformRange_i32(prng, lo, hi);
        }
        return;
    }
    // Random choose.
    let is_2 = action == 0;
    action = action.wrapping_sub(1);
    if is_2 {
        *val = SampleFromUniformRange_i32(prng, min, max);
        return;
    }
    // Dictionary
    if can_use_memory_dictionary {
        let is_3 = action == 0;
        action = action.wrapping_sub(1);
        if is_3 {
            internal_RunOne_Lambda_Lambda_Lambda_BitGenRef_Lambda_Lambda_Lambda_59_e8a75(
                prng,
                RandomWalkOrUniformOrDict_Lambda_129::<i32> {
                    temporary_dict,
                    val,
                    prng: &raw mut prng,
                    min: &raw mut min,
                    max: &raw mut max,
                    permanent_dict_candidate,
                },
                RandomWalkOrUniformOrDict_Lambda_137::<i32> {
                    permanent_dict,
                    val,
                    prng: &raw mut prng,
                    min: &raw mut min,
                    max: &raw mut max,
                },
                RandomWalkOrUniformOrDict_Lambda_144::<i32> {
                    val,
                    prng: &raw mut prng,
                    cmp_tables: &raw mut cmp_tables,
                    min: &raw mut min,
                    max: &raw mut max,
                },
            );
        }
    }
}

pub unsafe fn RandomWalkOrUniformOrDict_5_u8_IntegerDictionary_u8(
    mut prng: BitGenRef,
    val: *mut u8,
    mut min: u8,
    mut max: u8,
    mut cmp_tables: *const TablesOfRecentCompares,
    temporary_dict: *const IntegerDictionary<u8>,
    permanent_dict: *const IntegerDictionary<u8>,
    permanent_dict_candidate: *mut __Cr_optional_15d95<u8>,
) {
    let is_memory_dictionary_compatible_integer =
        size_of::<u8>() == 1 || size_of::<u8>() == 2 || size_of::<u8>() == 4 || size_of::<u8>() == 8;
    let can_use_memory_dictionary = is_memory_dictionary_compatible_integer && !cmp_tables.is_null();
    let action_count: i32 = 2i32.wrapping_add(can_use_memory_dictionary as i32);
    let mut action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, action_count);
    // Random walk.
    let is_1 = action == 0;
    action = action.wrapping_sub(1);
    if is_1 {
        if (max as i32 / 2).wrapping_sub(min as i32 / 2) <= 5 {
            *val = SampleFromUniformRange_u8(prng, min, max);
        } else {
            let mut lo = min;
            let mut hi = max;
            if *val as i32 > (lo as i32).wrapping_add(5) {
                lo = (*val).wrapping_sub(5);
            }
            if (*val as i32) < (hi as i32).wrapping_sub(5) {
                hi = (*val).wrapping_add(5);
            }
            *val = SampleFromUniformRange_u8(prng, lo, hi);
        }
        return;
    }
    // Random choose.
    let is_2 = action == 0;
    action = action.wrapping_sub(1);
    if is_2 {
        *val = SampleFromUniformRange_u8(prng, min, max);
        return;
    }
    // Dictionary
    if can_use_memory_dictionary {
        let is_3 = action == 0;
        action = action.wrapping_sub(1);
        if is_3 {
            internal_RunOne_Lambda_Lambda_Lambda_BitGenRef_Lambda_Lambda_Lambda_59_3d8b1(
                prng,
                RandomWalkOrUniformOrDict_Lambda_129::<u8> {
                    temporary_dict,
                    val,
                    prng: &raw mut prng,
                    min: &raw mut min,
                    max: &raw mut max,
                    permanent_dict_candidate,
                },
                RandomWalkOrUniformOrDict_Lambda_137::<u8> {
                    permanent_dict,
                    val,
                    prng: &raw mut prng,
                    min: &raw mut min,
                    max: &raw mut max,
                },
                RandomWalkOrUniformOrDict_Lambda_144::<u8> {
                    val,
                    prng: &raw mut prng,
                    cmp_tables: &raw mut cmp_tables,
                    min: &raw mut min,
                    max: &raw mut max,
                },
            );
        }
    }
}

pub unsafe fn RandomWalkOrUniformOrDict_5_u32_IntegerDictionary_u32(
    mut prng: BitGenRef,
    val: *mut u32,
    mut min: u32,
    mut max: u32,
    mut cmp_tables: *const TablesOfRecentCompares,
    temporary_dict: *const IntegerDictionary<u32>,
    permanent_dict: *const IntegerDictionary<u32>,
    permanent_dict_candidate: *mut __Cr_optional_15d95<u32>,
) {
    let is_memory_dictionary_compatible_integer =
        size_of::<u32>() == 1 || size_of::<u32>() == 2 || size_of::<u32>() == 4 || size_of::<u32>() == 8;
    let can_use_memory_dictionary = is_memory_dictionary_compatible_integer && !cmp_tables.is_null();
    let action_count: i32 = 2i32.wrapping_add(can_use_memory_dictionary as i32);
    let mut action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, action_count);
    // Random walk.
    let is_1 = action == 0;
    action = action.wrapping_sub(1);
    if is_1 {
        if (max / 2).wrapping_sub(min / 2) <= 5 {
            *val = SampleFromUniformRange_u32(prng, min, max);
        } else {
            let mut lo = min;
            let mut hi = max;
            if *val > lo.wrapping_add(5) {
                lo = (*val).wrapping_sub(5);
            }
            if *val < hi.wrapping_sub(5) {
                hi = (*val).wrapping_add(5);
            }
            *val = SampleFromUniformRange_u32(prng, lo, hi);
        }
        return;
    }
    // Random choose.
    let is_2 = action == 0;
    action = action.wrapping_sub(1);
    if is_2 {
        *val = SampleFromUniformRange_u32(prng, min, max);
        return;
    }
    // Dictionary
    if can_use_memory_dictionary {
        let is_3 = action == 0;
        action = action.wrapping_sub(1);
        if is_3 {
            internal_RunOne_Lambda_Lambda_Lambda_BitGenRef_Lambda_Lambda_Lambda_59_fd021(
                prng,
                RandomWalkOrUniformOrDict_Lambda_129::<u32> {
                    temporary_dict,
                    val,
                    prng: &raw mut prng,
                    min: &raw mut min,
                    max: &raw mut max,
                    permanent_dict_candidate,
                },
                RandomWalkOrUniformOrDict_Lambda_137::<u32> {
                    permanent_dict,
                    val,
                    prng: &raw mut prng,
                    min: &raw mut min,
                    max: &raw mut max,
                },
                RandomWalkOrUniformOrDict_Lambda_144::<u32> {
                    val,
                    prng: &raw mut prng,
                    cmp_tables: &raw mut cmp_tables,
                    min: &raw mut min,
                    max: &raw mut max,
                },
            );
        }
    }
}

pub unsafe fn RandomWalkOrUniformOrDict_5_u16_IntegerDictionary_u16(
    mut prng: BitGenRef,
    val: *mut u16,
    mut min: u16,
    mut max: u16,
    mut cmp_tables: *const TablesOfRecentCompares,
    temporary_dict: *const IntegerDictionary<u16>,
    permanent_dict: *const IntegerDictionary<u16>,
    permanent_dict_candidate: *mut __Cr_optional_15d95<u16>,
) {
    let is_memory_dictionary_compatible_integer =
        size_of::<u16>() == 1 || size_of::<u16>() == 2 || size_of::<u16>() == 4 || size_of::<u16>() == 8;
    let can_use_memory_dictionary = is_memory_dictionary_compatible_integer && !cmp_tables.is_null();
    let action_count: i32 = 2i32.wrapping_add(can_use_memory_dictionary as i32);
    let mut action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, action_count);
    // Random walk.
    let is_1 = action == 0;
    action = action.wrapping_sub(1);
    if is_1 {
        if (max as i32 / 2).wrapping_sub(min as i32 / 2) <= 5 {
            *val = SampleFromUniformRange_u16(prng, min, max);
        } else {
            let mut lo = min;
            let mut hi = max;
            if *val as i32 > (lo as i32).wrapping_add(5) {
                lo = (*val).wrapping_sub(5);
            }
            if (*val as i32) < (hi as i32).wrapping_sub(5) {
                hi = (*val).wrapping_add(5);
            }
            *val = SampleFromUniformRange_u16(prng, lo, hi);
        }
        return;
    }
    // Random choose.
    let is_2 = action == 0;
    action = action.wrapping_sub(1);
    if is_2 {
        *val = SampleFromUniformRange_u16(prng, min, max);
        return;
    }
    // Dictionary
    if can_use_memory_dictionary {
        let is_3 = action == 0;
        action = action.wrapping_sub(1);
        if is_3 {
            internal_RunOne_Lambda_Lambda_Lambda_BitGenRef_Lambda_Lambda_Lambda_59_5bc3a(
                prng,
                RandomWalkOrUniformOrDict_Lambda_129::<u16> {
                    temporary_dict,
                    val,
                    prng: &raw mut prng,
                    min: &raw mut min,
                    max: &raw mut max,
                    permanent_dict_candidate,
                },
                RandomWalkOrUniformOrDict_Lambda_137::<u16> {
                    permanent_dict,
                    val,
                    prng: &raw mut prng,
                    min: &raw mut min,
                    max: &raw mut max,
                },
                RandomWalkOrUniformOrDict_Lambda_144::<u16> {
                    val,
                    prng: &raw mut prng,
                    cmp_tables: &raw mut cmp_tables,
                    min: &raw mut min,
                    max: &raw mut max,
                },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomWalkOrUniformOrDict_Lambda_129<T> {
    pub temporary_dict: *const IntegerDictionary<T>,
    pub val: *mut T,
    pub prng: *mut BitGenRef,
    pub min: *mut T,
    pub max: *mut T,
    pub permanent_dict_candidate: *mut __Cr_optional_15d95<T>,
}

impl RandomWalkOrUniformOrDict_Lambda_129<i8> {
    #[inline]
    pub unsafe fn internal_call_const_33cec(this: *const Self) {
        if IntegerDictionary::<i8>::IsEmpty((*this).temporary_dict) {
            *(*this).val = SampleFromUniformRange_i8(*(*this).prng, *(*this).min, *(*this).max);
        } else {
            *(*this).val = IntegerDictionary::<i8>::GetRandomSavedEntry((*this).temporary_dict, *(*this).prng);
            *(*this).permanent_dict_candidate = __Cr_optional_15d95::<i8>::__Cr_new_T_389_124fd(*(*this).val);
        }
    }
}

impl RandomWalkOrUniformOrDict_Lambda_129<i32> {
    #[inline]
    pub unsafe fn internal_call_const_78a7e(this: *const Self) {
        if IntegerDictionary::<i32>::IsEmpty((*this).temporary_dict) {
            *(*this).val = SampleFromUniformRange_i32(*(*this).prng, *(*this).min, *(*this).max);
        } else {
            *(*this).val = IntegerDictionary::<i32>::GetRandomSavedEntry((*this).temporary_dict, *(*this).prng);
            __Cr_optional_15d95::<i32>::__Cr_op_assign_T_23e35(
                (*this).permanent_dict_candidate,
                &mut __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(*(*this).val),
            );
        }
    }
}

impl RandomWalkOrUniformOrDict_Lambda_129<u8> {
    #[inline]
    pub unsafe fn internal_call_const_35daa(this: *const Self) {
        if IntegerDictionary::<u8>::IsEmpty((*this).temporary_dict) {
            *(*this).val = SampleFromUniformRange_u8(*(*this).prng, *(*this).min, *(*this).max);
        } else {
            *(*this).val = IntegerDictionary::<u8>::GetRandomSavedEntry((*this).temporary_dict, *(*this).prng);
            *(*this).permanent_dict_candidate = __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(*(*this).val);
        }
    }
}

impl RandomWalkOrUniformOrDict_Lambda_129<u32> {
    #[inline]
    pub unsafe fn internal_call_const_153dd(this: *const Self) {
        if IntegerDictionary::<u32>::IsEmpty((*this).temporary_dict) {
            *(*this).val = SampleFromUniformRange_u32(*(*this).prng, *(*this).min, *(*this).max);
        } else {
            *(*this).val = IntegerDictionary::<u32>::GetRandomSavedEntry((*this).temporary_dict, *(*this).prng);
            __Cr_optional_15d95::<u32>::__Cr_op_assign_T_23e35(
                (*this).permanent_dict_candidate,
                &mut __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(*(*this).val),
            );
        }
    }
}

impl RandomWalkOrUniformOrDict_Lambda_129<u16> {
    #[inline]
    pub unsafe fn internal_call_const_18c3e(this: *const Self) {
        if IntegerDictionary::<u16>::IsEmpty((*this).temporary_dict) {
            *(*this).val = SampleFromUniformRange_u16(*(*this).prng, *(*this).min, *(*this).max);
        } else {
            *(*this).val = IntegerDictionary::<u16>::GetRandomSavedEntry((*this).temporary_dict, *(*this).prng);
            __Cr_optional_15d95::<u16>::__Cr_op_assign_T_23e35(
                (*this).permanent_dict_candidate,
                &mut __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(*(*this).val),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomWalkOrUniformOrDict_Lambda_137<T> {
    pub permanent_dict: *const IntegerDictionary<T>,
    pub val: *mut T,
    pub prng: *mut BitGenRef,
    pub min: *mut T,
    pub max: *mut T,
}

impl RandomWalkOrUniformOrDict_Lambda_137<i8> {
    #[inline]
    pub unsafe fn internal_call_const_5c0c1(this: *const Self) {
        if IntegerDictionary::<i8>::IsEmpty((*this).permanent_dict) {
            *(*this).val = SampleFromUniformRange_i8(*(*this).prng, *(*this).min, *(*this).max);
        } else {
            *(*this).val = IntegerDictionary::<i8>::GetRandomSavedEntry((*this).permanent_dict, *(*this).prng);
        }
    }
}

impl RandomWalkOrUniformOrDict_Lambda_137<i32> {
    #[inline]
    pub unsafe fn internal_call_const_ce618(this: *const Self) {
        if IntegerDictionary::<i32>::IsEmpty((*this).permanent_dict) {
            *(*this).val = SampleFromUniformRange_i32(*(*this).prng, *(*this).min, *(*this).max);
        } else {
            *(*this).val = IntegerDictionary::<i32>::GetRandomSavedEntry((*this).permanent_dict, *(*this).prng);
        }
    }
}

impl RandomWalkOrUniformOrDict_Lambda_137<u8> {
    #[inline]
    pub unsafe fn internal_call_const_17bb1(this: *const Self) {
        if IntegerDictionary::<u8>::IsEmpty((*this).permanent_dict) {
            *(*this).val = SampleFromUniformRange_u8(*(*this).prng, *(*this).min, *(*this).max);
        } else {
            *(*this).val = IntegerDictionary::<u8>::GetRandomSavedEntry((*this).permanent_dict, *(*this).prng);
        }
    }
}

impl RandomWalkOrUniformOrDict_Lambda_137<u32> {
    #[inline]
    pub unsafe fn internal_call_const_67ec6(this: *const Self) {
        if IntegerDictionary::<u32>::IsEmpty((*this).permanent_dict) {
            *(*this).val = SampleFromUniformRange_u32(*(*this).prng, *(*this).min, *(*this).max);
        } else {
            *(*this).val = IntegerDictionary::<u32>::GetRandomSavedEntry((*this).permanent_dict, *(*this).prng);
        }
    }
}

impl RandomWalkOrUniformOrDict_Lambda_137<u16> {
    #[inline]
    pub unsafe fn internal_call_const_67972(this: *const Self) {
        if IntegerDictionary::<u16>::IsEmpty((*this).permanent_dict) {
            *(*this).val = SampleFromUniformRange_u16(*(*this).prng, *(*this).min, *(*this).max);
        } else {
            *(*this).val = IntegerDictionary::<u16>::GetRandomSavedEntry((*this).permanent_dict, *(*this).prng);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomWalkOrUniformOrDict_Lambda_144<T> {
    pub val: *mut T,
    pub prng: *mut BitGenRef,
    pub cmp_tables: *mut *const TablesOfRecentCompares,
    pub min: *mut T,
    pub max: *mut T,
}

impl RandomWalkOrUniformOrDict_Lambda_144<i8> {
    #[inline]
    pub unsafe fn internal_call_const_6331f(this: *const Self) {
        let mut entry = IntegerDictionary::<i8>::GetRandomTORCEntry(
            *(*this).val,
            *(*this).prng,
            *(*this).cmp_tables,
            *(*this).min,
            *(*this).max,
        );
        if entry.base.base.base.base.base.__Cr_has_value_const_bef97() {
            *(*this).val = *__Cr_optional_15d95::<i8>::__Cr_op_deref_67575(&raw mut entry);
        } else {
            *(*this).val = SampleFromUniformRange_i8(*(*this).prng, *(*this).min, *(*this).max);
        }
    }
}

impl RandomWalkOrUniformOrDict_Lambda_144<i32> {
    #[inline]
    pub unsafe fn internal_call_const_984d1(this: *const Self) {
        let mut entry = IntegerDictionary::<i32>::GetRandomTORCEntry_i32(
            *(*this).val,
            *(*this).prng,
            *(*this).cmp_tables,
            *(*this).min,
            *(*this).max,
        );
        if entry.base.base.base.base.base.__Cr_has_value_const_bef97() {
            *(*this).val = *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut entry);
        } else {
            *(*this).val = SampleFromUniformRange_i32(*(*this).prng, *(*this).min, *(*this).max);
        }
    }
}

impl RandomWalkOrUniformOrDict_Lambda_144<u8> {
    #[inline]
    pub unsafe fn internal_call_const_36565(this: *const Self) {
        let mut entry = IntegerDictionary::<u8>::GetRandomTORCEntry_u8(
            *(*this).val,
            *(*this).prng,
            *(*this).cmp_tables,
            *(*this).min,
            *(*this).max,
        );
        if entry.base.base.base.base.base.__Cr_has_value_const_bef97() {
            *(*this).val = *__Cr_optional_15d95::<u8>::__Cr_op_deref_67575(&raw mut entry);
        } else {
            *(*this).val = SampleFromUniformRange_u8(*(*this).prng, *(*this).min, *(*this).max);
        }
    }
}

impl RandomWalkOrUniformOrDict_Lambda_144<u32> {
    #[inline]
    pub unsafe fn internal_call_const_91af1(this: *const Self) {
        let mut entry = IntegerDictionary::<u32>::GetRandomTORCEntry_u32(
            *(*this).val,
            *(*this).prng,
            *(*this).cmp_tables,
            *(*this).min,
            *(*this).max,
        );
        if entry.base.base.base.base.base.__Cr_has_value_const_bef97() {
            *(*this).val = *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut entry);
        } else {
            *(*this).val = SampleFromUniformRange_u32(*(*this).prng, *(*this).min, *(*this).max);
        }
    }
}

impl RandomWalkOrUniformOrDict_Lambda_144<u16> {
    #[inline]
    pub unsafe fn internal_call_const_38dd7(this: *const Self) {
        let mut entry = IntegerDictionary::<u16>::GetRandomTORCEntry_u16(
            *(*this).val,
            *(*this).prng,
            *(*this).cmp_tables,
            *(*this).min,
            *(*this).max,
        );
        if entry.base.base.base.base.base.__Cr_has_value_const_bef97() {
            *(*this).val = *__Cr_optional_15d95::<u16>::__Cr_op_deref_67575(&raw mut entry);
        } else {
            *(*this).val = SampleFromUniformRange_u16(*(*this).prng, *(*this).min, *(*this).max);
        }
    }
}

/// REQUIRES: |target| < |val|
pub unsafe fn ShrinkTowards_i8(mut prng: BitGenRef, val: i8, target: i8) -> i8 {
    if val < target {
        Uniform_i8_bf4f(IntervalOpenClosed, &raw mut prng, val, target)
    } else {
        Uniform_i8_79ee(IntervalClosedOpen, &raw mut prng, target, val)
    }
}

pub unsafe fn ShrinkTowards_f64(mut prng: BitGenRef, val: f64, target: f64) -> f64 {
    if val < target {
        Uniform_f64_40d2(IntervalOpenClosed, &raw mut prng, val, target)
    } else {
        Uniform_f64_1e3e(IntervalClosedOpen, &raw mut prng, target, val)
    }
}

pub unsafe fn ShrinkTowards_i32(mut prng: BitGenRef, val: i32, target: i32) -> i32 {
    if val < target {
        Uniform_i32_f09d(IntervalOpenClosed, &raw mut prng, val, target)
    } else {
        Uniform_i32_5156(IntervalClosedOpen, &raw mut prng, target, val)
    }
}

pub unsafe fn ShrinkTowards_u8(mut prng: BitGenRef, val: u8, target: u8) -> u8 {
    if val < target {
        Uniform_u8_0590(IntervalOpenClosed, &raw mut prng, val, target)
    } else {
        Uniform_u8_d103(IntervalClosedOpen, &raw mut prng, target, val)
    }
}

pub unsafe fn ShrinkTowards_u32(mut prng: BitGenRef, val: u32, target: u32) -> u32 {
    if val < target {
        Uniform_u32_4419(IntervalOpenClosed, &raw mut prng, val, target)
    } else {
        Uniform_u32_58d6(IntervalClosedOpen, &raw mut prng, target, val)
    }
}

pub unsafe fn ShrinkTowards_u16(mut prng: BitGenRef, val: u16, target: u16) -> u16 {
    if val < target {
        Uniform_u16_f8c1(IntervalOpenClosed, &raw mut prng, val, target)
    } else {
        Uniform_u16_18be(IntervalClosedOpen, &raw mut prng, target, val)
    }
}
