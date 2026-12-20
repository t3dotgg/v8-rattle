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

use crate::experimental::fuzztests::modules_fuzztest::{Destroy, ModuleGraphSpec};
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::lib::absl::functional::function_ref::FunctionRef_13;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::strings::str_format::FormatRawSink;
use crate::lib::array::array;
use crate::lib::json::value::Value;
use crate::lib::memory::{
    UniquePtrUntypedDomainConcept, UniquePtrValueTypedDomainConcept, allocator, default_delete, make_unique,
    make_unique_move, unique_ptr,
};
use crate::lib::optional::{OptionalMoveBaseCopyableAny, optional_2};
use crate::lib::set::SetI32Allocator;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{
    TupleFlagsFlagsU16, TupleFlagsFlagsU8, TupleFloat32_2, TupleFuzzExtMulPairwiseTreeSimd128, TupleI32U8U8,
    TupleI32U8U8Allocator, TupleSimd128ArraySimd128, TupleStringBasicStringString,
    TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeWasmOpcodeSimd128, tuple,
    tuple_2, tuple_3, tuple_4,
};
use crate::lib::vector::{
    VectorFuzzBinopOpAllocator, VectorI32Allocator, VectorModuleAllocator, VectorU16Allocator, VectorWasmType, vector,
};
use crate::src::base::flags::FlagsPropertyHandlerFlags;
use crate::src::common::simd128::Simd128;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::unittests::wasm::float32_cross_compiler_determinism_fuzztest::{
    ArbitraryFloat32Closure, ArbitraryFloat32Closure_2,
};
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{
    ArbitrarySimdClosure, ArbitrarySimdClosure_2, FuzzBinopOp, FuzzExtMulPairwiseTree,
};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::Module;
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::abseil_cpp::absl::status::statusor::StatusOr;
use crate::third_party::fuzztest::src::fuzztest::domain_core::{GetPrinter, GetValue, Init, Mutate};
use crate::third_party::fuzztest::src::fuzztest::internal::any::{CopyableAny, MoveOnlyAny};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImpl, AggregateOfImplI32ArbitraryImplI32, AggregateOfImplI32InRangeImpl, AggregateOfImplModule,
    AggregateOfImplModuleGraphSpec, AggregateOfImplRecursionGroup, AggregateOfImplWasmOpcode,
    AggregateOfImplWasmOpcodeSimd128, AggregateOfImplWasmOpcodeWasmOpcode,
    AggregateOfImplWasmOpcodeWasmOpcodeElementOfImpl, AggregateOfImpl_3, AggregateOfImpl_4, FromValue,
    InitWithTraversalCtx, ParseCorpus, RequireCustomCorpusType, SerializeCorpus, UpdateMemoryDictionary,
    ValidateCorpusValue,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{ArbitraryImpl, ArbitraryImplBool};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::DomainBase;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::{
    Construct_2, DomainModel, New, TypedClone, TypedDomainConceptVtable, TypedDomainConceptVtable_2, TypedFromValue,
    TypedGetValue, UntypedClone, UntypedCountNumberOfFields, UntypedDomainConcept, UntypedDomainConceptVtable,
    UntypedInit, UntypedInitWithTraversalCtx, UntypedMutate, UntypedMutateSelectedField, UntypedParseCorpus,
    UntypedSerializeCorpus, UntypedUpdateMemoryDictionary, UntypedValidateCorpusValue,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImplArbitraryBinopStructureClosure, ReversibleMapImpl, ReversibleMapImplArbitraryFloat32Closure,
    ReversibleMapImplArbitrarySimdClosure,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::traversal_context::InitTraversalContext;
use crate::third_party::fuzztest::src::fuzztest::internal::printer::PrintMode;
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
        ((**((*this).domain as *const *const UntypedDomainConceptVtable)).untyped_print_corpus_value)(
            (*this).domain,
            val,
            out,
            mode as i32,
        );
    }

    #[inline]
    pub unsafe fn print_formatted_aggregate_value(
        this: *const Self,
        val: *const CopyableAny,
        out: FormatRawSink,
        mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        element_formatter: FunctionRef_13,
    ) {
        ((**((*this).domain as *const *const UntypedDomainConceptVtable)).untyped_print_formatted_aggregate_value)(
            (*this).domain,
            val,
            out,
            mode as i32,
            prefix,
            suffix,
            element_formatter,
        );
    }
}

pub trait PrintCorpusValue<T, U, V, W, X>: Sized {
    unsafe fn print_corpus_value(this: *const Self, v: *const T, out: FormatRawSink, mode: PrintMode);
}

impl PrintCorpusValue<CopyableAny, (), (), (), ()> for GenericPrinter {
    #[inline(always)]
    unsafe fn print_corpus_value(this: *const Self, val: *const CopyableAny, out: FormatRawSink, mode: PrintMode) {
        GenericPrinter::print_corpus_value(this, val, out, mode)
    }
}

pub trait PrintFormattedAggregateValue<T, U, V, W, X>: Sized {
    unsafe fn print_formatted_aggregate_value(
        this: *const Self,
        v: *const T,
        out: FormatRawSink,
        mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        element_formatter: FunctionRef_13,
    );
}

impl PrintFormattedAggregateValue<CopyableAny, (), (), (), ()> for GenericPrinter {
    #[inline(always)]
    unsafe fn print_formatted_aggregate_value(
        this: *const Self,
        val: *const CopyableAny,
        out: FormatRawSink,
        mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        element_formatter: FunctionRef_13,
    ) {
        GenericPrinter::print_formatted_aggregate_value(this, val, out, mode, prefix, suffix, element_formatter)
    }
}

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
    pub inner: unique_ptr<TypedDomainConceptVtable<T>, default_delete<TypedDomainConceptVtable<T>>>,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> Domain<T> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<TypedDomainConceptVtable<T>, default_delete<TypedDomainConceptVtable<T>>>::destroy::<
            unsafe fn(*mut T, *mut TypedDomainConceptVtable<T>, BitGenRef),
            unsafe fn(*mut T, *const TypedDomainConceptVtable<T>, *const CopyableAny),
            (),
        >(&raw mut (*this).inner);
    }

    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
        unique_ptr::<TypedDomainConceptVtable<T>, default_delete<TypedDomainConceptVtable<T>>>::destroy::<
            unsafe fn(*mut TypedDomainConceptVtable<T>, BitGenRef) -> T,
            unsafe fn(*const TypedDomainConceptVtable<T>, *const CopyableAny) -> T,
            (),
        >(&raw mut (*this).inner);
    }

    #[inline]
    pub unsafe fn new<U: Copy, Inner: Copy>(inner: *mut U) -> Self
    where
        unique_ptr<DomainModel<Inner, T>, default_delete<DomainModel<Inner, T>>>: rt::Destroy,
        DomainModel<Inner, T>: Construct_2<Inner>,
    {
        Self {
            inner: {
                unique_ptr::<TypedDomainConceptVtable<T>, default_delete<TypedDomainConceptVtable<T>>>::from_unique_ptr::<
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
        unique_ptr<TypedDomainConceptVtable<T>, default_delete<TypedDomainConceptVtable<T>>>: rt::Destroy,
    {
        (*this).inner = unique_ptr::<TypedDomainConceptVtable<T>, default_delete<TypedDomainConceptVtable<T>>>::new();
        Self::assign::<
            unsafe fn(*mut T, *mut TypedDomainConceptVtable<T>, BitGenRef),
            unsafe fn(*mut T, *const TypedDomainConceptVtable<T>, *const CopyableAny),
        >(this, other);
    }

    #[inline]
    pub unsafe fn construct_copy<U: Copy, V: Copy, W: Copy>(this: *mut Self, other: *const Self)
    where
        unique_ptr<TypedDomainConceptVtable<T>, default_delete<TypedDomainConceptVtable<T>>>: rt::Destroy,
        DomainModel<W, T>: TypedClone<T>,
    {
        (*this).inner = unique_ptr::<TypedDomainConceptVtable<T>, default_delete<TypedDomainConceptVtable<T>>>::new();
        Self::assign_2::<U, V, W>(this, other);
    }

    #[inline]
    pub unsafe fn construct_copy_3(this: *mut Self, other: *const Self)
    where
        unique_ptr<TypedDomainConceptVtable<T>, default_delete<TypedDomainConceptVtable<T>>>: rt::Destroy,
    {
        (*this).inner = unique_ptr::<TypedDomainConceptVtable<T>, default_delete<TypedDomainConceptVtable<T>>>::new();
        Self::assign::<
            unsafe fn(*mut TypedDomainConceptVtable<T>, BitGenRef) -> T,
            unsafe fn(*const TypedDomainConceptVtable<T>, *const CopyableAny) -> T,
        >(this, other);
    }

    #[inline]
    pub unsafe fn assign<U: Copy, V: Copy>(this: *mut Self, other: *const Self) -> *mut Self
    where
        unique_ptr<TypedDomainConceptVtable<T>, default_delete<TypedDomainConceptVtable<T>>>: rt::Destroy,
    {
        let object = (*other).inner.arrow() as *const TypedDomainConceptVtable<T>;
        unique_ptr::<TypedDomainConceptVtable<T>, default_delete<TypedDomainConceptVtable<T>>>::assign_move::<U, V>(
            &raw mut (*this).inner,
            &mut rt::scoped(((**(object
                as *const *const TypedDomainConceptVtable_2<
                    T,
                    unique_ptr<TypedDomainConceptVtable<T>, default_delete<TypedDomainConceptVtable<T>>>,
                    U,
                    V,
                >))
                .typed_clone)(object))
            .0,
        );
        this
    }

    #[inline]
    pub unsafe fn assign_2<U: Copy, V: Copy, W: Copy>(this: *mut Self, other: *const Self) -> *mut Self
    where
        unique_ptr<TypedDomainConceptVtable<T>, default_delete<TypedDomainConceptVtable<T>>>: rt::Destroy,
        DomainModel<W, T>: TypedClone<T>,
    {
        let object = (*other).inner.arrow() as *const TypedDomainConceptVtable<T>;
        unique_ptr::<TypedDomainConceptVtable<T>, default_delete<TypedDomainConceptVtable<T>>>::assign_move::<U, V>(
            &raw mut (*this).inner,
            &mut rt::scoped(<DomainModel<W, T> as TypedClone<T>>::typed_clone(object as *const DomainModel<W, T>)).0,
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
        let object = (*this).inner.arrow() as *mut UntypedDomainConcept;
        ((**(object as *const *const UntypedDomainConceptVtable)).untyped_init)(ret, object, prng);
    }

    #[inline]
    pub unsafe fn init_2<U: Copy>(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef)
    where
        DomainModel<U, T>: UntypedInit,
    {
        let object = (*this).inner.arrow() as *mut UntypedDomainConcept;
        <DomainModel<U, T> as UntypedInit>::untyped_init(ret, object as *mut DomainModel<U, T>, prng);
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
            let object = (*this).inner.arrow() as *mut UntypedDomainConcept;
            ((**(object as *const *const UntypedDomainConceptVtable)).untyped_init_with_traversal_ctx)(
                ret,
                object,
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
            let object = (*this).inner.arrow() as *mut UntypedDomainConcept;
            <DomainModel<U, T> as UntypedInitWithTraversalCtx>::untyped_init_with_traversal_ctx(
                ret,
                object as *mut DomainModel<U, T>,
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
        let object = (*this).inner.arrow() as *mut UntypedDomainConcept;
        ((**(object as *const *const UntypedDomainConceptVtable)).untyped_mutate)(
            object,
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
        let object = (*this).inner.arrow() as *mut UntypedDomainConcept;
        <DomainModel<U, T> as UntypedMutate>::untyped_mutate(
            object as *mut DomainModel<U, T>,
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
        let object = (*this).inner.arrow() as *const TypedDomainConceptVtable<T>;
        ((**(object
            as *const *const TypedDomainConceptVtable_2<
                T,
                unique_ptr<TypedDomainConceptVtable<T>, default_delete<TypedDomainConceptVtable<T>>>,
                unsafe fn(*mut T, *mut TypedDomainConceptVtable<T>, BitGenRef),
                unsafe fn(*mut T, *const TypedDomainConceptVtable<T>, *const CopyableAny),
            >))
            .typed_get_value)(ret, object, corpus_value);
    }

    #[inline]
    pub unsafe fn get_value_copyable_any_2(this: *const Self, corpus_value: *const CopyableAny) -> T {
        let object = (*this).inner.arrow() as *const TypedDomainConceptVtable<T>;
        ((**(object as *const *const TypedDomainConceptVtable_2<T>)).typed_get_value)(object, corpus_value)
    }

    #[inline]
    pub unsafe fn get_value<U: Copy>(this: *const Self, corpus_value: *const CopyableAny) -> T
    where
        DomainModel<U, T>: TypedGetValue<T>,
    {
        let object = (*this).inner.arrow() as *const TypedDomainConceptVtable<T>;
        <DomainModel<U, T> as TypedGetValue<T>>::typed_get_value(object as *const DomainModel<U, T>, corpus_value)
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
        ret: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
        this: *const Self,
        user_value: *const T,
    ) {
        let object = (*this).inner.arrow() as *const TypedDomainConceptVtable<T>;
        ((**(object
            as *const *const TypedDomainConceptVtable_2<
                T,
                unique_ptr<TypedDomainConceptVtable<T>, default_delete<TypedDomainConceptVtable<T>>>,
                U,
                V,
            >))
            .typed_from_value)(ret, object, user_value);
    }

    #[inline]
    pub unsafe fn from_value<U: Copy>(
        ret: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
        this: *const Self,
        user_value: *const T,
    ) where
        DomainModel<U, T>: TypedFromValue<T>,
    {
        let object = (*this).inner.arrow() as *const TypedDomainConceptVtable<T>;
        <DomainModel<U, T> as TypedFromValue<T>>::typed_from_value(ret, object as *const DomainModel<U, T>, user_value);
    }

    /// Turns an `IRObject` value `obj` into corpus value **without validation**.
    ///
    /// Validation must be done with `ValidateCorpusValue()` after parsing.
    ///
    /// TODO(lszekeres): Return StatusOr<corpus_type>.
    #[inline]
    pub unsafe fn parse_corpus(
        ret: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        let object = (*this).inner.arrow() as *const UntypedDomainConcept;
        ((**(object as *const *const UntypedDomainConceptVtable)).untyped_parse_corpus)(ret, object, obj);
    }

    #[inline]
    pub unsafe fn parse_corpus_2<U: Copy>(
        ret: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
        this: *const Self,
        obj: *const IRObject,
    ) where
        DomainModel<U, T>: UntypedParseCorpus,
    {
        let object = (*this).inner.arrow() as *const UntypedDomainConcept;
        <DomainModel<U, T> as UntypedParseCorpus>::untyped_parse_corpus(ret, object as *const DomainModel<U, T>, obj);
    }

    /// Turns `corpus_value` to an `IRObject`.
    #[inline]
    pub unsafe fn serialize_corpus_2(ret: *mut IRObject, this: *const Self, corpus_value: *const CopyableAny) {
        let object = (*this).inner.arrow() as *const UntypedDomainConcept;
        ((**(object as *const *const UntypedDomainConceptVtable)).untyped_serialize_corpus)(ret, object, corpus_value);
    }

    #[inline]
    pub unsafe fn serialize_corpus<U: Copy>(ret: *mut IRObject, this: *const Self, corpus_value: *const CopyableAny)
    where
        DomainModel<U, T>: UntypedSerializeCorpus,
    {
        let object = (*this).inner.arrow() as *const UntypedDomainConcept;
        <DomainModel<U, T> as UntypedSerializeCorpus>::untyped_serialize_corpus(
            ret,
            object as *const DomainModel<U, T>,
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
        let object = (*this).inner.arrow() as *const UntypedDomainConcept;
        ((**(object as *const *const UntypedDomainConceptVtable)).untyped_validate_corpus_value)(
            ret,
            object,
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
        let object = (*this).inner.arrow() as *const UntypedDomainConcept;
        <DomainModel<U, T> as UntypedValidateCorpusValue>::untyped_validate_corpus_value(
            ret,
            object as *const DomainModel<U, T>,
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
        let object = (*this).inner.arrow() as *mut UntypedDomainConcept;
        ((**(object as *const *const UntypedDomainConceptVtable)).untyped_update_memory_dictionary)(
            object,
            corpus_value,
            cmp_tables,
        );
    }

    #[inline]
    pub unsafe fn update_memory_dictionary_2<U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        corpus_value: *const CopyableAny,
        cmp_tables: *const TablesOfRecentCompares,
    ) where
        DomainModel<ReversibleMapImpl<U, V, W, T, X>, T>: UntypedUpdateMemoryDictionary,
    {
        let object = (*this).inner.arrow() as *mut UntypedDomainConcept;
        <DomainModel<ReversibleMapImpl<U, V, W, T, X>, T> as UntypedUpdateMemoryDictionary>::untyped_update_memory_dictionary(object as *mut DomainModel<ReversibleMapImpl<U, V, W, T, X>, T>, corpus_value, cmp_tables);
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
        let object = (*this).inner.arrow() as *mut UntypedDomainConcept;
        <DomainModel<U, T> as UntypedCountNumberOfFields>::untyped_count_number_of_fields(
            object as *mut DomainModel<U, T>,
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
        let object = (*this).inner.arrow() as *mut UntypedDomainConcept;
        <DomainModel<U, T> as UntypedMutateSelectedField>::untyped_mutate_selected_field(
            object as *mut DomainModel<U, T>,
            corpus_value,
            prng,
            metadata,
            only_shrink,
            selected_field_index,
        )
    }
}

pub type DomainI32SetTuple = Domain<tuple_2<SetI32Allocator, SetI32Allocator>>;

pub type DomainString = Domain<tuple<basic_string<i8>>>;

pub type DomainI32VectorTuple = Domain<tuple_2<VectorI32Allocator, i32>>;

pub type DomainWasmOpcode = Domain<tuple_2<WasmOpcode, Float32>>;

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
                    &mut rt::scoped(make_unique::<DomainModel<Inner, Value>>(<DomainModel<Inner, Value> as New<
                        Inner,
                    >>::new(
                        inner as *mut Inner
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
        let object = (*this).inner.arrow() as *const TypedDomainConceptVtable<Module>;
        DomainModel::<AggregateOfImplRecursionGroup, Module>::typed_get_value_module_aggregate_of_impl(
            ret,
            object as *const DomainModel<AggregateOfImplRecursionGroup, Module>,
            corpus_value,
        );
    }
}

impl Domain<Value> {
    #[inline]
    pub unsafe fn count_number_of_fields_value(this: *mut Self, corpus_value: *mut CopyableAny) -> usize {
        let object = (*this).inner.arrow() as *mut UntypedDomainConcept;
        ((**(object as *const *const UntypedDomainConceptVtable)).untyped_count_number_of_fields)(object, corpus_value)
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
        let object = (*this).inner.arrow() as *mut UntypedDomainConcept;
        ((**(object as *const *const UntypedDomainConceptVtable)).untyped_mutate_selected_field)(
            object,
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

impl rt::Destroy for Domain<TupleI32U8U8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<TupleI32U8U8>) { Domain::<TupleI32U8U8>::destroy(this) }
}

impl rt::Destroy for Domain<TupleI32U8U8Allocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<TupleI32U8U8Allocator>) { Domain::<TupleI32U8U8Allocator>::destroy(this) }
}

impl rt::Destroy for Domain<tuple<i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<tuple<i32>>) { Domain::<tuple<i32>>::destroy_2(this) }
}

impl rt::Destroy for Domain<TupleFuzzExtMulPairwiseTreeSimd128> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<TupleFuzzExtMulPairwiseTreeSimd128>) {
        Domain::<TupleFuzzExtMulPairwiseTreeSimd128>::destroy_2(this)
    }
}

impl rt::Destroy for DomainI32SetTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut DomainI32SetTuple) { DomainI32SetTuple::destroy(this) }
}

impl rt::Destroy for Domain<TupleStringBasicStringString> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<TupleStringBasicStringString>) {
        Domain::<TupleStringBasicStringString>::destroy(this)
    }
}

impl rt::Destroy for Domain<TupleFlagsFlagsU8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<TupleFlagsFlagsU8>) { Domain::<TupleFlagsFlagsU8>::destroy(this) }
}

impl rt::Destroy for Domain<TupleFlagsFlagsU16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<TupleFlagsFlagsU16>) { Domain::<TupleFlagsFlagsU16>::destroy(this) }
}

impl rt::Destroy for DomainString {
    #[inline(always)]
    unsafe fn destroy(this: *mut DomainString) { DomainString::destroy(this) }
}

impl rt::Destroy for DomainI32VectorTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut DomainI32VectorTuple) { DomainI32VectorTuple::destroy(this) }
}

impl rt::Destroy for Domain<tuple<VectorModuleAllocator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<tuple<VectorModuleAllocator>>) {
        Domain::<tuple<VectorModuleAllocator>>::destroy(this)
    }
}

impl rt::Destroy for Domain<tuple<ModuleGraphSpec>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<tuple<ModuleGraphSpec>>) { Domain::<tuple<ModuleGraphSpec>>::destroy(this) }
}

impl rt::Destroy for Domain<TupleSimd128ArraySimd128> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<TupleSimd128ArraySimd128>) {
        Domain::<TupleSimd128ArraySimd128>::destroy_2(this)
    }
}

impl rt::Destroy for Domain<TupleFloat32_2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<TupleFloat32_2>) { Domain::<TupleFloat32_2>::destroy_2(this) }
}

impl rt::Destroy for DomainWasmOpcode {
    #[inline(always)]
    unsafe fn destroy(this: *mut DomainWasmOpcode) { DomainWasmOpcode::destroy_2(this) }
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

impl rt::Destroy for Domain<VectorWasmType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<VectorWasmType>) { Domain::<VectorWasmType>::destroy(this) }
}

impl rt::Destroy for Domain<VectorU16Allocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<VectorU16Allocator>) { Domain::<VectorU16Allocator>::destroy(this) }
}

impl rt::Destroy for Domain<VectorFuzzBinopOpAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<VectorFuzzBinopOpAllocator>) {
        Domain::<VectorFuzzBinopOpAllocator>::destroy(this)
    }
}

impl rt::Destroy for Domain<FlagsPropertyHandlerFlags> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<FlagsPropertyHandlerFlags>) {
        Domain::<FlagsPropertyHandlerFlags>::destroy_2(this)
    }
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

impl ConstructCopy<*const Domain<Value>, 0, (), (), (), (), (), (), (), (), (), (), 0> for Domain<Value> {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, other: *const Self) { Domain::<Value>::construct_copy_2(this, other) }
}

impl ConstructCopy<*const DomainString, 0, (), (), (), (), (), (), (), (), (), (), 0> for DomainString {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, other: *const Self) { DomainString::construct_copy_2(this, other) }
}

impl<T: Copy> ConstructCopy<*const Domain<vector<T, allocator<T>>>, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for Domain<vector<T, allocator<T>>>
where
    unique_ptr<
        TypedDomainConceptVtable<vector<T, allocator<T>>>,
        default_delete<TypedDomainConceptVtable<vector<T, allocator<T>>>>,
    >: rt::Destroy,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, other: *const Self) {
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
> ConstructCopy<*const Domain<tuple_4<T, U, V, W>>, 0, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6, T2_7, 0>
    for Domain<tuple_4<T, U, V, W>>
where
    unique_ptr<
        TypedDomainConceptVtable<tuple_4<T, U, V, W>>,
        default_delete<TypedDomainConceptVtable<tuple_4<T, U, V, W>>>,
    >: rt::Destroy,
    DomainModel<
        AggregateOfImpl_3<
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
    unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        Domain::<tuple_4<T, U, V, W>>::construct_copy::<
            X,
            Y,
            AggregateOfImpl_3<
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
    ConstructCopy<*const Domain<tuple_3<T, U, V>>, 0, W, X, Y, Z, T2, T2_2, T2_3, T2_4, (), (), 0>
    for Domain<tuple_3<T, U, V>>
where
    unique_ptr<TypedDomainConceptVtable<tuple_3<T, U, V>>, default_delete<TypedDomainConceptVtable<tuple_3<T, U, V>>>>:
        rt::Destroy,
    DomainModel<
        AggregateOfImpl_4<tuple_3<T, U, V>, { RequireCustomCorpusType::No as i32 }, Y, Z, T2, T2_2, T2_3, T2_4>,
        tuple_3<T, U, V>,
    >: TypedClone<tuple_3<T, U, V>>,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        Domain::<tuple_3<T, U, V>>::construct_copy::<
            W,
            X,
            AggregateOfImpl_4<tuple_3<T, U, V>, { RequireCustomCorpusType::No as i32 }, Y, Z, T2, T2_2, T2_3, T2_4>,
        >(this, other)
    }
}

impl ConstructCopy<*const Domain<tuple<i32>>, 0, (), (), (), (), (), (), (), (), (), (), 0> for Domain<tuple<i32>> {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        Domain::<tuple<i32>>::construct_copy::<
            unsafe fn(*mut TypedDomainConceptVtable<tuple<i32>>, BitGenRef) -> tuple<i32>,
            unsafe fn(*const TypedDomainConceptVtable<tuple<i32>>, *const CopyableAny) -> tuple<i32>,
            AggregateOfImplI32InRangeImpl,
        >(this, other)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>
    ConstructCopy<*const Domain<tuple_2<T, U>>, 0, V, W, X, Y, Z, T2, (), (), (), (), 0> for Domain<tuple_2<T, U>>
where
    unique_ptr<TypedDomainConceptVtable<tuple_2<T, U>>, default_delete<TypedDomainConceptVtable<tuple_2<T, U>>>>:
        rt::Destroy,
    DomainModel<AggregateOfImpl<tuple_2<T, U>, { RequireCustomCorpusType::No as i32 }, X, Y, Z, T2>, tuple_2<T, U>>:
        TypedClone<tuple_2<T, U>>,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        Domain::<tuple_2<T, U>>::construct_copy::<
            V,
            W,
            AggregateOfImpl<tuple_2<T, U>, { RequireCustomCorpusType::No as i32 }, X, Y, Z, T2>,
        >(this, other)
    }
}

impl ConstructCopy<*const Domain<tuple<VectorModuleAllocator>>, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for Domain<tuple<VectorModuleAllocator>>
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        Domain::<tuple<VectorModuleAllocator>>::construct_copy::<
            unsafe fn(
                *mut tuple<VectorModuleAllocator>,
                *mut TypedDomainConceptVtable<tuple<VectorModuleAllocator>>,
                BitGenRef,
            ),
            unsafe fn(
                *mut tuple<VectorModuleAllocator>,
                *const TypedDomainConceptVtable<tuple<VectorModuleAllocator>>,
                *const CopyableAny,
            ),
            AggregateOfImplModule,
        >(this, other)
    }
}

impl ConstructCopy<*const Domain<tuple<ModuleGraphSpec>>, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for Domain<tuple<ModuleGraphSpec>>
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        Domain::<tuple<ModuleGraphSpec>>::construct_copy::<
            unsafe fn(*mut tuple<ModuleGraphSpec>, *mut TypedDomainConceptVtable<tuple<ModuleGraphSpec>>, BitGenRef),
            unsafe fn(
                *mut tuple<ModuleGraphSpec>,
                *const TypedDomainConceptVtable<tuple<ModuleGraphSpec>>,
                *const CopyableAny,
            ),
            AggregateOfImplModuleGraphSpec,
        >(this, other)
    }
}

impl ConstructCopy<*const Domain<TupleWasmOpcodeSimd128Simd128>, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for Domain<TupleWasmOpcodeSimd128Simd128>
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        Domain::<TupleWasmOpcodeSimd128Simd128>::construct_copy::<
            unsafe fn(
                *mut TypedDomainConceptVtable<TupleWasmOpcodeSimd128Simd128>,
                BitGenRef,
            ) -> TupleWasmOpcodeSimd128Simd128,
            unsafe fn(
                *const TypedDomainConceptVtable<TupleWasmOpcodeSimd128Simd128>,
                *const CopyableAny,
            ) -> TupleWasmOpcodeSimd128Simd128,
            AggregateOfImplWasmOpcodeSimd128,
        >(this, other)
    }
}

impl ConstructCopy<*const Domain<TupleWasmOpcodeWasmOpcodeSimd128>, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for Domain<TupleWasmOpcodeWasmOpcodeSimd128>
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        Domain::<TupleWasmOpcodeWasmOpcodeSimd128>::construct_copy::<
            unsafe fn(
                *mut TypedDomainConceptVtable<TupleWasmOpcodeWasmOpcodeSimd128>,
                BitGenRef,
            ) -> TupleWasmOpcodeWasmOpcodeSimd128,
            unsafe fn(
                *const TypedDomainConceptVtable<TupleWasmOpcodeWasmOpcodeSimd128>,
                *const CopyableAny,
            ) -> TupleWasmOpcodeWasmOpcodeSimd128,
            AggregateOfImplWasmOpcodeWasmOpcodeElementOfImpl,
        >(this, other)
    }
}

impl ConstructCopy<*const Domain<Float32>, 0, (), (), (), (), (), (), (), (), (), (), 0> for Domain<Float32> {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        Domain::<Float32>::construct_copy::<
            unsafe fn(*mut TypedDomainConceptVtable<Float32>, BitGenRef) -> Float32,
            unsafe fn(*const TypedDomainConceptVtable<Float32>, *const CopyableAny) -> Float32,
            ReversibleMapImplArbitraryFloat32Closure,
        >(this, other)
    }
}

impl ConstructCopy<*const Domain<Simd128>, 0, (), (), (), (), (), (), (), (), (), (), 0> for Domain<Simd128> {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        Domain::<Simd128>::construct_copy::<
            unsafe fn(*mut TypedDomainConceptVtable<Simd128>, BitGenRef) -> Simd128,
            unsafe fn(*const TypedDomainConceptVtable<Simd128>, *const CopyableAny) -> Simd128,
            ReversibleMapImplArbitrarySimdClosure,
        >(this, other)
    }
}

impl ConstructCopy<*const Domain<FuzzBinopOp>, 0, (), (), (), (), (), (), (), (), (), (), 0> for Domain<FuzzBinopOp> {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        Domain::<FuzzBinopOp>::construct_copy::<
            unsafe fn(*mut TypedDomainConceptVtable<FuzzBinopOp>, BitGenRef) -> FuzzBinopOp,
            unsafe fn(*const TypedDomainConceptVtable<FuzzBinopOp>, *const CopyableAny) -> FuzzBinopOp,
            MapImplArbitraryBinopStructureClosure,
        >(this, other)
    }
}

impl ConstructCopy<*const Domain<Module>, 0, (), (), (), (), (), (), (), (), (), (), 0> for Domain<Module> {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        Domain::<Module>::construct_copy::<
            unsafe fn(*mut Module, *mut TypedDomainConceptVtable<Module>, BitGenRef),
            unsafe fn(*mut Module, *const TypedDomainConceptVtable<Module>, *const CopyableAny),
            AggregateOfImplRecursionGroup,
        >(this, other)
    }
}

impl ConstructCopy<*const Domain<FlagsPropertyHandlerFlags>, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for Domain<FlagsPropertyHandlerFlags>
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        Domain::<FlagsPropertyHandlerFlags>::construct_copy_3(this, other)
    }
}

impl ConstructCopy<*const Domain<FuzzExtMulPairwiseTree>, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for Domain<FuzzExtMulPairwiseTree>
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        Domain::<FuzzExtMulPairwiseTree>::construct_copy_3(this, other)
    }
}

impl Init<CopyableAny, (), ()> for Domain<Value> {
    #[inline(always)]
    unsafe fn init(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) { Domain::<Value>::init(ret, this, prng) }
}

impl<T: Copy> Init<CopyableAny, (), ()> for Domain<vector<T, allocator<T>>> {
    #[inline(always)]
    unsafe fn init(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) {
        Domain::<vector<T, allocator<T>>>::init(ret, this, prng)
    }
}

impl Init<CopyableAny, (), ()> for Domain<FlagsPropertyHandlerFlags> {
    #[inline(always)]
    unsafe fn init(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) {
        Domain::<FlagsPropertyHandlerFlags>::init(ret, this, prng)
    }
}

impl Init<CopyableAny, (), ()> for Domain<FuzzExtMulPairwiseTree> {
    #[inline(always)]
    unsafe fn init(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) {
        Domain::<FuzzExtMulPairwiseTree>::init(ret, this, prng)
    }
}

impl Init<CopyableAny, (), ()> for Domain<Float32> {
    #[inline(always)]
    unsafe fn init(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) {
        Domain::<Float32>::init_2::<ReversibleMapImplArbitraryFloat32Closure>(ret, this, prng)
    }
}

impl Init<CopyableAny, (), ()> for Domain<Simd128> {
    #[inline(always)]
    unsafe fn init(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) {
        Domain::<Simd128>::init_2::<ReversibleMapImplArbitrarySimdClosure>(ret, this, prng)
    }
}

impl Init<CopyableAny, (), ()> for Domain<FuzzBinopOp> {
    #[inline(always)]
    unsafe fn init(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) {
        Domain::<FuzzBinopOp>::init_2::<MapImplArbitraryBinopStructureClosure>(ret, this, prng)
    }
}

impl Init<CopyableAny, (), ()> for Domain<Module> {
    #[inline(always)]
    unsafe fn init(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) {
        Domain::<Module>::init_2::<AggregateOfImplRecursionGroup>(ret, this, prng)
    }
}

impl InitWithTraversalCtx<CopyableAny, (), ()> for Domain<Value> {
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<CopyableAny>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<Domain<Value>>,
    ) {
        Domain::<Value>::init_with_traversal_ctx(ret, this, prng, ctx)
    }
}

impl<T: Copy> InitWithTraversalCtx<CopyableAny, (), ()> for Domain<vector<T, allocator<T>>> {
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

impl InitWithTraversalCtx<CopyableAny, (), ()> for Domain<FlagsPropertyHandlerFlags> {
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<CopyableAny>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<Domain<FlagsPropertyHandlerFlags>>,
    ) {
        Domain::<FlagsPropertyHandlerFlags>::init_with_traversal_ctx(ret, this, prng, ctx)
    }
}

impl InitWithTraversalCtx<CopyableAny, (), ()> for Domain<FuzzExtMulPairwiseTree> {
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<CopyableAny>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<Domain<FuzzExtMulPairwiseTree>>,
    ) {
        Domain::<FuzzExtMulPairwiseTree>::init_with_traversal_ctx(ret, this, prng, ctx)
    }
}

impl InitWithTraversalCtx<CopyableAny, (), ()> for Domain<Float32> {
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<CopyableAny>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<Domain<Float32>>,
    ) {
        Domain::<Float32>::init_with_traversal_ctx_2::<ReversibleMapImplArbitraryFloat32Closure>(ret, this, prng, ctx)
    }
}

impl InitWithTraversalCtx<CopyableAny, (), ()> for Domain<Simd128> {
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<CopyableAny>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<Domain<Simd128>>,
    ) {
        Domain::<Simd128>::init_with_traversal_ctx_2::<ReversibleMapImplArbitrarySimdClosure>(ret, this, prng, ctx)
    }
}

impl InitWithTraversalCtx<CopyableAny, (), ()> for Domain<FuzzBinopOp> {
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<CopyableAny>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<Domain<FuzzBinopOp>>,
    ) {
        Domain::<FuzzBinopOp>::init_with_traversal_ctx_2::<MapImplArbitraryBinopStructureClosure>(ret, this, prng, ctx)
    }
}

impl InitWithTraversalCtx<CopyableAny, (), ()> for Domain<Module> {
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<CopyableAny>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<Domain<Module>>,
    ) {
        Domain::<Module>::init_with_traversal_ctx_2::<AggregateOfImplRecursionGroup>(ret, this, prng, ctx)
    }
}

impl<T: Copy> Mutate<CopyableAny, (), (), (), ()> for Domain<T> {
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

impl GetValue<Value, CopyableAny, ()> for Domain<Value> {
    #[inline(always)]
    unsafe fn get_value(ret: *mut Value, this: *const Self, corpus_value: *const CopyableAny) {
        Domain::<Value>::get_value_copyable_any(ret, this, corpus_value)
    }
}

impl<T: Copy> GetValue<vector<T, allocator<T>>, CopyableAny, ()> for Domain<vector<T, allocator<T>>> {
    #[inline(always)]
    unsafe fn get_value(ret: *mut vector<T, allocator<T>>, this: *const Self, corpus_value: *const CopyableAny) {
        Domain::<vector<T, allocator<T>>>::get_value_copyable_any(ret, this, corpus_value)
    }
}

impl<T: Copy, U: Copy> aggregate_of_impl::GetValue<CopyableAny, T, U> for Domain<T>
where
    DomainModel<U, T>: TypedGetValue<T>,
{
    #[inline(always)]
    unsafe fn get_value(this: *const Self, corpus_value: *const CopyableAny) -> T {
        Domain::<T>::get_value::<U>(this, corpus_value)
    }
}

impl GetValue<Module, CopyableAny, ()> for Domain<Module> {
    #[inline(always)]
    unsafe fn get_value(ret: *mut Module, this: *const Self, corpus_value: *const CopyableAny) {
        Domain::<Module>::get_value_module(ret, this, corpus_value)
    }
}

impl FromValue<CopyableAny, OptionalMoveBaseCopyableAny, Value, (), (), (), (), ()> for Domain<Value> {
    #[inline(always)]
    unsafe fn from_value(
        ret: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
        this: *const Self,
        user_value: *const Value,
    ) {
        Domain::<Value>::from_value_2::<
            unsafe fn(*mut Value, *mut TypedDomainConceptVtable<Value>, BitGenRef),
            unsafe fn(*mut Value, *const TypedDomainConceptVtable<Value>, *const CopyableAny),
        >(ret, this, user_value)
    }
}

impl<T: Copy> FromValue<CopyableAny, OptionalMoveBaseCopyableAny, vector<T, allocator<T>>, (), (), (), (), ()>
    for Domain<vector<T, allocator<T>>>
{
    #[inline(always)]
    unsafe fn from_value(
        ret: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
        this: *const Self,
        user_value: *const vector<T, allocator<T>>,
    ) {
        Domain::<vector<T, allocator<T>>>::from_value_2::<
            unsafe fn(*mut vector<T, allocator<T>>, *mut TypedDomainConceptVtable<vector<T, allocator<T>>>, BitGenRef),
            unsafe fn(
                *mut vector<T, allocator<T>>,
                *const TypedDomainConceptVtable<vector<T, allocator<T>>>,
                *const CopyableAny,
            ),
        >(ret, this, user_value)
    }
}

impl FromValue<CopyableAny, OptionalMoveBaseCopyableAny, FlagsPropertyHandlerFlags, (), (), (), (), ()>
    for Domain<FlagsPropertyHandlerFlags>
{
    #[inline(always)]
    unsafe fn from_value(
        ret: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
        this: *const Self,
        user_value: *const FlagsPropertyHandlerFlags,
    ) {
        Domain::<FlagsPropertyHandlerFlags>::from_value_2::<
            unsafe fn(*mut TypedDomainConceptVtable<FlagsPropertyHandlerFlags>, BitGenRef) -> FlagsPropertyHandlerFlags,
            unsafe fn(
                *const TypedDomainConceptVtable<FlagsPropertyHandlerFlags>,
                *const CopyableAny,
            ) -> FlagsPropertyHandlerFlags,
        >(ret, this, user_value)
    }
}

impl FromValue<CopyableAny, OptionalMoveBaseCopyableAny, FuzzExtMulPairwiseTree, (), (), (), (), ()>
    for Domain<FuzzExtMulPairwiseTree>
{
    #[inline(always)]
    unsafe fn from_value(
        ret: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
        this: *const Self,
        user_value: *const FuzzExtMulPairwiseTree,
    ) {
        Domain::<FuzzExtMulPairwiseTree>::from_value_2::<
            unsafe fn(*mut TypedDomainConceptVtable<FuzzExtMulPairwiseTree>, BitGenRef) -> FuzzExtMulPairwiseTree,
            unsafe fn(
                *const TypedDomainConceptVtable<FuzzExtMulPairwiseTree>,
                *const CopyableAny,
            ) -> FuzzExtMulPairwiseTree,
        >(ret, this, user_value)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>
    FromValue<CopyableAny, OptionalMoveBaseCopyableAny, tuple_4<T, U, V, bool>, W, X, Y, Z, T2>
    for Domain<tuple_4<T, U, V, bool>>
where
    DomainModel<
        AggregateOfImpl_3<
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
    unsafe fn from_value(
        ret: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
        this: *const Self,
        user_value: *const tuple_4<T, U, V, bool>,
    ) {
        Domain::<tuple_4<T, U, V, bool>>::from_value::<
            AggregateOfImpl_3<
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

impl FromValue<CopyableAny, OptionalMoveBaseCopyableAny, TupleFloat32_2, (), (), (), (), ()>
    for Domain<TupleFloat32_2>
{
    #[inline(always)]
    unsafe fn from_value(
        ret: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
        this: *const Self,
        user_value: *const TupleFloat32_2,
    ) {
        Domain::<TupleFloat32_2>::from_value::<AggregateOfImplWasmOpcode>(ret, this, user_value)
    }
}

impl FromValue<CopyableAny, OptionalMoveBaseCopyableAny, tuple_2<WasmOpcode, Float32>, (), (), (), (), ()>
    for DomainWasmOpcode
{
    #[inline(always)]
    unsafe fn from_value(
        ret: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
        this: *const Self,
        user_value: *const tuple_2<WasmOpcode, Float32>,
    ) {
        DomainWasmOpcode::from_value::<AggregateOfImplWasmOpcodeWasmOpcode>(ret, this, user_value)
    }
}

impl FromValue<CopyableAny, OptionalMoveBaseCopyableAny, TupleWasmOpcodeWasmOpcodeSimd128, (), (), (), (), ()>
    for Domain<TupleWasmOpcodeWasmOpcodeSimd128>
{
    #[inline(always)]
    unsafe fn from_value(
        ret: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
        this: *const Self,
        user_value: *const TupleWasmOpcodeWasmOpcodeSimd128,
    ) {
        Domain::<TupleWasmOpcodeWasmOpcodeSimd128>::from_value::<AggregateOfImplWasmOpcodeWasmOpcodeElementOfImpl>(
            ret, this, user_value,
        )
    }
}

impl FromValue<CopyableAny, OptionalMoveBaseCopyableAny, Float32, (), (), (), (), ()> for Domain<Float32> {
    #[inline(always)]
    unsafe fn from_value(
        ret: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
        this: *const Self,
        user_value: *const Float32,
    ) {
        Domain::<Float32>::from_value::<ReversibleMapImplArbitraryFloat32Closure>(ret, this, user_value)
    }
}

impl FromValue<CopyableAny, OptionalMoveBaseCopyableAny, Simd128, (), (), (), (), ()> for Domain<Simd128> {
    #[inline(always)]
    unsafe fn from_value(
        ret: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
        this: *const Self,
        user_value: *const Simd128,
    ) {
        Domain::<Simd128>::from_value::<ReversibleMapImplArbitrarySimdClosure>(ret, this, user_value)
    }
}

impl FromValue<CopyableAny, OptionalMoveBaseCopyableAny, FuzzBinopOp, (), (), (), (), ()> for Domain<FuzzBinopOp> {
    #[inline(always)]
    unsafe fn from_value(
        ret: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
        this: *const Self,
        user_value: *const FuzzBinopOp,
    ) {
        Domain::<FuzzBinopOp>::from_value::<MapImplArbitraryBinopStructureClosure>(ret, this, user_value)
    }
}

impl FromValue<CopyableAny, OptionalMoveBaseCopyableAny, Module, (), (), (), (), ()> for Domain<Module> {
    #[inline(always)]
    unsafe fn from_value(
        ret: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
        this: *const Self,
        user_value: *const Module,
    ) {
        Domain::<Module>::from_value::<AggregateOfImplRecursionGroup>(ret, this, user_value)
    }
}

impl ParseCorpus<CopyableAny, OptionalMoveBaseCopyableAny, (), ()> for Domain<Value> {
    #[inline(always)]
    unsafe fn parse_corpus(
        ret: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        Domain::<Value>::parse_corpus(ret, this, obj)
    }
}

impl<T: Copy> ParseCorpus<CopyableAny, OptionalMoveBaseCopyableAny, (), ()> for Domain<vector<T, allocator<T>>> {
    #[inline(always)]
    unsafe fn parse_corpus(
        ret: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        Domain::<vector<T, allocator<T>>>::parse_corpus(ret, this, obj)
    }
}

impl ParseCorpus<CopyableAny, OptionalMoveBaseCopyableAny, (), ()> for Domain<FlagsPropertyHandlerFlags> {
    #[inline(always)]
    unsafe fn parse_corpus(
        ret: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        Domain::<FlagsPropertyHandlerFlags>::parse_corpus(ret, this, obj)
    }
}

impl ParseCorpus<CopyableAny, OptionalMoveBaseCopyableAny, (), ()> for Domain<FuzzExtMulPairwiseTree> {
    #[inline(always)]
    unsafe fn parse_corpus(
        ret: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        Domain::<FuzzExtMulPairwiseTree>::parse_corpus(ret, this, obj)
    }
}

impl ParseCorpus<CopyableAny, OptionalMoveBaseCopyableAny, (), ()> for Domain<Float32> {
    #[inline(always)]
    unsafe fn parse_corpus(
        ret: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        Domain::<Float32>::parse_corpus_2::<ReversibleMapImplArbitraryFloat32Closure>(ret, this, obj)
    }
}

impl ParseCorpus<CopyableAny, OptionalMoveBaseCopyableAny, (), ()> for Domain<Simd128> {
    #[inline(always)]
    unsafe fn parse_corpus(
        ret: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        Domain::<Simd128>::parse_corpus_2::<ReversibleMapImplArbitrarySimdClosure>(ret, this, obj)
    }
}

impl ParseCorpus<CopyableAny, OptionalMoveBaseCopyableAny, (), ()> for Domain<FuzzBinopOp> {
    #[inline(always)]
    unsafe fn parse_corpus(
        ret: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        Domain::<FuzzBinopOp>::parse_corpus_2::<MapImplArbitraryBinopStructureClosure>(ret, this, obj)
    }
}

impl ParseCorpus<CopyableAny, OptionalMoveBaseCopyableAny, (), ()> for Domain<Module> {
    #[inline(always)]
    unsafe fn parse_corpus(
        ret: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        Domain::<Module>::parse_corpus_2::<AggregateOfImplRecursionGroup>(ret, this, obj)
    }
}

impl SerializeCorpus<CopyableAny, ()> for Domain<Value> {
    #[inline(always)]
    unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, corpus_value: *const CopyableAny) {
        Domain::<Value>::serialize_corpus_2(ret, this, corpus_value)
    }
}

impl<T: Copy> SerializeCorpus<CopyableAny, ()> for Domain<vector<T, allocator<T>>> {
    #[inline(always)]
    unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, corpus_value: *const CopyableAny) {
        Domain::<vector<T, allocator<T>>>::serialize_corpus_2(ret, this, corpus_value)
    }
}

impl SerializeCorpus<CopyableAny, ()> for Domain<FlagsPropertyHandlerFlags> {
    #[inline(always)]
    unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, corpus_value: *const CopyableAny) {
        Domain::<FlagsPropertyHandlerFlags>::serialize_corpus_2(ret, this, corpus_value)
    }
}

impl SerializeCorpus<CopyableAny, ()> for Domain<FuzzExtMulPairwiseTree> {
    #[inline(always)]
    unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, corpus_value: *const CopyableAny) {
        Domain::<FuzzExtMulPairwiseTree>::serialize_corpus_2(ret, this, corpus_value)
    }
}

impl SerializeCorpus<CopyableAny, ()> for Domain<Float32> {
    #[inline(always)]
    unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, corpus_value: *const CopyableAny) {
        Domain::<Float32>::serialize_corpus::<ReversibleMapImplArbitraryFloat32Closure>(ret, this, corpus_value)
    }
}

impl SerializeCorpus<CopyableAny, ()> for Domain<Simd128> {
    #[inline(always)]
    unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, corpus_value: *const CopyableAny) {
        Domain::<Simd128>::serialize_corpus::<ReversibleMapImplArbitrarySimdClosure>(ret, this, corpus_value)
    }
}

impl SerializeCorpus<CopyableAny, ()> for Domain<FuzzBinopOp> {
    #[inline(always)]
    unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, corpus_value: *const CopyableAny) {
        Domain::<FuzzBinopOp>::serialize_corpus::<MapImplArbitraryBinopStructureClosure>(ret, this, corpus_value)
    }
}

impl SerializeCorpus<CopyableAny, ()> for Domain<Module> {
    #[inline(always)]
    unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, corpus_value: *const CopyableAny) {
        Domain::<Module>::serialize_corpus::<AggregateOfImplRecursionGroup>(ret, this, corpus_value)
    }
}

impl ValidateCorpusValue<CopyableAny, (), (), (), (), ()> for Domain<Value> {
    #[inline(always)]
    unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) {
        Domain::<Value>::validate_corpus_value(ret, this, corpus_value)
    }
}

impl<T: Copy> ValidateCorpusValue<CopyableAny, (), (), (), (), ()> for Domain<vector<T, allocator<T>>> {
    #[inline(always)]
    unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) {
        Domain::<vector<T, allocator<T>>>::validate_corpus_value(ret, this, corpus_value)
    }
}

impl ValidateCorpusValue<CopyableAny, (), (), (), (), ()> for Domain<FlagsPropertyHandlerFlags> {
    #[inline(always)]
    unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) {
        Domain::<FlagsPropertyHandlerFlags>::validate_corpus_value(ret, this, corpus_value)
    }
}

impl ValidateCorpusValue<CopyableAny, (), (), (), (), ()> for Domain<FuzzExtMulPairwiseTree> {
    #[inline(always)]
    unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) {
        Domain::<FuzzExtMulPairwiseTree>::validate_corpus_value(ret, this, corpus_value)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>
    ValidateCorpusValue<CopyableAny, W, X, Y, Z, T2> for Domain<tuple_4<T, U, V, bool>>
where
    DomainModel<
        AggregateOfImpl_3<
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
            AggregateOfImpl_3<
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

impl ValidateCorpusValue<CopyableAny, (), (), (), (), ()> for Domain<TupleFloat32_2> {
    #[inline(always)]
    unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) {
        Domain::<TupleFloat32_2>::validate_corpus_value_2::<AggregateOfImplWasmOpcode>(ret, this, corpus_value)
    }
}

impl ValidateCorpusValue<CopyableAny, (), (), (), (), ()> for DomainWasmOpcode {
    #[inline(always)]
    unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) {
        DomainWasmOpcode::validate_corpus_value_2::<AggregateOfImplWasmOpcodeWasmOpcode>(ret, this, corpus_value)
    }
}

impl ValidateCorpusValue<CopyableAny, (), (), (), (), ()> for Domain<TupleWasmOpcodeWasmOpcodeSimd128> {
    #[inline(always)]
    unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) {
        Domain::<TupleWasmOpcodeWasmOpcodeSimd128>::validate_corpus_value_2::<
            AggregateOfImplWasmOpcodeWasmOpcodeElementOfImpl,
        >(ret, this, corpus_value)
    }
}

impl ValidateCorpusValue<CopyableAny, (), (), (), (), ()> for Domain<Float32> {
    #[inline(always)]
    unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) {
        Domain::<Float32>::validate_corpus_value_2::<ReversibleMapImplArbitraryFloat32Closure>(ret, this, corpus_value)
    }
}

impl ValidateCorpusValue<CopyableAny, (), (), (), (), ()> for Domain<Simd128> {
    #[inline(always)]
    unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) {
        Domain::<Simd128>::validate_corpus_value_2::<ReversibleMapImplArbitrarySimdClosure>(ret, this, corpus_value)
    }
}

impl ValidateCorpusValue<CopyableAny, (), (), (), (), ()> for Domain<FuzzBinopOp> {
    #[inline(always)]
    unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) {
        Domain::<FuzzBinopOp>::validate_corpus_value_2::<MapImplArbitraryBinopStructureClosure>(ret, this, corpus_value)
    }
}

impl ValidateCorpusValue<CopyableAny, (), (), (), (), ()> for Domain<Module> {
    #[inline(always)]
    unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) {
        Domain::<Module>::validate_corpus_value_2::<AggregateOfImplRecursionGroup>(ret, this, corpus_value)
    }
}

impl<T: Copy> GetPrinter<GenericPrinter> for Domain<T> {
    #[inline(always)]
    unsafe fn get_printer(this: *const Self) -> GenericPrinter { Domain::<T>::get_printer(this) }
}

impl UpdateMemoryDictionary<CopyableAny> for Domain<Value> {
    #[inline(always)]
    unsafe fn update_memory_dictionary(
        this: *mut Self,
        corpus_value: *const CopyableAny,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        Domain::<Value>::update_memory_dictionary(this, corpus_value, cmp_tables)
    }
}

impl<T: Copy> UpdateMemoryDictionary<CopyableAny> for Domain<vector<T, allocator<T>>> {
    #[inline(always)]
    unsafe fn update_memory_dictionary(
        this: *mut Self,
        corpus_value: *const CopyableAny,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        Domain::<vector<T, allocator<T>>>::update_memory_dictionary(this, corpus_value, cmp_tables)
    }
}

impl UpdateMemoryDictionary<CopyableAny> for Domain<FlagsPropertyHandlerFlags> {
    #[inline(always)]
    unsafe fn update_memory_dictionary(
        this: *mut Self,
        corpus_value: *const CopyableAny,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        Domain::<FlagsPropertyHandlerFlags>::update_memory_dictionary(this, corpus_value, cmp_tables)
    }
}

impl UpdateMemoryDictionary<CopyableAny> for Domain<FuzzExtMulPairwiseTree> {
    #[inline(always)]
    unsafe fn update_memory_dictionary(
        this: *mut Self,
        corpus_value: *const CopyableAny,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        Domain::<FuzzExtMulPairwiseTree>::update_memory_dictionary(this, corpus_value, cmp_tables)
    }
}

impl UpdateMemoryDictionary<CopyableAny> for Domain<Float32> {
    #[inline(always)]
    unsafe fn update_memory_dictionary(
        this: *mut Self,
        corpus_value: *const CopyableAny,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        Domain::<Float32>::update_memory_dictionary_2::<
            ArbitraryFloat32Closure,
            ArbitraryFloat32Closure_2,
            ArbitraryImpl<u32>,
            u32,
        >(this, corpus_value, cmp_tables)
    }
}

impl UpdateMemoryDictionary<CopyableAny> for Domain<Simd128> {
    #[inline(always)]
    unsafe fn update_memory_dictionary(
        this: *mut Self,
        corpus_value: *const CopyableAny,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        Domain::<Simd128>::update_memory_dictionary_2::<
            ArbitrarySimdClosure,
            ArbitrarySimdClosure_2,
            AggregateOfImplI32ArbitraryImplI32,
            array<i32, 4>,
        >(this, corpus_value, cmp_tables)
    }
}

pub trait CountNumberOfFields: Sized {
    unsafe fn count_number_of_fields(this: *mut Self, corpus_value: *mut CopyableAny) -> usize;
}

impl CountNumberOfFields for Domain<Value> {
    #[inline(always)]
    unsafe fn count_number_of_fields(this: *mut Self, corpus_value: *mut CopyableAny) -> usize {
        Domain::<Value>::count_number_of_fields_value(this, corpus_value)
    }
}

impl CountNumberOfFields for Domain<FuzzBinopOp> {
    #[inline(always)]
    unsafe fn count_number_of_fields(this: *mut Self, corpus_value: *mut CopyableAny) -> usize {
        Domain::<FuzzBinopOp>::count_number_of_fields::<MapImplArbitraryBinopStructureClosure>(this, corpus_value)
    }
}

impl CountNumberOfFields for Domain<Module> {
    #[inline(always)]
    unsafe fn count_number_of_fields(this: *mut Self, corpus_value: *mut CopyableAny) -> usize {
        Domain::<Module>::count_number_of_fields::<AggregateOfImplRecursionGroup>(this, corpus_value)
    }
}

pub trait MutateSelectedField: Sized {
    unsafe fn mutate_selected_field(
        this: *mut Self,
        corpus_value: *mut CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize;
}

impl MutateSelectedField for Domain<Value> {
    #[inline(always)]
    unsafe fn mutate_selected_field(
        this: *mut Self,
        corpus_value: *mut CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize {
        Domain::<Value>::mutate_selected_field_value(
            this,
            corpus_value,
            prng,
            metadata,
            only_shrink,
            selected_field_index,
        )
    }
}

impl MutateSelectedField for Domain<FuzzBinopOp> {
    #[inline(always)]
    unsafe fn mutate_selected_field(
        this: *mut Self,
        corpus_value: *mut CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize {
        Domain::<FuzzBinopOp>::mutate_selected_field::<MapImplArbitraryBinopStructureClosure>(
            this,
            corpus_value,
            prng,
            metadata,
            only_shrink,
            selected_field_index,
        )
    }
}

impl MutateSelectedField for Domain<Module> {
    #[inline(always)]
    unsafe fn mutate_selected_field(
        this: *mut Self,
        corpus_value: *mut CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize {
        Domain::<Module>::mutate_selected_field::<AggregateOfImplRecursionGroup>(
            this,
            corpus_value,
            prng,
            metadata,
            only_shrink,
            selected_field_index,
        )
    }
}

/// `UntypedDomain` is the version of the domain interface where the user value
/// type is also type-erased. For now, this only has the minimal interface needed
/// by the FuzzTest runtime.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UntypedDomain {
    /// The wrapped inner domain.
    pub inner: UniquePtrUntypedDomainConcept,
}

impl UntypedDomain {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrUntypedDomainConcept::destroy::<(), (), ()>(&raw mut (*this).inner);
    }

    // No default constructor or move operations to avoid a null state.

    /// Allows implicit conversion from `Domain<ValueType>` to `UntypedDomain`.
    #[inline]
    pub unsafe fn new<ValueType: Copy>(domain: *const Domain<ValueType>) -> Self
    where
        TypedDomainConceptVtable<ValueType>: UntypedClone,
    {
        Self { inner: <TypedDomainConceptVtable<ValueType> as UntypedClone>::untyped_clone((*domain).inner.arrow()) }
    }

    #[inline]
    pub unsafe fn init(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) {
        let object = (*this).inner.arrow();
        ((**(object as *const *const UntypedDomainConceptVtable)).untyped_init)(ret, object, prng);
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        corpus_value: *mut CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        let object = (*this).inner.arrow();
        ((**(object as *const *const UntypedDomainConceptVtable)).untyped_mutate)(
            object,
            corpus_value,
            prng,
            metadata,
            only_shrink,
        );
    }

    #[inline]
    pub unsafe fn get_value(ret: *mut MoveOnlyAny, this: *const Self, corpus_value: *const CopyableAny) {
        let object = (*this).inner.arrow() as *const UntypedDomainConcept;
        ((**(object as *const *const UntypedDomainConceptVtable)).untyped_get_value)(ret, object, corpus_value);
    }

    #[inline]
    pub unsafe fn parse_corpus(
        ret: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        let object = (*this).inner.arrow() as *const UntypedDomainConcept;
        ((**(object as *const *const UntypedDomainConceptVtable)).untyped_parse_corpus)(ret, object, obj);
    }

    #[inline]
    pub unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, corpus_value: *const CopyableAny) {
        let object = (*this).inner.arrow() as *const UntypedDomainConcept;
        ((**(object as *const *const UntypedDomainConceptVtable)).untyped_serialize_corpus)(ret, object, corpus_value);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) {
        let object = (*this).inner.arrow() as *const UntypedDomainConcept;
        ((**(object as *const *const UntypedDomainConceptVtable)).untyped_validate_corpus_value)(
            ret,
            object,
            corpus_value,
        );
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> GenericPrinter { GenericPrinter { domain: (*this).inner.deref() } }

    #[inline]
    pub unsafe fn update_memory_dictionary(
        this: *mut Self,
        corpus_value: *const CopyableAny,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        let object = (*this).inner.arrow();
        ((**(object as *const *const UntypedDomainConceptVtable)).untyped_update_memory_dictionary)(
            object,
            corpus_value,
            cmp_tables,
        );
    }
}
