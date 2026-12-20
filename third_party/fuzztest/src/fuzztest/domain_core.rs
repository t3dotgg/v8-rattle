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
use std::ptr;
use crate::experimental::fuzztests::modules_fuzztest::{DefaultExportKind, OpKind, ThenSettleKind, WrapperKind};
use crate::imports::{construct_move_value, construct_with_file_and_failure_msg, shl_string_view};
use crate::include::v8_maybe::NewWithZone;
use crate::lib::functional;
use crate::lib::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::array::array;
use crate::lib::functional::{
    ConstructAvailableNumberingSystemsClosure, NewMove, NewMove_2, __policy_func, __policy_storage, function_3,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::json::value::Value;
use crate::lib::list::list;
use crate::lib::map::MapValueString;
use crate::lib::memory::{
    ConstructWithDomain, allocator, default_delete, eq_unique_ptr, make_unique, shared_ptr, unique_ptr,
};
use crate::lib::optional::{OptionalCopyableAny, __optional_destruct_base, __optional_move_base, optional_2};
use crate::lib::set::SetI32Allocator;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{TupleI8Variant, TupleInRangeImpl, TupleList, TupleOneOfImpl, tuple};
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::{IN_PLACE, PairStringBasicStringMoveOnlyAny};
use crate::lib::variant::{CopyAssignmentArrayType, UnionGenericKind, VariantNumType, __traits, variant_2, variant_3};
use crate::lib::vector::{VectorConstructTransaction, vector};
use crate::src::base::strong_alias::SharedFlag;
use crate::src::common::simd128::Simd128;
use crate::src::copies::lib::vector::VectorBool;
use crate::src::heap::memory_pool::Ctor;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::value_type::{GenericKind, Nullability, ValueType};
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
    OneOfImplI32, OneOfImplI8, OneOfImplU32,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::type_support::{
    get_type_name_fuzz_binop_op, get_type_name_ref_type, get_type_name_sub_type, get_type_name_val_type,
};
use crate::test_::unittests::json::json_unittest::{Arbitrary, ArbitraryJsonPrimitiveClosure};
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
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{ne, raw_hash_set_2, raw_hash_set_iterator};
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::abseil_cpp::absl::status::statusor::StatusOr;
use crate::third_party::fuzztest::src::fuzztest::internal::any::{AnyBase, CopyableAny, MoveOnlyAny};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::{
    aggregate_of_impl, container_of_impl, domain_base, map_impl,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImpl, AggregateOfImpl1, AggregateOfImpl3, AggregateOfImplDriverActionSpec, AggregateOfImplFieldType,
    AggregateOfImplFn, AggregateOfImplI32ArbitraryImpl, AggregateOfImplI32InRangeImplSimd128,
    AggregateOfImplI32InRangeImplWasmOpcode, AggregateOfImplOpKind, AggregateOfImplSimd128,
    AggregateOfImplSimd128DomainFuzzBinopOp, AggregateOfImplSimd128DomainSimd128,
    AggregateOfImplSimd128DomainSimd128Domain, AggregateOfImplStringValue, AggregateOfImplU8ArbitraryImpl,
    AggregateOfImplU8SequenceContainerOfImplBool, AggregateOfImplU8SequenceContainerOfImplI32, AggregateOfImplValType,
    AggregateOfImplWasmOpcode, AggregateOfImplYes, AggregateOfImpl_2, ConstructBool, ConstructI32, FromValue, GetValue,
    InitWithTraversalCtxValue, Mutate, RequireCustomCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImpl, ArbitraryImplBool, ArbitraryImplF64, ArbitraryImplString,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::bit_flag_combination_of_impl::BitFlagCombinationOfImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImpl, ConstructU8, ContainerOfImplBase, Init, SequenceContainerOfImpl,
    SequenceContainerOfImplConstructorOfClosureValType, SequenceContainerOfImplDriverActionSpec,
    SequenceContainerOfImplEdgeSpec, SequenceContainerOfImplI8ArbitraryImpl, SequenceContainerOfImplI8InRangeImpl,
    SequenceContainerOfImplSourceModuleSpec, SequenceContainerOfImplStmtSpec,
    SequenceContainerOfImplSyntheticModuleKind, SequenceContainerOfImplU8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::{Domain, GenericPrinter, TypedClone};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase, DomainBaseBoolArbitraryImpl, DomainBaseF64,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::{
    DomainModel, GetPrinter, ParseCorpus_2, TypedDomainConcept,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::FilterImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    CallWithBits, MapImpl, MapImplBoolArbitraryImpl, MapImplI32, MapImplI32InRangeImpl, MapImplNumType,
    MapImplNumTypeVariant, MapImplSharedFlag, MapImplStringMap, MapImplValue, MapImplValueVector, MapImplWasmOpcode,
    ReversibleMapImplArbitraryFloat32Closure, ReversibleMapImplArbitrarySimdClosure, named_map_function_type,
    named_map_generic_kind, named_map_i32, named_map_num_type_aggregate_of_impl, named_map_num_type_variant,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImpl, OneOfImplExtMulPairwiseTreeClosure, OneOfImplMapImpl, OneOfImplValue,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::traversal_context::InitTraversalContext;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::variant_of_impl::{
    VariantOfImplFunctionType, VariantOfImplGenericKind, VariantOfImplNumType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{
    CallWith15Values_3, CallWith3Values_3, CallWithIs, CallWithIsAndIs,
};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    ContainerDictionary, DictionaryEntry, TablesOfRecentCompares,
};

// IWYU pragma: private, include "fuzztest/fuzztest.h"
// IWYU pragma: friend fuzztest/.*

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DomainBuilder {
    pub domain_lookup_table: unique_ptr<FlatHashMapMoveOnlyAny, default_delete<FlatHashMapMoveOnlyAny>>,
}

impl DomainBuilder {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<FlatHashMapMoveOnlyAny, default_delete<FlatHashMapMoveOnlyAny>>::destroy_2::<()>(
            &raw mut (*this).domain_lookup_table,
        );
    }
}

/// Domains that uses a layer of indirection. This allows us to create domains
/// for recursive data structures.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndirectDomain {
    pub base: DomainBase<IndirectDomain, Value, CopyableAny>,
    pub indirect_inner: *mut MoveOnlyAny,
}

impl IndirectDomain {
    #[inline]
    pub unsafe fn new(indirect: *mut MoveOnlyAny) -> Self {
        Self { base: DomainBase::new_2(), indirect_inner: indirect }
    }

    #[inline]
    pub unsafe fn init(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) {
        Domain::init(ret, Self::get_inner_domain(this), prng);
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<CopyableAny>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<Self>,
    ) {
        {
            rt::temp!(t, InitTraversalContext<Domain<Value>>);
            Domain::init_with_traversal_ctx(ret, Self::get_inner_domain(this), prng, {
                InitTraversalContext::<Domain<Value>>::passthrough(t.p(), ctx);
                t.live()
            });
        }
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        Domain::mutate(Self::get_inner_domain(this), val, prng, metadata, only_shrink);
    }

    #[inline]
    pub unsafe fn update_memory_dictionary(
        this: *mut Self,
        val: *const CopyableAny,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        Domain::update_memory_dictionary(Self::get_inner_domain(this), val, cmp_tables);
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> GenericPrinter { Domain::get_printer(Self::get_inner_domain(this)) }

    #[inline]
    pub unsafe fn get_value(ret: *mut Value, this: *const Self, v: *const CopyableAny) {
        Domain::get_value_copyable_any(ret, Self::get_inner_domain(this), v);
    }

    #[inline]
    pub unsafe fn from_value(ret: *mut OptionalCopyableAny, this: *const Self, v: *const Value) {
        Domain::from_value_2::<
            unsafe fn(*mut Value, *mut TypedDomainConcept<Value>, BitGenRef),
            unsafe fn(*mut Value, *const TypedDomainConcept<Value>, *const CopyableAny),
        >(ret, Self::get_inner_domain(this), v);
    }

    #[inline]
    pub unsafe fn parse_corpus(ret: *mut OptionalCopyableAny, this: *const Self, obj: *const IRObject) {
        Domain::parse_corpus_2(ret, Self::get_inner_domain(this), obj);
    }

    #[inline]
    pub unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const CopyableAny) {
        Domain::serialize_corpus_2(ret, Self::get_inner_domain(this), v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) {
        Domain::validate_corpus_value(ret, Self::get_inner_domain(this), corpus_value);
    }

    #[inline]
    pub unsafe fn get_inner_domain(this: *const Self) -> *mut Domain<Value> {
        AnyBase::get_as_mut::<Domain<Value>>((*this).indirect_inner as *mut AnyBase)
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            base: DomainBase::new_copy_domain_base_2(other as *const DomainBase<Self, Value, CopyableAny>),
            indirect_inner: (*other).indirect_inner,
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            base: DomainBase::new_move(other as *mut DomainBase<Self, Value, CopyableAny>),
            indirect_inner: (*other).indirect_inner,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DomainBase::destroy_2(this as *mut DomainBase<Self, Value, CopyableAny>); }
}

impl rt::Destroy for IndirectDomain {
    #[inline(always)]
    unsafe fn destroy(this: *mut IndirectDomain) { IndirectDomain::destroy(this) }
}

/// Same as Domain<T>, but also holds ownership of the lookup table.
/// This is for toplevel domains.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OwningDomain {
    pub base: DomainBase<OwningDomain, Value, CopyableAny>,
    pub inner: Domain<Value>,
    /// Domains are copy constructible, so we need shared access to this table.
    pub domain_lookup_table: shared_ptr<FlatHashMapMoveOnlyAny, *const FlatHashMapMoveOnlyAny>,
}

impl OwningDomain {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        inner: *const Domain<Value>,
        mut domain_lookup_table: unique_ptr<FlatHashMapMoveOnlyAny, default_delete<FlatHashMapMoveOnlyAny>>,
    ) {
        let _domain_lookup_table = rt::guard(&raw mut domain_lookup_table);
        *(this as *mut DomainBase<Self, Value, CopyableAny>) = DomainBase::new();
        Domain::construct_copy_2(&raw mut (*this).inner, inner);
        (*this).domain_lookup_table =
            shared_ptr::<FlatHashMapMoveOnlyAny, *const FlatHashMapMoveOnlyAny>::from_unique_ptr(
                &raw mut domain_lookup_table,
            );
    }

    #[inline]
    pub unsafe fn init(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) {
        Domain::init(ret, &raw mut (*this).inner, prng);
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<CopyableAny>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<Self>,
    ) {
        {
            rt::temp!(t, InitTraversalContext<Domain<Value>>);
            InitTraversalContext::<Domain<Value>>::passthrough(t.p(), ctx);
            Domain::init_with_traversal_ctx(ret, &raw mut (*this).inner, prng, t.live());
        }
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        Domain::mutate(&raw mut (*this).inner, val, prng, metadata, only_shrink);
    }

    #[inline]
    pub unsafe fn update_memory_dictionary(
        this: *mut Self,
        val: *const CopyableAny,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        Domain::update_memory_dictionary(&raw mut (*this).inner, val, cmp_tables);
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> GenericPrinter { Domain::get_printer(&raw const (*this).inner) }

    #[inline]
    pub unsafe fn get_value(ret: *mut Value, this: *const Self, v: *const CopyableAny) {
        Domain::get_value_copyable_any(ret, &raw const (*this).inner, v);
    }

    #[inline]
    pub unsafe fn from_value(ret: *mut OptionalCopyableAny, this: *const Self, v: *const Value) {
        Domain::from_value_2::<
            unsafe fn(*mut Value, *mut TypedDomainConcept<Value>, BitGenRef),
            unsafe fn(*mut Value, *const TypedDomainConcept<Value>, *const CopyableAny),
        >(ret, &raw const (*this).inner, v);
    }

    #[inline]
    pub unsafe fn parse_corpus(ret: *mut OptionalCopyableAny, this: *const Self, obj: *const IRObject) {
        Domain::parse_corpus_2(ret, &raw const (*this).inner, obj);
    }

    #[inline]
    pub unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const CopyableAny) {
        Domain::serialize_corpus_2(ret, &raw const (*this).inner, v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) {
        Domain::validate_corpus_value(ret, &raw const (*this).inner, corpus_value);
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        *(this as *mut DomainBase<Self, Value, CopyableAny>) =
            DomainBase::new_copy_domain_base_2(other as *const DomainBase<Self, Value, CopyableAny>);
        Domain::construct_copy_2(&raw mut (*this).inner, &raw const (*other).inner);
        (*this).domain_lookup_table = shared_ptr::new_copy((*other).domain_lookup_table);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        *(this as *mut DomainBase<Self, Value, CopyableAny>) =
            DomainBase::new_move(other as *mut DomainBase<Self, Value, CopyableAny>);
        Domain::construct_copy_2(&raw mut (*this).inner, &raw const (*other).inner);
        (*this).domain_lookup_table = shared_ptr::<FlatHashMapMoveOnlyAny, *const FlatHashMapMoveOnlyAny>::new_move(
            &raw mut (*other).domain_lookup_table,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        shared_ptr::destroy(&raw mut (*this).domain_lookup_table);
        Domain::destroy(&raw mut (*this).inner);
        DomainBase::destroy_2(this as *mut DomainBase<Self, Value, CopyableAny>);
    }
}

impl rt::Destroy for OwningDomain {
    #[inline(always)]
    unsafe fn destroy(this: *mut OwningDomain) { OwningDomain::destroy(this) }
}

impl DomainBuilder {
    #[inline]
    pub unsafe fn new() -> Self { Self { domain_lookup_table: make_unique(FlatHashMapMoveOnlyAny::new()) } }

    /// Return a domain referred by `name`. Such a domain doesn't know what type of
    /// values it can handle until we call Set on the name.
    #[inline]
    pub unsafe fn get(ret: *mut Domain<Value>, this: *mut Self, name: string_view) {
        {
            rt::temp!(t, LogMessageFatal);
            if !!eq_unique_ptr((*this).domain_lookup_table, ptr::null_mut()) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/domain_core.h".as_ptr(),
                    89,
                    c"domain_lookup_table_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8(
                    LogMessage::internal_stream(t.live() as *mut LogMessage),
                    rt::literal(b"Finalize() has been called!\0"),
                ));
            }
        }
        *ret = { Domain::new_2(&mut rt::scoped(IndirectDomain::new(Self::get_indirect(this, name))).0.base) };
    }

    #[inline]
    pub unsafe fn set(this: *mut Self, name: string_view, domain: *const Domain<Value>) {
        {
            rt::temp!(t, LogMessageFatal);
            if !!eq_unique_ptr((*this).domain_lookup_table, ptr::null_mut()) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/domain_core.h".as_ptr(),
                    96,
                    c"domain_lookup_table_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8(
                    LogMessage::internal_stream(t.live() as *mut LogMessage),
                    rt::literal(b"Finalize() has been called!\0"),
                ));
            }
        }
        let indirect = Self::get_indirect(this, name);
        {
            rt::temp!(t, LogMessageFatal);
            if !!AnyBase::has_value(indirect as *const AnyBase) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/domain_core.h".as_ptr(),
                    99,
                    c"!indirect->has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8(
                    LogMessage::internal_stream(t.live() as *mut LogMessage),
                    rt::literal(b"Cannot set the same domain twice!\0"),
                ));
            }
        }
        MoveOnlyAny::assign_move(
            indirect,
            &mut rt::scoped(MoveOnlyAny::with_in_place_type_t_2(IN_PLACE_TYPE_VALUE_DOMAIN, domain)).0,
        );
    }

    /// Return the top level domain that is used for generating and mutating
    /// values. This is also the only domain that a user should actually use. We
    /// should set every named domain in the builder before we call Finalize. And
    /// after calling it, the domain builder is invalidated and cannot be used
    /// anymore.
    #[inline]
    pub unsafe fn finalize(ret: *mut Domain<Value>, this: *mut Self, name: string_view) {
        {
            rt::temp!(t, LogMessageFatal);
            if !!eq_unique_ptr((*this).domain_lookup_table, ptr::null_mut()) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/domain_core.h".as_ptr(),
                    111,
                    c"domain_lookup_table_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8(
                    LogMessage::internal_stream(t.live() as *mut LogMessage),
                    rt::literal(b"Finalize() has been called!\0"),
                ));
            }
        }
        {
            rt::temp!(t, LogMessageFatal);
            if !AnyBase::has_value(Self::get_indirect(this, name) as *const AnyBase) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/domain_core.h".as_ptr(),
                    113,
                    c"GetIndirect<T>(name)->has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).and(shl_string_view(
                    LogMessage::shl_i8(
                        LogMessage::internal_stream(t.live() as *mut LogMessage),
                        rt::literal(b"Finalize() has been called with an unknown name: \0"),
                    ),
                    name,
                ));
            }
        }
        let range = (*this).domain_lookup_table.deref();
        let mut begin = raw_hash_set_2::begin_mut::<MapSlotTypeMoveOnlyAny>(
            range as *mut raw_hash_set_2<FlatHashMapPolicyMoveOnlyAny>,
        );
        let end = raw_hash_set_2::end_mut::<MapSlotTypeMoveOnlyAny>(
            range as *mut raw_hash_set_2<FlatHashMapPolicyMoveOnlyAny>,
        );
        while ne(&raw const begin, &raw const end) {
            let iter = raw_hash_set_iterator::deref::<*mut PairStringBasicStringMoveOnlyAny>(&raw const begin);
            {
                rt::temp!(t, LogMessageFatal);
                if !(!eq_unique_ptr((*iter).second, ptr::null_mut())
                    && AnyBase::has_value((*iter).second.arrow() as *const AnyBase))
                {
                    construct_with_file_and_failure_msg(
                        t.p(),
                        c"../../third_party/fuzztest/src/fuzztest/domain_core.h".as_ptr(),
                        116,
                        c"iter.second != nullptr && iter.second->has_value()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).and(LogMessage::shl_i8(
                        LogMessage::internal_stream(t.live() as *mut LogMessage),
                        rt::literal(b"Some domain is not set yet!\0"),
                    ));
                }
            }
            raw_hash_set_iterator::inc(&raw mut begin);
        }
        rt::object!(
            domain = Domain::<Value>::construct_copy_2(AnyBase::get_as_mut::<Domain<Value>>(Self::get_indirect(
                this, name
            )
                as *mut AnyBase))
        );
        *ret = {
            rt::temp!(t, OwningDomain);
            OwningDomain::construct(t.p(), domain, unique_ptr::new_move(&raw mut (*this).domain_lookup_table));
            Domain::new(t.live() as *mut DomainBase<OwningDomain, Value, CopyableAny>)
        };
    }

    /// Return the raw pointer of the indirections.
    #[inline]
    pub unsafe fn get_indirect(this: *mut Self, name: string_view) -> *mut MoveOnlyAny {
        // Cast `name` to absl::string_view for platforms where this type is not
        // the same as std::string_view.
        let indirection = raw_hash_map::index_flat_hash_map_policy::<
            _,
            unique_ptr<MoveOnlyAny, default_delete<MoveOnlyAny>>,
            string,
            raw_hash_set_iterator<FlatHashMapPolicyMoveOnlyAny, MapSlotTypeMoveOnlyAny>,
            (),
        >(
            (*this).domain_lookup_table.deref() as *mut raw_hash_map<raw_hash_set_2<FlatHashMapPolicyMoveOnlyAny>>,
            &mut string_view::with_value(name.data(), name.size()),
        );
        if !(*indirection).to_bool() {
            unique_ptr::assign_move_unique_ptr(
                indirection,
                &mut rt::scoped(make_unique::<_, unique_ptr<MoveOnlyAny, default_delete<MoveOnlyAny>>>(
                    MoveOnlyAny::new(),
                ))
                .0,
            );
        }
        {
            rt::temp!(t, LogMessageFatal);
            if !(!AnyBase::has_value((*indirection).arrow() as *const AnyBase)
                || AnyBase::has::<Domain<Value>>((*indirection).arrow() as *const AnyBase))
            {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/domain_core.h".as_ptr(),
                    141,
                    c"!indirection->has_value() || indirection->Has<Domain<T>>()".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8(
                    LogMessage::internal_stream(t.live() as *mut LogMessage),
                    rt::literal(b"The indirection must either be empty or hold a value of Domain<T>\0"),
                ));
            }
        }
        (*indirection).get()
    }
}

impl rt::Destroy for DomainBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut DomainBuilder) { DomainBuilder::destroy(this) }
}

rt::forward!(IndirectDomain as Init<CopyableAny, (), ()>: init(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) = Self::init);
rt::forward!(IndirectDomain as InitWithTraversalCtxValue<CopyableAny, (), ()>: init_with_traversal_ctx(ret: *mut StatusOr<CopyableAny>, this: *mut Self, prng: BitGenRef, ctx: *mut InitTraversalContext<IndirectDomain>) = Self::init_with_traversal_ctx);
rt::forward!(IndirectDomain as Mutate<CopyableAny, (), (), (), (), false>: mutate(this: *mut Self, val: *mut CopyableAny, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool) = Self::mutate);
rt::forward!(IndirectDomain as GetPrinter<GenericPrinter>: get_printer(this: *const Self) -> GenericPrinter = Self::get_printer);
rt::forward!(IndirectDomain as GetValue<Value, *const CopyableAny, ()>: get_value(ret: *mut Value, this: *const Self, v: *const CopyableAny) = Self::get_value);
rt::forward!(IndirectDomain as FromValue<CopyableAny, Value, (), (), (), (), ()>: from_value(ret: *mut OptionalCopyableAny, this: *const Self, v: *const Value) = Self::from_value);
rt::forward!(IndirectDomain as ParseCorpus_2: parse_corpus(ret: *mut OptionalCopyableAny, this: *const Self, obj: *const IRObject) = Self::parse_corpus);
rt::forward!(OwningDomain as Init<CopyableAny, (), ()>: init(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) = Self::init);
rt::forward!(OwningDomain as InitWithTraversalCtxValue<CopyableAny, (), ()>: init_with_traversal_ctx(ret: *mut StatusOr<CopyableAny>, this: *mut Self, prng: BitGenRef, ctx: *mut InitTraversalContext<OwningDomain>) = Self::init_with_traversal_ctx);
rt::forward!(OwningDomain as Mutate<CopyableAny, (), (), (), (), false>: mutate(this: *mut Self, val: *mut CopyableAny, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool) = Self::mutate);
rt::forward!(OwningDomain as GetPrinter<GenericPrinter>: get_printer(this: *const Self) -> GenericPrinter = Self::get_printer);
rt::forward!(OwningDomain as GetValue<Value, *const CopyableAny, ()>: get_value(ret: *mut Value, this: *const Self, v: *const CopyableAny) = Self::get_value);
rt::forward!(OwningDomain as FromValue<CopyableAny, Value, (), (), (), (), ()>: from_value(ret: *mut OptionalCopyableAny, this: *const Self, v: *const Value) = Self::from_value);
rt::forward!(OwningDomain as ParseCorpus_2: parse_corpus(ret: *mut OptionalCopyableAny, this: *const Self, obj: *const IRObject) = Self::parse_corpus);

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
pub unsafe fn arbitrary_bool(ret: *mut ArbitraryImplBool) {
    *ret = ArbitraryImplBool { base: DomainBaseBoolArbitraryImpl::new() };
}

pub unsafe fn arbitrary_f64(ret: *mut ArbitraryImplF64) { *ret = ArbitraryImplF64 { base: DomainBaseF64::new_2() }; }

pub unsafe fn arbitrary<T: Copy>(ret: *mut ArbitraryImpl<T>)
where
    ArbitraryImpl<T>: New,
{
    *ret = <ArbitraryImpl<T> as New>::new();
}

pub unsafe fn arbitrary_string(ret: *mut ArbitraryImplString) {
    *(ret as *mut SequenceContainerOfImplI8ArbitraryImpl) = rt::zeroed!(SequenceContainerOfImplI8ArbitraryImpl);
    SequenceContainerOfImplI8ArbitraryImpl::construct(ret as *mut SequenceContainerOfImplI8ArbitraryImpl);
}

pub trait New: Sized {
    unsafe fn new() -> Self;
}

rt::forward!(*mut ArbitraryImplBool as Arbitrary<bool>: arbitrary(ret: Self) = arbitrary_bool);
rt::forward!(*mut ArbitraryImplF64 as Arbitrary<f64>: arbitrary(ret: Self) = arbitrary_f64);

/// element_of(values) represents the input domain composed of the explicitly
/// listed `values`.
///
/// Example usage:
///
///   element_of({0xDEADBEEF, 0xBADDCAFE, 0xFEEDFACE})
pub unsafe fn element_of<T: Copy>(ret: *mut ElementOfImpl<T>, values: initializer_list<T>)
where
    DomainModel<ElementOfImpl<T>, T>: rt::Destroy + domain_base::New<ElementOfImpl<T>>,
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    vector<T, allocator<T>>: rt::Destroy,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
{
    <ElementOfImpl<T>>::construct(ret, &mut rt::scoped(vector::from_initializer_list(values)).0);
}

pub unsafe fn element_of_array<const N: usize, T: Copy>(ret: *mut T, mut values: array<u32, N>)
where
    T: Construct,
{
    <T as Construct>::construct(
        ret,
        &mut rt::scoped(vector::<u32, allocator<u32>>::with_first_first(
            array::begin_mut(&raw mut values),
            array::end_mut(&raw mut values),
        ))
        .0,
    );
}

pub trait Construct: Sized {
    unsafe fn construct(this: *mut Self, values: *mut vector<u32, allocator<u32>>);
}

pub unsafe fn just_value(ret: *mut ElementOfImpl<Value>, val: *mut Value) {
    {
        rt::temp!(t, [Value; 1]);
        rt::temp!(t_2, vector<Value, allocator<Value>>);
        construct_move_value(t.p() as *mut Value, val);
        *t_2.p() =
            vector::<Value, allocator<Value>>::from_initializer_list_value(initializer_list::<Value>::of(t.live()));
        <ElementOfImpl<Value>>::construct(ret, t_2.live());
    }
}

pub unsafe fn just_bool(ret: *mut ElementOfImpl<bool, VectorBool>, val: bool) {
    {
        let mut t = rt::room!([bool; 1]);
        rt::temp!(t_2, VectorBool);
        VectorBool::construct_from_bool(
            t_2.p(),
            initializer_list::<bool>::of({
                t = [val];
                &raw const t
            }),
        );
        ElementOfImpl::<bool, VectorBool>::construct(ret, t_2.live());
    }
}

pub unsafe fn just<T: Copy>(ret: *mut ElementOfImpl<T>, val: T)
where
    DomainModel<ElementOfImpl<T>, T>: rt::Destroy + domain_base::New<ElementOfImpl<T>>,
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    vector<T, allocator<T>>: rt::Destroy,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
{
    <ElementOfImpl<T>>::construct(ret, &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[val]))).0);
}

pub unsafe fn just_vector<T: Copy>(ret: *mut ElementOfImpl<vector<T, allocator<T>>>, val: *mut vector<T, allocator<T>>)
where
    DomainModel<ElementOfImpl<vector<T, allocator<T>>>, vector<T, allocator<T>>>:
        rt::Destroy + domain_base::New<ElementOfImpl<vector<T, allocator<T>>>>,
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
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
{
    <ElementOfImpl<vector<T, allocator<T>>>>::construct(
        ret,
        &mut rt::scoped(vector::from_initializer_list_vector(initializer_list::<vector<T, allocator<T>>>::of(
            &rt::scoped([vector::new_move(val)]).0,
        )))
        .0,
    );
}

pub unsafe fn one_of_value(
    ret: *mut OneOfImplValue,
    domains: *mut Domain<Value>,
    domains_2: *mut Domain<Value>,
    domains_3: *mut Domain<Value>,
    domains_4: *mut Domain<Value>,
) {
    {
        rt::temp!(t, Domain<Value>);
        rt::temp!(t_2, Domain<Value>);
        rt::temp!(t_3, Domain<Value>);
        rt::temp!(t_4, Domain<Value>);
        Domain::construct_copy_2(t.p(), domains);
        OneOfImplValue::construct(
            ret,
            t.live(),
            {
                Domain::construct_copy_2(t_2.p(), domains_2);
                t_2.live()
            },
            {
                Domain::construct_copy_2(t_3.p(), domains_3);
                t_3.live()
            },
            {
                Domain::construct_copy_2(t_4.p(), domains_4);
                t_4.live()
            },
        );
    }
}

pub unsafe fn one_of_fn(
    ret: *mut OneOfImplMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap>,
    domains: *mut Domain<Value>,
    domains_2: *mut MapImplValueVector,
    domains_3: *mut MapImplStringMap,
) {
    {
        rt::temp!(t, Domain<Value>);
        rt::temp!(t_2, MapImplValueVector);
        rt::temp!(t_3, MapImplStringMap);
        Domain::construct_copy_2(t.p(), domains);
        OneOfImplMapImpl::construct(
            ret,
            t.live(),
            {
                MapImplValueVector::construct_move_fn(t_2.p(), domains_2);
                t_2.live()
            },
            {
                MapImplStringMap::construct_move_fn(t_3.p(), domains_3);
                t_3.live()
            },
        );
    }
}

pub unsafe fn one_of<Inner0: Copy, Inner1: Copy, T: Copy>(ret: *mut T, domains: *mut Inner0, domains_2: *mut Inner1)
where
    Inner0: rt::Destroy + Ctor<*mut Inner0, 0, (), (), (), (), (), (), (), (), (), ()>,
    Inner1: rt::Destroy + Ctor<*mut Inner1, 0, (), (), (), (), (), (), (), (), (), ()>,
    T: ConstructWithDomains<Inner0, Inner1>,
{
    {
        rt::temp!(t, Inner0);
        rt::temp!(t_2, Inner1);
        <Inner0 as Ctor<*mut Inner0, 0, (), (), (), (), (), (), (), (), (), ()>>::ctor(t.p(), domains);
        <T as ConstructWithDomains<Inner0, Inner1>>::construct(ret, t.live(), {
            <Inner1 as Ctor<*mut Inner1, 0, (), (), (), (), (), (), (), (), (), ()>>::ctor(t_2.p(), domains_2);
            t_2.live()
        });
    }
}

pub unsafe fn one_of_2<Inner0: Copy, Inner1: Copy, T: Copy>(ret: *mut T, domains: *mut Inner0, domains_2: *mut Inner1)
where
    Inner0: rt::Destroy + NewWithZone<*mut Inner0, (), false, (), (), false>,
    Inner1: rt::Destroy + NewWithZone<*mut Inner1, (), false, (), (), false>,
    T: ConstructWithDomainsFlag<Inner0, Inner1>,
{
    <T as ConstructWithDomainsFlag<Inner0, Inner1>>::construct(
        ret,
        &mut rt::scoped(<Inner0 as NewWithZone<*mut Inner0, (), false, (), (), false>>::new(domains)).0,
        &mut rt::scoped(<Inner1 as NewWithZone<*mut Inner1, (), false, (), (), false>>::new(domains_2)).0,
    );
}

pub unsafe fn one_of_vector_sequence_container_of_impl<T: Copy>(
    ret: *mut OneOfImpl<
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
            optional_2<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_move_base<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                >,
            >,
        >,
        vector<T, allocator<T>>,
    >,
    domains: *mut ElementOfImpl<vector<T, allocator<T>>>,
    domains_2: *mut SequenceContainerOfImpl<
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
    domains_3: *mut SequenceContainerOfImpl<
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
    domains_4: *mut SequenceContainerOfImpl<
        vector<T, allocator<T>>,
        ArbitraryImpl<T>,
        vector<T, allocator<T>>,
        ContainerDictionary<vector<T, allocator<T>>>,
        optional_2<
            DictionaryEntry<vector<T, allocator<T>>>,
            __optional_move_base<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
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
                optional_2<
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
                    optional_2<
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
    >: rt::Destroy
        + Ctor<
            *mut SequenceContainerOfImpl<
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
    >: rt::Destroy
        + Ctor<
            *mut SequenceContainerOfImpl<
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
        >,
    SequenceContainerOfImpl<
        vector<T, allocator<T>>,
        ArbitraryImpl<T>,
        vector<T, allocator<T>>,
        ContainerDictionary<vector<T, allocator<T>>>,
        optional_2<
            DictionaryEntry<vector<T, allocator<T>>>,
            __optional_move_base<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
            >,
        >,
    >: rt::Destroy
        + Ctor<
            *mut SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                ArbitraryImpl<T>,
                vector<T, allocator<T>>,
                ContainerDictionary<vector<T, allocator<T>>>,
                optional_2<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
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
        >,
    __policy_func<
        unsafe fn(*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>, *const __policy_storage),
    >: NewMove + functional::New,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
{
    {
        rt::temp!(t, ElementOfImpl<vector<T, allocator<T>>>);
        rt::temp!(
            t_4,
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
            >
        );
        rt::temp!(
            t_2,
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
            >
        );
        rt::temp!(
            t_3,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                ArbitraryImpl<T>,
                vector<T, allocator<T>>,
                ContainerDictionary<vector<T, allocator<T>>>,
                optional_2<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >
        );
        *t.p() = <ElementOfImpl<vector<T, allocator<T>>>>::new_move(domains);
        <OneOfImpl<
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
                optional_2<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
            vector<T, allocator<T>>,
        >>::construct(
            ret,
            t.live(),
            {
                SequenceContainerOfImpl::construct_move(t_4.p(), domains_2);
                t_4.live()
            },
            {
                SequenceContainerOfImpl::construct_move(t_2.p(), domains_3);
                t_2.live()
            },
            {
                SequenceContainerOfImpl::construct_move(t_3.p(), domains_4);
                t_3.live()
            },
        );
    }
}

pub unsafe fn one_of_u32(ret: *mut OneOfImplU32, domains: *mut ElementOfImpl<u32>, domains_2: *mut InRangeImpl<u32>) {
    {
        rt::temp!(t, ElementOfImpl<u32>);
        rt::temp!(t_2, InRangeImpl<u32>);
        *t.p() = ElementOfImpl::new_move(domains);
        OneOfImplU32::construct(ret, t.live(), {
            InRangeImpl::construct_move(t_2.p(), domains_2);
            t_2.live()
        });
    }
}

pub unsafe fn one_of_fuzz_ext_mul_pairwise_tree(
    ret: *mut OneOfImplExtMulPairwiseTreeClosure,
    domains: *mut ElementOfImpl<FuzzExtMulPairwiseTree>,
    domains_2: *mut ElementOfImpl<FuzzExtMulPairwiseTree>,
    domains_3: *mut MapImplWasmOpcode,
) {
    {
        rt::temp!(t, ElementOfImpl<FuzzExtMulPairwiseTree>);
        rt::temp!(t_2, ElementOfImpl<FuzzExtMulPairwiseTree>);
        rt::temp!(t_3, MapImplWasmOpcode);
        *t.p() = ElementOfImpl::new_move(domains);
        OneOfImplExtMulPairwiseTreeClosure::construct(
            ret,
            t.live(),
            {
                *t_2.p() = ElementOfImpl::new_move(domains_2);
                t_2.live()
            },
            {
                MapImplWasmOpcode::construct_move(t_3.p(), domains_3);
                t_3.live()
            },
        );
    }
}

pub unsafe fn one_of_i8(ret: *mut OneOfImplI8, domains: *mut InRangeImpl<i8>, domains_2: *mut ElementOfImpl<i8>) {
    {
        rt::temp!(t, InRangeImpl<i8>);
        rt::temp!(t_2, ElementOfImpl<i8>);
        InRangeImpl::construct_move(t.p(), domains);
        OneOfImplI8::construct(ret, t.live(), {
            *t_2.p() = ElementOfImpl::new_move(domains_2);
            t_2.live()
        });
    }
}

pub trait ConstructWithDomains<Inner0, Inner1>: Sized {
    unsafe fn construct(this: *mut Self, domains: *mut Inner0, domains_2: *mut Inner1);
}

pub trait ConstructWithDomainsFlag<Inner0, Inner1>: Sized {
    unsafe fn construct(this: *mut Self, domains: *mut Inner0, domains_2: *mut Inner1);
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
    ret: *mut FilterImpl<T>,
    predicate: Pred,
    inner: *mut Inner,
) where
    DomainModel<FilterImpl<T>, T>: rt::Destroy + domain_base::Construct<FilterImpl<T>>,
    unique_ptr<DomainModel<Inner, T>, default_delete<DomainModel<Inner, T>>>: rt::Destroy,
    function_3<*const T>: rt::Destroy,
    Domain<T>: rt::Destroy + Ctor<*const Domain<T>, 0, (), (), (), (), (), (), (), (), (), ()>,
    __policy_func<unsafe fn(*const __policy_storage, *const T) -> bool>:
        ConstructAvailableNumberingSystemsClosure<Pred> + NewMove_2,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
    DomainModel<Inner, T>: ConstructWithDomain<Inner>,
{
    {
        rt::temp!(t, function_3<*const T>);
        rt::temp!(t_2, Domain<T>);
        <function_3<*const T>>::construct_2::<Pred>(t.p(), predicate);
        FilterImpl::<T>::construct(ret, t.live(), {
            *t_2.p() = Domain::<T>::new::<Inner, U>(inner as *mut DomainBase<Inner, T, U>);
            t_2.live()
        });
    }
}

/// in_range(min, max) represents any value between [min, max], closed interval.
/// Supports integral and floating point types.
///
/// Example usage:
///
///   in_range(0.0, 1.0)  // Any probability value.
pub unsafe fn in_range<T: Copy>(ret: *mut InRangeImpl<T>, min: T, max: T)
where
    InRangeImpl<T>: ConstructWithMin<T>,
{
    <InRangeImpl<T> as ConstructWithMin<T>>::construct(ret, min, max);
}

pub trait ConstructWithMin<T>: Sized {
    unsafe fn construct(this: *mut Self, min: T, max: T);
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
pub unsafe fn bit_flag_combination_of(ret: *mut BitFlagCombinationOfImpl, flags: initializer_list<i32>) {
    BitFlagCombinationOfImpl::construct(ret, make_span(flags.begin(), flags.end()));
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
pub unsafe fn container_of<Inner: Copy, T: Copy>(ret: *mut T, inner: *mut Inner)
where
    Inner: rt::Destroy + Ctor<*mut Inner, 0, (), (), (), (), (), (), (), (), (), ()>,
    T: ConstructI8<Inner>,
{
    {
        rt::temp!(t, Inner);
        <Inner as Ctor<*mut Inner, 0, (), (), (), (), (), (), (), (), (), ()>>::ctor(t.p(), inner);
        <T as ConstructI8<Inner>>::construct(ret, t.live());
    }
}

pub unsafe fn container_of_vector_domain<T: Copy>(
    ret: *mut SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
    inner: *mut Domain<T>,
) where
    DomainModel<
        SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
        vector<T, allocator<T>>,
    >: rt::Destroy
        + domain_base::Construct<
            SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
        >,
    Domain<T>: rt::Destroy + Ctor<*const Domain<T>, 0, (), (), (), (), (), (), (), (), (), ()>,
    __policy_func<
        unsafe fn(*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>, *const __policy_storage),
    >: functional::New,
{
    {
        rt::temp!(t, Domain<T>);
        <Domain<T> as Ctor<*const Domain<T>, 0, (), (), (), (), (), (), (), (), (), ()>>::ctor(t.p(), inner);
        <SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>>::construct_with_domain(ret, t.live());
    }
}

pub unsafe fn container_of_vector<Inner: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    ret: *mut SequenceContainerOfImpl<vector<T, allocator<T>>, Inner, U, V, W>,
    inner: *mut Inner,
) where
    Inner: rt::Destroy + NewWithZone<*mut Inner, (), false, (), (), false>,
    ContainerOfImplBase<
        SequenceContainerOfImpl<vector<T, allocator<T>>, Inner, U, V, W>,
        vector<T, allocator<T>>,
        Inner,
        U,
        V,
        W,
    >: ConstructU8<Inner>,
{
    SequenceContainerOfImpl::<vector<T, allocator<T>>, Inner, U, V, W>::construct_with__2(
        ret,
        &mut rt::scoped(<Inner as NewWithZone<*mut Inner, (), false, (), (), false>>::new(inner)).0,
    );
}

pub trait ConstructI8<InnerDomain>: Sized {
    unsafe fn construct(this: *mut Self, p1: *mut InnerDomain);
}

#[inline]
pub unsafe fn ascii_char(ret: *mut InRangeImpl<i8>) { in_range(ret, 0, 127); }

#[inline]
pub unsafe fn printable_ascii_char(ret: *mut InRangeImpl<i8>) { in_range(ret, 32, 126); }

/// string_of(inner) combinator creates a `std::string` domain with characters of
/// the `inner` domain.
///
/// Example usage:
///
///   string_of(ascii_char())
#[inline]
pub unsafe fn string_of(ret: *mut SequenceContainerOfImplI8InRangeImpl, inner: *mut InRangeImpl<i8>) {
    {
        rt::temp!(t, InRangeImpl<i8>);
        InRangeImpl::construct_move(t.p(), inner);
        container_of(ret, t.live());
    }
}

/// ascii_string() represents `std::string`-s composed of ASCII characters.
#[inline]
pub unsafe fn ascii_string(ret: *mut SequenceContainerOfImplI8InRangeImpl) {
    {
        rt::temp!(t, InRangeImpl<i8>);
        ascii_char(t.p());
        string_of(ret, t.live());
    }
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
pub unsafe fn struct_of_3<T: Copy, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy>(
    ret: *mut AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>,
    inner: *mut Inner0,
    inner_2: *mut Inner1,
) where
    DomainModel<AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>, T>:
        rt::Destroy
            + domain_base::Construct<AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>>,
    Inner0: rt::Destroy + NewWithZone<*mut Inner0, (), false, (), (), false>,
    Inner1: rt::Destroy + NewWithZone<*mut Inner1, (), false, (), (), false>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
    V: ConstructI32<Inner0, Inner1>,
{
    AggregateOfImpl::<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>::construct(
        ret,
        IN_PLACE,
        &mut rt::scoped(<Inner0 as NewWithZone<*mut Inner0, (), false, (), (), false>>::new(inner)).0,
        &mut rt::scoped(<Inner1 as NewWithZone<*mut Inner1, (), false, (), (), false>>::new(inner_2)).0,
    );
}

pub unsafe fn struct_of_module_graph_spec(
    ret: *mut AggregateOfImplDriverActionSpec,
    inner: *mut SequenceContainerOfImplSourceModuleSpec,
    inner_2: *mut SequenceContainerOfImplSyntheticModuleKind,
    inner_3: *mut SequenceContainerOfImplDriverActionSpec,
) {
    {
        rt::temp!(t, SequenceContainerOfImplSourceModuleSpec);
        rt::temp!(t_2, SequenceContainerOfImplSyntheticModuleKind);
        rt::temp!(t_3, SequenceContainerOfImplDriverActionSpec);
        SequenceContainerOfImplSourceModuleSpec::construct_move(t.p(), inner);
        AggregateOfImplDriverActionSpec::construct(
            ret,
            IN_PLACE,
            t.live(),
            {
                SequenceContainerOfImplSyntheticModuleKind::construct_move_synthetic_module_kind(t_2.p(), inner_2);
                t_2.live()
            },
            {
                SequenceContainerOfImplDriverActionSpec::construct_move(t_3.p(), inner_3);
                t_3.live()
            },
        );
    }
}

pub unsafe fn struct_of_source_module_spec(
    ret: *mut AggregateOfImplU8InRangeImplSourceModuleSpec,
    inner: *mut SequenceContainerOfImplEdgeSpec,
    inner_2: *mut ElementOfImpl<DefaultExportKind>,
    inner_3: *mut InRangeImpl<u8>,
    inner_4: *mut AggregateOfImplU8ArbitraryImpl,
    inner_5: *mut SequenceContainerOfImplStmtSpec,
) {
    {
        rt::temp!(t, SequenceContainerOfImplEdgeSpec);
        rt::temp!(t_5, ElementOfImpl<DefaultExportKind>);
        rt::temp!(t_2, InRangeImpl<u8>);
        rt::temp!(t_3, AggregateOfImplU8ArbitraryImpl);
        rt::temp!(t_4, SequenceContainerOfImplStmtSpec);
        SequenceContainerOfImplEdgeSpec::construct_move(t.p(), inner);
        AggregateOfImplU8InRangeImplSourceModuleSpec::construct(
            ret,
            IN_PLACE,
            t.live(),
            {
                *t_5.p() = ElementOfImpl::new_move(inner_2);
                t_5.live()
            },
            {
                InRangeImpl::construct_move(t_2.p(), inner_3);
                t_2.live()
            },
            {
                AggregateOfImplU8ArbitraryImpl::construct_move(t_3.p(), inner_4);
                t_3.live()
            },
            {
                SequenceContainerOfImplStmtSpec::construct_move(t_4.p(), inner_5);
                t_4.live()
            },
        );
    }
}

pub unsafe fn struct_of_stmt_spec(
    ret: *mut AggregateOfImplOpKind,
    inner: *mut ElementOfImpl<WrapperKind>,
    inner_2: *mut ElementOfImpl<OpKind>,
    inner_3: *mut ElementOfImpl<OpKind>,
    inner_4: *mut ArbitraryImpl<u8>,
) {
    AggregateOfImplOpKind::construct(
        ret,
        IN_PLACE,
        &mut rt::scoped(ElementOfImpl::new_move(inner)).0,
        &mut rt::scoped(ElementOfImpl::new_move(inner_2)).0,
        &mut rt::scoped(ElementOfImpl::new_move(inner_3)).0,
        &mut rt::scoped(ArbitraryImpl::new_move(inner_4)).0,
    );
}

pub unsafe fn struct_of_then_export_spec(
    ret: *mut AggregateOfImplU8ArbitraryImpl,
    inner: *mut ElementOfImpl<ThenSettleKind>,
    inner_2: *mut ElementOfImpl<OpKind>,
    inner_3: *mut ArbitraryImpl<u8>,
) {
    AggregateOfImplU8ArbitraryImpl::construct(
        ret,
        IN_PLACE,
        &mut rt::scoped(ElementOfImpl::new_move(inner)).0,
        &mut rt::scoped(ElementOfImpl::new_move(inner_2)).0,
        &mut rt::scoped(ArbitraryImpl::new_move(inner_3)).0,
    );
}

pub unsafe fn struct_of<T: Copy, Inner0: Copy, U: Copy, V: Copy>(
    ret: *mut AggregateOfImpl1<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, U, V>,
    inner: *mut Inner0,
) where
    DomainModel<AggregateOfImpl1<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, U, V>, T>: rt::Destroy
        + domain_base::Construct<AggregateOfImpl1<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, U, V>>,
    Inner0: rt::Destroy + Ctor<*mut Inner0, 0, (), (), (), (), (), (), (), (), (), ()>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
    V: aggregate_of_impl::Construct<Inner0>,
{
    {
        rt::temp!(t, Inner0);
        <Inner0 as Ctor<*mut Inner0, 0, (), (), (), (), (), (), (), (), (), ()>>::ctor(t.p(), inner);
        AggregateOfImpl1::<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, U, V>::construct(
            ret,
            IN_PLACE,
            t.live(),
        );
    }
}

pub unsafe fn struct_of_2<T: Copy, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy>(
    ret: *mut AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>,
    inner: *mut Inner0,
    inner_2: *mut Inner1,
) where
    DomainModel<AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>, T>:
        rt::Destroy
            + domain_base::Construct<AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>>,
    Inner0: rt::Destroy + Ctor<*mut Inner0, 0, (), (), (), (), (), (), (), (), (), ()>,
    Inner1: rt::Destroy + NewWithZone<*mut Inner1, (), false, (), (), false>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
    V: ConstructI32<Inner0, Inner1>,
{
    {
        rt::temp!(t, Inner0);
        rt::temp!(t_2, Inner1);
        <Inner0 as Ctor<*mut Inner0, 0, (), (), (), (), (), (), (), (), (), ()>>::ctor(t.p(), inner);
        AggregateOfImpl::<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>::construct(
            ret,
            IN_PLACE,
            t.live(),
            {
                *t_2.p() = <Inner1 as NewWithZone<*mut Inner1, (), false, (), (), false>>::new(inner_2);
                t_2.live()
            },
        );
    }
}

pub unsafe fn struct_of_function_type(
    ret: *mut AggregateOfImplValType,
    inner: *mut SequenceContainerOfImplConstructorOfClosureValType,
    inner_2: *mut SequenceContainerOfImplConstructorOfClosureValType,
) {
    {
        rt::temp!(t, SequenceContainerOfImplConstructorOfClosureValType);
        rt::temp!(t_2, SequenceContainerOfImplConstructorOfClosureValType);
        SequenceContainerOfImplConstructorOfClosureValType::construct_move(t.p(), inner);
        AggregateOfImplValType::construct(ret, IN_PLACE, t.live(), {
            SequenceContainerOfImplConstructorOfClosureValType::construct_move(t_2.p(), inner_2);
            t_2.live()
        });
    }
}

pub unsafe fn struct_of_num_type(ret: *mut AggregateOfImpl_2, inner: *mut ElementOfImpl<ValueType>) {
    AggregateOfImpl_2::construct_num_type(ret, IN_PLACE, &mut rt::scoped(ElementOfImpl::new_move(inner)).0);
}

/// pair_of(inner1, inner2) combinator creates a `std::pair` domain where the
/// first element is of `inner1` domain, and the second element is of `inner2`
/// domain.
///
/// Example usage:
///
///   pair_of(in_range(0, 10), Arbitrary<std::string>())
pub unsafe fn pair_of(
    ret: *mut AggregateOfImplStringValue,
    inner1: *mut ArbitraryImplString,
    inner2: *mut Domain<Value>,
) {
    {
        rt::temp!(t, ArbitraryImplString);
        rt::temp!(t_2, Domain<Value>);
        ArbitraryImplString::construct_move(t.p(), inner1);
        AggregateOfImplStringValue::construct(ret, IN_PLACE, t.live(), {
            Domain::construct_copy_2(t_2.p(), inner2);
            t_2.live()
        });
    }
}

/// tuple_of(inner...) combinator creates a `std::tuple` domain with elements of
/// `inner...` domains.
///
/// Example usage:
///
///   tuple_of(in_range(0, 10), Arbitrary<std::string>())
pub unsafe fn tuple_of_fuzz_ext_mul_pairwise_tree(
    ret: *mut AggregateOfImplI32InRangeImplSimd128,
    inner: *mut AggregateOfImplSimd128DomainSimd128Domain,
    inner_2: *mut Domain<FuzzExtMulPairwiseTree>,
    inner_3: *mut InRangeImpl<i32>,
    inner_4: *mut ArbitraryImplBool,
) {
    {
        rt::temp!(t, AggregateOfImplSimd128DomainSimd128Domain);
        rt::temp!(t_2, Domain<FuzzExtMulPairwiseTree>);
        rt::temp!(t_3, InRangeImpl<i32>);
        rt::temp!(t_4, ArbitraryImplBool);
        AggregateOfImplSimd128DomainSimd128Domain::construct_move(t.p(), inner);
        AggregateOfImplI32InRangeImplSimd128::construct(
            ret,
            IN_PLACE,
            t.live(),
            {
                Domain::construct_copy_3(t_2.p(), inner_2);
                t_2.live()
            },
            {
                InRangeImpl::construct_move(t_3.p(), inner_3);
                t_3.live()
            },
            {
                *t_4.p() = ArbitraryImplBool::new_move(inner_4);
                t_4.live()
            },
        );
    }
}

pub unsafe fn tuple_of<Inner0: Copy, T: Copy, U: Copy, V: Copy>(
    ret: *mut AggregateOfImpl1<T, { RequireCustomCorpusType::No as i32 }, Inner0, U, V>,
    inner: *mut Inner0,
) where
    DomainModel<AggregateOfImpl1<T, { RequireCustomCorpusType::No as i32 }, Inner0, U, V>, T>:
        rt::Destroy + domain_base::Construct<AggregateOfImpl1<T, { RequireCustomCorpusType::No as i32 }, Inner0, U, V>>,
    Inner0: rt::Destroy + Ctor<*mut Inner0, 0, (), (), (), (), (), (), (), (), (), ()>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
    V: aggregate_of_impl::Construct<Inner0>,
{
    {
        rt::temp!(t, Inner0);
        <Inner0 as Ctor<*mut Inner0, 0, (), (), (), (), (), (), (), (), (), ()>>::ctor(t.p(), inner);
        AggregateOfImpl1::<T, { RequireCustomCorpusType::No as i32 }, Inner0, U, V>::construct(ret, IN_PLACE, t.live());
    }
}

pub unsafe fn tuple_of_i32_bool(
    ret: *mut AggregateOfImplU8SequenceContainerOfImplBool,
    inner: *mut ArbitraryImpl<i32>,
    inner_2: *mut ArbitraryImpl<i32>,
    inner_3: *mut SequenceContainerOfImplU8,
    inner_4: *mut ArbitraryImplBool,
) {
    {
        rt::temp!(t, ArbitraryImpl<i32>);
        rt::temp!(t_2, ArbitraryImpl<i32>);
        rt::temp!(t_3, SequenceContainerOfImplU8);
        rt::temp!(t_4, ArbitraryImplBool);
        *t.p() = ArbitraryImpl::new_move(inner);
        AggregateOfImplU8SequenceContainerOfImplBool::construct(
            ret,
            IN_PLACE,
            t.live(),
            {
                *t_2.p() = ArbitraryImpl::new_move(inner_2);
                t_2.live()
            },
            {
                SequenceContainerOfImplU8::construct_move(t_3.p(), inner_3);
                t_3.live()
            },
            {
                *t_4.p() = ArbitraryImplBool::new_move(inner_4);
                t_4.live()
            },
        );
    }
}

pub unsafe fn tuple_of_i32_i32(
    ret: *mut AggregateOfImplU8SequenceContainerOfImplI32,
    inner: *mut ArbitraryImpl<i32>,
    inner_2: *mut ArbitraryImpl<i32>,
    inner_3: *mut SequenceContainerOfImplU8,
) {
    {
        rt::temp!(t, ArbitraryImpl<i32>);
        rt::temp!(t_2, ArbitraryImpl<i32>);
        rt::temp!(t_3, SequenceContainerOfImplU8);
        *t.p() = ArbitraryImpl::new_move(inner);
        AggregateOfImplU8SequenceContainerOfImplI32::construct(
            ret,
            IN_PLACE,
            t.live(),
            {
                *t_2.p() = ArbitraryImpl::new_move(inner_2);
                t_2.live()
            },
            {
                SequenceContainerOfImplU8::construct_move(t_3.p(), inner_3);
                t_3.live()
            },
        );
    }
}

pub unsafe fn tuple_of_2<Inner0: Copy, Inner1: Copy, T: Copy, U: Copy, V: Copy>(
    ret: *mut AggregateOfImpl<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, U, V>,
    inner: *mut Inner0,
    inner_2: *mut Inner1,
) where
    DomainModel<AggregateOfImpl<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, U, V>, T>:
        rt::Destroy
            + domain_base::Construct<AggregateOfImpl<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, U, V>>,
    Inner0: rt::Destroy + Ctor<*mut Inner0, 0, (), (), (), (), (), (), (), (), (), ()>,
    Inner1: rt::Destroy + Ctor<*mut Inner1, 0, (), (), (), (), (), (), (), (), (), ()>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
    V: ConstructI32<Inner0, Inner1>,
{
    {
        rt::temp!(t, Inner0);
        rt::temp!(t_2, Inner1);
        <Inner0 as Ctor<*mut Inner0, 0, (), (), (), (), (), (), (), (), (), ()>>::ctor(t.p(), inner);
        AggregateOfImpl::<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, U, V>::construct(
            ret,
            IN_PLACE,
            t.live(),
            {
                <Inner1 as Ctor<*mut Inner1, 0, (), (), (), (), (), (), (), (), (), ()>>::ctor(t_2.p(), inner_2);
                t_2.live()
            },
        );
    }
}

pub unsafe fn tuple_of_domain<Inner0: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    ret: *mut AggregateOfImpl3<tuple<T, U, V>, { RequireCustomCorpusType::No as i32 }, Inner0, Domain<U>, Domain<V>, W>,
    inner: *mut Inner0,
    inner_2: *mut Domain<U>,
    inner_3: *mut Domain<V>,
) where
    DomainModel<
        AggregateOfImpl3<tuple<T, U, V>, { RequireCustomCorpusType::No as i32 }, Inner0, Domain<U>, Domain<V>, W>,
        tuple<T, U, V>,
    >: rt::Destroy
        + domain_base::Construct<
            AggregateOfImpl3<tuple<T, U, V>, { RequireCustomCorpusType::No as i32 }, Inner0, Domain<U>, Domain<V>, W>,
        >,
    Inner0: rt::Destroy + NewWithZone<*mut Inner0, (), false, (), (), false>,
    Domain<U>: rt::Destroy + Ctor<*const Domain<U>, 0, (), (), (), (), (), (), (), (), (), ()>,
    Domain<V>: rt::Destroy + Ctor<*const Domain<V>, 0, (), (), (), (), (), (), (), (), (), ()>,
    __policy_func<unsafe fn(*mut vector<tuple<T, U, V>, allocator<tuple<T, U, V>>>, *const __policy_storage)>:
        functional::New,
    tuple<Inner0, Domain<U>, Domain<V>>: ConstructBool<*mut Inner0, *mut Domain<U>, Domain<V>, Inner0>,
{
    {
        rt::temp!(t, Inner0);
        rt::temp!(t_3, Domain<U>);
        rt::temp!(t_2, Domain<V>);
        *t.p() = <Inner0 as NewWithZone<*mut Inner0, (), false, (), (), false>>::new(inner);
        <AggregateOfImpl3<tuple<T, U, V>, { RequireCustomCorpusType::No as i32 }, Inner0, Domain<U>, Domain<V>, W>>::construct(ret, IN_PLACE, t.live(), {
            <Domain<U> as Ctor<*const Domain<U>, 0, (), (), (), (), (), (), (), (), (), ()>>::ctor(t_3.p(), inner_2);
            t_3.live()
        }, {
            <Domain<V> as Ctor<*const Domain<V>, 0, (), (), (), (), (), (), (), (), (), ()>>::ctor(t_2.p(), inner_3);
            t_2.live()
        });
    }
}

pub unsafe fn tuple_of_float32(
    ret: *mut AggregateOfImplWasmOpcode,
    inner: *mut ElementOfImplWasmOpcode,
    inner_2: *mut Domain<Float32>,
) {
    {
        rt::temp!(t, ElementOfImplWasmOpcode);
        rt::temp!(t_2, Domain<Float32>);
        *t.p() = ElementOfImplWasmOpcode::new_move(inner);
        AggregateOfImplWasmOpcode::construct(ret, IN_PLACE, t.live(), {
            Domain::construct_copy::<
                unsafe fn(*mut TypedDomainConcept<Float32>, BitGenRef) -> Float32,
                unsafe fn(*const TypedDomainConcept<Float32>, *const CopyableAny) -> Float32,
                ReversibleMapImplArbitraryFloat32Closure,
            >(t_2.p(), inner_2);
            t_2.live()
        });
    }
}

pub unsafe fn tuple_of_simd128(
    ret: *mut AggregateOfImplI32InRangeImplWasmOpcode,
    inner: *mut ElementOfImplWasmOpcode,
    inner_2: *mut AggregateOfImplSimd128DomainSimd128,
    inner_3: *mut InRangeImpl<i32>,
    inner_4: *mut ArbitraryImplBool,
) {
    {
        rt::temp!(t, ElementOfImplWasmOpcode);
        rt::temp!(t_3, AggregateOfImplSimd128DomainSimd128);
        rt::temp!(t_2, InRangeImpl<i32>);
        rt::temp!(t_4, ArbitraryImplBool);
        *t.p() = ElementOfImplWasmOpcode::new_move(inner);
        AggregateOfImplI32InRangeImplWasmOpcode::construct(
            ret,
            IN_PLACE,
            t.live(),
            {
                AggregateOfImplSimd128DomainSimd128::construct_move(t_3.p(), inner_2);
                t_3.live()
            },
            {
                InRangeImpl::construct_move(t_2.p(), inner_3);
                t_2.live()
            },
            {
                *t_4.p() = ArbitraryImplBool::new_move(inner_4);
                t_4.live()
            },
        );
    }
}

pub unsafe fn tuple_of_wasm_opcode_fuzz_binop_op(
    ret: *mut AggregateOfImplSimd128DomainFuzzBinopOp,
    inner: *mut ElementOfImplWasmOpcode,
    inner_2: *mut ElementOfImplWasmOpcode,
    inner_3: *mut Domain<Simd128>,
    inner_4: *mut FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
) {
    {
        rt::temp!(t, ElementOfImplWasmOpcode);
        rt::temp!(t_3, ElementOfImplWasmOpcode);
        rt::temp!(t_4, Domain<Simd128>);
        rt::temp!(t_2, FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>);
        *t.p() = ElementOfImplWasmOpcode::new_move(inner);
        AggregateOfImplSimd128DomainFuzzBinopOp::construct(
            ret,
            IN_PLACE,
            t.live(),
            {
                *t_3.p() = ElementOfImplWasmOpcode::new_move(inner_2);
                t_3.live()
            },
            {
                Domain::construct_copy::<
                    unsafe fn(*mut TypedDomainConcept<Simd128>, BitGenRef) -> Simd128,
                    unsafe fn(*const TypedDomainConcept<Simd128>, *const CopyableAny) -> Simd128,
                    ReversibleMapImplArbitrarySimdClosure,
                >(t_4.p(), inner_3);
                t_4.live()
            },
            {
                FilterImpl::<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>::construct_move(t_2.p(), inner_4);
                t_2.live()
            },
        );
    }
}

pub unsafe fn tuple_of_wasm_opcode_simd128(
    ret: *mut AggregateOfImplWasmOpcodeElementOfImplSimd128,
    inner: *mut ElementOfImplWasmOpcode,
    inner_2: *mut ElementOfImplWasmOpcode,
    inner_3: *mut ElementOfImplWasmOpcode,
    inner_4: *mut AggregateOfImplSimd128DomainSimd128Domain,
    inner_5: *mut AggregateOfImplU8InRangeImplU8,
    inner_6: *mut AggregateOfImplU8InRangeImplU8,
    inner_7: *mut AggregateOfImplU8InRangeImplU8,
    inner_8: *mut AggregateOfImplU8InRangeImplU8,
    inner_9: *mut AggregateOfImplU8InRangeImplU8,
    inner_10: *mut AggregateOfImplU8InRangeImplU8,
    inner_11: *mut InRangeImpl<i32>,
    inner_12: *mut ArbitraryImplBool,
) {
    {
        rt::temp!(t, ElementOfImplWasmOpcode);
        rt::temp!(t_9, ElementOfImplWasmOpcode);
        rt::temp!(t_10, ElementOfImplWasmOpcode);
        rt::temp!(t_11, AggregateOfImplSimd128DomainSimd128Domain);
        rt::temp!(t_2, AggregateOfImplU8InRangeImplU8);
        rt::temp!(t_3, AggregateOfImplU8InRangeImplU8);
        rt::temp!(t_4, AggregateOfImplU8InRangeImplU8);
        rt::temp!(t_5, AggregateOfImplU8InRangeImplU8);
        rt::temp!(t_6, AggregateOfImplU8InRangeImplU8);
        rt::temp!(t_7, AggregateOfImplU8InRangeImplU8);
        rt::temp!(t_8, InRangeImpl<i32>);
        rt::temp!(t_12, ArbitraryImplBool);
        *t.p() = ElementOfImplWasmOpcode::new_move(inner);
        AggregateOfImplWasmOpcodeElementOfImplSimd128::construct(
            ret,
            IN_PLACE,
            t.live(),
            {
                *t_9.p() = ElementOfImplWasmOpcode::new_move(inner_2);
                t_9.live()
            },
            {
                *t_10.p() = ElementOfImplWasmOpcode::new_move(inner_3);
                t_10.live()
            },
            {
                AggregateOfImplSimd128DomainSimd128Domain::construct_move(t_11.p(), inner_4);
                t_11.live()
            },
            {
                AggregateOfImplU8InRangeImplU8::construct_move(t_2.p(), inner_5);
                t_2.live()
            },
            {
                AggregateOfImplU8InRangeImplU8::construct_move(t_3.p(), inner_6);
                t_3.live()
            },
            {
                AggregateOfImplU8InRangeImplU8::construct_move(t_4.p(), inner_7);
                t_4.live()
            },
            {
                AggregateOfImplU8InRangeImplU8::construct_move(t_5.p(), inner_8);
                t_5.live()
            },
            {
                AggregateOfImplU8InRangeImplU8::construct_move(t_6.p(), inner_9);
                t_6.live()
            },
            {
                AggregateOfImplU8InRangeImplU8::construct_move(t_7.p(), inner_10);
                t_7.live()
            },
            {
                InRangeImpl::construct_move(t_8.p(), inner_11);
                t_8.live()
            },
            {
                *t_12.p() = ArbitraryImplBool::new_move(inner_12);
                t_12.live()
            },
        );
    }
}

pub unsafe fn tuple_of_wasm_opcode_wasm_opcode(
    ret: *mut AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
    inner: *mut ElementOfImplWasmOpcode,
    inner_2: *mut ElementOfImplWasmOpcode,
    inner_3: *mut ElementOfImplWasmOpcode,
    inner_4: *mut ElementOfImplWasmOpcode,
    inner_5: *mut AggregateOfImplSimd128,
    inner_6: *mut OneOfImplI32,
    inner_7: *mut InRangeImpl<u8>,
    inner_8: *mut InRangeImpl<i32>,
    inner_9: *mut ArbitraryImplBool,
) {
    {
        rt::temp!(t, ElementOfImplWasmOpcode);
        rt::temp!(t_5, ElementOfImplWasmOpcode);
        rt::temp!(t_6, ElementOfImplWasmOpcode);
        rt::temp!(t_7, ElementOfImplWasmOpcode);
        rt::temp!(t_8, AggregateOfImplSimd128);
        rt::temp!(t_2, OneOfImplI32);
        rt::temp!(t_3, InRangeImpl<u8>);
        rt::temp!(t_4, InRangeImpl<i32>);
        rt::temp!(t_9, ArbitraryImplBool);
        *t.p() = ElementOfImplWasmOpcode::new_move(inner);
        AggregateOfImplWasmOpcodeElementOfImplWasmOpcode::construct(
            ret,
            IN_PLACE,
            t.live(),
            {
                *t_5.p() = ElementOfImplWasmOpcode::new_move(inner_2);
                t_5.live()
            },
            {
                *t_6.p() = ElementOfImplWasmOpcode::new_move(inner_3);
                t_6.live()
            },
            {
                *t_7.p() = ElementOfImplWasmOpcode::new_move(inner_4);
                t_7.live()
            },
            {
                AggregateOfImplSimd128::construct_move(t_8.p(), inner_5);
                t_8.live()
            },
            {
                OneOfImplI32::construct_move(t_2.p(), inner_6);
                t_2.live()
            },
            {
                InRangeImpl::construct_move(t_3.p(), inner_7);
                t_3.live()
            },
            {
                InRangeImpl::construct_move(t_4.p(), inner_8);
                t_4.live()
            },
            {
                *t_9.p() = ArbitraryImplBool::new_move(inner_9);
                t_9.live()
            },
        );
    }
}

pub unsafe fn tuple_of_fn(ret: *mut AggregateOfImplFn, inner: *mut MapImplValue) {
    {
        rt::temp!(t, MapImplValue);
        MapImplValue::construct_move_fn(t.p(), inner);
        AggregateOfImplFn::construct(ret, IN_PLACE, t.live());
    }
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
    ret: *mut VariantOfImplGenericKind,
    inner: *mut ElementOfImplGenericKind,
    inner_2: *mut InRangeImpl<u32>,
) {
    {
        rt::temp!(t, ElementOfImplGenericKind);
        rt::temp!(t_2, InRangeImpl<u32>);
        *t.p() = ElementOfImplGenericKind::new_move(inner);
        VariantOfImplGenericKind::construct(ret, IN_PLACE, t.live(), {
            InRangeImpl::construct_move(t_2.p(), inner_2);
            t_2.live()
        });
    }
}

pub unsafe fn variant_of_function_type(
    ret: *mut VariantOfImplFunctionType,
    inner: *mut AggregateOfImplValType,
    inner_2: *mut AggregateOfImplFieldType,
    inner_3: *mut AggregateOfImplYes,
) {
    {
        rt::temp!(t, AggregateOfImplValType);
        rt::temp!(t_2, AggregateOfImplFieldType);
        rt::temp!(t_3, AggregateOfImplYes);
        AggregateOfImplValType::construct_move(t.p(), inner);
        VariantOfImplFunctionType::construct(
            ret,
            IN_PLACE,
            t.live(),
            {
                AggregateOfImplFieldType::construct_move(t_2.p(), inner_2);
                t_2.live()
            },
            {
                AggregateOfImplYes::construct_move(t_3.p(), inner_3);
                t_3.live()
            },
        );
    }
}

pub unsafe fn variant_of_num_type(
    ret: *mut VariantOfImplNumType,
    inner: *mut AggregateOfImpl_2,
    inner_2: *mut MapImplSharedFlag,
) {
    {
        rt::temp!(t, AggregateOfImpl_2);
        rt::temp!(t_2, MapImplSharedFlag);
        AggregateOfImpl_2::construct_move_num_type(t.p(), inner);
        VariantOfImplNumType::construct(ret, IN_PLACE, t.live(), {
            MapImplSharedFlag::construct_move(t_2.p(), inner_2);
            t_2.live()
        });
    }
}

pub unsafe fn variant_of_num_type_2(
    ret: *mut VariantOfImplNumType,
    inner: *mut AggregateOfImpl_2,
    inner_2: *mut MapImplSharedFlag,
) {
    {
        rt::temp!(t, AggregateOfImpl_2);
        rt::temp!(t_2, MapImplSharedFlag);
        AggregateOfImpl_2::construct_move_num_type(t.p(), inner);
        variant_of_num_type(ret, t.live(), {
            MapImplSharedFlag::construct_move(t_2.p(), inner_2);
            t_2.live()
        });
    }
}

pub unsafe fn variant_of_generic_kind_2(
    ret: *mut VariantOfImplGenericKind,
    inner: *mut ElementOfImplGenericKind,
    inner_2: *mut InRangeImpl<u32>,
) {
    {
        rt::temp!(t, ElementOfImplGenericKind);
        rt::temp!(t_2, InRangeImpl<u32>);
        *t.p() = ElementOfImplGenericKind::new_move(inner);
        variant_of_generic_kind(ret, t.live(), {
            InRangeImpl::construct_move(t_2.p(), inner_2);
            t_2.live()
        });
    }
}

/// Map(mapper, inner...) combinator creates a domain that uses the `mapper`
/// function to map the values created by the `inner...` domains.
/// Example usage:
///
///   Map([](int i) { return 2 * i; }, Arbitrary<int>())
///
/// Note: `Map` doesn't support seeds. See `reversible_map` if you needs seeds.
pub unsafe fn map_arbitrary_json_primitive_closure<Inner0: Copy, T: Copy, U: Copy, V: Copy>(
    ret: *mut MapImpl<ArbitraryJsonPrimitiveClosure<T>, Inner0, Value, U, V>,
    mapper: ArbitraryJsonPrimitiveClosure<T>,
    inner: *mut Inner0,
) where
    DomainModel<MapImpl<ArbitraryJsonPrimitiveClosure<T>, Inner0, Value, U, V>, Value>:
        rt::Destroy + domain_base::Construct<MapImpl<ArbitraryJsonPrimitiveClosure<T>, Inner0, Value, U, V>>,
    Inner0: rt::Destroy + NewWithZone<*mut Inner0, (), false, (), (), false>,
    V: map_impl::New<Inner0>,
{
    <MapImpl<ArbitraryJsonPrimitiveClosure<T>, Inner0, Value, U, V>>::construct(
        ret,
        mapper,
        &mut rt::scoped(<Inner0 as NewWithZone<*mut Inner0, (), false, (), (), false>>::new(inner)).0,
    );
}

pub unsafe fn map<Mapper: Copy, Inner0: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    ret: *mut MapImpl<Mapper, Inner0, T, U, V, W>,
    mapper: Mapper,
    inner: *mut Inner0,
) where
    DomainModel<MapImpl<Mapper, Inner0, T, U, V, W>, T>:
        rt::Destroy + domain_base::Construct<MapImpl<Mapper, Inner0, T, U, V, W>>,
    Inner0: rt::Destroy + Ctor<*mut Inner0, 0, (), (), (), (), (), (), (), (), (), ()>,
    __policy_func<unsafe fn(*mut W, *const __policy_storage)>: functional::New,
    V: aggregate_of_impl::Construct<Inner0>,
{
    {
        rt::temp!(t, Inner0);
        MapImpl::<Mapper, Inner0, T, U, V, W>::construct_2(ret, mapper, {
            <Inner0 as Ctor<*mut Inner0, 0, (), (), (), (), (), (), (), (), (), ()>>::ctor(t.p(), inner);
            t.live()
        });
    }
}

pub unsafe fn map_ext_mul_pairwise_tree_closure(
    ret: *mut MapImplWasmOpcode,
    mapper: ExtMulPairwiseTreeClosure,
    inner: *mut ElementOfImplWasmOpcode,
    inner_2: *mut ElementOfImplWasmOpcode,
    inner_3: *mut InRangeImpl<u8>,
    inner_4: *mut InRangeImpl<u8>,
    inner_5: *mut ElementOfImplWasmOpcode,
    inner_6: *mut ElementOfImplWasmOpcode,
    inner_7: *mut InRangeImpl<u8>,
    inner_8: *mut InRangeImpl<u8>,
    inner_9: *mut ElementOfImplWasmOpcode,
    inner_10: *mut InRangeImpl<u8>,
    inner_11: *mut ArbitraryImplBool,
    inner_12: *mut ElementOfImplWasmOpcode,
    inner_13: *mut ArbitraryImplBool,
) {
    {
        rt::temp!(t, ElementOfImplWasmOpcode);
        rt::temp!(t_6, ElementOfImplWasmOpcode);
        rt::temp!(t_7, InRangeImpl<u8>);
        rt::temp!(t_2, InRangeImpl<u8>);
        rt::temp!(t_8, ElementOfImplWasmOpcode);
        rt::temp!(t_9, ElementOfImplWasmOpcode);
        rt::temp!(t_3, InRangeImpl<u8>);
        rt::temp!(t_4, InRangeImpl<u8>);
        rt::temp!(t_10, ElementOfImplWasmOpcode);
        rt::temp!(t_5, InRangeImpl<u8>);
        rt::temp!(t_11, ArbitraryImplBool);
        rt::temp!(t_12, ElementOfImplWasmOpcode);
        rt::temp!(t_13, ArbitraryImplBool);
        MapImplWasmOpcode::construct(
            ret,
            mapper,
            {
                *t.p() = ElementOfImplWasmOpcode::new_move(inner);
                t.live()
            },
            {
                *t_6.p() = ElementOfImplWasmOpcode::new_move(inner_2);
                t_6.live()
            },
            {
                InRangeImpl::construct_move(t_7.p(), inner_3);
                t_7.live()
            },
            {
                InRangeImpl::construct_move(t_2.p(), inner_4);
                t_2.live()
            },
            {
                *t_8.p() = ElementOfImplWasmOpcode::new_move(inner_5);
                t_8.live()
            },
            {
                *t_9.p() = ElementOfImplWasmOpcode::new_move(inner_6);
                t_9.live()
            },
            {
                InRangeImpl::construct_move(t_3.p(), inner_7);
                t_3.live()
            },
            {
                InRangeImpl::construct_move(t_4.p(), inner_8);
                t_4.live()
            },
            {
                *t_10.p() = ElementOfImplWasmOpcode::new_move(inner_9);
                t_10.live()
            },
            {
                InRangeImpl::construct_move(t_5.p(), inner_10);
                t_5.live()
            },
            {
                *t_11.p() = ArbitraryImplBool::new_move(inner_11);
                t_11.live()
            },
            {
                *t_12.p() = ElementOfImplWasmOpcode::new_move(inner_12);
                t_12.live()
            },
            {
                *t_13.p() = ArbitraryImplBool::new_move(inner_13);
                t_13.live()
            },
        );
    }
}

pub unsafe fn map_fn<Inner0: Copy, T: Copy, U: Copy, V: Copy>(
    ret: *mut MapImpl<Option<unsafe fn(*mut Value, *const T)>, Inner0, Value, TupleList<list<U, allocator<U>>>, V>,
    mapper: Option<unsafe fn(*mut Value, *const T)>,
    inner: *mut Inner0,
) where
    DomainModel<
        MapImpl<Option<unsafe fn(*mut Value, *const T)>, Inner0, Value, TupleList<list<U, allocator<U>>>, V>,
        Value,
    >: rt::Destroy
        + domain_base::Construct<
            MapImpl<Option<unsafe fn(*mut Value, *const T)>, Inner0, Value, TupleList<list<U, allocator<U>>>, V>,
        >,
    Inner0: rt::Destroy + Ctor<*mut Inner0, 0, (), (), (), (), (), (), (), (), (), ()>,
    V: aggregate_of_impl::Construct<Inner0>,
{
    {
        rt::temp!(t, Inner0);
        <MapImpl<Option<unsafe fn(*mut Value, *const T)>, Inner0, Value, TupleList<list<U, allocator<U>>>, V>>::construct(ret, mapper, {
            <Inner0 as Ctor<*mut Inner0, 0, (), (), (), (), (), (), (), (), (), ()>>::ctor(t.p(), inner);
            t.live()
        });
    }
}

pub unsafe fn map_fn_value(
    ret: *mut MapImplValue,
    mapper: Option<unsafe fn(*mut string, *const Value)>,
    inner: *mut Domain<Value>,
) {
    {
        rt::temp!(t, Domain<Value>);
        MapImplValue::construct(ret, mapper, {
            Domain::construct_copy_2(t.p(), inner);
            t.live()
        });
    }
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
    ret: *mut ReversibleMapImplArbitraryFloat32Closure,
    mapper: ArbitraryFloat32Closure,
    inv_mapper: ArbitraryFloat32Closure_2,
    inner: *mut ArbitraryImpl<u32>,
) {
    ReversibleMapImplArbitraryFloat32Closure::construct(
        ret,
        mapper,
        inv_mapper,
        &mut rt::scoped(ArbitraryImpl::new_move(inner)).0,
    );
}

pub unsafe fn reversible_map_arbitrary_simd_closure(
    ret: *mut ReversibleMapImplArbitrarySimdClosure,
    mapper: ArbitrarySimdClosure,
    inv_mapper: ArbitrarySimdClosure_2,
    inner: *mut AggregateOfImplI32ArbitraryImpl,
) {
    {
        rt::temp!(t, AggregateOfImplI32ArbitraryImpl);
        ReversibleMapImplArbitrarySimdClosure::construct(ret, mapper, inv_mapper, {
            AggregateOfImplI32ArbitraryImpl::construct_move(t.p(), inner);
            t.live()
        });
    }
}

/// vector_of(inner) combinator creates a `std::vector` domain with elements of
/// the `inner` domain.
///
/// Example usage:
///
///   vector_of(in_range(1, 2021))  // std::vector of years.
pub unsafe fn vector_of_domain<T: Copy, U: Copy, V: Copy, W: Copy>(
    ret: *mut SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
    inner: *mut Domain<T>,
) where
    unique_ptr<TypedDomainConcept<T>, default_delete<TypedDomainConcept<T>>>: rt::Destroy,
    DomainModel<
        SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
        vector<T, allocator<T>>,
    >: rt::Destroy
        + domain_base::Construct<
            SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
        >,
    Domain<T>: rt::Destroy + Ctor<*const Domain<T>, 0, (), (), (), (), (), (), (), (), (), ()>,
    DomainModel<W, T>: TypedClone<T>,
    __policy_func<
        unsafe fn(*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>, *const __policy_storage),
    >: functional::New,
{
    {
        rt::temp!(t, Domain<T>);
        Domain::<T>::construct_copy::<U, V, W>(t.p(), inner);
        container_of_vector_domain::<T>(ret, t.live());
    }
}

pub unsafe fn vector_of<Inner: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    ret: *mut SequenceContainerOfImpl<vector<T, allocator<T>>, Inner, U, V, W>,
    inner: *mut Inner,
) where
    Inner: rt::Destroy + Ctor<*mut Inner, 0, (), (), (), (), (), (), (), (), (), ()>,
    ContainerOfImplBase<
        SequenceContainerOfImpl<vector<T, allocator<T>>, Inner, U, V, W>,
        vector<T, allocator<T>>,
        Inner,
        U,
        V,
        W,
    >: container_of_impl::Construct<Inner>,
{
    {
        rt::temp!(t, Inner);
        <Inner as Ctor<*mut Inner, 0, (), (), (), (), (), (), (), (), (), ()>>::ctor(t.p(), inner);
        container_of(ret, t.live());
    }
}

pub unsafe fn vector_of_2<Inner: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    ret: *mut SequenceContainerOfImpl<vector<T, allocator<T>>, Inner, U, V, W>,
    inner: *mut Inner,
) where
    Inner: rt::Destroy + NewWithZone<*mut Inner, (), false, (), (), false>,
    ContainerOfImplBase<
        SequenceContainerOfImpl<vector<T, allocator<T>>, Inner, U, V, W>,
        vector<T, allocator<T>>,
        Inner,
        U,
        V,
        W,
    >: ConstructU8<Inner>,
{
    container_of_vector(
        ret,
        &mut rt::scoped(<Inner as NewWithZone<*mut Inner, (), false, (), (), false>>::new(inner)).0,
    );
}

/// set_of(inner) combinator creates a `std::set` domain with elements of the
/// `inner` domain.
///
/// Example usage:
///
///   set_of(in_range(1, 2021))
pub unsafe fn set_of(
    ret: *mut AssociativeContainerOfImpl<SetI32Allocator, InRangeImpl<i32>, i32>,
    inner: *mut InRangeImpl<i32>,
) {
    {
        rt::temp!(t, InRangeImpl<i32>);
        InRangeImpl::construct_move(t.p(), inner);
        container_of(ret, t.live());
    }
}

/// map_of(key_domain, value_domain) combinator creates a `std::map` domain with
/// keys from the `key_domain` domain, and values from the `value_domain` domain.
///
/// Example usage:
///
///   map_of(in_range(1, 100), Arbitrary<std::string>())
pub unsafe fn map_of(
    ret: *mut AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>,
    key_domain: *mut ArbitraryImplString,
    value_domain: *mut Domain<Value>,
) {
    {
        rt::temp!(t, ArbitraryImplString);
        rt::temp!(t_2, Domain<Value>);
        rt::temp!(t_3, AggregateOfImplStringValue);
        pair_of(
            t_3.p(),
            {
                ArbitraryImplString::construct_move(t.p(), key_domain);
                t.live()
            },
            {
                Domain::construct_copy_2(t_2.p(), value_domain);
                t_2.live()
            },
        );
        container_of::<AggregateOfImplStringValue, _>(ret, t_3.live());
    }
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
    ret: *mut AggregateOfImplSimd128DomainSimd128Domain,
    inner: *mut Domain<Simd128>,
    inner_2: *mut Domain<Simd128>,
    inner_3: *mut Domain<Simd128>,
    inner_4: *mut Domain<Simd128>,
) {
    // All value_types of inner domains must be the same, though they can have
    // different corpus_types.
    {
        rt::temp!(t, Domain<Simd128>);
        rt::temp!(t_2, Domain<Simd128>);
        rt::temp!(t_3, Domain<Simd128>);
        rt::temp!(t_4, Domain<Simd128>);
        Domain::construct_copy::<
            unsafe fn(*mut TypedDomainConcept<Simd128>, BitGenRef) -> Simd128,
            unsafe fn(*const TypedDomainConcept<Simd128>, *const CopyableAny) -> Simd128,
            ReversibleMapImplArbitrarySimdClosure,
        >(t.p(), inner);
        AggregateOfImplSimd128DomainSimd128Domain::construct(
            ret,
            IN_PLACE,
            t.live(),
            {
                Domain::construct_copy::<
                    unsafe fn(*mut TypedDomainConcept<Simd128>, BitGenRef) -> Simd128,
                    unsafe fn(*const TypedDomainConcept<Simd128>, *const CopyableAny) -> Simd128,
                    ReversibleMapImplArbitrarySimdClosure,
                >(t_2.p(), inner_2);
                t_2.live()
            },
            {
                Domain::construct_copy::<
                    unsafe fn(*mut TypedDomainConcept<Simd128>, BitGenRef) -> Simd128,
                    unsafe fn(*const TypedDomainConcept<Simd128>, *const CopyableAny) -> Simd128,
                    ReversibleMapImplArbitrarySimdClosure,
                >(t_3.p(), inner_3);
                t_3.live()
            },
            {
                Domain::construct_copy::<
                    unsafe fn(*mut TypedDomainConcept<Simd128>, BitGenRef) -> Simd128,
                    unsafe fn(*const TypedDomainConcept<Simd128>, *const CopyableAny) -> Simd128,
                    ReversibleMapImplArbitrarySimdClosure,
                >(t_4.p(), inner_4);
                t_4.live()
            },
        );
    }
}

pub unsafe fn array_of_with_3_inner(
    ret: *mut AggregateOfImplSimd128DomainSimd128,
    inner: *mut Domain<Simd128>,
    inner_2: *mut Domain<Simd128>,
    inner_3: *mut Domain<Simd128>,
) {
    // All value_types of inner domains must be the same, though they can have
    // different corpus_types.
    {
        rt::temp!(t, Domain<Simd128>);
        rt::temp!(t_2, Domain<Simd128>);
        rt::temp!(t_3, Domain<Simd128>);
        Domain::construct_copy::<
            unsafe fn(*mut TypedDomainConcept<Simd128>, BitGenRef) -> Simd128,
            unsafe fn(*const TypedDomainConcept<Simd128>, *const CopyableAny) -> Simd128,
            ReversibleMapImplArbitrarySimdClosure,
        >(t.p(), inner);
        AggregateOfImplSimd128DomainSimd128::construct(
            ret,
            IN_PLACE,
            t.live(),
            {
                Domain::construct_copy::<
                    unsafe fn(*mut TypedDomainConcept<Simd128>, BitGenRef) -> Simd128,
                    unsafe fn(*const TypedDomainConcept<Simd128>, *const CopyableAny) -> Simd128,
                    ReversibleMapImplArbitrarySimdClosure,
                >(t_2.p(), inner_2);
                t_2.live()
            },
            {
                Domain::construct_copy::<
                    unsafe fn(*mut TypedDomainConcept<Simd128>, BitGenRef) -> Simd128,
                    unsafe fn(*const TypedDomainConcept<Simd128>, *const CopyableAny) -> Simd128,
                    ReversibleMapImplArbitrarySimdClosure,
                >(t_3.p(), inner_3);
                t_3.live()
            },
        );
    }
}

pub unsafe fn array_of_with_2_inner(
    ret: *mut AggregateOfImplSimd128,
    inner: *mut Domain<Simd128>,
    inner_2: *mut Domain<Simd128>,
) {
    // All value_types of inner domains must be the same, though they can have
    // different corpus_types.
    {
        rt::temp!(t, Domain<Simd128>);
        rt::temp!(t_2, Domain<Simd128>);
        Domain::construct_copy::<
            unsafe fn(*mut TypedDomainConcept<Simd128>, BitGenRef) -> Simd128,
            unsafe fn(*const TypedDomainConcept<Simd128>, *const CopyableAny) -> Simd128,
            ReversibleMapImplArbitrarySimdClosure,
        >(t.p(), inner);
        AggregateOfImplSimd128::construct(ret, IN_PLACE, t.live(), {
            Domain::construct_copy::<
                unsafe fn(*mut TypedDomainConcept<Simd128>, BitGenRef) -> Simd128,
                unsafe fn(*const TypedDomainConcept<Simd128>, *const CopyableAny) -> Simd128,
                ReversibleMapImplArbitrarySimdClosure,
            >(t_2.p(), inner_2);
            t_2.live()
        });
    }
}

pub unsafe fn array_of_with_inner_i32(
    ret: *mut AggregateOfImplI32ArbitraryImpl,
    inner: *mut ArbitraryImpl<i32>,
    inner_2: *mut ArbitraryImpl<i32>,
    inner_3: *mut ArbitraryImpl<i32>,
    inner_4: *mut ArbitraryImpl<i32>,
) {
    // All value_types of inner domains must be the same, though they can have
    // different corpus_types.
    AggregateOfImplI32ArbitraryImpl::construct(
        ret,
        IN_PLACE,
        &mut rt::scoped(ArbitraryImpl::new_move(inner)).0,
        &mut rt::scoped(ArbitraryImpl::new_move(inner_2)).0,
        &mut rt::scoped(ArbitraryImpl::new_move(inner_3)).0,
        &mut rt::scoped(ArbitraryImpl::new_move(inner_4)).0,
    );
}

pub unsafe fn array_of_with_inner_u8(
    ret: *mut AggregateOfImplU8InRangeImplU8,
    inner: *mut InRangeImpl<u8>,
    inner_2: *mut InRangeImpl<u8>,
    inner_3: *mut InRangeImpl<u8>,
    inner_4: *mut InRangeImpl<u8>,
    inner_5: *mut InRangeImpl<u8>,
    inner_6: *mut InRangeImpl<u8>,
    inner_7: *mut InRangeImpl<u8>,
    inner_8: *mut InRangeImpl<u8>,
    inner_9: *mut InRangeImpl<u8>,
    inner_10: *mut InRangeImpl<u8>,
    inner_11: *mut InRangeImpl<u8>,
    inner_12: *mut InRangeImpl<u8>,
    inner_13: *mut InRangeImpl<u8>,
    inner_14: *mut InRangeImpl<u8>,
    inner_15: *mut InRangeImpl<u8>,
    inner_16: *mut InRangeImpl<u8>,
) {
    // All value_types of inner domains must be the same, though they can have
    // different corpus_types.
    {
        rt::temp!(t, InRangeImpl<u8>);
        rt::temp!(t_2, InRangeImpl<u8>);
        rt::temp!(t_3, InRangeImpl<u8>);
        rt::temp!(t_4, InRangeImpl<u8>);
        rt::temp!(t_5, InRangeImpl<u8>);
        rt::temp!(t_6, InRangeImpl<u8>);
        rt::temp!(t_7, InRangeImpl<u8>);
        rt::temp!(t_8, InRangeImpl<u8>);
        rt::temp!(t_9, InRangeImpl<u8>);
        rt::temp!(t_10, InRangeImpl<u8>);
        rt::temp!(t_11, InRangeImpl<u8>);
        rt::temp!(t_12, InRangeImpl<u8>);
        rt::temp!(t_13, InRangeImpl<u8>);
        rt::temp!(t_14, InRangeImpl<u8>);
        rt::temp!(t_15, InRangeImpl<u8>);
        rt::temp!(t_16, InRangeImpl<u8>);
        InRangeImpl::construct_move(t.p(), inner);
        AggregateOfImplU8InRangeImplU8::construct(
            ret,
            IN_PLACE,
            t.live(),
            {
                InRangeImpl::construct_move(t_2.p(), inner_2);
                t_2.live()
            },
            {
                InRangeImpl::construct_move(t_3.p(), inner_3);
                t_3.live()
            },
            {
                InRangeImpl::construct_move(t_4.p(), inner_4);
                t_4.live()
            },
            {
                InRangeImpl::construct_move(t_5.p(), inner_5);
                t_5.live()
            },
            {
                InRangeImpl::construct_move(t_6.p(), inner_6);
                t_6.live()
            },
            {
                InRangeImpl::construct_move(t_7.p(), inner_7);
                t_7.live()
            },
            {
                InRangeImpl::construct_move(t_8.p(), inner_8);
                t_8.live()
            },
            {
                InRangeImpl::construct_move(t_9.p(), inner_9);
                t_9.live()
            },
            {
                InRangeImpl::construct_move(t_10.p(), inner_10);
                t_10.live()
            },
            {
                InRangeImpl::construct_move(t_11.p(), inner_11);
                t_11.live()
            },
            {
                InRangeImpl::construct_move(t_12.p(), inner_12);
                t_12.live()
            },
            {
                InRangeImpl::construct_move(t_13.p(), inner_13);
                t_13.live()
            },
            {
                InRangeImpl::construct_move(t_14.p(), inner_14);
                t_14.live()
            },
            {
                InRangeImpl::construct_move(t_15.p(), inner_15);
                t_15.live()
            },
            {
                InRangeImpl::construct_move(t_16.p(), inner_16);
                t_16.live()
            },
        );
    }
}

pub unsafe fn array_of<const N: i32, Inner: Copy, T: Copy, const M: usize>(ret: *mut T, inner: *const Inner)
where
    *mut T: ApplyIndex<ArrayOfClosure<N, Inner>, M, (), (), (), (), (), (), ()>,
{
    // Use the above specialization, passing (copying) `inner` N times.
    <*mut T as ApplyIndex<ArrayOfClosure<N, Inner>, M, (), (), (), (), (), (), ()>>::apply_index(
        ret,
        ArrayOfClosure::<N, Inner> { inner },
    );
}

pub trait ApplyIndex<F, const N: usize, T, U, V, W, X, Y, Z>: Sized {
    unsafe fn apply_index(ret: Self, f: F);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayOfClosure<const N: i32, Inner> {
    pub inner: *const Inner,
}

impl ArrayOfClosure<4, Domain<Simd128>> {
    #[inline]
    pub unsafe fn call(
        ret: *mut AggregateOfImplSimd128DomainSimd128Domain,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, Domain<Simd128>);
            rt::temp!(t_2, Domain<Simd128>);
            rt::temp!(t_3, Domain<Simd128>);
            rt::temp!(t_4, Domain<Simd128>);
            Domain::construct_copy::<
                unsafe fn(*mut TypedDomainConcept<Simd128>, BitGenRef) -> Simd128,
                unsafe fn(*const TypedDomainConcept<Simd128>, *const CopyableAny) -> Simd128,
                ReversibleMapImplArbitrarySimdClosure,
            >(t.p(), (*this).inner);
            array_of_with_4_inner(
                ret,
                t.live(),
                {
                    Domain::construct_copy::<
                        unsafe fn(*mut TypedDomainConcept<Simd128>, BitGenRef) -> Simd128,
                        unsafe fn(*const TypedDomainConcept<Simd128>, *const CopyableAny) -> Simd128,
                        ReversibleMapImplArbitrarySimdClosure,
                    >(t_2.p(), (*this).inner);
                    t_2.live()
                },
                {
                    Domain::construct_copy::<
                        unsafe fn(*mut TypedDomainConcept<Simd128>, BitGenRef) -> Simd128,
                        unsafe fn(*const TypedDomainConcept<Simd128>, *const CopyableAny) -> Simd128,
                        ReversibleMapImplArbitrarySimdClosure,
                    >(t_3.p(), (*this).inner);
                    t_3.live()
                },
                {
                    Domain::construct_copy::<
                        unsafe fn(*mut TypedDomainConcept<Simd128>, BitGenRef) -> Simd128,
                        unsafe fn(*const TypedDomainConcept<Simd128>, *const CopyableAny) -> Simd128,
                        ReversibleMapImplArbitrarySimdClosure,
                    >(t_4.p(), (*this).inner);
                    t_4.live()
                },
            );
        }
    }
}

impl ArrayOfClosure<3, Domain<Simd128>> {
    #[inline]
    pub unsafe fn call(
        ret: *mut AggregateOfImplSimd128DomainSimd128,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, Domain<Simd128>);
            rt::temp!(t_2, Domain<Simd128>);
            rt::temp!(t_3, Domain<Simd128>);
            Domain::construct_copy::<
                unsafe fn(*mut TypedDomainConcept<Simd128>, BitGenRef) -> Simd128,
                unsafe fn(*const TypedDomainConcept<Simd128>, *const CopyableAny) -> Simd128,
                ReversibleMapImplArbitrarySimdClosure,
            >(t.p(), (*this).inner);
            array_of_with_3_inner(
                ret,
                t.live(),
                {
                    Domain::construct_copy::<
                        unsafe fn(*mut TypedDomainConcept<Simd128>, BitGenRef) -> Simd128,
                        unsafe fn(*const TypedDomainConcept<Simd128>, *const CopyableAny) -> Simd128,
                        ReversibleMapImplArbitrarySimdClosure,
                    >(t_2.p(), (*this).inner);
                    t_2.live()
                },
                {
                    Domain::construct_copy::<
                        unsafe fn(*mut TypedDomainConcept<Simd128>, BitGenRef) -> Simd128,
                        unsafe fn(*const TypedDomainConcept<Simd128>, *const CopyableAny) -> Simd128,
                        ReversibleMapImplArbitrarySimdClosure,
                    >(t_3.p(), (*this).inner);
                    t_3.live()
                },
            );
        }
    }
}

impl ArrayOfClosure<2, Domain<Simd128>> {
    #[inline]
    pub unsafe fn call(
        ret: *mut AggregateOfImplSimd128,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, Domain<Simd128>);
            rt::temp!(t_2, Domain<Simd128>);
            Domain::construct_copy::<
                unsafe fn(*mut TypedDomainConcept<Simd128>, BitGenRef) -> Simd128,
                unsafe fn(*const TypedDomainConcept<Simd128>, *const CopyableAny) -> Simd128,
                ReversibleMapImplArbitrarySimdClosure,
            >(t.p(), (*this).inner);
            array_of_with_2_inner(ret, t.live(), {
                Domain::construct_copy::<
                    unsafe fn(*mut TypedDomainConcept<Simd128>, BitGenRef) -> Simd128,
                    unsafe fn(*const TypedDomainConcept<Simd128>, *const CopyableAny) -> Simd128,
                    ReversibleMapImplArbitrarySimdClosure,
                >(t_2.p(), (*this).inner);
                t_2.live()
            });
        }
    }
}

impl ArrayOfClosure<4, ArbitraryImpl<i32>> {
    #[inline]
    pub unsafe fn call(
        ret: *mut AggregateOfImplI32ArbitraryImpl,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        array_of_with_inner_i32(
            ret,
            &mut rt::scoped(ArbitraryImpl::new_copy((*this).inner)).0,
            &mut rt::scoped(ArbitraryImpl::new_copy((*this).inner)).0,
            &mut rt::scoped(ArbitraryImpl::new_copy((*this).inner)).0,
            &mut rt::scoped(ArbitraryImpl::new_copy((*this).inner)).0,
        );
    }
}

impl ArrayOfClosure<16, InRangeImpl<u8>> {
    #[inline]
    pub unsafe fn call(
        ret: *mut AggregateOfImplU8InRangeImplU8,
        this: *const Self,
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
        {
            rt::temp!(t, InRangeImpl<u8>);
            rt::temp!(t_2, InRangeImpl<u8>);
            rt::temp!(t_3, InRangeImpl<u8>);
            rt::temp!(t_4, InRangeImpl<u8>);
            rt::temp!(t_5, InRangeImpl<u8>);
            rt::temp!(t_6, InRangeImpl<u8>);
            rt::temp!(t_7, InRangeImpl<u8>);
            rt::temp!(t_8, InRangeImpl<u8>);
            rt::temp!(t_9, InRangeImpl<u8>);
            rt::temp!(t_10, InRangeImpl<u8>);
            rt::temp!(t_11, InRangeImpl<u8>);
            rt::temp!(t_12, InRangeImpl<u8>);
            rt::temp!(t_13, InRangeImpl<u8>);
            rt::temp!(t_14, InRangeImpl<u8>);
            rt::temp!(t_15, InRangeImpl<u8>);
            rt::temp!(t_16, InRangeImpl<u8>);
            InRangeImpl::construct_copy(t.p(), (*this).inner);
            array_of_with_inner_u8(
                ret,
                t.live(),
                {
                    InRangeImpl::construct_copy(t_2.p(), (*this).inner);
                    t_2.live()
                },
                {
                    InRangeImpl::construct_copy(t_3.p(), (*this).inner);
                    t_3.live()
                },
                {
                    InRangeImpl::construct_copy(t_4.p(), (*this).inner);
                    t_4.live()
                },
                {
                    InRangeImpl::construct_copy(t_5.p(), (*this).inner);
                    t_5.live()
                },
                {
                    InRangeImpl::construct_copy(t_6.p(), (*this).inner);
                    t_6.live()
                },
                {
                    InRangeImpl::construct_copy(t_7.p(), (*this).inner);
                    t_7.live()
                },
                {
                    InRangeImpl::construct_copy(t_8.p(), (*this).inner);
                    t_8.live()
                },
                {
                    InRangeImpl::construct_copy(t_9.p(), (*this).inner);
                    t_9.live()
                },
                {
                    InRangeImpl::construct_copy(t_10.p(), (*this).inner);
                    t_10.live()
                },
                {
                    InRangeImpl::construct_copy(t_11.p(), (*this).inner);
                    t_11.live()
                },
                {
                    InRangeImpl::construct_copy(t_12.p(), (*this).inner);
                    t_12.live()
                },
                {
                    InRangeImpl::construct_copy(t_13.p(), (*this).inner);
                    t_13.live()
                },
                {
                    InRangeImpl::construct_copy(t_14.p(), (*this).inner);
                    t_14.live()
                },
                {
                    InRangeImpl::construct_copy(t_15.p(), (*this).inner);
                    t_15.live()
                },
                {
                    InRangeImpl::construct_copy(t_16.p(), (*this).inner);
                    t_16.live()
                },
            );
        }
    }
}

rt::forward!(ArrayOfClosure<4, Domain<Simd128>> as CallWith3Values_3<AggregateOfImplSimd128DomainSimd128Domain>: call(ret: *mut AggregateOfImplSimd128DomainSimd128Domain, this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = Self::call);
rt::forward!(ArrayOfClosure<3, Domain<Simd128>> as CallWithIsAndIs<AggregateOfImplSimd128DomainSimd128>: call(ret: *mut AggregateOfImplSimd128DomainSimd128, this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) = Self::call);
rt::forward!(ArrayOfClosure<2, Domain<Simd128>> as CallWithIs<AggregateOfImplSimd128, (), (), (), (), (), ()>: call(ret: *mut AggregateOfImplSimd128, this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) = Self::call);
rt::forward!(ArrayOfClosure<4, ArbitraryImpl<i32>> as CallWith3Values_3<AggregateOfImplI32ArbitraryImpl>: call(ret: *mut AggregateOfImplI32ArbitraryImpl, this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = Self::call);
rt::forward!(ArrayOfClosure<16, InRangeImpl<u8>> as CallWith15Values_3<AggregateOfImplU8InRangeImplU8>: call(ret: *mut AggregateOfImplU8InRangeImplU8, this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>, i_5: integral_constant<usize>, i_6: integral_constant<usize>, i_7: integral_constant<usize>, i_8: integral_constant<usize>, i_9: integral_constant<usize>, i_10: integral_constant<usize>, i_11: integral_constant<usize>, i_12: integral_constant<usize>, i_13: integral_constant<usize>, i_14: integral_constant<usize>, i_15: integral_constant<usize>, i_16: integral_constant<usize>) = Self::call);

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
pub unsafe fn constructor_of_i32(
    ret: *mut MapImplI32InRangeImpl,
    inner: *mut InRangeImpl<i32>,
    inner_2: *mut InRangeImpl<i32>,
    inner_3: *mut MapImplI32,
) {
    // TODO(sbenzaquen): Consider using a custom impl instead of Map for better
    // diagnostics.
    {
        rt::temp!(t, InRangeImpl<i32>);
        rt::temp!(t_2, InRangeImpl<i32>);
        rt::temp!(t_3, MapImplI32);
        named_map_i32(
            ret,
            get_type_name_fuzz_binop_op(),
            ConstructorOfClosureFuzzBinopOp { _empty: 0, _of: PhantomData },
            {
                InRangeImpl::construct_move(t.p(), inner);
                t.live()
            },
            {
                InRangeImpl::construct_move(t_2.p(), inner_2);
                t_2.live()
            },
            {
                MapImplI32::construct_move(t_3.p(), inner_3);
                t_3.live()
            },
        );
    }
}

pub unsafe fn constructor_of_generic_kind(
    ret: *mut MapImplSharedFlag,
    inner: *mut VariantOfImplGenericKind,
    inner_2: *mut ElementOfImpl<SharedFlag>,
    inner_3: *mut ElementOfImpl<Nullability>,
) {
    // TODO(sbenzaquen): Consider using a custom impl instead of Map for better
    // diagnostics.
    {
        rt::temp!(t, VariantOfImplGenericKind);
        rt::temp!(t_2, ElementOfImpl<SharedFlag>);
        rt::temp!(t_3, ElementOfImpl<Nullability>);
        named_map_generic_kind(
            ret,
            get_type_name_ref_type(),
            ConstructorOfClosureRefType { _empty: 0, _of: PhantomData },
            {
                VariantOfImplGenericKind::construct_move(t.p(), inner);
                t.live()
            },
            {
                *t_2.p() = ElementOfImpl::new_move(inner_2);
                t_2.live()
            },
            {
                *t_3.p() = ElementOfImpl::new_move(inner_3);
                t_3.live()
            },
        );
    }
}

pub unsafe fn constructor_of_function_type(
    ret: *mut MapImplBoolArbitraryImpl,
    inner: *mut VariantOfImplFunctionType,
    inner_2: *mut ArbitraryImplBool,
    inner_3: *mut OneOfImplU32,
) {
    // TODO(sbenzaquen): Consider using a custom impl instead of Map for better
    // diagnostics.
    {
        rt::temp!(t, VariantOfImplFunctionType);
        rt::temp!(t_3, ArbitraryImplBool);
        rt::temp!(t_2, OneOfImplU32);
        named_map_function_type(
            ret,
            get_type_name_sub_type(),
            ConstructorOfClosure::<SubType, VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32> {
                _empty: 0,
                _of: PhantomData,
            },
            {
                VariantOfImplFunctionType::construct_move(t.p(), inner);
                t.live()
            },
            {
                *t_3.p() = ArbitraryImplBool::new_move(inner_2);
                t_3.live()
            },
            {
                OneOfImplU32::construct_move(t_2.p(), inner_3);
                t_2.live()
            },
        );
    }
}

pub unsafe fn constructor_of_num_type_aggregate_of_impl(ret: *mut MapImplNumType, inner: *mut AggregateOfImpl_2) {
    // TODO(sbenzaquen): Consider using a custom impl instead of Map for better
    // diagnostics.
    {
        rt::temp!(t, AggregateOfImpl_2);
        named_map_num_type_aggregate_of_impl(
            ret,
            get_type_name_val_type(),
            ConstructorOfClosureValType::<AggregateOfImpl_2> { _empty: 0, _of: PhantomData },
            {
                AggregateOfImpl_2::construct_move_num_type(t.p(), inner);
                t.live()
            },
        );
    }
}

pub unsafe fn constructor_of_num_type_variant(ret: *mut MapImplNumTypeVariant, inner: *mut VariantOfImplNumType) {
    // TODO(sbenzaquen): Consider using a custom impl instead of Map for better
    // diagnostics.
    {
        rt::temp!(t, VariantOfImplNumType);
        named_map_num_type_variant(
            ret,
            get_type_name_val_type(),
            ConstructorOfClosureValType::<VariantOfImplNumType> { _empty: 0, _of: PhantomData },
            {
                VariantOfImplNumType::construct_move(t.p(), inner);
                t.live()
            },
        );
    }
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
    pub unsafe fn call(this: *const Self, args: NumType) -> ValType { ValType::new(VariantNumType::new(args)) }
}

impl ConstructorOfClosureFuzzBinopOp {
    #[inline]
    pub unsafe fn call(this: *const Self, args: i32, args_2: i32, args_3: bool) -> FuzzBinopOp {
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
        this: *const Self,
        args: variant_2<__traits<GenericKind, u32>, UnionGenericKind>,
        args_2: SharedFlag,
        args_3: Nullability,
    ) -> RefType {
        RefType::new(args, args_2, args_3)
    }
}

impl ConstructorOfClosure<SubType, VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32> {
    #[inline]
    pub unsafe fn call(
        ret: *mut SubType,
        this: *const Self,
        args: *mut variant_3<8, CopyAssignmentArrayType>,
        args_2: *mut bool,
        args_3: *mut u32,
    ) {
        {
            rt::temp!(t, variant_3<8, CopyAssignmentArrayType>);
            variant_3::construct_move(t.p(), args);
            SubType::construct(ret, t.live(), *args_2, *args_3);
        }
    }
}

impl ConstructorOfClosureValType<VariantOfImplNumType> {
    #[inline]
    pub unsafe fn call(this: *const Self, args: *mut VariantNumType) -> ValType { ValType::new(*args) }
}

pub type ConstructorOfClosureFuzzBinopOp =
    ConstructorOfClosure<FuzzBinopOp, InRangeImpl<i32>, InRangeImpl<i32>, MapImplI32>;

pub type ConstructorOfClosureRefType =
    ConstructorOfClosure<RefType, VariantOfImplGenericKind, ElementOfImpl<SharedFlag>, ElementOfImpl<Nullability>>;

rt::forward!(ConstructorOfClosureValType<AggregateOfImpl_2> as CallWithBits<NumType, ValType>: call(this: *const Self, args: NumType) -> ValType = Self::call);
