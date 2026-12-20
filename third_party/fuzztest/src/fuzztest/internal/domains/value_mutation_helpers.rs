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

use crate::include::v8_local_handle::Size;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::random::distributions::{
    INTERVAL_CLOSED_CLOSED, INTERVAL_CLOSED_OPEN, INTERVAL_OPEN_CLOSED, uniform_bit_gen_ref, uniform_bit_gen_ref_u32,
    uniform_tag,
};
use crate::lib::absl::random::internal::distribution_caller::{DistributionCaller, Impl};
use crate::lib::absl::random::internal::uniform_helper::{
    IntervalClosedClosedTag, IntervalClosedOpenTag, IntervalOpenClosedTag, IsUniformRangeValid,
    UniformDistributionWrapper,
};
use crate::lib::absl::random::uniform_int_distribution::uniform_int_distribution;
use crate::lib::absl::random::uniform_real_distribution::uniform_real_distribution;
use crate::lib::array::array;
use crate::lib::optional::optional;
use crate::lib::string::basic_string;
use crate::lib::type_traits::integral_constant;
use crate::lib::vector::{Index, VectorI32Allocator, VectorU16Allocator, VectorWasmType};
use crate::src::copies::lib::bit::bit_width;
use crate::test_::unittests::copies::lib::bit;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::{arbitrary_impl, container_mutation_helpers};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::Call_4;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImpl, ArbitraryImplInitClosure, ArbitraryImplMutateClosure, ArbitraryImplMutateClosure_2,
    ArbitraryImplMutateClosure_3, ArbitraryImplMutateClosure_4, ChooseFromAll,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_mutation_helpers::{
    ApplyDictionaryMutationAndSavePermanentCandidateClosure, ApplyDictionaryMutationAndSavePermanentCandidateClosure_2,
    Call_2, MemoryDictionaryMutationClosure, MemoryDictionaryMutationClosure_2,
};
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{
    apply_index, apply_index_run_one_closure_2, apply_index_run_one_closure_2_2, apply_index_run_one_closure_2_3,
    apply_index_run_one_closure_2_4, apply_index_run_one_closure_2_5, apply_index_run_one_closure_2_6,
    apply_index_run_one_closure_2_7, apply_index_run_one_closure_2_8, apply_index_run_one_closure_3,
    apply_index_run_one_closure_3_2, apply_index_run_one_closure_3_3, apply_index_run_one_closure_3_4,
    apply_index_run_one_closure_3_5,
};
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    Get, GetMatchingIntegerDictionaryEntry, GetRandomSide, IntegerDictionary, TableOfRecentCompares,
    TablesOfRecentCompares,
};

/// Random bit flip: minimal mutation to a field, it will converge
/// the hamming distance of a value to its target in constant steps.
pub unsafe fn random_bit_flip_i8(mut prng: BitGenRef, val: *mut i8, range: usize) {
    let mut u = *val as u8;
    u ^= 1i32.wrapping_shl(uniform_bit_gen_ref_u32(&raw mut prng, 0, range) as u32) as u8;
    *val = u as i8;
}

pub unsafe fn random_bit_flip_i32(mut prng: BitGenRef, val: *mut i32, range: usize) {
    let mut u = *val as u32;
    u ^= 1u32.wrapping_shl(uniform_bit_gen_ref_u32(&raw mut prng, 0, range) as u32);
    *val = u as i32;
}

pub unsafe fn random_bit_flip_u8(mut prng: BitGenRef, val: *mut u8, range: usize) {
    let mut u = *val;
    u ^= 1i32.wrapping_shl(uniform_bit_gen_ref_u32(&raw mut prng, 0, range) as u32) as u8;
    *val = u;
}

pub unsafe fn random_bit_flip_u32(mut prng: BitGenRef, val: *mut u32, range: usize) {
    let mut u = *val;
    u ^= 1u32.wrapping_shl(uniform_bit_gen_ref_u32(&raw mut prng, 0, range) as u32);
    *val = u;
}

pub unsafe fn random_bit_flip_u16(mut prng: BitGenRef, val: *mut u16, range: usize) {
    let mut u = *val;
    u ^= 1i32.wrapping_shl(uniform_bit_gen_ref_u32(&raw mut prng, 0, range) as u32) as u16;
    *val = u;
}

/// bit_width of the value of val, specially handle uint12 and int128, because
/// they don't have overloads in absl::bit_width.
pub unsafe fn bit_width_i8(val: i8) -> usize { bit_width(val as u8) as usize }

pub unsafe fn bit_width_i32(val: i32) -> usize { bit::bit_width_u32(val as u32) as usize }

pub unsafe fn bit_width_u32(val: u32) -> usize { bit::bit_width_u32(val) as usize }

/// Given a parameter pack of functions `f`, run exactly one of the functions.
pub unsafe fn run_one_mutate_closure(
    mut prng: BitGenRef,
    mut f: ArbitraryImplMutateClosure,
    mut f_3: ArbitraryImplMutateClosure_2,
    mut f_4: ArbitraryImplMutateClosure_3,
    mut f_5: ArbitraryImplMutateClosure_4,
) {
    apply_index::<
        RunOneClosureMutateClosure,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
    >(RunOneClosureMutateClosure {
        prng: &raw mut prng,
        f_1: &raw mut f,
        f_2: &raw mut f_3,
        f_3: &raw mut f_4,
        f_4: &raw mut f_5,
    });
}

pub trait RunOne<T, F0, F1>: Sized {
    unsafe fn run_one(prng: BitGenRef, f: F0, f_3: F1);
}

pub unsafe fn run_one_apply_dictionary_mutation_and_save_permanent_candidate_closure(
    mut prng: BitGenRef,
    mut f: ApplyDictionaryMutationAndSavePermanentCandidateClosure<VectorWasmType>,
    mut f_3: ApplyDictionaryMutationAndSavePermanentCandidateClosure_2<VectorWasmType>,
) {
    apply_index_run_one_closure_2(RunOneClosureApplyDictionaryMutationAndSavePermanentCandidateClosure {
        prng: &raw mut prng,
        f_1: &raw mut f,
        f_2: &raw mut f_3,
    });
}

pub unsafe fn run_one_apply_dictionary_mutation_and_save_permanent_candidate_closure_3(
    mut prng: BitGenRef,
    mut f: ApplyDictionaryMutationAndSavePermanentCandidateClosure<VectorU16Allocator>,
    mut f_3: ApplyDictionaryMutationAndSavePermanentCandidateClosure_2<VectorU16Allocator>,
) {
    apply_index_run_one_closure_2_3(RunOneClosureApplyDictionaryMutationAndSavePermanentCandidateClosure_2 {
        prng: &raw mut prng,
        f_1: &raw mut f,
        f_2: &raw mut f_3,
    });
}

pub unsafe fn run_one_apply_dictionary_mutation_and_save_permanent_candidate_closure_2(
    mut prng: BitGenRef,
    mut f: ApplyDictionaryMutationAndSavePermanentCandidateClosure<VectorI32Allocator>,
    mut f_3: ApplyDictionaryMutationAndSavePermanentCandidateClosure_2<VectorI32Allocator>,
) {
    apply_index_run_one_closure_2_2(RunOneClosureApplyDictionaryMutationAndSavePermanentCandidateClosure_3 {
        prng: &raw mut prng,
        f_1: &raw mut f,
        f_2: &raw mut f_3,
    });
}

pub unsafe fn run_one_apply_dictionary_mutation_and_save_permanent_candidate_closure_4(
    mut prng: BitGenRef,
    mut f: ApplyDictionaryMutationAndSavePermanentCandidateClosure<basic_string<i8>>,
    mut f_3: ApplyDictionaryMutationAndSavePermanentCandidateClosure_2<basic_string<i8>>,
) {
    apply_index_run_one_closure_2_4(RunOneClosureApplyDictionaryMutationAndSavePermanentCandidateClosure_4 {
        prng: &raw mut prng,
        f_1: &raw mut f,
        f_2: &raw mut f_3,
    });
}

pub trait RunOne_2<T, F0, F1>: Sized {
    unsafe fn run_one(prng: BitGenRef, f: F0, f_3: F1);
}

pub unsafe fn run_one_memory_dictionary_mutation_closure_2(
    mut prng: BitGenRef,
    mut f: MemoryDictionaryMutationClosure<VectorI32Allocator>,
    mut f_3: MemoryDictionaryMutationClosure_2<VectorI32Allocator>,
) {
    apply_index_run_one_closure_2_6(RunOneClosureMemoryDictionaryMutationClosure_4 {
        prng: &raw mut prng,
        f_1: &raw mut f,
        f_2: &raw mut f_3,
    });
}

pub unsafe fn run_one_memory_dictionary_mutation_closure(
    mut prng: BitGenRef,
    mut f: MemoryDictionaryMutationClosure<VectorWasmType>,
    mut f_3: MemoryDictionaryMutationClosure_2<VectorWasmType>,
) {
    apply_index_run_one_closure_2_5(RunOneClosureMemoryDictionaryMutationClosure {
        prng: &raw mut prng,
        f_1: &raw mut f,
        f_2: &raw mut f_3,
    });
}

pub unsafe fn run_one_memory_dictionary_mutation_closure_3(
    mut prng: BitGenRef,
    mut f: MemoryDictionaryMutationClosure<VectorU16Allocator>,
    mut f_3: MemoryDictionaryMutationClosure_2<VectorU16Allocator>,
) {
    apply_index_run_one_closure_2_7(RunOneClosureMemoryDictionaryMutationClosure_2 {
        prng: &raw mut prng,
        f_1: &raw mut f,
        f_2: &raw mut f_3,
    });
}

pub unsafe fn run_one_memory_dictionary_mutation_closure_4(
    mut prng: BitGenRef,
    mut f: MemoryDictionaryMutationClosure<basic_string<i8>>,
    mut f_3: MemoryDictionaryMutationClosure_2<basic_string<i8>>,
) {
    apply_index_run_one_closure_2_8(RunOneClosureMemoryDictionaryMutationClosure_3 {
        prng: &raw mut prng,
        f_1: &raw mut f,
        f_2: &raw mut f_3,
    });
}

pub unsafe fn run_one_random_walk_or_uniform_or_dict_closure_2(
    mut prng: BitGenRef,
    mut f: RandomWalkOrUniformOrDictClosure<u8>,
    mut f_3: RandomWalkOrUniformOrDictClosure_2<u8>,
    mut f_4: RandomWalkOrUniformOrDictClosure_3<u8>,
) {
    apply_index_run_one_closure_3_2(RunOneClosureRandomWalkOrUniformOrDictClosure_5 {
        prng: &raw mut prng,
        f_1: &raw mut f,
        f_2: &raw mut f_3,
        f_3: &raw mut f_4,
    });
}

pub unsafe fn run_one_random_walk_or_uniform_or_dict_closure_4(
    mut prng: BitGenRef,
    mut f: RandomWalkOrUniformOrDictClosure<u32>,
    mut f_3: RandomWalkOrUniformOrDictClosure_2<u32>,
    mut f_4: RandomWalkOrUniformOrDictClosure_3<u32>,
) {
    apply_index_run_one_closure_3_4(RunOneClosureRandomWalkOrUniformOrDictClosure_4 {
        prng: &raw mut prng,
        f_1: &raw mut f,
        f_2: &raw mut f_3,
        f_3: &raw mut f_4,
    });
}

pub unsafe fn run_one_random_walk_or_uniform_or_dict_closure_5(
    mut prng: BitGenRef,
    mut f: RandomWalkOrUniformOrDictClosure<u16>,
    mut f_3: RandomWalkOrUniformOrDictClosure_2<u16>,
    mut f_4: RandomWalkOrUniformOrDictClosure_3<u16>,
) {
    apply_index_run_one_closure_3_5(RunOneClosureRandomWalkOrUniformOrDictClosure_6 {
        prng: &raw mut prng,
        f_1: &raw mut f,
        f_2: &raw mut f_3,
        f_3: &raw mut f_4,
    });
}

pub unsafe fn run_one_random_walk_or_uniform_or_dict_closure_3(
    mut prng: BitGenRef,
    mut f: RandomWalkOrUniformOrDictClosure<i32>,
    mut f_3: RandomWalkOrUniformOrDictClosure_2<i32>,
    mut f_4: RandomWalkOrUniformOrDictClosure_3<i32>,
) {
    apply_index_run_one_closure_3_3(RunOneClosureRandomWalkOrUniformOrDictClosure_3 {
        prng: &raw mut prng,
        f_1: &raw mut f,
        f_2: &raw mut f_3,
        f_3: &raw mut f_4,
    });
}

pub unsafe fn run_one_random_walk_or_uniform_or_dict_closure(
    mut prng: BitGenRef,
    mut f: RandomWalkOrUniformOrDictClosure<i8>,
    mut f_3: RandomWalkOrUniformOrDictClosure_2<i8>,
    mut f_4: RandomWalkOrUniformOrDictClosure_3<i8>,
) {
    apply_index_run_one_closure_3(RunOneClosureRandomWalkOrUniformOrDictClosure_2 {
        prng: &raw mut prng,
        f_1: &raw mut f,
        f_2: &raw mut f_3,
        f_3: &raw mut f_4,
    });
}

impl
    RunOne<
        VectorWasmType,
        ApplyDictionaryMutationAndSavePermanentCandidateClosure<VectorWasmType>,
        ApplyDictionaryMutationAndSavePermanentCandidateClosure_2<VectorWasmType>,
    > for BitGenRef
{
    #[inline(always)]
    unsafe fn run_one(
        prng: Self,
        f: ApplyDictionaryMutationAndSavePermanentCandidateClosure<VectorWasmType>,
        f_3: ApplyDictionaryMutationAndSavePermanentCandidateClosure_2<VectorWasmType>,
    ) {
        run_one_apply_dictionary_mutation_and_save_permanent_candidate_closure(prng, f, f_3)
    }
}

impl
    RunOne<
        VectorU16Allocator,
        ApplyDictionaryMutationAndSavePermanentCandidateClosure<VectorU16Allocator>,
        ApplyDictionaryMutationAndSavePermanentCandidateClosure_2<VectorU16Allocator>,
    > for BitGenRef
{
    #[inline(always)]
    unsafe fn run_one(
        prng: Self,
        f: ApplyDictionaryMutationAndSavePermanentCandidateClosure<VectorU16Allocator>,
        f_3: ApplyDictionaryMutationAndSavePermanentCandidateClosure_2<VectorU16Allocator>,
    ) {
        run_one_apply_dictionary_mutation_and_save_permanent_candidate_closure_3(prng, f, f_3)
    }
}

impl
    RunOne<
        VectorI32Allocator,
        ApplyDictionaryMutationAndSavePermanentCandidateClosure<VectorI32Allocator>,
        ApplyDictionaryMutationAndSavePermanentCandidateClosure_2<VectorI32Allocator>,
    > for BitGenRef
{
    #[inline(always)]
    unsafe fn run_one(
        prng: Self,
        f: ApplyDictionaryMutationAndSavePermanentCandidateClosure<VectorI32Allocator>,
        f_3: ApplyDictionaryMutationAndSavePermanentCandidateClosure_2<VectorI32Allocator>,
    ) {
        run_one_apply_dictionary_mutation_and_save_permanent_candidate_closure_2(prng, f, f_3)
    }
}

impl
    RunOne<
        basic_string<i8>,
        ApplyDictionaryMutationAndSavePermanentCandidateClosure<basic_string<i8>>,
        ApplyDictionaryMutationAndSavePermanentCandidateClosure_2<basic_string<i8>>,
    > for BitGenRef
{
    #[inline(always)]
    unsafe fn run_one(
        prng: Self,
        f: ApplyDictionaryMutationAndSavePermanentCandidateClosure<basic_string<i8>>,
        f_3: ApplyDictionaryMutationAndSavePermanentCandidateClosure_2<basic_string<i8>>,
    ) {
        run_one_apply_dictionary_mutation_and_save_permanent_candidate_closure_4(prng, f, f_3)
    }
}

impl
    RunOne_2<
        VectorI32Allocator,
        MemoryDictionaryMutationClosure<VectorI32Allocator>,
        MemoryDictionaryMutationClosure_2<VectorI32Allocator>,
    > for BitGenRef
{
    #[inline(always)]
    unsafe fn run_one(
        prng: Self,
        f: MemoryDictionaryMutationClosure<VectorI32Allocator>,
        f_3: MemoryDictionaryMutationClosure_2<VectorI32Allocator>,
    ) {
        run_one_memory_dictionary_mutation_closure_2(prng, f, f_3)
    }
}

impl
    RunOne_2<
        VectorWasmType,
        MemoryDictionaryMutationClosure<VectorWasmType>,
        MemoryDictionaryMutationClosure_2<VectorWasmType>,
    > for BitGenRef
{
    #[inline(always)]
    unsafe fn run_one(
        prng: Self,
        f: MemoryDictionaryMutationClosure<VectorWasmType>,
        f_3: MemoryDictionaryMutationClosure_2<VectorWasmType>,
    ) {
        run_one_memory_dictionary_mutation_closure(prng, f, f_3)
    }
}

impl
    RunOne_2<
        VectorU16Allocator,
        MemoryDictionaryMutationClosure<VectorU16Allocator>,
        MemoryDictionaryMutationClosure_2<VectorU16Allocator>,
    > for BitGenRef
{
    #[inline(always)]
    unsafe fn run_one(
        prng: Self,
        f: MemoryDictionaryMutationClosure<VectorU16Allocator>,
        f_3: MemoryDictionaryMutationClosure_2<VectorU16Allocator>,
    ) {
        run_one_memory_dictionary_mutation_closure_3(prng, f, f_3)
    }
}

impl
    RunOne_2<
        basic_string<i8>,
        MemoryDictionaryMutationClosure<basic_string<i8>>,
        MemoryDictionaryMutationClosure_2<basic_string<i8>>,
    > for BitGenRef
{
    #[inline(always)]
    unsafe fn run_one(
        prng: Self,
        f: MemoryDictionaryMutationClosure<basic_string<i8>>,
        f_3: MemoryDictionaryMutationClosure_2<basic_string<i8>>,
    ) {
        run_one_memory_dictionary_mutation_closure_4(prng, f, f_3)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunOneClosureMutateClosure {
    pub prng: *mut BitGenRef,
    pub f_1: *mut ArbitraryImplMutateClosure,
    pub f_2: *mut ArbitraryImplMutateClosure_2,
    pub f_3: *mut ArbitraryImplMutateClosure_3,
    pub f_4: *mut ArbitraryImplMutateClosure_4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunOneClosureRandomWalkOrUniformOrDictClosure<F0, F1, F2> {
    pub prng: *mut BitGenRef,
    pub f_1: *mut F0,
    pub f_2: *mut F1,
    pub f_3: *mut F2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunOneClosure<F0, F1> {
    pub prng: *mut BitGenRef,
    pub f_1: *mut F0,
    pub f_2: *mut F1,
}

impl RunOneClosureMutateClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        let i_5 = uniform_bit_gen_ref::<i32, uniform_int_distribution<i32, u32>>((*this).prng, 0, 4);
        if i_5 as usize == i.to_usize::<0>() {
            ArbitraryImplMutateClosure::call((*this).f_1);
        }
        if i_5 as usize == i_2.to_usize::<1>() {
            ArbitraryImplMutateClosure_2::call((*this).f_2);
        }
        if i_5 as usize == i_3.to_usize::<2>() {
            ArbitraryImplMutateClosure_3::call((*this).f_3);
        }
        if i_5 as usize == i_4.to_usize::<3>() {
            ArbitraryImplMutateClosure_4::call((*this).f_4);
        }
    }
}

impl<F0: Copy, F1: Copy> RunOneClosure<F0, F1> {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>)
    where
        F0: container_mutation_helpers::Call,
        F1: Call_2,
    {
        let i_3 = uniform_bit_gen_ref::<i32, uniform_int_distribution<i32, u32>>((*this).prng, 0, 2);
        if i_3 as usize == i.to_usize::<0>() {
            <F0 as container_mutation_helpers::Call>::call((*this).f_1);
        }
        if i_3 as usize == i_2.to_usize::<1>() {
            <F1 as Call_2>::call((*this).f_2);
        }
    }
}

impl<T: Copy>
    RunOneClosureRandomWalkOrUniformOrDictClosure<
        RandomWalkOrUniformOrDictClosure<T>,
        RandomWalkOrUniformOrDictClosure_2<T>,
        RandomWalkOrUniformOrDictClosure_3<T>,
    >
{
    #[inline]
    pub unsafe fn call<U: Copy, const N: usize, const M: i32, const K: usize>(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) where
        RandomWalkOrUniformOrDictClosure<T>: Call,
        T: IsUniformRangeValid,
        DistributionCaller<BitGenRef>: Impl<
                IntervalClosedClosedTag,
                T,
                T,
                UniformDistributionWrapper<T, uniform_int_distribution<T, U>>,
                *mut IntervalClosedClosedTag,
                *mut T,
            >,
        TablesOfRecentCompares: Get<U, N, M>,
        TableOfRecentCompares<U, N>: GetMatchingIntegerDictionaryEntry<T> + GetRandomSide<T>,
    {
        let i_4 = uniform_bit_gen_ref::<i32, uniform_int_distribution<i32, u32>>((*this).prng, 0, 3);
        if i_4 as usize == i.to_usize::<0>() {
            <RandomWalkOrUniformOrDictClosure<T> as Call>::call((*this).f_1);
        }
        if i_4 as usize == i_2.to_usize::<1>() {
            RandomWalkOrUniformOrDictClosure_2::<T>::call::<U>((*this).f_2);
        }
        if i_4 as usize == i_3.to_usize::<2>() {
            RandomWalkOrUniformOrDictClosure_3::<T>::call::<U, N, M, K>((*this).f_3);
        }
    }
}

pub type RunOneClosureRandomWalkOrUniformOrDictClosure_5 = RunOneClosureRandomWalkOrUniformOrDictClosure<
    RandomWalkOrUniformOrDictClosure<u8>,
    RandomWalkOrUniformOrDictClosure_2<u8>,
    RandomWalkOrUniformOrDictClosure_3<u8>,
>;

pub type RunOneClosureRandomWalkOrUniformOrDictClosure_4 = RunOneClosureRandomWalkOrUniformOrDictClosure<
    RandomWalkOrUniformOrDictClosure<u32>,
    RandomWalkOrUniformOrDictClosure_2<u32>,
    RandomWalkOrUniformOrDictClosure_3<u32>,
>;

pub type RunOneClosureApplyDictionaryMutationAndSavePermanentCandidateClosure = RunOneClosure<
    ApplyDictionaryMutationAndSavePermanentCandidateClosure<VectorWasmType>,
    ApplyDictionaryMutationAndSavePermanentCandidateClosure_2<VectorWasmType>,
>;

pub type RunOneClosureMemoryDictionaryMutationClosure_4 = RunOneClosure<
    MemoryDictionaryMutationClosure<VectorI32Allocator>,
    MemoryDictionaryMutationClosure_2<VectorI32Allocator>,
>;

pub type RunOneClosureApplyDictionaryMutationAndSavePermanentCandidateClosure_2 = RunOneClosure<
    ApplyDictionaryMutationAndSavePermanentCandidateClosure<VectorU16Allocator>,
    ApplyDictionaryMutationAndSavePermanentCandidateClosure_2<VectorU16Allocator>,
>;

pub type RunOneClosureMemoryDictionaryMutationClosure =
    RunOneClosure<MemoryDictionaryMutationClosure<VectorWasmType>, MemoryDictionaryMutationClosure_2<VectorWasmType>>;

pub type RunOneClosureRandomWalkOrUniformOrDictClosure_6 = RunOneClosureRandomWalkOrUniformOrDictClosure<
    RandomWalkOrUniformOrDictClosure<u16>,
    RandomWalkOrUniformOrDictClosure_2<u16>,
    RandomWalkOrUniformOrDictClosure_3<u16>,
>;

pub type RunOneClosureApplyDictionaryMutationAndSavePermanentCandidateClosure_3 = RunOneClosure<
    ApplyDictionaryMutationAndSavePermanentCandidateClosure<VectorI32Allocator>,
    ApplyDictionaryMutationAndSavePermanentCandidateClosure_2<VectorI32Allocator>,
>;

pub type RunOneClosureMemoryDictionaryMutationClosure_2 = RunOneClosure<
    MemoryDictionaryMutationClosure<VectorU16Allocator>,
    MemoryDictionaryMutationClosure_2<VectorU16Allocator>,
>;

pub type RunOneClosureRandomWalkOrUniformOrDictClosure_3 = RunOneClosureRandomWalkOrUniformOrDictClosure<
    RandomWalkOrUniformOrDictClosure<i32>,
    RandomWalkOrUniformOrDictClosure_2<i32>,
    RandomWalkOrUniformOrDictClosure_3<i32>,
>;

pub type RunOneClosureMemoryDictionaryMutationClosure_3 = RunOneClosure<
    MemoryDictionaryMutationClosure<basic_string<i8>>,
    MemoryDictionaryMutationClosure_2<basic_string<i8>>,
>;

pub type RunOneClosureApplyDictionaryMutationAndSavePermanentCandidateClosure_4 = RunOneClosure<
    ApplyDictionaryMutationAndSavePermanentCandidateClosure<basic_string<i8>>,
    ApplyDictionaryMutationAndSavePermanentCandidateClosure_2<basic_string<i8>>,
>;

pub type RunOneClosureRandomWalkOrUniformOrDictClosure_2 = RunOneClosureRandomWalkOrUniformOrDictClosure<
    RandomWalkOrUniformOrDictClosure<i8>,
    RandomWalkOrUniformOrDictClosure_2<i8>,
    RandomWalkOrUniformOrDictClosure_3<i8>,
>;

impl
    Call_4<
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
    > for RunOneClosureMutateClosure
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        RunOneClosureMutateClosure::call(this, i, i_2, i_3, i_4)
    }
}

pub unsafe fn choose_one_or<C: Copy, F: Copy, T: Copy, U: Copy>(values: *const C, mut prng: BitGenRef, f: F) -> T
where
    C: Size + Index<T>,
    F: arbitrary_impl::Call<T, U>,
{
    let i = uniform_tag::<IntervalClosedClosedTag, usize, uniform_int_distribution<usize>>(
        INTERVAL_CLOSED_CLOSED,
        &raw mut prng,
        0,
        <C as Size>::size(values),
    );
    if i < <C as Size>::size(values) {
        *<C as Index<T>>::index(values, i)
    } else {
        <F as arbitrary_impl::Call<T, U>>::call(&raw const f)
    }
}

pub unsafe fn choose_one_or_array<T: Copy>(
    values: *const array<T, 4>,
    mut prng: BitGenRef,
    f: ArbitraryImplInitClosure<T>,
) -> T
where
    ArbitraryImpl<T>: ChooseFromAll<T>,
{
    let i = uniform_tag::<IntervalClosedClosedTag, usize, uniform_int_distribution<usize>>(
        INTERVAL_CLOSED_CLOSED,
        &raw mut prng,
        0,
        (*values).size(),
    );
    if i < (*values).size() {
        *array::<T, 4>::index_const(values, i)
    } else {
        ArbitraryImplInitClosure::<T>::call(&raw const f)
    }
}

pub unsafe fn sample_from_uniform_range<T: Copy, U: Copy>(mut prng: BitGenRef, min: T, max: T) -> T
where
    T: IsUniformRangeValid,
    DistributionCaller<BitGenRef>: Impl<
            IntervalClosedClosedTag,
            T,
            T,
            UniformDistributionWrapper<T, uniform_int_distribution<T, U>>,
            *mut IntervalClosedClosedTag,
            *mut T,
        >,
{
    uniform_tag::<IntervalClosedClosedTag, T, uniform_int_distribution<T, U>>(
        INTERVAL_CLOSED_CLOSED,
        &raw mut prng,
        min,
        max,
    )
}

/// Randomly apply Randomwalk or Uniform distribution or dictionary to mutate
/// the val:
///  RandomWalk: converge the absolute distance of a value to its target
///  more efficiently.
///  Uniform Distribution: go across some non-linear boundary that cannot
///  be solved by bit flipping or randomwalk.
///  Dictionary: if applicable, choose randomly from the dictionary. if
///  dictionary fails to mutate, fall back to uniform.
pub unsafe fn random_walk_or_uniform_or_dict_i8(
    mut prng: BitGenRef,
    val: *mut i8,
    mut min: i8,
    mut max: i8,
    mut cmp_tables: *const TablesOfRecentCompares,
    temporary_dict: *const IntegerDictionary<i8>,
    permanent_dict: *const IntegerDictionary<i8>,
    permanent_dict_candidate: *mut optional<i8>,
) {
    let is_memory_dictionary_compatible_integer =
        size_of::<i8>() == 1 || size_of::<i8>() == 2 || size_of::<i8>() == 4 || size_of::<i8>() == 8;
    let can_use_memory_dictionary = is_memory_dictionary_compatible_integer && !cmp_tables.is_null();
    let action_count: i32 = 2 + can_use_memory_dictionary as i32;
    let mut action = uniform_bit_gen_ref::<i32, uniform_int_distribution<i32, u32>>(&raw mut prng, 0, action_count);
    // Random walk.
    let is = action == 0;
    action = action.wrapping_sub(1);
    if is {
        if max as i32 / 2 - min as i32 / 2 <= 5 {
            *val = sample_from_uniform_range::<i8, u8>(prng, min, max);
        } else {
            let mut lo = min;
            let mut hi = max;
            if *val as i32 > lo as i32 + 5 {
                lo = (*val).wrapping_sub(5);
            }
            if (*val as i32) < hi as i32 - 5 {
                hi = (*val).wrapping_add(5);
            }
            *val = sample_from_uniform_range::<i8, u8>(prng, lo, hi);
        }
        return;
    }
    // Random choose.
    let is_2 = action == 0;
    action = action.wrapping_sub(1);
    if is_2 {
        *val = sample_from_uniform_range::<i8, u8>(prng, min, max);
        return;
    }
    // Dictionary
    if can_use_memory_dictionary {
        let is_3 = action == 0;
        action = action.wrapping_sub(1);
        if is_3 {
            run_one_random_walk_or_uniform_or_dict_closure(
                prng,
                RandomWalkOrUniformOrDictClosure::<i8> {
                    temporary_dict,
                    val,
                    prng: &raw mut prng,
                    min: &raw mut min,
                    max: &raw mut max,
                    permanent_dict_candidate,
                },
                RandomWalkOrUniformOrDictClosure_2::<i8> {
                    permanent_dict,
                    val,
                    prng: &raw mut prng,
                    min: &raw mut min,
                    max: &raw mut max,
                },
                RandomWalkOrUniformOrDictClosure_3::<i8> {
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

pub unsafe fn random_walk_or_uniform_or_dict_i32(
    mut prng: BitGenRef,
    val: *mut i32,
    mut min: i32,
    mut max: i32,
    mut cmp_tables: *const TablesOfRecentCompares,
    temporary_dict: *const IntegerDictionary<i32>,
    permanent_dict: *const IntegerDictionary<i32>,
    permanent_dict_candidate: *mut optional<i32>,
) {
    let is_memory_dictionary_compatible_integer =
        size_of::<i32>() == 1 || size_of::<i32>() == 2 || size_of::<i32>() == 4 || size_of::<i32>() == 8;
    let can_use_memory_dictionary = is_memory_dictionary_compatible_integer && !cmp_tables.is_null();
    let action_count: i32 = 2 + can_use_memory_dictionary as i32;
    let mut action = uniform_bit_gen_ref::<i32, uniform_int_distribution<i32, u32>>(&raw mut prng, 0, action_count);
    // Random walk.
    let is = action == 0;
    action = action.wrapping_sub(1);
    if is {
        if max / 2 - min / 2 <= 5 {
            *val = sample_from_uniform_range::<i32, u32>(prng, min, max);
        } else {
            let mut lo = min;
            let mut hi = max;
            if *val > lo.wrapping_add(5) {
                lo = (*val).wrapping_sub(5);
            }
            if *val < hi.wrapping_sub(5) {
                hi = (*val).wrapping_add(5);
            }
            *val = sample_from_uniform_range::<i32, u32>(prng, lo, hi);
        }
        return;
    }
    // Random choose.
    let is_2 = action == 0;
    action = action.wrapping_sub(1);
    if is_2 {
        *val = sample_from_uniform_range::<i32, u32>(prng, min, max);
        return;
    }
    // Dictionary
    if can_use_memory_dictionary {
        let is_3 = action == 0;
        action = action.wrapping_sub(1);
        if is_3 {
            run_one_random_walk_or_uniform_or_dict_closure_3(
                prng,
                RandomWalkOrUniformOrDictClosure::<i32> {
                    temporary_dict,
                    val,
                    prng: &raw mut prng,
                    min: &raw mut min,
                    max: &raw mut max,
                    permanent_dict_candidate,
                },
                RandomWalkOrUniformOrDictClosure_2::<i32> {
                    permanent_dict,
                    val,
                    prng: &raw mut prng,
                    min: &raw mut min,
                    max: &raw mut max,
                },
                RandomWalkOrUniformOrDictClosure_3::<i32> {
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

pub unsafe fn random_walk_or_uniform_or_dict_u8(
    mut prng: BitGenRef,
    val: *mut u8,
    mut min: u8,
    mut max: u8,
    mut cmp_tables: *const TablesOfRecentCompares,
    temporary_dict: *const IntegerDictionary<u8>,
    permanent_dict: *const IntegerDictionary<u8>,
    permanent_dict_candidate: *mut optional<u8>,
) {
    let is_memory_dictionary_compatible_integer =
        size_of::<u8>() == 1 || size_of::<u8>() == 2 || size_of::<u8>() == 4 || size_of::<u8>() == 8;
    let can_use_memory_dictionary = is_memory_dictionary_compatible_integer && !cmp_tables.is_null();
    let action_count: i32 = 2 + can_use_memory_dictionary as i32;
    let mut action = uniform_bit_gen_ref::<i32, uniform_int_distribution<i32, u32>>(&raw mut prng, 0, action_count);
    // Random walk.
    let is = action == 0;
    action = action.wrapping_sub(1);
    if is {
        if max as i32 / 2 - min as i32 / 2 <= 5 {
            *val = sample_from_uniform_range::<u8, u8>(prng, min, max);
        } else {
            let mut lo = min;
            let mut hi = max;
            if *val as i32 > lo as i32 + 5 {
                lo = (*val).wrapping_sub(5);
            }
            if (*val as i32) < hi as i32 - 5 {
                hi = (*val).wrapping_add(5);
            }
            *val = sample_from_uniform_range::<u8, u8>(prng, lo, hi);
        }
        return;
    }
    // Random choose.
    let is_2 = action == 0;
    action = action.wrapping_sub(1);
    if is_2 {
        *val = sample_from_uniform_range::<u8, u8>(prng, min, max);
        return;
    }
    // Dictionary
    if can_use_memory_dictionary {
        let is_3 = action == 0;
        action = action.wrapping_sub(1);
        if is_3 {
            run_one_random_walk_or_uniform_or_dict_closure_2(
                prng,
                RandomWalkOrUniformOrDictClosure::<u8> {
                    temporary_dict,
                    val,
                    prng: &raw mut prng,
                    min: &raw mut min,
                    max: &raw mut max,
                    permanent_dict_candidate,
                },
                RandomWalkOrUniformOrDictClosure_2::<u8> {
                    permanent_dict,
                    val,
                    prng: &raw mut prng,
                    min: &raw mut min,
                    max: &raw mut max,
                },
                RandomWalkOrUniformOrDictClosure_3::<u8> {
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

pub unsafe fn random_walk_or_uniform_or_dict_u32(
    mut prng: BitGenRef,
    val: *mut u32,
    mut min: u32,
    mut max: u32,
    mut cmp_tables: *const TablesOfRecentCompares,
    temporary_dict: *const IntegerDictionary<u32>,
    permanent_dict: *const IntegerDictionary<u32>,
    permanent_dict_candidate: *mut optional<u32>,
) {
    let is_memory_dictionary_compatible_integer =
        size_of::<u32>() == 1 || size_of::<u32>() == 2 || size_of::<u32>() == 4 || size_of::<u32>() == 8;
    let can_use_memory_dictionary = is_memory_dictionary_compatible_integer && !cmp_tables.is_null();
    let action_count: i32 = 2 + can_use_memory_dictionary as i32;
    let mut action = uniform_bit_gen_ref::<i32, uniform_int_distribution<i32, u32>>(&raw mut prng, 0, action_count);
    // Random walk.
    let is = action == 0;
    action = action.wrapping_sub(1);
    if is {
        if (max / 2).wrapping_sub(min / 2) <= 5 {
            *val = sample_from_uniform_range::<u32, u32>(prng, min, max);
        } else {
            let mut lo = min;
            let mut hi = max;
            if *val > lo.wrapping_add(5) {
                lo = (*val).wrapping_sub(5);
            }
            if *val < hi.wrapping_sub(5) {
                hi = (*val).wrapping_add(5);
            }
            *val = sample_from_uniform_range::<u32, u32>(prng, lo, hi);
        }
        return;
    }
    // Random choose.
    let is_2 = action == 0;
    action = action.wrapping_sub(1);
    if is_2 {
        *val = sample_from_uniform_range::<u32, u32>(prng, min, max);
        return;
    }
    // Dictionary
    if can_use_memory_dictionary {
        let is_3 = action == 0;
        action = action.wrapping_sub(1);
        if is_3 {
            run_one_random_walk_or_uniform_or_dict_closure_4(
                prng,
                RandomWalkOrUniformOrDictClosure::<u32> {
                    temporary_dict,
                    val,
                    prng: &raw mut prng,
                    min: &raw mut min,
                    max: &raw mut max,
                    permanent_dict_candidate,
                },
                RandomWalkOrUniformOrDictClosure_2::<u32> {
                    permanent_dict,
                    val,
                    prng: &raw mut prng,
                    min: &raw mut min,
                    max: &raw mut max,
                },
                RandomWalkOrUniformOrDictClosure_3::<u32> {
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

pub unsafe fn random_walk_or_uniform_or_dict_u16(
    mut prng: BitGenRef,
    val: *mut u16,
    mut min: u16,
    mut max: u16,
    mut cmp_tables: *const TablesOfRecentCompares,
    temporary_dict: *const IntegerDictionary<u16>,
    permanent_dict: *const IntegerDictionary<u16>,
    permanent_dict_candidate: *mut optional<u16>,
) {
    let is_memory_dictionary_compatible_integer =
        size_of::<u16>() == 1 || size_of::<u16>() == 2 || size_of::<u16>() == 4 || size_of::<u16>() == 8;
    let can_use_memory_dictionary = is_memory_dictionary_compatible_integer && !cmp_tables.is_null();
    let action_count: i32 = 2 + can_use_memory_dictionary as i32;
    let mut action = uniform_bit_gen_ref::<i32, uniform_int_distribution<i32, u32>>(&raw mut prng, 0, action_count);
    // Random walk.
    let is = action == 0;
    action = action.wrapping_sub(1);
    if is {
        if max as i32 / 2 - min as i32 / 2 <= 5 {
            *val = sample_from_uniform_range::<u16, u16>(prng, min, max);
        } else {
            let mut lo = min;
            let mut hi = max;
            if *val as i32 > lo as i32 + 5 {
                lo = (*val).wrapping_sub(5);
            }
            if (*val as i32) < hi as i32 - 5 {
                hi = (*val).wrapping_add(5);
            }
            *val = sample_from_uniform_range::<u16, u16>(prng, lo, hi);
        }
        return;
    }
    // Random choose.
    let is_2 = action == 0;
    action = action.wrapping_sub(1);
    if is_2 {
        *val = sample_from_uniform_range::<u16, u16>(prng, min, max);
        return;
    }
    // Dictionary
    if can_use_memory_dictionary {
        let is_3 = action == 0;
        action = action.wrapping_sub(1);
        if is_3 {
            run_one_random_walk_or_uniform_or_dict_closure_5(
                prng,
                RandomWalkOrUniformOrDictClosure::<u16> {
                    temporary_dict,
                    val,
                    prng: &raw mut prng,
                    min: &raw mut min,
                    max: &raw mut max,
                    permanent_dict_candidate,
                },
                RandomWalkOrUniformOrDictClosure_2::<u16> {
                    permanent_dict,
                    val,
                    prng: &raw mut prng,
                    min: &raw mut min,
                    max: &raw mut max,
                },
                RandomWalkOrUniformOrDictClosure_3::<u16> {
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
pub struct RandomWalkOrUniformOrDictClosure<T> {
    pub temporary_dict: *const IntegerDictionary<T>,
    pub val: *mut T,
    pub prng: *mut BitGenRef,
    pub min: *mut T,
    pub max: *mut T,
    pub permanent_dict_candidate: *mut optional<T>,
}

impl<T: Copy> RandomWalkOrUniformOrDictClosure<T> {
    #[inline]
    pub unsafe fn call_2(this: *const Self)
    where
        T: IsUniformRangeValid,
        DistributionCaller<BitGenRef>: Impl<
                IntervalClosedClosedTag,
                T,
                T,
                UniformDistributionWrapper<T, uniform_int_distribution<T, u8>>,
                *mut IntervalClosedClosedTag,
                *mut T,
            >,
    {
        if IntegerDictionary::<T>::is_empty((*this).temporary_dict) {
            *(*this).val = sample_from_uniform_range::<T, u8>(*(*this).prng, *(*this).min, *(*this).max);
        } else {
            *(*this).val = IntegerDictionary::<T>::get_random_saved_entry((*this).temporary_dict, *(*this).prng);
            *(*this).permanent_dict_candidate = optional::<T>::from_v_ref(*(*this).val);
        }
    }

    #[inline]
    pub unsafe fn call<U: Copy>(this: *const Self)
    where
        T: IsUniformRangeValid,
        DistributionCaller<BitGenRef>: Impl<
                IntervalClosedClosedTag,
                T,
                T,
                UniformDistributionWrapper<T, uniform_int_distribution<T, U>>,
                *mut IntervalClosedClosedTag,
                *mut T,
            >,
    {
        if IntegerDictionary::<T>::is_empty((*this).temporary_dict) {
            *(*this).val = sample_from_uniform_range::<T, U>(*(*this).prng, *(*this).min, *(*this).max);
        } else {
            *(*this).val = IntegerDictionary::<T>::get_random_saved_entry((*this).temporary_dict, *(*this).prng);
            optional::<T>::assign_move((*this).permanent_dict_candidate, &mut optional::<T>::from_v_ref(*(*this).val));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomWalkOrUniformOrDictClosure_2<T> {
    pub permanent_dict: *const IntegerDictionary<T>,
    pub val: *mut T,
    pub prng: *mut BitGenRef,
    pub min: *mut T,
    pub max: *mut T,
}

impl<T: Copy> RandomWalkOrUniformOrDictClosure_2<T> {
    #[inline]
    pub unsafe fn call<U: Copy>(this: *const Self)
    where
        T: IsUniformRangeValid,
        DistributionCaller<BitGenRef>: Impl<
                IntervalClosedClosedTag,
                T,
                T,
                UniformDistributionWrapper<T, uniform_int_distribution<T, U>>,
                *mut IntervalClosedClosedTag,
                *mut T,
            >,
    {
        if IntegerDictionary::<T>::is_empty((*this).permanent_dict) {
            *(*this).val = sample_from_uniform_range::<T, U>(*(*this).prng, *(*this).min, *(*this).max);
        } else {
            *(*this).val = IntegerDictionary::<T>::get_random_saved_entry((*this).permanent_dict, *(*this).prng);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomWalkOrUniformOrDictClosure_3<T> {
    pub val: *mut T,
    pub prng: *mut BitGenRef,
    pub cmp_tables: *mut *const TablesOfRecentCompares,
    pub min: *mut T,
    pub max: *mut T,
}

impl<T: Copy> RandomWalkOrUniformOrDictClosure_3<T> {
    #[inline]
    pub unsafe fn call<U: Copy, const N: usize, const M: i32, const K: usize>(this: *const Self)
    where
        TablesOfRecentCompares: Get<U, N, M>,
        TableOfRecentCompares<U, N>: GetMatchingIntegerDictionaryEntry<T> + GetRandomSide<T>,
        T: IsUniformRangeValid,
        DistributionCaller<BitGenRef>: Impl<
                IntervalClosedClosedTag,
                T,
                T,
                UniformDistributionWrapper<T, uniform_int_distribution<T, U>>,
                *mut IntervalClosedClosedTag,
                *mut T,
            >,
    {
        let mut entry = IntegerDictionary::<T>::get_random_torc_entry::<U, N, M, K>(
            *(*this).val,
            *(*this).prng,
            *(*this).cmp_tables,
            *(*this).min,
            *(*this).max,
        );
        if entry.base.base.base.base.base.has_value() {
            *(*this).val = *optional::<T>::deref_mut(&raw mut entry);
        } else {
            *(*this).val = sample_from_uniform_range::<T, U>(*(*this).prng, *(*this).min, *(*this).max);
        }
    }
}

pub trait Call: Sized {
    unsafe fn call(this: *const Self);
}

impl Call for RandomWalkOrUniformOrDictClosure<i8> {
    #[inline(always)]
    unsafe fn call(this: *const Self) { RandomWalkOrUniformOrDictClosure::<i8>::call_2(this) }
}

impl Call for RandomWalkOrUniformOrDictClosure<u8> {
    #[inline(always)]
    unsafe fn call(this: *const Self) { RandomWalkOrUniformOrDictClosure::<u8>::call_2(this) }
}

impl Call for RandomWalkOrUniformOrDictClosure<i32> {
    #[inline(always)]
    unsafe fn call(this: *const Self) { RandomWalkOrUniformOrDictClosure::<i32>::call::<u32>(this) }
}

impl Call for RandomWalkOrUniformOrDictClosure<u32> {
    #[inline(always)]
    unsafe fn call(this: *const Self) { RandomWalkOrUniformOrDictClosure::<u32>::call::<u32>(this) }
}

impl Call for RandomWalkOrUniformOrDictClosure<u16> {
    #[inline(always)]
    unsafe fn call(this: *const Self) { RandomWalkOrUniformOrDictClosure::<u16>::call::<u16>(this) }
}

/// REQUIRES: |target| < |val|
pub unsafe fn shrink_towards_i8(mut prng: BitGenRef, val: i8, target: i8) -> i8 {
    if val < target {
        uniform_tag::<IntervalOpenClosedTag, i8, uniform_int_distribution<i8, u8>>(
            INTERVAL_OPEN_CLOSED,
            &raw mut prng,
            val,
            target,
        )
    } else {
        uniform_tag::<IntervalClosedOpenTag, i8, uniform_int_distribution<i8, u8>>(
            INTERVAL_CLOSED_OPEN,
            &raw mut prng,
            target,
            val,
        )
    }
}

pub unsafe fn shrink_towards_f64(mut prng: BitGenRef, val: f64, target: f64) -> f64 {
    if val < target {
        uniform_tag::<IntervalOpenClosedTag, f64, uniform_real_distribution<f64>>(
            INTERVAL_OPEN_CLOSED,
            &raw mut prng,
            val,
            target,
        )
    } else {
        uniform_tag::<IntervalClosedOpenTag, f64, uniform_real_distribution<f64>>(
            INTERVAL_CLOSED_OPEN,
            &raw mut prng,
            target,
            val,
        )
    }
}

pub unsafe fn shrink_towards_i32(mut prng: BitGenRef, val: i32, target: i32) -> i32 {
    if val < target {
        uniform_tag::<IntervalOpenClosedTag, i32, uniform_int_distribution<i32, u32>>(
            INTERVAL_OPEN_CLOSED,
            &raw mut prng,
            val,
            target,
        )
    } else {
        uniform_tag::<IntervalClosedOpenTag, i32, uniform_int_distribution<i32, u32>>(
            INTERVAL_CLOSED_OPEN,
            &raw mut prng,
            target,
            val,
        )
    }
}

pub unsafe fn shrink_towards_u8(mut prng: BitGenRef, val: u8, target: u8) -> u8 {
    if val < target {
        uniform_tag::<IntervalOpenClosedTag, u8, uniform_int_distribution<u8>>(
            INTERVAL_OPEN_CLOSED,
            &raw mut prng,
            val,
            target,
        )
    } else {
        uniform_tag::<IntervalClosedOpenTag, u8, uniform_int_distribution<u8>>(
            INTERVAL_CLOSED_OPEN,
            &raw mut prng,
            target,
            val,
        )
    }
}

pub unsafe fn shrink_towards_u32(mut prng: BitGenRef, val: u32, target: u32) -> u32 {
    if val < target {
        uniform_tag::<IntervalOpenClosedTag, u32, uniform_int_distribution<u32>>(
            INTERVAL_OPEN_CLOSED,
            &raw mut prng,
            val,
            target,
        )
    } else {
        uniform_tag::<IntervalClosedOpenTag, u32, uniform_int_distribution<u32>>(
            INTERVAL_CLOSED_OPEN,
            &raw mut prng,
            target,
            val,
        )
    }
}

pub unsafe fn shrink_towards_u16(mut prng: BitGenRef, val: u16, target: u16) -> u16 {
    if val < target {
        uniform_tag::<IntervalOpenClosedTag, u16, uniform_int_distribution<u16>>(
            INTERVAL_OPEN_CLOSED,
            &raw mut prng,
            val,
            target,
        )
    } else {
        uniform_tag::<IntervalClosedOpenTag, u16, uniform_int_distribution<u16>>(
            INTERVAL_CLOSED_OPEN,
            &raw mut prng,
            target,
            val,
        )
    }
}
