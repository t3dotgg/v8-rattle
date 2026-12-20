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

use crate::include::v8_maybe::{Dtor, NewWithZone};
use crate::lib::algorithm::{ConstexprWmemchr, find_wrap_iter_5, find_wrap_iter_6};
use crate::lib::functional::{Destroy, NewMove, __policy_func, __policy_storage};
use crate::lib::iterator::{eq_wrap_iter_wrap_iter, sub_wrap_iter};
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::vector::vector;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::FromValueValue;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase, FromValue, GetValueElementOfImplCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    AutodetectAggregatePrinter, IntegralPrinter, UnknownPrinter, autodetect_type_printer, autodetect_type_printer_2,
    autodetect_type_printer_3,
};
use std::marker::PhantomData;
#[cfg(feature = "unittests")]
use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, EdgeKind, OpKind, SyntheticModuleKind, ThenSettleKind, WrapperKind,
};
#[cfg(feature = "unittests")]
use crate::imports::construct_with_file_and_failure_msg;
#[cfg(feature = "unittests")]
use crate::lib::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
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
use crate::third_party::fuzztest::src::fuzztest::domain_core::Construct;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{Init, Mutate};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::ParseCorpus_2;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::DomainModel;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::serialization_helpers::SerializeCorpusElementOfImplCorpusType;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::printer::{GetPrinter_4, GetPrinter_5};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::absl::types::source_location::{PrivateTag, SourceLocation};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional::{Assign, NewCopy};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string_view::string_view;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::vector::VectorConstructTransaction;
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::memory_pool::Ctor;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::status::status::{Status, ok_status};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    GetValue, ValidateCorpusValueElementOfImplCorpusType,
};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_mutation_helpers::Size;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    HasProbabilityToReturnSeed_8, HasProbabilityToReturnSeed_9, New, ReportBadSeedAndExit, WithSeedsI8,
};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::StringPrinter;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::strong_alias::SharedFlag;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::copies::lib::vector::VectorBool;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::value_type::{GenericKind, Nullability, ValueType};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_opcodes::WasmOpcode;

pub type ElementOfImplCorpusType = usize;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementOfImpl<T, U = vector<T, allocator<T>>> {
    pub base: DomainBase<ElementOfImpl<T, U>, T, ElementOfImplCorpusType, vector<usize, allocator<usize>>, U>,
    pub values: U,
    pub _of: PhantomData<T>,
}

impl<T: Copy, U: Copy> ElementOfImpl<T, U> {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self
    where
        __policy_func<unsafe fn(*mut U, *const __policy_storage)>: NewMove,
        U: NewWithZone<*mut U, (), false, (), (), false>,
    {
        Self { base: DomainBase::<ElementOfImpl<T, U>, T, ElementOfImplCorpusType, vector<usize, allocator<usize>>, U>::new_move(other as *mut DomainBase<Self, T, ElementOfImplCorpusType, vector<usize, allocator<usize>>, U>), values: <U as NewWithZone<*mut U, (), false, (), (), false>>::new(&raw mut (*other).values), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        U: Dtor<(), (), (), 0, 0, 0>,
        __policy_func<unsafe fn(*mut U, *const __policy_storage)>: Destroy,
    {
        <U as Dtor<(), (), (), 0, 0, 0>>::dtor(&raw mut (*this).values);
        DomainBase::<ElementOfImpl<T, U>, T, ElementOfImplCorpusType, vector<usize, allocator<usize>>, U>::destroy(
            this as *mut DomainBase<Self, T, ElementOfImplCorpusType, vector<usize, allocator<usize>>, U>,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn init(this: *mut Self, mut prng: BitGenRef) -> ElementOfImplCorpusType
    where
        U: rt::Destroy + Size,
        DomainBase<Self, T, ElementOfImplCorpusType, vector<usize, allocator<usize>>, U>: WithSeedsI8<U, Self>,
        __policy_func<unsafe fn(*mut U, *const __policy_storage)>: Assign,
        Self: HasProbabilityToReturnSeed_8,
    {
        let mut seed = DomainBase::<ElementOfImpl<T, U>, T, ElementOfImplCorpusType, vector<usize, allocator<usize>>, U>::maybe_get_random_seed_bit_gen_ref_3(this as *mut DomainBase<Self, T, ElementOfImplCorpusType, vector<usize, allocator<usize>>, U>, prng);
        if seed.to_bool() {
            return *optional::deref_mut(&raw mut seed);
        }
        uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(
            &raw mut prng,
            0,
            <U as Size>::size(&raw const (*this).values),
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut ElementOfImplCorpusType,
        mut prng: BitGenRef,
        p3: *const MutationMetadata,
        only_shrink: bool,
    ) where
        U: Size,
    {
        if <U as Size>::size(&raw const (*this).values) <= 1 {
            return;
        }
        if only_shrink {
            let mut index = *val;
            if index == 0 {
                return;
            }
            index = uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(&raw mut prng, 0, index);
            *val = index;
            return;
        }
        // Choose a different index.
        let offset = uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(
            &raw mut prng,
            1,
            <U as Size>::size(&raw const (*this).values),
        );
        let mut index = *val;
        index = index.wrapping_add(offset);
        if index >= <U as Size>::size(&raw const (*this).values) {
            index = index.wrapping_sub(<U as Size>::size(&raw const (*this).values));
        }
        *val = index;
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> IntegralPrinter { autodetect_type_printer() }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn parse_corpus(this: *const Self, obj: *const IRObject) -> optional<usize> {
        IRObject::to_corpus_element_of_impl_corpus_type(obj)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: ElementOfImplCorpusType) {
        IRObject::from_corpus(ret, v);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: ElementOfImplCorpusType)
    where
        U: Size,
    {
        if corpus_value < <U as Size>::size(&raw const (*this).values) {
            ok_status(ret);
            return;
        }
        invalid_argument_error(
            ret,
            string_view::of(c"Invalid ElementOf() value"),
            SourceLocation::current(
                rt::zeroed!(PrivateTag),
                114,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
            ),
        );
    }
}

impl<T: Copy> ElementOfImpl<T> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
    {
        Self {
            base: <DomainBase<ElementOfImpl<T>, T, ElementOfImplCorpusType>>::new_copy(
                other as *const DomainBase<Self, T, ElementOfImplCorpusType>,
            ),
            values: vector::new_copy(&raw const (*other).values),
            _of: PhantomData,
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct(this: *mut Self, values: *mut vector<T, allocator<T>>)
    where
        DomainModel<Self, T>: rt::Destroy + New<Self>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
    {
        *(this as *mut DomainBase<Self, T, ElementOfImplCorpusType>) =
            <DomainBase<ElementOfImpl<T>, T, ElementOfImplCorpusType>>::new_2();
        (*this).values = vector::new_move(values);
        {
            rt::temp!(t, LogMessageFatal);
            if !!vector::empty(&raw const (*this).values) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
                    47,
                    c"!values_.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8(
                    LogMessage::shl_i8(
                        LogMessage::internal_stream(t.live() as *mut LogMessage),
                        rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                    ),
                    rt::literal(b"ElementOf requires a non empty list.\0"),
                ));
            }
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn init_bit_gen_ref(this: *mut Self, mut prng: BitGenRef) -> ElementOfImplCorpusType
    where
        vector<T, allocator<T>>: rt::Destroy,
        DomainBase<Self, T, ElementOfImplCorpusType>: ReportBadSeedAndExit<T>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
        Self: HasProbabilityToReturnSeed_9,
    {
        let mut seed = <DomainBase<ElementOfImpl<T>, T, ElementOfImplCorpusType>>::maybe_get_random_seed_bit_gen_ref_12(
            this as *mut DomainBase<Self, T, ElementOfImplCorpusType>,
            prng,
        );
        if seed.to_bool() {
            return *optional::deref_mut(&raw mut seed);
        }
        uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(
            &raw mut prng,
            0,
            vector::size(&raw const (*this).values),
        )
    }

    #[inline]
    pub unsafe fn get_value(this: *const Self, value: ElementOfImplCorpusType) -> T {
        *vector::index(&raw const (*this).values, value)
    }

    #[inline]
    pub unsafe fn from_value_2(this: *const Self, v: *const T) -> optional<usize> {
        // For simple scalar types we try to find them in the list.
        // Otherwise, we fail unconditionally because we might not be able to
        // effectively compare the values.
        // Checking for `operator==` is not enough. You will have false positives
        // where `operator==` exists but it either doens't compile or it gives the
        // wrong answer.
        // TODO(b/298068402): Improve this.
        optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT)
    }

    #[inline]
    pub unsafe fn from_value_3(this: *const Self, v: T) -> optional<usize>
    where
        *const T: ConstexprWmemchr<T>,
    {
        // For simple scalar types we try to find them in the list.
        // Otherwise, we fail unconditionally because we might not be able to
        // effectively compare the values.
        // Checking for `operator==` is not enough. You will have false positives
        // where `operator==` exists but it either doens't compile or it gives the
        // wrong answer.
        // TODO(b/298068402): Improve this.
        let it = find_wrap_iter_6(vector::begin(&raw const (*this).values), vector::end(&raw const (*this).values), v);
        if eq_wrap_iter_wrap_iter(it, vector::end(&raw const (*this).values)) {
            optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT)
        } else {
            optional::from_value(sub_wrap_iter(it, vector::begin(&raw const (*this).values)) as ElementOfImplCorpusType)
        }
    }

    #[inline]
    pub unsafe fn from_value(this: *const Self, v: T) -> optional<usize> {
        // For simple scalar types we try to find them in the list.
        // Otherwise, we fail unconditionally because we might not be able to
        // effectively compare the values.
        // Checking for `operator==` is not enough. You will have false positives
        // where `operator==` exists but it either doens't compile or it gives the
        // wrong answer.
        // TODO(b/298068402): Improve this.
        let it = find_wrap_iter_5(vector::begin(&raw const (*this).values), vector::end(&raw const (*this).values), v);
        if eq_wrap_iter_wrap_iter(it, vector::end(&raw const (*this).values)) {
            optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT)
        } else {
            optional::from_value(sub_wrap_iter(it, vector::begin(&raw const (*this).values)) as ElementOfImplCorpusType)
        }
    }

    #[inline]
    pub unsafe fn get_printer_2(this: *const Self) -> UnknownPrinter { autodetect_type_printer_2() }

    #[inline]
    pub unsafe fn get_printer_3(this: *const Self) -> AutodetectAggregatePrinter { autodetect_type_printer_3() }
}

impl<T: Copy> ElementOfImpl<vector<T, allocator<T>>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_copy_vector_element_of_impl(other: *const Self) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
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
    {
        Self { base: <DomainBase<ElementOfImpl<vector<T, allocator<T>>>, vector<T, allocator<T>>, ElementOfImplCorpusType>>::new_copy(other as *const DomainBase<Self, vector<T, allocator<T>>, ElementOfImplCorpusType>), values: vector::new_copy_vector_vector(&raw const (*other).values), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: Destroy,
    {
        vector::destroy_2(&raw mut (*this).values);
        <DomainBase<ElementOfImpl<vector<T, allocator<T>>>, vector<T, allocator<T>>, ElementOfImplCorpusType>>::destroy(
            this as *mut DomainBase<Self, vector<T, allocator<T>>, ElementOfImplCorpusType>,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn get_value_element_of_impl_corpus_type(
        ret: *mut vector<T, allocator<T>>,
        this: *const Self,
        value: ElementOfImplCorpusType,
    ) where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    {
        *ret = vector::new_copy(vector::index(&raw const (*this).values, value));
    }
}

impl<T: Copy, U: Copy> NewWithZone<*mut ElementOfImpl<T, U>, (), false, (), (), false> for ElementOfImpl<T, U>
where
    __policy_func<unsafe fn(*mut U, *const __policy_storage)>: NewMove,
    U: NewWithZone<*mut U, (), false, (), (), false>,
{
    #[inline(always)]
    unsafe fn new(other: *mut Self) -> Self { ElementOfImpl::<T, U>::new_move(other) }
}

#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<bool, VectorBool> as Ctor<*const ElementOfImpl<bool, VectorBool>, 0, (), (), (), (), (), (), (), (), (), ()>: ctor(this: *mut Self, other: *const Self) = Self::construct_copy);

impl<T: Copy, U: Copy> Dtor<(), (), (), 0, 0, 0> for ElementOfImpl<T, U>
where
    U: Dtor<(), (), (), 0, 0, 0>,
    __policy_func<unsafe fn(*mut U, *const __policy_storage)>: Destroy,
{
    #[inline(always)]
    unsafe fn dtor(this: *mut Self) { ElementOfImpl::<T, U>::destroy(this) }
}

#[cfg(feature = "unittests")]
impl<T: Copy> NewWithZone<*const ElementOfImpl<T>, (), false, (), (), false> for ElementOfImpl<T>
where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
{
    #[inline(always)]
    unsafe fn new(other: *const Self) -> Self { <ElementOfImpl<T>>::new_copy(other) }
}

#[cfg(feature = "unittests")]
rt::forward!(ElementOfImplGenericKind as NewWithZone<*const ElementOfImplGenericKind, (), false, (), (), false>: new(other: *const Self) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImplGenericKind as NewWithZone<*mut ElementOfImplGenericKind, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImplGenericKind as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImplWasmOpcode as NewWithZone<*const ElementOfImplWasmOpcode, (), false, (), (), false>: new(other: *const Self) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImplWasmOpcode as NewWithZone<*mut ElementOfImplWasmOpcode, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImplWasmOpcode as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImplGenericKind as Construct: construct(this: *mut Self, values: *mut vector<u32, allocator<u32>>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImplWasmOpcode as Construct: construct(this: *mut Self, values: *mut vector<u32, allocator<u32>>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<Value> as Init<ElementOfImplCorpusType>: init(this: *mut Self, prng: BitGenRef) -> ElementOfImplCorpusType = <ElementOfImpl<Value>>::init_bit_gen_ref);

#[cfg(feature = "unittests")]
impl<T: Copy> Init<ElementOfImplCorpusType> for ElementOfImpl<vector<T, allocator<T>>>
where
    vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
    DomainBase<Self, vector<T, allocator<T>>, ElementOfImplCorpusType>: ReportBadSeedAndExit<vector<T, allocator<T>>>,
    __policy_func<
        unsafe fn(*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>, *const __policy_storage),
    >: Assign,
    Self: HasProbabilityToReturnSeed_9,
{
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> ElementOfImplCorpusType {
        <ElementOfImpl<vector<T, allocator<T>>>>::init_bit_gen_ref(this, prng)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<SharedFlag> as Init<ElementOfImplCorpusType>: init(this: *mut Self, prng: BitGenRef) -> ElementOfImplCorpusType = <ElementOfImpl<SharedFlag>>::init_bit_gen_ref);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<FuzzExtMulPairwiseTree> as Init<ElementOfImplCorpusType>: init(this: *mut Self, prng: BitGenRef) -> ElementOfImplCorpusType = <ElementOfImpl<FuzzExtMulPairwiseTree>>::init_bit_gen_ref);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<ValueType> as Init<ElementOfImplCorpusType>: init(this: *mut Self, prng: BitGenRef) -> ElementOfImplCorpusType = <ElementOfImpl<ValueType>>::init_bit_gen_ref);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<bool, VectorBool> as Init<ElementOfImplCorpusType>: init(this: *mut Self, prng: BitGenRef) -> ElementOfImplCorpusType = Self::init);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<i8> as Init<ElementOfImplCorpusType>: init(this: *mut Self, prng: BitGenRef) -> ElementOfImplCorpusType = <ElementOfImpl<i8>>::init);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<i32> as Init<ElementOfImplCorpusType>: init(this: *mut Self, prng: BitGenRef) -> ElementOfImplCorpusType = <ElementOfImpl<i32>>::init);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<DefaultExportKind> as Init<ElementOfImplCorpusType>: init(this: *mut Self, prng: BitGenRef) -> ElementOfImplCorpusType = <ElementOfImpl<DefaultExportKind>>::init);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<DriverActionKind> as Init<ElementOfImplCorpusType>: init(this: *mut Self, prng: BitGenRef) -> ElementOfImplCorpusType = <ElementOfImpl<DriverActionKind>>::init);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<EdgeKind> as Init<ElementOfImplCorpusType>: init(this: *mut Self, prng: BitGenRef) -> ElementOfImplCorpusType = <ElementOfImpl<EdgeKind>>::init);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<OpKind> as Init<ElementOfImplCorpusType>: init(this: *mut Self, prng: BitGenRef) -> ElementOfImplCorpusType = <ElementOfImpl<OpKind>>::init);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<SyntheticModuleKind> as Init<ElementOfImplCorpusType>: init(this: *mut Self, prng: BitGenRef) -> ElementOfImplCorpusType = <ElementOfImpl<SyntheticModuleKind>>::init);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<ThenSettleKind> as Init<ElementOfImplCorpusType>: init(this: *mut Self, prng: BitGenRef) -> ElementOfImplCorpusType = <ElementOfImpl<ThenSettleKind>>::init);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<WrapperKind> as Init<ElementOfImplCorpusType>: init(this: *mut Self, prng: BitGenRef) -> ElementOfImplCorpusType = <ElementOfImpl<WrapperKind>>::init);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<Nullability> as Init<ElementOfImplCorpusType>: init(this: *mut Self, prng: BitGenRef) -> ElementOfImplCorpusType = <ElementOfImpl<Nullability>>::init);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<u32> as Init<ElementOfImplCorpusType>: init(this: *mut Self, prng: BitGenRef) -> ElementOfImplCorpusType = Self::init_u32);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImplGenericKind as Init<ElementOfImplCorpusType>: init(this: *mut Self, prng: BitGenRef) -> ElementOfImplCorpusType = Self::init);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImplWasmOpcode as Init<ElementOfImplCorpusType>: init(this: *mut Self, prng: BitGenRef) -> ElementOfImplCorpusType = Self::init);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> Mutate<ElementOfImplCorpusType, (), (), (), (), false> for ElementOfImpl<T, U>
where
    U: Size,
{
    #[inline(always)]
    unsafe fn mutate(
        this: *mut Self,
        val: *mut ElementOfImplCorpusType,
        prng: BitGenRef,
        p3: *const MutationMetadata,
        only_shrink: bool,
    ) {
        ElementOfImpl::<T, U>::mutate(this, val, prng, p3, only_shrink)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(ElementOfImplGenericKind as Mutate<ElementOfImplCorpusType, (), (), (), (), false>: mutate(this: *mut Self, val: *mut ElementOfImplCorpusType, prng: BitGenRef, p3: *const MutationMetadata, only_shrink: bool) = Self::mutate);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImplWasmOpcode as Mutate<ElementOfImplCorpusType, (), (), (), (), false>: mutate(this: *mut Self, val: *mut ElementOfImplCorpusType, prng: BitGenRef, p3: *const MutationMetadata, only_shrink: bool) = Self::mutate);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<Value> as GetValue<Value, ElementOfImplCorpusType, ()>: get_value(ret: *mut Value, this: *const Self, value: ElementOfImplCorpusType) = Self::get_value_value);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<bool, VectorBool> as GetValueElementOfImplCorpusType<ElementOfImplCorpusType, bool>: get_value(this: *const Self, value: ElementOfImplCorpusType) -> bool = Self::get_value);

impl<T: Copy> GetValueElementOfImplCorpusType<ElementOfImplCorpusType, T> for ElementOfImpl<T> {
    #[inline(always)]
    unsafe fn get_value(this: *const Self, value: ElementOfImplCorpusType) -> T {
        <ElementOfImpl<T>>::get_value(this, value)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> GetValue<vector<T, allocator<T>>, ElementOfImplCorpusType, ()> for ElementOfImpl<vector<T, allocator<T>>>
where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn get_value(ret: *mut vector<T, allocator<T>>, this: *const Self, value: ElementOfImplCorpusType) {
        <ElementOfImpl<vector<T, allocator<T>>>>::get_value_element_of_impl_corpus_type(ret, this, value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(ElementOfImplGenericKind as GetValueElementOfImplCorpusType<ElementOfImplCorpusType, GenericKind>: get_value(this: *const Self, value: ElementOfImplCorpusType) -> GenericKind = Self::get_value);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImplWasmOpcode as GetValueElementOfImplCorpusType<ElementOfImplCorpusType, WasmOpcode>: get_value(this: *const Self, value: ElementOfImplCorpusType) -> WasmOpcode = Self::get_value);

impl<T: Copy> FromValueValue<T, optional<usize>, (), ()> for ElementOfImpl<T> {
    #[inline(always)]
    unsafe fn from_value(this: *const Self, v: *const T) -> optional<usize> {
        <ElementOfImpl<T>>::from_value_2(this, v)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<bool, VectorBool> as FromValue<bool>: from_value(this: *const Self, v: bool) -> optional<usize> = Self::from_value);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<i8> as FromValue<i8>: from_value(this: *const Self, v: i8) -> optional<usize> = Self::from_value_i8);
rt::forward!(ElementOfImpl<i32> as FromValue<i32>: from_value(this: *const Self, v: i32) -> optional<usize> = <ElementOfImpl<i32>>::from_value_3);
rt::forward!(ElementOfImpl<u32> as FromValue<u32>: from_value(this: *const Self, v: u32) -> optional<usize> = <ElementOfImpl<u32>>::from_value_3);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<DefaultExportKind> as FromValue<DefaultExportKind>: from_value(this: *const Self, v: DefaultExportKind) -> optional<usize> = <ElementOfImpl<DefaultExportKind>>::from_value);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<DriverActionKind> as FromValue<DriverActionKind>: from_value(this: *const Self, v: DriverActionKind) -> optional<usize> = <ElementOfImpl<DriverActionKind>>::from_value);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<EdgeKind> as FromValue<EdgeKind>: from_value(this: *const Self, v: EdgeKind) -> optional<usize> = <ElementOfImpl<EdgeKind>>::from_value);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<OpKind> as FromValue<OpKind>: from_value(this: *const Self, v: OpKind) -> optional<usize> = <ElementOfImpl<OpKind>>::from_value);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<SyntheticModuleKind> as FromValue<SyntheticModuleKind>: from_value(this: *const Self, v: SyntheticModuleKind) -> optional<usize> = <ElementOfImpl<SyntheticModuleKind>>::from_value);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<ThenSettleKind> as FromValue<ThenSettleKind>: from_value(this: *const Self, v: ThenSettleKind) -> optional<usize> = <ElementOfImpl<ThenSettleKind>>::from_value);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<WrapperKind> as FromValue<WrapperKind>: from_value(this: *const Self, v: WrapperKind) -> optional<usize> = <ElementOfImpl<WrapperKind>>::from_value);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<Nullability> as FromValue<Nullability>: from_value(this: *const Self, v: Nullability) -> optional<usize> = <ElementOfImpl<Nullability>>::from_value);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImplGenericKind as FromValue<GenericKind>: from_value(this: *const Self, v: GenericKind) -> optional<usize> = Self::from_value);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImplWasmOpcode as FromValue<WasmOpcode>: from_value(this: *const Self, v: WasmOpcode) -> optional<usize> = Self::from_value);

#[cfg(feature = "unittests")]
impl<T: Copy> GetPrinter_5<UnknownPrinter> for ElementOfImpl<T> {
    #[inline(always)]
    unsafe fn get_printer(this: *const Self) -> UnknownPrinter { <ElementOfImpl<T>>::get_printer_2(this) }
}

#[cfg(feature = "unittests")]
rt::forward!(ElementOfImpl<vector<u8, allocator<u8>>> as GetPrinter_4: get_printer(this: *const Self) -> StringPrinter = Self::get_printer_u8);

#[cfg(feature = "unittests")]
impl<T: Copy> GetPrinter_5<AutodetectAggregatePrinter> for ElementOfImpl<T> {
    #[inline(always)]
    unsafe fn get_printer(this: *const Self) -> AutodetectAggregatePrinter { <ElementOfImpl<T>>::get_printer_3(this) }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> ParseCorpus_2<optional<usize>, (), ()> for ElementOfImpl<T, U> {
    #[inline(always)]
    unsafe fn parse_corpus(this: *const Self, obj: *const IRObject) -> optional<usize> {
        ElementOfImpl::<T, U>::parse_corpus(this, obj)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(ElementOfImplGenericKind as ParseCorpus_2<optional<usize>, (), ()>: parse_corpus(this: *const Self, obj: *const IRObject) -> optional<usize> = Self::parse_corpus);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> SerializeCorpusElementOfImplCorpusType for ElementOfImpl<T, U> {
    #[inline(always)]
    unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: ElementOfImplCorpusType) {
        ElementOfImpl::<T, U>::serialize_corpus(ret, this, v)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(ElementOfImplGenericKind as SerializeCorpusElementOfImplCorpusType: serialize_corpus(ret: *mut IRObject, this: *const Self, v: ElementOfImplCorpusType) = Self::serialize_corpus);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> ValidateCorpusValueElementOfImplCorpusType for ElementOfImpl<T, U>
where
    U: Size,
{
    #[inline(always)]
    unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: ElementOfImplCorpusType) {
        ElementOfImpl::<T, U>::validate_corpus_value(ret, this, corpus_value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(ElementOfImplGenericKind as ValidateCorpusValueElementOfImplCorpusType: validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: ElementOfImplCorpusType) = Self::validate_corpus_value);
#[cfg(feature = "unittests")]
rt::forward!(ElementOfImplWasmOpcode as ValidateCorpusValueElementOfImplCorpusType: validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: ElementOfImplCorpusType) = Self::validate_corpus_value);
