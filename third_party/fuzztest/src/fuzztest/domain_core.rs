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
// From third_party/fuzztest/src/fuzztest/domain_core.h

use std::marker::PhantomData;
use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, EdgeKind, OpKind, SyntheticModuleKind, ThenSettleKind, WrapperKind,
};
use crate::imports::{construct_move_value, construct_with_file_and_failure_msg, shl_string_view};
use crate::include::v8_maybe::NewWithZone;
use crate::lib::{functional, memory, optional};
use crate::lib::absl::log::internal::log_message::LogMessageFatal;
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::array::array;
use crate::lib::functional::{ConstructPickRelatedClosure, NewMove, NewMove_2, __policy_func, __policy_storage, function_2};
use crate::lib::initializer_list::initializer_list;
use crate::lib::json::value::Value;
use crate::lib::list::list;
use crate::lib::map::MapValueString;
use crate::lib::memory::{
    ConstructAtChunkSourceChunk, allocator, default_delete, eq_unique_ptr, make_unique, shared_ptr, unique_ptr,
};
use crate::lib::optional::{
    OptionalCopyableAny, __optional_destruct_base, __optional_move_assign_base, __optional_move_base,
};
use crate::lib::set::SetI32AllocatorI32;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{TupleI8Variant, TupleInRangeImpl, TupleOneOfImpl, tuple, tuple_4};
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::{IN_PLACE, PairStringBasicStringMoveOnlyAny, in_place_t};
use crate::lib::variant::{CopyAssignmentArrayType, UnionGenericKind, VariantNumType, __traits_2, variant_2, variant_3};
use crate::lib::vector::{VectorConstructTransaction, vector};
use crate::src::base::flags::Flags;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::common::simd128::Simd128;
use crate::src::copies::lib::vector::VectorBool;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::value_type::{GenericKind, Nullability, ValueType};
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::unittests::copies::lib::absl::types::span::make_span;
use crate::test_::unittests::copies::lib::tuple::TupleI8;
use crate::test_::unittests::copies::lib::utility::IN_PLACE_TYPE_VALUE_DOMAIN;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplU8InRangeImplSourceModuleSpec, AggregateOfImplU8InRangeImplU8,
    AggregateOfImplWasmOpcodeElementOfImplSimd128, AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImplGenericKind, ElementOfImplWasmOpcode,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImplConstructorOfClosure, OneOfImplFlag, OneOfImplI32, OneOfImplI8, OneOfImplRecursionGroup, OneOfImplU32,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::type_support::{
    get_type_name_fuzz_binop_op, get_type_name_ref_type, get_type_name_sub_type, get_type_name_val_type,
};
use crate::test_::unittests::json::json_unittest::ArbitraryJsonPrimitiveClosure;
use crate::test_::unittests::regexp::regexp_fuzzer::ArbitraryBytesClosure;
use crate::test_::unittests::wasm::float32_cross_compiler_determinism_fuzztest::{
    ArbitraryFloat32Closure, ArbitraryFloat32Closure_2,
};
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{
    ArbitrarySimdClosure, ArbitrarySimdClosure_2, ExtMulPairwiseTreeClosure, FuzzBinopOp, FuzzExtMulPairwiseTree,
};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{NumType, RefType, SubType, ValType};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapMoveOnlyAny, FlatHashMapPolicyMoveOnlyAny};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::MapSlotTypeMoveOnlyAny;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{ne_2, raw_hash_set_2, raw_hash_set_iterator};
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::abseil_cpp::absl::status::statusor::StatusOr;
use crate::third_party::fuzztest::src::fuzztest::internal::any::{CopyableAny, MoveOnlyAny};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::{container_of_impl, domain_base, map_impl};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImpl, AggregateOfImpl1, AggregateOfImpl3, AggregateOfImplDriverActionKind,
    AggregateOfImplDriverActionSpec, AggregateOfImplFieldType, AggregateOfImplFloat32, AggregateOfImplI32ArbitraryImpl,
    AggregateOfImplI32InRangeImplSimd128, AggregateOfImplI32InRangeImplWasmOpcode, AggregateOfImplOpKind,
    AggregateOfImplSimd128, AggregateOfImplSimd128DomainFuzzBinopOp, AggregateOfImplSimd128DomainSimd128,
    AggregateOfImplSimd128DomainSimd128Domain, AggregateOfImplStringValue, AggregateOfImplSubType, AggregateOfImplU8,
    AggregateOfImplU8ArbitraryImpl, AggregateOfImplU8SequenceContainerOfImplBool,
    AggregateOfImplU8SequenceContainerOfImplI32, AggregateOfImplValType, AggregateOfImplWasmOpcode, AggregateOfImplYes,
    AggregateOfImpl_2, RequireCustomCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImpl, ArbitraryImplBool, ArbitraryImplF64, ArbitraryImplString,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::bit_flag_combination_of_impl::BitFlagCombinationOfImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImpl, ContainerOfImplBase, SequenceContainerOfImpl,
    SequenceContainerOfImplConstructorOfClosureValType, SequenceContainerOfImplDriverActionSpec,
    SequenceContainerOfImplEdgeSpec, SequenceContainerOfImplI8ArbitraryImpl, SequenceContainerOfImplI8InRangeImpl,
    SequenceContainerOfImplSourceModuleSpec, SequenceContainerOfImplStmtSpec,
    SequenceContainerOfImplSyntheticModuleKind, SequenceContainerOfImplU8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::{Assign, Domain, GenericPrinter};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase, DomainBaseBoolArbitraryImpl, DomainBaseF64, New,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::{DomainModel, TypedDomainConcept};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::FilterImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::{ASTNode, InGrammarImpl};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImpl, MapImplBool, MapImplBoolArbitraryImpl, MapImplF64, MapImplI32, MapImplI32InRangeImpl, MapImplNumType,
    MapImplNumTypeVariant, MapImplSharedFlag, MapImplStringMap, MapImplValueVector, MapImplWasmOpcode,
    ReversibleMapImplArbitraryFloat32Closure, ReversibleMapImplArbitrarySimdClosure, named_map,
    named_map_function_type, named_map_generic_kind, named_map_i32,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImpl, OneOfImplExtMulPairwiseTreeClosure, OneOfImplMapImpl, OneOfImplValue,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::traversal_context::InitTraversalContext;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::variant_of_impl::{
    VariantOfImplFunctionType, VariantOfImplGenericKind, VariantOfImplNumType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::meta::CallWith3Values_10;
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    ContainerDictionary, DictionaryEntry, TablesOfRecentCompares,
};
use rt::{Place as _, Ptr, Text as _};

// IWYU pragma: private, include "fuzztest/fuzztest.h"
// IWYU pragma: friend fuzztest/.*

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DomainBuilder {
    pub domain_lookup_table: unique_ptr<FlatHashMapMoveOnlyAny, default_delete<FlatHashMapMoveOnlyAny>>,
}

impl DomainBuilder {
    #[inline]
    pub unsafe fn destroy(&self) { self.domain_lookup_table.destroy::<(), (), (), ()>(); }
}

/// Domains that uses a layer of indirection. This allows us to create domains
/// for recursive data structures.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndirectDomain {
    pub base: DomainBase<IndirectDomain, Value, CopyableAny>,
    pub indirect_inner: Ptr<MoveOnlyAny>,
}

rt::derives!(IndirectDomain, base: DomainBase<IndirectDomain, Value, CopyableAny>);

impl IndirectDomain {
    #[inline]
    pub unsafe fn new(indirect: Ptr<MoveOnlyAny>) -> Self {
        Self { base: DomainBase::new_2(), indirect_inner: indirect }
    }

    #[inline]
    pub unsafe fn init(&self, ret: Ptr<CopyableAny>, prng: BitGenRef) { self.get_inner_domain().init(ret, prng); }

    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<CopyableAny>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<Self>>,
    ) {
        rt::temp!(t, InitTraversalContext<Domain<Value>>);
        self.get_inner_domain().init_with_traversal_ctx_2(ret, prng, {
            InitTraversalContext::<Domain<Value>>::passthrough(t.p(), ctx);
            t.live()
        });
    }

    #[inline]
    pub unsafe fn mutate(
        &self,
        val: Ptr<CopyableAny>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
    ) {
        self.get_inner_domain().mutate(val, prng, metadata, only_shrink);
    }

    #[inline]
    pub unsafe fn update_memory_dictionary(&self, val: Ptr<CopyableAny>, cmp_tables: Ptr<TablesOfRecentCompares>) {
        self.get_inner_domain().update_memory_dictionary_2(val, cmp_tables);
    }

    #[inline]
    pub unsafe fn get_printer(&self) -> GenericPrinter { self.get_inner_domain().get_printer() }

    #[inline]
    pub unsafe fn get_value(&self, ret: Ptr<Value>, v: Ptr<CopyableAny>) {
        self.get_inner_domain().get_value_copyable_any(ret, v);
    }

    #[inline]
    pub unsafe fn from_value(&self, ret: Ptr<OptionalCopyableAny>, v: Ptr<Value>) {
        self.get_inner_domain().from_value_2::<unsafe fn(*mut Value, *mut TypedDomainConcept<Value>, BitGenRef), unsafe fn(*mut Value, *const TypedDomainConcept<Value>, *const CopyableAny)>(ret, v);
    }

    #[inline]
    pub unsafe fn parse_corpus(&self, ret: Ptr<OptionalCopyableAny>, obj: Ptr<IRObject>) {
        self.get_inner_domain().parse_corpus(ret, obj);
    }

    #[inline]
    pub unsafe fn serialize_corpus(&self, ret: Ptr<IRObject>, v: Ptr<CopyableAny>) {
        self.get_inner_domain().serialize_corpus_2(ret, v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<CopyableAny>) {
        self.get_inner_domain().validate_corpus_value_2(ret, corpus_value);
    }

    #[inline]
    pub unsafe fn get_inner_domain(&self) -> Ptr<Domain<Value>> { self.indirect_inner.get_as_mut::<Domain<Value>>() }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { base: DomainBase::new_copy(other.cast()), indirect_inner: other.indirect_inner }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { base: DomainBase::new_move(other.cast()), indirect_inner: other.indirect_inner }
    }

    #[inline]
    pub unsafe fn destroy(&self) { <DomainBase<Self, Value, CopyableAny>>::destroy(self); }
}

impl rt::Destroy for IndirectDomain {
    #[inline(always)]
    unsafe fn destroy(this: *mut IndirectDomain) { IndirectDomain::destroy(&*this) }
}

/// Same as Domain<T>, but also holds ownership of the lookup table.
/// This is for toplevel domains.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OwningDomain {
    pub base: DomainBase<OwningDomain, Value, CopyableAny>,
    pub inner: Domain<Value>,
    /// Domains are copy constructible, so we need shared access to this table.
    pub domain_lookup_table: shared_ptr<FlatHashMapMoveOnlyAny>,
}

rt::derives!(OwningDomain, base: DomainBase<OwningDomain, Value, CopyableAny>);

impl OwningDomain {
    #[inline]
    pub unsafe fn construct(
        &self,
        inner: Ptr<Domain<Value>>,
        mut domain_lookup_table: unique_ptr<FlatHashMapMoveOnlyAny, default_delete<FlatHashMapMoveOnlyAny>>,
    ) {
        let _domain_lookup_table = rt::guard(domain_lookup_table.p());
        *self.p().cast::<DomainBase<Self, Value, CopyableAny>>().m() = DomainBase::new();
        self.inner.construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(inner);
        self.m().domain_lookup_table = shared_ptr::from_unique_ptr(domain_lookup_table.p());
    }

    #[inline]
    pub unsafe fn init(&self, ret: Ptr<CopyableAny>, prng: BitGenRef) { self.inner.init(ret, prng); }

    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<CopyableAny>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<Self>>,
    ) {
        rt::object!(
            InitTraversalContext<Domain<Value>>,
            t = InitTraversalContext::<Domain<Value>>::passthrough::<Self>(ctx)
        );
        self.inner.init_with_traversal_ctx_2(ret, prng, t);
    }

    #[inline]
    pub unsafe fn mutate(
        &self,
        val: Ptr<CopyableAny>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
    ) {
        self.inner.mutate(val, prng, metadata, only_shrink);
    }

    #[inline]
    pub unsafe fn update_memory_dictionary(&self, val: Ptr<CopyableAny>, cmp_tables: Ptr<TablesOfRecentCompares>) {
        self.inner.update_memory_dictionary_2(val, cmp_tables);
    }

    #[inline]
    pub unsafe fn get_printer(&self) -> GenericPrinter { self.inner.get_printer() }

    #[inline]
    pub unsafe fn get_value(&self, ret: Ptr<Value>, v: Ptr<CopyableAny>) { self.inner.get_value_copyable_any(ret, v); }

    #[inline]
    pub unsafe fn from_value(&self, ret: Ptr<OptionalCopyableAny>, v: Ptr<Value>) {
        self.inner.from_value_2::<unsafe fn(*mut Value, *mut TypedDomainConcept<Value>, BitGenRef), unsafe fn(*mut Value, *const TypedDomainConcept<Value>, *const CopyableAny)>(ret, v);
    }

    #[inline]
    pub unsafe fn parse_corpus(&self, ret: Ptr<OptionalCopyableAny>, obj: Ptr<IRObject>) {
        self.inner.parse_corpus(ret, obj);
    }

    #[inline]
    pub unsafe fn serialize_corpus(&self, ret: Ptr<IRObject>, v: Ptr<CopyableAny>) {
        self.inner.serialize_corpus_2(ret, v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<CopyableAny>) {
        self.inner.validate_corpus_value_2(ret, corpus_value);
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBase<Self, Value, CopyableAny>>().m() = DomainBase::new_copy(other.cast());
        self.inner.construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(other.inner.p());
        self.m().domain_lookup_table = shared_ptr::new_copy(other.domain_lookup_table);
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBase<Self, Value, CopyableAny>>().m() = DomainBase::new_move(other.cast());
        self.inner.construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(other.inner.p());
        self.m().domain_lookup_table = shared_ptr::new_move(other.domain_lookup_table.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.domain_lookup_table.destroy();
        self.inner.destroy();
        <DomainBase<Self, Value, CopyableAny>>::destroy(self);
    }
}

impl rt::Destroy for OwningDomain {
    #[inline(always)]
    unsafe fn destroy(this: *mut OwningDomain) { OwningDomain::destroy(&*this) }
}

impl DomainBuilder {
    #[inline]
    pub unsafe fn new() -> Self { Self { domain_lookup_table: make_unique(FlatHashMapMoveOnlyAny::new()) } }

    /// Return a domain referred by `name`. Such a domain doesn't know what type of
    /// values it can handle until we call Set on the name.
    #[inline]
    pub unsafe fn get(&self, ret: Ptr<Domain<Value>>, name: string_view) {
        if !!eq_unique_ptr(self.domain_lookup_table, Ptr::null()) {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/domain_core.h".as_ptr(),
                89,
                c"domain_lookup_table_ != nullptr".as_ptr(),
            );
            rt::zeroed!(Voidify)
                .and(t.live().internal_stream().shl_i8::<28>(Ptr::new(rt::literal(b"Finalize() has been called!\0"))));
        }
        *ret.m() = { Domain::new_2(Ptr::to(&mut rt::scoped(IndirectDomain::new(self.get_indirect(name))).0.base)) };
    }

    #[inline]
    pub unsafe fn set(&self, name: string_view, domain: Ptr<Domain<Value>>) {
        if !!eq_unique_ptr(self.domain_lookup_table, Ptr::null()) {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/domain_core.h".as_ptr(),
                96,
                c"domain_lookup_table_ != nullptr".as_ptr(),
            );
            rt::zeroed!(Voidify)
                .and(t.live().internal_stream().shl_i8::<28>(Ptr::new(rt::literal(b"Finalize() has been called!\0"))));
        }
        let indirect = self.get_indirect(name);
        if !!indirect.has_value() {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/domain_core.h".as_ptr(),
                99,
                c"!indirect->has_value()".as_ptr(),
            );
            rt::zeroed!(Voidify).and(
                t.live().internal_stream().shl_i8::<34>(Ptr::new(rt::literal(b"Cannot set the same domain twice!\0"))),
            );
        }
        indirect.assign_move(Ptr::to(
            &mut rt::scoped(MoveOnlyAny::with_in_place_type_t_value_domain(IN_PLACE_TYPE_VALUE_DOMAIN, domain)).0,
        ));
    }

    /// Return the top level domain that is used for generating and mutating
    /// values. This is also the only domain that a user should actually use. We
    /// should set every named domain in the builder before we call Finalize. And
    /// after calling it, the domain builder is invalidated and cannot be used
    /// anymore.
    #[inline]
    pub unsafe fn finalize(&self, ret: Ptr<Domain<Value>>, name: string_view) {
        if !!eq_unique_ptr(self.domain_lookup_table, Ptr::null()) {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/domain_core.h".as_ptr(),
                111,
                c"domain_lookup_table_ != nullptr".as_ptr(),
            );
            rt::zeroed!(Voidify)
                .and(t.live().internal_stream().shl_i8::<28>(Ptr::new(rt::literal(b"Finalize() has been called!\0"))));
        }
        if !self.get_indirect(name).has_value() {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/domain_core.h".as_ptr(),
                113,
                c"GetIndirect<T>(name)->has_value()".as_ptr(),
            );
            rt::zeroed!(Voidify).and(Ptr::new(shl_string_view(
                t.live()
                    .internal_stream()
                    .shl_i8::<50>(Ptr::new(rt::literal(b"Finalize() has been called with an unknown name: \0")))
                    .raw(),
                rt::same_bytes(name),
            )));
        }
        let range = self.domain_lookup_table.deref();
        let begin = raw_hash_set_2::<FlatHashMapPolicyMoveOnlyAny>::begin_mut::<MapSlotTypeMoveOnlyAny>(&*range);
        let end = raw_hash_set_2::<FlatHashMapPolicyMoveOnlyAny>::end_mut::<MapSlotTypeMoveOnlyAny>(&*range);
        while ne_2(begin.p(), end.p()) {
            let iter = begin.deref::<PairStringBasicStringMoveOnlyAny>();
            if !(!eq_unique_ptr(iter.second, Ptr::null()) && iter.second.has_value()) {
                rt::temp!(t, LogMessageFatal);
                construct_with_file_and_failure_msg(
                    t.p().raw(),
                    c"../../third_party/fuzztest/src/fuzztest/domain_core.h".as_ptr(),
                    116,
                    c"iter.second != nullptr && iter.second->has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).and(
                    t.live().internal_stream().shl_i8::<28>(Ptr::new(rt::literal(b"Some domain is not set yet!\0"))),
                );
            }
            begin.inc();
        }
        rt::object!(
            Domain<Value>,
            domain = Domain::<Value>::construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(
                self.get_indirect(name).get_as_mut::<Domain<Value>>()
            )
        );
        *ret.m() = {
            rt::object!(t = OwningDomain::construct(domain, unique_ptr::new_move(self.domain_lookup_table.p())));
            Domain::<Value>::new::<OwningDomain, CopyableAny>(t.cast())
        };
    }

    /// Return the raw pointer of the indirections.
    #[inline]
    pub unsafe fn get_indirect(&self, name: string_view) -> Ptr<MoveOnlyAny> {
        // Cast `name` to absl::string_view for platforms where this type is not
        // the same as std::string_view.
        let indirection = raw_hash_map::<raw_hash_set_2<FlatHashMapPolicyMoveOnlyAny>>::index::<
            string_view,
            unique_ptr<MoveOnlyAny, default_delete<MoveOnlyAny>>,
            string,
            raw_hash_set_iterator<FlatHashMapPolicyMoveOnlyAny, MapSlotTypeMoveOnlyAny>,
            string_view,
        >(
            &*self.domain_lookup_table.deref(),
            Ptr::to(&mut string_view::with_value(name.data(), name.size())),
        );
        if !indirection.to_bool() {
            indirection.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(make_unique::<_, unique_ptr<MoveOnlyAny, default_delete<MoveOnlyAny>>>(
                    MoveOnlyAny::new(),
                ))
                .0,
            ));
        }
        if !(!indirection.has_value() || indirection.has::<Domain<Value>>()) {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/domain_core.h".as_ptr(),
                141,
                c"!indirection->has_value() || indirection->Has<Domain<T>>()".as_ptr(),
            );
            rt::zeroed!(Voidify).and(t.live().internal_stream().shl_i8::<66>(Ptr::new(rt::literal(
                b"The indirection must either be empty or hold a value of Domain<T>\0",
            ))));
        }
        indirection.get()
    }
}

impl rt::Destroy for DomainBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut DomainBuilder) { DomainBuilder::destroy(&*this) }
}

// This namespace is here only as a way to disable ADL (argument-dependent
// lookup). Names should be used from the fuzztest:: namespace.

/// Arbitrary<T>() represents any value of type T.
///
/// Example usage:
///
///   Arbitrary<int>()  // Any `int` value.
///
/// The Arbitrary<T>() domain is implemented for all native C++ types and for
/// protocol buffers. E.g.,:
///
///   Arbitrary<absl::flat_hash_map<uint32_t, MyProtoMessage>>()
pub unsafe fn arbitrary_bool(ret: Ptr<ArbitraryImplBool>) {
    *ret.m() = ArbitraryImplBool { base: DomainBaseBoolArbitraryImpl::new() };
}

pub unsafe fn arbitrary_f64(ret: Ptr<ArbitraryImplF64>) {
    *ret.m() = ArbitraryImplF64 { base: DomainBaseF64::new_2() };
}

pub unsafe fn arbitrary<T: Copy>(ret: Ptr<ArbitraryImpl<T>>)
where
    DomainModel<ArbitraryImpl<T>, T>: rt::Destroy + New<ArbitraryImpl<T>>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
    __optional_move_assign_base<T>: optional::New,
{
    *ret.m() = ArbitraryImpl::<T>::new();
}

pub unsafe fn arbitrary_string(ret: Ptr<ArbitraryImplString>) {
    *ret.cast::<SequenceContainerOfImplI8ArbitraryImpl>().m() = rt::zeroed!(SequenceContainerOfImplI8ArbitraryImpl);
    SequenceContainerOfImplI8ArbitraryImpl::construct(&*ret);
}

/// element_of(values) represents the input domain composed of the explicitly
/// listed `values`.
///
/// Example usage:
///
///   element_of({0xDEADBEEF, 0xBADDCAFE, 0xFEEDFACE})
pub unsafe fn element_of<T: Copy>(ret: Ptr<ElementOfImpl<T>>, values: initializer_list<T>)
where
    DomainModel<ElementOfImpl<T>, T>: rt::Destroy + New<ElementOfImpl<T>>,
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    vector<T, allocator<T>>: rt::Destroy,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
{
    ret.construct(Ptr::to(&mut rt::scoped(vector::from_initializer_list(values)).0));
}

pub unsafe fn element_of_array_generic_kind(ret: Ptr<ElementOfImplGenericKind>, values: array<u32, 12>) {
    ret.construct(Ptr::to(&mut rt::scoped(vector::with_first_first_wrap_iter(values.begin_mut(), values.end_mut())).0));
}

pub unsafe fn element_of_array<const N: usize>(ret: Ptr<ElementOfImplWasmOpcode>, values: array<WasmOpcode, N>) {
    ret.construct(Ptr::to(&mut rt::scoped(vector::with_first_first_wrap_iter(values.begin_mut(), values.end_mut())).0));
}

pub unsafe fn just_value(ret: Ptr<ElementOfImpl<Value>>, val: Ptr<Value>) {
    rt::temp!(t, [Value; 1]);
    construct_move_value(t.p().cast::<Value>().raw(), val.raw());
    rt::scoped!(vector<Value, allocator<Value>>, t_2 = vector::<Value, allocator<Value>>::from_initializer_list_value(initializer_list::<Value>::of(t.live().raw())));
    ret.construct(t_2.p());
}

pub unsafe fn just_bool(ret: Ptr<ElementOfImpl<bool, VectorBool>>, val: bool) {
    let mut t = rt::room!([bool; 1]);
    rt::object!(
        t_2 = VectorBool::construct_from_bool(initializer_list::<bool>::of({
            t = [val];
            t.p().raw()
        }))
    );
    ret.construct(t_2);
}

pub unsafe fn just<T: Copy>(ret: Ptr<ElementOfImpl<T>>, val: T)
where
    DomainModel<ElementOfImpl<T>, T>: rt::Destroy + New<ElementOfImpl<T>>,
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    vector<T, allocator<T>>: rt::Destroy,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
{
    ret.construct(Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[val]))).0));
}

pub unsafe fn just_vector<T: Copy>(ret: Ptr<ElementOfImpl<vector<T, allocator<T>>>>, val: Ptr<vector<T, allocator<T>>>)
where
    DomainModel<ElementOfImpl<vector<T, allocator<T>>>, vector<T, allocator<T>>>:
        rt::Destroy + New<ElementOfImpl<vector<T, allocator<T>>>>,
    VectorConstructTransaction<
        vector<T, allocator<T>>,
        allocator<vector<T, allocator<T>>>,
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
    >: rt::Destroy,
    vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
    vector<T, allocator<T>>: rt::Destroy,
    __policy_func<
        unsafe fn(*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>, *const __policy_storage),
    >: functional::New,
    Ptr<vector<T, allocator<T>>>:
        ConstructAtChunkSourceChunk<Ptr<vector<T, allocator<T>>>, Ptr<vector<T, allocator<T>>>, 0, 0, false>,
{
    ret.construct(Ptr::to(&mut rt::scoped(vector::<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>::from_initializer_list_initializer_list(initializer_list::<vector<T, allocator<T>>>::of(&rt::scoped([vector::new_move(val)]).0))).0));
}

pub unsafe fn one_of_value(
    ret: Ptr<OneOfImplValue>,
    domains: Ptr<Domain<Value>>,
    domains_2: Ptr<Domain<Value>>,
    domains_3: Ptr<Domain<Value>>,
    domains_4: Ptr<Domain<Value>>,
) {
    rt::object!(
        Domain<Value>,
        t = Domain::<Value>::construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(domains)
    );
    rt::object!(
        Domain<Value>,
        t_2 = Domain::<Value>::construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(domains_2)
    );
    rt::object!(
        Domain<Value>,
        t_3 = Domain::<Value>::construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(domains_3)
    );
    rt::object!(
        Domain<Value>,
        t_4 = Domain::<Value>::construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(domains_4)
    );
    ret.construct(t, t_2, t_3, t_4);
}

pub unsafe fn one_of_fn(
    ret: Ptr<OneOfImplMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap>>,
    domains: Ptr<Domain<Value>>,
    domains_2: Ptr<MapImplValueVector>,
    domains_3: Ptr<MapImplStringMap>,
) {
    rt::object!(
        Domain<Value>,
        t = Domain::<Value>::construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(domains)
    );
    rt::object!(t_2 = MapImplValueVector::construct_move(domains_2));
    rt::object!(t_3 = MapImplStringMap::construct_move(domains_3));
    ret.construct(t, t_2, t_3);
}

pub unsafe fn one_of_recursion_group(
    ret: Ptr<OneOfImplRecursionGroup>,
    domains: Ptr<AggregateOfImplSubType>,
    domains_2: Ptr<AggregateOfImplSubType>,
) {
    rt::object!(t = AggregateOfImplSubType::construct_move(domains));
    rt::object!(t_2 = AggregateOfImplSubType::construct_move(domains_2));
    ret.construct(t, t_2);
}

pub unsafe fn one_of_flag(
    ret: Ptr<OneOfImplFlag>,
    domains: Ptr<BitFlagCombinationOfImpl>,
    domains_2: Ptr<BitFlagCombinationOfImpl>,
) {
    ret.construct(
        Ptr::to(&mut rt::scoped(BitFlagCombinationOfImpl::new_move(domains)).0),
        Ptr::to(&mut rt::scoped(BitFlagCombinationOfImpl::new_move(domains_2)).0),
    );
}

pub unsafe fn one_of_i32(ret: Ptr<OneOfImplI32>, domains: Ptr<ElementOfImpl<i32>>, domains_2: Ptr<ArbitraryImpl<i32>>) {
    ret.construct(
        Ptr::to(&mut rt::scoped(ElementOfImpl::new_move(domains)).0),
        Ptr::to(&mut rt::scoped(ArbitraryImpl::new_move(domains_2)).0),
    );
}

pub unsafe fn one_of<T: Copy>(
    ret: Ptr<
        OneOfImpl<
            ElementOfImpl<vector<T, allocator<T>>>,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    OneOfImplI8,
                    T,
                    TupleI8Variant,
                    TupleOneOfImpl<OneOfImplI8>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
            >,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    InRangeImpl<i8>,
                    T,
                    TupleI8,
                    TupleInRangeImpl<InRangeImpl<i8>>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8, allocator<TupleI8>>,
            >,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                ArbitraryImpl<T>,
                vector<T, allocator<T>>,
                ContainerDictionary<vector<T, allocator<T>>>,
                optional::optional<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
            vector<T, allocator<T>>,
        >,
    >,
    domains: Ptr<ElementOfImpl<vector<T, allocator<T>>>>,
    domains_2: Ptr<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<
                ArbitraryBytesClosure<T>,
                OneOfImplI8,
                T,
                TupleI8Variant,
                TupleOneOfImpl<OneOfImplI8>,
                vector<T, allocator<T>>,
            >,
            list<TupleI8Variant, allocator<TupleI8Variant>>,
        >,
    >,
    domains_3: Ptr<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<
                ArbitraryBytesClosure<T>,
                InRangeImpl<i8>,
                T,
                TupleI8,
                TupleInRangeImpl<InRangeImpl<i8>>,
                vector<T, allocator<T>>,
            >,
            list<TupleI8, allocator<TupleI8>>,
        >,
    >,
    domains_4: Ptr<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            ArbitraryImpl<T>,
            vector<T, allocator<T>>,
            ContainerDictionary<vector<T, allocator<T>>>,
            optional::optional<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_move_base<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                >,
            >,
        >,
    >,
) where
    DomainModel<
        OneOfImpl<
            ElementOfImpl<vector<T, allocator<T>>>,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    OneOfImplI8,
                    T,
                    TupleI8Variant,
                    TupleOneOfImpl<OneOfImplI8>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
            >,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    InRangeImpl<i8>,
                    T,
                    TupleI8,
                    TupleInRangeImpl<InRangeImpl<i8>>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8, allocator<TupleI8>>,
            >,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                ArbitraryImpl<T>,
                vector<T, allocator<T>>,
                ContainerDictionary<vector<T, allocator<T>>>,
                optional::optional<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
            vector<T, allocator<T>>,
        >,
        vector<T, allocator<T>>,
    >: rt::Destroy
        + domain_base::Construct<
            OneOfImpl<
                ElementOfImpl<vector<T, allocator<T>>>,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        OneOfImplI8,
                        T,
                        TupleI8Variant,
                        TupleOneOfImpl<OneOfImplI8>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        InRangeImpl<i8>,
                        T,
                        TupleI8,
                        TupleInRangeImpl<InRangeImpl<i8>>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8, allocator<TupleI8>>,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    ArbitraryImpl<T>,
                    vector<T, allocator<T>>,
                    ContainerDictionary<vector<T, allocator<T>>>,
                    optional::optional<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_move_base<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                        >,
                    >,
                >,
                vector<T, allocator<T>>,
            >,
        >,
    ElementOfImpl<vector<T, allocator<T>>>: rt::Destroy,
    SequenceContainerOfImpl<
        vector<T, allocator<T>>,
        MapImpl<
            ArbitraryBytesClosure<T>,
            OneOfImplI8,
            T,
            TupleI8Variant,
            TupleOneOfImpl<OneOfImplI8>,
            vector<T, allocator<T>>,
        >,
        list<TupleI8Variant, allocator<TupleI8Variant>>,
    >: rt::Destroy,
    SequenceContainerOfImpl<
        vector<T, allocator<T>>,
        MapImpl<
            ArbitraryBytesClosure<T>,
            InRangeImpl<i8>,
            T,
            TupleI8,
            TupleInRangeImpl<InRangeImpl<i8>>,
            vector<T, allocator<T>>,
        >,
        list<TupleI8, allocator<TupleI8>>,
    >: rt::Destroy,
    SequenceContainerOfImpl<
        vector<T, allocator<T>>,
        ArbitraryImpl<T>,
        vector<T, allocator<T>>,
        ContainerDictionary<vector<T, allocator<T>>>,
        optional::optional<
            DictionaryEntry<vector<T, allocator<T>>>,
            __optional_move_base<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
            >,
        >,
    >: rt::Destroy,
    __policy_func<
        unsafe fn(*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>, *const __policy_storage),
    >: NewMove + functional::New,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
{
    rt::scoped!(
        ElementOfImpl<vector<T, allocator<T>>>,
        t = <ElementOfImpl<vector<T, allocator<T>>>>::new_move(domains)
    );
    rt::object!(
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<
                ArbitraryBytesClosure<T>,
                OneOfImplI8,
                T,
                TupleI8Variant,
                TupleOneOfImpl<OneOfImplI8>,
                vector<T, allocator<T>>,
            >,
            list<TupleI8Variant, allocator<TupleI8Variant>>,
        >,
        t_4 = <SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<
                ArbitraryBytesClosure<T>,
                OneOfImplI8,
                T,
                TupleI8Variant,
                TupleOneOfImpl<OneOfImplI8>,
                vector<T, allocator<T>>,
            >,
            list<TupleI8Variant, allocator<TupleI8Variant>>,
        >>::construct_move(domains_2)
    );
    rt::object!(
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<
                ArbitraryBytesClosure<T>,
                InRangeImpl<i8>,
                T,
                TupleI8,
                TupleInRangeImpl<InRangeImpl<i8>>,
                vector<T, allocator<T>>,
            >,
            list<TupleI8, allocator<TupleI8>>,
        >,
        t_2 = <SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<
                ArbitraryBytesClosure<T>,
                InRangeImpl<i8>,
                T,
                TupleI8,
                TupleInRangeImpl<InRangeImpl<i8>>,
                vector<T, allocator<T>>,
            >,
            list<TupleI8, allocator<TupleI8>>,
        >>::construct_move(domains_3)
    );
    rt::object!(
        t_3 = SequenceContainerOfImpl::<
            vector<T, allocator<T>>,
            ArbitraryImpl<T>,
            vector<T, allocator<T>>,
            ContainerDictionary<vector<T, allocator<T>>>,
            optional::optional<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_move_base<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                >,
            >,
        >::construct_move(domains_4)
    );
    ret.construct(t.p(), t_4, t_2, t_3);
}

pub unsafe fn one_of_u32(ret: Ptr<OneOfImplU32>, domains: Ptr<ElementOfImpl<u32>>, domains_2: Ptr<InRangeImpl<u32>>) {
    rt::scoped!(ElementOfImpl<u32>, t = ElementOfImpl::new_move(domains));
    rt::object!(t_2 = InRangeImpl::<u32>::construct_move(domains_2));
    ret.construct(t.p(), t_2);
}

pub unsafe fn one_of_fuzz_ext_mul_pairwise_tree(
    ret: Ptr<OneOfImplExtMulPairwiseTreeClosure>,
    domains: Ptr<ElementOfImpl<FuzzExtMulPairwiseTree>>,
    domains_2: Ptr<ElementOfImpl<FuzzExtMulPairwiseTree>>,
    domains_3: Ptr<MapImplWasmOpcode>,
) {
    rt::scoped!(ElementOfImpl<FuzzExtMulPairwiseTree>, t = ElementOfImpl::new_move(domains));
    rt::scoped!(ElementOfImpl<FuzzExtMulPairwiseTree>, t_2 = ElementOfImpl::new_move(domains_2));
    rt::object!(t_3 = MapImplWasmOpcode::construct_move(domains_3));
    ret.construct(t.p(), t_2.p(), t_3);
}

pub unsafe fn one_of_i8(ret: Ptr<OneOfImplI8>, domains: Ptr<InRangeImpl<i8>>, domains_2: Ptr<ElementOfImpl<i8>>) {
    rt::object!(t = InRangeImpl::<i8>::construct_move(domains));
    rt::scoped!(ElementOfImpl<i8>, t_2 = ElementOfImpl::new_move(domains_2));
    ret.construct(t, t_2.p());
}

pub unsafe fn one_of_constructor_of_closure(
    ret: Ptr<OneOfImplConstructorOfClosure>,
    domains: Ptr<MapImplNumTypeVariant>,
    domains_2: Ptr<MapImplNumType>,
) {
    rt::object!(t = MapImplNumTypeVariant::construct_move(domains));
    rt::object!(t_2 = MapImplNumType::construct_move(domains_2));
    ret.construct(t, t_2);
}

/// filter(predicate, inner) combinator creates a domain that filters out values
/// with `predicate` from an `inner` domain.
///
/// IMPORTANT: Use this only to filter out a small subset of the original domain,
/// otherwise fuzzing won't be effective.
///
/// Example usage:
///
///   filter([](int x) { return x != kSentinel; }, Arbitrary<int>())
pub unsafe fn filter<Inner: Copy, Pred: Copy, T: Copy, U: Copy>(
    ret: Ptr<FilterImpl<T>>,
    predicate: Pred,
    inner: Ptr<Inner>,
) where
    unique_ptr<DomainModel<Inner, T>, default_delete<DomainModel<Inner, T>>>: rt::Destroy,
    DomainModel<FilterImpl<T>, T>: rt::Destroy + domain_base::Construct<FilterImpl<T>>,
    function_2<*const T>: rt::Destroy,
    Domain<T>: rt::Destroy + Assign<(), (), (), (), (), (), (), (), (), ()>,
    __policy_func<unsafe fn(*const __policy_storage, *const T) -> bool>: ConstructPickRelatedClosure<Pred> + NewMove_2,
    DomainModel<Inner, T>: memory::Construct<Inner>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
{
    rt::object!(function_2<*const T>, t = <function_2<*const T>>::construct_2::<Pred>(predicate));
    rt::scoped!(Domain<T>, t_2 = Domain::<T>::new::<Inner, U>(inner.cast()));
    ret.construct(t, t_2.p());
}

/// in_range(min, max) represents any value between [min, max], closed interval.
/// Supports integral and floating point types.
///
/// Example usage:
///
///   in_range(0.0, 1.0)  // Any probability value.
pub unsafe fn in_range<T: Copy>(ret: Ptr<InRangeImpl<T>>, min: T, max: T)
where
    InRangeImpl<T>: ConstructWithMin<T>,
{
    <InRangeImpl<T> as ConstructWithMin<T>>::construct(&ret, min, max);
}

pub trait ConstructWithMin<T>: Sized {
    unsafe fn construct(&self, min: T, max: T);
}

/// bit_flag_combination_of(flags) represents any combination of binary `flags` via
/// bitwise operations.
///
/// Example usage:
///
///   enum Options {
///     kFirst  = 1 << 0,
///     Second = 1 << 1,
///     kThird  = 1 << 2,
///   };
///
///   bit_flag_combination_of({kFirst, kThird})
///
/// will includes {0, kFirst, kThird,  kFirst | kThird}.
pub unsafe fn bit_flag_combination_of(ret: Ptr<BitFlagCombinationOfImpl>, flags: initializer_list<i32>) {
    ret.construct(make_span(flags.begin(), flags.end()));
}

/// container_of<T>(inner) combinator creates a domain for a container T (eg, a
/// std::vector, std::set, etc) where elements are created from `inner`.
///
/// Example usage:
///
///   container_of<std::vector<int>>(in_range(1, 2021))
///
/// The domain also supports customizing the minimum and maximum size via the
/// `with_size`, `with_min_size` and `with_max_size` functions. Eg:
///
///   container_of<std::vector<int>>(Arbitrary<int>()).with_max_size(5)
pub unsafe fn container_of_2<T: Copy, Inner: Copy, U: Copy>(
    ret: Ptr<AssociativeContainerOfImpl<T, Inner, U>>,
    inner: Ptr<Inner>,
) where
    Inner: rt::Destroy + Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>,
    ContainerOfImplBase<AssociativeContainerOfImpl<T, Inner, U>, T, Inner, list<U, allocator<U>>>:
        container_of_impl::Construct<Inner>,
{
    rt::object!(Inner, t = <Inner as Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>>::ctor(inner));
    ret.construct(t);
}

pub unsafe fn container_of<T: Copy, Inner: Copy, U: Copy, V: Copy, W: Copy>(
    ret: Ptr<SequenceContainerOfImpl<T, Inner, U, V, W>>,
    inner: Ptr<Inner>,
) where
    Inner: rt::Destroy + Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>,
    ContainerOfImplBase<SequenceContainerOfImpl<T, Inner, U, V, W>, T, Inner, U, V, W>:
        container_of_impl::Construct<Inner>,
{
    rt::object!(Inner, t = <Inner as Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>>::ctor(inner));
    ret.construct_with_(t);
}

pub unsafe fn container_of_vector<T: Copy>(
    ret: Ptr<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            ArbitraryImpl<T>,
            vector<T, allocator<T>>,
            ContainerDictionary<vector<T, allocator<T>>>,
            optional::optional<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_move_base<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                >,
            >,
        >,
    >,
    inner: Ptr<ArbitraryImpl<T>>,
) where
    DomainModel<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            ArbitraryImpl<T>,
            vector<T, allocator<T>>,
            ContainerDictionary<vector<T, allocator<T>>>,
            optional::optional<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_move_base<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                >,
            >,
        >,
        vector<T, allocator<T>>,
    >: rt::Destroy
        + domain_base::Construct<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                ArbitraryImpl<T>,
                vector<T, allocator<T>>,
                ContainerDictionary<vector<T, allocator<T>>>,
                optional::optional<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
        >,
    ArbitraryImpl<T>: rt::Destroy,
    __policy_func<
        unsafe fn(*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>, *const __policy_storage),
    >: functional::New,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
{
    ret.construct_with_arbitrary_impl(Ptr::to(&mut rt::scoped(ArbitraryImpl::<T>::new_move(inner)).0));
}

pub unsafe fn container_of_synthetic_module_kind(
    ret: Ptr<SequenceContainerOfImplSyntheticModuleKind>,
    inner: Ptr<ElementOfImpl<SyntheticModuleKind>>,
) {
    ret.construct_with_synthetic_module_kind(Ptr::to(&mut rt::scoped(ElementOfImpl::new_move(inner)).0));
}

pub trait Ctor<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>: Sized {
    unsafe fn ctor(&self, other: Ptr<Self>);
}

#[inline]
pub unsafe fn ascii_char(ret: Ptr<InRangeImpl<i8>>) { in_range(ret, 0, 127); }

#[inline]
pub unsafe fn printable_ascii_char(ret: Ptr<InRangeImpl<i8>>) { in_range(ret, 32, 126); }

/// string_of(inner) combinator creates a `std::string` domain with characters of
/// the `inner` domain.
///
/// Example usage:
///
///   string_of(ascii_char())
#[inline]
pub unsafe fn string_of(ret: Ptr<SequenceContainerOfImplI8InRangeImpl>, inner: Ptr<InRangeImpl<i8>>) {
    rt::object!(t = InRangeImpl::<i8>::construct_move(inner));
    container_of(ret, t);
}

/// ascii_string() represents `std::string`-s composed of ASCII characters.
#[inline]
pub unsafe fn ascii_string(ret: Ptr<SequenceContainerOfImplI8InRangeImpl>) {
    rt::object!(InRangeImpl<i8>, t = ascii_char());
    string_of(ret, t);
}

/// struct_of<T>(inner...) combinator creates a user-defined type `T` domain with
/// fields of the `inner...` domains.
///
/// Example usage:
///
///   struct Thing {
///     int id;
///     std::string name;
///   };
///
///   struct_of<MyType>(in_range(0, 10), Arbitrary<std::string>())
pub unsafe fn struct_of_driver_action_spec(
    ret: Ptr<AggregateOfImplDriverActionKind>,
    inner: Ptr<ElementOfImpl<DriverActionKind>>,
    inner_2: Ptr<ArbitraryImpl<u8>>,
) {
    ret.construct(
        IN_PLACE,
        Ptr::to(&mut rt::scoped(ElementOfImpl::new_move(inner)).0),
        Ptr::to(&mut rt::scoped(ArbitraryImpl::new_move(inner_2)).0),
    );
}

pub unsafe fn struct_of_edge_spec(
    ret: Ptr<AggregateOfImplU8>,
    inner: Ptr<ArbitraryImpl<u8>>,
    inner_2: Ptr<ElementOfImpl<EdgeKind>>,
) {
    ret.construct(
        IN_PLACE,
        Ptr::to(&mut rt::scoped(ArbitraryImpl::new_move(inner)).0),
        Ptr::to(&mut rt::scoped(ElementOfImpl::new_move(inner_2)).0),
    );
}

pub unsafe fn struct_of_module_graph_spec(
    ret: Ptr<AggregateOfImplDriverActionSpec>,
    inner: Ptr<SequenceContainerOfImplSourceModuleSpec>,
    inner_2: Ptr<SequenceContainerOfImplSyntheticModuleKind>,
    inner_3: Ptr<SequenceContainerOfImplDriverActionSpec>,
) {
    rt::object!(t = SequenceContainerOfImplSourceModuleSpec::construct_move(inner));
    rt::object!(t_2 = SequenceContainerOfImplSyntheticModuleKind::construct_move(inner_2));
    rt::object!(t_3 = SequenceContainerOfImplDriverActionSpec::construct_move(inner_3));
    ret.construct(IN_PLACE, t, t_2, t_3);
}

pub unsafe fn struct_of_source_module_spec(
    ret: Ptr<AggregateOfImplU8InRangeImplSourceModuleSpec>,
    inner: Ptr<SequenceContainerOfImplEdgeSpec>,
    inner_2: Ptr<ElementOfImpl<DefaultExportKind>>,
    inner_3: Ptr<InRangeImpl<u8>>,
    inner_4: Ptr<AggregateOfImplU8ArbitraryImpl>,
    inner_5: Ptr<SequenceContainerOfImplStmtSpec>,
) {
    rt::object!(t = SequenceContainerOfImplEdgeSpec::construct_move(inner));
    rt::scoped!(ElementOfImpl<DefaultExportKind>, t_5 = ElementOfImpl::new_move(inner_2));
    rt::object!(t_2 = InRangeImpl::<u8>::construct_move(inner_3));
    rt::object!(t_3 = AggregateOfImplU8ArbitraryImpl::construct_move(inner_4));
    rt::object!(t_4 = SequenceContainerOfImplStmtSpec::construct_move(inner_5));
    ret.construct(IN_PLACE, t, t_5.p(), t_2, t_3, t_4);
}

pub unsafe fn struct_of_stmt_spec(
    ret: Ptr<AggregateOfImplOpKind>,
    inner: Ptr<ElementOfImpl<WrapperKind>>,
    inner_2: Ptr<ElementOfImpl<OpKind>>,
    inner_3: Ptr<ElementOfImpl<OpKind>>,
    inner_4: Ptr<ArbitraryImpl<u8>>,
) {
    ret.construct(
        IN_PLACE,
        Ptr::to(&mut rt::scoped(ElementOfImpl::new_move(inner)).0),
        Ptr::to(&mut rt::scoped(ElementOfImpl::new_move(inner_2)).0),
        Ptr::to(&mut rt::scoped(ElementOfImpl::new_move(inner_3)).0),
        Ptr::to(&mut rt::scoped(ArbitraryImpl::new_move(inner_4)).0),
    );
}

pub unsafe fn struct_of_then_export_spec(
    ret: Ptr<AggregateOfImplU8ArbitraryImpl>,
    inner: Ptr<ElementOfImpl<ThenSettleKind>>,
    inner_2: Ptr<ElementOfImpl<OpKind>>,
    inner_3: Ptr<ArbitraryImpl<u8>>,
) {
    ret.construct(
        IN_PLACE,
        Ptr::to(&mut rt::scoped(ElementOfImpl::new_move(inner)).0),
        Ptr::to(&mut rt::scoped(ElementOfImpl::new_move(inner_2)).0),
        Ptr::to(&mut rt::scoped(ArbitraryImpl::new_move(inner_3)).0),
    );
}

pub unsafe fn struct_of<T: Copy, Inner0: Copy, U: Copy, V: Copy>(
    ret: Ptr<AggregateOfImpl1<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, U, V>>,
    inner: Ptr<Inner0>,
) where
    Inner0: rt::Destroy + Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>,
    AggregateOfImpl1<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, U, V>: Construct<Inner0>,
{
    rt::object!(Inner0, t = <Inner0 as Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>>::ctor(inner));
    <AggregateOfImpl1<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, U, V> as Construct<Inner0>>::construct(
        &ret, IN_PLACE, t,
    );
}

pub unsafe fn struct_of_2<T: Copy, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy>(
    ret: Ptr<AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>>,
    inner: Ptr<Inner0>,
    inner_2: Ptr<Inner1>,
) where
    Inner0: rt::Destroy + Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>,
    Inner1: rt::Destroy + NewWithZone<Ptr<Inner1>, false, (), (), (), false>,
    AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>:
        ConstructConstructorOfClosure<Inner0, Inner1>,
{
    rt::object!(Inner0, t = <Inner0 as Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>>::ctor(inner));
    rt::scoped!(Inner1, t_2 = <Inner1 as NewWithZone<Ptr<Inner1>, false, (), (), (), false>>::new(inner_2));
    <AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V> as ConstructConstructorOfClosure<Inner0, Inner1>>::construct(&ret, IN_PLACE, t, t_2.p());
}

pub unsafe fn struct_of_function_type(
    ret: Ptr<AggregateOfImplValType>,
    inner: Ptr<SequenceContainerOfImplConstructorOfClosureValType>,
    inner_2: Ptr<SequenceContainerOfImplConstructorOfClosureValType>,
) {
    rt::object!(t = SequenceContainerOfImplConstructorOfClosureValType::construct_move(inner));
    rt::object!(t_2 = SequenceContainerOfImplConstructorOfClosureValType::construct_move(inner_2));
    ret.construct(IN_PLACE, t, t_2);
}

pub unsafe fn struct_of_num_type(ret: Ptr<AggregateOfImpl_2>, inner: Ptr<ElementOfImpl<ValueType>>) {
    ret.construct(IN_PLACE, Ptr::to(&mut rt::scoped(ElementOfImpl::new_move(inner)).0));
}

pub trait Construct<Inner0>: Sized {
    unsafe fn construct(&self, p1: in_place_t, inner: Ptr<Inner0>);
}

pub trait ConstructConstructorOfClosure<Inner0, Inner1>: Sized {
    unsafe fn construct(&self, p1: in_place_t, inner: Ptr<Inner0>, inner_2: Ptr<Inner1>);
}

/// pair_of(inner1, inner2) combinator creates a `std::pair` domain where the
/// first element is of `inner1` domain, and the second element is of `inner2`
/// domain.
///
/// Example usage:
///
///   pair_of(in_range(0, 10), Arbitrary<std::string>())
pub unsafe fn pair_of(
    ret: Ptr<AggregateOfImplStringValue>,
    inner1: Ptr<ArbitraryImplString>,
    inner2: Ptr<Domain<Value>>,
) {
    rt::object!(t = ArbitraryImplString::construct_move(inner1));
    rt::object!(
        Domain<Value>,
        t_2 = Domain::<Value>::construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(inner2)
    );
    ret.construct(IN_PLACE, t, t_2);
}

/// tuple_of(inner...) combinator creates a `std::tuple` domain with elements of
/// `inner...` domains.
///
/// Example usage:
///
///   tuple_of(in_range(0, 10), Arbitrary<std::string>())
pub unsafe fn tuple_of_fuzz_ext_mul_pairwise_tree(
    ret: Ptr<AggregateOfImplI32InRangeImplSimd128>,
    inner: Ptr<AggregateOfImplSimd128DomainSimd128Domain>,
    inner_2: Ptr<Domain<FuzzExtMulPairwiseTree>>,
    inner_3: Ptr<InRangeImpl<i32>>,
    inner_4: Ptr<ArbitraryImplBool>,
) {
    rt::object!(t = AggregateOfImplSimd128DomainSimd128Domain::construct_move(inner));
    rt::object!(
        Domain<FuzzExtMulPairwiseTree>,
        t_2 =
            Domain::<FuzzExtMulPairwiseTree>::construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(inner_2)
    );
    rt::object!(t_3 = InRangeImpl::<i32>::construct_move(inner_3));
    rt::scoped!(ArbitraryImplBool, t_4 = ArbitraryImplBool::new_move(inner_4));
    ret.construct(IN_PLACE, t, t_2, t_3, t_4.p());
}

pub unsafe fn tuple_of<Inner0: Copy, T: Copy, U: Copy, V: Copy>(
    ret: Ptr<AggregateOfImpl1<T, { RequireCustomCorpusType::No as i32 }, Inner0, U, V>>,
    inner: Ptr<Inner0>,
) where
    Inner0: rt::Destroy + Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>,
    AggregateOfImpl1<T, { RequireCustomCorpusType::No as i32 }, Inner0, U, V>: Construct<Inner0>,
{
    rt::object!(Inner0, t = <Inner0 as Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>>::ctor(inner));
    <AggregateOfImpl1<T, { RequireCustomCorpusType::No as i32 }, Inner0, U, V> as Construct<Inner0>>::construct(
        &ret, IN_PLACE, t,
    );
}

pub unsafe fn tuple_of_i32_arbitrary_impl(
    ret: Ptr<AggregateOfImplU8SequenceContainerOfImplBool>,
    inner: Ptr<ArbitraryImpl<i32>>,
    inner_2: Ptr<ArbitraryImpl<i32>>,
    inner_3: Ptr<SequenceContainerOfImplU8>,
    inner_4: Ptr<ArbitraryImplBool>,
) {
    rt::scoped!(ArbitraryImpl<i32>, t = ArbitraryImpl::new_move(inner));
    rt::scoped!(ArbitraryImpl<i32>, t_2 = ArbitraryImpl::new_move(inner_2));
    rt::object!(t_3 = SequenceContainerOfImplU8::construct_move(inner_3));
    rt::scoped!(ArbitraryImplBool, t_4 = ArbitraryImplBool::new_move(inner_4));
    ret.construct(IN_PLACE, t.p(), t_2.p(), t_3, t_4.p());
}

pub unsafe fn tuple_of_u8_vector(
    ret: Ptr<AggregateOfImplU8SequenceContainerOfImplI32>,
    inner: Ptr<ArbitraryImpl<i32>>,
    inner_2: Ptr<ArbitraryImpl<i32>>,
    inner_3: Ptr<SequenceContainerOfImplU8>,
) {
    rt::scoped!(ArbitraryImpl<i32>, t = ArbitraryImpl::new_move(inner));
    rt::scoped!(ArbitraryImpl<i32>, t_2 = ArbitraryImpl::new_move(inner_2));
    rt::object!(t_3 = SequenceContainerOfImplU8::construct_move(inner_3));
    ret.construct(IN_PLACE, t.p(), t_2.p(), t_3);
}

pub unsafe fn tuple_of_2<Inner0: Copy, Inner1: Copy, T: Copy, U: Copy, V: Copy>(
    ret: Ptr<AggregateOfImpl<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, U, V>>,
    inner: Ptr<Inner0>,
    inner_2: Ptr<Inner1>,
) where
    Inner0: rt::Destroy + Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>,
    Inner1: rt::Destroy + Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>,
    AggregateOfImpl<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, U, V>: ConstructString<Inner0, Inner1>,
{
    rt::object!(Inner0, t = <Inner0 as Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>>::ctor(inner));
    rt::object!(Inner1, t_2 = <Inner1 as Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>>::ctor(inner_2));
    <AggregateOfImpl<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, U, V> as ConstructString<
        Inner0,
        Inner1,
    >>::construct(&ret, IN_PLACE, t, t_2);
}

pub unsafe fn tuple_of_float32_2(
    ret: Ptr<AggregateOfImplFloat32>,
    inner: Ptr<ElementOfImplWasmOpcode>,
    inner_2: Ptr<Domain<Float32>>,
    inner_3: Ptr<Domain<Float32>>,
) {
    rt::scoped!(ElementOfImplWasmOpcode, t = ElementOfImplWasmOpcode::new_move(inner));
    rt::object!(
        Domain<Float32>,
        t_3 = Domain::<Float32>::construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(inner_2)
    );
    rt::object!(
        Domain<Float32>,
        t_2 = Domain::<Float32>::construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(inner_3)
    );
    ret.construct(IN_PLACE, t.p(), t_3, t_2);
}

pub unsafe fn tuple_of_float32(
    ret: Ptr<AggregateOfImplWasmOpcode>,
    inner: Ptr<ElementOfImplWasmOpcode>,
    inner_2: Ptr<Domain<Float32>>,
) {
    rt::scoped!(ElementOfImplWasmOpcode, t = ElementOfImplWasmOpcode::new_move(inner));
    rt::object!(
        Domain<Float32>,
        t_2 = Domain::<Float32>::construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(inner_2)
    );
    ret.construct(IN_PLACE, t.p(), t_2);
}

pub unsafe fn tuple_of_simd128(
    ret: Ptr<AggregateOfImplI32InRangeImplWasmOpcode>,
    inner: Ptr<ElementOfImplWasmOpcode>,
    inner_2: Ptr<AggregateOfImplSimd128DomainSimd128>,
    inner_3: Ptr<InRangeImpl<i32>>,
    inner_4: Ptr<ArbitraryImplBool>,
) {
    rt::scoped!(ElementOfImplWasmOpcode, t = ElementOfImplWasmOpcode::new_move(inner));
    rt::object!(t_3 = AggregateOfImplSimd128DomainSimd128::construct_move(inner_2));
    rt::object!(t_2 = InRangeImpl::<i32>::construct_move(inner_3));
    rt::scoped!(ArbitraryImplBool, t_4 = ArbitraryImplBool::new_move(inner_4));
    ret.construct(IN_PLACE, t.p(), t_3, t_2, t_4.p());
}

pub unsafe fn tuple_of_wasm_opcode(
    ret: Ptr<AggregateOfImplSimd128DomainFuzzBinopOp>,
    inner: Ptr<ElementOfImplWasmOpcode>,
    inner_2: Ptr<ElementOfImplWasmOpcode>,
    inner_3: Ptr<Domain<Simd128>>,
    inner_4: Ptr<FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>>,
) {
    rt::scoped!(ElementOfImplWasmOpcode, t = ElementOfImplWasmOpcode::new_move(inner));
    rt::scoped!(ElementOfImplWasmOpcode, t_3 = ElementOfImplWasmOpcode::new_move(inner_2));
    rt::object!(
        Domain<Simd128>,
        t_4 = Domain::<Simd128>::construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(inner_3)
    );
    rt::object!(t_2 = FilterImpl::<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>::construct_move(inner_4));
    ret.construct(IN_PLACE, t.p(), t_3.p(), t_4, t_2);
}

pub unsafe fn tuple_of_u8_array(
    ret: Ptr<AggregateOfImplWasmOpcodeElementOfImplSimd128>,
    inner: Ptr<ElementOfImplWasmOpcode>,
    inner_2: Ptr<ElementOfImplWasmOpcode>,
    inner_3: Ptr<ElementOfImplWasmOpcode>,
    inner_4: Ptr<AggregateOfImplSimd128DomainSimd128Domain>,
    inner_5: Ptr<AggregateOfImplU8InRangeImplU8>,
    inner_6: Ptr<AggregateOfImplU8InRangeImplU8>,
    inner_7: Ptr<AggregateOfImplU8InRangeImplU8>,
    inner_8: Ptr<AggregateOfImplU8InRangeImplU8>,
    inner_9: Ptr<AggregateOfImplU8InRangeImplU8>,
    inner_10: Ptr<AggregateOfImplU8InRangeImplU8>,
    inner_11: Ptr<InRangeImpl<i32>>,
    inner_12: Ptr<ArbitraryImplBool>,
) {
    rt::scoped!(ElementOfImplWasmOpcode, t = ElementOfImplWasmOpcode::new_move(inner));
    rt::scoped!(ElementOfImplWasmOpcode, t_9 = ElementOfImplWasmOpcode::new_move(inner_2));
    rt::scoped!(ElementOfImplWasmOpcode, t_10 = ElementOfImplWasmOpcode::new_move(inner_3));
    rt::object!(t_11 = AggregateOfImplSimd128DomainSimd128Domain::construct_move(inner_4));
    rt::object!(t_2 = AggregateOfImplU8InRangeImplU8::construct_move(inner_5));
    rt::object!(t_3 = AggregateOfImplU8InRangeImplU8::construct_move(inner_6));
    rt::object!(t_4 = AggregateOfImplU8InRangeImplU8::construct_move(inner_7));
    rt::object!(t_5 = AggregateOfImplU8InRangeImplU8::construct_move(inner_8));
    rt::object!(t_6 = AggregateOfImplU8InRangeImplU8::construct_move(inner_9));
    rt::object!(t_7 = AggregateOfImplU8InRangeImplU8::construct_move(inner_10));
    rt::object!(t_8 = InRangeImpl::<i32>::construct_move(inner_11));
    rt::scoped!(ArbitraryImplBool, t_12 = ArbitraryImplBool::new_move(inner_12));
    ret.construct(IN_PLACE, t.p(), t_9.p(), t_10.p(), t_11, t_2, t_3, t_4, t_5, t_6, t_7, t_8, t_12.p());
}

pub unsafe fn tuple_of_i32_element_of_impl(
    ret: Ptr<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode>,
    inner: Ptr<ElementOfImplWasmOpcode>,
    inner_2: Ptr<ElementOfImplWasmOpcode>,
    inner_3: Ptr<ElementOfImplWasmOpcode>,
    inner_4: Ptr<ElementOfImplWasmOpcode>,
    inner_5: Ptr<AggregateOfImplSimd128>,
    inner_6: Ptr<OneOfImplI32>,
    inner_7: Ptr<InRangeImpl<u8>>,
    inner_8: Ptr<InRangeImpl<i32>>,
    inner_9: Ptr<ArbitraryImplBool>,
) {
    rt::scoped!(ElementOfImplWasmOpcode, t = ElementOfImplWasmOpcode::new_move(inner));
    rt::scoped!(ElementOfImplWasmOpcode, t_5 = ElementOfImplWasmOpcode::new_move(inner_2));
    rt::scoped!(ElementOfImplWasmOpcode, t_6 = ElementOfImplWasmOpcode::new_move(inner_3));
    rt::scoped!(ElementOfImplWasmOpcode, t_7 = ElementOfImplWasmOpcode::new_move(inner_4));
    rt::object!(t_8 = AggregateOfImplSimd128::construct_move(inner_5));
    rt::object!(t_2 = OneOfImplI32::construct_move(inner_6));
    rt::object!(t_3 = InRangeImpl::<u8>::construct_move(inner_7));
    rt::object!(t_4 = InRangeImpl::<i32>::construct_move(inner_8));
    rt::scoped!(ArbitraryImplBool, t_9 = ArbitraryImplBool::new_move(inner_9));
    ret.construct(IN_PLACE, t.p(), t_5.p(), t_6.p(), t_7.p(), t_8, t_2, t_3, t_4, t_9.p());
}

pub unsafe fn tuple_of_vector_domain<T: Copy>(
    ret: Ptr<
        AggregateOfImpl3<
            tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            { RequireCustomCorpusType::No as i32 },
            InGrammarImpl,
            Domain<Flags<i32, i32, i32>>,
            Domain<vector<T, allocator<T>>>,
            ASTNode,
        >,
    >,
    inner: Ptr<InGrammarImpl>,
    inner_2: Ptr<Domain<Flags<i32, i32, i32>>>,
    inner_3: Ptr<Domain<vector<T, allocator<T>>>>,
) where
    unique_ptr<
        TypedDomainConcept<vector<T, allocator<T>>>,
        default_delete<TypedDomainConcept<vector<T, allocator<T>>>>,
    >: rt::Destroy,
    DomainModel<
        AggregateOfImpl3<
            tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            { RequireCustomCorpusType::No as i32 },
            InGrammarImpl,
            Domain<Flags<i32, i32, i32>>,
            Domain<vector<T, allocator<T>>>,
            ASTNode,
        >,
        tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
    >: rt::Destroy
        + domain_base::Construct<
            AggregateOfImpl3<
                tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                { RequireCustomCorpusType::No as i32 },
                InGrammarImpl,
                Domain<Flags<i32, i32, i32>>,
                Domain<vector<T, allocator<T>>>,
                ASTNode,
            >,
        >,
    Domain<vector<T, allocator<T>>>: rt::Destroy,
    __policy_func<
        unsafe fn(
            *mut vector<
                tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                allocator<tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>>,
            >,
            *const __policy_storage,
        ),
    >: functional::New,
{
    rt::scoped!(InGrammarImpl, t = InGrammarImpl::new_move(inner));
    rt::object!(
        Domain<Flags<i32, i32, i32>>,
        t_3 = Domain::<Flags<i32, i32, i32>>::construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(inner_2)
    );
    rt::object!(
        Domain<vector<T, allocator<T>>>,
        t_2 = Domain::<vector<T, allocator<T>>>::construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(
            inner_3
        )
    );
    ret.construct(IN_PLACE, t.p(), t_3, t_2);
}

pub trait ConstructString<Inner0, Inner1>: Sized {
    unsafe fn construct(&self, p1: in_place_t, inner: Ptr<Inner0>, inner_2: Ptr<Inner1>);
}

/// variant_of(inner...) combinator creates a `std::variant` domain with elements
/// of `inner...` domains.
///
/// Example usage:
///
///   variant_of(in_range(0, 10), Arbitrary<std::string>())
///
/// variant_of<T>(inner...) allows specifying a custom variant type `T`.
///
/// Example usage:
///
///   variant_of<absl::variant<int,std::string>>(in_range(0, 10),
///                                             Arbitrary<std::string>())
///
/// `T` can be an instantiation of `std::variant` or any other class that matches
/// its API. E.g., `absl::variant`.
pub unsafe fn variant_of_generic_kind(
    ret: Ptr<VariantOfImplGenericKind>,
    inner: Ptr<ElementOfImplGenericKind>,
    inner_2: Ptr<InRangeImpl<u32>>,
) {
    rt::scoped!(ElementOfImplGenericKind, t = ElementOfImplGenericKind::new_move(inner));
    rt::object!(t_2 = InRangeImpl::<u32>::construct_move(inner_2));
    ret.construct(IN_PLACE, t.p(), t_2);
}

pub unsafe fn variant_of_function_type(
    ret: Ptr<VariantOfImplFunctionType>,
    inner: Ptr<AggregateOfImplValType>,
    inner_2: Ptr<AggregateOfImplFieldType>,
    inner_3: Ptr<AggregateOfImplYes>,
) {
    rt::object!(t = AggregateOfImplValType::construct_move(inner));
    rt::object!(t_2 = AggregateOfImplFieldType::construct_move(inner_2));
    rt::object!(t_3 = AggregateOfImplYes::construct_move(inner_3));
    ret.construct(IN_PLACE, t, t_2, t_3);
}

pub unsafe fn variant_of_num_type(
    ret: Ptr<VariantOfImplNumType>,
    inner: Ptr<AggregateOfImpl_2>,
    inner_2: Ptr<MapImplSharedFlag>,
) {
    rt::object!(t = AggregateOfImpl_2::construct_move(inner));
    rt::object!(t_2 = MapImplSharedFlag::construct_move(inner_2));
    ret.construct(IN_PLACE, t, t_2);
}

pub unsafe fn variant_of_num_type_2(
    ret: Ptr<VariantOfImplNumType>,
    inner: Ptr<AggregateOfImpl_2>,
    inner_2: Ptr<MapImplSharedFlag>,
) {
    rt::object!(t = AggregateOfImpl_2::construct_move(inner));
    rt::object!(t_2 = MapImplSharedFlag::construct_move(inner_2));
    variant_of_num_type(ret, t, t_2);
}

pub unsafe fn variant_of_generic_kind_2(
    ret: Ptr<VariantOfImplGenericKind>,
    inner: Ptr<ElementOfImplGenericKind>,
    inner_2: Ptr<InRangeImpl<u32>>,
) {
    rt::scoped!(ElementOfImplGenericKind, t = ElementOfImplGenericKind::new_move(inner));
    rt::object!(t_2 = InRangeImpl::<u32>::construct_move(inner_2));
    variant_of_generic_kind(ret, t.p(), t_2);
}

/// Map(mapper, inner...) combinator creates a domain that uses the `mapper`
/// function to map the values created by the `inner...` domains.
/// Example usage:
///
///   Map([](int i) { return 2 * i; }, Arbitrary<int>())
///
/// Note: `Map` doesn't support seeds. See `reversible_map` if you needs seeds.
pub unsafe fn map_bool(
    ret: Ptr<MapImplBool>,
    mapper: ArbitraryJsonPrimitiveClosure<bool>,
    inner: Ptr<ArbitraryImplBool>,
) {
    ret.construct(mapper, Ptr::to(&mut rt::scoped(ArbitraryImplBool::new_move(inner)).0));
}

pub unsafe fn map_f64(ret: Ptr<MapImplF64>, mapper: ArbitraryJsonPrimitiveClosure<f64>, inner: Ptr<ArbitraryImplF64>) {
    ret.construct(mapper, Ptr::to(&mut rt::scoped(ArbitraryImplF64::new_move(inner)).0));
}

pub unsafe fn map<Mapper: Copy, Inner0: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    ret: Ptr<MapImpl<Mapper, Inner0, T, U, V, W>>,
    mapper: Mapper,
    inner: Ptr<Inner0>,
) where
    Inner0: rt::Destroy + Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>,
    MapImpl<Mapper, Inner0, T, U, V, W>: ConstructWithMapper<Mapper, Inner0>,
{
    rt::object!(Inner0, t = <Inner0 as Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>>::ctor(inner));
    <MapImpl<Mapper, Inner0, T, U, V, W> as ConstructWithMapper<Mapper, Inner0>>::construct(&ret, mapper, t);
}

pub unsafe fn map_wasm_opcode(
    ret: Ptr<MapImplWasmOpcode>,
    mapper: ExtMulPairwiseTreeClosure,
    inner: Ptr<ElementOfImplWasmOpcode>,
    inner_2: Ptr<ElementOfImplWasmOpcode>,
    inner_3: Ptr<InRangeImpl<u8>>,
    inner_4: Ptr<InRangeImpl<u8>>,
    inner_5: Ptr<ElementOfImplWasmOpcode>,
    inner_6: Ptr<ElementOfImplWasmOpcode>,
    inner_7: Ptr<InRangeImpl<u8>>,
    inner_8: Ptr<InRangeImpl<u8>>,
    inner_9: Ptr<ElementOfImplWasmOpcode>,
    inner_10: Ptr<InRangeImpl<u8>>,
    inner_11: Ptr<ArbitraryImplBool>,
    inner_12: Ptr<ElementOfImplWasmOpcode>,
    inner_13: Ptr<ArbitraryImplBool>,
) {
    rt::scoped!(ElementOfImplWasmOpcode, t = ElementOfImplWasmOpcode::new_move(inner));
    rt::scoped!(ElementOfImplWasmOpcode, t_6 = ElementOfImplWasmOpcode::new_move(inner_2));
    rt::object!(t_7 = InRangeImpl::<u8>::construct_move(inner_3));
    rt::object!(t_2 = InRangeImpl::<u8>::construct_move(inner_4));
    rt::scoped!(ElementOfImplWasmOpcode, t_8 = ElementOfImplWasmOpcode::new_move(inner_5));
    rt::scoped!(ElementOfImplWasmOpcode, t_9 = ElementOfImplWasmOpcode::new_move(inner_6));
    rt::object!(t_3 = InRangeImpl::<u8>::construct_move(inner_7));
    rt::object!(t_4 = InRangeImpl::<u8>::construct_move(inner_8));
    rt::scoped!(ElementOfImplWasmOpcode, t_10 = ElementOfImplWasmOpcode::new_move(inner_9));
    rt::object!(t_5 = InRangeImpl::<u8>::construct_move(inner_10));
    rt::scoped!(ArbitraryImplBool, t_11 = ArbitraryImplBool::new_move(inner_11));
    rt::scoped!(ElementOfImplWasmOpcode, t_12 = ElementOfImplWasmOpcode::new_move(inner_12));
    rt::scoped!(ArbitraryImplBool, t_13 = ArbitraryImplBool::new_move(inner_13));
    ret.construct(
        mapper,
        t.p(),
        t_6.p(),
        t_7,
        t_2,
        t_8.p(),
        t_9.p(),
        t_3,
        t_4,
        t_10.p(),
        t_5,
        t_11.p(),
        t_12.p(),
        t_13.p(),
    );
}

pub trait ConstructWithMapper<Mapper, Inner0>: Sized {
    unsafe fn construct(&self, mapper: Mapper, inner: Ptr<Inner0>);
}

/// reversible_map(mapper, inv_mapper, inner...) combinator creates a domain that
/// uses the `mapper` function to map the values created by the `inner...`
/// domains, and it uses the `inv_mapper` function to map the domain values back
/// into the `inner...` domains. This enables seed support via the `.WithSeeds()`
/// methods.
///
/// The return type of `inv_mapper` should be `std::optional<std::tuple<T...>>`,
/// where `T...` are the input types of `mapper`. Note that `std::tuple` is
/// necessary even if `mapper` has a single parameter.
///
/// Example:
///
///   reversible_map(
///       [](double real, double imag) {
///         return std::complex<double>{real, imag};
///       },
///       [](std::complex<double> z) {
///         return std::optional{std::tuple{z.real(), z.imag()}};
///       },
///       Arbitrary<double>(), Arbitrary<double>())
///
/// The function `mapper` doesn't necessarily need to be one-to-one. If it isn't
/// and it maps several inner domain tuples to the same value `y`, then
/// `inv_mapper` can map `y` back to any of these inner domain tuples.
///
/// Example:
///
///   reversible_map([](int a, int b) { return std::max(a, b); },
///                 [](int c) {
///                   return std::optional{std::tuple{c, c}};
///                 },
///                 Arbitrary<int>(), Arbitrary<int>())
///
/// Importantly, if `inv_mapper` maps `y` to `std::tuple{x...}` and all values
/// `x...` are in the respective inner domains, then `mapper` must map `x...` to
/// `y`. By slightly abusing the notation, we can write this as
/// `mapper(inv_mapper(y)) == y`.
///
/// To ensure this property, `inv_mapper` may need to return `std::nullopt`.
///
/// Example:
///
///   reversible_map(
///       [](int a, int b) {
///         return a > b ? std::pair{a, b} : std::pair{b, a};
///       },
///       [](std::pair<int, int> p) {
///         auto [a, b] = p;
///         return a >= b ? std::optional{std::tuple{a, b}} : std::nullopt;
///       },
///       Arbitrary<int>(), Arbitrary<int>())
///
/// In this example, `mapper` always returns a pair `(a, b)` such that `a >= b`.
/// Thus, when `a < b`, `inv_mapper` must return `std::nullopt` because there is
/// no possible value it could return so that
///
///   `mapper(inv_mapper(std::pair{a, b})) == std::pair{a, b}`.
pub unsafe fn reversible_map_arbitrary_float32_closure(
    ret: Ptr<ReversibleMapImplArbitraryFloat32Closure>,
    mapper: ArbitraryFloat32Closure,
    inv_mapper: ArbitraryFloat32Closure_2,
    inner: Ptr<ArbitraryImpl<u32>>,
) {
    ret.construct(mapper, inv_mapper, Ptr::to(&mut rt::scoped(ArbitraryImpl::new_move(inner)).0));
}

pub unsafe fn reversible_map_arbitrary_simd_closure(
    ret: Ptr<ReversibleMapImplArbitrarySimdClosure>,
    mapper: ArbitrarySimdClosure,
    inv_mapper: ArbitrarySimdClosure_2,
    inner: Ptr<AggregateOfImplI32ArbitraryImpl>,
) {
    rt::object!(t = AggregateOfImplI32ArbitraryImpl::construct_move(inner));
    ret.construct(mapper, inv_mapper, t);
}

/// vector_of(inner) combinator creates a `std::vector` domain with elements of
/// the `inner` domain.
///
/// Example usage:
///
///   vector_of(in_range(1, 2021))  // std::vector of years.
pub unsafe fn vector_of<Inner: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    ret: Ptr<SequenceContainerOfImpl<vector<T, allocator<T>>, Inner, U, V, W>>,
    inner: Ptr<Inner>,
) where
    Inner: rt::Destroy + Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>,
    ContainerOfImplBase<
        SequenceContainerOfImpl<vector<T, allocator<T>>, Inner, U, V, W>,
        vector<T, allocator<T>>,
        Inner,
        U,
        V,
        W,
    >: container_of_impl::Construct<Inner>,
{
    rt::object!(Inner, t = <Inner as Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>>::ctor(inner));
    container_of(ret, t);
}

pub unsafe fn vector_of_u8(ret: Ptr<SequenceContainerOfImplU8>, inner: Ptr<ArbitraryImpl<u8>>) {
    container_of_vector(ret, Ptr::to(&mut rt::scoped(ArbitraryImpl::new_move(inner)).0));
}

pub unsafe fn vector_of_synthetic_module_kind(
    ret: Ptr<SequenceContainerOfImplSyntheticModuleKind>,
    inner: Ptr<ElementOfImpl<SyntheticModuleKind>>,
) {
    container_of_synthetic_module_kind(ret, Ptr::to(&mut rt::scoped(ElementOfImpl::new_move(inner)).0));
}

/// set_of(inner) combinator creates a `std::set` domain with elements of the
/// `inner` domain.
///
/// Example usage:
///
///   set_of(in_range(1, 2021))
pub unsafe fn set_of(
    ret: Ptr<AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32>>,
    inner: Ptr<InRangeImpl<i32>>,
) {
    rt::object!(t = InRangeImpl::<i32>::construct_move(inner));
    container_of_2(ret, t);
}

/// map_of(key_domain, value_domain) combinator creates a `std::map` domain with
/// keys from the `key_domain` domain, and values from the `value_domain` domain.
///
/// Example usage:
///
///   map_of(in_range(1, 100), Arbitrary<std::string>())
pub unsafe fn map_of(
    ret: Ptr<AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>>,
    key_domain: Ptr<ArbitraryImplString>,
    value_domain: Ptr<Domain<Value>>,
) {
    rt::object!(t = ArbitraryImplString::construct_move(key_domain));
    rt::object!(
        Domain<Value>,
        t_2 = Domain::<Value>::construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(value_domain)
    );
    rt::object!(AggregateOfImplStringValue, t_3 = pair_of(t, t_2));
    container_of_2(ret, t_3);
}

/// array_of(inner...) combinator creates a `std::array` domain with N elements,
/// one for each of the N domains of `inner...`. array_of<N>(inner) is an overload
/// for the case where a single domain `inner` generates values for all the `N`
/// elements in the `std::array`.
///
/// Example usage:
///
///   array_of(in_range(1, 2021), in_range(1, 12))
///
/// Generates `std::array<int, 2>` instances, where the values might represent
/// year and month.
///
///   array_of<3>(in_range(0.0, 1.0))
///
/// Generates `std::array<double, 3>` instances, where the values might represent
/// corrdinates in a unit cube.
pub unsafe fn array_of_with_4_inner(
    ret: Ptr<AggregateOfImplSimd128DomainSimd128Domain>,
    inner: Ptr<Domain<Simd128>>,
    inner_2: Ptr<Domain<Simd128>>,
    inner_3: Ptr<Domain<Simd128>>,
    inner_4: Ptr<Domain<Simd128>>,
) {
    // All value_types of inner domains must be the same, though they can have
    // different corpus_types.
    rt::object!(
        Domain<Simd128>,
        t = Domain::<Simd128>::construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(inner)
    );
    rt::object!(
        Domain<Simd128>,
        t_2 = Domain::<Simd128>::construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(inner_2)
    );
    rt::object!(
        Domain<Simd128>,
        t_3 = Domain::<Simd128>::construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(inner_3)
    );
    rt::object!(
        Domain<Simd128>,
        t_4 = Domain::<Simd128>::construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(inner_4)
    );
    ret.construct(IN_PLACE, t, t_2, t_3, t_4);
}

pub unsafe fn array_of_with_3_inner(
    ret: Ptr<AggregateOfImplSimd128DomainSimd128>,
    inner: Ptr<Domain<Simd128>>,
    inner_2: Ptr<Domain<Simd128>>,
    inner_3: Ptr<Domain<Simd128>>,
) {
    // All value_types of inner domains must be the same, though they can have
    // different corpus_types.
    rt::object!(
        Domain<Simd128>,
        t = Domain::<Simd128>::construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(inner)
    );
    rt::object!(
        Domain<Simd128>,
        t_2 = Domain::<Simd128>::construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(inner_2)
    );
    rt::object!(
        Domain<Simd128>,
        t_3 = Domain::<Simd128>::construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(inner_3)
    );
    ret.construct(IN_PLACE, t, t_2, t_3);
}

pub unsafe fn array_of_with_2_inner(
    ret: Ptr<AggregateOfImplSimd128>,
    inner: Ptr<Domain<Simd128>>,
    inner_2: Ptr<Domain<Simd128>>,
) {
    // All value_types of inner domains must be the same, though they can have
    // different corpus_types.
    rt::object!(
        Domain<Simd128>,
        t = Domain::<Simd128>::construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(inner)
    );
    rt::object!(
        Domain<Simd128>,
        t_2 = Domain::<Simd128>::construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(inner_2)
    );
    ret.construct(IN_PLACE, t, t_2);
}

pub unsafe fn array_of_with_inner_i32(
    ret: Ptr<AggregateOfImplI32ArbitraryImpl>,
    inner: Ptr<ArbitraryImpl<i32>>,
    inner_2: Ptr<ArbitraryImpl<i32>>,
    inner_3: Ptr<ArbitraryImpl<i32>>,
    inner_4: Ptr<ArbitraryImpl<i32>>,
) {
    // All value_types of inner domains must be the same, though they can have
    // different corpus_types.
    ret.construct(
        IN_PLACE,
        Ptr::to(&mut rt::scoped(ArbitraryImpl::new_move(inner)).0),
        Ptr::to(&mut rt::scoped(ArbitraryImpl::new_move(inner_2)).0),
        Ptr::to(&mut rt::scoped(ArbitraryImpl::new_move(inner_3)).0),
        Ptr::to(&mut rt::scoped(ArbitraryImpl::new_move(inner_4)).0),
    );
}

pub unsafe fn array_of_with_inner_u8(
    ret: Ptr<AggregateOfImplU8InRangeImplU8>,
    inner: Ptr<InRangeImpl<u8>>,
    inner_2: Ptr<InRangeImpl<u8>>,
    inner_3: Ptr<InRangeImpl<u8>>,
    inner_4: Ptr<InRangeImpl<u8>>,
    inner_5: Ptr<InRangeImpl<u8>>,
    inner_6: Ptr<InRangeImpl<u8>>,
    inner_7: Ptr<InRangeImpl<u8>>,
    inner_8: Ptr<InRangeImpl<u8>>,
    inner_9: Ptr<InRangeImpl<u8>>,
    inner_10: Ptr<InRangeImpl<u8>>,
    inner_11: Ptr<InRangeImpl<u8>>,
    inner_12: Ptr<InRangeImpl<u8>>,
    inner_13: Ptr<InRangeImpl<u8>>,
    inner_14: Ptr<InRangeImpl<u8>>,
    inner_15: Ptr<InRangeImpl<u8>>,
    inner_16: Ptr<InRangeImpl<u8>>,
) {
    // All value_types of inner domains must be the same, though they can have
    // different corpus_types.
    rt::object!(t = InRangeImpl::<u8>::construct_move(inner));
    rt::object!(t_2 = InRangeImpl::<u8>::construct_move(inner_2));
    rt::object!(t_3 = InRangeImpl::<u8>::construct_move(inner_3));
    rt::object!(t_4 = InRangeImpl::<u8>::construct_move(inner_4));
    rt::object!(t_5 = InRangeImpl::<u8>::construct_move(inner_5));
    rt::object!(t_6 = InRangeImpl::<u8>::construct_move(inner_6));
    rt::object!(t_7 = InRangeImpl::<u8>::construct_move(inner_7));
    rt::object!(t_8 = InRangeImpl::<u8>::construct_move(inner_8));
    rt::object!(t_9 = InRangeImpl::<u8>::construct_move(inner_9));
    rt::object!(t_10 = InRangeImpl::<u8>::construct_move(inner_10));
    rt::object!(t_11 = InRangeImpl::<u8>::construct_move(inner_11));
    rt::object!(t_12 = InRangeImpl::<u8>::construct_move(inner_12));
    rt::object!(t_13 = InRangeImpl::<u8>::construct_move(inner_13));
    rt::object!(t_14 = InRangeImpl::<u8>::construct_move(inner_14));
    rt::object!(t_15 = InRangeImpl::<u8>::construct_move(inner_15));
    rt::object!(t_16 = InRangeImpl::<u8>::construct_move(inner_16));
    ret.construct(IN_PLACE, t, t_2, t_3, t_4, t_5, t_6, t_7, t_8, t_9, t_10, t_11, t_12, t_13, t_14, t_15, t_16);
}

pub unsafe fn array_of<const N: i32, Inner: Copy, T: Copy, const M: usize>(ret: Ptr<T>, inner: Ptr<Inner>)
where
    Ptr<T>: ApplyIndex<ArrayOfClosure<N, Inner>, M, (), (), ()>,
{
    // Use the above specialization, passing (copying) `inner` N times.
    <Ptr<T> as ApplyIndex<ArrayOfClosure<N, Inner>, M, (), (), ()>>::apply_index(
        ret,
        ArrayOfClosure::<N, Inner> { inner },
    );
}

pub trait ApplyIndex<F, const N: usize, T, U, V>: Sized {
    unsafe fn apply_index(ret: Self, f: F);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayOfClosure<const N: i32, Inner> {
    pub inner: Ptr<Inner>,
}

impl ArrayOfClosure<4, Domain<Simd128>> {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<AggregateOfImplSimd128DomainSimd128Domain>,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        rt::object!(
            Domain<Simd128>,
            t = Domain::<Simd128>::construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(self.inner)
        );
        rt::object!(
            Domain<Simd128>,
            t_2 = Domain::<Simd128>::construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(self.inner)
        );
        rt::object!(
            Domain<Simd128>,
            t_3 = Domain::<Simd128>::construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(self.inner)
        );
        rt::object!(
            Domain<Simd128>,
            t_4 = Domain::<Simd128>::construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(self.inner)
        );
        array_of_with_4_inner(ret, t, t_2, t_3, t_4);
    }
}

impl ArrayOfClosure<3, Domain<Simd128>> {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<AggregateOfImplSimd128DomainSimd128>,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        rt::object!(
            Domain<Simd128>,
            t = Domain::<Simd128>::construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(self.inner)
        );
        rt::object!(
            Domain<Simd128>,
            t_2 = Domain::<Simd128>::construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(self.inner)
        );
        rt::object!(
            Domain<Simd128>,
            t_3 = Domain::<Simd128>::construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(self.inner)
        );
        array_of_with_3_inner(ret, t, t_2, t_3);
    }
}

impl ArrayOfClosure<2, Domain<Simd128>> {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<AggregateOfImplSimd128>,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) {
        rt::object!(
            Domain<Simd128>,
            t = Domain::<Simd128>::construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(self.inner)
        );
        rt::object!(
            Domain<Simd128>,
            t_2 = Domain::<Simd128>::construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(self.inner)
        );
        array_of_with_2_inner(ret, t, t_2);
    }
}

impl ArrayOfClosure<4, ArbitraryImpl<i32>> {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<AggregateOfImplI32ArbitraryImpl>,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        array_of_with_inner_i32(
            ret,
            Ptr::to(&mut rt::scoped(ArbitraryImpl::new_copy(self.inner)).0),
            Ptr::to(&mut rt::scoped(ArbitraryImpl::new_copy(self.inner)).0),
            Ptr::to(&mut rt::scoped(ArbitraryImpl::new_copy(self.inner)).0),
            Ptr::to(&mut rt::scoped(ArbitraryImpl::new_copy(self.inner)).0),
        );
    }
}

impl ArrayOfClosure<16, InRangeImpl<u8>> {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<AggregateOfImplU8InRangeImplU8>,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
        i_5: integral_constant<usize>,
        i_6: integral_constant<usize>,
        i_7: integral_constant<usize>,
        i_8: integral_constant<usize>,
        i_9: integral_constant<usize>,
        i_10: integral_constant<usize>,
        i_11: integral_constant<usize>,
        i_12: integral_constant<usize>,
        i_13: integral_constant<usize>,
        i_14: integral_constant<usize>,
        i_15: integral_constant<usize>,
        i_16: integral_constant<usize>,
    ) {
        rt::object!(t = InRangeImpl::<u8>::construct_copy(self.inner));
        rt::object!(t_2 = InRangeImpl::<u8>::construct_copy(self.inner));
        rt::object!(t_3 = InRangeImpl::<u8>::construct_copy(self.inner));
        rt::object!(t_4 = InRangeImpl::<u8>::construct_copy(self.inner));
        rt::object!(t_5 = InRangeImpl::<u8>::construct_copy(self.inner));
        rt::object!(t_6 = InRangeImpl::<u8>::construct_copy(self.inner));
        rt::object!(t_7 = InRangeImpl::<u8>::construct_copy(self.inner));
        rt::object!(t_8 = InRangeImpl::<u8>::construct_copy(self.inner));
        rt::object!(t_9 = InRangeImpl::<u8>::construct_copy(self.inner));
        rt::object!(t_10 = InRangeImpl::<u8>::construct_copy(self.inner));
        rt::object!(t_11 = InRangeImpl::<u8>::construct_copy(self.inner));
        rt::object!(t_12 = InRangeImpl::<u8>::construct_copy(self.inner));
        rt::object!(t_13 = InRangeImpl::<u8>::construct_copy(self.inner));
        rt::object!(t_14 = InRangeImpl::<u8>::construct_copy(self.inner));
        rt::object!(t_15 = InRangeImpl::<u8>::construct_copy(self.inner));
        rt::object!(t_16 = InRangeImpl::<u8>::construct_copy(self.inner));
        array_of_with_inner_u8(
            ret, t, t_2, t_3, t_4, t_5, t_6, t_7, t_8, t_9, t_10, t_11, t_12, t_13, t_14, t_15, t_16,
        );
    }
}

rt::forward!(ArrayOfClosure<4, Domain<Simd128>> as CallWith3Values_10<Simd128, Domain<Simd128>, tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>>: call(&self, ret: Ptr<AggregateOfImplSimd128DomainSimd128Domain>, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = Self::call);
rt::forward!(ArrayOfClosure<4, ArbitraryImpl<i32>> as CallWith3Values_10<i32, ArbitraryImpl<i32>, array<i32, 4>>: call(&self, ret: Ptr<AggregateOfImplI32ArbitraryImpl>, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = Self::call);

/// constructor_of<T>(inner...) combinator creates a user-defined type `T` domain
/// by passing values from the `inner...` domains to T's constructor.
///
/// Example usage:
///
///   class Thing {
///    public:
///     Thing(int a, std::string b);
///   };
///
///   constructor_of<Thing>(in_range(0, 5), Arbitrary<std::string>())
pub unsafe fn constructor_of_fuzz_binop_op(
    ret: Ptr<MapImplI32InRangeImpl>,
    inner: Ptr<InRangeImpl<i32>>,
    inner_2: Ptr<InRangeImpl<i32>>,
    inner_3: Ptr<MapImplI32>,
) {
    // TODO(sbenzaquen): Consider using a custom impl instead of Map for better
    // diagnostics.
    let a = get_type_name_fuzz_binop_op();
    let a_2 = ConstructorOfClosureFuzzBinopOp { _empty: 0, _of: PhantomData };
    rt::object!(t = InRangeImpl::<i32>::construct_move(inner));
    rt::object!(t_2 = InRangeImpl::<i32>::construct_move(inner_2));
    rt::object!(t_3 = MapImplI32::construct_move(inner_3));
    named_map_i32(ret, a, a_2, t, t_2, t_3);
}

pub unsafe fn constructor_of_ref_type(
    ret: Ptr<MapImplSharedFlag>,
    inner: Ptr<VariantOfImplGenericKind>,
    inner_2: Ptr<ElementOfImpl<SharedFlag>>,
    inner_3: Ptr<ElementOfImpl<Nullability>>,
) {
    // TODO(sbenzaquen): Consider using a custom impl instead of Map for better
    // diagnostics.
    let a = get_type_name_ref_type();
    let a_2 = ConstructorOfClosureRefType { _empty: 0, _of: PhantomData };
    rt::object!(t = VariantOfImplGenericKind::construct_move(inner));
    rt::scoped!(ElementOfImpl<SharedFlag>, t_2 = ElementOfImpl::new_move(inner_2));
    rt::scoped!(ElementOfImpl<Nullability>, t_3 = ElementOfImpl::new_move(inner_3));
    named_map_generic_kind(ret, a, a_2, t, t_2.p(), t_3.p());
}

pub unsafe fn constructor_of_sub_type(
    ret: Ptr<MapImplBoolArbitraryImpl>,
    inner: Ptr<VariantOfImplFunctionType>,
    inner_2: Ptr<ArbitraryImplBool>,
    inner_3: Ptr<OneOfImplU32>,
) {
    // TODO(sbenzaquen): Consider using a custom impl instead of Map for better
    // diagnostics.
    let a = get_type_name_sub_type();
    let a_2 = ConstructorOfClosure::<SubType, VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32> {
        _empty: 0,
        _of: PhantomData,
    };
    rt::object!(t = VariantOfImplFunctionType::construct_move(inner));
    rt::scoped!(ArbitraryImplBool, t_3 = ArbitraryImplBool::new_move(inner_2));
    rt::object!(t_2 = OneOfImplU32::construct_move(inner_3));
    named_map_function_type(ret, a, a_2, t, t_3.p(), t_2);
}

pub unsafe fn constructor_of<Inner0: Copy, T: Copy, U: Copy>(
    ret: Ptr<MapImpl<ConstructorOfClosureValType<Inner0>, Inner0, ValType, T, U>>,
    inner: Ptr<Inner0>,
) where
    Inner0: rt::Destroy + ConstructMove,
    MapImpl<ConstructorOfClosureValType<Inner0>, Inner0, ValType, T, U>: map_impl::Construct<Inner0>,
{
    // TODO(sbenzaquen): Consider using a custom impl instead of Map for better
    // diagnostics.
    let a = get_type_name_val_type();
    let a_2 = ConstructorOfClosureValType::<Inner0> { _empty: 0, _of: PhantomData };
    rt::object!(Inner0, t = <Inner0 as ConstructMove>::construct_move(inner));
    named_map(ret, a, a_2, t);
}

pub trait ConstructMove: Sized {
    unsafe fn construct_move(&self, other: Ptr<Self>);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructorOfClosure<T, Inner0, Inner1, Inner2> {
    pub _empty: u8,
    pub _of: PhantomData<(T, Inner0, Inner1, Inner2)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructorOfClosureValType<Inner0> {
    pub _empty: u8,
    pub _of: PhantomData<Inner0>,
}

impl ConstructorOfClosureValType<AggregateOfImpl_2> {
    #[inline]
    pub unsafe fn call(&self, args: NumType) -> ValType { ValType::new(VariantNumType::new(args)) }
}

impl ConstructorOfClosureFuzzBinopOp {
    #[inline]
    pub unsafe fn call(&self, args: i32, args_2: i32, args_3: bool) -> FuzzBinopOp {
        let mut v = rt::room!(FuzzBinopOp);
        v.local_lhs = args as u8;
        v.local_rhs = args_2 as u8;
        v.use_positive_opcode = args_3;
        v
    }
}

impl ConstructorOfClosureRefType {
    #[inline]
    pub unsafe fn call(
        &self,
        args: variant_3<__traits_2<GenericKind, u32>, UnionGenericKind>,
        args_2: SharedFlag,
        args_3: Nullability,
    ) -> RefType {
        RefType::new(args, args_2, args_3)
    }
}

impl ConstructorOfClosure<SubType, VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32> {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<SubType>,
        args: Ptr<variant_2<8, CopyAssignmentArrayType>>,
        args_2: Ptr<bool>,
        args_3: Ptr<u32>,
    ) {
        rt::object!(t = variant_2::<8, CopyAssignmentArrayType>::construct_move(args));
        ret.construct(t, *args_2, *args_3);
    }
}

impl ConstructorOfClosureValType<VariantOfImplNumType> {
    #[inline]
    pub unsafe fn call(&self, args: Ptr<VariantNumType>) -> ValType { ValType::new(*args) }
}

pub type ConstructorOfClosureFuzzBinopOp =
    ConstructorOfClosure<FuzzBinopOp, InRangeImpl<i32>, InRangeImpl<i32>, MapImplI32>;

pub type ConstructorOfClosureRefType =
    ConstructorOfClosure<RefType, VariantOfImplGenericKind, ElementOfImpl<SharedFlag>, ElementOfImpl<Nullability>>;
