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
// From third_party/fuzztest/src/fuzztest/internal/domains/domain.h

use crate::include::v8_maybe::Destroy;
use crate::lib::absl::functional::function_ref::FunctionRef;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::strings::str_format::FormatRawSink;
use crate::lib::array::array;
use crate::lib::json::value::Value;
use crate::lib::memory::{
    ConstructWithDomain, UniquePtrValueTypedDomainConcept, allocator, default_delete, make_unique, make_unique_move,
    unique_ptr,
};
use crate::lib::optional::OptionalCopyableAny;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{
    TupleAggregateOfImpl, TupleArray, TupleI32I32U8, TupleI32I32U8Allocator, TupleSimd128ArraySimd128,
    TupleStringBasicStringFlagsU16, TupleStringBasicStringFlagsU8, TupleWasmOpcodeBoolSimd128,
    TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeWasmOpcodeSimd128, tuple,
    tuple_1_3, tuple_1_5, tuple_4,
};
use crate::lib::vector::vector;
use crate::src::base::flags::Flags;
use crate::src::common::simd128::Simd128;
use crate::src::heap::memory_pool::ConstructMove;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::unittests::copies::lib::tuple::{
    TupleI32Set, TupleI32VectorI32, TupleModule, TupleModuleGraphSpec, TupleStringBasicStringI8,
    TupleStringBasicStringString, TupleU32ArbitraryImpl, TupleWasmOpcode,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplWasmOpcodeElementOfImplSimd128, AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
};
use crate::test_::unittests::wasm::float32_cross_compiler_determinism_fuzztest::{
    ArbitraryFloat32Closure, ArbitraryFloat32Closure_2,
};
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{
    ArbitrarySimdClosure, ArbitrarySimdClosure_2, FuzzBinopOp, FuzzExtMulPairwiseTree,
};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::Module;
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::abseil_cpp::absl::status::statusor::StatusOr;
use crate::third_party::fuzztest::src::fuzztest::internal::any::{CopyableAny, MoveOnlyAny};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImpl3, AggregateOfImpl4, AggregateOfImplFloat32, AggregateOfImplI32, AggregateOfImplI32ArbitraryImpl,
    AggregateOfImplI32Set, AggregateOfImplI32Vector, AggregateOfImplModule, AggregateOfImplModuleGraphSpec,
    AggregateOfImplRecursionGroup, AggregateOfImplStringStringSequenceContainerOfImpl, AggregateOfImplWasmOpcode,
    FromValue, InitWithTraversalCtxValue, Mutate, RequireCustomCorpusType, UpdateMemoryDictionary, ValidateCorpusValue,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{ArbitraryImpl, ArbitraryImplBool};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    CountNumberOfFields, GetValue, Init, MutateSelectedField, ParseCorpus_2, SerializeCorpus,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::DomainBase;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::{
    DomainModel, GetPrinter, PrintFormattedAggregateValue, TypedDomainConcept, UntypedDomainConcept,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImplI32InRangeImpl, ReversibleMapImpl, ReversibleMapImplArbitraryFloat32Closure,
    ReversibleMapImplArbitrarySimdClosure,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::traversal_context::InitTraversalContext;
use crate::third_party::fuzztest::src::fuzztest::internal::printer::{PrintCorpusValue, PrintMode};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::TablesOfRecentCompares;

// IWYU pragma: private, include "fuzztest/fuzztest.h"
// IWYU pragma: friend fuzztest/.*

/// Generic printer used by `Domain<T>` and `UntypedDomain` that delegates
/// printing to the actual printers through `UntypedDomainConcept`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericPrinter {
    pub domain: *const UntypedDomainConcept,
}

impl GenericPrinter {
    #[inline]
    pub unsafe fn print_corpus_value(this: *const Self, val: *const CopyableAny, out: FormatRawSink, mode: PrintMode) {
        UntypedDomainConcept::untyped_print_corpus_value((*this).domain, val, out, mode);
    }

    #[inline]
    pub unsafe fn print_formatted_aggregate_value(
        this: *const Self,
        val: *const CopyableAny,
        out: FormatRawSink,
        mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) {
        UntypedDomainConcept::untyped_print_formatted_aggregate_value(
            (*this).domain,
            val,
            out,
            mode,
            prefix,
            suffix,
            element_formatter,
        );
    }
}

rt::forward!(GenericPrinter as PrintCorpusValue<CopyableAny, (), (), (), (), 0>: print_corpus_value(this: *const Self, val: *const CopyableAny, out: FormatRawSink, mode: PrintMode) = Self::print_corpus_value);
rt::forward!(GenericPrinter as PrintFormattedAggregateValue<CopyableAny, (), 0, 0>: print_formatted_aggregate_value(this: *const Self, val: *const CopyableAny, out: FormatRawSink, mode: PrintMode, prefix: string_view, suffix: string_view, element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>) = Self::print_formatted_aggregate_value);

/// `Domain<T>` is the type-erased domain interface.
///
/// It can be constructed from any object derived from `DomainBase` that
/// implements the domain methods for the value type `T`. A Domain object is not
/// thread-safe. It's the domain object owner's responsibility to make sure the
/// domain object is not accessed concurrently by multiple threads.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Domain<T> {
    /// The wrapped inner domain.
    pub inner: unique_ptr<TypedDomainConcept<T>, default_delete<TypedDomainConcept<T>>>,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> Domain<T> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<TypedDomainConcept<T>, default_delete<TypedDomainConcept<T>>>::destroy::<
            unique_ptr<TypedDomainConcept<T>, default_delete<TypedDomainConcept<T>>>,
            unsafe fn(*mut T, *mut TypedDomainConcept<T>, BitGenRef),
            unsafe fn(*mut T, *const TypedDomainConcept<T>, *const CopyableAny),
        >(&raw mut (*this).inner);
    }

    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
        unique_ptr::<TypedDomainConcept<T>, default_delete<TypedDomainConcept<T>>>::destroy::<
            unique_ptr<TypedDomainConcept<T>, default_delete<TypedDomainConcept<T>>>,
            unsafe fn(*mut TypedDomainConcept<T>, BitGenRef) -> T,
            unsafe fn(*const TypedDomainConcept<T>, *const CopyableAny) -> T,
        >(&raw mut (*this).inner);
    }

    #[inline]
    pub unsafe fn new<Inner: Copy, CorpusType: Copy>(
        inner: *mut DomainBase<
            Inner,
            T,
            CorpusType,
            vector<CorpusType, allocator<CorpusType>>,
            vector<T, allocator<T>>,
        >,
    ) -> Self
    where
        unique_ptr<DomainModel<Inner, T>, default_delete<DomainModel<Inner, T>>>: rt::Destroy,
        DomainModel<Inner, T>: ConstructWithDomain<Inner>,
    {
        Self {
            inner: {
                unique_ptr::<TypedDomainConcept<T>, default_delete<TypedDomainConcept<T>>>::from_unique_ptr::<
                    unique_ptr<DomainModel<Inner, T>, default_delete<DomainModel<Inner, T>>>,
                    DomainModel<Inner, T>,
                >(&mut rt::scoped(make_unique_move::<Inner, T>(inner as *mut Inner)).0)
            },
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn construct_copy_2(this: *mut Self, other: *const Self)
    where
        unique_ptr<TypedDomainConcept<T>, default_delete<TypedDomainConcept<T>>>: rt::Destroy,
    {
        (*this).inner = unique_ptr::<TypedDomainConcept<T>, default_delete<TypedDomainConcept<T>>>::new();
        Self::assign::<
            unsafe fn(*mut T, *mut TypedDomainConcept<T>, BitGenRef),
            unsafe fn(*mut T, *const TypedDomainConcept<T>, *const CopyableAny),
        >(this, other);
    }

    #[inline]
    pub unsafe fn construct_copy<U: Copy, V: Copy, W: Copy>(this: *mut Self, other: *const Self)
    where
        unique_ptr<TypedDomainConcept<T>, default_delete<TypedDomainConcept<T>>>: rt::Destroy,
        DomainModel<W, T>: TypedClone<T>,
    {
        (*this).inner = unique_ptr::<TypedDomainConcept<T>, default_delete<TypedDomainConcept<T>>>::new();
        Self::assign_2::<U, V, W>(this, other);
    }

    #[inline]
    pub unsafe fn construct_copy_3(this: *mut Self, other: *const Self)
    where
        unique_ptr<TypedDomainConcept<T>, default_delete<TypedDomainConcept<T>>>: rt::Destroy,
    {
        (*this).inner = unique_ptr::<TypedDomainConcept<T>, default_delete<TypedDomainConcept<T>>>::new();
        Self::assign::<
            unsafe fn(*mut TypedDomainConcept<T>, BitGenRef) -> T,
            unsafe fn(*const TypedDomainConcept<T>, *const CopyableAny) -> T,
        >(this, other);
    }

    #[inline]
    pub unsafe fn assign<U: Copy, V: Copy>(this: *mut Self, other: *const Self) -> *mut Self
    where
        unique_ptr<TypedDomainConcept<T>, default_delete<TypedDomainConcept<T>>>: rt::Destroy,
    {
        unique_ptr::<TypedDomainConcept<T>, default_delete<TypedDomainConcept<T>>>::assign_move::<
            unique_ptr<TypedDomainConcept<T>, default_delete<TypedDomainConcept<T>>>,
            U,
            V,
        >(
            &raw mut (*this).inner,
            &mut rt::scoped(TypedDomainConcept::<T>::typed_clone::<
                unique_ptr<TypedDomainConcept<T>, default_delete<TypedDomainConcept<T>>>,
                U,
                V,
            >((*other).inner.arrow()))
            .0,
        );
        this
    }

    #[inline]
    pub unsafe fn assign_2<U: Copy, V: Copy, W: Copy>(this: *mut Self, other: *const Self) -> *mut Self
    where
        unique_ptr<TypedDomainConcept<T>, default_delete<TypedDomainConcept<T>>>: rt::Destroy,
        DomainModel<W, T>: TypedClone<T>,
    {
        unique_ptr::<TypedDomainConcept<T>, default_delete<TypedDomainConcept<T>>>::assign_move::<
            unique_ptr<TypedDomainConcept<T>, default_delete<TypedDomainConcept<T>>>,
            U,
            V,
        >(
            &raw mut (*this).inner,
            &mut rt::scoped(<DomainModel<W, T> as TypedClone<T>>::typed_clone(
                (*other).inner.arrow() as *const DomainModel<W, T>
            ))
            .0,
        );
        this
    }

    // The methods below are used by the FuzzTest framework and custom domain
    // implementations.

    /// `Init()` generates a random value of `corpus_type`.
    ///
    /// Used to create initial values for fuzzing.The generated value can often be
    /// a "special value" (e.g., 0, MAX_INT, NaN, infinity, empty vector, etc.).
    /// For basic, fixed-size data types (e.g., `optional<int>`), `Init()` might
    /// give any value. For variable-size data types (e.g., containers, linked
    /// lists, trees, etc.), `Init()` typically returns a smaller-sized value.
    /// Larger-sized values however can be created through calls to `Mutate()`.
    ///
    /// ENSURES: That `Init()` is non-deterministic, i.e., it doesn't always return
    /// the same value. This is because `Mutate()` often relies on `Init()` giving
    /// different values (e.g., when growing a `std::set<T>` and adding new `T`
    /// values).
    #[inline]
    pub unsafe fn init(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) {
        UntypedDomainConcept::untyped_init(ret, (*this).inner.arrow() as *mut UntypedDomainConcept, prng);
    }

    #[inline]
    pub unsafe fn init_2<U: Copy>(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef)
    where
        DomainModel<U, T>: UntypedInit,
    {
        <DomainModel<U, T> as UntypedInit>::untyped_init(ret, (*this).inner.arrow() as *mut DomainModel<U, T>, prng);
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<CopyableAny>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<Self>,
    ) {
        {
            rt::temp!(t, InitTraversalContext<UntypedDomainConcept>);
            UntypedDomainConcept::untyped_init_with_traversal_ctx(
                ret,
                (*this).inner.arrow() as *mut UntypedDomainConcept,
                prng,
                {
                    InitTraversalContext::<UntypedDomainConcept>::passthrough::<Domain<T>>(t.p(), ctx);
                    t.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx_2<U: Copy>(
        ret: *mut StatusOr<CopyableAny>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<Self>,
    ) where
        DomainModel<U, T>: UntypedInitWithTraversalCtx,
    {
        {
            rt::temp!(t, InitTraversalContext<UntypedDomainConcept>);
            <DomainModel<U, T> as UntypedInitWithTraversalCtx>::untyped_init_with_traversal_ctx(
                ret,
                (*this).inner.arrow() as *mut DomainModel<U, T>,
                prng,
                {
                    InitTraversalContext::<UntypedDomainConcept>::passthrough::<Domain<T>>(t.p(), ctx);
                    t.live()
                },
            );
        }
    }

    /// Mutate() makes a relatively small modification on `val` of `corpus_type`.
    ///
    /// Used during coverage-guided fuzzing. When `only_shrink` is true,
    /// the mutated value is always "simpler" (e.g., smaller). This is used for
    /// input minimization ("shrinking").
    ///
    /// ENSURES: That the mutated value is not the same as the original.
    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        UntypedDomainConcept::untyped_mutate(
            (*this).inner.arrow() as *mut UntypedDomainConcept,
            val,
            prng,
            metadata,
            only_shrink,
        );
    }

    #[inline]
    pub unsafe fn mutate_2<U: Copy>(
        this: *mut Self,
        val: *mut CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) where
        DomainModel<U, T>: UntypedMutate,
    {
        <DomainModel<U, T> as UntypedMutate>::untyped_mutate(
            (*this).inner.arrow() as *mut DomainModel<U, T>,
            val,
            prng,
            metadata,
            only_shrink,
        );
    }

    // The methods below are responsible for transforming between the above
    // described three types that domains deal with. Here's a quick overview:
    //
    //        +------ GetValue() <----+     +---- ParseCorpus() <---+
    //        |                       |     |                       |
    //        v                       |     v                       |
    //
    //   value_type                 corpus_type                  IRObject
    //
    //        |                       ^     |                       ^
    //        |                       |     |                       |
    //        +----> FromValue() -----+     +-> SerializeCorpus() --+

    /// Turns `corpus_value` into the user value.
    ///
    /// Used before passing the user value to the property function.
    #[inline]
    pub unsafe fn get_value_copyable_any(ret: *mut T, this: *const Self, corpus_value: *const CopyableAny) {
        TypedDomainConcept::<T>::typed_get_value_2(ret, (*this).inner.arrow(), corpus_value);
    }

    #[inline]
    pub unsafe fn get_value_copyable_any_2(this: *const Self, corpus_value: *const CopyableAny) -> T {
        TypedDomainConcept::<T>::typed_get_value::<
            unique_ptr<TypedDomainConcept<T>, default_delete<TypedDomainConcept<T>>>,
        >((*this).inner.arrow(), corpus_value)
    }

    #[inline]
    pub unsafe fn get_value<U: Copy>(this: *const Self, corpus_value: *const CopyableAny) -> T
    where
        DomainModel<U, T>: TypedGetValue<T>,
    {
        <DomainModel<U, T> as TypedGetValue<T>>::typed_get_value(
            (*this).inner.arrow() as *const DomainModel<U, T>,
            corpus_value,
        )
    }

    /// Turns `user_value` back to a corpus value **without validation**.
    ///
    /// This is necessary to support `WithSeeds()` for a domain: `WithSeeds()`
    /// takes user values. In order to mutate the provided seeds, they need to be
    /// turned into corpus values first. Some domains might not support this
    /// method.
    ///
    /// Note that validation must be done with `ValidateCorpusValue()` after
    /// calling this function.
    #[inline]
    pub unsafe fn from_value_2<U: Copy, V: Copy>(
        ret: *mut OptionalCopyableAny,
        this: *const Self,
        user_value: *const T,
    ) {
        TypedDomainConcept::<T>::typed_from_value::<U, V>(ret, (*this).inner.arrow(), user_value);
    }

    #[inline]
    pub unsafe fn from_value<U: Copy>(ret: *mut OptionalCopyableAny, this: *const Self, user_value: *const T)
    where
        DomainModel<U, T>: TypedFromValue<T>,
    {
        <DomainModel<U, T> as TypedFromValue<T>>::typed_from_value(
            ret,
            (*this).inner.arrow() as *const DomainModel<U, T>,
            user_value,
        );
    }

    /// Turns an `IRObject` value `obj` into corpus value **without validation**.
    ///
    /// Validation must be done with `ValidateCorpusValue()` after parsing.
    ///
    /// TODO(lszekeres): Return StatusOr<corpus_type>.
    #[inline]
    pub unsafe fn parse_corpus_2(ret: *mut OptionalCopyableAny, this: *const Self, obj: *const IRObject) {
        UntypedDomainConcept::untyped_parse_corpus(ret, (*this).inner.arrow() as *const UntypedDomainConcept, obj);
    }

    #[inline]
    pub unsafe fn parse_corpus<U: Copy>(ret: *mut OptionalCopyableAny, this: *const Self, obj: *const IRObject)
    where
        DomainModel<U, T>: UntypedParseCorpus,
    {
        <DomainModel<U, T> as UntypedParseCorpus>::untyped_parse_corpus(
            ret,
            (*this).inner.arrow() as *const DomainModel<U, T>,
            obj,
        );
    }

    /// Turns `corpus_value` to an `IRObject`.
    #[inline]
    pub unsafe fn serialize_corpus_2(ret: *mut IRObject, this: *const Self, corpus_value: *const CopyableAny) {
        UntypedDomainConcept::untyped_serialize_corpus(
            ret,
            (*this).inner.arrow() as *const UntypedDomainConcept,
            corpus_value,
        );
    }

    #[inline]
    pub unsafe fn serialize_corpus<U: Copy>(ret: *mut IRObject, this: *const Self, corpus_value: *const CopyableAny)
    where
        DomainModel<U, T>: UntypedSerializeCorpus,
    {
        <DomainModel<U, T> as UntypedSerializeCorpus>::untyped_serialize_corpus(
            ret,
            (*this).inner.arrow() as *const DomainModel<U, T>,
            corpus_value,
        );
    }

    /// Checks the validity of `corpus_value`, e.g., if it matches the domain's
    /// constraints.
    ///
    /// After creating a corpus value, either via `ParseCorpus()` or via
    /// `FromValue()`, this method should be used to determine if the corpus value
    /// is valid.
    #[inline]
    pub unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) {
        UntypedDomainConcept::untyped_validate_corpus_value(
            ret,
            (*this).inner.arrow() as *const UntypedDomainConcept,
            corpus_value,
        );
    }

    #[inline]
    pub unsafe fn validate_corpus_value_2<U: Copy>(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const CopyableAny,
    ) where
        DomainModel<U, T>: UntypedValidateCorpusValue,
    {
        <DomainModel<U, T> as UntypedValidateCorpusValue>::untyped_validate_corpus_value(
            ret,
            (*this).inner.arrow() as *const DomainModel<U, T>,
            corpus_value,
        );
    }

    /// Returns the printer to be used to print values.
    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> GenericPrinter {
        GenericPrinter { domain: (*this).inner.deref() as *const UntypedDomainConcept }
    }

    /// Try to update the dynamic memory dictionary.
    /// If it propagates to a domain that's compatible with dynamic
    /// dictionary, it will try to match and save dictionary entries from
    /// dynamic data collected by SanCov.
    ///
    /// TODO(b/303324603): Using an extension mechanism, expose this method in
    /// the interface only for user value types `T` for which it makes sense.
    #[inline]
    pub unsafe fn update_memory_dictionary(
        this: *mut Self,
        corpus_value: *const CopyableAny,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        UntypedDomainConcept::untyped_update_memory_dictionary(
            (*this).inner.arrow() as *mut UntypedDomainConcept,
            corpus_value,
            cmp_tables,
        );
    }

    #[inline]
    pub unsafe fn update_memory_dictionary_2<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        corpus_value: *const CopyableAny,
        cmp_tables: *const TablesOfRecentCompares,
    ) where
        DomainModel<ReversibleMapImpl<U, V, W, T, X, Y>, T>: UntypedUpdateMemoryDictionary,
    {
        <DomainModel<ReversibleMapImpl<U, V, W, T, X, Y>, T> as UntypedUpdateMemoryDictionary>::untyped_update_memory_dictionary((*this).inner.arrow() as *mut DomainModel<ReversibleMapImpl<U, V, W, T, X, Y>, T>, corpus_value, cmp_tables);
    }

    /// Return the field counts of `corpus_value` if `corpus_value` is
    /// a `ProtobufDomainImpl::corpus_type`. Otherwise propagate it
    /// to inner domains and returns the sum of inner results. The corpus value is
    /// taken as mutable reference to allow memoization.
    ///
    /// TODO(b/303324603): Using an extension mechanism, expose this method in
    /// the interface only for user value types `T` for which it makes sense.
    #[inline]
    pub unsafe fn count_number_of_fields<U: Copy>(this: *mut Self, corpus_value: *mut CopyableAny) -> usize
    where
        DomainModel<U, T>: UntypedCountNumberOfFields,
    {
        <DomainModel<U, T> as UntypedCountNumberOfFields>::untyped_count_number_of_fields(
            (*this).inner.arrow() as *mut DomainModel<U, T>,
            corpus_value,
        )
    }

    /// Mutate the selected protobuf field using `selected_field_index`.
    /// Return value is the same as CountNumberOfFields.
    ///
    /// TODO(b/303324603): Using an extension mechanism, expose this method in
    /// the interface only for user value types `T` for which it makes sense.
    #[inline]
    pub unsafe fn mutate_selected_field<U: Copy>(
        this: *mut Self,
        corpus_value: *mut CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize
    where
        DomainModel<U, T>: UntypedMutateSelectedField,
    {
        <DomainModel<U, T> as UntypedMutateSelectedField>::untyped_mutate_selected_field(
            (*this).inner.arrow() as *mut DomainModel<U, T>,
            corpus_value,
            prng,
            metadata,
            only_shrink,
            selected_field_index,
        )
    }
}

impl<T: Copy> Destroy<(), (), (), 0, 0, 0> for Domain<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Domain::<T>::destroy(this) }
}

impl Domain<Value> {
    #[inline]
    pub unsafe fn new_2<Inner: Copy, CorpusType: Copy>(inner: *mut DomainBase<Inner, Value, CorpusType>) -> Self
    where
        unique_ptr<DomainModel<Inner, Value>, default_delete<DomainModel<Inner, Value>>>: rt::Destroy,
        DomainModel<Inner, Value>: New<Inner>,
    {
        Self {
            inner: {
                UniquePtrValueTypedDomainConcept::from_unique_ptr::<
                    unique_ptr<DomainModel<Inner, Value>, default_delete<DomainModel<Inner, Value>>>,
                    DomainModel<Inner, Value>,
                >(
                    &mut rt::scoped(make_unique::<
                        DomainModel<Inner, Value>,
                        unique_ptr<DomainModel<Inner, Value>, default_delete<DomainModel<Inner, Value>>>,
                    >(<DomainModel<Inner, Value> as New<Inner>>::new(
                        inner as *mut Inner,
                    )))
                    .0,
                )
            },
            _of: std::marker::PhantomData,
        }
    }
}

impl Domain<Module> {
    #[inline]
    pub unsafe fn get_value_module(ret: *mut Module, this: *const Self, corpus_value: *const CopyableAny) {
        DomainModel::<AggregateOfImplRecursionGroup, Module>::typed_get_value(
            ret,
            (*this).inner.arrow() as *const DomainModel<AggregateOfImplRecursionGroup, Module>,
            corpus_value,
        );
    }
}

impl Domain<Value> {
    #[inline]
    pub unsafe fn count_number_of_fields_value(this: *mut Self, corpus_value: *mut CopyableAny) -> usize {
        UntypedDomainConcept::untyped_count_number_of_fields(
            (*this).inner.arrow() as *mut UntypedDomainConcept,
            corpus_value,
        )
    }

    #[inline]
    pub unsafe fn mutate_selected_field_value(
        this: *mut Self,
        corpus_value: *mut CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize {
        UntypedDomainConcept::untyped_mutate_selected_field(
            (*this).inner.arrow() as *mut UntypedDomainConcept,
            corpus_value,
            prng,
            metadata,
            only_shrink,
            selected_field_index,
        )
    }
}

impl rt::Destroy for Domain<Value> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<Value>) { Domain::<Value>::destroy(this) }
}

impl rt::Destroy for Domain<TupleI32I32U8Allocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<TupleI32I32U8Allocator>) { Domain::<TupleI32I32U8Allocator>::destroy(this) }
}

impl rt::Destroy for Domain<TupleI32I32U8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<TupleI32I32U8>) { Domain::<TupleI32I32U8>::destroy(this) }
}

impl rt::Destroy for Domain<tuple_1_3> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<tuple_1_3>) { Domain::<tuple_1_3>::destroy_2(this) }
}

impl rt::Destroy for Domain<TupleSimd128ArraySimd128> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<TupleSimd128ArraySimd128>) {
        Domain::<TupleSimd128ArraySimd128>::destroy_2(this)
    }
}

impl rt::Destroy for Domain<TupleI32Set> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<TupleI32Set>) { Domain::<TupleI32Set>::destroy(this) }
}

impl rt::Destroy for Domain<TupleStringBasicStringString> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<TupleStringBasicStringString>) {
        Domain::<TupleStringBasicStringString>::destroy(this)
    }
}

impl rt::Destroy for Domain<TupleStringBasicStringFlagsU8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<TupleStringBasicStringFlagsU8>) {
        Domain::<TupleStringBasicStringFlagsU8>::destroy(this)
    }
}

impl rt::Destroy for Domain<TupleStringBasicStringFlagsU16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<TupleStringBasicStringFlagsU16>) {
        Domain::<TupleStringBasicStringFlagsU16>::destroy(this)
    }
}

impl rt::Destroy for Domain<TupleStringBasicStringI8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<TupleStringBasicStringI8>) { Domain::<TupleStringBasicStringI8>::destroy(this) }
}

impl rt::Destroy for Domain<TupleI32VectorI32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<TupleI32VectorI32>) { Domain::<TupleI32VectorI32>::destroy(this) }
}

impl rt::Destroy for Domain<TupleModule> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<TupleModule>) { Domain::<TupleModule>::destroy(this) }
}

impl rt::Destroy for Domain<TupleModuleGraphSpec> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<TupleModuleGraphSpec>) { Domain::<TupleModuleGraphSpec>::destroy(this) }
}

impl rt::Destroy for Domain<TupleWasmOpcodeBoolSimd128> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<TupleWasmOpcodeBoolSimd128>) {
        Domain::<TupleWasmOpcodeBoolSimd128>::destroy_2(this)
    }
}

impl rt::Destroy for Domain<tuple<WasmOpcode, Float32, Float32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<tuple<WasmOpcode, Float32, Float32>>) {
        Domain::<tuple<WasmOpcode, Float32, Float32>>::destroy_2(this)
    }
}

impl rt::Destroy for Domain<TupleWasmOpcode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<TupleWasmOpcode>) { Domain::<TupleWasmOpcode>::destroy_2(this) }
}

impl rt::Destroy for Domain<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>) {
        Domain::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::destroy(this)
    }
}

impl rt::Destroy for Domain<TupleWasmOpcodeSimd128Simd128> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<TupleWasmOpcodeSimd128Simd128>) {
        Domain::<TupleWasmOpcodeSimd128Simd128>::destroy_2(this)
    }
}

impl rt::Destroy for Domain<TupleWasmOpcodeWasmOpcodeSimd128> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<TupleWasmOpcodeWasmOpcodeSimd128>) {
        Domain::<TupleWasmOpcodeWasmOpcodeSimd128>::destroy_2(this)
    }
}

impl rt::Destroy for Domain<vector<u8, allocator<u8>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<vector<u8, allocator<u8>>>) {
        Domain::<vector<u8, allocator<u8>>>::destroy(this)
    }
}

impl rt::Destroy for Domain<vector<u16, allocator<u16>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<vector<u16, allocator<u16>>>) {
        Domain::<vector<u16, allocator<u16>>>::destroy(this)
    }
}

impl rt::Destroy for Domain<vector<FuzzBinopOp, allocator<FuzzBinopOp>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>) {
        Domain::<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>::destroy(this)
    }
}

impl rt::Destroy for Domain<Flags<i32, i32, i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<Flags<i32, i32, i32>>) { Domain::<Flags<i32, i32, i32>>::destroy_2(this) }
}

impl rt::Destroy for Domain<Float32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<Float32>) { Domain::<Float32>::destroy_2(this) }
}

impl rt::Destroy for Domain<Simd128> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<Simd128>) { Domain::<Simd128>::destroy_2(this) }
}

impl rt::Destroy for Domain<FuzzBinopOp> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<FuzzBinopOp>) { Domain::<FuzzBinopOp>::destroy_2(this) }
}

impl rt::Destroy for Domain<FuzzExtMulPairwiseTree> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<FuzzExtMulPairwiseTree>) { Domain::<FuzzExtMulPairwiseTree>::destroy_2(this) }
}

impl rt::Destroy for Domain<Module> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<Module>) { Domain::<Module>::destroy(this) }
}

pub trait New<D>: Sized {
    unsafe fn new(domain: *mut D) -> Self;
}

rt::forward!(Domain<Value> as ConstructMove<*const Domain<Value>, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy_2);
rt::forward!(Domain<TupleStringBasicStringI8> as ConstructMove<*const Domain<TupleStringBasicStringI8>, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy_2);

impl<T: Copy> ConstructMove<*const Domain<vector<T, allocator<T>>>, 0, (), (), (), (), (), (), (), (), (), ()>
    for Domain<vector<T, allocator<T>>>
where
    unique_ptr<
        TypedDomainConcept<vector<T, allocator<T>>>,
        default_delete<TypedDomainConcept<vector<T, allocator<T>>>>,
    >: rt::Destroy,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *const Self) {
        Domain::<vector<T, allocator<T>>>::construct_copy_2(this, other)
    }
}

impl<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
    T2_3: Copy,
    T2_4: Copy,
    T2_5: Copy,
    T2_6: Copy,
    T2_7: Copy,
> ConstructMove<*const Domain<tuple_4<T, U, V, W>>, 0, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6, T2_7>
    for Domain<tuple_4<T, U, V, W>>
where
    unique_ptr<TypedDomainConcept<tuple_4<T, U, V, W>>, default_delete<TypedDomainConcept<tuple_4<T, U, V, W>>>>:
        rt::Destroy,
    DomainModel<
        AggregateOfImpl4<
            tuple_4<T, U, V, W>,
            { RequireCustomCorpusType::No as i32 },
            Z,
            T2,
            T2_2,
            T2_3,
            tuple_4<T2_4, T2_5, T2_6, T2_7>,
        >,
        tuple_4<T, U, V, W>,
    >: TypedClone<tuple_4<T, U, V, W>>,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *const Self) {
        Domain::<tuple_4<T, U, V, W>>::construct_copy::<
            X,
            Y,
            AggregateOfImpl4<
                tuple_4<T, U, V, W>,
                { RequireCustomCorpusType::No as i32 },
                Z,
                T2,
                T2_2,
                T2_3,
                tuple_4<T2_4, T2_5, T2_6, T2_7>,
            >,
        >(this, other)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy, T2_3: Copy, T2_4: Copy>
    ConstructMove<*const Domain<tuple<T, U, V>>, 0, W, X, Y, Z, T2, T2_2, T2_3, T2_4, (), ()> for Domain<tuple<T, U, V>>
where
    unique_ptr<TypedDomainConcept<tuple<T, U, V>>, default_delete<TypedDomainConcept<tuple<T, U, V>>>>: rt::Destroy,
    DomainModel<
        AggregateOfImpl3<tuple<T, U, V>, { RequireCustomCorpusType::No as i32 }, Y, Z, T2, T2_2, T2_3, T2_4>,
        tuple<T, U, V>,
    >: TypedClone<tuple<T, U, V>>,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *const Self) {
        Domain::<tuple<T, U, V>>::construct_copy::<
            W,
            X,
            AggregateOfImpl3<tuple<T, U, V>, { RequireCustomCorpusType::No as i32 }, Y, Z, T2, T2_2, T2_3, T2_4>,
        >(this, other)
    }
}

rt::forward!(Domain<tuple_1_3> as ConstructMove<*const Domain<tuple_1_3>, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy::<unsafe fn(*mut TypedDomainConcept<tuple_1_3>, BitGenRef) -> tuple_1_3, unsafe fn(*const TypedDomainConcept<tuple_1_3>, *const CopyableAny) -> tuple_1_3, AggregateOfImplI32>);
rt::forward!(Domain<TupleI32Set> as ConstructMove<*const Domain<TupleI32Set>, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy::<unsafe fn(*mut TupleI32Set, *mut TypedDomainConcept<TupleI32Set>, BitGenRef), unsafe fn(*mut TupleI32Set, *const TypedDomainConcept<TupleI32Set>, *const CopyableAny), AggregateOfImplI32Set>);
rt::forward!(Domain<TupleStringBasicStringString> as ConstructMove<*const Domain<TupleStringBasicStringString>, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy::<unsafe fn(*mut TupleStringBasicStringString, *mut TypedDomainConcept<TupleStringBasicStringString>, BitGenRef), unsafe fn(*mut TupleStringBasicStringString, *const TypedDomainConcept<TupleStringBasicStringString>, *const CopyableAny), AggregateOfImplStringStringSequenceContainerOfImpl>);
rt::forward!(Domain<TupleI32VectorI32> as ConstructMove<*const Domain<TupleI32VectorI32>, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy::<unsafe fn(*mut TupleI32VectorI32, *mut TypedDomainConcept<TupleI32VectorI32>, BitGenRef), unsafe fn(*mut TupleI32VectorI32, *const TypedDomainConcept<TupleI32VectorI32>, *const CopyableAny), AggregateOfImplI32Vector>);
rt::forward!(Domain<TupleModule> as ConstructMove<*const Domain<TupleModule>, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy::<unsafe fn(*mut TupleModule, *mut TypedDomainConcept<TupleModule>, BitGenRef), unsafe fn(*mut TupleModule, *const TypedDomainConcept<TupleModule>, *const CopyableAny), AggregateOfImplModule>);
rt::forward!(Domain<TupleModuleGraphSpec> as ConstructMove<*const Domain<TupleModuleGraphSpec>, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy::<unsafe fn(*mut TupleModuleGraphSpec, *mut TypedDomainConcept<TupleModuleGraphSpec>, BitGenRef), unsafe fn(*mut TupleModuleGraphSpec, *const TypedDomainConcept<TupleModuleGraphSpec>, *const CopyableAny), AggregateOfImplModuleGraphSpec>);
rt::forward!(Domain<TupleWasmOpcode> as ConstructMove<*const Domain<TupleWasmOpcode>, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy::<unsafe fn(*mut TypedDomainConcept<TupleWasmOpcode>, BitGenRef) -> TupleWasmOpcode, unsafe fn(*const TypedDomainConcept<TupleWasmOpcode>, *const CopyableAny) -> TupleWasmOpcode, AggregateOfImplWasmOpcode>);
rt::forward!(Domain<TupleWasmOpcodeSimd128Simd128> as ConstructMove<*const Domain<TupleWasmOpcodeSimd128Simd128>, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy::<unsafe fn(*mut TypedDomainConcept<TupleWasmOpcodeSimd128Simd128>, BitGenRef) -> TupleWasmOpcodeSimd128Simd128, unsafe fn(*const TypedDomainConcept<TupleWasmOpcodeSimd128Simd128>, *const CopyableAny) -> TupleWasmOpcodeSimd128Simd128, AggregateOfImplWasmOpcodeElementOfImplSimd128>);
rt::forward!(Domain<TupleWasmOpcodeWasmOpcodeSimd128> as ConstructMove<*const Domain<TupleWasmOpcodeWasmOpcodeSimd128>, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy::<unsafe fn(*mut TypedDomainConcept<TupleWasmOpcodeWasmOpcodeSimd128>, BitGenRef) -> TupleWasmOpcodeWasmOpcodeSimd128, unsafe fn(*const TypedDomainConcept<TupleWasmOpcodeWasmOpcodeSimd128>, *const CopyableAny) -> TupleWasmOpcodeWasmOpcodeSimd128, AggregateOfImplWasmOpcodeElementOfImplWasmOpcode>);
rt::forward!(Domain<Float32> as ConstructMove<*const Domain<Float32>, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy::<unsafe fn(*mut TypedDomainConcept<Float32>, BitGenRef) -> Float32, unsafe fn(*const TypedDomainConcept<Float32>, *const CopyableAny) -> Float32, ReversibleMapImplArbitraryFloat32Closure>);
rt::forward!(Domain<Simd128> as ConstructMove<*const Domain<Simd128>, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy::<unsafe fn(*mut TypedDomainConcept<Simd128>, BitGenRef) -> Simd128, unsafe fn(*const TypedDomainConcept<Simd128>, *const CopyableAny) -> Simd128, ReversibleMapImplArbitrarySimdClosure>);
rt::forward!(Domain<FuzzBinopOp> as ConstructMove<*const Domain<FuzzBinopOp>, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy::<unsafe fn(*mut TypedDomainConcept<FuzzBinopOp>, BitGenRef) -> FuzzBinopOp, unsafe fn(*const TypedDomainConcept<FuzzBinopOp>, *const CopyableAny) -> FuzzBinopOp, MapImplI32InRangeImpl>);
rt::forward!(Domain<Module> as ConstructMove<*const Domain<Module>, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy::<unsafe fn(*mut Module, *mut TypedDomainConcept<Module>, BitGenRef), unsafe fn(*mut Module, *const TypedDomainConcept<Module>, *const CopyableAny), AggregateOfImplRecursionGroup>);
rt::forward!(Domain<Flags<i32, i32, i32>> as ConstructMove<*const Domain<Flags<i32, i32, i32>>, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy_3);
rt::forward!(Domain<FuzzExtMulPairwiseTree> as ConstructMove<*const Domain<FuzzExtMulPairwiseTree>, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy_3);

pub trait TypedClone<T>: Sized {
    unsafe fn typed_clone(
        this: *const Self,
    ) -> unique_ptr<TypedDomainConcept<T>, default_delete<TypedDomainConcept<T>>>;
}

pub trait UntypedInit: Sized {
    unsafe fn untyped_init(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef);
}

rt::forward!(Domain<Value> as Init<CopyableAny, (), ()>: init(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) = Self::init);

impl<T: Copy> Init<CopyableAny, (), ()> for Domain<vector<T, allocator<T>>> {
    #[inline(always)]
    unsafe fn init(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) {
        Domain::<vector<T, allocator<T>>>::init(ret, this, prng)
    }
}

rt::forward!(Domain<Flags<i32, i32, i32>> as Init<CopyableAny, (), ()>: init(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) = Self::init);
rt::forward!(Domain<FuzzExtMulPairwiseTree> as Init<CopyableAny, (), ()>: init(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) = Self::init);
rt::forward!(Domain<Float32> as Init<CopyableAny, (), ()>: init(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) = Self::init_2::<ReversibleMapImplArbitraryFloat32Closure>);
rt::forward!(Domain<Simd128> as Init<CopyableAny, (), ()>: init(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) = Self::init_2::<ReversibleMapImplArbitrarySimdClosure>);
rt::forward!(Domain<FuzzBinopOp> as Init<CopyableAny, (), ()>: init(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) = Self::init_2::<MapImplI32InRangeImpl>);
rt::forward!(Domain<Module> as Init<CopyableAny, (), ()>: init(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) = Self::init_2::<AggregateOfImplRecursionGroup>);

pub trait UntypedInitWithTraversalCtx: Sized {
    unsafe fn untyped_init_with_traversal_ctx(
        ret: *mut StatusOr<CopyableAny>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<UntypedDomainConcept>,
    );
}

rt::forward!(Domain<Value> as InitWithTraversalCtxValue<CopyableAny, (), ()>: init_with_traversal_ctx(ret: *mut StatusOr<CopyableAny>, this: *mut Self, prng: BitGenRef, ctx: *mut InitTraversalContext<Domain<Value>>) = Self::init_with_traversal_ctx);

impl<T: Copy> InitWithTraversalCtxValue<CopyableAny, (), ()> for Domain<vector<T, allocator<T>>> {
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<CopyableAny>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<Domain<vector<T, allocator<T>>>>,
    ) {
        Domain::<vector<T, allocator<T>>>::init_with_traversal_ctx(ret, this, prng, ctx)
    }
}

rt::forward!(Domain<Flags<i32, i32, i32>> as InitWithTraversalCtxValue<CopyableAny, (), ()>: init_with_traversal_ctx(ret: *mut StatusOr<CopyableAny>, this: *mut Self, prng: BitGenRef, ctx: *mut InitTraversalContext<Domain<Flags<i32, i32, i32>>>) = Self::init_with_traversal_ctx);
rt::forward!(Domain<FuzzExtMulPairwiseTree> as InitWithTraversalCtxValue<CopyableAny, (), ()>: init_with_traversal_ctx(ret: *mut StatusOr<CopyableAny>, this: *mut Self, prng: BitGenRef, ctx: *mut InitTraversalContext<Domain<FuzzExtMulPairwiseTree>>) = Self::init_with_traversal_ctx);
rt::forward!(Domain<Float32> as InitWithTraversalCtxValue<CopyableAny, (), ()>: init_with_traversal_ctx(ret: *mut StatusOr<CopyableAny>, this: *mut Self, prng: BitGenRef, ctx: *mut InitTraversalContext<Domain<Float32>>) = Self::init_with_traversal_ctx_2::<ReversibleMapImplArbitraryFloat32Closure>);
rt::forward!(Domain<Simd128> as InitWithTraversalCtxValue<CopyableAny, (), ()>: init_with_traversal_ctx(ret: *mut StatusOr<CopyableAny>, this: *mut Self, prng: BitGenRef, ctx: *mut InitTraversalContext<Domain<Simd128>>) = Self::init_with_traversal_ctx_2::<ReversibleMapImplArbitrarySimdClosure>);
rt::forward!(Domain<FuzzBinopOp> as InitWithTraversalCtxValue<CopyableAny, (), ()>: init_with_traversal_ctx(ret: *mut StatusOr<CopyableAny>, this: *mut Self, prng: BitGenRef, ctx: *mut InitTraversalContext<Domain<FuzzBinopOp>>) = Self::init_with_traversal_ctx_2::<MapImplI32InRangeImpl>);
rt::forward!(Domain<Module> as InitWithTraversalCtxValue<CopyableAny, (), ()>: init_with_traversal_ctx(ret: *mut StatusOr<CopyableAny>, this: *mut Self, prng: BitGenRef, ctx: *mut InitTraversalContext<Domain<Module>>) = Self::init_with_traversal_ctx_2::<AggregateOfImplRecursionGroup>);

pub trait UntypedMutate: Sized {
    unsafe fn untyped_mutate(
        this: *mut Self,
        val: *mut CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    );
}

impl<T: Copy> Mutate<CopyableAny, (), (), (), (), false> for Domain<T> {
    #[inline(always)]
    unsafe fn mutate(
        this: *mut Self,
        val: *mut CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        Domain::<T>::mutate(this, val, prng, metadata, only_shrink)
    }
}

pub trait TypedGetValue<T>: Sized {
    unsafe fn typed_get_value(this: *const Self, v: *const CopyableAny) -> T;
}

impl<T: Copy, U: Copy> GetValue<CopyableAny, T, U> for Domain<T>
where
    DomainModel<U, T>: TypedGetValue<T>,
{
    #[inline(always)]
    unsafe fn get_value(this: *const Self, corpus_value: *const CopyableAny) -> T {
        Domain::<T>::get_value::<U>(this, corpus_value)
    }
}

rt::forward!(Domain<Module> as aggregate_of_impl::GetValue<Module, CopyableAny, ()>: get_value(ret: *mut Module, this: *const Self, corpus_value: *const CopyableAny) = Domain::<Module>::get_value_module);

pub trait TypedFromValue<T>: Sized {
    unsafe fn typed_from_value(ret: *mut OptionalCopyableAny, this: *const Self, v: *const T);
}

rt::forward!(Domain<Value> as FromValue<CopyableAny, Value, (), (), (), (), ()>: from_value(ret: *mut OptionalCopyableAny, this: *const Self, user_value: *const Value) = Self::from_value_2::<unsafe fn(*mut Value, *mut TypedDomainConcept<Value>, BitGenRef), unsafe fn(*mut Value, *const TypedDomainConcept<Value>, *const CopyableAny)>);

impl<T: Copy> FromValue<CopyableAny, vector<T, allocator<T>>, (), (), (), (), ()> for Domain<vector<T, allocator<T>>> {
    #[inline(always)]
    unsafe fn from_value(ret: *mut OptionalCopyableAny, this: *const Self, user_value: *const vector<T, allocator<T>>) {
        Domain::<vector<T, allocator<T>>>::from_value_2::<
            unsafe fn(*mut vector<T, allocator<T>>, *mut TypedDomainConcept<vector<T, allocator<T>>>, BitGenRef),
            unsafe fn(
                *mut vector<T, allocator<T>>,
                *const TypedDomainConcept<vector<T, allocator<T>>>,
                *const CopyableAny,
            ),
        >(ret, this, user_value)
    }
}

rt::forward!(Domain<Flags<i32, i32, i32>> as FromValue<CopyableAny, Flags<i32, i32, i32>, (), (), (), (), ()>: from_value(ret: *mut OptionalCopyableAny, this: *const Self, user_value: *const Flags<i32, i32, i32>) = Self::from_value_2::<unsafe fn(*mut TypedDomainConcept<Flags<i32, i32, i32>>, BitGenRef) -> Flags<i32, i32, i32>, unsafe fn(*const TypedDomainConcept<Flags<i32, i32, i32>>, *const CopyableAny) -> Flags<i32, i32, i32>>);
rt::forward!(Domain<FuzzExtMulPairwiseTree> as FromValue<CopyableAny, FuzzExtMulPairwiseTree, (), (), (), (), ()>: from_value(ret: *mut OptionalCopyableAny, this: *const Self, user_value: *const FuzzExtMulPairwiseTree) = Self::from_value_2::<unsafe fn(*mut TypedDomainConcept<FuzzExtMulPairwiseTree>, BitGenRef) -> FuzzExtMulPairwiseTree, unsafe fn(*const TypedDomainConcept<FuzzExtMulPairwiseTree>, *const CopyableAny) -> FuzzExtMulPairwiseTree>);

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>
    FromValue<CopyableAny, tuple_4<T, U, V, bool>, W, X, Y, Z, T2> for Domain<tuple_4<T, U, V, bool>>
where
    DomainModel<
        AggregateOfImpl4<
            tuple_4<T, U, V, bool>,
            { RequireCustomCorpusType::No as i32 },
            W,
            X,
            Y,
            ArbitraryImplBool,
            tuple_4<Z, T2, V, bool>,
        >,
        tuple_4<T, U, V, bool>,
    >: TypedFromValue<tuple_4<T, U, V, bool>>,
{
    #[inline(always)]
    unsafe fn from_value(ret: *mut OptionalCopyableAny, this: *const Self, user_value: *const tuple_4<T, U, V, bool>) {
        Domain::<tuple_4<T, U, V, bool>>::from_value::<
            AggregateOfImpl4<
                tuple_4<T, U, V, bool>,
                { RequireCustomCorpusType::No as i32 },
                W,
                X,
                Y,
                ArbitraryImplBool,
                tuple_4<Z, T2, V, bool>,
            >,
        >(ret, this, user_value)
    }
}

rt::forward!(Domain<tuple<WasmOpcode, Float32, Float32>> as FromValue<CopyableAny, tuple<WasmOpcode, Float32, Float32>, (), (), (), (), ()>: from_value(ret: *mut OptionalCopyableAny, this: *const Self, user_value: *const tuple<WasmOpcode, Float32, Float32>) = Self::from_value::<AggregateOfImplFloat32>);
rt::forward!(Domain<TupleWasmOpcode> as FromValue<CopyableAny, TupleWasmOpcode, (), (), (), (), ()>: from_value(ret: *mut OptionalCopyableAny, this: *const Self, user_value: *const TupleWasmOpcode) = Self::from_value::<AggregateOfImplWasmOpcode>);
rt::forward!(Domain<TupleWasmOpcodeWasmOpcodeSimd128> as FromValue<CopyableAny, TupleWasmOpcodeWasmOpcodeSimd128, (), (), (), (), ()>: from_value(ret: *mut OptionalCopyableAny, this: *const Self, user_value: *const TupleWasmOpcodeWasmOpcodeSimd128) = Self::from_value::<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode>);
rt::forward!(Domain<Float32> as FromValue<CopyableAny, Float32, (), (), (), (), ()>: from_value(ret: *mut OptionalCopyableAny, this: *const Self, user_value: *const Float32) = Self::from_value::<ReversibleMapImplArbitraryFloat32Closure>);
rt::forward!(Domain<Simd128> as FromValue<CopyableAny, Simd128, (), (), (), (), ()>: from_value(ret: *mut OptionalCopyableAny, this: *const Self, user_value: *const Simd128) = Self::from_value::<ReversibleMapImplArbitrarySimdClosure>);
rt::forward!(Domain<FuzzBinopOp> as FromValue<CopyableAny, FuzzBinopOp, (), (), (), (), ()>: from_value(ret: *mut OptionalCopyableAny, this: *const Self, user_value: *const FuzzBinopOp) = Self::from_value::<MapImplI32InRangeImpl>);
rt::forward!(Domain<Module> as FromValue<CopyableAny, Module, (), (), (), (), ()>: from_value(ret: *mut OptionalCopyableAny, this: *const Self, user_value: *const Module) = Self::from_value::<AggregateOfImplRecursionGroup>);

pub trait UntypedParseCorpus: Sized {
    unsafe fn untyped_parse_corpus(ret: *mut OptionalCopyableAny, this: *const Self, obj: *const IRObject);
}

rt::forward!(Domain<Value> as ParseCorpus_2<CopyableAny, (), (), ()>: parse_corpus(ret: *mut OptionalCopyableAny, this: *const Self, obj: *const IRObject) = Self::parse_corpus_2);

impl<T: Copy> ParseCorpus_2<CopyableAny, (), (), ()> for Domain<vector<T, allocator<T>>> {
    #[inline(always)]
    unsafe fn parse_corpus(ret: *mut OptionalCopyableAny, this: *const Self, obj: *const IRObject) {
        Domain::<vector<T, allocator<T>>>::parse_corpus_2(ret, this, obj)
    }
}

rt::forward!(Domain<Flags<i32, i32, i32>> as ParseCorpus_2<CopyableAny, (), (), ()>: parse_corpus(ret: *mut OptionalCopyableAny, this: *const Self, obj: *const IRObject) = Self::parse_corpus_2);
rt::forward!(Domain<FuzzExtMulPairwiseTree> as ParseCorpus_2<CopyableAny, (), (), ()>: parse_corpus(ret: *mut OptionalCopyableAny, this: *const Self, obj: *const IRObject) = Self::parse_corpus_2);
rt::forward!(Domain<Float32> as ParseCorpus_2<CopyableAny, (), (), ()>: parse_corpus(ret: *mut OptionalCopyableAny, this: *const Self, obj: *const IRObject) = Self::parse_corpus::<ReversibleMapImplArbitraryFloat32Closure>);
rt::forward!(Domain<Simd128> as ParseCorpus_2<CopyableAny, (), (), ()>: parse_corpus(ret: *mut OptionalCopyableAny, this: *const Self, obj: *const IRObject) = Self::parse_corpus::<ReversibleMapImplArbitrarySimdClosure>);
rt::forward!(Domain<FuzzBinopOp> as ParseCorpus_2<CopyableAny, (), (), ()>: parse_corpus(ret: *mut OptionalCopyableAny, this: *const Self, obj: *const IRObject) = Self::parse_corpus::<MapImplI32InRangeImpl>);
rt::forward!(Domain<Module> as ParseCorpus_2<CopyableAny, (), (), ()>: parse_corpus(ret: *mut OptionalCopyableAny, this: *const Self, obj: *const IRObject) = Self::parse_corpus::<AggregateOfImplRecursionGroup>);

pub trait UntypedSerializeCorpus: Sized {
    unsafe fn untyped_serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const CopyableAny);
}

impl<T: Copy> SerializeCorpus<CopyableAny> for Domain<T> {
    #[inline(always)]
    unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, corpus_value: *const CopyableAny) {
        Domain::<T>::serialize_corpus_2(ret, this, corpus_value)
    }
}

pub trait UntypedValidateCorpusValue: Sized {
    unsafe fn untyped_validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny);
}

rt::forward!(Domain<Value> as ValidateCorpusValue<CopyableAny, (), (), (), (), ()>: validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) = Self::validate_corpus_value);

impl<T: Copy> ValidateCorpusValue<CopyableAny, (), (), (), (), ()> for Domain<vector<T, allocator<T>>> {
    #[inline(always)]
    unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) {
        Domain::<vector<T, allocator<T>>>::validate_corpus_value(ret, this, corpus_value)
    }
}

rt::forward!(Domain<Flags<i32, i32, i32>> as ValidateCorpusValue<CopyableAny, (), (), (), (), ()>: validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) = Self::validate_corpus_value);
rt::forward!(Domain<FuzzExtMulPairwiseTree> as ValidateCorpusValue<CopyableAny, (), (), (), (), ()>: validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) = Self::validate_corpus_value);

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>
    ValidateCorpusValue<CopyableAny, W, X, Y, Z, T2> for Domain<tuple_4<T, U, V, bool>>
where
    DomainModel<
        AggregateOfImpl4<
            tuple_4<T, U, V, bool>,
            { RequireCustomCorpusType::No as i32 },
            W,
            X,
            Y,
            ArbitraryImplBool,
            tuple_4<Z, T2, V, bool>,
        >,
        tuple_4<T, U, V, bool>,
    >: UntypedValidateCorpusValue,
{
    #[inline(always)]
    unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) {
        Domain::<tuple_4<T, U, V, bool>>::validate_corpus_value_2::<
            AggregateOfImpl4<
                tuple_4<T, U, V, bool>,
                { RequireCustomCorpusType::No as i32 },
                W,
                X,
                Y,
                ArbitraryImplBool,
                tuple_4<Z, T2, V, bool>,
            >,
        >(ret, this, corpus_value)
    }
}

rt::forward!(Domain<tuple<WasmOpcode, Float32, Float32>> as ValidateCorpusValue<CopyableAny, (), (), (), (), ()>: validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) = Self::validate_corpus_value_2::<AggregateOfImplFloat32>);
rt::forward!(Domain<TupleWasmOpcode> as ValidateCorpusValue<CopyableAny, (), (), (), (), ()>: validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) = Self::validate_corpus_value_2::<AggregateOfImplWasmOpcode>);
rt::forward!(Domain<TupleWasmOpcodeWasmOpcodeSimd128> as ValidateCorpusValue<CopyableAny, (), (), (), (), ()>: validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) = Self::validate_corpus_value_2::<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode>);
rt::forward!(Domain<Float32> as ValidateCorpusValue<CopyableAny, (), (), (), (), ()>: validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) = Self::validate_corpus_value_2::<ReversibleMapImplArbitraryFloat32Closure>);
rt::forward!(Domain<Simd128> as ValidateCorpusValue<CopyableAny, (), (), (), (), ()>: validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) = Self::validate_corpus_value_2::<ReversibleMapImplArbitrarySimdClosure>);
rt::forward!(Domain<FuzzBinopOp> as ValidateCorpusValue<CopyableAny, (), (), (), (), ()>: validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) = Self::validate_corpus_value_2::<MapImplI32InRangeImpl>);
rt::forward!(Domain<Module> as ValidateCorpusValue<CopyableAny, (), (), (), (), ()>: validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) = Self::validate_corpus_value_2::<AggregateOfImplRecursionGroup>);

impl<T: Copy> GetPrinter<GenericPrinter> for Domain<T> {
    #[inline(always)]
    unsafe fn get_printer(this: *const Self) -> GenericPrinter { Domain::<T>::get_printer(this) }
}

pub trait UntypedUpdateMemoryDictionary: Sized {
    unsafe fn untyped_update_memory_dictionary(
        this: *mut Self,
        val: *const CopyableAny,
        cmp_tables: *const TablesOfRecentCompares,
    );
}

rt::forward!(Domain<Value> as UpdateMemoryDictionary<CopyableAny, (), ()>: update_memory_dictionary(this: *mut Self, corpus_value: *const CopyableAny, cmp_tables: *const TablesOfRecentCompares) = Self::update_memory_dictionary);

impl<T: Copy> UpdateMemoryDictionary<CopyableAny, (), ()> for Domain<vector<T, allocator<T>>> {
    #[inline(always)]
    unsafe fn update_memory_dictionary(
        this: *mut Self,
        corpus_value: *const CopyableAny,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        Domain::<vector<T, allocator<T>>>::update_memory_dictionary(this, corpus_value, cmp_tables)
    }
}

rt::forward!(Domain<Flags<i32, i32, i32>> as UpdateMemoryDictionary<CopyableAny, (), ()>: update_memory_dictionary(this: *mut Self, corpus_value: *const CopyableAny, cmp_tables: *const TablesOfRecentCompares) = Self::update_memory_dictionary);
rt::forward!(Domain<FuzzExtMulPairwiseTree> as UpdateMemoryDictionary<CopyableAny, (), ()>: update_memory_dictionary(this: *mut Self, corpus_value: *const CopyableAny, cmp_tables: *const TablesOfRecentCompares) = Self::update_memory_dictionary);
rt::forward!(Domain<Float32> as UpdateMemoryDictionary<CopyableAny, (), ()>: update_memory_dictionary(this: *mut Self, corpus_value: *const CopyableAny, cmp_tables: *const TablesOfRecentCompares) = Self::update_memory_dictionary_2::<ArbitraryFloat32Closure, ArbitraryFloat32Closure_2, ArbitraryImpl<u32>, tuple_1_5, TupleU32ArbitraryImpl>);
rt::forward!(Domain<Simd128> as UpdateMemoryDictionary<CopyableAny, (), ()>: update_memory_dictionary(this: *mut Self, corpus_value: *const CopyableAny, cmp_tables: *const TablesOfRecentCompares) = Self::update_memory_dictionary_2::<ArbitrarySimdClosure, ArbitrarySimdClosure_2, AggregateOfImplI32ArbitraryImpl, TupleArray<array<i32, 4>>, TupleAggregateOfImpl<AggregateOfImplI32ArbitraryImpl>>);

pub trait UntypedCountNumberOfFields: Sized {
    unsafe fn untyped_count_number_of_fields(this: *mut Self, v: *mut CopyableAny) -> usize;
}

rt::forward!(Domain<Value> as CountNumberOfFields: count_number_of_fields(this: *mut Self, corpus_value: *mut CopyableAny) -> usize = Domain::<Value>::count_number_of_fields_value);
rt::forward!(Domain<FuzzBinopOp> as CountNumberOfFields: count_number_of_fields(this: *mut Self, corpus_value: *mut CopyableAny) -> usize = Self::count_number_of_fields::<MapImplI32InRangeImpl>);
rt::forward!(Domain<Module> as CountNumberOfFields: count_number_of_fields(this: *mut Self, corpus_value: *mut CopyableAny) -> usize = Self::count_number_of_fields::<AggregateOfImplRecursionGroup>);

pub trait UntypedMutateSelectedField: Sized {
    unsafe fn untyped_mutate_selected_field(
        this: *mut Self,
        v: *mut CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize;
}

rt::forward!(Domain<Value> as MutateSelectedField: mutate_selected_field(this: *mut Self, corpus_value: *mut CopyableAny, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool, selected_field_index: usize) -> usize = Domain::<Value>::mutate_selected_field_value);
rt::forward!(Domain<FuzzBinopOp> as MutateSelectedField: mutate_selected_field(this: *mut Self, corpus_value: *mut CopyableAny, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool, selected_field_index: usize) -> usize = Self::mutate_selected_field::<MapImplI32InRangeImpl>);
rt::forward!(Domain<Module> as MutateSelectedField: mutate_selected_field(this: *mut Self, corpus_value: *mut CopyableAny, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool, selected_field_index: usize) -> usize = Self::mutate_selected_field::<AggregateOfImplRecursionGroup>);

/// `UntypedDomain` is the version of the domain interface where the user value
/// type is also type-erased. For now, this only has the minimal interface needed
/// by the FuzzTest runtime.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UntypedDomain {
    /// The wrapped inner domain.
    pub inner: unique_ptr<UntypedDomainConcept, default_delete<UntypedDomainConcept>>,
}

impl UntypedDomain {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<UntypedDomainConcept, default_delete<UntypedDomainConcept>>::destroy::<(), (), ()>(
            &raw mut (*this).inner,
        );
    }

    // No default constructor or move operations to avoid a null state.

    /// Allows implicit conversion from `Domain<ValueType>` to `UntypedDomain`.
    #[inline]
    pub unsafe fn new<ValueType: Copy>(domain: *const Domain<ValueType>) -> Self
    where
        TypedDomainConcept<ValueType>: UntypedClone,
    {
        Self { inner: <TypedDomainConcept<ValueType> as UntypedClone>::untyped_clone((*domain).inner.arrow()) }
    }

    #[inline]
    pub unsafe fn init(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) {
        UntypedDomainConcept::untyped_init(ret, (*this).inner.arrow(), prng);
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        corpus_value: *mut CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        UntypedDomainConcept::untyped_mutate((*this).inner.arrow(), corpus_value, prng, metadata, only_shrink);
    }

    #[inline]
    pub unsafe fn get_value(ret: *mut MoveOnlyAny, this: *const Self, corpus_value: *const CopyableAny) {
        UntypedDomainConcept::untyped_get_value(ret, (*this).inner.arrow(), corpus_value);
    }

    #[inline]
    pub unsafe fn parse_corpus(ret: *mut OptionalCopyableAny, this: *const Self, obj: *const IRObject) {
        UntypedDomainConcept::untyped_parse_corpus(ret, (*this).inner.arrow(), obj);
    }

    #[inline]
    pub unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, corpus_value: *const CopyableAny) {
        UntypedDomainConcept::untyped_serialize_corpus(ret, (*this).inner.arrow(), corpus_value);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) {
        UntypedDomainConcept::untyped_validate_corpus_value(ret, (*this).inner.arrow(), corpus_value);
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> GenericPrinter { GenericPrinter { domain: (*this).inner.deref() } }

    #[inline]
    pub unsafe fn update_memory_dictionary(
        this: *mut Self,
        corpus_value: *const CopyableAny,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        UntypedDomainConcept::untyped_update_memory_dictionary((*this).inner.arrow(), corpus_value, cmp_tables);
    }
}

pub trait UntypedClone: Sized {
    unsafe fn untyped_clone(
        this: *const Self,
    ) -> unique_ptr<UntypedDomainConcept, default_delete<UntypedDomainConcept>>;
}
