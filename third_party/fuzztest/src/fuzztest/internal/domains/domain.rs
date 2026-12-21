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

use std::marker::PhantomData;
use crate::lib::absl::functional::function_ref::FunctionRef;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::strings::str_format::FormatRawSink;
use crate::lib::json::value::Value;
use crate::lib::list::list;
use crate::lib::memory::{
    Construct, ConstructCopy, UniquePtrValueTypedDomainConcept, allocator, default_delete, make_unique,
    make_unique_move, unique_ptr,
};
use crate::lib::optional::OptionalCopyableAny;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{
    TupleI32I32U8, TupleI32I32U8Allocator, TupleList, TupleSimd128ArraySimd128, TupleStringBasicStringFlagsU16,
    TupleStringBasicStringFlagsU8, TupleWasmOpcodeBoolSimd128, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
    TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeWasmOpcodeSimd128, tuple, tuple_1_2, tuple_4,
};
use crate::lib::variant::VariantVariant;
use crate::lib::vector::vector;
use crate::src::base::flags::Flags;
use crate::src::common::simd128::Simd128;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::unittests::copies::lib::tuple::{
    TupleI32Set, TupleI32VectorI32, TupleModule, TupleModuleGraphSpec, TupleStringBasicStringI8,
    TupleStringBasicStringString, TupleWasmOpcode,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplWasmOpcodeElementOfImplSimd128, AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
};
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{FuzzBinopOp, FuzzExtMulPairwiseTree};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::Module;
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::abseil_cpp::absl::status::statusor::StatusOr;
use crate::third_party::fuzztest::src::fuzztest::domain_core::Ctor;
use crate::third_party::fuzztest::src::fuzztest::internal::any::{CopyableAny, MoveOnlyAny, TypeId};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImpl3, AggregateOfImpl4, AggregateOfImplFloat32, AggregateOfImplI32, AggregateOfImplI32Set,
    AggregateOfImplI32Vector, AggregateOfImplModule, AggregateOfImplModuleGraphSpec, AggregateOfImplRecursionGroup,
    AggregateOfImplStringStringSequenceContainerOfImpl, AggregateOfImplValidateCorpusValueClosure,
    AggregateOfImplWasmOpcode, InitWithTraversalCtxDomain, MutateMut, RequireCustomCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::ArbitraryImplBool;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    CountNumberOfFields, Destroy, FromValue, GetValue, Init_2, MutateSelectedField, ParseCorpus, SerializeCorpus,
    ValidateCorpusValueCopyableAnyCopyableAny,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::DomainBase;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::{
    DomainModel, TypedDomainConcept, UntypedDomainConcept,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImplI32InRangeImpl, ReversibleMapImpl, ReversibleMapImplArbitraryFloat32Closure,
    ReversibleMapImplArbitrarySimdClosure,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::traversal_context::InitTraversalContext;
use crate::third_party::fuzztest::src::fuzztest::internal::meta::CallWith3Values_2;
use crate::third_party::fuzztest::src::fuzztest::internal::printer::PrintMode;
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::TablesOfRecentCompares;
use rt::{Place as _, Ptr, Text as _};

// IWYU pragma: private, include "fuzztest/fuzztest.h"
// IWYU pragma: friend fuzztest/.*

/// Generic printer used by `Domain<T>` and `UntypedDomain` that delegates
/// printing to the actual printers through `UntypedDomainConcept`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericPrinter {
    pub domain: Ptr<UntypedDomainConcept>,
}

impl GenericPrinter {
    #[inline]
    pub unsafe fn print_corpus_value(&self, val: Ptr<CopyableAny>, out: FormatRawSink, mode: PrintMode) {
        self.domain.untyped_print_corpus_value(val, out, mode);
    }

    #[inline]
    pub unsafe fn print_formatted_aggregate_value(
        &self,
        val: Ptr<CopyableAny>,
        out: FormatRawSink,
        mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) {
        self.domain.untyped_print_formatted_aggregate_value(val, out, mode, prefix, suffix, element_formatter);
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
    pub inner: unique_ptr<TypedDomainConcept<T>, default_delete<TypedDomainConcept<T>>>,
    pub _of: PhantomData<T>,
}

impl<T: Copy> Domain<T> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.inner.destroy::<unique_ptr<TypedDomainConcept<T>, default_delete<TypedDomainConcept<T>>>, unsafe fn(*mut T, *mut TypedDomainConcept<T>, BitGenRef), unsafe fn(*mut T, *const TypedDomainConcept<T>, *const CopyableAny), unique_ptr<TypedDomainConcept<T>, default_delete<TypedDomainConcept<T>>>>();
    }

    #[inline]
    pub unsafe fn destroy_2(&self) {
        self.inner.destroy::<unique_ptr<TypedDomainConcept<T>, default_delete<TypedDomainConcept<T>>>, unsafe fn(*mut TypedDomainConcept<T>, BitGenRef) -> T, unsafe fn(*const TypedDomainConcept<T>, *const CopyableAny) -> T, unique_ptr<TypedDomainConcept<T>, default_delete<TypedDomainConcept<T>>>>();
    }

    #[inline]
    pub unsafe fn new<Inner: Copy, CorpusType: Copy>(
        inner: Ptr<
            DomainBase<Inner, T, CorpusType, vector<CorpusType, allocator<CorpusType>>, vector<T, allocator<T>>>,
        >,
    ) -> Self
    where
        unique_ptr<DomainModel<Inner, T>, default_delete<DomainModel<Inner, T>>>: rt::Destroy,
        DomainModel<Inner, T>: Construct<Inner>,
    {
        Self {
            inner: {
                unique_ptr::<TypedDomainConcept<T>, default_delete<TypedDomainConcept<T>>>::from_unique_ptr(Ptr::to(
                    &mut rt::scoped(make_unique_move::<Inner, T>(inner.cast())).0,
                ))
            },
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn construct_copy<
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
    >(
        &self,
        other: Ptr<Self>,
    ) where
        Self: Assign<U, V, W, X, Y, Z, T2_3, T2_4, T2_5, T2_6>,
    {
        self.m().inner = unique_ptr::<TypedDomainConcept<T>, default_delete<TypedDomainConcept<T>>>::new();
        <Self as Assign<U, V, W, X, Y, Z, T2_3, T2_4, T2_5, T2_6>>::assign(self, other);
    }

    #[inline]
    pub unsafe fn assign_2<U: Copy, V: Copy>(&self, other: Ptr<Self>) -> Ptr<Self>
    where
        unique_ptr<TypedDomainConcept<T>, default_delete<TypedDomainConcept<T>>>: rt::Destroy,
    {
        self.inner.assign_move::<unique_ptr<TypedDomainConcept<T>, default_delete<TypedDomainConcept<T>>>, U, V>(
            Ptr::to(
                &mut rt::scoped(
                    other
                        .inner
                        .typed_clone::<unique_ptr<TypedDomainConcept<T>, default_delete<TypedDomainConcept<T>>>, U, V>(
                        ),
                )
                .0,
            ),
        );
        self.p()
    }

    #[inline]
    pub unsafe fn assign<U: Copy, V: Copy, W: Copy>(&self, other: Ptr<Self>) -> Ptr<Self>
    where
        unique_ptr<DomainModel<U, T>, default_delete<DomainModel<U, T>>>: rt::Destroy,
        unique_ptr<TypedDomainConcept<T>, default_delete<TypedDomainConcept<T>>>: rt::Destroy,
        DomainModel<U, T>: ConstructCopy,
    {
        self.inner.assign_move::<unique_ptr<TypedDomainConcept<T>, default_delete<TypedDomainConcept<T>>>, V, W>(
            Ptr::to(&mut rt::scoped(other.inner.arrow().cast::<DomainModel<U, T>>().typed_clone()).0),
        );
        self.p()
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
    pub unsafe fn init(&self, ret: Ptr<CopyableAny>, prng: BitGenRef) { self.inner.untyped_init(ret, prng); }

    #[inline]
    pub unsafe fn init_2<U: Copy>(&self, ret: Ptr<CopyableAny>, prng: BitGenRef)
    where
        DomainModel<U, T>: UntypedInit,
    {
        <DomainModel<U, T> as UntypedInit>::untyped_init(&self.inner.arrow().cast::<DomainModel<U, T>>(), ret, prng);
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx_2(
        &self,
        ret: Ptr<StatusOr<CopyableAny>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<Self>>,
    ) {
        let a = self.inner.arrow().cast::<UntypedDomainConcept>();
        rt::object!(
            InitTraversalContext<UntypedDomainConcept>,
            t = InitTraversalContext::<UntypedDomainConcept>::passthrough::<Domain<T>>(ctx)
        );
        a.untyped_init_with_traversal_ctx(ret, prng, t);
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx<U: Copy>(
        &self,
        ret: Ptr<StatusOr<CopyableAny>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<Self>>,
    ) where
        DomainModel<U, T>: UntypedInitWithTraversalCtx,
    {
        let a = self.inner.arrow().cast::<UntypedDomainConcept>();
        rt::object!(
            InitTraversalContext<UntypedDomainConcept>,
            t = InitTraversalContext::<UntypedDomainConcept>::passthrough::<Domain<T>>(ctx)
        );
        <DomainModel<U, T> as UntypedInitWithTraversalCtx>::untyped_init_with_traversal_ctx(
            &a.cast::<DomainModel<U, T>>(),
            ret,
            prng,
            t,
        );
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
        &self,
        val: Ptr<CopyableAny>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
    ) {
        self.inner.untyped_mutate(val, prng, metadata, only_shrink);
    }

    #[inline]
    pub unsafe fn mutate_2<U: Copy, V: Copy>(
        &self,
        val: Ptr<CopyableAny>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
    ) where
        DomainModel<U, T>: UntypedMutate<V>,
    {
        <DomainModel<U, T> as UntypedMutate<V>>::untyped_mutate(
            &self.inner.arrow().cast::<DomainModel<U, T>>(),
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
    pub unsafe fn get_value_copyable_any(&self, ret: Ptr<T>, corpus_value: Ptr<CopyableAny>) {
        self.inner.typed_get_value_2(ret, corpus_value);
    }

    #[inline]
    pub unsafe fn get_value_copyable_any_2(&self, corpus_value: Ptr<CopyableAny>) -> T {
        self.inner
            .typed_get_value::<unique_ptr<TypedDomainConcept<T>, default_delete<TypedDomainConcept<T>>>>(corpus_value)
    }

    #[inline]
    pub unsafe fn get_value<U: Copy>(&self, corpus_value: Ptr<CopyableAny>) -> T
    where
        DomainModel<U, T>: TypedGetValue<T>,
    {
        <DomainModel<U, T> as TypedGetValue<T>>::typed_get_value(
            &self.inner.arrow().cast::<DomainModel<U, T>>(),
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
    pub unsafe fn from_value_2<U: Copy, V: Copy>(&self, ret: Ptr<OptionalCopyableAny>, user_value: Ptr<T>) {
        self.inner.typed_from_value::<U, V>(ret, user_value);
    }

    #[inline]
    pub unsafe fn from_value<U: Copy>(&self, ret: Ptr<OptionalCopyableAny>, user_value: Ptr<T>)
    where
        DomainModel<U, T>: TypedFromValue<T>,
    {
        <DomainModel<U, T> as TypedFromValue<T>>::typed_from_value(
            &self.inner.arrow().cast::<DomainModel<U, T>>(),
            ret,
            user_value,
        );
    }

    /// Turns an `IRObject` value `obj` into corpus value **without validation**.
    ///
    /// Validation must be done with `ValidateCorpusValue()` after parsing.
    ///
    /// TODO(lszekeres): Return StatusOr<corpus_type>.
    #[inline]
    pub unsafe fn parse_corpus(&self, ret: Ptr<OptionalCopyableAny>, obj: Ptr<IRObject>) {
        self.inner.untyped_parse_corpus(ret, obj);
    }

    #[inline]
    pub unsafe fn parse_corpus_2<U: Copy>(&self, ret: Ptr<OptionalCopyableAny>, obj: Ptr<IRObject>)
    where
        DomainModel<U, T>: UntypedParseCorpus,
    {
        <DomainModel<U, T> as UntypedParseCorpus>::untyped_parse_corpus(
            &self.inner.arrow().cast::<DomainModel<U, T>>(),
            ret,
            obj,
        );
    }

    /// Turns `corpus_value` to an `IRObject`.
    #[inline]
    pub unsafe fn serialize_corpus_2(&self, ret: Ptr<IRObject>, corpus_value: Ptr<CopyableAny>) {
        self.inner.untyped_serialize_corpus(ret, corpus_value);
    }

    #[inline]
    pub unsafe fn serialize_corpus<U: Copy>(&self, ret: Ptr<IRObject>, corpus_value: Ptr<CopyableAny>)
    where
        DomainModel<U, T>: UntypedSerializeCorpus,
    {
        <DomainModel<U, T> as UntypedSerializeCorpus>::untyped_serialize_corpus(
            &self.inner.arrow().cast::<DomainModel<U, T>>(),
            ret,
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
    pub unsafe fn validate_corpus_value_2(&self, ret: Ptr<Status>, corpus_value: Ptr<CopyableAny>) {
        self.inner.untyped_validate_corpus_value(ret, corpus_value);
    }

    #[inline]
    pub unsafe fn validate_corpus_value<U: Copy>(&self, ret: Ptr<Status>, corpus_value: Ptr<CopyableAny>)
    where
        DomainModel<U, T>: UntypedValidateCorpusValue,
    {
        <DomainModel<U, T> as UntypedValidateCorpusValue>::untyped_validate_corpus_value(
            &self.inner.arrow().cast::<DomainModel<U, T>>(),
            ret,
            corpus_value,
        );
    }

    /// Returns the printer to be used to print values.
    #[inline]
    pub unsafe fn get_printer(&self) -> GenericPrinter { GenericPrinter { domain: self.inner.deref().cast() } }

    /// Try to update the dynamic memory dictionary.
    /// If it propagates to a domain that's compatible with dynamic
    /// dictionary, it will try to match and save dictionary entries from
    /// dynamic data collected by SanCov.
    ///
    /// TODO(b/303324603): Using an extension mechanism, expose this method in
    /// the interface only for user value types `T` for which it makes sense.
    #[inline]
    pub unsafe fn update_memory_dictionary_2(
        &self,
        corpus_value: Ptr<CopyableAny>,
        cmp_tables: Ptr<TablesOfRecentCompares>,
    ) {
        self.inner.untyped_update_memory_dictionary(corpus_value, cmp_tables);
    }

    #[inline]
    pub unsafe fn update_memory_dictionary<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        &self,
        corpus_value: Ptr<CopyableAny>,
        cmp_tables: Ptr<TablesOfRecentCompares>,
    ) where
        X: TypeId,
    {
        self.inner
            .arrow()
            .cast::<DomainModel<ReversibleMapImpl<U, V, W, T, X, Y>, T>>()
            .untyped_update_memory_dictionary::<X, vector<X, allocator<X>>, vector<T, allocator<T>>>(
                corpus_value,
                cmp_tables,
            );
    }

    /// Return the field counts of `corpus_value` if `corpus_value` is
    /// a `ProtobufDomainImpl::corpus_type`. Otherwise propagate it
    /// to inner domains and returns the sum of inner results. The corpus value is
    /// taken as mutable reference to allow memoization.
    ///
    /// TODO(b/303324603): Using an extension mechanism, expose this method in
    /// the interface only for user value types `T` for which it makes sense.
    #[inline]
    pub unsafe fn count_number_of_fields<U: Copy, V: Copy>(&self, corpus_value: Ptr<CopyableAny>) -> usize
    where
        V: TypeId,
    {
        self.inner
            .arrow()
            .cast::<DomainModel<U, T>>()
            .untyped_count_number_of_fields::<V, vector<V, allocator<V>>, vector<T, allocator<T>>>(corpus_value)
    }

    /// Mutate the selected protobuf field using `selected_field_index`.
    /// Return value is the same as CountNumberOfFields.
    ///
    /// TODO(b/303324603): Using an extension mechanism, expose this method in
    /// the interface only for user value types `T` for which it makes sense.
    #[inline]
    pub unsafe fn mutate_selected_field<U: Copy, V: Copy>(
        &self,
        corpus_value: Ptr<CopyableAny>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize
    where
        V: TypeId,
    {
        self.inner
            .arrow()
            .cast::<DomainModel<U, T>>()
            .untyped_mutate_selected_field::<V, vector<V, allocator<V>>, vector<T, allocator<T>>>(
                corpus_value,
                prng,
                metadata,
                only_shrink,
                selected_field_index,
            )
    }
}

rt::forward!(Domain<Value> as Destroy: destroy(&self) = Self::destroy);
rt::forward!(Domain<TupleI32I32U8Allocator> as Destroy: destroy(&self) = Self::destroy);

impl<T: Copy, U: Copy, V: Copy> Destroy for Domain<tuple<T, U, vector<V, allocator<V>>>> {
    #[inline(always)]
    unsafe fn destroy(&self) { Domain::<tuple<T, U, vector<V, allocator<V>>>>::destroy(self) }
}

rt::forward!(Domain<TupleI32Set> as Destroy: destroy(&self) = Self::destroy);
rt::forward!(Domain<TupleStringBasicStringString> as Destroy: destroy(&self) = Self::destroy);
rt::forward!(Domain<TupleStringBasicStringI8> as Destroy: destroy(&self) = Self::destroy);
rt::forward!(Domain<TupleI32VectorI32> as Destroy: destroy(&self) = Self::destroy);
rt::forward!(Domain<TupleModule> as Destroy: destroy(&self) = Self::destroy);
rt::forward!(Domain<TupleModuleGraphSpec> as Destroy: destroy(&self) = Self::destroy);
rt::forward!(Domain<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp> as Destroy: destroy(&self) = Self::destroy);

impl<T: Copy> Destroy for Domain<vector<T, allocator<T>>> {
    #[inline(always)]
    unsafe fn destroy(&self) { Domain::<vector<T, allocator<T>>>::destroy(self) }
}

rt::forward!(Domain<Module> as Destroy: destroy(&self) = Self::destroy);
rt::forward!(Domain<tuple_1_2> as Destroy: destroy(&self) = Self::destroy_2);

impl<T: Copy, U: Copy> Destroy for Domain<tuple_4<T, U, i32, bool>> {
    #[inline(always)]
    unsafe fn destroy(&self) { Domain::<tuple_4<T, U, i32, bool>>::destroy_2(self) }
}

rt::forward!(Domain<tuple<WasmOpcode, Float32, Float32>> as Destroy: destroy(&self) = Self::destroy_2);
rt::forward!(Domain<TupleWasmOpcode> as Destroy: destroy(&self) = Self::destroy_2);
rt::forward!(Domain<TupleWasmOpcodeSimd128Simd128> as Destroy: destroy(&self) = Self::destroy_2);
rt::forward!(Domain<TupleWasmOpcodeWasmOpcodeSimd128> as Destroy: destroy(&self) = Self::destroy_2);
rt::forward!(Domain<Flags<i32, i32, i32>> as Destroy: destroy(&self) = Self::destroy_2);
rt::forward!(Domain<Float32> as Destroy: destroy(&self) = Self::destroy_2);
rt::forward!(Domain<Simd128> as Destroy: destroy(&self) = Self::destroy_2);
rt::forward!(Domain<FuzzBinopOp> as Destroy: destroy(&self) = Self::destroy_2);
rt::forward!(Domain<FuzzExtMulPairwiseTree> as Destroy: destroy(&self) = Self::destroy_2);

impl Domain<Value> {
    #[inline]
    pub unsafe fn new_2<Inner: Copy, CorpusType: Copy>(inner: Ptr<DomainBase<Inner, Value, CorpusType>>) -> Self
    where
        unique_ptr<DomainModel<Inner, Value>, default_delete<DomainModel<Inner, Value>>>: rt::Destroy,
        DomainModel<Inner, Value>: New<Inner>,
    {
        Self {
            inner: {
                UniquePtrValueTypedDomainConcept::from_unique_ptr(Ptr::to(
                    &mut rt::scoped(make_unique::<
                        _,
                        unique_ptr<DomainModel<Inner, Value>, default_delete<DomainModel<Inner, Value>>>,
                    >(<DomainModel<Inner, Value> as New<Inner>>::new(
                        inner.cast(),
                    )))
                    .0,
                ))
            },
            _of: PhantomData,
        }
    }
}

impl Domain<Module> {
    #[inline]
    pub unsafe fn get_value_module(&self, ret: Ptr<Module>, corpus_value: Ptr<CopyableAny>) {
        self.inner
            .arrow()
            .cast::<DomainModel<AggregateOfImplRecursionGroup, Module>>()
            .typed_get_value_copyable_any(ret, corpus_value);
    }
}

impl Domain<Value> {
    #[inline]
    pub unsafe fn count_number_of_fields_value(&self, corpus_value: Ptr<CopyableAny>) -> usize {
        self.inner.arrow().untyped_count_number_of_fields(corpus_value)
    }

    #[inline]
    pub unsafe fn mutate_selected_field_value(
        &self,
        corpus_value: Ptr<CopyableAny>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize {
        self.inner.arrow().untyped_mutate_selected_field(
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
    unsafe fn destroy(this: *mut Domain<Value>) { Domain::<Value>::destroy(&*this) }
}

impl rt::Destroy for Domain<TupleI32I32U8Allocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<TupleI32I32U8Allocator>) { Domain::<TupleI32I32U8Allocator>::destroy(&*this) }
}

impl rt::Destroy for Domain<TupleI32I32U8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<TupleI32I32U8>) { Domain::<TupleI32I32U8>::destroy(&*this) }
}

impl rt::Destroy for Domain<tuple_1_2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<tuple_1_2>) { Domain::<tuple_1_2>::destroy_2(&*this) }
}

impl rt::Destroy for Domain<TupleSimd128ArraySimd128> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<TupleSimd128ArraySimd128>) {
        Domain::<TupleSimd128ArraySimd128>::destroy_2(&*this)
    }
}

impl rt::Destroy for Domain<TupleI32Set> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<TupleI32Set>) { Domain::<TupleI32Set>::destroy(&*this) }
}

impl rt::Destroy for Domain<TupleStringBasicStringString> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<TupleStringBasicStringString>) {
        Domain::<TupleStringBasicStringString>::destroy(&*this)
    }
}

impl rt::Destroy for Domain<TupleStringBasicStringFlagsU8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<TupleStringBasicStringFlagsU8>) {
        Domain::<TupleStringBasicStringFlagsU8>::destroy(&*this)
    }
}

impl rt::Destroy for Domain<TupleStringBasicStringFlagsU16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<TupleStringBasicStringFlagsU16>) {
        Domain::<TupleStringBasicStringFlagsU16>::destroy(&*this)
    }
}

impl rt::Destroy for Domain<TupleStringBasicStringI8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<TupleStringBasicStringI8>) {
        Domain::<TupleStringBasicStringI8>::destroy(&*this)
    }
}

impl rt::Destroy for Domain<TupleI32VectorI32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<TupleI32VectorI32>) { Domain::<TupleI32VectorI32>::destroy(&*this) }
}

impl rt::Destroy for Domain<TupleModule> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<TupleModule>) { Domain::<TupleModule>::destroy(&*this) }
}

impl rt::Destroy for Domain<TupleModuleGraphSpec> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<TupleModuleGraphSpec>) { Domain::<TupleModuleGraphSpec>::destroy(&*this) }
}

impl rt::Destroy for Domain<TupleWasmOpcodeBoolSimd128> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<TupleWasmOpcodeBoolSimd128>) {
        Domain::<TupleWasmOpcodeBoolSimd128>::destroy_2(&*this)
    }
}

impl rt::Destroy for Domain<tuple<WasmOpcode, Float32, Float32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<tuple<WasmOpcode, Float32, Float32>>) {
        Domain::<tuple<WasmOpcode, Float32, Float32>>::destroy_2(&*this)
    }
}

impl rt::Destroy for Domain<TupleWasmOpcode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<TupleWasmOpcode>) { Domain::<TupleWasmOpcode>::destroy_2(&*this) }
}

impl rt::Destroy for Domain<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>) {
        Domain::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::destroy(&*this)
    }
}

impl rt::Destroy for Domain<TupleWasmOpcodeSimd128Simd128> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<TupleWasmOpcodeSimd128Simd128>) {
        Domain::<TupleWasmOpcodeSimd128Simd128>::destroy_2(&*this)
    }
}

impl rt::Destroy for Domain<TupleWasmOpcodeWasmOpcodeSimd128> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<TupleWasmOpcodeWasmOpcodeSimd128>) {
        Domain::<TupleWasmOpcodeWasmOpcodeSimd128>::destroy_2(&*this)
    }
}

impl rt::Destroy for Domain<vector<u8, allocator<u8>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<vector<u8, allocator<u8>>>) {
        Domain::<vector<u8, allocator<u8>>>::destroy(&*this)
    }
}

impl rt::Destroy for Domain<vector<u16, allocator<u16>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<vector<u16, allocator<u16>>>) {
        Domain::<vector<u16, allocator<u16>>>::destroy(&*this)
    }
}

impl rt::Destroy for Domain<vector<FuzzBinopOp, allocator<FuzzBinopOp>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>) {
        Domain::<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>::destroy(&*this)
    }
}

impl rt::Destroy for Domain<Flags<i32, i32, i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<Flags<i32, i32, i32>>) { Domain::<Flags<i32, i32, i32>>::destroy_2(&*this) }
}

impl rt::Destroy for Domain<Float32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<Float32>) { Domain::<Float32>::destroy_2(&*this) }
}

impl rt::Destroy for Domain<Simd128> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<Simd128>) { Domain::<Simd128>::destroy_2(&*this) }
}

impl rt::Destroy for Domain<FuzzBinopOp> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<FuzzBinopOp>) { Domain::<FuzzBinopOp>::destroy_2(&*this) }
}

impl rt::Destroy for Domain<FuzzExtMulPairwiseTree> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<FuzzExtMulPairwiseTree>) { Domain::<FuzzExtMulPairwiseTree>::destroy_2(&*this) }
}

impl rt::Destroy for Domain<Module> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<Module>) { Domain::<Module>::destroy(&*this) }
}

pub trait New<D>: Sized {
    unsafe fn new(domain: Ptr<D>) -> Self;
}

pub trait Assign<T, U, V, W, X, Y, Z, T2, T2_2, T2_3>: Sized {
    unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self>;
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
> Ctor<U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6> for Domain<T>
where
    Self: Assign<U, V, W, X, Y, Z, T2_3, T2_4, T2_5, T2_6>,
{
    #[inline(always)]
    unsafe fn ctor(&self, other: Ptr<Domain<T>>) {
        Domain::<T>::construct_copy::<U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6>(self, other)
    }
}

rt::forward!(Domain<Value> as Assign<(), (), (), (), (), (), (), (), (), ()>: assign(&self, other: Ptr<Domain<Value>>) -> Ptr<Domain<Value>> = Self::assign_2::<unsafe fn(*mut Value, *mut TypedDomainConcept<Value>, BitGenRef), unsafe fn(*mut Value, *const TypedDomainConcept<Value>, *const CopyableAny)>);
rt::forward!(Domain<TupleStringBasicStringI8> as Assign<(), (), (), (), (), (), (), (), (), ()>: assign(&self, other: Ptr<Domain<TupleStringBasicStringI8>>) -> Ptr<Domain<TupleStringBasicStringI8>> = Self::assign_2::<unsafe fn(*mut TupleStringBasicStringI8, *mut TypedDomainConcept<TupleStringBasicStringI8>, BitGenRef), unsafe fn(*mut TupleStringBasicStringI8, *const TypedDomainConcept<TupleStringBasicStringI8>, *const CopyableAny)>);

impl<T: Copy> Assign<(), (), (), (), (), (), (), (), (), ()> for Domain<vector<T, allocator<T>>>
where
    unique_ptr<
        TypedDomainConcept<vector<T, allocator<T>>>,
        default_delete<TypedDomainConcept<vector<T, allocator<T>>>>,
    >: rt::Destroy,
{
    #[inline(always)]
    unsafe fn assign(&self, other: Ptr<Domain<vector<T, allocator<T>>>>) -> Ptr<Domain<vector<T, allocator<T>>>> {
        Domain::<vector<T, allocator<T>>>::assign_2::<
            unsafe fn(*mut vector<T, allocator<T>>, *mut TypedDomainConcept<vector<T, allocator<T>>>, BitGenRef),
            unsafe fn(
                *mut vector<T, allocator<T>>,
                *const TypedDomainConcept<vector<T, allocator<T>>>,
                *const CopyableAny,
            ),
        >(self, other)
    }
}

rt::forward!(Domain<Flags<i32, i32, i32>> as Assign<(), (), (), (), (), (), (), (), (), ()>: assign(&self, other: Ptr<Domain<Flags<i32, i32, i32>>>) -> Ptr<Domain<Flags<i32, i32, i32>>> = Self::assign_2::<unsafe fn(*mut TypedDomainConcept<Flags<i32, i32, i32>>, BitGenRef) -> Flags<i32, i32, i32>, unsafe fn(*const TypedDomainConcept<Flags<i32, i32, i32>>, *const CopyableAny) -> Flags<i32, i32, i32>>);
rt::forward!(Domain<FuzzExtMulPairwiseTree> as Assign<(), (), (), (), (), (), (), (), (), ()>: assign(&self, other: Ptr<Domain<FuzzExtMulPairwiseTree>>) -> Ptr<Domain<FuzzExtMulPairwiseTree>> = Self::assign_2::<unsafe fn(*mut TypedDomainConcept<FuzzExtMulPairwiseTree>, BitGenRef) -> FuzzExtMulPairwiseTree, unsafe fn(*const TypedDomainConcept<FuzzExtMulPairwiseTree>, *const CopyableAny) -> FuzzExtMulPairwiseTree>);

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
> Assign<X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6, T2_7> for Domain<tuple_4<T, U, V, W>>
where
    unique_ptr<
        DomainModel<
            AggregateOfImpl4<
                tuple_4<T, U, V, W>,
                { RequireCustomCorpusType::No as i32 },
                X,
                Y,
                Z,
                T2,
                tuple_4<T2_2, T2_3, T2_4, T2_5>,
            >,
            tuple_4<T, U, V, W>,
        >,
        default_delete<
            DomainModel<
                AggregateOfImpl4<
                    tuple_4<T, U, V, W>,
                    { RequireCustomCorpusType::No as i32 },
                    X,
                    Y,
                    Z,
                    T2,
                    tuple_4<T2_2, T2_3, T2_4, T2_5>,
                >,
                tuple_4<T, U, V, W>,
            >,
        >,
    >: rt::Destroy,
    unique_ptr<TypedDomainConcept<tuple_4<T, U, V, W>>, default_delete<TypedDomainConcept<tuple_4<T, U, V, W>>>>:
        rt::Destroy,
    DomainModel<
        AggregateOfImpl4<
            tuple_4<T, U, V, W>,
            { RequireCustomCorpusType::No as i32 },
            X,
            Y,
            Z,
            T2,
            tuple_4<T2_2, T2_3, T2_4, T2_5>,
        >,
        tuple_4<T, U, V, W>,
    >: ConstructCopy,
{
    #[inline(always)]
    unsafe fn assign(&self, other: Ptr<Domain<tuple_4<T, U, V, W>>>) -> Ptr<Domain<tuple_4<T, U, V, W>>> {
        Domain::<tuple_4<T, U, V, W>>::assign::<
            AggregateOfImpl4<
                tuple_4<T, U, V, W>,
                { RequireCustomCorpusType::No as i32 },
                X,
                Y,
                Z,
                T2,
                tuple_4<T2_2, T2_3, T2_4, T2_5>,
            >,
            T2_6,
            T2_7,
        >(self, other)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy, T2_3: Copy, T2_4: Copy>
    Assign<W, X, Y, Z, T2, T2_2, T2_3, T2_4, (), ()> for Domain<tuple<T, U, V>>
where
    unique_ptr<
        DomainModel<
            AggregateOfImpl3<tuple<T, U, V>, { RequireCustomCorpusType::No as i32 }, W, X, Y, Z, T2, T2_2>,
            tuple<T, U, V>,
        >,
        default_delete<
            DomainModel<
                AggregateOfImpl3<tuple<T, U, V>, { RequireCustomCorpusType::No as i32 }, W, X, Y, Z, T2, T2_2>,
                tuple<T, U, V>,
            >,
        >,
    >: rt::Destroy,
    unique_ptr<TypedDomainConcept<tuple<T, U, V>>, default_delete<TypedDomainConcept<tuple<T, U, V>>>>: rt::Destroy,
    DomainModel<
        AggregateOfImpl3<tuple<T, U, V>, { RequireCustomCorpusType::No as i32 }, W, X, Y, Z, T2, T2_2>,
        tuple<T, U, V>,
    >: ConstructCopy,
{
    #[inline(always)]
    unsafe fn assign(&self, other: Ptr<Domain<tuple<T, U, V>>>) -> Ptr<Domain<tuple<T, U, V>>> {
        Domain::<tuple<T, U, V>>::assign::<
            AggregateOfImpl3<tuple<T, U, V>, { RequireCustomCorpusType::No as i32 }, W, X, Y, Z, T2, T2_2>,
            T2_3,
            T2_4,
        >(self, other)
    }
}

rt::forward!(Domain<tuple_1_2> as Assign<(), (), (), (), (), (), (), (), (), ()>: assign(&self, other: Ptr<Domain<tuple_1_2>>) -> Ptr<Domain<tuple_1_2>> = Self::assign::<AggregateOfImplI32, unsafe fn(*mut TypedDomainConcept<tuple_1_2>, BitGenRef) -> tuple_1_2, unsafe fn(*const TypedDomainConcept<tuple_1_2>, *const CopyableAny) -> tuple_1_2>);
rt::forward!(Domain<TupleI32Set> as Assign<(), (), (), (), (), (), (), (), (), ()>: assign(&self, other: Ptr<Domain<TupleI32Set>>) -> Ptr<Domain<TupleI32Set>> = Self::assign::<AggregateOfImplI32Set, unsafe fn(*mut TupleI32Set, *mut TypedDomainConcept<TupleI32Set>, BitGenRef), unsafe fn(*mut TupleI32Set, *const TypedDomainConcept<TupleI32Set>, *const CopyableAny)>);
rt::forward!(Domain<TupleStringBasicStringString> as Assign<(), (), (), (), (), (), (), (), (), ()>: assign(&self, other: Ptr<Domain<TupleStringBasicStringString>>) -> Ptr<Domain<TupleStringBasicStringString>> = Self::assign::<AggregateOfImplStringStringSequenceContainerOfImpl, unsafe fn(*mut TupleStringBasicStringString, *mut TypedDomainConcept<TupleStringBasicStringString>, BitGenRef), unsafe fn(*mut TupleStringBasicStringString, *const TypedDomainConcept<TupleStringBasicStringString>, *const CopyableAny)>);
rt::forward!(Domain<TupleI32VectorI32> as Assign<(), (), (), (), (), (), (), (), (), ()>: assign(&self, other: Ptr<Domain<TupleI32VectorI32>>) -> Ptr<Domain<TupleI32VectorI32>> = Self::assign::<AggregateOfImplI32Vector, unsafe fn(*mut TupleI32VectorI32, *mut TypedDomainConcept<TupleI32VectorI32>, BitGenRef), unsafe fn(*mut TupleI32VectorI32, *const TypedDomainConcept<TupleI32VectorI32>, *const CopyableAny)>);
rt::forward!(Domain<TupleModule> as Assign<(), (), (), (), (), (), (), (), (), ()>: assign(&self, other: Ptr<Domain<TupleModule>>) -> Ptr<Domain<TupleModule>> = Self::assign::<AggregateOfImplModule, unsafe fn(*mut TupleModule, *mut TypedDomainConcept<TupleModule>, BitGenRef), unsafe fn(*mut TupleModule, *const TypedDomainConcept<TupleModule>, *const CopyableAny)>);
rt::forward!(Domain<TupleModuleGraphSpec> as Assign<(), (), (), (), (), (), (), (), (), ()>: assign(&self, other: Ptr<Domain<TupleModuleGraphSpec>>) -> Ptr<Domain<TupleModuleGraphSpec>> = Self::assign::<AggregateOfImplModuleGraphSpec, unsafe fn(*mut TupleModuleGraphSpec, *mut TypedDomainConcept<TupleModuleGraphSpec>, BitGenRef), unsafe fn(*mut TupleModuleGraphSpec, *const TypedDomainConcept<TupleModuleGraphSpec>, *const CopyableAny)>);
rt::forward!(Domain<TupleWasmOpcode> as Assign<(), (), (), (), (), (), (), (), (), ()>: assign(&self, other: Ptr<Domain<TupleWasmOpcode>>) -> Ptr<Domain<TupleWasmOpcode>> = Self::assign::<AggregateOfImplWasmOpcode, unsafe fn(*mut TypedDomainConcept<TupleWasmOpcode>, BitGenRef) -> TupleWasmOpcode, unsafe fn(*const TypedDomainConcept<TupleWasmOpcode>, *const CopyableAny) -> TupleWasmOpcode>);
rt::forward!(Domain<TupleWasmOpcodeSimd128Simd128> as Assign<(), (), (), (), (), (), (), (), (), ()>: assign(&self, other: Ptr<Domain<TupleWasmOpcodeSimd128Simd128>>) -> Ptr<Domain<TupleWasmOpcodeSimd128Simd128>> = Self::assign::<AggregateOfImplWasmOpcodeElementOfImplSimd128, unsafe fn(*mut TypedDomainConcept<TupleWasmOpcodeSimd128Simd128>, BitGenRef) -> TupleWasmOpcodeSimd128Simd128, unsafe fn(*const TypedDomainConcept<TupleWasmOpcodeSimd128Simd128>, *const CopyableAny) -> TupleWasmOpcodeSimd128Simd128>);
rt::forward!(Domain<TupleWasmOpcodeWasmOpcodeSimd128> as Assign<(), (), (), (), (), (), (), (), (), ()>: assign(&self, other: Ptr<Domain<TupleWasmOpcodeWasmOpcodeSimd128>>) -> Ptr<Domain<TupleWasmOpcodeWasmOpcodeSimd128>> = Self::assign::<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode, unsafe fn(*mut TypedDomainConcept<TupleWasmOpcodeWasmOpcodeSimd128>, BitGenRef) -> TupleWasmOpcodeWasmOpcodeSimd128, unsafe fn(*const TypedDomainConcept<TupleWasmOpcodeWasmOpcodeSimd128>, *const CopyableAny) -> TupleWasmOpcodeWasmOpcodeSimd128>);
rt::forward!(Domain<Float32> as Assign<(), (), (), (), (), (), (), (), (), ()>: assign(&self, other: Ptr<Domain<Float32>>) -> Ptr<Domain<Float32>> = Self::assign::<ReversibleMapImplArbitraryFloat32Closure, unsafe fn(*mut TypedDomainConcept<Float32>, BitGenRef) -> Float32, unsafe fn(*const TypedDomainConcept<Float32>, *const CopyableAny) -> Float32>);
rt::forward!(Domain<Simd128> as Assign<(), (), (), (), (), (), (), (), (), ()>: assign(&self, other: Ptr<Domain<Simd128>>) -> Ptr<Domain<Simd128>> = Self::assign::<ReversibleMapImplArbitrarySimdClosure, unsafe fn(*mut TypedDomainConcept<Simd128>, BitGenRef) -> Simd128, unsafe fn(*const TypedDomainConcept<Simd128>, *const CopyableAny) -> Simd128>);
rt::forward!(Domain<FuzzBinopOp> as Assign<(), (), (), (), (), (), (), (), (), ()>: assign(&self, other: Ptr<Domain<FuzzBinopOp>>) -> Ptr<Domain<FuzzBinopOp>> = Self::assign::<MapImplI32InRangeImpl, unsafe fn(*mut TypedDomainConcept<FuzzBinopOp>, BitGenRef) -> FuzzBinopOp, unsafe fn(*const TypedDomainConcept<FuzzBinopOp>, *const CopyableAny) -> FuzzBinopOp>);
rt::forward!(Domain<Module> as Assign<(), (), (), (), (), (), (), (), (), ()>: assign(&self, other: Ptr<Domain<Module>>) -> Ptr<Domain<Module>> = Self::assign::<AggregateOfImplRecursionGroup, unsafe fn(*mut Module, *mut TypedDomainConcept<Module>, BitGenRef), unsafe fn(*mut Module, *const TypedDomainConcept<Module>, *const CopyableAny)>);

pub trait UntypedInit: Sized {
    unsafe fn untyped_init(&self, ret: Ptr<CopyableAny>, prng: BitGenRef);
}

rt::forward!(Domain<Value> as Init_2: init(&self, ret: Ptr<CopyableAny>, prng: BitGenRef) = Self::init);

impl<T: Copy> Init_2 for Domain<vector<T, allocator<T>>> {
    #[inline(always)]
    unsafe fn init(&self, ret: Ptr<CopyableAny>, prng: BitGenRef) {
        Domain::<vector<T, allocator<T>>>::init(self, ret, prng)
    }
}

rt::forward!(Domain<Flags<i32, i32, i32>> as Init_2: init(&self, ret: Ptr<CopyableAny>, prng: BitGenRef) = Self::init);
rt::forward!(Domain<FuzzExtMulPairwiseTree> as Init_2: init(&self, ret: Ptr<CopyableAny>, prng: BitGenRef) = Self::init);
rt::forward!(Domain<Float32> as Init_2: init(&self, ret: Ptr<CopyableAny>, prng: BitGenRef) = Self::init_2::<ReversibleMapImplArbitraryFloat32Closure>);
rt::forward!(Domain<Simd128> as Init_2: init(&self, ret: Ptr<CopyableAny>, prng: BitGenRef) = Self::init_2::<ReversibleMapImplArbitrarySimdClosure>);
rt::forward!(Domain<FuzzBinopOp> as Init_2: init(&self, ret: Ptr<CopyableAny>, prng: BitGenRef) = Self::init_2::<MapImplI32InRangeImpl>);
rt::forward!(Domain<Module> as Init_2: init(&self, ret: Ptr<CopyableAny>, prng: BitGenRef) = Self::init_2::<AggregateOfImplRecursionGroup>);

pub trait UntypedInitWithTraversalCtx: Sized {
    unsafe fn untyped_init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<CopyableAny>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<UntypedDomainConcept>>,
    );
}

rt::forward!(Domain<Value> as InitWithTraversalCtxDomain: init_with_traversal_ctx(&self, ret: Ptr<StatusOr<CopyableAny>>, prng: BitGenRef, ctx: Ptr<InitTraversalContext<Domain<Value>>>) = Self::init_with_traversal_ctx_2);

impl<T: Copy> InitWithTraversalCtxDomain for Domain<vector<T, allocator<T>>> {
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<CopyableAny>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<Domain<vector<T, allocator<T>>>>>,
    ) {
        Domain::<vector<T, allocator<T>>>::init_with_traversal_ctx_2(self, ret, prng, ctx)
    }
}

rt::forward!(Domain<Flags<i32, i32, i32>> as InitWithTraversalCtxDomain: init_with_traversal_ctx(&self, ret: Ptr<StatusOr<CopyableAny>>, prng: BitGenRef, ctx: Ptr<InitTraversalContext<Domain<Flags<i32, i32, i32>>>>) = Self::init_with_traversal_ctx_2);
rt::forward!(Domain<FuzzExtMulPairwiseTree> as InitWithTraversalCtxDomain: init_with_traversal_ctx(&self, ret: Ptr<StatusOr<CopyableAny>>, prng: BitGenRef, ctx: Ptr<InitTraversalContext<Domain<FuzzExtMulPairwiseTree>>>) = Self::init_with_traversal_ctx_2);
rt::forward!(Domain<Float32> as InitWithTraversalCtxDomain: init_with_traversal_ctx(&self, ret: Ptr<StatusOr<CopyableAny>>, prng: BitGenRef, ctx: Ptr<InitTraversalContext<Domain<Float32>>>) = Self::init_with_traversal_ctx::<ReversibleMapImplArbitraryFloat32Closure>);
rt::forward!(Domain<Simd128> as InitWithTraversalCtxDomain: init_with_traversal_ctx(&self, ret: Ptr<StatusOr<CopyableAny>>, prng: BitGenRef, ctx: Ptr<InitTraversalContext<Domain<Simd128>>>) = Self::init_with_traversal_ctx::<ReversibleMapImplArbitrarySimdClosure>);
rt::forward!(Domain<FuzzBinopOp> as InitWithTraversalCtxDomain: init_with_traversal_ctx(&self, ret: Ptr<StatusOr<CopyableAny>>, prng: BitGenRef, ctx: Ptr<InitTraversalContext<Domain<FuzzBinopOp>>>) = Self::init_with_traversal_ctx::<MapImplI32InRangeImpl>);
rt::forward!(Domain<Module> as InitWithTraversalCtxDomain: init_with_traversal_ctx(&self, ret: Ptr<StatusOr<CopyableAny>>, prng: BitGenRef, ctx: Ptr<InitTraversalContext<Domain<Module>>>) = Self::init_with_traversal_ctx::<AggregateOfImplRecursionGroup>);

pub trait UntypedMutate<T>: Sized {
    unsafe fn untyped_mutate(
        &self,
        val: Ptr<CopyableAny>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
    );
}

rt::forward!(Domain<Value> as MutateMut: mutate(&self, val: Ptr<CopyableAny>, prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool) = Self::mutate);

impl<T: Copy> MutateMut for Domain<vector<T, allocator<T>>> {
    #[inline(always)]
    unsafe fn mutate(
        &self,
        val: Ptr<CopyableAny>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
    ) {
        Domain::<vector<T, allocator<T>>>::mutate(self, val, prng, metadata, only_shrink)
    }
}

rt::forward!(Domain<Flags<i32, i32, i32>> as MutateMut: mutate(&self, val: Ptr<CopyableAny>, prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool) = Self::mutate);
rt::forward!(Domain<FuzzExtMulPairwiseTree> as MutateMut: mutate(&self, val: Ptr<CopyableAny>, prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool) = Self::mutate);
rt::forward!(Domain<Float32> as MutateMut: mutate(&self, val: Ptr<CopyableAny>, prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool) = Self::mutate_2::<ReversibleMapImplArbitraryFloat32Closure, ()>);
rt::forward!(Domain<Simd128> as MutateMut: mutate(&self, val: Ptr<CopyableAny>, prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool) = Self::mutate_2::<ReversibleMapImplArbitrarySimdClosure, ()>);
rt::forward!(Domain<FuzzBinopOp> as MutateMut: mutate(&self, val: Ptr<CopyableAny>, prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool) = Self::mutate_2::<MapImplI32InRangeImpl, ()>);
rt::forward!(Domain<Module> as MutateMut: mutate(&self, val: Ptr<CopyableAny>, prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool) = Self::mutate_2::<AggregateOfImplRecursionGroup, list<VariantVariant, allocator<VariantVariant>>>);

pub trait TypedGetValue<T>: Sized {
    unsafe fn typed_get_value(&self, v: Ptr<CopyableAny>) -> T;
}

rt::forward!(Domain<Value> as GetValue<Value>: get_value(&self, ret: Ptr<Value>, corpus_value: Ptr<CopyableAny>) = Self::get_value_copyable_any);

impl<T: Copy> GetValue<vector<T, allocator<T>>> for Domain<vector<T, allocator<T>>> {
    #[inline(always)]
    unsafe fn get_value(&self, ret: Ptr<vector<T, allocator<T>>>, corpus_value: Ptr<CopyableAny>) {
        Domain::<vector<T, allocator<T>>>::get_value_copyable_any(self, ret, corpus_value)
    }
}

rt::forward!(Domain<Module> as GetValue<Module>: get_value(&self, ret: Ptr<Module>, corpus_value: Ptr<CopyableAny>) = Self::get_value_module);

pub trait TypedFromValue<T>: Sized {
    unsafe fn typed_from_value(&self, ret: Ptr<OptionalCopyableAny>, v: Ptr<T>);
}

rt::forward!(Domain<Value> as FromValue<Value, (), (), (), (), ()>: from_value(&self, ret: Ptr<OptionalCopyableAny>, user_value: Ptr<Value>) = Self::from_value_2::<unsafe fn(*mut Value, *mut TypedDomainConcept<Value>, BitGenRef), unsafe fn(*mut Value, *const TypedDomainConcept<Value>, *const CopyableAny)>);

impl<T: Copy> FromValue<vector<T, allocator<T>>, (), (), (), (), ()> for Domain<vector<T, allocator<T>>> {
    #[inline(always)]
    unsafe fn from_value(&self, ret: Ptr<OptionalCopyableAny>, user_value: Ptr<vector<T, allocator<T>>>) {
        Domain::<vector<T, allocator<T>>>::from_value_2::<
            unsafe fn(*mut vector<T, allocator<T>>, *mut TypedDomainConcept<vector<T, allocator<T>>>, BitGenRef),
            unsafe fn(
                *mut vector<T, allocator<T>>,
                *const TypedDomainConcept<vector<T, allocator<T>>>,
                *const CopyableAny,
            ),
        >(self, ret, user_value)
    }
}

rt::forward!(Domain<Flags<i32, i32, i32>> as FromValue<Flags<i32, i32, i32>, (), (), (), (), ()>: from_value(&self, ret: Ptr<OptionalCopyableAny>, user_value: Ptr<Flags<i32, i32, i32>>) = Self::from_value_2::<unsafe fn(*mut TypedDomainConcept<Flags<i32, i32, i32>>, BitGenRef) -> Flags<i32, i32, i32>, unsafe fn(*const TypedDomainConcept<Flags<i32, i32, i32>>, *const CopyableAny) -> Flags<i32, i32, i32>>);
rt::forward!(Domain<FuzzExtMulPairwiseTree> as FromValue<FuzzExtMulPairwiseTree, (), (), (), (), ()>: from_value(&self, ret: Ptr<OptionalCopyableAny>, user_value: Ptr<FuzzExtMulPairwiseTree>) = Self::from_value_2::<unsafe fn(*mut TypedDomainConcept<FuzzExtMulPairwiseTree>, BitGenRef) -> FuzzExtMulPairwiseTree, unsafe fn(*const TypedDomainConcept<FuzzExtMulPairwiseTree>, *const CopyableAny) -> FuzzExtMulPairwiseTree>);

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>
    FromValue<tuple_4<T, U, V, bool>, W, X, Y, Z, T2> for Domain<tuple_4<T, U, V, bool>>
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
    unsafe fn from_value(&self, ret: Ptr<OptionalCopyableAny>, user_value: Ptr<tuple_4<T, U, V, bool>>) {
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
        >(self, ret, user_value)
    }
}

rt::forward!(Domain<tuple<WasmOpcode, Float32, Float32>> as FromValue<tuple<WasmOpcode, Float32, Float32>, (), (), (), (), ()>: from_value(&self, ret: Ptr<OptionalCopyableAny>, user_value: Ptr<tuple<WasmOpcode, Float32, Float32>>) = Self::from_value::<AggregateOfImplFloat32>);
rt::forward!(Domain<TupleWasmOpcode> as FromValue<TupleWasmOpcode, (), (), (), (), ()>: from_value(&self, ret: Ptr<OptionalCopyableAny>, user_value: Ptr<TupleWasmOpcode>) = Self::from_value::<AggregateOfImplWasmOpcode>);
rt::forward!(Domain<TupleWasmOpcodeWasmOpcodeSimd128> as FromValue<TupleWasmOpcodeWasmOpcodeSimd128, (), (), (), (), ()>: from_value(&self, ret: Ptr<OptionalCopyableAny>, user_value: Ptr<TupleWasmOpcodeWasmOpcodeSimd128>) = Self::from_value::<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode>);
rt::forward!(Domain<Float32> as FromValue<Float32, (), (), (), (), ()>: from_value(&self, ret: Ptr<OptionalCopyableAny>, user_value: Ptr<Float32>) = Self::from_value::<ReversibleMapImplArbitraryFloat32Closure>);
rt::forward!(Domain<Simd128> as FromValue<Simd128, (), (), (), (), ()>: from_value(&self, ret: Ptr<OptionalCopyableAny>, user_value: Ptr<Simd128>) = Self::from_value::<ReversibleMapImplArbitrarySimdClosure>);
rt::forward!(Domain<FuzzBinopOp> as FromValue<FuzzBinopOp, (), (), (), (), ()>: from_value(&self, ret: Ptr<OptionalCopyableAny>, user_value: Ptr<FuzzBinopOp>) = Self::from_value::<MapImplI32InRangeImpl>);
rt::forward!(Domain<Module> as FromValue<Module, (), (), (), (), ()>: from_value(&self, ret: Ptr<OptionalCopyableAny>, user_value: Ptr<Module>) = Self::from_value::<AggregateOfImplRecursionGroup>);

pub trait UntypedParseCorpus: Sized {
    unsafe fn untyped_parse_corpus(&self, ret: Ptr<OptionalCopyableAny>, obj: Ptr<IRObject>);
}

rt::forward!(Domain<Value> as ParseCorpus: parse_corpus(&self, ret: Ptr<OptionalCopyableAny>, obj: Ptr<IRObject>) = Self::parse_corpus);

impl<T: Copy> ParseCorpus for Domain<vector<T, allocator<T>>> {
    #[inline(always)]
    unsafe fn parse_corpus(&self, ret: Ptr<OptionalCopyableAny>, obj: Ptr<IRObject>) {
        Domain::<vector<T, allocator<T>>>::parse_corpus(self, ret, obj)
    }
}

rt::forward!(Domain<Flags<i32, i32, i32>> as ParseCorpus: parse_corpus(&self, ret: Ptr<OptionalCopyableAny>, obj: Ptr<IRObject>) = Self::parse_corpus);
rt::forward!(Domain<FuzzExtMulPairwiseTree> as ParseCorpus: parse_corpus(&self, ret: Ptr<OptionalCopyableAny>, obj: Ptr<IRObject>) = Self::parse_corpus);
rt::forward!(Domain<Float32> as ParseCorpus: parse_corpus(&self, ret: Ptr<OptionalCopyableAny>, obj: Ptr<IRObject>) = Self::parse_corpus_2::<ReversibleMapImplArbitraryFloat32Closure>);
rt::forward!(Domain<Simd128> as ParseCorpus: parse_corpus(&self, ret: Ptr<OptionalCopyableAny>, obj: Ptr<IRObject>) = Self::parse_corpus_2::<ReversibleMapImplArbitrarySimdClosure>);
rt::forward!(Domain<FuzzBinopOp> as ParseCorpus: parse_corpus(&self, ret: Ptr<OptionalCopyableAny>, obj: Ptr<IRObject>) = Self::parse_corpus_2::<MapImplI32InRangeImpl>);
rt::forward!(Domain<Module> as ParseCorpus: parse_corpus(&self, ret: Ptr<OptionalCopyableAny>, obj: Ptr<IRObject>) = Self::parse_corpus_2::<AggregateOfImplRecursionGroup>);

pub trait UntypedSerializeCorpus: Sized {
    unsafe fn untyped_serialize_corpus(&self, ret: Ptr<IRObject>, v: Ptr<CopyableAny>);
}

rt::forward!(Domain<Value> as SerializeCorpus: serialize_corpus(&self, ret: Ptr<IRObject>, corpus_value: Ptr<CopyableAny>) = Self::serialize_corpus_2);

impl<T: Copy> SerializeCorpus for Domain<vector<T, allocator<T>>> {
    #[inline(always)]
    unsafe fn serialize_corpus(&self, ret: Ptr<IRObject>, corpus_value: Ptr<CopyableAny>) {
        Domain::<vector<T, allocator<T>>>::serialize_corpus_2(self, ret, corpus_value)
    }
}

rt::forward!(Domain<Flags<i32, i32, i32>> as SerializeCorpus: serialize_corpus(&self, ret: Ptr<IRObject>, corpus_value: Ptr<CopyableAny>) = Self::serialize_corpus_2);
rt::forward!(Domain<FuzzExtMulPairwiseTree> as SerializeCorpus: serialize_corpus(&self, ret: Ptr<IRObject>, corpus_value: Ptr<CopyableAny>) = Self::serialize_corpus_2);
rt::forward!(Domain<Float32> as SerializeCorpus: serialize_corpus(&self, ret: Ptr<IRObject>, corpus_value: Ptr<CopyableAny>) = Self::serialize_corpus::<ReversibleMapImplArbitraryFloat32Closure>);
rt::forward!(Domain<Simd128> as SerializeCorpus: serialize_corpus(&self, ret: Ptr<IRObject>, corpus_value: Ptr<CopyableAny>) = Self::serialize_corpus::<ReversibleMapImplArbitrarySimdClosure>);
rt::forward!(Domain<FuzzBinopOp> as SerializeCorpus: serialize_corpus(&self, ret: Ptr<IRObject>, corpus_value: Ptr<CopyableAny>) = Self::serialize_corpus::<MapImplI32InRangeImpl>);
rt::forward!(Domain<Module> as SerializeCorpus: serialize_corpus(&self, ret: Ptr<IRObject>, corpus_value: Ptr<CopyableAny>) = Self::serialize_corpus::<AggregateOfImplRecursionGroup>);

pub trait UntypedValidateCorpusValue: Sized {
    unsafe fn untyped_validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<CopyableAny>);
}

rt::forward!(Domain<Value> as ValidateCorpusValueCopyableAnyCopyableAny<(), (), (), (), ()>: validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<CopyableAny>) = Self::validate_corpus_value_2);

impl<T: Copy> ValidateCorpusValueCopyableAnyCopyableAny<(), (), (), (), ()> for Domain<vector<T, allocator<T>>> {
    #[inline(always)]
    unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<CopyableAny>) {
        Domain::<vector<T, allocator<T>>>::validate_corpus_value_2(self, ret, corpus_value)
    }
}

rt::forward!(Domain<Flags<i32, i32, i32>> as ValidateCorpusValueCopyableAnyCopyableAny<(), (), (), (), ()>: validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<CopyableAny>) = Self::validate_corpus_value_2);
rt::forward!(Domain<FuzzExtMulPairwiseTree> as ValidateCorpusValueCopyableAnyCopyableAny<(), (), (), (), ()>: validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<CopyableAny>) = Self::validate_corpus_value_2);

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>
    ValidateCorpusValueCopyableAnyCopyableAny<W, X, Y, Z, T2> for Domain<tuple_4<T, U, V, bool>>
where
    AggregateOfImplValidateCorpusValueClosure<
        AggregateOfImpl4<
            tuple_4<T, U, V, bool>,
            { RequireCustomCorpusType::No as i32 },
            W,
            X,
            Y,
            ArbitraryImplBool,
            tuple_4<Z, T2, V, bool>,
        >,
        tuple_4<Z, T2, V, bool>,
    >: CallWith3Values_2,
    tuple_4<Z, T2, V, bool>: TypeId,
{
    #[inline(always)]
    unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<CopyableAny>) {
        Domain::<tuple_4<T, U, V, bool>>::validate_corpus_value::<
            AggregateOfImpl4<
                tuple_4<T, U, V, bool>,
                { RequireCustomCorpusType::No as i32 },
                W,
                X,
                Y,
                ArbitraryImplBool,
                tuple_4<Z, T2, V, bool>,
            >,
        >(self, ret, corpus_value)
    }
}

rt::forward!(Domain<tuple<WasmOpcode, Float32, Float32>> as ValidateCorpusValueCopyableAnyCopyableAny<(), (), (), (), ()>: validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<CopyableAny>) = Self::validate_corpus_value::<AggregateOfImplFloat32>);
rt::forward!(Domain<TupleWasmOpcode> as ValidateCorpusValueCopyableAnyCopyableAny<(), (), (), (), ()>: validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<CopyableAny>) = Self::validate_corpus_value::<AggregateOfImplWasmOpcode>);
rt::forward!(Domain<TupleWasmOpcodeWasmOpcodeSimd128> as ValidateCorpusValueCopyableAnyCopyableAny<(), (), (), (), ()>: validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<CopyableAny>) = Self::validate_corpus_value::<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode>);
rt::forward!(Domain<Float32> as ValidateCorpusValueCopyableAnyCopyableAny<(), (), (), (), ()>: validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<CopyableAny>) = Self::validate_corpus_value::<ReversibleMapImplArbitraryFloat32Closure>);
rt::forward!(Domain<Simd128> as ValidateCorpusValueCopyableAnyCopyableAny<(), (), (), (), ()>: validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<CopyableAny>) = Self::validate_corpus_value::<ReversibleMapImplArbitrarySimdClosure>);
rt::forward!(Domain<FuzzBinopOp> as ValidateCorpusValueCopyableAnyCopyableAny<(), (), (), (), ()>: validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<CopyableAny>) = Self::validate_corpus_value::<MapImplI32InRangeImpl>);
rt::forward!(Domain<Module> as ValidateCorpusValueCopyableAnyCopyableAny<(), (), (), (), ()>: validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<CopyableAny>) = Self::validate_corpus_value::<AggregateOfImplRecursionGroup>);
rt::forward!(Domain<Value> as CountNumberOfFields: count_number_of_fields(&self, corpus_value: Ptr<CopyableAny>) -> usize = Self::count_number_of_fields_value);
rt::forward!(Domain<FuzzBinopOp> as CountNumberOfFields: count_number_of_fields(&self, corpus_value: Ptr<CopyableAny>) -> usize = Self::count_number_of_fields::<MapImplI32InRangeImpl, tuple<i32, i32, tuple_1_2>>);
rt::forward!(Domain<Module> as CountNumberOfFields: count_number_of_fields(&self, corpus_value: Ptr<CopyableAny>) -> usize = Self::count_number_of_fields::<AggregateOfImplRecursionGroup, TupleList<list<VariantVariant, allocator<VariantVariant>>>>);
rt::forward!(Domain<Value> as MutateSelectedField: mutate_selected_field(&self, corpus_value: Ptr<CopyableAny>, prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool, selected_field_index: usize) -> usize = Self::mutate_selected_field_value);
rt::forward!(Domain<FuzzBinopOp> as MutateSelectedField: mutate_selected_field(&self, corpus_value: Ptr<CopyableAny>, prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool, selected_field_index: usize) -> usize = Self::mutate_selected_field::<MapImplI32InRangeImpl, tuple<i32, i32, tuple_1_2>>);
rt::forward!(Domain<Module> as MutateSelectedField: mutate_selected_field(&self, corpus_value: Ptr<CopyableAny>, prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool, selected_field_index: usize) -> usize = Self::mutate_selected_field::<AggregateOfImplRecursionGroup, TupleList<list<VariantVariant, allocator<VariantVariant>>>>);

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
    pub unsafe fn destroy(&self) { self.inner.destroy::<(), (), (), ()>(); }

    // No default constructor or move operations to avoid a null state.

    /// Allows implicit conversion from `Domain<ValueType>` to `UntypedDomain`.
    #[inline]
    pub unsafe fn new<ValueType: Copy, T: Copy>(domain: Ptr<Domain<ValueType>>) -> Self
    where
        unique_ptr<TypedDomainConcept<ValueType>, default_delete<TypedDomainConcept<ValueType>>>: rt::Destroy,
        unique_ptr<DomainModel<T, ValueType>, default_delete<DomainModel<T, ValueType>>>: rt::Destroy,
        DomainModel<T, ValueType>: ConstructCopy,
    {
        Self { inner: domain.inner.untyped_clone::<unique_ptr<TypedDomainConcept<ValueType>, default_delete<TypedDomainConcept<ValueType>>>, DomainModel<T, ValueType>>() }
    }

    #[inline]
    pub unsafe fn from_string(domain: Ptr<Domain<TupleStringBasicStringI8>>) -> Self {
        Self { inner: domain.inner.arrow().untyped_clone_3() }
    }

    #[inline]
    pub unsafe fn init(&self, ret: Ptr<CopyableAny>, prng: BitGenRef) { self.inner.untyped_init(ret, prng); }

    #[inline]
    pub unsafe fn mutate(
        &self,
        corpus_value: Ptr<CopyableAny>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
    ) {
        self.inner.untyped_mutate(corpus_value, prng, metadata, only_shrink);
    }

    #[inline]
    pub unsafe fn get_value(&self, ret: Ptr<MoveOnlyAny>, corpus_value: Ptr<CopyableAny>) {
        self.inner.untyped_get_value(ret, corpus_value);
    }

    #[inline]
    pub unsafe fn parse_corpus(&self, ret: Ptr<OptionalCopyableAny>, obj: Ptr<IRObject>) {
        self.inner.untyped_parse_corpus(ret, obj);
    }

    #[inline]
    pub unsafe fn serialize_corpus(&self, ret: Ptr<IRObject>, corpus_value: Ptr<CopyableAny>) {
        self.inner.untyped_serialize_corpus(ret, corpus_value);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<CopyableAny>) {
        self.inner.untyped_validate_corpus_value(ret, corpus_value);
    }

    #[inline]
    pub unsafe fn get_printer(&self) -> GenericPrinter { GenericPrinter { domain: self.inner.deref() } }

    #[inline]
    pub unsafe fn update_memory_dictionary(
        &self,
        corpus_value: Ptr<CopyableAny>,
        cmp_tables: Ptr<TablesOfRecentCompares>,
    ) {
        self.inner.untyped_update_memory_dictionary(corpus_value, cmp_tables);
    }
}
