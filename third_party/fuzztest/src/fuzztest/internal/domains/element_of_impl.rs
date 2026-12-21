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
// From third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h

use rt::{Place as _, Text as _};
#[cfg(feature = "unittests")]
use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, EdgeKind, OpKind, SyntheticModuleKind, ThenSettleKind, WrapperKind,
};
#[cfg(feature = "unittests")]
use crate::imports::construct_with_file_and_failure_msg;
#[cfg(feature = "unittests")]
use crate::lib::absl::log::internal::log_message::LogMessageFatal;
#[cfg(feature = "unittests")]
use crate::lib::absl::log::internal::voidify::Voidify;
#[cfg(feature = "unittests")]
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
#[cfg(feature = "unittests")]
use crate::lib::absl::random::distributions::uniform_bit_gen_ref;
#[cfg(feature = "unittests")]
use crate::lib::absl::random::uniform_int_distribution::uniform_int_distribution;
#[cfg(feature = "unittests")]
use crate::lib::json::value::Value;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImplGenericKind, ElementOfImplWasmOpcode,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::FuzzExtMulPairwiseTree;
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::status::status::invalid_argument_error;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::MutateElementOfImplCorpusType;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase, GetValueElementOfImplCorpusType, GetValueElementOfImplCorpusType_2, HasProbabilityToReturnSeed_3,
    HasProbabilityToReturnSeed_5, Init, New, ReportBadSeedAndExit,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_maybe::NewWithZone;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::absl::types::source_location::{PrivateTag, SourceLocation};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional::{Assign, Destroy, NewCopy, NewMove, __policy_func, __policy_storage};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter, sub_wrap_iter};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{ConstructAtChunkSourceChunk, DestroyAt, allocator};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::optional::{NULLOPT, optional_2};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string_view::string_view;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::vector::{VectorConstructTransaction, vector};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::status::status::{Status, ok_status};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::{
    Destroy_4, DomainModel, FromValue, ValidateCorpusValueElementOfImplCorpusType,
};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    AutodetectAggregatePrinter, IntegralPrinter, UnknownPrinter, autodetect_type_printer, autodetect_type_printer_2,
    autodetect_type_printer_4,
};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;
#[cfg(not(feature = "libv8.so"))]
use std::marker::PhantomData;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::strong_alias::SharedFlag;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::copies::lib::vector::VectorBool;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::value_type::{Nullability, ValueType};

pub type ElementOfImplCorpusType = usize;

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementOfImpl<T, U = vector<T, allocator<T>>> {
    pub base: DomainBase<ElementOfImpl<T, U>, T, ElementOfImplCorpusType, vector<usize, allocator<usize>>, U>,
    pub values: U,
    pub _of: PhantomData<T>,
}

#[cfg(feature = "unittests")]
rt::derives!([T: Copy, U: Copy] ElementOfImpl<T, U>, base: DomainBase<ElementOfImpl<T, U>, T, ElementOfImplCorpusType, vector<usize, allocator<usize>>, U>);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> ElementOfImpl<T, U> {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self
    where
        __policy_func<unsafe fn(*mut U, *const __policy_storage)>: NewMove,
        U: NewWithZone<Ptr<U>, false, (), (), (), false>,
    {
        Self { base: DomainBase::<ElementOfImpl<T, U>, T, ElementOfImplCorpusType, vector<usize, allocator<usize>>, U>::new_move(other.cast()), values: <U as NewWithZone<Ptr<U>, false, (), (), (), false>>::new(other.values.p()), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn get_printer(&self) -> IntegralPrinter { autodetect_type_printer() }

    #[inline]
    pub unsafe fn parse_corpus(&self, obj: Ptr<IRObject>) -> optional_2<usize> {
        obj.to_corpus_element_of_impl_corpus_type()
    }

    #[inline]
    pub unsafe fn serialize_corpus(&self, ret: Ptr<IRObject>, v: ElementOfImplCorpusType) {
        IRObject::from_corpus(ret, v);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> ElementOfImpl<T> {
    #[inline]
    pub unsafe fn destroy_2(&self)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Destroy,
        Ptr<T>: DestroyAt<()>,
    {
        self.values.destroy_2();
        <DomainBase<ElementOfImpl<T>, T, ElementOfImplCorpusType>>::destroy_2(self);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
    {
        Self {
            base: <DomainBase<ElementOfImpl<T>, T, ElementOfImplCorpusType>>::new_copy_domain_base(other.cast()),
            values: vector::new_copy(other.values.p()),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Destroy,
    {
        self.values.destroy();
        <DomainBase<ElementOfImpl<T>, T, ElementOfImplCorpusType>>::destroy_2(self);
    }

    #[inline]
    pub unsafe fn construct(&self, values: Ptr<vector<T, allocator<T>>>)
    where
        DomainModel<Self, T>: rt::Destroy + New<Self>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
    {
        *self.p().cast::<DomainBase<Self, T, ElementOfImplCorpusType>>().m() =
            <DomainBase<ElementOfImpl<T>, T, ElementOfImplCorpusType>>::new_2();
        self.m().values = vector::new_move(values);
        if !!self.values.empty() {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
                47,
                c"!values_.empty()".as_ptr(),
            );
            rt::zeroed!(Voidify).and(
                t.live()
                    .internal_stream()
                    .shl_i8::<40>(Ptr::new(rt::literal(b"[Failed precondition] Incorrect usage: \0")))
                    .shl_i8::<37>(Ptr::new(rt::literal(b"ElementOf requires a non empty list.\0"))),
            );
        }
    }

    #[inline]
    pub unsafe fn init_2(&self, mut prng: BitGenRef) -> ElementOfImplCorpusType
    where
        vector<T, allocator<T>>: rt::Destroy,
        DomainBase<Self, T, ElementOfImplCorpusType>: ReportBadSeedAndExit<T>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
        Self: HasProbabilityToReturnSeed_5,
    {
        let seed = self.maybe_get_random_seed_bit_gen_ref_6(prng);
        if seed.to_bool() {
            return *seed.deref_mut();
        }
        uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(prng.p(), 0, self.values.size())
    }

    #[inline]
    pub unsafe fn init(&self, mut prng: BitGenRef) -> ElementOfImplCorpusType
    where
        vector<T, allocator<T>>: rt::Destroy,
        __wrap_iter<Ptr<T>>: Find<T, ()>,
        DomainBase<Self, T, ElementOfImplCorpusType>: ReportBadSeedAndExit<T>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
        Self: HasProbabilityToReturnSeed_3<T, ElementOfImplCorpusType>,
    {
        let seed = self.maybe_get_random_seed_bit_gen_ref_3(prng);
        if seed.to_bool() {
            return *seed.deref_mut();
        }
        uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(prng.p(), 0, self.values.size())
    }

    #[inline]
    pub unsafe fn mutate(
        &self,
        val: Ptr<ElementOfImplCorpusType>,
        mut prng: BitGenRef,
        p3: Ptr<MutationMetadata>,
        only_shrink: bool,
    ) {
        if self.values.size() <= 1 {
            return;
        }
        if only_shrink {
            let mut index = *val;
            if index == 0 {
                return;
            }
            index = uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(prng.p(), 0, index);
            *val.m() = index;
            return;
        }
        // Choose a different index.
        let offset = uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(prng.p(), 1, self.values.size());
        let mut index = *val;
        index = index.wrapping_add(offset);
        if index >= self.values.size() {
            index = index.wrapping_sub(self.values.size());
        }
        *val.m() = index;
    }

    #[inline]
    pub unsafe fn get_value(&self, value: ElementOfImplCorpusType) -> T { *self.values.index(value) }

    #[inline]
    pub unsafe fn from_value_2(&self, v: Ptr<T>) -> optional_2<usize> {
        // For simple scalar types we try to find them in the list.
        // Otherwise, we fail unconditionally because we might not be able to
        // effectively compare the values.
        // Checking for `operator==` is not enough. You will have false positives
        // where `operator==` exists but it either doens't compile or it gives the
        // wrong answer.
        // TODO(b/298068402): Improve this.
        optional_2::from_nullopt_t(NULLOPT)
    }

    #[inline]
    pub unsafe fn from_value(&self, v: T) -> optional_2<usize>
    where
        __wrap_iter<Ptr<T>>: Find<T, ()>,
    {
        // For simple scalar types we try to find them in the list.
        // Otherwise, we fail unconditionally because we might not be able to
        // effectively compare the values.
        // Checking for `operator==` is not enough. You will have false positives
        // where `operator==` exists but it either doens't compile or it gives the
        // wrong answer.
        // TODO(b/298068402): Improve this.
        let it = <__wrap_iter<Ptr<T>> as Find<T, ()>>::find(self.values.begin(), self.values.end(), v);
        if eq_wrap_iter(it, self.values.end()) {
            optional_2::<usize>::from_nullopt_t(NULLOPT)
        } else {
            optional_2::from_value(sub_wrap_iter(it, self.values.begin()) as ElementOfImplCorpusType)
        }
    }

    #[inline]
    pub unsafe fn get_printer_2(&self) -> UnknownPrinter { autodetect_type_printer_2() }

    #[inline]
    pub unsafe fn get_printer_3(&self) -> AutodetectAggregatePrinter { autodetect_type_printer_4() }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: ElementOfImplCorpusType) {
        if corpus_value < self.values.size() {
            ok_status(ret);
            return;
        }
        invalid_argument_error(
            ret,
            string_view::of(c"Invalid ElementOf() value"),
            SourceLocation::current(
                rt::zeroed!(PrivateTag),
                114,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".p(),
            ),
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> ElementOfImpl<vector<T, allocator<T>>> {
    #[inline]
    pub unsafe fn new_copy_vector_element_of_impl(other: Ptr<Self>) -> Self
    where
        VectorConstructTransaction<
            vector<T, allocator<T>>,
            allocator<vector<T, allocator<T>>>,
            vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
        >: rt::Destroy,
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: NewCopy,
        Ptr<vector<T, allocator<T>>>:
            ConstructAtChunkSourceChunk<Ptr<vector<T, allocator<T>>>, Ptr<vector<T, allocator<T>>>, 0, 0, false>,
    {
        Self { base: <DomainBase<ElementOfImpl<vector<T, allocator<T>>>, vector<T, allocator<T>>, ElementOfImplCorpusType>>::new_copy_domain_base(other.cast()), values: vector::<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>::new_copy_vector(other.values.p()), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn get_value_element_of_impl_corpus_type(
        &self,
        ret: Ptr<vector<T, allocator<T>>>,
        value: ElementOfImplCorpusType,
    ) where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    {
        *ret.m() = vector::new_copy(self.values.index(value));
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> NewWithZone<Ptr<ElementOfImpl<T, U>>, false, (), (), (), false> for ElementOfImpl<T, U>
where
    __policy_func<unsafe fn(*mut U, *const __policy_storage)>: NewMove,
    U: NewWithZone<Ptr<U>, false, (), (), (), false>,
{
    #[inline(always)]
    unsafe fn new(other: Ptr<ElementOfImpl<T, U>>) -> Self { ElementOfImpl::<T, U>::new_move(other) }
}

#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<bool, VectorBool> as Destroy_4: destroy(&self) = Self::destroy);

#[cfg(feature = "unittests")]
impl<T: Copy> Destroy_4 for ElementOfImpl<T>
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(&self) { <ElementOfImpl<T>>::destroy(self) }
}

#[cfg(feature = "unittests")]
rt::forward!(ElementOfImplGenericKind as NewWithZone<Ptr<ElementOfImplGenericKind>, false, (), (), (), false>: new(other: Ptr<ElementOfImplGenericKind>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImplWasmOpcode as NewWithZone<Ptr<ElementOfImplWasmOpcode>, false, (), (), (), false>: new(other: Ptr<ElementOfImplWasmOpcode>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<Value> as Init: init(&self, prng: BitGenRef) -> ElementOfImplCorpusType = <ElementOfImpl<Value>>::init_2);

#[cfg(feature = "unittests")]
impl<T: Copy> Init for ElementOfImpl<vector<T, allocator<T>>>
where
    vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
    DomainBase<Self, vector<T, allocator<T>>, ElementOfImplCorpusType>: ReportBadSeedAndExit<vector<T, allocator<T>>>,
    __policy_func<
        unsafe fn(*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>, *const __policy_storage),
    >: Assign,
    Self: HasProbabilityToReturnSeed_5,
{
    #[inline(always)]
    unsafe fn init(&self, prng: BitGenRef) -> ElementOfImplCorpusType {
        <ElementOfImpl<vector<T, allocator<T>>>>::init_2(self, prng)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<SharedFlag> as Init: init(&self, prng: BitGenRef) -> ElementOfImplCorpusType = <ElementOfImpl<SharedFlag>>::init_2);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<FuzzExtMulPairwiseTree> as Init: init(&self, prng: BitGenRef) -> ElementOfImplCorpusType = <ElementOfImpl<FuzzExtMulPairwiseTree>>::init_2);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<ValueType> as Init: init(&self, prng: BitGenRef) -> ElementOfImplCorpusType = <ElementOfImpl<ValueType>>::init_2);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<bool, VectorBool> as Init: init(&self, prng: BitGenRef) -> ElementOfImplCorpusType = Self::init);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<i8> as Init: init(&self, prng: BitGenRef) -> ElementOfImplCorpusType = <ElementOfImpl<i8>>::init);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<i32> as Init: init(&self, prng: BitGenRef) -> ElementOfImplCorpusType = <ElementOfImpl<i32>>::init);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<u32> as Init: init(&self, prng: BitGenRef) -> ElementOfImplCorpusType = <ElementOfImpl<u32>>::init);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<DefaultExportKind> as Init: init(&self, prng: BitGenRef) -> ElementOfImplCorpusType = <ElementOfImpl<DefaultExportKind>>::init);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<DriverActionKind> as Init: init(&self, prng: BitGenRef) -> ElementOfImplCorpusType = <ElementOfImpl<DriverActionKind>>::init);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<EdgeKind> as Init: init(&self, prng: BitGenRef) -> ElementOfImplCorpusType = <ElementOfImpl<EdgeKind>>::init);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<OpKind> as Init: init(&self, prng: BitGenRef) -> ElementOfImplCorpusType = <ElementOfImpl<OpKind>>::init);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<SyntheticModuleKind> as Init: init(&self, prng: BitGenRef) -> ElementOfImplCorpusType = <ElementOfImpl<SyntheticModuleKind>>::init);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<ThenSettleKind> as Init: init(&self, prng: BitGenRef) -> ElementOfImplCorpusType = <ElementOfImpl<ThenSettleKind>>::init);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<WrapperKind> as Init: init(&self, prng: BitGenRef) -> ElementOfImplCorpusType = <ElementOfImpl<WrapperKind>>::init);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<Nullability> as Init: init(&self, prng: BitGenRef) -> ElementOfImplCorpusType = <ElementOfImpl<Nullability>>::init);

#[cfg(feature = "unittests")]
impl<T: Copy> MutateElementOfImplCorpusType for ElementOfImpl<T> {
    #[inline(always)]
    unsafe fn mutate(
        &self,
        val: Ptr<ElementOfImplCorpusType>,
        prng: BitGenRef,
        p3: Ptr<MutationMetadata>,
        only_shrink: bool,
    ) {
        <ElementOfImpl<T>>::mutate(self, val, prng, p3, only_shrink)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<bool, VectorBool> as MutateElementOfImplCorpusType: mutate(&self, val: Ptr<ElementOfImplCorpusType>, prng: BitGenRef, p3: Ptr<MutationMetadata>, only_shrink: bool) = Self::mutate);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<Value> as GetValueElementOfImplCorpusType_2<Value>: get_value(&self, ret: Ptr<Value>, value: ElementOfImplCorpusType) = Self::get_value_value);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<bool, VectorBool> as GetValueElementOfImplCorpusType<bool>: get_value(&self, value: ElementOfImplCorpusType) -> bool = Self::get_value);

#[cfg(feature = "unittests")]
impl<T: Copy> GetValueElementOfImplCorpusType<T> for ElementOfImpl<T> {
    #[inline(always)]
    unsafe fn get_value(&self, value: ElementOfImplCorpusType) -> T { <ElementOfImpl<T>>::get_value(self, value) }
}

#[cfg(feature = "unittests")]
impl<T: Copy> GetValueElementOfImplCorpusType_2<vector<T, allocator<T>>> for ElementOfImpl<vector<T, allocator<T>>>
where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn get_value(&self, ret: Ptr<vector<T, allocator<T>>>, value: ElementOfImplCorpusType) {
        <ElementOfImpl<vector<T, allocator<T>>>>::get_value_element_of_impl_corpus_type(self, ret, value)
    }
}

pub trait Find<T, U>: Sized {
    unsafe fn find(__first: Self, __last: Self, __value: T) -> Self;
}

#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<bool, VectorBool> as FromValue<bool>: from_value(&self, v: bool) -> optional_2<usize> = Self::from_value);

#[cfg(feature = "unittests")]
impl<T: Copy> FromValue<T> for ElementOfImpl<T>
where
    __wrap_iter<Ptr<T>>: Find<T, ()>,
{
    #[inline(always)]
    unsafe fn from_value(&self, v: T) -> optional_2<usize> { <ElementOfImpl<T>>::from_value(self, v) }
}

#[cfg(feature = "unittests")]
impl<T: Copy> ValidateCorpusValueElementOfImplCorpusType for ElementOfImpl<T> {
    #[inline(always)]
    unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: ElementOfImplCorpusType) {
        <ElementOfImpl<T>>::validate_corpus_value(self, ret, corpus_value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<bool, VectorBool> as ValidateCorpusValueElementOfImplCorpusType: validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: ElementOfImplCorpusType) = Self::validate_corpus_value);
