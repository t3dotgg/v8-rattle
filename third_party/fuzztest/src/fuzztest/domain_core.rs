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

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::fuzztests::modules_fuzztest::{DefaultExportKind, OpKind, ThenSettleKind, WrapperKind};
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::imports::{construct_move_value, construct_with_file_and_failure_msg, shl_string_view};
use crate::lib::functional;
use crate::lib::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::array::array;
use crate::lib::functional::{NewMove, NewMove_2, __policy_func, __policy_storage, function_3};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::__wrap_iter;
use crate::lib::json::value::Value;
use crate::lib::list::{ListCopyableAny, ListI8TupleAllocator, ListI8VariantTupleAllocator, list};
use crate::lib::map::MapValueString;
use crate::lib::memory::{
    UniquePtrMoveOnlyAny, UniquePtrStringFlatHashMap, allocator, default_delete, eq_unique_ptr, make_unique,
    shared_ptr, unique_ptr,
};
use crate::lib::optional::{OptionalMoveBaseCopyableAny, __optional_destruct_base, __optional_move_base, optional_2};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{tuple, tuple_2, tuple_3};
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::IN_PLACE;
use crate::lib::variant::{
    UnionTriviallyAvailable, VariantElementOfImplCorpusTypeI8, VariantStructType, VariantU32GenericKind, variant_2,
};
use crate::lib::vector::{
    VectorConstructTransaction, VectorFuzzBinopOpAllocator, VectorU32Allocator, VectorValueAllocator, vector,
};
use crate::opaque::SharedFlagTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::simd128::Simd128;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::value_type::{Nullability, ValueType};
use crate::src::zone::zone_containers::Empty;
use crate::test_::unittests::copies::lib::absl::types::span::make_span;
use crate::test_::unittests::copies::lib::utility::IN_PLACE_TYPE_VALUE_DOMAIN;
use crate::test_::unittests::copies::lib::variant::VariantRefType;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImplGenericKind, ElementOfImplWasmOpcode,
};
use crate::test_::unittests::json::json_unittest::ArbitraryJsonPrimitiveClosure;
use crate::test_::unittests::regexp::regexp_fuzzer;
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
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::RawHashMapFlatHashMapPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{ne, raw_hash_set, raw_hash_set_iterator};
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::abseil_cpp::absl::status::statusor::StatusOr;
use crate::third_party::fuzztest::src::fuzztest::internal::any::{AnyBase, CopyableAny, MoveOnlyAny};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::{
    aggregate_of_impl, container_of_impl, domain_type_erasure, element_of_impl, in_range_impl, one_of_impl,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImpl, AggregateOfImplEdgeSpec, AggregateOfImplFieldTypeAggregateOfImpl,
    AggregateOfImplFieldTypeVectorSequenceContainerOfImpl, AggregateOfImplI32ArbitraryImpl,
    AggregateOfImplI32ArbitraryImplBool, AggregateOfImplI32ArbitraryImplI32,
    AggregateOfImplSimd128ArrayAggregateOfImpl, AggregateOfImplSimd128Domain, AggregateOfImplSimd128DomainSimd128,
    AggregateOfImplSimd128DomainSimd128Domain, AggregateOfImplSourceModuleSpec,
    AggregateOfImplStringArbitraryImplStringPair, AggregateOfImplThenSettleKind, AggregateOfImplU8InRangeImpl,
    AggregateOfImplValType, AggregateOfImplValueType, AggregateOfImplWasmOpcodeBool,
    AggregateOfImplWasmOpcodeFuzzBinopOp, AggregateOfImplWasmOpcodeSimd128, AggregateOfImplWasmOpcodeWasmOpcode,
    AggregateOfImplWasmOpcodeWasmOpcodeElementOfImpl, AggregateOfImplWrapperKind, AggregateOfImpl_2, AggregateOfImpl_3,
    AggregateOfImpl_4, RequireCustomCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImpl, ArbitraryImplBool, ArbitraryImplF64, ArbitraryImplString, New,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::bit_flag_combination_of_impl::BitFlagCombinationOfImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImpl, AssociativeContainerOfImplI32, ContainerOfImplBase, SequenceContainerOfImpl,
    SequenceContainerOfImplConstructorOfClosureValType, SequenceContainerOfImplDriverActionSpec,
    SequenceContainerOfImplEdgeSpec, SequenceContainerOfImplI8ArbitraryImpl, SequenceContainerOfImplI8InRangeImpl,
    SequenceContainerOfImplSourceModuleSpec, SequenceContainerOfImplStmtSpec,
    SequenceContainerOfImplSyntheticModuleKind, SequenceContainerOfImplU8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::{Domain, GenericPrinter};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase, DomainBaseBoolArbitraryImpl, DomainBaseF64, DomainBaseValueIndirectDomain, DomainBaseValueOwningDomain,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::{
    Construct, DomainModel, TypedClone, TypedDomainConceptVtable,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplSharedFlag,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::FilterImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImpl, MapImplArbitraryBinopStructureClosure, MapImplI32, MapImplNullability, MapImplStringMap, MapImplU32,
    MapImplU8, MapImplValue, MapImplValueVector, ReversibleMapImplArbitraryFloat32Closure,
    ReversibleMapImplArbitrarySimdClosure, named_map, named_map_function_type, named_map_generic_kind, named_map_i32,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    Construct_2, Construct_3, OneOfImpl, OneOfImplFn, OneOfImplFuzzExtMulPairwiseTree, OneOfImplI32, OneOfImplI8,
    OneOfImplU32, OneOfImplValue,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::traversal_context::InitTraversalContext;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::variant_of_impl::{
    VariantOfImplFunctionType, VariantOfImplGenericKind, VariantOfImplNumType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::meta::ApplyIndex_5;
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    ContainerDictionary, DictionaryEntry, TablesOfRecentCompares,
};
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    get_type_name_fuzz_binop_op, get_type_name_ref_type, get_type_name_sub_type, get_type_name_val_type,
};

// IWYU pragma: private, include "fuzztest/fuzztest.h"
// IWYU pragma: friend fuzztest/.*

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DomainBuilder {
    pub domain_lookup_table: UniquePtrStringFlatHashMap,
}

impl DomainBuilder {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrStringFlatHashMap::destroy_2::<()>(&raw mut (*this).domain_lookup_table);
    }
}

/// Domains that uses a layer of indirection. This allows us to create domains
/// for recursive data structures.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndirectDomain {
    pub base: DomainBaseValueIndirectDomain,
    pub indirect_inner: *mut MoveOnlyAny,
}

impl IndirectDomain {
    #[inline]
    pub unsafe fn new(indirect: *mut MoveOnlyAny) -> Self {
        Self { base: DomainBaseValueIndirectDomain::new(), indirect_inner: indirect }
    }

    #[inline]
    pub unsafe fn init(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) {
        Domain::<Value>::init(ret, Self::get_inner_domain(this), prng);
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
            Domain::<Value>::init_with_traversal_ctx(ret, Self::get_inner_domain(this), prng, {
                InitTraversalContext::<Domain<Value>>::passthrough::<Self>(t.p(), ctx);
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
        Domain::<Value>::mutate(Self::get_inner_domain(this), val, prng, metadata, only_shrink);
    }

    #[inline]
    pub unsafe fn update_memory_dictionary(
        this: *mut Self,
        val: *const CopyableAny,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        Domain::<Value>::update_memory_dictionary(Self::get_inner_domain(this), val, cmp_tables);
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> GenericPrinter {
        Domain::<Value>::get_printer(Self::get_inner_domain(this))
    }

    #[inline]
    pub unsafe fn get_value(ret: *mut Value, this: *const Self, v: *const CopyableAny) {
        Domain::<Value>::get_value_copyable_any(ret, Self::get_inner_domain(this), v);
    }

    #[inline]
    pub unsafe fn from_value(
        ret: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
        this: *const Self,
        v: *const Value,
    ) {
        Domain::<Value>::from_value_2::<
            unsafe fn(*mut Value, *mut TypedDomainConceptVtable<Value>, BitGenRef),
            unsafe fn(*mut Value, *const TypedDomainConceptVtable<Value>, *const CopyableAny),
        >(ret, Self::get_inner_domain(this), v);
    }

    #[inline]
    pub unsafe fn parse_corpus(
        ret: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        Domain::<Value>::parse_corpus(ret, Self::get_inner_domain(this), obj);
    }

    #[inline]
    pub unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const CopyableAny) {
        Domain::<Value>::serialize_corpus_2(ret, Self::get_inner_domain(this), v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) {
        Domain::<Value>::validate_corpus_value(ret, Self::get_inner_domain(this), corpus_value);
    }

    #[inline]
    pub unsafe fn get_inner_domain(this: *const Self) -> *mut Domain<Value> {
        AnyBase::get_as::<Domain<Value>>((*this).indirect_inner as *mut AnyBase)
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            base: DomainBaseValueIndirectDomain::new_move(p1 as *mut DomainBaseValueIndirectDomain),
            indirect_inner: (*p1).indirect_inner,
        }
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        DomainBaseValueIndirectDomain::construct_copy(
            this as *mut DomainBaseValueIndirectDomain,
            p1 as *const DomainBaseValueIndirectDomain,
        );
        (*this).indirect_inner = (*p1).indirect_inner;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DomainBaseValueIndirectDomain::destroy_2(this as *mut DomainBaseValueIndirectDomain);
    }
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
    pub base: DomainBaseValueOwningDomain,
    pub inner: Domain<Value>,
    /// Domains are copy constructible, so we need shared access to this table.
    pub domain_lookup_table: shared_ptr<FlatHashMapMoveOnlyAny, *const FlatHashMapMoveOnlyAny>,
}

impl OwningDomain {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        inner: *const Domain<Value>,
        mut domain_lookup_table: UniquePtrStringFlatHashMap,
    ) {
        let _domain_lookup_table = rt::guard(&raw mut domain_lookup_table);
        *(this as *mut DomainBaseValueOwningDomain) = DomainBaseValueOwningDomain::new();
        Domain::<Value>::construct_copy_2(&raw mut (*this).inner, inner);
        (*this).domain_lookup_table =
            shared_ptr::<FlatHashMapMoveOnlyAny, *const FlatHashMapMoveOnlyAny>::from_unique_ptr_2(
                &raw mut domain_lookup_table,
            );
    }

    #[inline]
    pub unsafe fn init(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) {
        Domain::<Value>::init(ret, &raw mut (*this).inner, prng);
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
            InitTraversalContext::<Domain<Value>>::passthrough::<Self>(t.p(), ctx);
            Domain::<Value>::init_with_traversal_ctx(ret, &raw mut (*this).inner, prng, t.live());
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
        Domain::<Value>::mutate(&raw mut (*this).inner, val, prng, metadata, only_shrink);
    }

    #[inline]
    pub unsafe fn update_memory_dictionary(
        this: *mut Self,
        val: *const CopyableAny,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        Domain::<Value>::update_memory_dictionary(&raw mut (*this).inner, val, cmp_tables);
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> GenericPrinter {
        Domain::<Value>::get_printer(&raw const (*this).inner)
    }

    #[inline]
    pub unsafe fn get_value(ret: *mut Value, this: *const Self, v: *const CopyableAny) {
        Domain::<Value>::get_value_copyable_any(ret, &raw const (*this).inner, v);
    }

    #[inline]
    pub unsafe fn from_value(
        ret: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
        this: *const Self,
        v: *const Value,
    ) {
        Domain::<Value>::from_value_2::<
            unsafe fn(*mut Value, *mut TypedDomainConceptVtable<Value>, BitGenRef),
            unsafe fn(*mut Value, *const TypedDomainConceptVtable<Value>, *const CopyableAny),
        >(ret, &raw const (*this).inner, v);
    }

    #[inline]
    pub unsafe fn parse_corpus(
        ret: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        Domain::<Value>::parse_corpus(ret, &raw const (*this).inner, obj);
    }

    #[inline]
    pub unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const CopyableAny) {
        Domain::<Value>::serialize_corpus_2(ret, &raw const (*this).inner, v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) {
        Domain::<Value>::validate_corpus_value(ret, &raw const (*this).inner, corpus_value);
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        DomainBaseValueOwningDomain::construct_copy(
            this as *mut DomainBaseValueOwningDomain,
            p1 as *const DomainBaseValueOwningDomain,
        );
        Domain::<Value>::construct_copy_2(&raw mut (*this).inner, &raw const (*p1).inner);
        (*this).domain_lookup_table =
            shared_ptr::<FlatHashMapMoveOnlyAny, *const FlatHashMapMoveOnlyAny>::new_copy((*p1).domain_lookup_table);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBaseValueOwningDomain) =
            DomainBaseValueOwningDomain::new_move(p1 as *mut DomainBaseValueOwningDomain);
        Domain::<Value>::construct_copy_2(&raw mut (*this).inner, &raw const (*p1).inner);
        (*this).domain_lookup_table =
            shared_ptr::<FlatHashMapMoveOnlyAny, *const FlatHashMapMoveOnlyAny>::new_move_move(
                &raw mut (*p1).domain_lookup_table,
            );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        shared_ptr::<FlatHashMapMoveOnlyAny, *const FlatHashMapMoveOnlyAny>::destroy(
            &raw mut (*this).domain_lookup_table,
        );
        Domain::<Value>::destroy(&raw mut (*this).inner);
        DomainBaseValueOwningDomain::destroy_2(this as *mut DomainBaseValueOwningDomain);
    }
}

impl rt::Destroy for OwningDomain {
    #[inline(always)]
    unsafe fn destroy(this: *mut OwningDomain) { OwningDomain::destroy(this) }
}

impl DomainBuilder {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { domain_lookup_table: make_unique::<FlatHashMapMoveOnlyAny>(FlatHashMapMoveOnlyAny::new()) }
    }

    /// Return a domain referred by `name`. Such a domain doesn't know what type of
    /// values it can handle until we call Set on the name.
    #[inline]
    pub unsafe fn get(ret: *mut Domain<Value>, this: *mut Self, name: basic_string_view<i8, CharTraitsI8>) {
        {
            rt::temp!(t, LogMessageFatal);
            if !!eq_unique_ptr::<FlatHashMapMoveOnlyAny, default_delete<FlatHashMapMoveOnlyAny>>(
                (*this).domain_lookup_table,
                std::ptr::null_mut::<rt::c_void>(),
            ) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/domain_core.h".as_ptr(),
                    89,
                    c"domain_lookup_table_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<28>(
                    LogMessage::internal_stream(t.live() as *mut LogMessage),
                    rt::literal(b"Finalize() has been called!\0"),
                ));
            }
        }
        *ret = {
            Domain::<Value>::new_2::<IndirectDomain, CopyableAny>(
                &mut rt::scoped(IndirectDomain::new(Self::get_indirect(this, name))).0.base,
            )
        };
    }

    #[inline]
    pub unsafe fn set(this: *mut Self, name: basic_string_view<i8, CharTraitsI8>, domain: *const Domain<Value>) {
        {
            rt::temp!(t, LogMessageFatal);
            if !!eq_unique_ptr::<FlatHashMapMoveOnlyAny, default_delete<FlatHashMapMoveOnlyAny>>(
                (*this).domain_lookup_table,
                std::ptr::null_mut::<rt::c_void>(),
            ) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/domain_core.h".as_ptr(),
                    96,
                    c"domain_lookup_table_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<28>(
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
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<34>(
                    LogMessage::internal_stream(t.live() as *mut LogMessage),
                    rt::literal(b"Cannot set the same domain twice!\0"),
                ));
            }
        }
        MoveOnlyAny::assign_move(
            indirect,
            &mut rt::scoped(MoveOnlyAny::with_in_place_type_t_2::<Domain<Value>, *const Domain<Value>>(
                IN_PLACE_TYPE_VALUE_DOMAIN,
                domain,
            ))
            .0,
        );
    }

    /// Return the top level domain that is used for generating and mutating
    /// values. This is also the only domain that a user should actually use. We
    /// should set every named domain in the builder before we call Finalize. And
    /// after calling it, the domain builder is invalidated and cannot be used
    /// anymore.
    #[inline]
    pub unsafe fn finalize(ret: *mut Domain<Value>, this: *mut Self, name: basic_string_view<i8, CharTraitsI8>) {
        {
            rt::temp!(t, LogMessageFatal);
            if !!eq_unique_ptr::<FlatHashMapMoveOnlyAny, default_delete<FlatHashMapMoveOnlyAny>>(
                (*this).domain_lookup_table,
                std::ptr::null_mut::<rt::c_void>(),
            ) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/domain_core.h".as_ptr(),
                    111,
                    c"domain_lookup_table_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<28>(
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
                    LogMessage::shl_i8::<50>(
                        LogMessage::internal_stream(t.live() as *mut LogMessage),
                        rt::literal(b"Finalize() has been called with an unknown name: \0"),
                    ),
                    name,
                ));
            }
        }
        let range = (*this).domain_lookup_table.deref();
        let mut begin = raw_hash_set::<FlatHashMapPolicyMoveOnlyAny>::begin::<MapSlotTypeMoveOnlyAny>(
            range as *mut raw_hash_set<FlatHashMapPolicyMoveOnlyAny>,
        );
        let end = raw_hash_set::<FlatHashMapPolicyMoveOnlyAny>::end::<MapSlotTypeMoveOnlyAny>(
            range as *mut raw_hash_set<FlatHashMapPolicyMoveOnlyAny>,
        );
        while ne::<FlatHashMapPolicyMoveOnlyAny, MapSlotTypeMoveOnlyAny>(&raw const begin, &raw const end) {
            let iter = raw_hash_set_iterator::<FlatHashMapPolicyMoveOnlyAny, MapSlotTypeMoveOnlyAny>::deref_2(
                &raw const begin,
            );
            {
                rt::temp!(t, LogMessageFatal);
                if !(!eq_unique_ptr::<MoveOnlyAny, default_delete<MoveOnlyAny>>(
                    (*iter).second,
                    std::ptr::null_mut::<rt::c_void>(),
                ) && AnyBase::has_value((*iter).second.arrow() as *const AnyBase))
                {
                    construct_with_file_and_failure_msg(
                        t.p(),
                        c"../../third_party/fuzztest/src/fuzztest/domain_core.h".as_ptr(),
                        116,
                        c"iter.second != nullptr && iter.second->has_value()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).and(LogMessage::shl_i8::<28>(
                        LogMessage::internal_stream(t.live() as *mut LogMessage),
                        rt::literal(b"Some domain is not set yet!\0"),
                    ));
                }
            }
            raw_hash_set_iterator::<FlatHashMapPolicyMoveOnlyAny, MapSlotTypeMoveOnlyAny>::inc(&raw mut begin);
        }
        rt::object!(
            domain = Domain::<Value>::construct_copy_2(AnyBase::get_as::<Domain<Value>>(
                Self::get_indirect(this, name) as *mut AnyBase
            ))
        );
        *ret = {
            rt::temp!(t, OwningDomain);
            OwningDomain::construct(
                t.p(),
                domain,
                UniquePtrStringFlatHashMap::new_move(&raw mut (*this).domain_lookup_table),
            );
            Domain::<Value>::new::<DomainBaseValueOwningDomain, OwningDomain>(
                t.live() as *mut DomainBaseValueOwningDomain
            )
        };
    }

    /// Return the raw pointer of the indirections.
    #[inline]
    pub unsafe fn get_indirect(this: *mut Self, name: basic_string_view<i8, CharTraitsI8>) -> *mut MoveOnlyAny {
        // Cast `name` to absl::string_view for platforms where this type is not
        // the same as std::string_view.
        let indirection =
            RawHashMapFlatHashMapPolicy::<FlatHashMapPolicyMoveOnlyAny>::index::<basic_string_view<i8, CharTraitsI8>>(
                (*this).domain_lookup_table.deref() as *mut RawHashMapFlatHashMapPolicy<FlatHashMapPolicyMoveOnlyAny>,
                &mut basic_string_view::<i8, CharTraitsI8>::with_s(name.data(), name.size()),
            );
        if !(*indirection).to_bool() {
            UniquePtrMoveOnlyAny::assign_move_unique_ptr_move(
                indirection,
                &mut rt::scoped(make_unique::<MoveOnlyAny>(MoveOnlyAny::new())).0,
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
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<66>(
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

pub trait Init<T, U, V>: Sized {
    unsafe fn init(ret: *mut T, this: *mut Self, prng: BitGenRef);
}

impl Init<CopyableAny, (), ()> for IndirectDomain {
    #[inline(always)]
    unsafe fn init(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) { IndirectDomain::init(ret, this, prng) }
}

pub trait Mutate<T, U, V, W, X>: Sized {
    unsafe fn mutate(this: *mut Self, val: *mut T, prng: BitGenRef, p3: *const MutationMetadata, only_shrink: bool);
}

impl Mutate<CopyableAny, (), (), (), ()> for IndirectDomain {
    #[inline(always)]
    unsafe fn mutate(
        this: *mut Self,
        val: *mut CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        IndirectDomain::mutate(this, val, prng, metadata, only_shrink)
    }
}

pub trait GetPrinter<T>: Sized {
    unsafe fn get_printer(this: *const Self) -> T;
}

impl GetPrinter<GenericPrinter> for IndirectDomain {
    #[inline(always)]
    unsafe fn get_printer(this: *const Self) -> GenericPrinter { IndirectDomain::get_printer(this) }
}

pub trait GetValue<T, U, V>: Sized {
    unsafe fn get_value(ret: *mut T, this: *const Self, value: *const U);
}

impl GetValue<Value, CopyableAny, ()> for IndirectDomain {
    #[inline(always)]
    unsafe fn get_value(ret: *mut Value, this: *const Self, v: *const CopyableAny) {
        IndirectDomain::get_value(ret, this, v)
    }
}

impl Init<CopyableAny, (), ()> for OwningDomain {
    #[inline(always)]
    unsafe fn init(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) { OwningDomain::init(ret, this, prng) }
}

impl Mutate<CopyableAny, (), (), (), ()> for OwningDomain {
    #[inline(always)]
    unsafe fn mutate(
        this: *mut Self,
        val: *mut CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        OwningDomain::mutate(this, val, prng, metadata, only_shrink)
    }
}

impl GetPrinter<GenericPrinter> for OwningDomain {
    #[inline(always)]
    unsafe fn get_printer(this: *const Self) -> GenericPrinter { OwningDomain::get_printer(this) }
}

impl GetValue<Value, CopyableAny, ()> for OwningDomain {
    #[inline(always)]
    unsafe fn get_value(ret: *mut Value, this: *const Self, v: *const CopyableAny) {
        OwningDomain::get_value(ret, this, v)
    }
}

pub trait Arbitrary<T>: Sized {
    unsafe fn arbitrary(ret: Self);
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
///
pub unsafe fn arbitrary_bool(ret: *mut ArbitraryImplBool) {
    *ret = ArbitraryImplBool { base: DomainBaseBoolArbitraryImpl::new() };
}

pub unsafe fn arbitrary_f64(ret: *mut ArbitraryImplF64) { *ret = ArbitraryImplF64 { base: DomainBaseF64::new() }; }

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

impl Arbitrary<bool> for *mut ArbitraryImplBool {
    #[inline(always)]
    unsafe fn arbitrary(ret: Self) { arbitrary_bool(ret) }
}

impl Arbitrary<f64> for *mut ArbitraryImplF64 {
    #[inline(always)]
    unsafe fn arbitrary(ret: Self) { arbitrary_f64(ret) }
}

/// element_of(values) represents the input domain composed of the explicitly
/// listed `values`.
///
/// Example usage:
///
///   element_of({0xDEADBEEF, 0xBADDCAFE, 0xFEEDFACE})
///
pub unsafe fn element_of_2<T: Copy>(ret: *mut ElementOfImpl<T>, values: initializer_list<T>)
where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    DomainModel<ElementOfImpl<T>, T>: rt::Destroy + Construct<ElementOfImpl<T>>,
    vector<T, allocator<T>>: rt::Destroy,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
{
    {
        rt::temp!(t, vector<T, allocator<T>>);
        vector::<T, allocator<T>>::construct_from_initializer_list(t.p(), values);
        <ElementOfImpl<T>>::construct(ret, t.live());
    }
}

pub unsafe fn element_of<T: Copy>(ret: *mut ElementOfImpl<T>, values: initializer_list<T>)
where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    DomainModel<ElementOfImpl<T>, T>: rt::Destroy + Construct<ElementOfImpl<T>>,
    vector<T, allocator<T>>: rt::Destroy,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
{
    {
        rt::temp!(t, vector<T, allocator<T>>);
        vector::<T, allocator<T>>::construct_from_initializer_list_initializer_list_2(t.p(), values);
        <ElementOfImpl<T>>::construct(ret, t.live());
    }
}

pub unsafe fn element_of_array<T: Copy, const N: usize>(ret: *mut T, mut values: array<u32, N>)
where
    T: element_of_impl::Construct,
{
    {
        rt::temp!(t, VectorU32Allocator);
        VectorU32Allocator::construct_with_first_first::<__wrap_iter<*mut u32>, *mut u32>(
            t.p(),
            array::<u32, N>::begin(&raw mut values),
            array::<u32, N>::end(&raw mut values),
        );
        <T as element_of_impl::Construct>::construct(ret, t.live());
    }
}

pub unsafe fn just_value(ret: *mut ElementOfImpl<Value>, val: *mut Value) {
    {
        rt::temp!(t, [Value; 1]);
        rt::temp!(t_2, VectorValueAllocator);
        VectorValueAllocator::construct_from_initializer_list_value(
            t_2.p(),
            initializer_list::<Value> {
                __begin: {
                    construct_move_value(t.p() as *mut Value, val);
                    t.live()
                } as *const Value,
                __size: 1,
            },
        );
        <ElementOfImpl<Value>>::construct(ret, t_2.live());
    }
}

pub unsafe fn just<T: Copy, U: Copy>(ret: *mut ElementOfImpl<T, U>, val: T)
where
    DomainModel<ElementOfImpl<T, U>, T>: rt::Destroy + Construct<ElementOfImpl<T, U>>,
    U: rt::Destroy + crate::lib::vector::Construct<T> + modules_fuzztest::New<*mut U, false, (), (), (), false> + Empty,
    __policy_func<unsafe fn(*mut U, *const __policy_storage)>: functional::New,
{
    {
        let mut t = rt::room::<[T; 1]>();
        rt::temp!(t_2, U);
        <U as crate::lib::vector::Construct<T>>::construct(
            t_2.p(),
            initializer_list::<T> {
                __begin: {
                    t = [val];
                    &raw const t
                } as *const T,
                __size: 1,
            },
        );
        ElementOfImpl::<T, U>::construct(ret, t_2.live());
    }
}

pub unsafe fn just_2<T: Copy>(ret: *mut ElementOfImpl<T>, val: T)
where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    DomainModel<ElementOfImpl<T>, T>: rt::Destroy + Construct<ElementOfImpl<T>>,
    vector<T, allocator<T>>: rt::Destroy,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
{
    {
        let mut t = rt::room::<[T; 1]>();
        rt::temp!(t_2, vector<T, allocator<T>>);
        vector::<T, allocator<T>>::construct_from_initializer_list_initializer_list_2(
            t_2.p(),
            initializer_list::<T> {
                __begin: {
                    t = [val];
                    &raw const t
                } as *const T,
                __size: 1,
            },
        );
        <ElementOfImpl<T>>::construct(ret, t_2.live());
    }
}

pub unsafe fn just_vector<T: Copy>(ret: *mut ElementOfImpl<vector<T, allocator<T>>>, val: *mut vector<T, allocator<T>>)
where
    VectorConstructTransaction<
        vector<T, allocator<T>>,
        allocator<vector<T, allocator<T>>>,
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
    >: rt::Destroy,
    DomainModel<ElementOfImpl<vector<T, allocator<T>>>, vector<T, allocator<T>>>:
        rt::Destroy + Construct<ElementOfImpl<vector<T, allocator<T>>>>,
    vector<T, allocator<T>>:
        rt::Destroy + ConstructCopy<*const vector<T, allocator<T>>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
    __policy_func<
        unsafe fn(*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>, *const __policy_storage),
    >: functional::New,
{
    {
        rt::temp!(t, [vector<T, allocator<T>>; 1]);
        rt::temp!(t_2, vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>);
        vector::<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>::construct_from_initializer_list_vector_initializer_list(t_2.p(), initializer_list::<vector<T, allocator<T>>> { __begin: {
            *t.p() = [vector::<T, allocator<T>>::new_move(val)];
            t.live()
        } as *const [vector<T, allocator<T>>; 1] as *const vector<T, allocator<T>>, __size: 1 });
        <ElementOfImpl<vector<T, allocator<T>>>>::construct(ret, t_2.live());
    }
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
        Domain::<Value>::construct_copy_2(t.p(), domains);
        OneOfImplValue::construct(
            ret,
            t.live(),
            {
                Domain::<Value>::construct_copy_2(t_2.p(), domains_2);
                t_2.live()
            },
            {
                Domain::<Value>::construct_copy_2(t_3.p(), domains_3);
                t_3.live()
            },
            {
                Domain::<Value>::construct_copy_2(t_4.p(), domains_4);
                t_4.live()
            },
        );
    }
}

pub unsafe fn one_of_fn(
    ret: *mut OneOfImplFn,
    domains: *mut Domain<Value>,
    domains_2: *mut MapImplValueVector,
    domains_3: *mut MapImplStringMap,
) {
    {
        rt::temp!(t, Domain<Value>);
        rt::temp!(t_2, MapImplValueVector);
        rt::temp!(t_3, MapImplStringMap);
        Domain::<Value>::construct_copy_2(t.p(), domains);
        OneOfImplFn::construct(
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

pub unsafe fn one_of<T: Copy, Inner0: Copy, Inner1: Copy>(ret: *mut T, domains: *mut Inner0, domains_2: *mut Inner1)
where
    Inner0: rt::Destroy + ConstructCopy<*mut Inner0, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    Inner1: rt::Destroy + ConstructCopy<*mut Inner1, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    T: Construct_2<Inner0, Inner1>,
{
    {
        rt::temp!(t, Inner0);
        rt::temp!(t_2, Inner1);
        <Inner0 as ConstructCopy<*mut Inner0, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            t.p(),
            domains,
        );
        <T as Construct_2<Inner0, Inner1>>::construct(ret, t.live(), {
            <Inner1 as ConstructCopy<*mut Inner1, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
                t_2.p(),
                domains_2,
            );
            t_2.live()
        });
    }
}

pub unsafe fn one_of_2<Inner0: Copy, Inner1: Copy, T: Copy>(
    ret: *mut OneOfImpl<Inner0, Inner1, i32, variant_2<T, i32, UnionTriviallyAvailable<0, T, i32, 1, 2>>>,
    domains: *mut Inner0,
    domains_2: *mut Inner1,
) where
    Inner0: rt::Destroy + modules_fuzztest::New<*mut Inner0, false, (), (), (), false>,
    Inner1: rt::Destroy + modules_fuzztest::New<*mut Inner1, false, (), (), (), false>,
    OneOfImpl<Inner0, Inner1, i32, variant_2<T, i32, UnionTriviallyAvailable<0, T, i32, 1, 2>>>:
        Construct_3<Inner0, Inner1>,
{
    <OneOfImpl<Inner0, Inner1, i32, variant_2<T, i32, UnionTriviallyAvailable<0, T, i32, 1, 2>>> as Construct_3<
        Inner0,
        Inner1,
    >>::construct(
        ret,
        &mut rt::scoped(<Inner0 as modules_fuzztest::New<*mut Inner0, false, (), (), (), false>>::new(domains)).0,
        &mut rt::scoped(<Inner1 as modules_fuzztest::New<*mut Inner1, false, (), (), (), false>>::new(domains_2)).0,
    );
}

pub unsafe fn one_of_vector_sequence_container_of_impl<T: Copy, U: Copy>(
    ret: *mut T,
    domains: *mut ElementOfImpl<vector<U, allocator<U>>>,
    domains_2: *mut SequenceContainerOfImpl<
        vector<U, allocator<U>>,
        MapImpl<ArbitraryBytesClosure<U>, OneOfImplI8, U, VariantElementOfImplCorpusTypeI8, vector<U, allocator<U>>>,
        ListI8VariantTupleAllocator,
    >,
    domains_3: *mut SequenceContainerOfImpl<
        vector<U, allocator<U>>,
        MapImpl<ArbitraryBytesClosure<U>, InRangeImpl<i8>, U, i8, vector<U, allocator<U>>>,
        ListI8TupleAllocator,
    >,
    domains_4: *mut SequenceContainerOfImpl<
        vector<U, allocator<U>>,
        ArbitraryImpl<U>,
        vector<U, allocator<U>>,
        ContainerDictionary<vector<U, allocator<U>>>,
        optional_2<
            DictionaryEntry<vector<U, allocator<U>>>,
            __optional_move_base<
                DictionaryEntry<vector<U, allocator<U>>>,
                __optional_destruct_base<DictionaryEntry<vector<U, allocator<U>>>>,
            >,
        >,
    >,
) where
    ElementOfImpl<vector<U, allocator<U>>>: rt::Destroy,
    SequenceContainerOfImpl<
        vector<U, allocator<U>>,
        MapImpl<ArbitraryBytesClosure<U>, OneOfImplI8, U, VariantElementOfImplCorpusTypeI8, vector<U, allocator<U>>>,
        ListI8VariantTupleAllocator,
    >: rt::Destroy,
    SequenceContainerOfImpl<
        vector<U, allocator<U>>,
        MapImpl<ArbitraryBytesClosure<U>, InRangeImpl<i8>, U, i8, vector<U, allocator<U>>>,
        ListI8TupleAllocator,
    >: rt::Destroy,
    SequenceContainerOfImpl<
        vector<U, allocator<U>>,
        ArbitraryImpl<U>,
        vector<U, allocator<U>>,
        ContainerDictionary<vector<U, allocator<U>>>,
        optional_2<
            DictionaryEntry<vector<U, allocator<U>>>,
            __optional_move_base<
                DictionaryEntry<vector<U, allocator<U>>>,
                __optional_destruct_base<DictionaryEntry<vector<U, allocator<U>>>>,
            >,
        >,
    >: rt::Destroy,
    __policy_func<
        unsafe fn(*mut vector<vector<U, allocator<U>>, allocator<vector<U, allocator<U>>>>, *const __policy_storage),
    >: NewMove,
    T: one_of_impl::Construct<U>,
    __policy_func<unsafe fn(*mut vector<U, allocator<U>>, *const __policy_storage)>: NewMove,
{
    {
        rt::temp!(t, ElementOfImpl<vector<U, allocator<U>>>);
        rt::temp!(
            t_4,
            SequenceContainerOfImpl<
                vector<U, allocator<U>>,
                MapImpl<
                    ArbitraryBytesClosure<U>,
                    OneOfImplI8,
                    U,
                    VariantElementOfImplCorpusTypeI8,
                    vector<U, allocator<U>>,
                >,
                ListI8VariantTupleAllocator,
            >
        );
        rt::temp!(
            t_2,
            SequenceContainerOfImpl<
                vector<U, allocator<U>>,
                MapImpl<ArbitraryBytesClosure<U>, InRangeImpl<i8>, U, i8, vector<U, allocator<U>>>,
                ListI8TupleAllocator,
            >
        );
        rt::temp!(
            t_3,
            SequenceContainerOfImpl<
                vector<U, allocator<U>>,
                ArbitraryImpl<U>,
                vector<U, allocator<U>>,
                ContainerDictionary<vector<U, allocator<U>>>,
                optional_2<
                    DictionaryEntry<vector<U, allocator<U>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<U, allocator<U>>>,
                        __optional_destruct_base<DictionaryEntry<vector<U, allocator<U>>>>,
                    >,
                >,
            >
        );
        *t.p() = <ElementOfImpl<vector<U, allocator<U>>>>::new_move(domains);
        <T as one_of_impl::Construct<U>>::construct(
            ret,
            t.live(),
            {
                <SequenceContainerOfImpl<
                    vector<U, allocator<U>>,
                    MapImpl<
                        ArbitraryBytesClosure<U>,
                        OneOfImplI8,
                        U,
                        VariantElementOfImplCorpusTypeI8,
                        vector<U, allocator<U>>,
                    >,
                    ListI8VariantTupleAllocator,
                >>::construct_move(t_4.p(), domains_2);
                t_4.live()
            },
            {
                <SequenceContainerOfImpl<
                    vector<U, allocator<U>>,
                    MapImpl<ArbitraryBytesClosure<U>, InRangeImpl<i8>, U, i8, vector<U, allocator<U>>>,
                    ListI8TupleAllocator,
                >>::construct_move(t_2.p(), domains_3);
                t_2.live()
            },
            {
                SequenceContainerOfImpl::<
                    vector<U, allocator<U>>,
                    ArbitraryImpl<U>,
                    vector<U, allocator<U>>,
                    ContainerDictionary<vector<U, allocator<U>>>,
                    optional_2<
                        DictionaryEntry<vector<U, allocator<U>>>,
                        __optional_move_base<
                            DictionaryEntry<vector<U, allocator<U>>>,
                            __optional_destruct_base<DictionaryEntry<vector<U, allocator<U>>>>,
                        >,
                    >,
                >::construct_move(t_3.p(), domains_4);
                t_3.live()
            },
        );
    }
}

pub unsafe fn one_of_u32(ret: *mut OneOfImplU32, domains: *mut ElementOfImpl<u32>, domains_2: *mut InRangeImpl<u32>) {
    {
        rt::temp!(t, ElementOfImpl<u32>);
        rt::temp!(t_2, InRangeImpl<u32>);
        *t.p() = <ElementOfImpl<u32>>::new_move(domains);
        OneOfImplU32::construct(ret, t.live(), {
            InRangeImpl::<u32>::construct_move(t_2.p(), domains_2);
            t_2.live()
        });
    }
}

pub unsafe fn one_of_fuzz_ext_mul_pairwise_tree(
    ret: *mut OneOfImplFuzzExtMulPairwiseTree,
    domains: *mut ElementOfImpl<FuzzExtMulPairwiseTree>,
    domains_2: *mut ElementOfImpl<FuzzExtMulPairwiseTree>,
    domains_3: *mut MapImplU8,
) {
    {
        rt::temp!(t, ElementOfImpl<FuzzExtMulPairwiseTree>);
        rt::temp!(t_2, ElementOfImpl<FuzzExtMulPairwiseTree>);
        rt::temp!(t_3, MapImplU8);
        *t.p() = <ElementOfImpl<FuzzExtMulPairwiseTree>>::new_move(domains);
        OneOfImplFuzzExtMulPairwiseTree::construct(
            ret,
            t.live(),
            {
                *t_2.p() = <ElementOfImpl<FuzzExtMulPairwiseTree>>::new_move(domains_2);
                t_2.live()
            },
            {
                MapImplU8::construct_move(t_3.p(), domains_3);
                t_3.live()
            },
        );
    }
}

pub unsafe fn one_of_i8(ret: *mut OneOfImplI8, domains: *mut InRangeImpl<i8>, domains_2: *mut ElementOfImpl<i8>) {
    {
        rt::temp!(t, InRangeImpl<i8>);
        rt::temp!(t_2, ElementOfImpl<i8>);
        InRangeImpl::<i8>::construct_move(t.p(), domains);
        OneOfImplI8::construct(ret, t.live(), {
            *t_2.p() = <ElementOfImpl<i8>>::new_move(domains_2);
            t_2.live()
        });
    }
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
///
pub unsafe fn filter<T: Copy, Pred: Copy, Inner: Copy, U: Copy>(
    ret: *mut FilterImpl<T>,
    predicate: Pred,
    inner: *mut Inner,
) where
    DomainModel<FilterImpl<T>, T>: rt::Destroy + Construct<FilterImpl<T>>,
    unique_ptr<DomainModel<Inner, T>, default_delete<DomainModel<Inner, T>>>: rt::Destroy,
    function_3<*const T>: rt::Destroy,
    Domain<T>: rt::Destroy + ConstructCopy<*const Domain<T>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    __policy_func<unsafe fn(*const __policy_storage, *const T) -> bool>: functional::Construct_3<Pred> + NewMove_2,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
    DomainModel<Inner, T>: domain_type_erasure::Construct_2<Inner>,
{
    {
        rt::temp!(t, function_3<*const T>);
        rt::temp!(t_2, Domain<T>);
        <function_3<*const T>>::construct_2::<Pred>(t.p(), predicate);
        FilterImpl::<T>::construct(ret, t.live(), {
            *t_2.p() = Domain::<T>::new::<DomainBase<Inner, T, U>, Inner>(inner as *mut DomainBase<Inner, T, U>);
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
///
pub unsafe fn in_range<T: Copy>(ret: *mut InRangeImpl<T>, min: T, max: T)
where
    InRangeImpl<T>: in_range_impl::Construct<T>,
{
    <InRangeImpl<T> as in_range_impl::Construct<T>>::construct(ret, min, max);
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
///
pub unsafe fn container_of<T: Copy, Inner: Copy>(ret: *mut T, inner: *mut Inner)
where
    Inner: rt::Destroy + ConstructCopy<*mut Inner, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    T: container_of_impl::Construct_3<Inner>,
{
    {
        rt::temp!(t, Inner);
        <Inner as ConstructCopy<*mut Inner, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            t.p(),
            inner,
        );
        <T as container_of_impl::Construct_3<Inner>>::construct(ret, t.live());
    }
}

pub unsafe fn container_of_vector_domain<T: Copy>(
    ret: *mut SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, ListCopyableAny>,
    inner: *mut Domain<T>,
) where
    DomainModel<SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, ListCopyableAny>, vector<T, allocator<T>>>:
        rt::Destroy + Construct<SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, ListCopyableAny>>,
    Domain<T>: rt::Destroy + ConstructCopy<*const Domain<T>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    __policy_func<
        unsafe fn(*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>, *const __policy_storage),
    >: functional::New,
{
    {
        rt::temp!(t, Domain<T>);
        <Domain<T> as ConstructCopy<*const Domain<T>, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            t.p(),
            inner,
        );
        <SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, ListCopyableAny>>::construct_with_domain(
            ret,
            t.live(),
        );
    }
}

pub unsafe fn container_of_vector<T: Copy, Inner: Copy, U: Copy, V: Copy, W: Copy>(
    ret: *mut SequenceContainerOfImpl<vector<T, allocator<T>>, Inner, U, V, W>,
    inner: *mut Inner,
) where
    Inner: rt::Destroy + modules_fuzztest::New<*mut Inner, false, (), (), (), false>,
    ContainerOfImplBase<
        SequenceContainerOfImpl<vector<T, allocator<T>>, Inner, U, V, W>,
        vector<T, allocator<T>>,
        Inner,
        U,
        V,
        W,
    >: container_of_impl::Construct_2<Inner>,
{
    SequenceContainerOfImpl::<vector<T, allocator<T>>, Inner, U, V, W>::construct_with__2(
        ret,
        &mut rt::scoped(<Inner as modules_fuzztest::New<*mut Inner, false, (), (), (), false>>::new(inner)).0,
    );
}

#[inline]
pub unsafe fn ascii_char(ret: *mut InRangeImpl<i8>) { in_range::<i8>(ret, 0, 127); }

#[inline]
pub unsafe fn printable_ascii_char(ret: *mut InRangeImpl<i8>) { in_range::<i8>(ret, 32, 126); }

/// string_of(inner) combinator creates a `std::string` domain with characters of
/// the `inner` domain.
///
/// Example usage:
///
///   string_of(ascii_char())
///
#[inline]
pub unsafe fn string_of(ret: *mut SequenceContainerOfImplI8InRangeImpl, inner: *mut InRangeImpl<i8>) {
    {
        rt::temp!(t, InRangeImpl<i8>);
        InRangeImpl::<i8>::construct_move(t.p(), inner);
        container_of::<SequenceContainerOfImplI8InRangeImpl, InRangeImpl<i8>>(ret, t.live());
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
///
pub unsafe fn struct_of_2<T: Copy, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy>(
    ret: *mut AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>,
    inner: *mut Inner0,
    inner_2: *mut Inner1,
) where
    DomainModel<AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>, T>:
        rt::Destroy + Construct<AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>>,
    Inner0: rt::Destroy + modules_fuzztest::New<*mut Inner0, false, (), (), (), false>,
    Inner1: rt::Destroy + modules_fuzztest::New<*mut Inner1, false, (), (), (), false>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
{
    AggregateOfImpl::<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>::construct_in_place_t(
        ret,
        IN_PLACE,
        &mut rt::scoped(<Inner0 as modules_fuzztest::New<*mut Inner0, false, (), (), (), false>>::new(inner)).0,
        &mut rt::scoped(<Inner1 as modules_fuzztest::New<*mut Inner1, false, (), (), (), false>>::new(inner_2)).0,
    );
}

pub unsafe fn struct_of_module_graph_spec(
    ret: *mut AggregateOfImplSourceModuleSpec,
    inner: *mut SequenceContainerOfImplSourceModuleSpec,
    inner_2: *mut SequenceContainerOfImplSyntheticModuleKind,
    inner_3: *mut SequenceContainerOfImplDriverActionSpec,
) {
    {
        rt::temp!(t, SequenceContainerOfImplSourceModuleSpec);
        rt::temp!(t_2, SequenceContainerOfImplSyntheticModuleKind);
        rt::temp!(t_3, SequenceContainerOfImplDriverActionSpec);
        SequenceContainerOfImplSourceModuleSpec::construct_move(t.p(), inner);
        AggregateOfImplSourceModuleSpec::construct(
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
    ret: *mut AggregateOfImplEdgeSpec,
    inner: *mut SequenceContainerOfImplEdgeSpec,
    inner_2: *mut ElementOfImpl<DefaultExportKind>,
    inner_3: *mut InRangeImpl<u8>,
    inner_4: *mut AggregateOfImplThenSettleKind,
    inner_5: *mut SequenceContainerOfImplStmtSpec,
) {
    {
        rt::temp!(t, SequenceContainerOfImplEdgeSpec);
        rt::temp!(t_5, ElementOfImpl<DefaultExportKind>);
        rt::temp!(t_2, InRangeImpl<u8>);
        rt::temp!(t_3, AggregateOfImplThenSettleKind);
        rt::temp!(t_4, SequenceContainerOfImplStmtSpec);
        SequenceContainerOfImplEdgeSpec::construct_move(t.p(), inner);
        AggregateOfImplEdgeSpec::construct(
            ret,
            IN_PLACE,
            t.live(),
            {
                *t_5.p() = <ElementOfImpl<DefaultExportKind>>::new_move(inner_2);
                t_5.live()
            },
            {
                InRangeImpl::<u8>::construct_move(t_2.p(), inner_3);
                t_2.live()
            },
            {
                AggregateOfImplThenSettleKind::construct_move(t_3.p(), inner_4);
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
    ret: *mut AggregateOfImplWrapperKind,
    inner: *mut ElementOfImpl<WrapperKind>,
    inner_2: *mut ElementOfImpl<OpKind>,
    inner_3: *mut ElementOfImpl<OpKind>,
    inner_4: *mut ArbitraryImpl<u8>,
) {
    AggregateOfImplWrapperKind::construct(
        ret,
        IN_PLACE,
        &mut rt::scoped(<ElementOfImpl<WrapperKind>>::new_move(inner)).0,
        &mut rt::scoped(<ElementOfImpl<OpKind>>::new_move(inner_2)).0,
        &mut rt::scoped(<ElementOfImpl<OpKind>>::new_move(inner_3)).0,
        &mut rt::scoped(ArbitraryImpl::<u8>::new_move(inner_4)).0,
    );
}

pub unsafe fn struct_of_then_export_spec(
    ret: *mut AggregateOfImplThenSettleKind,
    inner: *mut ElementOfImpl<ThenSettleKind>,
    inner_2: *mut ElementOfImpl<OpKind>,
    inner_3: *mut ArbitraryImpl<u8>,
) {
    AggregateOfImplThenSettleKind::construct(
        ret,
        IN_PLACE,
        &mut rt::scoped(<ElementOfImpl<ThenSettleKind>>::new_move(inner)).0,
        &mut rt::scoped(<ElementOfImpl<OpKind>>::new_move(inner_2)).0,
        &mut rt::scoped(ArbitraryImpl::<u8>::new_move(inner_3)).0,
    );
}

pub unsafe fn struct_of<T: Copy, Inner0: Copy, U: Copy>(
    ret: *mut AggregateOfImpl_2<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, U>,
    inner: *mut Inner0,
) where
    DomainModel<AggregateOfImpl_2<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, U>, T>:
        rt::Destroy + Construct<AggregateOfImpl_2<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, U>>,
    Inner0: rt::Destroy + ConstructCopy<*mut Inner0, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
{
    {
        rt::temp!(t, Inner0);
        <Inner0 as ConstructCopy<*mut Inner0, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            t.p(),
            inner,
        );
        AggregateOfImpl_2::<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, U>::construct(ret, IN_PLACE, t.live());
    }
}

pub unsafe fn struct_of_3<T: Copy, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy>(
    ret: *mut AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>,
    inner: *mut Inner0,
    inner_2: *mut Inner1,
) where
    Inner0: rt::Destroy + ConstructCopy<*mut Inner0, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    Inner1: rt::Destroy + modules_fuzztest::New<*mut Inner1, false, (), (), (), false>,
    AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>:
        aggregate_of_impl::Construct<Inner0, Inner1>,
{
    {
        rt::temp!(t, Inner0);
        rt::temp!(t_2, Inner1);
        <Inner0 as ConstructCopy<*mut Inner0, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            t.p(),
            inner,
        );
        <AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V> as aggregate_of_impl::Construct<Inner0, Inner1>>::construct(ret, IN_PLACE, t.live(), {
            *t_2.p() = <Inner1 as modules_fuzztest::New<*mut Inner1, false, (), (), (), false>>::new(inner_2);
            t_2.live()
        });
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

pub unsafe fn struct_of_num_type(ret: *mut AggregateOfImplValueType, inner: *mut ElementOfImpl<ValueType>) {
    AggregateOfImplValueType::construct_num_type(
        ret,
        IN_PLACE,
        &mut rt::scoped(<ElementOfImpl<ValueType>>::new_move(inner)).0,
    );
}

/// pair_of(inner1, inner2) combinator creates a `std::pair` domain where the
/// first element is of `inner1` domain, and the second element is of `inner2`
/// domain.
///
/// Example usage:
///
///   pair_of(in_range(0, 10), Arbitrary<std::string>())
///
pub unsafe fn pair_of(
    ret: *mut AggregateOfImplStringArbitraryImplStringPair,
    inner1: *mut ArbitraryImplString,
    inner2: *mut Domain<Value>,
) {
    {
        rt::temp!(t, ArbitraryImplString);
        rt::temp!(t_2, Domain<Value>);
        ArbitraryImplString::construct_move(t.p(), inner1);
        AggregateOfImplStringArbitraryImplStringPair::construct_string(ret, IN_PLACE, t.live(), {
            Domain::<Value>::construct_copy_2(t_2.p(), inner2);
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
///
pub unsafe fn tuple_of_fuzz_ext_mul_pairwise_tree(
    ret: *mut AggregateOfImplSimd128ArrayAggregateOfImpl,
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
        AggregateOfImplSimd128ArrayAggregateOfImpl::construct(
            ret,
            IN_PLACE,
            t.live(),
            {
                Domain::<FuzzExtMulPairwiseTree>::construct_copy_3(t_2.p(), inner_2);
                t_2.live()
            },
            {
                InRangeImpl::<i32>::construct_move(t_3.p(), inner_3);
                t_3.live()
            },
            {
                *t_4.p() = ArbitraryImplBool::new_move(inner_4);
                t_4.live()
            },
        );
    }
}

pub unsafe fn tuple_of<T: Copy, Inner0: Copy, U: Copy>(
    ret: *mut AggregateOfImpl_2<tuple<T>, { RequireCustomCorpusType::No as i32 }, Inner0, U>,
    inner: *mut Inner0,
) where
    DomainModel<AggregateOfImpl_2<tuple<T>, { RequireCustomCorpusType::No as i32 }, Inner0, U>, tuple<T>>:
        rt::Destroy + Construct<AggregateOfImpl_2<tuple<T>, { RequireCustomCorpusType::No as i32 }, Inner0, U>>,
    Inner0: rt::Destroy + ConstructCopy<*mut Inner0, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    __policy_func<unsafe fn(*mut vector<tuple<T>, allocator<tuple<T>>>, *const __policy_storage)>: functional::New,
{
    {
        rt::temp!(t, Inner0);
        <Inner0 as ConstructCopy<*mut Inner0, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            t.p(),
            inner,
        );
        AggregateOfImpl_2::<tuple<T>, { RequireCustomCorpusType::No as i32 }, Inner0, U>::construct(
            ret,
            IN_PLACE,
            t.live(),
        );
    }
}

pub unsafe fn tuple_of_i32_arbitrary_impl(
    ret: *mut AggregateOfImplI32ArbitraryImplBool,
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
        *t.p() = ArbitraryImpl::<i32>::new_move(inner);
        AggregateOfImplI32ArbitraryImplBool::construct(
            ret,
            IN_PLACE,
            t.live(),
            {
                *t_2.p() = ArbitraryImpl::<i32>::new_move(inner_2);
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

pub unsafe fn tuple_of_u8_vector_sequence_container_of_impl(
    ret: *mut AggregateOfImplI32ArbitraryImpl,
    inner: *mut ArbitraryImpl<i32>,
    inner_2: *mut ArbitraryImpl<i32>,
    inner_3: *mut SequenceContainerOfImplU8,
) {
    {
        rt::temp!(t, ArbitraryImpl<i32>);
        rt::temp!(t_2, ArbitraryImpl<i32>);
        rt::temp!(t_3, SequenceContainerOfImplU8);
        *t.p() = ArbitraryImpl::<i32>::new_move(inner);
        AggregateOfImplI32ArbitraryImpl::construct(
            ret,
            IN_PLACE,
            t.live(),
            {
                *t_2.p() = ArbitraryImpl::<i32>::new_move(inner_2);
                t_2.live()
            },
            {
                SequenceContainerOfImplU8::construct_move(t_3.p(), inner_3);
                t_3.live()
            },
        );
    }
}

pub unsafe fn tuple_of_2<T: Copy, U: Copy, Inner0: Copy, Inner1: Copy, V: Copy, W: Copy>(
    ret: *mut AggregateOfImpl<tuple_2<T, U>, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, V, W>,
    inner: *mut Inner0,
    inner_2: *mut Inner1,
) where
    DomainModel<
        AggregateOfImpl<tuple_2<T, U>, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, V, W>,
        tuple_2<T, U>,
    >: rt::Destroy
        + Construct<AggregateOfImpl<tuple_2<T, U>, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, V, W>>,
    Inner0: rt::Destroy + ConstructCopy<*mut Inner0, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    Inner1: rt::Destroy + ConstructCopy<*mut Inner1, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    __policy_func<unsafe fn(*mut vector<tuple_2<T, U>, allocator<tuple_2<T, U>>>, *const __policy_storage)>:
        functional::New,
{
    {
        rt::temp!(t, Inner0);
        rt::temp!(t_2, Inner1);
        <Inner0 as ConstructCopy<*mut Inner0, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            t.p(),
            inner,
        );
        AggregateOfImpl::<tuple_2<T, U>, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, V, W>::construct(
            ret,
            IN_PLACE,
            t.live(),
            {
                <Inner1 as ConstructCopy<*mut Inner1, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
                    t_2.p(),
                    inner_2,
                );
                t_2.live()
            },
        );
    }
}

pub unsafe fn tuple_of_domain<T: Copy, U: Copy, V: Copy, Inner0: Copy, W: Copy>(
    ret: *mut AggregateOfImpl_4<
        tuple_3<T, U, V>,
        { RequireCustomCorpusType::No as i32 },
        Inner0,
        Domain<U>,
        Domain<V>,
        W,
    >,
    inner: *mut Inner0,
    inner_2: *mut Domain<U>,
    inner_3: *mut Domain<V>,
) where
    DomainModel<
        AggregateOfImpl_4<tuple_3<T, U, V>, { RequireCustomCorpusType::No as i32 }, Inner0, Domain<U>, Domain<V>, W>,
        tuple_3<T, U, V>,
    >: rt::Destroy
        + Construct<
            AggregateOfImpl_4<
                tuple_3<T, U, V>,
                { RequireCustomCorpusType::No as i32 },
                Inner0,
                Domain<U>,
                Domain<V>,
                W,
            >,
        >,
    Inner0: rt::Destroy + modules_fuzztest::New<*mut Inner0, false, (), (), (), false>,
    Domain<U>: rt::Destroy + ConstructCopy<*const Domain<U>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    Domain<V>: rt::Destroy + ConstructCopy<*const Domain<V>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    __policy_func<unsafe fn(*mut vector<tuple_3<T, U, V>, allocator<tuple_3<T, U, V>>>, *const __policy_storage)>:
        functional::New,
    tuple_3<Inner0, Domain<U>, Domain<V>>: crate::lib::tuple::Construct<*mut Inner0, *mut Domain<U>, Domain<V>>,
{
    {
        rt::temp!(t, Inner0);
        rt::temp!(t_3, Domain<U>);
        rt::temp!(t_2, Domain<V>);
        *t.p() = <Inner0 as modules_fuzztest::New<*mut Inner0, false, (), (), (), false>>::new(inner);
        <AggregateOfImpl_4<tuple_3<T, U, V>, { RequireCustomCorpusType::No as i32 }, Inner0, Domain<U>, Domain<V>, W>>::construct(ret, IN_PLACE, t.live(), {
            <Domain<U> as ConstructCopy<*const Domain<U>, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(t_3.p(), inner_2);
            t_3.live()
        }, {
            <Domain<V> as ConstructCopy<*const Domain<V>, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(t_2.p(), inner_3);
            t_2.live()
        });
    }
}

pub unsafe fn tuple_of_float32(
    ret: *mut AggregateOfImplWasmOpcodeWasmOpcode,
    inner: *mut ElementOfImplWasmOpcode,
    inner_2: *mut Domain<Float32>,
) {
    {
        rt::temp!(t, ElementOfImplWasmOpcode);
        rt::temp!(t_2, Domain<Float32>);
        *t.p() = ElementOfImplWasmOpcode::new_move(inner);
        AggregateOfImplWasmOpcodeWasmOpcode::construct_wasm_opcode(ret, IN_PLACE, t.live(), {
            Domain::<Float32>::construct_copy::<
                unsafe fn(*mut TypedDomainConceptVtable<Float32>, BitGenRef) -> Float32,
                unsafe fn(*const TypedDomainConceptVtable<Float32>, *const CopyableAny) -> Float32,
                ReversibleMapImplArbitraryFloat32Closure,
            >(t_2.p(), inner_2);
            t_2.live()
        });
    }
}

pub unsafe fn tuple_of_simd128(
    ret: *mut AggregateOfImplWasmOpcodeBool,
    inner: *mut ElementOfImplWasmOpcode,
    inner_2: *mut AggregateOfImplSimd128Domain,
    inner_3: *mut InRangeImpl<i32>,
    inner_4: *mut ArbitraryImplBool,
) {
    {
        rt::temp!(t, ElementOfImplWasmOpcode);
        rt::temp!(t_3, AggregateOfImplSimd128Domain);
        rt::temp!(t_2, InRangeImpl<i32>);
        rt::temp!(t_4, ArbitraryImplBool);
        *t.p() = ElementOfImplWasmOpcode::new_move(inner);
        AggregateOfImplWasmOpcodeBool::construct(
            ret,
            IN_PLACE,
            t.live(),
            {
                AggregateOfImplSimd128Domain::construct_move(t_3.p(), inner_2);
                t_3.live()
            },
            {
                InRangeImpl::<i32>::construct_move(t_2.p(), inner_3);
                t_2.live()
            },
            {
                *t_4.p() = ArbitraryImplBool::new_move(inner_4);
                t_4.live()
            },
        );
    }
}

pub unsafe fn tuple_of_wasm_opcode(
    ret: *mut AggregateOfImplWasmOpcodeFuzzBinopOp,
    inner: *mut ElementOfImplWasmOpcode,
    inner_2: *mut ElementOfImplWasmOpcode,
    inner_3: *mut Domain<Simd128>,
    inner_4: *mut FilterImpl<VectorFuzzBinopOpAllocator>,
) {
    {
        rt::temp!(t, ElementOfImplWasmOpcode);
        rt::temp!(t_3, ElementOfImplWasmOpcode);
        rt::temp!(t_4, Domain<Simd128>);
        rt::temp!(t_2, FilterImpl<VectorFuzzBinopOpAllocator>);
        *t.p() = ElementOfImplWasmOpcode::new_move(inner);
        AggregateOfImplWasmOpcodeFuzzBinopOp::construct(
            ret,
            IN_PLACE,
            t.live(),
            {
                *t_3.p() = ElementOfImplWasmOpcode::new_move(inner_2);
                t_3.live()
            },
            {
                Domain::<Simd128>::construct_copy::<
                    unsafe fn(*mut TypedDomainConceptVtable<Simd128>, BitGenRef) -> Simd128,
                    unsafe fn(*const TypedDomainConceptVtable<Simd128>, *const CopyableAny) -> Simd128,
                    ReversibleMapImplArbitrarySimdClosure,
                >(t_4.p(), inner_3);
                t_4.live()
            },
            {
                FilterImpl::<VectorFuzzBinopOpAllocator>::construct_move(t_2.p(), inner_4);
                t_2.live()
            },
        );
    }
}

pub unsafe fn tuple_of_u8_array_aggregate_of_impl(
    ret: *mut AggregateOfImplWasmOpcodeSimd128,
    inner: *mut ElementOfImplWasmOpcode,
    inner_2: *mut ElementOfImplWasmOpcode,
    inner_3: *mut ElementOfImplWasmOpcode,
    inner_4: *mut AggregateOfImplSimd128DomainSimd128Domain,
    inner_5: *mut AggregateOfImplU8InRangeImpl,
    inner_6: *mut AggregateOfImplU8InRangeImpl,
    inner_7: *mut AggregateOfImplU8InRangeImpl,
    inner_8: *mut AggregateOfImplU8InRangeImpl,
    inner_9: *mut AggregateOfImplU8InRangeImpl,
    inner_10: *mut AggregateOfImplU8InRangeImpl,
    inner_11: *mut InRangeImpl<i32>,
    inner_12: *mut ArbitraryImplBool,
) {
    {
        rt::temp!(t, ElementOfImplWasmOpcode);
        rt::temp!(t_9, ElementOfImplWasmOpcode);
        rt::temp!(t_10, ElementOfImplWasmOpcode);
        rt::temp!(t_11, AggregateOfImplSimd128DomainSimd128Domain);
        rt::temp!(t_2, AggregateOfImplU8InRangeImpl);
        rt::temp!(t_3, AggregateOfImplU8InRangeImpl);
        rt::temp!(t_4, AggregateOfImplU8InRangeImpl);
        rt::temp!(t_5, AggregateOfImplU8InRangeImpl);
        rt::temp!(t_6, AggregateOfImplU8InRangeImpl);
        rt::temp!(t_7, AggregateOfImplU8InRangeImpl);
        rt::temp!(t_8, InRangeImpl<i32>);
        rt::temp!(t_12, ArbitraryImplBool);
        *t.p() = ElementOfImplWasmOpcode::new_move(inner);
        AggregateOfImplWasmOpcodeSimd128::construct(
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
                AggregateOfImplU8InRangeImpl::construct_move(t_2.p(), inner_5);
                t_2.live()
            },
            {
                AggregateOfImplU8InRangeImpl::construct_move(t_3.p(), inner_6);
                t_3.live()
            },
            {
                AggregateOfImplU8InRangeImpl::construct_move(t_4.p(), inner_7);
                t_4.live()
            },
            {
                AggregateOfImplU8InRangeImpl::construct_move(t_5.p(), inner_8);
                t_5.live()
            },
            {
                AggregateOfImplU8InRangeImpl::construct_move(t_6.p(), inner_9);
                t_6.live()
            },
            {
                AggregateOfImplU8InRangeImpl::construct_move(t_7.p(), inner_10);
                t_7.live()
            },
            {
                InRangeImpl::<i32>::construct_move(t_8.p(), inner_11);
                t_8.live()
            },
            {
                *t_12.p() = ArbitraryImplBool::new_move(inner_12);
                t_12.live()
            },
        );
    }
}

pub unsafe fn tuple_of_i32_element_of_impl_one_of_impl(
    ret: *mut AggregateOfImplWasmOpcodeWasmOpcodeElementOfImpl,
    inner: *mut ElementOfImplWasmOpcode,
    inner_2: *mut ElementOfImplWasmOpcode,
    inner_3: *mut ElementOfImplWasmOpcode,
    inner_4: *mut ElementOfImplWasmOpcode,
    inner_5: *mut AggregateOfImplSimd128DomainSimd128,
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
        rt::temp!(t_8, AggregateOfImplSimd128DomainSimd128);
        rt::temp!(t_2, OneOfImplI32);
        rt::temp!(t_3, InRangeImpl<u8>);
        rt::temp!(t_4, InRangeImpl<i32>);
        rt::temp!(t_9, ArbitraryImplBool);
        *t.p() = ElementOfImplWasmOpcode::new_move(inner);
        AggregateOfImplWasmOpcodeWasmOpcodeElementOfImpl::construct(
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
                AggregateOfImplSimd128DomainSimd128::construct_move(t_8.p(), inner_5);
                t_8.live()
            },
            {
                OneOfImplI32::construct_move(t_2.p(), inner_6);
                t_2.live()
            },
            {
                InRangeImpl::<u8>::construct_move(t_3.p(), inner_7);
                t_3.live()
            },
            {
                InRangeImpl::<i32>::construct_move(t_4.p(), inner_8);
                t_4.live()
            },
            {
                *t_9.p() = ArbitraryImplBool::new_move(inner_9);
                t_9.live()
            },
        );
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
            InRangeImpl::<u32>::construct_move(t_2.p(), inner_2);
            t_2.live()
        });
    }
}

pub unsafe fn variant_of_function_type(
    ret: *mut VariantOfImplFunctionType,
    inner: *mut AggregateOfImplValType,
    inner_2: *mut AggregateOfImplFieldTypeVectorSequenceContainerOfImpl,
    inner_3: *mut AggregateOfImplFieldTypeAggregateOfImpl,
) {
    {
        rt::temp!(t, AggregateOfImplValType);
        rt::temp!(t_2, AggregateOfImplFieldTypeVectorSequenceContainerOfImpl);
        rt::temp!(t_3, AggregateOfImplFieldTypeAggregateOfImpl);
        AggregateOfImplValType::construct_move(t.p(), inner);
        VariantOfImplFunctionType::construct(
            ret,
            IN_PLACE,
            t.live(),
            {
                AggregateOfImplFieldTypeVectorSequenceContainerOfImpl::construct_move(t_2.p(), inner_2);
                t_2.live()
            },
            {
                AggregateOfImplFieldTypeAggregateOfImpl::construct_move(t_3.p(), inner_3);
                t_3.live()
            },
        );
    }
}

pub unsafe fn variant_of_num_type(
    ret: *mut VariantOfImplNumType,
    inner: *mut AggregateOfImplValueType,
    inner_2: *mut MapImplNullability,
) {
    {
        rt::temp!(t, AggregateOfImplValueType);
        rt::temp!(t_2, MapImplNullability);
        AggregateOfImplValueType::construct_move_num_type(t.p(), inner);
        VariantOfImplNumType::construct(ret, IN_PLACE, t.live(), {
            MapImplNullability::construct_move(t_2.p(), inner_2);
            t_2.live()
        });
    }
}

pub unsafe fn variant_of_num_type_2(
    ret: *mut VariantOfImplNumType,
    inner: *mut AggregateOfImplValueType,
    inner_2: *mut MapImplNullability,
) {
    {
        rt::temp!(t, AggregateOfImplValueType);
        rt::temp!(t_2, MapImplNullability);
        AggregateOfImplValueType::construct_move_num_type(t.p(), inner);
        variant_of_num_type(ret, t.live(), {
            MapImplNullability::construct_move(t_2.p(), inner_2);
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
            InRangeImpl::<u32>::construct_move(t_2.p(), inner_2);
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
pub unsafe fn map_arbitrary_json_primitive_closure<T: Copy, Inner0: Copy>(
    ret: *mut MapImpl<ArbitraryJsonPrimitiveClosure<T>, Inner0, Value, T>,
    mapper: ArbitraryJsonPrimitiveClosure<T>,
    inner: *mut Inner0,
) where
    DomainModel<MapImpl<ArbitraryJsonPrimitiveClosure<T>, Inner0, Value, T>, Value>:
        rt::Destroy + Construct<MapImpl<ArbitraryJsonPrimitiveClosure<T>, Inner0, Value, T>>,
    Inner0: rt::Destroy + modules_fuzztest::New<*mut Inner0, false, (), (), (), false>,
{
    <MapImpl<ArbitraryJsonPrimitiveClosure<T>, Inner0, Value, T>>::construct_arbitrary_json_primitive_closure(
        ret,
        mapper,
        &mut rt::scoped(<Inner0 as modules_fuzztest::New<*mut Inner0, false, (), (), (), false>>::new(inner)).0,
    );
}

pub unsafe fn map<Mapper: Copy, Inner0: Copy, T: Copy, U: Copy, V: Copy>(
    ret: *mut MapImpl<Mapper, Inner0, T, U, V>,
    mapper: Mapper,
    inner: *mut Inner0,
) where
    DomainModel<MapImpl<Mapper, Inner0, T, U, V>, T>: rt::Destroy + Construct<MapImpl<Mapper, Inner0, T, U, V>>,
    Inner0: rt::Destroy + ConstructCopy<*mut Inner0, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    __policy_func<unsafe fn(*mut V, *const __policy_storage)>: functional::New,
{
    {
        rt::temp!(t, Inner0);
        MapImpl::<Mapper, Inner0, T, U, V>::construct(ret, mapper, {
            <Inner0 as ConstructCopy<*mut Inner0, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
                t.p(),
                inner,
            );
            t.live()
        });
    }
}

pub unsafe fn map_ext_mul_pairwise_tree_closure(
    ret: *mut MapImplU8,
    mapper: ExtMulPairwiseTreeClosure,
    inner: *mut ElementOfImplWasmOpcode,
    inner_3: *mut ElementOfImplWasmOpcode,
    inner_4: *mut InRangeImpl<u8>,
    inner_5: *mut InRangeImpl<u8>,
    inner_6: *mut ElementOfImplWasmOpcode,
    inner_7: *mut ElementOfImplWasmOpcode,
    inner_8: *mut InRangeImpl<u8>,
    inner_9: *mut InRangeImpl<u8>,
    inner_10: *mut ElementOfImplWasmOpcode,
    inner_11: *mut InRangeImpl<u8>,
    inner_12: *mut ArbitraryImplBool,
    inner_13: *mut ElementOfImplWasmOpcode,
    inner_14: *mut ArbitraryImplBool,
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
        MapImplU8::construct(
            ret,
            mapper,
            {
                *t.p() = ElementOfImplWasmOpcode::new_move(inner);
                t.live()
            },
            {
                *t_6.p() = ElementOfImplWasmOpcode::new_move(inner_3);
                t_6.live()
            },
            {
                InRangeImpl::<u8>::construct_move(t_7.p(), inner_4);
                t_7.live()
            },
            {
                InRangeImpl::<u8>::construct_move(t_2.p(), inner_5);
                t_2.live()
            },
            {
                *t_8.p() = ElementOfImplWasmOpcode::new_move(inner_6);
                t_8.live()
            },
            {
                *t_9.p() = ElementOfImplWasmOpcode::new_move(inner_7);
                t_9.live()
            },
            {
                InRangeImpl::<u8>::construct_move(t_3.p(), inner_8);
                t_3.live()
            },
            {
                InRangeImpl::<u8>::construct_move(t_4.p(), inner_9);
                t_4.live()
            },
            {
                *t_10.p() = ElementOfImplWasmOpcode::new_move(inner_10);
                t_10.live()
            },
            {
                InRangeImpl::<u8>::construct_move(t_5.p(), inner_11);
                t_5.live()
            },
            {
                *t_11.p() = ArbitraryImplBool::new_move(inner_12);
                t_11.live()
            },
            {
                *t_12.p() = ElementOfImplWasmOpcode::new_move(inner_13);
                t_12.live()
            },
            {
                *t_13.p() = ArbitraryImplBool::new_move(inner_14);
                t_13.live()
            },
        );
    }
}

pub unsafe fn map_fn<T: Copy, Inner0: Copy, U: Copy>(
    ret: *mut MapImpl<Option<unsafe fn(*mut Value, *const T)>, Inner0, Value, list<U, allocator<U>>>,
    mapper: Option<unsafe fn(*mut Value, *const T)>,
    inner: *mut Inner0,
) where
    DomainModel<MapImpl<Option<unsafe fn(*mut Value, *const T)>, Inner0, Value, list<U, allocator<U>>>, Value>:
        rt::Destroy + Construct<MapImpl<Option<unsafe fn(*mut Value, *const T)>, Inner0, Value, list<U, allocator<U>>>>,
    Inner0: rt::Destroy + ConstructCopy<*mut Inner0, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    {
        rt::temp!(t, Inner0);
        <MapImpl<Option<unsafe fn(*mut Value, *const T)>, Inner0, Value, list<U, allocator<U>>>>::construct_fn(
            ret,
            mapper,
            {
                <Inner0 as ConstructCopy<*mut Inner0, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
                    t.p(),
                    inner,
                );
                t.live()
            },
        );
    }
}

pub unsafe fn map_fn_value(
    ret: *mut MapImplValue,
    mapper: Option<unsafe fn(*mut basic_string<i8>, *const Value)>,
    inner: *mut Domain<Value>,
) {
    {
        rt::temp!(t, Domain<Value>);
        MapImplValue::construct_fn_value(ret, mapper, {
            Domain::<Value>::construct_copy_2(t.p(), inner);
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
///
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
        &mut rt::scoped(ArbitraryImpl::<u32>::new_move(inner)).0,
    );
}

pub unsafe fn reversible_map_arbitrary_simd_closure(
    ret: *mut ReversibleMapImplArbitrarySimdClosure,
    mapper: ArbitrarySimdClosure,
    inv_mapper: ArbitrarySimdClosure_2,
    inner: *mut AggregateOfImplI32ArbitraryImplI32,
) {
    {
        rt::temp!(t, AggregateOfImplI32ArbitraryImplI32);
        ReversibleMapImplArbitrarySimdClosure::construct(ret, mapper, inv_mapper, {
            AggregateOfImplI32ArbitraryImplI32::construct_move(t.p(), inner);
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
///
pub unsafe fn vector_of_domain<T: Copy, U: Copy, V: Copy, W: Copy>(
    ret: *mut SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, ListCopyableAny>,
    inner: *mut Domain<T>,
) where
    unique_ptr<TypedDomainConceptVtable<T>, default_delete<TypedDomainConceptVtable<T>>>: rt::Destroy,
    DomainModel<SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, ListCopyableAny>, vector<T, allocator<T>>>:
        rt::Destroy + Construct<SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, ListCopyableAny>>,
    Domain<T>: rt::Destroy + ConstructCopy<*const Domain<T>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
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

pub unsafe fn vector_of<T: Copy, Inner: Copy, U: Copy, V: Copy, W: Copy>(
    ret: *mut SequenceContainerOfImpl<vector<T, allocator<T>>, Inner, U, V, W>,
    inner: *mut Inner,
) where
    Inner: rt::Destroy + ConstructCopy<*mut Inner, 0, (), (), (), (), (), (), (), (), (), (), 0>,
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
        <Inner as ConstructCopy<*mut Inner, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            t.p(),
            inner,
        );
        container_of::<SequenceContainerOfImpl<vector<T, allocator<T>>, Inner, U, V, W>, Inner>(ret, t.live());
    }
}

pub unsafe fn vector_of_2<T: Copy, Inner: Copy, U: Copy, V: Copy, W: Copy>(
    ret: *mut SequenceContainerOfImpl<vector<T, allocator<T>>, Inner, U, V, W>,
    inner: *mut Inner,
) where
    Inner: rt::Destroy + modules_fuzztest::New<*mut Inner, false, (), (), (), false>,
    ContainerOfImplBase<
        SequenceContainerOfImpl<vector<T, allocator<T>>, Inner, U, V, W>,
        vector<T, allocator<T>>,
        Inner,
        U,
        V,
        W,
    >: container_of_impl::Construct_2<Inner>,
{
    container_of_vector::<T, Inner, U, V, W>(
        ret,
        &mut rt::scoped(<Inner as modules_fuzztest::New<*mut Inner, false, (), (), (), false>>::new(inner)).0,
    );
}

/// set_of(inner) combinator creates a `std::set` domain with elements of the
/// `inner` domain.
///
/// Example usage:
///
///   set_of(in_range(1, 2021))
///
pub unsafe fn set_of(ret: *mut AssociativeContainerOfImplI32, inner: *mut InRangeImpl<i32>) {
    {
        rt::temp!(t, InRangeImpl<i32>);
        InRangeImpl::<i32>::construct_move(t.p(), inner);
        container_of::<AssociativeContainerOfImplI32, InRangeImpl<i32>>(ret, t.live());
    }
}

/// map_of(key_domain, value_domain) combinator creates a `std::map` domain with
/// keys from the `key_domain` domain, and values from the `value_domain` domain.
///
/// Example usage:
///
///   map_of(in_range(1, 100), Arbitrary<std::string>())
///
pub unsafe fn map_of(
    ret: *mut AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringArbitraryImplStringPair>,
    key_domain: *mut ArbitraryImplString,
    value_domain: *mut Domain<Value>,
) {
    {
        rt::temp!(t, ArbitraryImplString);
        rt::temp!(t_2, Domain<Value>);
        rt::temp!(t_3, AggregateOfImplStringArbitraryImplStringPair);
        pair_of(
            t_3.p(),
            {
                ArbitraryImplString::construct_move(t.p(), key_domain);
                t.live()
            },
            {
                Domain::<Value>::construct_copy_2(t_2.p(), value_domain);
                t_2.live()
            },
        );
        container_of::<
            AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringArbitraryImplStringPair>,
            AggregateOfImplStringArbitraryImplStringPair,
        >(ret, t_3.live());
    }
}

pub trait ArrayOf<Inner0>: Sized {
    unsafe fn array_of(ret: Self, inner: *mut Inner0, inner_2: *mut Inner0, inner_3: *mut Inner0, inner_4: *mut Inner0);
}

/// ArrayOf(inner...) combinator creates a `std::array` domain with N elements,
/// one for each of the N domains of `inner...`. ArrayOf<N>(inner) is an overload
/// for the case where a single domain `inner` generates values for all the `N`
/// elements in the `std::array`.
///
/// Example usage:
///
///   ArrayOf(in_range(1, 2021), in_range(1, 12))
///
/// Generates `std::array<int, 2>` instances, where the values might represent
/// year and month.
///
///   ArrayOf<3>(in_range(0.0, 1.0))
///
/// Generates `std::array<double, 3>` instances, where the values might represent
/// corrdinates in a unit cube.
///
pub unsafe fn array_of_with_inner_simd128_simd128(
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
        Domain::<Simd128>::construct_copy::<
            unsafe fn(*mut TypedDomainConceptVtable<Simd128>, BitGenRef) -> Simd128,
            unsafe fn(*const TypedDomainConceptVtable<Simd128>, *const CopyableAny) -> Simd128,
            ReversibleMapImplArbitrarySimdClosure,
        >(t.p(), inner);
        AggregateOfImplSimd128DomainSimd128Domain::construct(
            ret,
            IN_PLACE,
            t.live(),
            {
                Domain::<Simd128>::construct_copy::<
                    unsafe fn(*mut TypedDomainConceptVtable<Simd128>, BitGenRef) -> Simd128,
                    unsafe fn(*const TypedDomainConceptVtable<Simd128>, *const CopyableAny) -> Simd128,
                    ReversibleMapImplArbitrarySimdClosure,
                >(t_2.p(), inner_2);
                t_2.live()
            },
            {
                Domain::<Simd128>::construct_copy::<
                    unsafe fn(*mut TypedDomainConceptVtable<Simd128>, BitGenRef) -> Simd128,
                    unsafe fn(*const TypedDomainConceptVtable<Simd128>, *const CopyableAny) -> Simd128,
                    ReversibleMapImplArbitrarySimdClosure,
                >(t_3.p(), inner_3);
                t_3.live()
            },
            {
                Domain::<Simd128>::construct_copy::<
                    unsafe fn(*mut TypedDomainConceptVtable<Simd128>, BitGenRef) -> Simd128,
                    unsafe fn(*const TypedDomainConceptVtable<Simd128>, *const CopyableAny) -> Simd128,
                    ReversibleMapImplArbitrarySimdClosure,
                >(t_4.p(), inner_4);
                t_4.live()
            },
        );
    }
}

pub unsafe fn array_of_with_inner_simd128(
    ret: *mut AggregateOfImplSimd128Domain,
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
        Domain::<Simd128>::construct_copy::<
            unsafe fn(*mut TypedDomainConceptVtable<Simd128>, BitGenRef) -> Simd128,
            unsafe fn(*const TypedDomainConceptVtable<Simd128>, *const CopyableAny) -> Simd128,
            ReversibleMapImplArbitrarySimdClosure,
        >(t.p(), inner);
        AggregateOfImplSimd128Domain::construct(
            ret,
            IN_PLACE,
            t.live(),
            {
                Domain::<Simd128>::construct_copy::<
                    unsafe fn(*mut TypedDomainConceptVtable<Simd128>, BitGenRef) -> Simd128,
                    unsafe fn(*const TypedDomainConceptVtable<Simd128>, *const CopyableAny) -> Simd128,
                    ReversibleMapImplArbitrarySimdClosure,
                >(t_2.p(), inner_2);
                t_2.live()
            },
            {
                Domain::<Simd128>::construct_copy::<
                    unsafe fn(*mut TypedDomainConceptVtable<Simd128>, BitGenRef) -> Simd128,
                    unsafe fn(*const TypedDomainConceptVtable<Simd128>, *const CopyableAny) -> Simd128,
                    ReversibleMapImplArbitrarySimdClosure,
                >(t_3.p(), inner_3);
                t_3.live()
            },
        );
    }
}

pub unsafe fn array_of_with_inner(
    ret: *mut AggregateOfImplSimd128DomainSimd128,
    inner: *mut Domain<Simd128>,
    inner_2: *mut Domain<Simd128>,
) {
    // All value_types of inner domains must be the same, though they can have
    // different corpus_types.
    {
        rt::temp!(t, Domain<Simd128>);
        rt::temp!(t_2, Domain<Simd128>);
        Domain::<Simd128>::construct_copy::<
            unsafe fn(*mut TypedDomainConceptVtable<Simd128>, BitGenRef) -> Simd128,
            unsafe fn(*const TypedDomainConceptVtable<Simd128>, *const CopyableAny) -> Simd128,
            ReversibleMapImplArbitrarySimdClosure,
        >(t.p(), inner);
        AggregateOfImplSimd128DomainSimd128::construct_simd128(ret, IN_PLACE, t.live(), {
            Domain::<Simd128>::construct_copy::<
                unsafe fn(*mut TypedDomainConceptVtable<Simd128>, BitGenRef) -> Simd128,
                unsafe fn(*const TypedDomainConceptVtable<Simd128>, *const CopyableAny) -> Simd128,
                ReversibleMapImplArbitrarySimdClosure,
            >(t_2.p(), inner_2);
            t_2.live()
        });
    }
}

pub unsafe fn array_of_with_inner_i32(
    ret: *mut AggregateOfImplI32ArbitraryImplI32,
    inner: *mut ArbitraryImpl<i32>,
    inner_2: *mut ArbitraryImpl<i32>,
    inner_3: *mut ArbitraryImpl<i32>,
    inner_4: *mut ArbitraryImpl<i32>,
) {
    // All value_types of inner domains must be the same, though they can have
    // different corpus_types.
    AggregateOfImplI32ArbitraryImplI32::construct(
        ret,
        IN_PLACE,
        &mut rt::scoped(ArbitraryImpl::<i32>::new_move(inner)).0,
        &mut rt::scoped(ArbitraryImpl::<i32>::new_move(inner_2)).0,
        &mut rt::scoped(ArbitraryImpl::<i32>::new_move(inner_3)).0,
        &mut rt::scoped(ArbitraryImpl::<i32>::new_move(inner_4)).0,
    );
}

pub unsafe fn array_of_with_inner_u8(
    ret: *mut AggregateOfImplU8InRangeImpl,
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
        InRangeImpl::<u8>::construct_move(t.p(), inner);
        AggregateOfImplU8InRangeImpl::construct(
            ret,
            IN_PLACE,
            t.live(),
            {
                InRangeImpl::<u8>::construct_move(t_2.p(), inner_2);
                t_2.live()
            },
            {
                InRangeImpl::<u8>::construct_move(t_3.p(), inner_3);
                t_3.live()
            },
            {
                InRangeImpl::<u8>::construct_move(t_4.p(), inner_4);
                t_4.live()
            },
            {
                InRangeImpl::<u8>::construct_move(t_5.p(), inner_5);
                t_5.live()
            },
            {
                InRangeImpl::<u8>::construct_move(t_6.p(), inner_6);
                t_6.live()
            },
            {
                InRangeImpl::<u8>::construct_move(t_7.p(), inner_7);
                t_7.live()
            },
            {
                InRangeImpl::<u8>::construct_move(t_8.p(), inner_8);
                t_8.live()
            },
            {
                InRangeImpl::<u8>::construct_move(t_9.p(), inner_9);
                t_9.live()
            },
            {
                InRangeImpl::<u8>::construct_move(t_10.p(), inner_10);
                t_10.live()
            },
            {
                InRangeImpl::<u8>::construct_move(t_11.p(), inner_11);
                t_11.live()
            },
            {
                InRangeImpl::<u8>::construct_move(t_12.p(), inner_12);
                t_12.live()
            },
            {
                InRangeImpl::<u8>::construct_move(t_13.p(), inner_13);
                t_13.live()
            },
            {
                InRangeImpl::<u8>::construct_move(t_14.p(), inner_14);
                t_14.live()
            },
            {
                InRangeImpl::<u8>::construct_move(t_15.p(), inner_15);
                t_15.live()
            },
            {
                InRangeImpl::<u8>::construct_move(t_16.p(), inner_16);
                t_16.live()
            },
        );
    }
}

impl ArrayOf<Domain<Simd128>> for *mut AggregateOfImplSimd128DomainSimd128Domain {
    #[inline(always)]
    unsafe fn array_of(
        ret: Self,
        inner: *mut Domain<Simd128>,
        inner_2: *mut Domain<Simd128>,
        inner_3: *mut Domain<Simd128>,
        inner_4: *mut Domain<Simd128>,
    ) {
        array_of_with_inner_simd128_simd128(ret, inner, inner_2, inner_3, inner_4)
    }
}

impl ArrayOf<ArbitraryImpl<i32>> for *mut AggregateOfImplI32ArbitraryImplI32 {
    #[inline(always)]
    unsafe fn array_of(
        ret: Self,
        inner: *mut ArbitraryImpl<i32>,
        inner_2: *mut ArbitraryImpl<i32>,
        inner_3: *mut ArbitraryImpl<i32>,
        inner_4: *mut ArbitraryImpl<i32>,
    ) {
        array_of_with_inner_i32(ret, inner, inner_2, inner_3, inner_4)
    }
}

pub unsafe fn array_of<T: Copy, Inner: Copy, const N: i32, const M: usize>(ret: *mut T, inner: *const Inner)
where
    *mut T: ApplyIndex_5<ArrayOfClosure<N, Inner>, M, (), (), (), ()>,
{
    // Use the above specialization, passing (copying) `inner` N times.
    <*mut T as ApplyIndex_5<ArrayOfClosure<N, Inner>, M, (), (), (), ()>>::apply_index(
        ret,
        ArrayOfClosure::<N, Inner> { inner },
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayOfClosure<const N: i32, Inner> {
    pub inner: *const Inner,
}

impl<Inner: Copy> ArrayOfClosure<4, Inner> {
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy>(
        ret: *mut AggregateOfImpl_3<array<T, 4>, { RequireCustomCorpusType::No as i32 }, Inner, Inner, Inner, Inner, U>,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) where
        Inner: rt::Destroy + ConstructCopy<*const Inner, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        *mut AggregateOfImpl_3<array<T, 4>, { RequireCustomCorpusType::No as i32 }, Inner, Inner, Inner, Inner, U>:
            ArrayOf<Inner>,
    {
        {
            rt::temp!(t, Inner);
            rt::temp!(t_2, Inner);
            rt::temp!(t_3, Inner);
            rt::temp!(t_4, Inner);
            <Inner as ConstructCopy<*const Inner, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
                t.p(),
                (*this).inner,
            );
            <*mut AggregateOfImpl_3<array<T, 4>, { RequireCustomCorpusType::No as i32 }, Inner, Inner, Inner, Inner, U> as ArrayOf<Inner>>::array_of(ret, t.live(), {
                <Inner as ConstructCopy<*const Inner, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(t_2.p(), (*this).inner);
                t_2.live()
            }, {
                <Inner as ConstructCopy<*const Inner, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(t_3.p(), (*this).inner);
                t_3.live()
            }, {
                <Inner as ConstructCopy<*const Inner, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(t_4.p(), (*this).inner);
                t_4.live()
            });
        }
    }
}

impl ArrayOfClosure3 {
    #[inline]
    pub unsafe fn call_3(
        ret: *mut AggregateOfImplSimd128Domain,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, Domain<Simd128>);
            rt::temp!(t_2, Domain<Simd128>);
            rt::temp!(t_3, Domain<Simd128>);
            Domain::<Simd128>::construct_copy::<
                unsafe fn(*mut TypedDomainConceptVtable<Simd128>, BitGenRef) -> Simd128,
                unsafe fn(*const TypedDomainConceptVtable<Simd128>, *const CopyableAny) -> Simd128,
                ReversibleMapImplArbitrarySimdClosure,
            >(t.p(), (*this).inner);
            array_of_with_inner_simd128(
                ret,
                t.live(),
                {
                    Domain::<Simd128>::construct_copy::<
                        unsafe fn(*mut TypedDomainConceptVtable<Simd128>, BitGenRef) -> Simd128,
                        unsafe fn(*const TypedDomainConceptVtable<Simd128>, *const CopyableAny) -> Simd128,
                        ReversibleMapImplArbitrarySimdClosure,
                    >(t_2.p(), (*this).inner);
                    t_2.live()
                },
                {
                    Domain::<Simd128>::construct_copy::<
                        unsafe fn(*mut TypedDomainConceptVtable<Simd128>, BitGenRef) -> Simd128,
                        unsafe fn(*const TypedDomainConceptVtable<Simd128>, *const CopyableAny) -> Simd128,
                        ReversibleMapImplArbitrarySimdClosure,
                    >(t_3.p(), (*this).inner);
                    t_3.live()
                },
            );
        }
    }
}

impl ArrayOfClosure2 {
    #[inline]
    pub unsafe fn call_simd128(
        ret: *mut AggregateOfImplSimd128DomainSimd128,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, Domain<Simd128>);
            rt::temp!(t_2, Domain<Simd128>);
            Domain::<Simd128>::construct_copy::<
                unsafe fn(*mut TypedDomainConceptVtable<Simd128>, BitGenRef) -> Simd128,
                unsafe fn(*const TypedDomainConceptVtable<Simd128>, *const CopyableAny) -> Simd128,
                ReversibleMapImplArbitrarySimdClosure,
            >(t.p(), (*this).inner);
            array_of_with_inner(ret, t.live(), {
                Domain::<Simd128>::construct_copy::<
                    unsafe fn(*mut TypedDomainConceptVtable<Simd128>, BitGenRef) -> Simd128,
                    unsafe fn(*const TypedDomainConceptVtable<Simd128>, *const CopyableAny) -> Simd128,
                    ReversibleMapImplArbitrarySimdClosure,
                >(t_2.p(), (*this).inner);
                t_2.live()
            });
        }
    }
}

impl ArrayOfClosure16 {
    #[inline]
    pub unsafe fn call_usize(
        ret: *mut AggregateOfImplU8InRangeImpl,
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
            InRangeImpl::<u8>::construct_copy(t.p(), (*this).inner);
            array_of_with_inner_u8(
                ret,
                t.live(),
                {
                    InRangeImpl::<u8>::construct_copy(t_2.p(), (*this).inner);
                    t_2.live()
                },
                {
                    InRangeImpl::<u8>::construct_copy(t_3.p(), (*this).inner);
                    t_3.live()
                },
                {
                    InRangeImpl::<u8>::construct_copy(t_4.p(), (*this).inner);
                    t_4.live()
                },
                {
                    InRangeImpl::<u8>::construct_copy(t_5.p(), (*this).inner);
                    t_5.live()
                },
                {
                    InRangeImpl::<u8>::construct_copy(t_6.p(), (*this).inner);
                    t_6.live()
                },
                {
                    InRangeImpl::<u8>::construct_copy(t_7.p(), (*this).inner);
                    t_7.live()
                },
                {
                    InRangeImpl::<u8>::construct_copy(t_8.p(), (*this).inner);
                    t_8.live()
                },
                {
                    InRangeImpl::<u8>::construct_copy(t_9.p(), (*this).inner);
                    t_9.live()
                },
                {
                    InRangeImpl::<u8>::construct_copy(t_10.p(), (*this).inner);
                    t_10.live()
                },
                {
                    InRangeImpl::<u8>::construct_copy(t_11.p(), (*this).inner);
                    t_11.live()
                },
                {
                    InRangeImpl::<u8>::construct_copy(t_12.p(), (*this).inner);
                    t_12.live()
                },
                {
                    InRangeImpl::<u8>::construct_copy(t_13.p(), (*this).inner);
                    t_13.live()
                },
                {
                    InRangeImpl::<u8>::construct_copy(t_14.p(), (*this).inner);
                    t_14.live()
                },
                {
                    InRangeImpl::<u8>::construct_copy(t_15.p(), (*this).inner);
                    t_15.live()
                },
                {
                    InRangeImpl::<u8>::construct_copy(t_16.p(), (*this).inner);
                    t_16.live()
                },
            );
        }
    }
}

pub type ArrayOfClosure16 = ArrayOfClosure<16, InRangeImpl<u8>>;

pub type ArrayOfClosure4I32 = ArrayOfClosure<4, ArbitraryImpl<i32>>;

pub type ArrayOfClosure3 = ArrayOfClosure<3, Domain<Simd128>>;

pub type ArrayOfClosure4Simd128 = ArrayOfClosure<4, Domain<Simd128>>;

pub type ArrayOfClosure2 = ArrayOfClosure<2, Domain<Simd128>>;

pub trait Call_3<T>: Sized {
    unsafe fn call(
        ret: *mut T,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    );
}

pub trait Call_2<T, U>: Sized {
    unsafe fn call(
        ret: *mut T,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    );
}

pub trait Call<T, U, V>: Sized {
    unsafe fn call(ret: *mut T, this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>);
}

pub trait Call_4<T>: Sized {
    unsafe fn call(
        ret: *mut T,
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
    );
}

impl<T: Copy, Inner: Copy, U: Copy>
    Call_3<AggregateOfImpl_3<array<T, 4>, { RequireCustomCorpusType::No as i32 }, Inner, Inner, Inner, Inner, U>>
    for ArrayOfClosure<4, Inner>
where
    Inner: rt::Destroy + ConstructCopy<*const Inner, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    *mut AggregateOfImpl_3<array<T, 4>, { RequireCustomCorpusType::No as i32 }, Inner, Inner, Inner, Inner, U>:
        ArrayOf<Inner>,
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut AggregateOfImpl_3<array<T, 4>, { RequireCustomCorpusType::No as i32 }, Inner, Inner, Inner, Inner, U>,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        ArrayOfClosure::<4, Inner>::call::<T, U>(ret, this, i, i_2, i_3, i_4)
    }
}

impl Call_2<AggregateOfImplSimd128Domain, ()> for ArrayOfClosure3 {
    #[inline(always)]
    unsafe fn call(
        ret: *mut AggregateOfImplSimd128Domain,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        ArrayOfClosure3::call_3(ret, this, i, i_2, i_3)
    }
}

impl Call<AggregateOfImplSimd128DomainSimd128, (), ()> for ArrayOfClosure2 {
    #[inline(always)]
    unsafe fn call(
        ret: *mut AggregateOfImplSimd128DomainSimd128,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) {
        ArrayOfClosure2::call_simd128(ret, this, i, i_2)
    }
}

impl Call_4<AggregateOfImplU8InRangeImpl> for ArrayOfClosure16 {
    #[inline(always)]
    unsafe fn call(
        ret: *mut AggregateOfImplU8InRangeImpl,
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
        ArrayOfClosure16::call_usize(
            ret, this, i, i_2, i_3, i_4, i_5, i_6, i_7, i_8, i_9, i_10, i_11, i_12, i_13, i_14, i_15, i_16,
        )
    }
}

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
///
pub unsafe fn constructor_of_fuzz_binop_op(
    ret: *mut MapImplArbitraryBinopStructureClosure,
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
            ConstructorOfClosureFuzzBinopOp { _empty: 0, _of: std::marker::PhantomData },
            {
                InRangeImpl::<i32>::construct_move(t.p(), inner);
                t.live()
            },
            {
                InRangeImpl::<i32>::construct_move(t_2.p(), inner_2);
                t_2.live()
            },
            {
                MapImplI32::construct_move(t_3.p(), inner_3);
                t_3.live()
            },
        );
    }
}

pub unsafe fn constructor_of_ref_type(
    ret: *mut MapImplNullability,
    inner: *mut VariantOfImplGenericKind,
    inner_2: *mut ElementOfImplSharedFlag,
    inner_3: *mut ElementOfImpl<Nullability>,
) {
    // TODO(sbenzaquen): Consider using a custom impl instead of Map for better
    // diagnostics.
    {
        rt::temp!(t, VariantOfImplGenericKind);
        rt::temp!(t_2, ElementOfImplSharedFlag);
        rt::temp!(t_3, ElementOfImpl<Nullability>);
        named_map_generic_kind(
            ret,
            get_type_name_ref_type(),
            ConstructorOfClosureRefType { _empty: 0, _of: std::marker::PhantomData },
            {
                VariantOfImplGenericKind::construct_move(t.p(), inner);
                t.live()
            },
            {
                *t_2.p() = ElementOfImplSharedFlag::new_move(inner_2);
                t_2.live()
            },
            {
                *t_3.p() = <ElementOfImpl<Nullability>>::new_move(inner_3);
                t_3.live()
            },
        );
    }
}

pub unsafe fn constructor_of_sub_type(
    ret: *mut MapImplU32,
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
            ConstructorOfClosureSubType { _empty: 0, _of: std::marker::PhantomData },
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

pub unsafe fn constructor_of<Inner0: Copy, T: Copy>(
    ret: *mut MapImpl<ConstructorOfClosureValType<Inner0>, Inner0, ValType, T>,
    inner: *mut Inner0,
) where
    DomainModel<MapImpl<ConstructorOfClosureValType<Inner0>, Inner0, ValType, T>, ValType>:
        rt::Destroy + Construct<MapImpl<ConstructorOfClosureValType<Inner0>, Inner0, ValType, T>>,
    Inner0: rt::Destroy + ConstructCopy<*mut Inner0, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    // TODO(sbenzaquen): Consider using a custom impl instead of Map for better
    // diagnostics.
    {
        rt::temp!(t, Inner0);
        named_map::<Inner0, T>(
            ret,
            get_type_name_val_type(),
            ConstructorOfClosureValType::<Inner0> { _empty: 0, _of: std::marker::PhantomData },
            {
                <Inner0 as ConstructCopy<*mut Inner0, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
                    t.p(),
                    inner,
                );
                t.live()
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructorOfClosure<T, Inner0, Inner1, Inner2> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(T, Inner0, Inner1, Inner2)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructorOfClosureValType<Inner0> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Inner0>,
}

impl ConstructorOfClosureValType<AggregateOfImplValueType> {
    #[inline]
    pub unsafe fn call(this: *const Self, args: NumType) -> ValType { ValType::new(VariantRefType::new(args)) }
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
        args: VariantU32GenericKind,
        args_2: StrongAlias<SharedFlagTag, bool>,
        args_3: Nullability,
    ) -> RefType {
        RefType::new(args, args_2, args_3)
    }
}

impl ConstructorOfClosureSubType {
    #[inline]
    pub unsafe fn call(
        ret: *mut SubType,
        this: *const Self,
        args: *mut VariantStructType,
        args_2: *mut bool,
        args_3: *mut u32,
    ) {
        {
            rt::temp!(t, VariantStructType);
            VariantStructType::construct_move(t.p(), args);
            SubType::construct(ret, t.live(), *args_2, *args_3);
        }
    }
}

impl ConstructorOfClosureValType<VariantOfImplNumType> {
    #[inline]
    pub unsafe fn call(this: *const Self, args: *mut VariantRefType) -> ValType { ValType::new(*args) }
}

pub type ConstructorOfClosureFuzzBinopOp =
    ConstructorOfClosure<FuzzBinopOp, InRangeImpl<i32>, InRangeImpl<i32>, MapImplI32>;

pub type ConstructorOfClosureRefType =
    ConstructorOfClosure<RefType, VariantOfImplGenericKind, ElementOfImplSharedFlag, ElementOfImpl<Nullability>>;

pub type ConstructorOfClosureSubType =
    ConstructorOfClosure<SubType, VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>;

impl regexp_fuzzer::Call_2<NumType, ValType> for ConstructorOfClosureValType<AggregateOfImplValueType> {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: NumType) -> ValType {
        ConstructorOfClosureValType::<AggregateOfImplValueType>::call(this, args)
    }
}
