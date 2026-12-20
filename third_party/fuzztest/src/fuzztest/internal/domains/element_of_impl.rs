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

use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, Destroy, DriverActionKind, EdgeKind, New, OpKind, SyntheticModuleKind, ThenSettleKind,
    WrapperKind,
};
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::include::v8_local_handle::Size;
use crate::lib::functional;
use crate::lib::absl::types::source_location::{PrivateTag, SourceLocation};
use crate::lib::algorithm::{find_ptr___wrap_iter_3, find_ptr___wrap_iter_5};
use crate::lib::cwchar::ConstexprWmemchr;
use crate::lib::functional::{Assign, NewCopy, NewMove, __policy_func, __policy_storage};
use crate::lib::iterator::{eq_wrap_iter_wrap_iter, sub_wrap_iter};
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::{VectorElementOfImplCorpusTypeAllocator, VectorU32Allocator, vector};
use crate::opaque::SharedFlagTag;
use crate::src::zone::zone_containers::Empty;
use crate::third_party::abseil_cpp::absl::status::status::{Status, ok_status};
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
use crate::third_party::fuzztest::src::fuzztest::domain_core::Mutate;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    FromValue_2, GetValue_2, Init, ParseCorpus_2,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::bit_flag_combination_of_impl::ValidateCorpusValue;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase, ReportBadSeedAndExit, WithSeeds_3,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::DomainModel;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    AutodetectAggregatePrinter, IntegralPrinter, UnknownPrinter, autodetect_type_printer, autodetect_type_printer_2,
    autodetect_type_printer_3,
};
#[cfg(feature = "v8")]
use crate::src::base::strong_alias::StrongAlias;
#[cfg(feature = "v8")]
use crate::src::copies::lib::vector::VectorBoolAllocator;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::{GenericKind, Nullability, ValueType};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_opcodes::WasmOpcode;

pub type ElementOfImplCorpusType = usize;

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementOfImpl<T, U = vector<T, allocator<T>>> {
    pub base: DomainBase<ElementOfImpl<T, U>, T, ElementOfImplCorpusType, VectorElementOfImplCorpusTypeAllocator, U>,
    pub values: U,
    pub _of: std::marker::PhantomData<T>,
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> ElementOfImpl<T, U> {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self
    where
        __policy_func<unsafe fn(*mut U, *const __policy_storage)>: NewMove,
        U: New<*mut U, false, (), (), (), false>,
    {
        Self {
            base: DomainBase::<
                ElementOfImpl<T, U>,
                T,
                ElementOfImplCorpusType,
                VectorElementOfImplCorpusTypeAllocator,
                U,
            >::new_move(
                p1 as *mut DomainBase<Self, T, ElementOfImplCorpusType, VectorElementOfImplCorpusTypeAllocator, U>,
            ),
            values: <U as New<*mut U, false, (), (), (), false>>::new(&raw mut (*p1).values),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self)
    where
        __policy_func<unsafe fn(*mut U, *const __policy_storage)>: NewCopy,
        U: ConstructCopy<*const U, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        DomainBase::<ElementOfImpl<T, U>, T, ElementOfImplCorpusType, VectorElementOfImplCorpusTypeAllocator, U>::construct_copy(this as *mut DomainBase<Self, T, ElementOfImplCorpusType, VectorElementOfImplCorpusTypeAllocator, U>, p1 as *const DomainBase<Self, T, ElementOfImplCorpusType, VectorElementOfImplCorpusTypeAllocator, U>);
        <U as ConstructCopy<*const U, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            &raw mut (*this).values,
            &raw const (*p1).values,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        U: Destroy<(), (), (), 0, 0, 0>,
        __policy_func<unsafe fn(*mut U, *const __policy_storage)>: functional::Destroy,
    {
        <U as Destroy<(), (), (), 0, 0, 0>>::destroy(&raw mut (*this).values);
        DomainBase::<ElementOfImpl<T, U>, T, ElementOfImplCorpusType, VectorElementOfImplCorpusTypeAllocator, U>::destroy(this as *mut DomainBase<Self, T, ElementOfImplCorpusType, VectorElementOfImplCorpusTypeAllocator, U>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, values: *mut U)
    where
        DomainModel<Self, T>: rt::Destroy + domain_type_erasure::Construct<Self>,
        __policy_func<unsafe fn(*mut U, *const __policy_storage)>: functional::New,
        U: New<*mut U, false, (), (), (), false> + Empty,
    {
        *(this as *mut DomainBase<Self, T, ElementOfImplCorpusType, VectorElementOfImplCorpusTypeAllocator, U>) = DomainBase::<ElementOfImpl<T, U>, T, ElementOfImplCorpusType, VectorElementOfImplCorpusTypeAllocator, U>::new();
        (*this).values = <U as New<*mut U, false, (), (), (), false>>::new(values);
        {
            rt::temp!(t, LogMessageFatal);
            if !!<U as Empty>::empty(&raw const (*this).values) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
                    47,
                    c"!values_.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<37>(
                    LogMessage::shl_i8::<40>(
                        LogMessage::internal_stream(t.live() as *mut LogMessage),
                        rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                    ),
                    rt::literal(b"ElementOf requires a non empty list.\0"),
                ));
            }
        }
    }

    #[inline]
    pub unsafe fn init(this: *mut Self, mut prng: BitGenRef) -> ElementOfImplCorpusType
    where
        U: rt::Destroy + Size,
        DomainBase<Self, T, ElementOfImplCorpusType, VectorElementOfImplCorpusTypeAllocator, U>: WithSeeds_3<U, Self>,
        __policy_func<unsafe fn(*mut U, *const __policy_storage)>: Assign,
    {
        let mut seed = DomainBase::<
            ElementOfImpl<T, U>,
            T,
            ElementOfImplCorpusType,
            VectorElementOfImplCorpusTypeAllocator,
            U,
        >::maybe_get_random_seed_bit_gen_ref::<optional<usize>>(
            this as *mut DomainBase<Self, T, ElementOfImplCorpusType, VectorElementOfImplCorpusTypeAllocator, U>,
            prng,
        );
        if seed.to_bool() {
            return *optional::<usize>::deref_mut(&raw mut seed);
        }
        uniform_bit_gen_ref::<usize, uniform_int_distribution<usize>>(
            &raw mut prng,
            0,
            <U as Size>::size(&raw const (*this).values),
        )
    }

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
            index = uniform_bit_gen_ref::<usize, uniform_int_distribution<usize>>(&raw mut prng, 0, index);
            *val = index;
            return;
        }
        // Choose a different index.
        let offset = uniform_bit_gen_ref::<usize, uniform_int_distribution<usize>>(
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

    #[inline]
    pub unsafe fn parse_corpus(this: *const Self, obj: *const IRObject) -> optional<usize> {
        IRObject::to_corpus_element_of_impl_corpus_type(obj)
    }

    #[inline]
    pub unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: ElementOfImplCorpusType) {
        IRObject::from_corpus::<ElementOfImplCorpusType>(ret, v);
    }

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
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Invalid ElementOf() value".as_ptr(),
                __size: 25,
                _of: std::marker::PhantomData,
            },
            SourceLocation::current(
                rt::zeroed!(PrivateTag),
                114,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
            ),
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> ElementOfImpl<vector<T, allocator<T>>> {
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: functional::Destroy,
    {
        vector::<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>::destroy_2(&raw mut (*this).values);
        <DomainBase<ElementOfImpl<vector<T, allocator<T>>>, vector<T, allocator<T>>, ElementOfImplCorpusType>>::destroy(
            this as *mut DomainBase<Self, vector<T, allocator<T>>, ElementOfImplCorpusType>,
        );
    }

    #[inline]
    pub unsafe fn get_value_element_of_impl_corpus_type(
        ret: *mut vector<T, allocator<T>>,
        this: *const Self,
        value: ElementOfImplCorpusType,
    ) where
        vector<T, allocator<T>>:
            ConstructCopy<*const vector<T, allocator<T>>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        <vector<T, allocator<T>> as ConstructCopy<
            *const vector<T, allocator<T>>,
            0,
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
            0,
        >>::construct_copy(
            ret,
            vector::<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>::index_const(
                &raw const (*this).values,
                value,
            ),
        );
    }
}

#[cfg(feature = "unittests")]
pub type ElementOfImplSharedFlag = ElementOfImpl<StrongAlias<SharedFlagTag, bool>>;

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> New<*mut ElementOfImpl<T, U>, false, (), (), (), false> for ElementOfImpl<T, U>
where
    __policy_func<unsafe fn(*mut U, *const __policy_storage)>: NewMove,
    U: New<*mut U, false, (), (), (), false>,
{
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { ElementOfImpl::<T, U>::new_move(p1) }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> ConstructCopy<*const ElementOfImpl<T, U>, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for ElementOfImpl<T, U>
where
    __policy_func<unsafe fn(*mut U, *const __policy_storage)>: NewCopy,
    U: ConstructCopy<*const U, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { ElementOfImpl::<T, U>::construct_copy(this, p1) }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> Destroy<(), (), (), 0, 0, 0> for ElementOfImpl<T, U>
where
    U: Destroy<(), (), (), 0, 0, 0>,
    __policy_func<unsafe fn(*mut U, *const __policy_storage)>: functional::Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ElementOfImpl::<T, U>::destroy(this) }
}

#[cfg(feature = "unittests")]
impl New<*mut ElementOfImplGenericKind, false, (), (), (), false> for ElementOfImplGenericKind {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { ElementOfImplGenericKind::new_move(p1) }
}

#[cfg(feature = "unittests")]
impl ConstructCopy<*const ElementOfImplGenericKind, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for ElementOfImplGenericKind
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { ElementOfImplGenericKind::construct_copy(this, p1) }
}

#[cfg(feature = "unittests")]
impl Destroy<(), (), (), 0, 0, 0> for ElementOfImplGenericKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ElementOfImplGenericKind::destroy(this) }
}

#[cfg(feature = "unittests")]
impl New<*mut ElementOfImplWasmOpcode, false, (), (), (), false> for ElementOfImplWasmOpcode {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { ElementOfImplWasmOpcode::new_move(p1) }
}

#[cfg(feature = "unittests")]
impl ConstructCopy<*const ElementOfImplWasmOpcode, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for ElementOfImplWasmOpcode
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { ElementOfImplWasmOpcode::construct_copy(this, p1) }
}

#[cfg(feature = "unittests")]
impl Destroy<(), (), (), 0, 0, 0> for ElementOfImplWasmOpcode {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ElementOfImplWasmOpcode::destroy(this) }
}

#[cfg(feature = "unittests")]
impl<T: Copy> ElementOfImpl<T> {
    #[inline]
    pub unsafe fn init_2(this: *mut Self, mut prng: BitGenRef) -> ElementOfImplCorpusType
    where
        vector<T, allocator<T>>: rt::Destroy,
        DomainBase<Self, T, ElementOfImplCorpusType>: ReportBadSeedAndExit<T>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
    {
        let mut seed = <DomainBase<ElementOfImpl<T>, T, ElementOfImplCorpusType>>::maybe_get_random_seed_bit_gen_ref_10(
            this as *mut DomainBase<Self, T, ElementOfImplCorpusType>,
            prng,
        );
        if seed.to_bool() {
            return *optional::<usize>::deref_mut(&raw mut seed);
        }
        uniform_bit_gen_ref::<usize, uniform_int_distribution<usize>>(
            &raw mut prng,
            0,
            vector::<T, allocator<T>>::size(&raw const (*this).values),
        )
    }

    #[inline]
    pub unsafe fn get_value(this: *const Self, value: ElementOfImplCorpusType) -> T {
        *vector::<T, allocator<T>>::index_const(&raw const (*this).values, value)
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
        let it = find_ptr___wrap_iter_3::<T>(
            vector::<T, allocator<T>>::begin_const(&raw const (*this).values),
            vector::<T, allocator<T>>::end_const(&raw const (*this).values),
            v,
        );
        if eq_wrap_iter_wrap_iter::<T>(it, vector::<T, allocator<T>>::end_const(&raw const (*this).values)) {
            optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT)
        } else {
            optional::<usize>::from_v(sub_wrap_iter::<T>(
                it,
                vector::<T, allocator<T>>::begin_const(&raw const (*this).values),
            ) as ElementOfImplCorpusType)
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
        let it = find_ptr___wrap_iter_5::<T>(
            vector::<T, allocator<T>>::begin_const(&raw const (*this).values),
            vector::<T, allocator<T>>::end_const(&raw const (*this).values),
            v,
        );
        if eq_wrap_iter_wrap_iter::<T>(it, vector::<T, allocator<T>>::end_const(&raw const (*this).values)) {
            optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT)
        } else {
            optional::<usize>::from_v(sub_wrap_iter::<T>(
                it,
                vector::<T, allocator<T>>::begin_const(&raw const (*this).values),
            ) as ElementOfImplCorpusType)
        }
    }

    #[inline]
    pub unsafe fn get_printer_2(this: *const Self) -> UnknownPrinter { autodetect_type_printer_2() }

    #[inline]
    pub unsafe fn get_printer_3(this: *const Self) -> AutodetectAggregatePrinter { autodetect_type_printer_3() }
}

pub trait Construct: Sized {
    unsafe fn construct(this: *mut Self, values: *mut VectorU32Allocator);
}

#[cfg(feature = "unittests")]
impl Construct for ElementOfImplGenericKind {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, values: *mut VectorU32Allocator) {
        ElementOfImplGenericKind::construct(this, values)
    }
}

#[cfg(feature = "unittests")]
impl Construct for ElementOfImplWasmOpcode {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, values: *mut VectorU32Allocator) {
        ElementOfImplWasmOpcode::construct(this, values)
    }
}

#[cfg(feature = "unittests")]
impl Init<ElementOfImplCorpusType> for ElementOfImpl<Value> {
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> ElementOfImplCorpusType {
        <ElementOfImpl<Value>>::init_2(this, prng)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> Init<ElementOfImplCorpusType> for ElementOfImpl<vector<T, allocator<T>>>
where
    vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
    DomainBase<Self, vector<T, allocator<T>>, ElementOfImplCorpusType>: ReportBadSeedAndExit<vector<T, allocator<T>>>,
    __policy_func<
        unsafe fn(*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>, *const __policy_storage),
    >: Assign,
{
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> ElementOfImplCorpusType {
        <ElementOfImpl<vector<T, allocator<T>>>>::init_2(this, prng)
    }
}

#[cfg(feature = "unittests")]
impl Init<ElementOfImplCorpusType> for ElementOfImplSharedFlag {
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> ElementOfImplCorpusType {
        ElementOfImplSharedFlag::init_2(this, prng)
    }
}

#[cfg(feature = "unittests")]
impl Init<ElementOfImplCorpusType> for ElementOfImpl<FuzzExtMulPairwiseTree> {
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> ElementOfImplCorpusType {
        <ElementOfImpl<FuzzExtMulPairwiseTree>>::init_2(this, prng)
    }
}

#[cfg(feature = "unittests")]
impl Init<ElementOfImplCorpusType> for ElementOfImpl<ValueType> {
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> ElementOfImplCorpusType {
        <ElementOfImpl<ValueType>>::init_2(this, prng)
    }
}

#[cfg(feature = "unittests")]
impl Init<ElementOfImplCorpusType> for ElementOfImpl<bool, VectorBoolAllocator> {
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> ElementOfImplCorpusType {
        ElementOfImpl::<bool, VectorBoolAllocator>::init(this, prng)
    }
}

#[cfg(feature = "unittests")]
impl Init<ElementOfImplCorpusType> for ElementOfImpl<i8> {
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> ElementOfImplCorpusType {
        <ElementOfImpl<i8>>::init(this, prng)
    }
}

#[cfg(feature = "unittests")]
impl Init<ElementOfImplCorpusType> for ElementOfImpl<i32> {
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> ElementOfImplCorpusType {
        <ElementOfImpl<i32>>::init(this, prng)
    }
}

#[cfg(feature = "unittests")]
impl Init<ElementOfImplCorpusType> for ElementOfImpl<u32> {
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> ElementOfImplCorpusType {
        <ElementOfImpl<u32>>::init(this, prng)
    }
}

#[cfg(feature = "unittests")]
impl Init<ElementOfImplCorpusType> for ElementOfImpl<DefaultExportKind> {
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> ElementOfImplCorpusType {
        <ElementOfImpl<DefaultExportKind>>::init(this, prng)
    }
}

#[cfg(feature = "unittests")]
impl Init<ElementOfImplCorpusType> for ElementOfImpl<DriverActionKind> {
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> ElementOfImplCorpusType {
        <ElementOfImpl<DriverActionKind>>::init(this, prng)
    }
}

#[cfg(feature = "unittests")]
impl Init<ElementOfImplCorpusType> for ElementOfImpl<EdgeKind> {
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> ElementOfImplCorpusType {
        <ElementOfImpl<EdgeKind>>::init(this, prng)
    }
}

#[cfg(feature = "unittests")]
impl Init<ElementOfImplCorpusType> for ElementOfImpl<OpKind> {
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> ElementOfImplCorpusType {
        <ElementOfImpl<OpKind>>::init(this, prng)
    }
}

#[cfg(feature = "unittests")]
impl Init<ElementOfImplCorpusType> for ElementOfImpl<SyntheticModuleKind> {
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> ElementOfImplCorpusType {
        <ElementOfImpl<SyntheticModuleKind>>::init(this, prng)
    }
}

#[cfg(feature = "unittests")]
impl Init<ElementOfImplCorpusType> for ElementOfImpl<ThenSettleKind> {
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> ElementOfImplCorpusType {
        <ElementOfImpl<ThenSettleKind>>::init(this, prng)
    }
}

#[cfg(feature = "unittests")]
impl Init<ElementOfImplCorpusType> for ElementOfImpl<WrapperKind> {
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> ElementOfImplCorpusType {
        <ElementOfImpl<WrapperKind>>::init(this, prng)
    }
}

#[cfg(feature = "unittests")]
impl Init<ElementOfImplCorpusType> for ElementOfImpl<Nullability> {
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> ElementOfImplCorpusType {
        <ElementOfImpl<Nullability>>::init(this, prng)
    }
}

#[cfg(feature = "unittests")]
impl Init<ElementOfImplCorpusType> for ElementOfImplGenericKind {
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> ElementOfImplCorpusType {
        ElementOfImplGenericKind::init(this, prng)
    }
}

#[cfg(feature = "unittests")]
impl Init<ElementOfImplCorpusType> for ElementOfImplWasmOpcode {
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> ElementOfImplCorpusType {
        ElementOfImplWasmOpcode::init(this, prng)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> Mutate<ElementOfImplCorpusType, (), (), (), ()> for ElementOfImpl<T, U>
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
impl Mutate<ElementOfImplCorpusType, (), (), (), ()> for ElementOfImplGenericKind {
    #[inline(always)]
    unsafe fn mutate(
        this: *mut Self,
        val: *mut ElementOfImplCorpusType,
        prng: BitGenRef,
        p3: *const MutationMetadata,
        only_shrink: bool,
    ) {
        ElementOfImplGenericKind::mutate(this, val, prng, p3, only_shrink)
    }
}

#[cfg(feature = "unittests")]
impl Mutate<ElementOfImplCorpusType, (), (), (), ()> for ElementOfImplWasmOpcode {
    #[inline(always)]
    unsafe fn mutate(
        this: *mut Self,
        val: *mut ElementOfImplCorpusType,
        prng: BitGenRef,
        p3: *const MutationMetadata,
        only_shrink: bool,
    ) {
        ElementOfImplWasmOpcode::mutate(this, val, prng, p3, only_shrink)
    }
}

pub trait GetValue<T>: Sized {
    unsafe fn get_value(ret: *mut T, this: *const Self, value: ElementOfImplCorpusType);
}

#[cfg(feature = "unittests")]
impl GetValue<Value> for ElementOfImpl<Value> {
    #[inline(always)]
    unsafe fn get_value(ret: *mut Value, this: *const Self, value: ElementOfImplCorpusType) {
        <ElementOfImpl<Value>>::get_value_value(ret, this, value)
    }
}

#[cfg(feature = "unittests")]
impl GetValue_2<ElementOfImplCorpusType, bool> for ElementOfImpl<bool, VectorBoolAllocator> {
    #[inline(always)]
    unsafe fn get_value(this: *const Self, value: ElementOfImplCorpusType) -> bool {
        ElementOfImpl::<bool, VectorBoolAllocator>::get_value_bool(this, value)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> GetValue_2<ElementOfImplCorpusType, T> for ElementOfImpl<T> {
    #[inline(always)]
    unsafe fn get_value(this: *const Self, value: ElementOfImplCorpusType) -> T {
        <ElementOfImpl<T>>::get_value(this, value)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> GetValue<vector<T, allocator<T>>> for ElementOfImpl<vector<T, allocator<T>>>
where
    vector<T, allocator<T>>:
        ConstructCopy<*const vector<T, allocator<T>>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn get_value(ret: *mut vector<T, allocator<T>>, this: *const Self, value: ElementOfImplCorpusType) {
        <ElementOfImpl<vector<T, allocator<T>>>>::get_value_element_of_impl_corpus_type(ret, this, value)
    }
}

#[cfg(feature = "unittests")]
impl GetValue_2<ElementOfImplCorpusType, GenericKind> for ElementOfImplGenericKind {
    #[inline(always)]
    unsafe fn get_value(this: *const Self, value: ElementOfImplCorpusType) -> GenericKind {
        ElementOfImplGenericKind::get_value(this, value)
    }
}

#[cfg(feature = "unittests")]
impl GetValue_2<ElementOfImplCorpusType, WasmOpcode> for ElementOfImplWasmOpcode {
    #[inline(always)]
    unsafe fn get_value(this: *const Self, value: ElementOfImplCorpusType) -> WasmOpcode {
        ElementOfImplWasmOpcode::get_value(this, value)
    }
}

pub trait FromValue<T>: Sized {
    unsafe fn from_value(this: *const Self, v: T) -> optional<usize>;
}

#[cfg(feature = "unittests")]
impl<T: Copy> FromValue_2<T, optional<usize>, (), ()> for ElementOfImpl<T> {
    #[inline(always)]
    unsafe fn from_value(this: *const Self, v: *const T) -> optional<usize> {
        <ElementOfImpl<T>>::from_value_2(this, v)
    }
}

#[cfg(feature = "unittests")]
impl FromValue<i8> for ElementOfImpl<i8> {
    #[inline(always)]
    unsafe fn from_value(this: *const Self, v: i8) -> optional<usize> { <ElementOfImpl<i8>>::from_value_i8(this, v) }
}

#[cfg(feature = "unittests")]
impl FromValue<i32> for ElementOfImpl<i32> {
    #[inline(always)]
    unsafe fn from_value(this: *const Self, v: i32) -> optional<usize> { <ElementOfImpl<i32>>::from_value_3(this, v) }
}

#[cfg(feature = "unittests")]
impl FromValue<u32> for ElementOfImpl<u32> {
    #[inline(always)]
    unsafe fn from_value(this: *const Self, v: u32) -> optional<usize> { <ElementOfImpl<u32>>::from_value_3(this, v) }
}

#[cfg(feature = "unittests")]
impl FromValue<DefaultExportKind> for ElementOfImpl<DefaultExportKind> {
    #[inline(always)]
    unsafe fn from_value(this: *const Self, v: DefaultExportKind) -> optional<usize> {
        <ElementOfImpl<DefaultExportKind>>::from_value(this, v)
    }
}

#[cfg(feature = "unittests")]
impl FromValue<DriverActionKind> for ElementOfImpl<DriverActionKind> {
    #[inline(always)]
    unsafe fn from_value(this: *const Self, v: DriverActionKind) -> optional<usize> {
        <ElementOfImpl<DriverActionKind>>::from_value(this, v)
    }
}

#[cfg(feature = "unittests")]
impl FromValue<EdgeKind> for ElementOfImpl<EdgeKind> {
    #[inline(always)]
    unsafe fn from_value(this: *const Self, v: EdgeKind) -> optional<usize> {
        <ElementOfImpl<EdgeKind>>::from_value(this, v)
    }
}

#[cfg(feature = "unittests")]
impl FromValue<OpKind> for ElementOfImpl<OpKind> {
    #[inline(always)]
    unsafe fn from_value(this: *const Self, v: OpKind) -> optional<usize> {
        <ElementOfImpl<OpKind>>::from_value(this, v)
    }
}

#[cfg(feature = "unittests")]
impl FromValue<SyntheticModuleKind> for ElementOfImpl<SyntheticModuleKind> {
    #[inline(always)]
    unsafe fn from_value(this: *const Self, v: SyntheticModuleKind) -> optional<usize> {
        <ElementOfImpl<SyntheticModuleKind>>::from_value(this, v)
    }
}

#[cfg(feature = "unittests")]
impl FromValue<ThenSettleKind> for ElementOfImpl<ThenSettleKind> {
    #[inline(always)]
    unsafe fn from_value(this: *const Self, v: ThenSettleKind) -> optional<usize> {
        <ElementOfImpl<ThenSettleKind>>::from_value(this, v)
    }
}

#[cfg(feature = "unittests")]
impl FromValue<WrapperKind> for ElementOfImpl<WrapperKind> {
    #[inline(always)]
    unsafe fn from_value(this: *const Self, v: WrapperKind) -> optional<usize> {
        <ElementOfImpl<WrapperKind>>::from_value(this, v)
    }
}

#[cfg(feature = "unittests")]
impl FromValue<Nullability> for ElementOfImpl<Nullability> {
    #[inline(always)]
    unsafe fn from_value(this: *const Self, v: Nullability) -> optional<usize> {
        <ElementOfImpl<Nullability>>::from_value(this, v)
    }
}

#[cfg(feature = "unittests")]
impl FromValue<GenericKind> for ElementOfImplGenericKind {
    #[inline(always)]
    unsafe fn from_value(this: *const Self, v: GenericKind) -> optional<usize> {
        ElementOfImplGenericKind::from_value(this, v)
    }
}

#[cfg(feature = "unittests")]
impl FromValue<WasmOpcode> for ElementOfImplWasmOpcode {
    #[inline(always)]
    unsafe fn from_value(this: *const Self, v: WasmOpcode) -> optional<usize> {
        ElementOfImplWasmOpcode::from_value(this, v)
    }
}

pub trait GetPrinter<T>: Sized {
    unsafe fn get_printer(this: *const Self) -> T;
}

#[cfg(feature = "unittests")]
impl<T: Copy> GetPrinter<UnknownPrinter> for ElementOfImpl<T> {
    #[inline(always)]
    unsafe fn get_printer(this: *const Self) -> UnknownPrinter { <ElementOfImpl<T>>::get_printer_2(this) }
}

#[cfg(feature = "unittests")]
impl<T: Copy> GetPrinter<AutodetectAggregatePrinter> for ElementOfImpl<T> {
    #[inline(always)]
    unsafe fn get_printer(this: *const Self) -> AutodetectAggregatePrinter { <ElementOfImpl<T>>::get_printer_3(this) }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> ParseCorpus_2<optional<usize>> for ElementOfImpl<T, U> {
    #[inline(always)]
    unsafe fn parse_corpus(this: *const Self, obj: *const IRObject) -> optional<usize> {
        ElementOfImpl::<T, U>::parse_corpus(this, obj)
    }
}

#[cfg(feature = "unittests")]
impl ParseCorpus_2<optional<usize>> for ElementOfImplGenericKind {
    #[inline(always)]
    unsafe fn parse_corpus(this: *const Self, obj: *const IRObject) -> optional<usize> {
        ElementOfImplGenericKind::parse_corpus(this, obj)
    }
}

#[cfg(feature = "unittests")]
pub trait SerializeCorpus: Sized {
    unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: ElementOfImplCorpusType);
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> SerializeCorpus for ElementOfImpl<T, U> {
    #[inline(always)]
    unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: ElementOfImplCorpusType) {
        ElementOfImpl::<T, U>::serialize_corpus(ret, this, v)
    }
}

#[cfg(feature = "unittests")]
impl SerializeCorpus for ElementOfImplGenericKind {
    #[inline(always)]
    unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: ElementOfImplCorpusType) {
        ElementOfImplGenericKind::serialize_corpus(ret, this, v)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> ValidateCorpusValue<ElementOfImplCorpusType> for ElementOfImpl<T, U>
where
    U: Size,
{
    #[inline(always)]
    unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: ElementOfImplCorpusType) {
        ElementOfImpl::<T, U>::validate_corpus_value(ret, this, corpus_value)
    }
}

#[cfg(feature = "unittests")]
impl ValidateCorpusValue<ElementOfImplCorpusType> for ElementOfImplGenericKind {
    #[inline(always)]
    unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: ElementOfImplCorpusType) {
        ElementOfImplGenericKind::validate_corpus_value(ret, this, corpus_value)
    }
}

#[cfg(feature = "unittests")]
impl ValidateCorpusValue<ElementOfImplCorpusType> for ElementOfImplWasmOpcode {
    #[inline(always)]
    unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: ElementOfImplCorpusType) {
        ElementOfImplWasmOpcode::validate_corpus_value(ret, this, corpus_value)
    }
}
