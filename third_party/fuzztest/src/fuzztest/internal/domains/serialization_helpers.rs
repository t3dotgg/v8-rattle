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
// From third_party/fuzztest/src/fuzztest/internal/domains/serialization_helpers.h

use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, EdgeKind, OpKind, ThenSettleKind, WrapperKind,
};
use crate::include::v8_maybe::NewWithZone;
use crate::lib::absl::types::span::Span;
use crate::lib::array::array;
use crate::lib::json::value::Value;
use crate::lib::list::{CreateNode, ListElementOfImplCorpusType, __list_imp, list};
use crate::lib::memory::{NewWithIsolate, allocator};
use crate::lib::optional::{
    NULLOPT, OptionalASTNode, OptionalASTNodeTuple, OptionalCopyableAny, OptionalCopyableAnyTuple,
    OptionalCopyableAnyTupleCopyableAny, OptionalCopyableAnyTupleCopyableAnyCopyableAny,
    OptionalCopyableAnyTupleCopyableAnyCopyableAny_2, OptionalCopyableAnyTupleTuple, OptionalCopyableAnyVariant,
    OptionalElementOfImplCorpusTypeList, OptionalElementOfImplCorpusTypeListElementOfImplCorpusType,
    OptionalElementOfImplCorpusTypeListU8, OptionalElementOfImplCorpusTypeTuple,
    OptionalElementOfImplCorpusTypeTupleBool, OptionalElementOfImplCorpusTypeTupleCopyableAny,
    OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple, OptionalElementOfImplCorpusTypeTupleCopyableAny_2,
    OptionalElementOfImplCorpusTypeTupleCopyableAny_3, OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType,
    OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2,
    OptionalElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType, OptionalElementOfImplCorpusTypeTupleU8U8,
    OptionalElementOfImplCorpusTypeTuple_2, OptionalElementOfImplCorpusTypeVariantI32,
    OptionalElementOfImplCorpusTypeVariantTuple, OptionalElementOfImplCorpusTypeVariantU32,
    OptionalElementOfImplCorpusTypeVariantVariant, OptionalElementOfImplCorpusTypeVariant_2,
    OptionalElementOfImplCorpusTypeVariant_3, OptionalElementOfImplCorpusTypeVariant_4, OptionalI32Tuple,
    OptionalI32TupleI32, OptionalI8List, OptionalI8TupleList, OptionalI8Variant, OptionalList,
    OptionalMoveBaseCopyableAnyTupleTuple, OptionalMoveBaseCopyableAnyVariant,
    OptionalMoveBaseElementOfImplCorpusTypeTuple, OptionalMoveBaseElementOfImplCorpusTypeVariant,
    OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
    OptionalMoveBaseElementOfImplCorpusTypeVariantVariant, OptionalMoveBaseTrue, OptionalStringBasicString,
    OptionalStringTupleCopyableAny, OptionalStringTupleI8, OptionalStringTupleList, OptionalTupleList,
    OptionalTupleVariantList_2, OptionalU8List, OptionalU8ListTuple, OptionalU8Tuple, OptionalU8TupleList,
    OptionalU8TupleList_2, OptionalU8TupleTuple, OptionalVariantTuple, __optional_copy_base, __optional_destruct_base,
    __optional_move_base, nullopt_t, optional, optional_2,
};
use crate::lib::set::SetI32Allocator;
use crate::lib::string::string;
use crate::lib::tuple::{
    TupleAggregateOfImpl, TupleArray, TupleCopyableAnyTupleCopyableAny, TupleEdgeSpecSequenceContainerOfImpl,
    TupleElementOfImplArbitraryImpl, TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2, TupleElementOfImplCorpusTypeVariant,
    TupleElementOfImplCorpusTypeVariantList, TupleElementOfImplU32, TupleFlagVariant, TupleFuzzExtMulPairwiseTree,
    TupleGenericKind, TupleI32InRangeImpl, TupleI8Variant, TupleInRangeImpl, TupleList, TupleListList, TupleOneOfImpl,
    TuplePatternNodeU16, TuplePatternNodeU8, TupleSequenceContainerOfImpl, TupleSimd128AggregateOfImpl,
    TupleSimd128DomainDomain, TupleSimd128DomainDomainDomain, TupleThenSettleKind, TupleTuple, TupleU8ElementOfImpl,
    TupleU8ListTupleU8, TupleU8ListU8, TupleValueDomainDomain, TupleVector, TupleWasmOpcodeElementOfImplBool,
    TupleWasmOpcodeElementOfImplFuzzBinopOp, TupleWasmOpcodeElementOfImplSimd128,
    TupleWasmOpcodeElementOfImplWasmOpcode, TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl, TupleWrapperKind,
    get_copy, get_copy_0_10, get_copy_0_3, get_copy_0_4, get_copy_0_7, get_copy_0_8, get_copy_0_9, get_copy_0_tuple,
    get_copy_0_tuple_2, get_copy_1_10, get_copy_1_3, get_copy_1_4, get_copy_1_7, get_copy_1_8, get_copy_1_9,
    get_copy_1_tuple, get_copy_1_tuple_2, get_copy_2, get_copy_2_2, get_copy_2_3, get_copy_2_tuple, get_copy_3,
    get_copy_3_2, get_copy_4, get_copy_aggregate_of_impl, get_copy_arbitrary_impl_0, get_copy_arbitrary_impl_1,
    get_copy_array, get_copy_list_0, get_copy_list_1, get_copy_list_tuple, get_copy_sequence_container_of_impl_0,
    get_copy_sequence_container_of_impl_1, get_copy_tuple, get_copy_tuple_5, get_copy_vector, tuple, tuple_13,
    tuple_1_3, tuple_1_4, tuple_4,
};
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::in_place_index_t;
use crate::lib::variant::{
    AccessBase, CopyAssignmentCopyableAny, CopyAssignmentElementOfImplCorpusType,
    CopyAssignmentElementOfImplCorpusTypeTuple, CopyConstructorElementOfImplCorpusType, CopyConstructorStringTuple,
    DestroyClosure, GenericConstructClosure, GetAlt, GetAltVariant, TraitsElementOfImplCorpusType, TraitsString,
    UnionAvailable, UnionElementOfImplCorpusTypeI32, UnionElementOfImplCorpusTypeU32, UnionFlag, UnionI8,
    ValuelessByException, VariantCopyableAny, VariantElementOfImplCorpusType, VariantI8TupleU8, VariantVariant,
    VisitAlt, VisitAltAt, VisitationBase, __copy_assignment, __copy_assignment_2, __copy_constructor, __dtor, __impl,
    __move_constructor, __traits_2, __traits_4, __union, __union_1, __variant, get, get_2, variant, variant_2,
    variant_3,
};
use crate::lib::vector::vector;
use crate::src::base::flags::Flags;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::base::template_utils::{Get, GetOperation};
use crate::src::common::simd128::Simd128;
use crate::src::copies::lib::utility::{IN_PLACE_INDEX_0, IN_PLACE_INDEX_1, IN_PLACE_INDEX_2, IN_PLACE_INDEX_3};
use crate::src::copies::lib::vector::VectorBool;
use crate::src::heap::memory_pool::ConstructMove;
use crate::src::regexp::regexp_flags::Flag;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::value_type::{Nullability, ValueType};
use crate::test_::unittests::copies::lib::tuple::{
    TupleConstructorOfClosure, TupleConstructorOfClosureOneOfImpl, TupleCopyableAny, TupleCopyableAnyCopyableAny,
    TupleElementOfImplCorpusTypeCopyableAny, TupleElementOfImplCorpusTypeTuple, TupleElementOfImplCorpusTypeU8,
    TupleElementOfImplCorpusTypeVariantVariant, TupleFlagBitFlagCombinationOfImpl, TupleFnMapImpl,
    TupleI32SetAssociativeContainerOfImpl, TupleI8, TupleI8InRangeImpl, TupleNumTypeAggregateOfImpl,
    TupleNumTypeVariant, TupleRecursionGroup, TupleSimd128Domain, TupleStringArbitraryImplValue,
    TupleStringBasicStringCopyableAny, TupleStringBasicStringI8, TupleStringMap, TupleSubTypeSequenceContainerOfImpl,
    TupleU8ArbitraryImpl, TupleU8ElementOfImplCorpusType, TupleU8Tuple, TupleValueDomain, TupleValueTypeElementOfImpl,
    TupleVariant, TupleWasmOpcodeElementOfImplFloat32, get_copy_bool_0_element_of_impl_corpus_type,
    get_copy_bool_1_element_of_impl_corpus_type, get_copy_bool_arbitrary_impl_0, get_copy_bool_arbitrary_impl_1,
    get_copy_bool_element_of_impl_0, get_copy_bool_element_of_impl_1,
    get_copy_constructor_of_closure_0_constructor_of_closure, get_copy_constructor_of_closure_0_num_type,
    get_copy_constructor_of_closure_1_constructor_of_closure, get_copy_constructor_of_closure_1_num_type,
    get_copy_copyable_any_copyable_any_0, get_copy_copyable_any_copyable_any_1,
    get_copy_copyable_any_element_of_impl_corpus_type_0, get_copy_copyable_any_element_of_impl_corpus_type_1,
    get_copy_copyable_any_string_0, get_copy_copyable_any_string_1, get_copy_edge_kind_0, get_copy_edge_kind_1,
    get_copy_element_of_impl_corpus_type_0_u8, get_copy_element_of_impl_corpus_type_0_variant,
    get_copy_element_of_impl_corpus_type_1_u8, get_copy_element_of_impl_corpus_type_1_variant,
    get_copy_float32_domain_0, get_copy_float32_domain_1, get_copy_i32_set_0, get_copy_i32_set_1,
    get_copy_i8_element_of_impl_1, get_copy_recursion_group_0, get_copy_recursion_group_1, get_copy_simd128_0,
    get_copy_simd128_1, get_copy_u8_0, get_copy_u8_1, get_copy_value_0, get_copy_value_1, get_copy_value_type,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::AggregateOfImplU8InRangeImplU8;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImplGenericKind, ElementOfImplWasmOpcode,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImplConstructorOfClosure, OneOfImplFlag, OneOfImplI32, OneOfImplI8, OneOfImplU32,
};
use crate::test_::unittests::regexp::regexp_fuzzer::ArbitraryBytesClosure;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{FuzzBinopOp, FuzzExtMulPairwiseTree};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{Module, ValType};
use crate::third_party::fuzztest::src::fuzztest::domain_core;
use crate::third_party::fuzztest::src::fuzztest::internal::meta;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::{
    aggregate_of_impl, container_of_impl, domain_base, domain_type_erasure, one_of_impl,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplConstructorOfClosure, AggregateOfImplDriverActionSpec, AggregateOfImplFieldType,
    AggregateOfImplI32ArbitraryImpl, AggregateOfImplRecursionGroup, AggregateOfImplSimd128,
    AggregateOfImplSimd128DomainSimd128, AggregateOfImplSimd128DomainSimd128Domain, AggregateOfImplStringValue,
    AggregateOfImplSubType, AggregateOfImplU8ArbitraryImpl, AggregateOfImplValType, AggregateOfImplYes,
    AggregateOfImpl_2, ConstructBool, GetI32, GetI32Array, NewWith2U, NewWith2UCopyableAny, NewWithP, NewWithU,
    SerializeWithDomainTupleModuleGraphSpec,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImpl, ArbitraryImplBool, ArbitraryImplString,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImpl, ContainerOfImplBase, ContainerOfImplBaseConstructorOfClosure,
    ContainerOfImplBaseDriverActionSpec, ContainerOfImplBaseEdgeSpec, ContainerOfImplBaseI32Allocator,
    ContainerOfImplBaseI8CharTraits, ContainerOfImplBaseModule, ContainerOfImplBaseOpKind, ContainerOfImplBaseSubType,
    ContainerOfImplBaseSyntheticModuleKind, ContainerOfImplBaseU8, ContainerOfImplBaseU8InRangeImpl,
    SequenceContainerOfImpl, SequenceContainerOfImplArbitraryBytesClosureU8,
    SequenceContainerOfImplArbitraryBytesClosureU8OneOfImpl, SequenceContainerOfImplConstructorOfClosureSubType,
    SequenceContainerOfImplConstructorOfClosureValType, SequenceContainerOfImplDriverActionSpec,
    SequenceContainerOfImplEdgeSpec, SequenceContainerOfImplFieldType, SequenceContainerOfImplModule,
    SequenceContainerOfImplRecursionGroup, SequenceContainerOfImplSourceModuleSpec, SequenceContainerOfImplStmtSpec,
    SequenceContainerOfImplSyntheticModuleKind, SequenceContainerOfImplU8, SequenceContainerOfImplValue, ToCorpus,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase, DomainBaseBoolArbitraryImpl, DomainBaseI32InRangeImpl, DomainBaseU8ArbitraryImpl,
    DomainBaseU8InRangeImpl,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::FilterImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::{ASTNode, InGrammarImpl};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImpl, MapImplI32, MapImplNumType, MapImplNumTypeVariant, MapImplSharedFlag, MapImplStringMap, MapImplValue,
    MapImplValueVector, MapImplWasmOpcode, ReversibleMapImplArbitraryFloat32Closure,
    ReversibleMapImplArbitrarySimdClosure, SerializeWithDomainTuple, SerializeWithDomainTupleI32,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::Index;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::variant_of_impl::{
    VariantOfImplFunctionType, VariantOfImplGenericKind, VariantOfImplNumType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{
    CallWith11I, CallWith12I, CallWith12I_2, CallWith2I, CallWith3I, CallWith3I_2, CallWith3I_3, CallWith4I,
    CallWith8I, CallWithI, CallWithI_2, CallWithIs, CallWithIsAnd10Is, CallWithIsAnd3Is, CallWithIsAnd7Is,
    CallWithIsAndIs, Call_10, Call_2, Call_3, Call_4, Call_5, Call_6, Call_7, Call_8, Call_9, SwitchClosure,
    apply_index_12_2, apply_index_parse_with_domain_tuple_closure_1, apply_index_parse_with_domain_tuple_closure_1_2,
    apply_index_parse_with_domain_tuple_closure_1_3, apply_index_parse_with_domain_tuple_closure_1_4,
    apply_index_parse_with_domain_tuple_closure_1_5, apply_index_parse_with_domain_tuple_closure_2,
    apply_index_parse_with_domain_tuple_closure_3, apply_index_serialize_with_domain_tuple_closure_1,
    apply_index_serialize_with_domain_tuple_closure_1_10, apply_index_serialize_with_domain_tuple_closure_1_11,
    apply_index_serialize_with_domain_tuple_closure_1_12, apply_index_serialize_with_domain_tuple_closure_1_13,
    apply_index_serialize_with_domain_tuple_closure_1_2, apply_index_serialize_with_domain_tuple_closure_1_3,
    apply_index_serialize_with_domain_tuple_closure_1_4, apply_index_serialize_with_domain_tuple_closure_1_5,
    apply_index_serialize_with_domain_tuple_closure_1_6, apply_index_serialize_with_domain_tuple_closure_1_7,
    apply_index_serialize_with_domain_tuple_closure_1_8, apply_index_serialize_with_domain_tuple_closure_1_9,
    apply_index_serialize_with_domain_tuple_closure_3, apply_index_serialize_with_domain_tuple_closure_3_2,
    apply_index_serialize_with_domain_tuple_closure_3_3, apply_index_serialize_with_domain_tuple_closure_3_4,
    apply_index_serialize_with_domain_tuple_closure_3_5, apply_index_serialize_with_domain_tuple_closure_3_6,
    apply_index_serialize_with_domain_tuple_closure_3_7, apply_index_serialize_with_domain_tuple_closure_3_8,
    apply_index_serialize_with_domain_tuple_closure_3_9, switch, switch_2, switch_3,
};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::{IRObject, New};
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    ContainerDictionary, DictionaryEntry,
};

// Helper serialization functions for common patterns: optional/variant/tuple.

pub unsafe fn serialize_with_domain_variant<T: Copy, U: Copy, const N: usize>(
    ret: *mut IRObject,
    domains: *const T,
    v: *const U,
) where
    U: Index,
    SwitchClosure<N, SerializeWithDomainVariantClosure<T, U>>:
        ApplyIndex<*const Option<unsafe fn(*mut SerializeWithDomainVariantClosure<T, U>)>, N, (), (), (), (), ()>,
{
    *ret = IRObject::new();
    let _obj = rt::guard(ret);
    let subs = IRObject::mutable_subs(ret);
    {
        rt::temp!(t, IRObject);
        IRObject::from_corpus::<usize>(t.p(), <U as Index>::index(v));
        vector::<IRObject, allocator<IRObject>>::push_back_move_2(subs, t.live());
    }
    switch::<SerializeWithDomainVariantClosure<T, U>, N>(
        <U as Index>::index(v),
        SerializeWithDomainVariantClosure::<T, U> { subs, domains, v },
    );
    core::mem::forget(_obj);
}

pub unsafe fn serialize_with_domain_variant_2<T: Copy, U: Copy, V: Copy, W: Copy>(
    ret: *mut IRObject,
    domains: *const T,
    v: *const variant_2<__traits_2<U, V>, W>,
) where
    SwitchClosure<2, SerializeWithDomainVariantClosure<T, variant_2<__traits_2<U, V>, W>>>: CallWithI<
            *const Option<unsafe fn(*mut SerializeWithDomainVariantClosure<T, variant_2<__traits_2<U, V>, W>>)>,
            (),
            (),
            (),
            (),
            (),
        >,
{
    *ret = IRObject::new();
    let _obj = rt::guard(ret);
    let subs = IRObject::mutable_subs(ret);
    {
        rt::temp!(t, IRObject);
        IRObject::from_corpus::<usize>(t.p(), (*v).index());
        vector::<IRObject, allocator<IRObject>>::push_back_move_2(subs, t.live());
    }
    switch::<SerializeWithDomainVariantClosure<T, variant_2<__traits_2<U, V>, W>>, 2>(
        (*v).index(),
        SerializeWithDomainVariantClosure::<T, variant_2<__traits_2<U, V>, W>> { subs, domains, v },
    );
    core::mem::forget(_obj);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainVariantClosure<T, U> {
    pub subs: *mut vector<IRObject, allocator<IRObject>>,
    pub domains: *const T,
    pub v: *const U,
}

impl SerializeWithDomainVariantClosure<TupleValueDomainDomain, VariantCopyableAny> {
    #[inline]
    pub unsafe fn call_usize<const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        *const TupleValueDomainDomain:
            Get<*const Domain<Value>, N, Domain<Value>, Domain<Value>, Domain<Value>, Domain<Value>, 0>,
        AccessBase: GetAlt<CopyAssignmentCopyableAny, N, CopyableAny, *const __impl<CopyAssignmentCopyableAny>>,
    {
        {
            rt::temp!(t, IRObject);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                Domain::<Value>::serialize_corpus_2(
                    t.p(),
                    <*const TupleValueDomainDomain as Get<
                        *const Domain<Value>,
                        N,
                        Domain<Value>,
                        Domain<Value>,
                        Domain<Value>,
                        Domain<Value>,
                        0,
                    >>::get((*this).domains),
                    get::<VariantCopyableAny, CopyableAny, N>((*this).v),
                );
                t.live()
            });
        }
    }
}

impl<Domain0: Copy, Domain1: Copy, Domain2: Copy, T: Copy>
    SerializeWithDomainVariantClosure<tuple<Domain0, Domain1, Domain2>, T>
{
    #[inline]
    pub unsafe fn call_usize_4<U: Copy>(this: *const Self, i: integral_constant<usize>)
    where
        Domain0: container_of_impl::SerializeCorpus<U>,
        T: Index + ValuelessByException,
        __variant: GetAltVariant<T, 0, U, *const T>,
    {
        {
            rt::temp!(t, IRObject);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                <Domain0 as container_of_impl::SerializeCorpus<U>>::serialize_corpus(
                    t.p(),
                    get_copy_0_tuple_2::<Domain0, Domain1, Domain2>((*this).domains),
                    get::<T, U, 0>((*this).v),
                );
                t.live()
            });
        }
    }

    #[inline]
    pub unsafe fn call_usize_5<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        Domain1: SerializeCorpusCopyableAny<TupleList<list<U, allocator<U>>>, V, W, X, Y, Z, T2>,
        T: Index + ValuelessByException,
        __variant: GetAltVariant<T, 1, TupleList<list<U, allocator<U>>>, *const T>,
    {
        {
            rt::temp!(t, IRObject);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                <Domain1 as SerializeCorpusCopyableAny<TupleList<list<U, allocator<U>>>, V, W, X, Y, Z, T2>>::serialize_corpus(t.p(), get_copy_1_tuple_2::<Domain0, Domain1, Domain2>((*this).domains), get::<T, TupleList<list<U, allocator<U>>>, 1>((*this).v));
                t.live()
            });
        }
    }

    #[inline]
    pub unsafe fn call_usize_3<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, const N: usize>(
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        Domain2: SerializeCorpusCopyableAny<U, V, W, X, Y, Z, T2>,
        T: Index + ValuelessByException,
        __variant: GetAltVariant<T, 2, U, *const T>,
    {
        {
            rt::temp!(t, IRObject);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                <Domain2 as SerializeCorpusCopyableAny<U, V, W, X, Y, Z, T2>>::serialize_corpus(
                    t.p(),
                    get_copy_2_3::<Domain0, Domain1, Domain2, N>((*this).domains),
                    get::<T, U, 2>((*this).v),
                );
                t.live()
            });
        }
    }
}

impl<T: Copy, U: Copy> SerializeWithDomainVariantClosure<T, U> {
    #[inline]
    pub unsafe fn call<V: Copy, W: Copy, const N: usize, Domain0: Copy, Domain1: Copy>(
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        V: container_of_impl::SerializeCorpus<W>,
        *const T: one_of_impl::Get<V, N, Domain0, Domain1>,
        U: Index + ValuelessByException,
        __variant: GetAltVariant<U, N, W, *const U>,
    {
        {
            rt::temp!(t, IRObject);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                <V as container_of_impl::SerializeCorpus<W>>::serialize_corpus(
                    t.p(),
                    <*const T as one_of_impl::Get<V, N, Domain0, Domain1>>::get((*this).domains),
                    get::<U, W, N>((*this).v),
                );
                t.live()
            });
        }
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> SerializeWithDomainVariantClosure<T, variant_2<__traits_2<U, V>, W>> {
    #[inline]
    pub unsafe fn call_usize<X: Copy, Y: Copy, const N: usize, Domain0: Copy, Domain1: Copy>(
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        IRObject: New<Y>,
        *const T: GetI32<X, N, Domain0, Domain1>,
        AccessBase: GetAlt<
                __copy_assignment_2<__traits_2<U, V>, W>,
                N,
                Y,
                *const __impl<__copy_assignment_2<__traits_2<U, V>, W>>,
            >,
    {
        {
            rt::temp!(t, IRObject);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                DomainBase::<X, Y, Y, vector<Y, allocator<Y>>, vector<Y, allocator<Y>>>::serialize_corpus(
                    t.p(),
                    <*const T as GetI32<X, N, Domain0, Domain1>>::get((*this).domains)
                        as *const DomainBase<X, Y, Y, vector<Y, allocator<Y>>, vector<Y, allocator<Y>>>,
                    *get_2::<__traits_2<U, V>, W, Y, N>((*this).v),
                );
                t.live()
            });
        }
    }

    #[inline]
    pub unsafe fn call_usize_2<X: Copy, const N: usize, Domain0: Copy, Domain1: Copy>(
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        X: SerializeCorpusElementOfImplCorpusType,
        *const T: GetI32<X, N, Domain0, Domain1>,
        AccessBase: GetAlt<
                __copy_assignment_2<__traits_2<U, V>, W>,
                N,
                ElementOfImplCorpusType,
                *const __impl<__copy_assignment_2<__traits_2<U, V>, W>>,
            >,
    {
        {
            rt::temp!(t, IRObject);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                <X as SerializeCorpusElementOfImplCorpusType>::serialize_corpus(
                    t.p(),
                    <*const T as GetI32<X, N, Domain0, Domain1>>::get((*this).domains),
                    *get_2::<__traits_2<U, V>, W, ElementOfImplCorpusType, N>((*this).v),
                );
                t.live()
            });
        }
    }
}

impl<T: Copy>
    SerializeWithDomainVariantClosure<
        tuple_4<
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
        >,
        variant<
            __traits_4<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                UnionAvailable<
                    __union_1<
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    0,
                >,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn call_usize_2(this: *const Self, i: integral_constant<usize>) {
        {
            rt::temp!(t, IRObject);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                <ElementOfImpl<vector<T, allocator<T>>>>::serialize_corpus(
                    t.p(),
                    get_copy_0_4::<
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
                    >((*this).domains),
                    *get::<
                        variant<
                            __traits_4<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            __copy_constructor<
                                __traits_4<
                                    ElementOfImplCorpusType,
                                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                                    list<TupleI8, allocator<TupleI8>>,
                                    vector<T, allocator<T>>,
                                >,
                                UnionAvailable<
                                    __union_1<
                                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                                        list<TupleI8, allocator<TupleI8>>,
                                        vector<T, allocator<T>>,
                                    >,
                                    0,
                                >,
                            >,
                        >,
                        ElementOfImplCorpusType,
                        0,
                    >((*this).v),
                );
                t.live()
            });
        }
    }

    #[inline]
    pub unsafe fn call_usize<U: Copy, V: Copy, W: Copy, X: Copy, const N: usize, const M: usize>(
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        ContainerOfImplBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>,
            vector<T, allocator<T>>,
            U,
            V,
            W,
            X,
        >: SerializeCorpus<V>,
        *const tuple_4<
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
        >: Get<
                *const SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>,
                N,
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
                M,
            >,
        AccessBase: GetAlt<
                __copy_assignment<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        UnionAvailable<
                            __union_1<
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            0,
                        >,
                    >,
                >,
                N,
                V,
                *const __impl<
                    __copy_assignment<
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits_4<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            UnionAvailable<
                                __union_1<
                                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                                    list<TupleI8, allocator<TupleI8>>,
                                    vector<T, allocator<T>>,
                                >,
                                0,
                            >,
                        >,
                    >,
                >,
            >,
    {
        {
            rt::temp!(t, IRObject);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                <ContainerOfImplBase<
                    SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>,
                    vector<T, allocator<T>>,
                    U,
                    V,
                    W,
                    X,
                > as SerializeCorpus<V>>::serialize_corpus(
                    t.p(),
                    <*const tuple_4<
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
                    > as Get<
                        *const SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>,
                        N,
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
                        M,
                    >>::get((*this).domains)
                        as *const ContainerOfImplBase<
                            SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>,
                            vector<T, allocator<T>>,
                            U,
                            V,
                            W,
                            X,
                        >,
                    get::<
                        variant<
                            __traits_4<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            __copy_constructor<
                                __traits_4<
                                    ElementOfImplCorpusType,
                                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                                    list<TupleI8, allocator<TupleI8>>,
                                    vector<T, allocator<T>>,
                                >,
                                UnionAvailable<
                                    __union_1<
                                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                                        list<TupleI8, allocator<TupleI8>>,
                                        vector<T, allocator<T>>,
                                    >,
                                    0,
                                >,
                            >,
                        >,
                        V,
                        N,
                    >((*this).v),
                );
                t.live()
            });
        }
    }
}

impl SerializeWithDomainVariantClosure<TupleU8ElementOfImpl, VariantI8TupleU8> {
    #[inline]
    pub unsafe fn call_u8(this: *const Self, i: integral_constant<usize>) {
        {
            rt::temp!(t, IRObject);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                ContainerOfImplBaseU8::serialize_corpus_u8(
                    t.p(),
                    get_copy_2::<
                        ElementOfImpl<vector<u8, allocator<u8>>>,
                        SequenceContainerOfImplArbitraryBytesClosureU8OneOfImpl,
                        SequenceContainerOfImplArbitraryBytesClosureU8,
                        SequenceContainerOfImplU8,
                        SequenceContainerOfImplU8,
                        3,
                        920,
                    >((*this).domains) as *const ContainerOfImplBaseU8,
                    get::<VariantI8TupleU8, vector<u8, allocator<u8>>, 3>((*this).v),
                );
                t.live()
            });
        }
    }
}

impl
    SerializeWithDomainVariantClosure<
        TupleFuzzExtMulPairwiseTree,
        variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
    >
{
    #[inline]
    pub unsafe fn call_fuzz_ext_mul_pairwise_tree(this: *const Self, i: integral_constant<usize>) {
        {
            rt::temp!(t, IRObject);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                <ElementOfImpl<FuzzExtMulPairwiseTree>>::serialize_corpus(
                    t.p(),
                    get_copy_0_tuple_2::<
                        ElementOfImpl<FuzzExtMulPairwiseTree>,
                        ElementOfImpl<FuzzExtMulPairwiseTree>,
                        MapImplWasmOpcode,
                    >((*this).domains),
                    *get::<
                        variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
                        ElementOfImplCorpusType,
                        0,
                    >((*this).v),
                );
                t.live()
            });
        }
    }

    #[inline]
    pub unsafe fn call_fuzz_ext_mul_pairwise_tree_2(this: *const Self, i: integral_constant<usize>) {
        {
            rt::temp!(t, IRObject);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                <ElementOfImpl<FuzzExtMulPairwiseTree>>::serialize_corpus(
                    t.p(),
                    get_copy_1_tuple_2::<
                        ElementOfImpl<FuzzExtMulPairwiseTree>,
                        ElementOfImpl<FuzzExtMulPairwiseTree>,
                        MapImplWasmOpcode,
                    >((*this).domains),
                    *get::<
                        variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
                        ElementOfImplCorpusType,
                        1,
                    >((*this).v),
                );
                t.live()
            });
        }
    }
}

pub trait SerializeCorpusCopyableAny<T, U, V, W, X, Y, Z>: Sized {
    unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const T);
}

pub trait SerializeCorpus<T>: Sized {
    unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const T);
}

pub trait SerializeCorpusElementOfImplCorpusType: Sized {
    unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: ElementOfImplCorpusType);
}

pub type SerializeWithDomainVariantClosureU32 = SerializeWithDomainVariantClosure<
    TupleElementOfImplU32<ElementOfImpl<u32>>,
    variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
>;

pub type SerializeWithDomainVariantClosureGenericKind = SerializeWithDomainVariantClosure<
    TupleElementOfImplU32<ElementOfImplGenericKind>,
    variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
>;

pub type SerializeWithDomainVariantClosureI8 =
    SerializeWithDomainVariantClosure<TupleI8InRangeImpl, variant_2<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>>;

pub type SerializeWithDomainVariantClosureValue = SerializeWithDomainVariantClosure<
    tuple<Domain<Value>, MapImplValueVector, MapImplStringMap>,
    variant<TraitsString, CopyConstructorStringTuple>,
>;

pub type SerializeWithDomainVariantClosureFlag =
    SerializeWithDomainVariantClosure<TupleFlagBitFlagCombinationOfImpl, variant_2<__traits_2<Flag, Flag>, UnionFlag>>;

pub type SerializeWithDomainVariantClosureFunctionType = SerializeWithDomainVariantClosure<
    tuple<AggregateOfImplValType, AggregateOfImplFieldType, AggregateOfImplYes>,
    VariantElementOfImplCorpusType,
>;

pub type SerializeWithDomainVariantClosureI32 = SerializeWithDomainVariantClosure<
    TupleElementOfImplArbitraryImpl<ElementOfImpl<i32>, ArbitraryImpl<i32>>,
    variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
>;

impl<const N: usize> Call_7<(), (), (), N, 0, (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), ()>
    for SerializeWithDomainVariantClosure<TupleValueDomainDomain, VariantCopyableAny>
where
    *const TupleValueDomainDomain:
        Get<*const Domain<Value>, N, Domain<Value>, Domain<Value>, Domain<Value>, Domain<Value>, 0>,
    AccessBase: GetAlt<CopyAssignmentCopyableAny, N, CopyableAny, *const __impl<CopyAssignmentCopyableAny>>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        SerializeWithDomainVariantClosure::<TupleValueDomainDomain, VariantCopyableAny>::call_usize::<N>(this, i)
    }
}

impl<
    Domain0: Copy,
    Domain1: Copy,
    Domain2: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    const N: usize,
> Call_6<U, V, W, X, 0, Y, Z, T2, N> for SerializeWithDomainVariantClosure<tuple<Domain0, Domain1, Domain2>, T>
where
    Domain2: SerializeCorpusCopyableAny<U, V, W, X, Y, Z, T2>,
    T: Index + ValuelessByException,
    __variant: GetAltVariant<T, 2, U, *const T>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        SerializeWithDomainVariantClosure::<tuple<Domain0, Domain1, Domain2>, T>::call_usize_3::<U, V, W, X, Y, Z, T2, N>(
            this, i,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, const N: usize, Domain0: Copy, Domain1: Copy>
    Call_4<X, Y, Domain0, Domain1, 0, (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), N>
    for SerializeWithDomainVariantClosure<T, variant_2<__traits_2<U, V>, W>>
where
    IRObject: New<Y>,
    *const T: GetI32<X, N, Domain0, Domain1>,
    AccessBase:
        GetAlt<__copy_assignment_2<__traits_2<U, V>, W>, N, Y, *const __impl<__copy_assignment_2<__traits_2<U, V>, W>>>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        SerializeWithDomainVariantClosure::<T, variant_2<__traits_2<U, V>, W>>::call_usize::<X, Y, N, Domain0, Domain1>(
            this, i,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, const N: usize, const M: usize>
    Call_7<U, V, W, N, M, X, (), (), (), (), (), (), (), (), (), (), (), (), (), (), ()>
    for SerializeWithDomainVariantClosure<
        tuple_4<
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
        >,
        variant<
            __traits_4<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                UnionAvailable<
                    __union_1<
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    0,
                >,
            >,
        >,
    >
where
    ContainerOfImplBase<
        SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>,
        vector<T, allocator<T>>,
        U,
        V,
        W,
        X,
    >: SerializeCorpus<V>,
    *const tuple_4<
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
    >: Get<
            *const SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>,
            N,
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
            M,
        >,
    AccessBase: GetAlt<
            __copy_assignment<
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    UnionAvailable<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        0,
                    >,
                >,
            >,
            N,
            V,
            *const __impl<
                __copy_assignment<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        UnionAvailable<
                            __union_1<
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            0,
                        >,
                    >,
                >,
            >,
        >,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        SerializeWithDomainVariantClosure::<
            tuple_4<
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
            >,
            variant<
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    UnionAvailable<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        0,
                    >,
                >,
            >,
        >::call_usize::<U, V, W, X, N, M>(this, i)
    }
}

pub unsafe fn parse_with_domain_variant_2<T: Copy, U: Copy, const N: usize>(
    ret: *mut optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>,
    domains: *const U,
    obj: *const IRObject,
) where
    SwitchClosure<N, ParseWithDomainVariantClosure<U>>: ApplyIndex<
            *const Option<
                unsafe fn(
                    *mut optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>,
                    *mut ParseWithDomainVariantClosure<U>,
                ),
            >,
            N,
            (),
            (),
            (),
            (),
            (),
        >,
{
    let mut subs = IRObject::subs(obj);
    if !optional::<Span<IRObject>>::to_bool_2(&raw const subs)
        || (*optional::<Span<IRObject>>::arrow_mut(&raw mut subs)).size() != 2
    {
        *ret = optional_2::<T, __optional_move_base<T, __optional_destruct_base<T>>>::from_nullopt_t(NULLOPT);
        return;
    }
    let mut alternative =
        IRObject::get_scalar_usize((*optional::<Span<IRObject>>::deref_mut_2(&raw mut subs)).index(0));
    if !alternative.to_bool() || *optional::<usize>::deref_mut(&raw mut alternative) >= N {
        *ret = optional_2::<T, __optional_move_base<T, __optional_destruct_base<T>>>::from_nullopt_t(NULLOPT);
        return;
    }
    switch_2::<optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>, ParseWithDomainVariantClosure<U>, N>(
        ret,
        *optional::<usize>::deref_mut(&raw mut alternative),
        ParseWithDomainVariantClosure::<U> { domains, subs: &raw mut subs },
    );
}

pub unsafe fn parse_with_domain_variant<T: Copy, U: Copy, const N: usize>(domains: *const T, obj: *const IRObject) -> U
where
    U: NewWithZone<nullopt_t, (), false, (), (), false>,
    SwitchClosure<N, ParseWithDomainVariantClosure<T>>:
        ApplyIndex<*const Option<unsafe fn(*mut ParseWithDomainVariantClosure<T>) -> U>, N, (), (), (), (), ()>,
{
    let mut subs = IRObject::subs(obj);
    if !optional::<Span<IRObject>>::to_bool_2(&raw const subs)
        || (*optional::<Span<IRObject>>::arrow_mut(&raw mut subs)).size() != 2
    {
        return <U as NewWithZone<nullopt_t, (), false, (), (), false>>::new(NULLOPT);
    }
    let mut alternative =
        IRObject::get_scalar_usize((*optional::<Span<IRObject>>::deref_mut_2(&raw mut subs)).index(0));
    if !alternative.to_bool() || *optional::<usize>::deref_mut(&raw mut alternative) >= N {
        return <U as NewWithZone<nullopt_t, (), false, (), (), false>>::new(NULLOPT);
    }
    switch_3::<ParseWithDomainVariantClosure<T>, U, N>(
        *optional::<usize>::deref_mut(&raw mut alternative),
        ParseWithDomainVariantClosure::<T> { domains, subs: &raw mut subs },
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainVariantClosure<T> {
    pub domains: *const T,
    pub subs: *mut optional<Span<IRObject>>,
}

impl ParseWithDomainVariantClosure<TupleValueDomainDomain> {
    #[inline]
    pub unsafe fn call_value(ret: *mut OptionalCopyableAnyVariant, this: *const Self, i: integral_constant<usize>) {
        let mut inner_corpus = rt::room!(OptionalCopyableAny);
        Domain::<Value>::parse_corpus_2(
            &raw mut inner_corpus,
            get_copy_0_3::<Domain<Value>, Domain<Value>, Domain<Value>, Domain<Value>>((*this).domains),
            (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !OptionalCopyableAny::to_bool(&raw const inner_corpus) {
            *ret = OptionalCopyableAnyVariant::from_nullopt_t(NULLOPT);
            return;
        }
        OptionalCopyableAnyVariant::construct_from_v(
            ret,
            &mut rt::scoped(VariantCopyableAny::with_in_place_index_t::<*mut CopyableAny, CopyableAny>(
                IN_PLACE_INDEX_0,
                OptionalCopyableAny::deref_move(&raw mut inner_corpus),
            ))
            .0,
        );
    }

    #[inline]
    pub unsafe fn call_value_2(ret: *mut OptionalCopyableAnyVariant, this: *const Self, i: integral_constant<usize>) {
        let mut inner_corpus = rt::room!(OptionalCopyableAny);
        Domain::<Value>::parse_corpus_2(
            &raw mut inner_corpus,
            get_copy_1_3::<Domain<Value>, Domain<Value>, Domain<Value>, Domain<Value>>((*this).domains),
            (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !OptionalCopyableAny::to_bool(&raw const inner_corpus) {
            *ret = OptionalCopyableAnyVariant::from_nullopt_t(NULLOPT);
            return;
        }
        OptionalCopyableAnyVariant::construct_from_v(
            ret,
            &mut rt::scoped(VariantCopyableAny::with_in_place_index_t_1::<*mut CopyableAny, CopyableAny>(
                IN_PLACE_INDEX_1,
                OptionalCopyableAny::deref_move(&raw mut inner_corpus),
            ))
            .0,
        );
    }

    #[inline]
    pub unsafe fn call_value_3(ret: *mut OptionalCopyableAnyVariant, this: *const Self, i: integral_constant<usize>) {
        let mut inner_corpus = rt::room!(OptionalCopyableAny);
        Domain::<Value>::parse_corpus_2(
            &raw mut inner_corpus,
            get_copy_2_tuple::<Domain<Value>, Domain<Value>, Domain<Value>, Domain<Value>>((*this).domains),
            (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !OptionalCopyableAny::to_bool(&raw const inner_corpus) {
            *ret = OptionalCopyableAnyVariant::from_nullopt_t(NULLOPT);
            return;
        }
        OptionalCopyableAnyVariant::construct_from_v(
            ret,
            &mut rt::scoped(VariantCopyableAny::with_in_place_index_t_2::<CopyableAny>(
                IN_PLACE_INDEX_2,
                OptionalCopyableAny::deref_move(&raw mut inner_corpus),
            ))
            .0,
        );
    }

    #[inline]
    pub unsafe fn call_value_4(ret: *mut OptionalCopyableAnyVariant, this: *const Self, i: integral_constant<usize>) {
        let mut inner_corpus = rt::room!(OptionalCopyableAny);
        Domain::<Value>::parse_corpus_2(
            &raw mut inner_corpus,
            get_copy_3_2::<Domain<Value>, Domain<Value>, Domain<Value>, Domain<Value>>((*this).domains),
            (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !OptionalCopyableAny::to_bool(&raw const inner_corpus) {
            *ret = OptionalCopyableAnyVariant::from_nullopt_t(NULLOPT);
            return;
        }
        OptionalCopyableAnyVariant::construct_from_v(
            ret,
            &mut rt::scoped(VariantCopyableAny::with_in_place_index_t_3(
                IN_PLACE_INDEX_3,
                OptionalCopyableAny::deref_move(&raw mut inner_corpus),
            ))
            .0,
        );
    }
}

impl ParseWithDomainVariantClosureValue {
    #[inline]
    pub unsafe fn call_fn(
        ret: *mut optional_2<variant<TraitsString, CopyConstructorStringTuple>, OptionalMoveBaseCopyableAnyVariant>,
        this: *const Self,
        i: integral_constant<usize>,
    ) {
        let mut inner_corpus = rt::room!(OptionalCopyableAny);
        Domain::<Value>::parse_corpus_2(
            &raw mut inner_corpus,
            get_copy_0_tuple_2::<Domain<Value>, MapImplValueVector, MapImplStringMap>((*this).domains),
            (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !OptionalCopyableAny::to_bool(&raw const inner_corpus) {
            *ret = optional_2::<variant<TraitsString, CopyConstructorStringTuple>, OptionalMoveBaseCopyableAnyVariant>::from_nullopt_t(NULLOPT);
            return;
        }
        optional_2::<variant<TraitsString, CopyConstructorStringTuple>, OptionalMoveBaseCopyableAnyVariant>::construct_from_v(ret, &mut rt::scoped(variant::<TraitsString, CopyConstructorStringTuple>::with_in_place_index_t_0(IN_PLACE_INDEX_0, OptionalCopyableAny::deref_move(&raw mut inner_corpus))).0);
    }

    #[inline]
    pub unsafe fn call_fn_2(
        ret: *mut optional_2<variant<TraitsString, CopyConstructorStringTuple>, OptionalMoveBaseCopyableAnyVariant>,
        this: *const Self,
        i: integral_constant<usize>,
    ) {
        let mut inner_corpus = rt::room!(OptionalStringTupleList);
        MapImplStringMap::parse_corpus_ir_object_2::<AggregateOfImplStringValue>(
            &raw mut inner_corpus,
            get_copy_2_3::<Domain<Value>, MapImplValueVector, MapImplStringMap, 232>((*this).domains),
            (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !OptionalStringTupleList::to_bool(&raw const inner_corpus) {
            *ret = optional_2::<variant<TraitsString, CopyConstructorStringTuple>, OptionalMoveBaseCopyableAnyVariant>::from_nullopt_t(NULLOPT);
            return;
        }
        {
            rt::temp!(t, variant<TraitsString, CopyConstructorStringTuple>);
            variant::<TraitsString, CopyConstructorStringTuple>::construct_2::<
                TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
            >(t.p(), IN_PLACE_INDEX_2, OptionalStringTupleList::deref_move(&raw mut inner_corpus));
            optional_2::<variant<TraitsString, CopyConstructorStringTuple>, OptionalMoveBaseCopyableAnyVariant>::construct_from_v(ret, t.live());
        }
    }
}

impl<Domain0: Copy, Domain1: Copy, Domain2: Copy> ParseWithDomainVariantClosure<tuple<Domain0, Domain1, Domain2>> {
    #[inline]
    pub unsafe fn call_3<ReturnT: Copy, T: Copy, U: Copy>(
        ret: *mut optional_2<ReturnT, __optional_move_base<ReturnT, __optional_destruct_base<ReturnT>>>,
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        optional_2<
            TupleList<list<T, allocator<T>>>,
            __optional_move_base<
                TupleList<list<T, allocator<T>>>,
                __optional_destruct_base<TupleList<list<T, allocator<T>>>>,
            >,
        >: rt::Destroy,
        ReturnT: rt::Destroy
            + Construct<1, TupleList<list<T, allocator<T>>>>
            + ConstructMove<*mut ReturnT, 0, (), (), (), (), (), (), (), (), (), ()>,
        Domain1: domain_type_erasure::ParseCorpus<T, U>,
    {
        let mut inner_corpus = rt::room::<
            optional_2<
                TupleList<list<T, allocator<T>>>,
                __optional_move_base<
                    TupleList<list<T, allocator<T>>>,
                    __optional_destruct_base<TupleList<list<T, allocator<T>>>>,
                >,
            >,
        >();
        <Domain1 as domain_type_erasure::ParseCorpus<T, U>>::parse_corpus(
            &raw mut inner_corpus,
            get_copy_1_tuple_2::<Domain0, Domain1, Domain2>((*this).domains),
            (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !optional_2::<
            TupleList<list<T, allocator<T>>>,
            __optional_move_base<
                TupleList<list<T, allocator<T>>>,
                __optional_destruct_base<TupleList<list<T, allocator<T>>>>,
            >,
        >::to_bool(&raw const inner_corpus)
        {
            *ret =
                optional_2::<ReturnT, __optional_move_base<ReturnT, __optional_destruct_base<ReturnT>>>::from_nullopt_t(
                    NULLOPT,
                );
            return;
        }
        {
            rt::temp!(t, ReturnT);
            <ReturnT as Construct<1, TupleList<list<T, allocator<T>>>>>::construct(
                t.p(),
                IN_PLACE_INDEX_1,
                optional_2::<
                    TupleList<list<T, allocator<T>>>,
                    __optional_move_base<
                        TupleList<list<T, allocator<T>>>,
                        __optional_destruct_base<TupleList<list<T, allocator<T>>>>,
                    >,
                >::deref_move(&raw mut inner_corpus),
            );
            optional_2::<ReturnT, __optional_move_base<ReturnT, __optional_destruct_base<ReturnT>>>::construct_from_v(
                ret,
                t.live(),
            );
        }
    }
}

impl ParseWithDomainVariantClosure<tuple<AggregateOfImplValType, AggregateOfImplFieldType, AggregateOfImplYes>> {
    #[inline]
    pub unsafe fn call_array_type(
        ret: *mut OptionalElementOfImplCorpusTypeVariantVariant,
        this: *const Self,
        i: integral_constant<usize>,
    ) {
        let mut inner_corpus = rt::room!(OptionalElementOfImplCorpusTypeVariant_2);
        AggregateOfImplValType::parse_corpus::<
            SequenceContainerOfImplConstructorOfClosureValType,
            vector<ValType, allocator<ValType>>,
            MapImplNumTypeVariant,
        >(
            &raw mut inner_corpus,
            get_copy_0_tuple_2::<AggregateOfImplValType, AggregateOfImplFieldType, AggregateOfImplYes>((*this).domains),
            (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !OptionalElementOfImplCorpusTypeVariant_2::to_bool(&raw const inner_corpus) {
            *ret = OptionalElementOfImplCorpusTypeVariantVariant::from_nullopt_t(NULLOPT);
            return;
        }
        {
            rt::temp!(t, VariantElementOfImplCorpusType);
            VariantElementOfImplCorpusType::construct_0(
                t.p(),
                IN_PLACE_INDEX_0,
                OptionalElementOfImplCorpusTypeVariant_2::deref_move(&raw mut inner_corpus),
            );
            OptionalElementOfImplCorpusTypeVariantVariant::construct_from_v(ret, t.live());
        }
    }

    #[inline]
    pub unsafe fn call_array_type_2(
        ret: *mut OptionalElementOfImplCorpusTypeVariantVariant,
        this: *const Self,
        i: integral_constant<usize>,
    ) {
        let mut inner_corpus = AggregateOfImplYes::parse_corpus::<OptionalElementOfImplCorpusTypeVariant_4>(
            get_copy_2_3::<AggregateOfImplValType, AggregateOfImplFieldType, AggregateOfImplYes, 3256>((*this).domains),
            (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(1),
        );
        if !OptionalElementOfImplCorpusTypeVariantTuple::to_bool_3(&raw const inner_corpus) {
            *ret = OptionalElementOfImplCorpusTypeVariantVariant::from_nullopt_t(NULLOPT);
            return;
        }
        OptionalElementOfImplCorpusTypeVariantVariant::construct_from_v(
            ret,
            &mut rt::scoped(VariantElementOfImplCorpusType::new_in_place_index_t_2(
                IN_PLACE_INDEX_2,
                OptionalElementOfImplCorpusTypeVariantTuple::deref_move_3(&raw mut inner_corpus),
            ))
            .0,
        );
    }
}

impl ParseWithDomainVariantClosure<TupleNumTypeAggregateOfImpl> {
    #[inline]
    pub unsafe fn call_element_of_impl_corpus_type(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> optional_2<variant_3<8, CopyAssignmentElementOfImplCorpusType>, OptionalMoveBaseElementOfImplCorpusTypeVariant>
    {
        let mut inner_corpus = AggregateOfImpl_2::parse_corpus::<optional<usize>>(
            get_copy_constructor_of_closure_0_num_type((*this).domains),
            (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(1),
        );
        if !inner_corpus.to_bool_2() {
            return optional_2::<
                variant_3<8, CopyAssignmentElementOfImplCorpusType>,
                OptionalMoveBaseElementOfImplCorpusTypeVariant,
            >::from_nullopt_t(NULLOPT);
        }
        optional_2::<variant_3<8, CopyAssignmentElementOfImplCorpusType>, OptionalMoveBaseElementOfImplCorpusTypeVariant>::from_v_3(&mut variant_3::<8, CopyAssignmentElementOfImplCorpusType>::new_in_place_index_t::<tuple_1_4, tuple_1_4>(IN_PLACE_INDEX_0, *OptionalElementOfImplCorpusTypeTuple::deref_move_2(&raw mut inner_corpus)))
    }

    #[inline]
    pub unsafe fn call_element_of_impl_corpus_type_2(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> optional_2<variant_3<8, CopyAssignmentElementOfImplCorpusType>, OptionalMoveBaseElementOfImplCorpusTypeVariant>
    {
        let mut inner_corpus = MapImplSharedFlag::parse_corpus(
            get_copy_constructor_of_closure_1_num_type((*this).domains),
            (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(1),
        );
        if !OptionalElementOfImplCorpusTypeTuple_2::to_bool(&raw const inner_corpus) {
            return optional_2::<
                variant_3<8, CopyAssignmentElementOfImplCorpusType>,
                OptionalMoveBaseElementOfImplCorpusTypeVariant,
            >::from_nullopt_t(NULLOPT);
        }
        optional_2::<variant_3<8, CopyAssignmentElementOfImplCorpusType>, OptionalMoveBaseElementOfImplCorpusTypeVariant>::from_v_3(&mut variant_3::<8, CopyAssignmentElementOfImplCorpusType>::new_in_place_index_t_element_of_impl_corpus_type_variant(IN_PLACE_INDEX_1, OptionalElementOfImplCorpusTypeTuple_2::deref_move(&raw mut inner_corpus)))
    }
}

impl ParseWithDomainVariantClosure<TupleRecursionGroup> {
    #[inline]
    pub unsafe fn call_list(ret: *mut OptionalList, this: *const Self, i: integral_constant<usize>) {
        let mut inner_corpus = rt::room!(OptionalTupleList);
        AggregateOfImplSubType::parse_corpus::<(), (), ()>(
            &raw mut inner_corpus,
            get_copy_recursion_group_0((*this).domains),
            (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !OptionalTupleList::to_bool(&raw const inner_corpus) {
            *ret = OptionalList::from_nullopt_t(NULLOPT);
            return;
        }
        {
            rt::temp!(t, VariantVariant);
            VariantVariant::construct_0(t.p(), IN_PLACE_INDEX_0, OptionalTupleList::deref_move(&raw mut inner_corpus));
            OptionalList::construct_from_v(ret, t.live());
        }
    }

    #[inline]
    pub unsafe fn call_list_2(ret: *mut OptionalList, this: *const Self, i: integral_constant<usize>) {
        let mut inner_corpus = rt::room!(OptionalTupleList);
        AggregateOfImplSubType::parse_corpus::<(), (), ()>(
            &raw mut inner_corpus,
            get_copy_recursion_group_1((*this).domains),
            (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !OptionalTupleList::to_bool(&raw const inner_corpus) {
            *ret = OptionalList::from_nullopt_t(NULLOPT);
            return;
        }
        {
            rt::temp!(t, VariantVariant);
            VariantVariant::construct::<TupleVariant>(
                t.p(),
                IN_PLACE_INDEX_1,
                OptionalTupleList::deref_move(&raw mut inner_corpus),
            );
            OptionalList::construct_from_v(ret, t.live());
        }
    }
}

impl<T: Copy> ParseWithDomainVariantClosure<T> {
    #[inline]
    pub unsafe fn call_4<U: Copy, V: Copy, W: Copy, Domain0: Copy, Domain1: Copy>(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> optional<variant_2<__traits_2<U, V>, W>>
    where
        DomainBase<Domain0, U, U, vector<U, allocator<U>>, vector<U, allocator<U>>>: ParseCorpus<U>,
        *const T: GetI32<Domain0, 0, Domain0, Domain1>,
        W: NewWithIsolate<in_place_index_t<0>, U, U>,
    {
        let mut inner_corpus = <DomainBase<Domain0, U, U, vector<U, allocator<U>>, vector<U, allocator<U>>> as ParseCorpus<U>>::parse_corpus(<*const T as GetI32<Domain0, 0, Domain0, Domain1>>::get((*this).domains) as *const DomainBase<Domain0, U, U, vector<U, allocator<U>>, vector<U, allocator<U>>>, (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(1));
        if !inner_corpus.to_bool() {
            return optional::from_nullopt_t(NULLOPT);
        }
        optional::from_v(variant_2::<__traits_2<U, V>, W>::new_in_place_index_t(
            IN_PLACE_INDEX_0,
            *optional::<U>::deref_move(&raw mut inner_corpus),
        ))
    }

    #[inline]
    pub unsafe fn call<U: Copy, V: Copy, Domain1: Copy, Domain0: Copy>(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> optional<variant_2<__traits_2<U, V>, __union<0, U, V, 1, 2>>>
    where
        DomainBase<Domain1, V, V, vector<V, allocator<V>>, vector<V, allocator<V>>>: ParseCorpus<V>,
        *const T: GetI32<Domain1, 1, Domain0, Domain1>,
    {
        let mut inner_corpus = <DomainBase<Domain1, V, V, vector<V, allocator<V>>, vector<V, allocator<V>>> as ParseCorpus<V>>::parse_corpus(<*const T as GetI32<Domain1, 1, Domain0, Domain1>>::get((*this).domains) as *const DomainBase<Domain1, V, V, vector<V, allocator<V>>, vector<V, allocator<V>>>, (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(1));
        if !inner_corpus.to_bool() {
            return optional::from_nullopt_t(NULLOPT);
        }
        optional::from_v(variant_2::<__traits_2<U, V>, __union<0, U, V, 1, 2>>::new_in_place_index_t_1(
            IN_PLACE_INDEX_1,
            *optional::<V>::deref_move(&raw mut inner_corpus),
        ))
    }

    #[inline]
    pub unsafe fn call_2<U: Copy, Domain0: Copy, Domain1: Copy>(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> optional<variant_2<__traits_2<ElementOfImplCorpusType, U>, __union<0, ElementOfImplCorpusType, U, 1, 2>>>
    where
        Domain0: container_of_impl::ParseCorpus<optional<usize>>,
        *const T: GetI32<Domain0, 0, Domain0, Domain1>,
    {
        let mut inner_corpus = <Domain0 as container_of_impl::ParseCorpus<optional<usize>>>::parse_corpus(
            <*const T as GetI32<Domain0, 0, Domain0, Domain1>>::get((*this).domains),
            (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(1),
        );
        if !inner_corpus.to_bool() {
            return optional::from_nullopt_t(NULLOPT);
        }
        optional::from_v(variant_2::<
            __traits_2<ElementOfImplCorpusType, U>,
            __union<0, ElementOfImplCorpusType, U, 1, 2>,
        >::new_in_place_index_t(
            IN_PLACE_INDEX_0, *optional::<usize>::deref_move(&raw mut inner_corpus)
        ))
    }
}

impl<T: Copy>
    ParseWithDomainVariantClosure<
        tuple_4<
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
        >,
    >
{
    #[inline]
    pub unsafe fn call_3(
        ret: *mut optional_2<
            variant<
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    UnionAvailable<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        0,
                    >,
                >,
            >,
            __optional_move_base<
                variant<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        UnionAvailable<
                            __union_1<
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            0,
                        >,
                    >,
                >,
                __optional_destruct_base<
                    variant<
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits_4<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            UnionAvailable<
                                __union_1<
                                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                                    list<TupleI8, allocator<TupleI8>>,
                                    vector<T, allocator<T>>,
                                >,
                                0,
                            >,
                        >,
                    >,
                >,
            >,
        >,
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        variant<
            __traits_4<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                UnionAvailable<
                    __union_1<
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    0,
                >,
            >,
        >: rt::Destroy,
        VisitationBase: VisitAlt<
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                UnionAvailable<
                    __union_1<
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    0,
                >,
                DestroyClosure<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                >,
                *mut __dtor<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    UnionAvailable<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        0,
                    >,
                >,
            > + VisitAltAt<
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                UnionAvailable<
                    __union_1<
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    0,
                >,
                GenericConstructClosure<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __move_constructor<
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        UnionAvailable<
                            __union_1<
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            0,
                        >,
                    >,
                    UnionAvailable<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        0,
                    >,
                >,
            >,
    {
        let mut inner_corpus = <ElementOfImpl<vector<T, allocator<T>>>>::parse_corpus(
            get_copy_0_4::<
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
            >((*this).domains),
            (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(1),
        );
        if !inner_corpus.to_bool() {
            *ret = optional_2::<
                variant<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        UnionAvailable<
                            __union_1<
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            0,
                        >,
                    >,
                >,
                __optional_move_base<
                    variant<
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits_4<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            UnionAvailable<
                                __union_1<
                                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                                    list<TupleI8, allocator<TupleI8>>,
                                    vector<T, allocator<T>>,
                                >,
                                0,
                            >,
                        >,
                    >,
                    __optional_destruct_base<
                        variant<
                            __traits_4<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            __copy_constructor<
                                __traits_4<
                                    ElementOfImplCorpusType,
                                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                                    list<TupleI8, allocator<TupleI8>>,
                                    vector<T, allocator<T>>,
                                >,
                                UnionAvailable<
                                    __union_1<
                                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                                        list<TupleI8, allocator<TupleI8>>,
                                        vector<T, allocator<T>>,
                                    >,
                                    0,
                                >,
                            >,
                        >,
                    >,
                >,
            >::from_nullopt_t(NULLOPT);
            return;
        }
        optional_2::<
            variant<
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    UnionAvailable<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        0,
                    >,
                >,
            >,
            __optional_move_base<
                variant<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        UnionAvailable<
                            __union_1<
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            0,
                        >,
                    >,
                >,
                __optional_destruct_base<
                    variant<
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits_4<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            UnionAvailable<
                                __union_1<
                                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                                    list<TupleI8, allocator<TupleI8>>,
                                    vector<T, allocator<T>>,
                                >,
                                0,
                            >,
                        >,
                    >,
                >,
            >,
        >::construct_from_v(
            ret,
            &mut rt::scoped(variant::<
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    UnionAvailable<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        0,
                    >,
                >,
            >::with_in_place_index_t::<ElementOfImplCorpusType, ElementOfImplCorpusType>(
                IN_PLACE_INDEX_0,
                *optional::<usize>::deref_move(&raw mut inner_corpus),
            ))
            .0,
        );
    }

    #[inline]
    pub unsafe fn call_5(
        ret: *mut optional_2<
            variant<
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    UnionAvailable<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        0,
                    >,
                >,
            >,
            __optional_move_base<
                variant<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        UnionAvailable<
                            __union_1<
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            0,
                        >,
                    >,
                >,
                __optional_destruct_base<
                    variant<
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits_4<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            UnionAvailable<
                                __union_1<
                                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                                    list<TupleI8, allocator<TupleI8>>,
                                    vector<T, allocator<T>>,
                                >,
                                0,
                            >,
                        >,
                    >,
                >,
            >,
        >,
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        variant<
            __traits_4<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                UnionAvailable<
                    __union_1<
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    0,
                >,
            >,
        >: rt::Destroy,
        VisitationBase: VisitAlt<
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                UnionAvailable<
                    __union_1<
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    0,
                >,
                DestroyClosure<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                >,
                *mut __dtor<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    UnionAvailable<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        0,
                    >,
                >,
            > + VisitAltAt<
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                UnionAvailable<
                    __union_1<
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    0,
                >,
                GenericConstructClosure<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __move_constructor<
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        UnionAvailable<
                            __union_1<
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            0,
                        >,
                    >,
                    UnionAvailable<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        0,
                    >,
                >,
            >,
    {
        let mut inner_corpus = rt::room!(OptionalI8TupleList);
        <ContainerOfImplBase<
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
        >>::parse_corpus(
            &raw mut inner_corpus,
            get_copy_1_4::<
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
            >((*this).domains)
                as *const ContainerOfImplBase<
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
            (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !OptionalI8TupleList::to_bool(&raw const inner_corpus) {
            *ret = optional_2::<
                variant<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        UnionAvailable<
                            __union_1<
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            0,
                        >,
                    >,
                >,
                __optional_move_base<
                    variant<
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits_4<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            UnionAvailable<
                                __union_1<
                                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                                    list<TupleI8, allocator<TupleI8>>,
                                    vector<T, allocator<T>>,
                                >,
                                0,
                            >,
                        >,
                    >,
                    __optional_destruct_base<
                        variant<
                            __traits_4<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            __copy_constructor<
                                __traits_4<
                                    ElementOfImplCorpusType,
                                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                                    list<TupleI8, allocator<TupleI8>>,
                                    vector<T, allocator<T>>,
                                >,
                                UnionAvailable<
                                    __union_1<
                                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                                        list<TupleI8, allocator<TupleI8>>,
                                        vector<T, allocator<T>>,
                                    >,
                                    0,
                                >,
                            >,
                        >,
                    >,
                >,
            >::from_nullopt_t(NULLOPT);
            return;
        }
        {
            rt::temp!(
                t,
                variant<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        UnionAvailable<
                            __union_1<
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            0,
                        >,
                    >,
                >
            );
            variant::<
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    UnionAvailable<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        0,
                    >,
                >,
            >::construct::<list<TupleI8Variant, allocator<TupleI8Variant>>>(
                t.p(),
                IN_PLACE_INDEX_1,
                OptionalI8TupleList::deref_move(&raw mut inner_corpus),
            );
            optional_2::<
                variant<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        UnionAvailable<
                            __union_1<
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            0,
                        >,
                    >,
                >,
                __optional_move_base<
                    variant<
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits_4<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            UnionAvailable<
                                __union_1<
                                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                                    list<TupleI8, allocator<TupleI8>>,
                                    vector<T, allocator<T>>,
                                >,
                                0,
                            >,
                        >,
                    >,
                    __optional_destruct_base<
                        variant<
                            __traits_4<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            __copy_constructor<
                                __traits_4<
                                    ElementOfImplCorpusType,
                                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                                    list<TupleI8, allocator<TupleI8>>,
                                    vector<T, allocator<T>>,
                                >,
                                UnionAvailable<
                                    __union_1<
                                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                                        list<TupleI8, allocator<TupleI8>>,
                                        vector<T, allocator<T>>,
                                    >,
                                    0,
                                >,
                            >,
                        >,
                    >,
                >,
            >::construct_from_v(ret, t.live());
        }
    }

    #[inline]
    pub unsafe fn call_6(
        ret: *mut optional_2<
            variant<
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    UnionAvailable<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        0,
                    >,
                >,
            >,
            __optional_move_base<
                variant<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        UnionAvailable<
                            __union_1<
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            0,
                        >,
                    >,
                >,
                __optional_destruct_base<
                    variant<
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits_4<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            UnionAvailable<
                                __union_1<
                                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                                    list<TupleI8, allocator<TupleI8>>,
                                    vector<T, allocator<T>>,
                                >,
                                0,
                            >,
                        >,
                    >,
                >,
            >,
        >,
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        variant<
            __traits_4<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                UnionAvailable<
                    __union_1<
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    0,
                >,
            >,
        >: rt::Destroy,
        VisitationBase: VisitAlt<
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                UnionAvailable<
                    __union_1<
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    0,
                >,
                DestroyClosure<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                >,
                *mut __dtor<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    UnionAvailable<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        0,
                    >,
                >,
            > + VisitAltAt<
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                UnionAvailable<
                    __union_1<
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    0,
                >,
                GenericConstructClosure<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __move_constructor<
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        UnionAvailable<
                            __union_1<
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            0,
                        >,
                    >,
                    UnionAvailable<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        0,
                    >,
                >,
            >,
    {
        let mut inner_corpus = rt::room!(OptionalI8List);
        <ContainerOfImplBase<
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
        >>::parse_corpus_ir_object_2(
            &raw mut inner_corpus,
            get_copy_2::<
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
                2,
                568,
            >((*this).domains)
                as *const ContainerOfImplBase<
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
            (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !OptionalI8List::to_bool(&raw const inner_corpus) {
            *ret = optional_2::<
                variant<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        UnionAvailable<
                            __union_1<
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            0,
                        >,
                    >,
                >,
                __optional_move_base<
                    variant<
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits_4<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            UnionAvailable<
                                __union_1<
                                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                                    list<TupleI8, allocator<TupleI8>>,
                                    vector<T, allocator<T>>,
                                >,
                                0,
                            >,
                        >,
                    >,
                    __optional_destruct_base<
                        variant<
                            __traits_4<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            __copy_constructor<
                                __traits_4<
                                    ElementOfImplCorpusType,
                                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                                    list<TupleI8, allocator<TupleI8>>,
                                    vector<T, allocator<T>>,
                                >,
                                UnionAvailable<
                                    __union_1<
                                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                                        list<TupleI8, allocator<TupleI8>>,
                                        vector<T, allocator<T>>,
                                    >,
                                    0,
                                >,
                            >,
                        >,
                    >,
                >,
            >::from_nullopt_t(NULLOPT);
            return;
        }
        {
            rt::temp!(
                t,
                variant<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        UnionAvailable<
                            __union_1<
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            0,
                        >,
                    >,
                >
            );
            variant::<
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    UnionAvailable<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        0,
                    >,
                >,
            >::construct_2::<list<TupleI8, allocator<TupleI8>>>(
                t.p(),
                IN_PLACE_INDEX_2,
                OptionalI8List::deref_move(&raw mut inner_corpus),
            );
            optional_2::<
                variant<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        UnionAvailable<
                            __union_1<
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            0,
                        >,
                    >,
                >,
                __optional_move_base<
                    variant<
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits_4<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            UnionAvailable<
                                __union_1<
                                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                                    list<TupleI8, allocator<TupleI8>>,
                                    vector<T, allocator<T>>,
                                >,
                                0,
                            >,
                        >,
                    >,
                    __optional_destruct_base<
                        variant<
                            __traits_4<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            __copy_constructor<
                                __traits_4<
                                    ElementOfImplCorpusType,
                                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                                    list<TupleI8, allocator<TupleI8>>,
                                    vector<T, allocator<T>>,
                                >,
                                UnionAvailable<
                                    __union_1<
                                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                                        list<TupleI8, allocator<TupleI8>>,
                                        vector<T, allocator<T>>,
                                    >,
                                    0,
                                >,
                            >,
                        >,
                    >,
                >,
            >::construct_from_v(ret, t.live());
        }
    }

    #[inline]
    pub unsafe fn call_7(
        ret: *mut optional_2<
            variant<
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    UnionAvailable<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        0,
                    >,
                >,
            >,
            __optional_move_base<
                variant<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        UnionAvailable<
                            __union_1<
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            0,
                        >,
                    >,
                >,
                __optional_destruct_base<
                    variant<
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits_4<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            UnionAvailable<
                                __union_1<
                                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                                    list<TupleI8, allocator<TupleI8>>,
                                    vector<T, allocator<T>>,
                                >,
                                0,
                            >,
                        >,
                    >,
                >,
            >,
        >,
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        optional_2<
            vector<T, allocator<T>>,
            __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
        >: rt::Destroy,
        variant<
            __traits_4<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                UnionAvailable<
                    __union_1<
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    0,
                >,
            >,
        >: rt::Destroy,
        IRObject: ToCorpus<vector<T, allocator<T>>>,
        VisitationBase: VisitAlt<
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                UnionAvailable<
                    __union_1<
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    0,
                >,
                DestroyClosure<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                >,
                *mut __dtor<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    UnionAvailable<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        0,
                    >,
                >,
            > + VisitAltAt<
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                UnionAvailable<
                    __union_1<
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    0,
                >,
                GenericConstructClosure<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __move_constructor<
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        UnionAvailable<
                            __union_1<
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            0,
                        >,
                    >,
                    UnionAvailable<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        0,
                    >,
                >,
            >,
    {
        let mut inner_corpus = rt::room::<
            optional_2<
                vector<T, allocator<T>>,
                __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
            >,
        >();
        ContainerOfImplBase::<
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
        >::parse_corpus(
            &raw mut inner_corpus,
            get_copy_2::<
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
                3,
                920,
            >((*this).domains)
                as *const ContainerOfImplBase<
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
            (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !optional_2::<
            vector<T, allocator<T>>,
            __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
        >::to_bool(&raw const inner_corpus)
        {
            *ret = optional_2::<
                variant<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        UnionAvailable<
                            __union_1<
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            0,
                        >,
                    >,
                >,
                __optional_move_base<
                    variant<
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits_4<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            UnionAvailable<
                                __union_1<
                                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                                    list<TupleI8, allocator<TupleI8>>,
                                    vector<T, allocator<T>>,
                                >,
                                0,
                            >,
                        >,
                    >,
                    __optional_destruct_base<
                        variant<
                            __traits_4<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            __copy_constructor<
                                __traits_4<
                                    ElementOfImplCorpusType,
                                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                                    list<TupleI8, allocator<TupleI8>>,
                                    vector<T, allocator<T>>,
                                >,
                                UnionAvailable<
                                    __union_1<
                                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                                        list<TupleI8, allocator<TupleI8>>,
                                        vector<T, allocator<T>>,
                                    >,
                                    0,
                                >,
                            >,
                        >,
                    >,
                >,
            >::from_nullopt_t(NULLOPT);
            return;
        }
        optional_2::<
            variant<
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    UnionAvailable<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        0,
                    >,
                >,
            >,
            __optional_move_base<
                variant<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        UnionAvailable<
                            __union_1<
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            0,
                        >,
                    >,
                >,
                __optional_destruct_base<
                    variant<
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits_4<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            UnionAvailable<
                                __union_1<
                                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                                    list<TupleI8, allocator<TupleI8>>,
                                    vector<T, allocator<T>>,
                                >,
                                0,
                            >,
                        >,
                    >,
                >,
            >,
        >::construct_from_v(
            ret,
            &mut rt::scoped(variant::<
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    UnionAvailable<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        0,
                    >,
                >,
            >::with_in_place_index_t_3(
                IN_PLACE_INDEX_3,
                optional_2::<
                    vector<T, allocator<T>>,
                    __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
                >::deref_move(&raw mut inner_corpus),
            ))
            .0,
        );
    }
}

impl ParseWithDomainVariantClosure<TupleFuzzExtMulPairwiseTree> {
    #[inline]
    pub unsafe fn call_ext_mul_pairwise_tree_closure(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> optional_2<
        variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
        OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
    > {
        let mut inner_corpus = <ElementOfImpl<FuzzExtMulPairwiseTree>>::parse_corpus(
            get_copy_0_tuple_2::<
                ElementOfImpl<FuzzExtMulPairwiseTree>,
                ElementOfImpl<FuzzExtMulPairwiseTree>,
                MapImplWasmOpcode,
            >((*this).domains),
            (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(1),
        );
        if !inner_corpus.to_bool() {
            return optional_2::<
                variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
                OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
            >::from_nullopt_t(NULLOPT);
        }
        optional_2::<variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>, OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType>::from_v_3(&mut variant::<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>::with_in_place_index_t::<ElementOfImplCorpusType, ElementOfImplCorpusType>(IN_PLACE_INDEX_0, *optional::<usize>::deref_move(&raw mut inner_corpus)))
    }

    #[inline]
    pub unsafe fn call_ext_mul_pairwise_tree_closure_2(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> optional_2<
        variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
        OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
    > {
        let mut inner_corpus = <ElementOfImpl<FuzzExtMulPairwiseTree>>::parse_corpus(
            get_copy_1_tuple_2::<
                ElementOfImpl<FuzzExtMulPairwiseTree>,
                ElementOfImpl<FuzzExtMulPairwiseTree>,
                MapImplWasmOpcode,
            >((*this).domains),
            (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(1),
        );
        if !inner_corpus.to_bool() {
            return optional_2::<
                variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
                OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
            >::from_nullopt_t(NULLOPT);
        }
        optional_2::<variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>, OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType>::from_v_3(&mut variant::<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>::with_in_place_index_t_1::<ElementOfImplCorpusType, ElementOfImplCorpusType>(IN_PLACE_INDEX_1, *optional::<usize>::deref_move(&raw mut inner_corpus)))
    }

    #[inline]
    pub unsafe fn call_ext_mul_pairwise_tree_closure_3(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> optional_2<
        variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
        OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
    > {
        let mut inner_corpus = MapImplWasmOpcode::parse_corpus(
            get_copy_2_3::<
                ElementOfImpl<FuzzExtMulPairwiseTree>,
                ElementOfImpl<FuzzExtMulPairwiseTree>,
                MapImplWasmOpcode,
                160,
            >((*this).domains),
            (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(1),
        );
        if !OptionalElementOfImplCorpusTypeTupleU8U8::to_bool_3(&raw const inner_corpus) {
            return optional_2::<
                variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
                OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
            >::from_nullopt_t(NULLOPT);
        }
        optional_2::<variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>, OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType>::from_v_3(&mut variant::<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>::with_in_place_index_t_2::<tuple_13<ElementOfImplCorpusType, u8, bool>>(IN_PLACE_INDEX_2, OptionalElementOfImplCorpusTypeTupleU8U8::deref_move_3(&raw mut inner_corpus)))
    }
}

impl ParseWithDomainVariantClosure<TupleI8InRangeImpl> {
    #[inline]
    pub unsafe fn call_i8(this: *const Self, i: integral_constant<usize>) -> OptionalI8Variant {
        let mut inner_corpus = <ElementOfImpl<i8>>::parse_corpus(
            get_copy_i8_element_of_impl_1((*this).domains),
            (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(1),
        );
        if !inner_corpus.to_bool() {
            return OptionalI8Variant::from_nullopt_t(NULLOPT);
        }
        OptionalI8Variant::from_v(
            variant_2::<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>::new_in_place_index_t_1(
                IN_PLACE_INDEX_1,
                *optional::<usize>::deref_move(&raw mut inner_corpus),
            ),
        )
    }
}

impl ParseWithDomainVariantClosure<TupleConstructorOfClosure> {
    #[inline]
    pub unsafe fn call_element_of_impl_corpus_type_tuple(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> optional_2<
        variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
        OptionalMoveBaseElementOfImplCorpusTypeVariantVariant,
    > {
        let mut inner_corpus = MapImplNumTypeVariant::parse_corpus_ir_object::<
            optional_2<
                variant_3<8, CopyAssignmentElementOfImplCorpusType>,
                OptionalMoveBaseElementOfImplCorpusTypeVariant,
            >,
        >(
            get_copy_constructor_of_closure_0_constructor_of_closure((*this).domains),
            (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(1),
        );
        if !OptionalElementOfImplCorpusTypeVariant_3::to_bool(&raw const inner_corpus) {
            return optional_2::<
                variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
                OptionalMoveBaseElementOfImplCorpusTypeVariantVariant,
            >::from_nullopt_t(NULLOPT);
        }
        optional_2::<variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>, OptionalMoveBaseElementOfImplCorpusTypeVariantVariant>::from_v_3(&mut variant_3::<8, CopyAssignmentElementOfImplCorpusTypeTuple>::new_in_place_index_t_element_of_impl_corpus_type_tuple(IN_PLACE_INDEX_0, OptionalElementOfImplCorpusTypeVariant_3::deref_move(&raw mut inner_corpus)))
    }

    #[inline]
    pub unsafe fn call_element_of_impl_corpus_type_tuple_2(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> optional_2<
        variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
        OptionalMoveBaseElementOfImplCorpusTypeVariantVariant,
    > {
        let mut inner_corpus = MapImplNumType::parse_corpus_constructor_of_closure(
            get_copy_constructor_of_closure_1_constructor_of_closure((*this).domains),
            (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(1),
        );
        if !inner_corpus.to_bool_2() {
            return optional_2::<
                variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
                OptionalMoveBaseElementOfImplCorpusTypeVariantVariant,
            >::from_nullopt_t(NULLOPT);
        }
        optional_2::<
            variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
            OptionalMoveBaseElementOfImplCorpusTypeVariantVariant,
        >::from_v_3(&mut variant_3::<8, CopyAssignmentElementOfImplCorpusTypeTuple>::new_in_place_index_t_1::<
            TupleTuple<tuple_1_4>,
            TupleTuple<tuple_1_4>,
        >(
            IN_PLACE_INDEX_1,
            *optional_2::<TupleTuple<tuple_1_4>, OptionalMoveBaseElementOfImplCorpusTypeTuple>::deref_move_2(
                &raw mut inner_corpus,
            ),
        ))
    }
}

pub trait ParseCorpus<ValueType>: Sized {
    unsafe fn parse_corpus(this: *const Self, obj: *const IRObject) -> optional<ValueType>;
}

pub type ParseWithDomainVariantClosureValue =
    ParseWithDomainVariantClosure<tuple<Domain<Value>, MapImplValueVector, MapImplStringMap>>;

pub type ParseWithDomainVariantClosureI32 =
    ParseWithDomainVariantClosure<TupleElementOfImplArbitraryImpl<ElementOfImpl<i32>, ArbitraryImpl<i32>>>;

pub trait Construct<const N: usize, T>: Sized {
    unsafe fn construct(this: *mut Self, p1: in_place_index_t<N>, __args: *mut T);
}

rt::forward!(ParseWithDomainVariantClosure<TupleValueDomainDomain> as Call_9<OptionalCopyableAnyVariant, (), (), (), (), 0, 0, ()>: call(ret: *mut OptionalCopyableAnyVariant, this: *const Self, i: integral_constant<usize>) = ParseWithDomainVariantClosure::<TupleValueDomainDomain>::call_value);

impl<ReturnT: Copy, Domain0: Copy, Domain1: Copy, Domain2: Copy, T: Copy, U: Copy>
    Call_8<optional_2<ReturnT, __optional_move_base<ReturnT, __optional_destruct_base<ReturnT>>>, T, 0, U>
    for ParseWithDomainVariantClosure<tuple<Domain0, Domain1, Domain2>>
where
    optional_2<
        TupleList<list<T, allocator<T>>>,
        __optional_move_base<
            TupleList<list<T, allocator<T>>>,
            __optional_destruct_base<TupleList<list<T, allocator<T>>>>,
        >,
    >: rt::Destroy,
    ReturnT: rt::Destroy
        + Construct<1, TupleList<list<T, allocator<T>>>>
        + ConstructMove<*mut ReturnT, 0, (), (), (), (), (), (), (), (), (), ()>,
    Domain1: domain_type_erasure::ParseCorpus<T, U>,
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut optional_2<ReturnT, __optional_move_base<ReturnT, __optional_destruct_base<ReturnT>>>,
        this: *const Self,
        i: integral_constant<usize>,
    ) {
        ParseWithDomainVariantClosure::<tuple<Domain0, Domain1, Domain2>>::call_3::<ReturnT, T, U>(ret, this, i)
    }
}

rt::forward!(ParseWithDomainVariantClosure<TupleNumTypeAggregateOfImpl> as Call_3<optional_2<variant_3<8, CopyAssignmentElementOfImplCorpusType>, OptionalMoveBaseElementOfImplCorpusTypeVariant>, (), (), 0>: call(this: *const Self, i: integral_constant<usize>) -> optional_2<variant_3<8, CopyAssignmentElementOfImplCorpusType>, OptionalMoveBaseElementOfImplCorpusTypeVariant> = ParseWithDomainVariantClosure::<TupleNumTypeAggregateOfImpl>::call_element_of_impl_corpus_type);
rt::forward!(ParseWithDomainVariantClosure<TupleRecursionGroup> as Call_5<OptionalList, 0, (), (), ()>: call(ret: *mut OptionalList, this: *const Self, i: integral_constant<usize>) = ParseWithDomainVariantClosure::<TupleRecursionGroup>::call_list);

impl<U: Copy, V: Copy, T: Copy, Domain1: Copy, Domain0: Copy>
    Call_3<optional<variant_2<__traits_2<U, V>, __union<0, U, V, 1, 2>>>, Domain1, Domain0, 0>
    for ParseWithDomainVariantClosure<T>
where
    DomainBase<Domain1, V, V, vector<V, allocator<V>>, vector<V, allocator<V>>>: ParseCorpus<V>,
    *const T: GetI32<Domain1, 1, Domain0, Domain1>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> optional<variant_2<__traits_2<U, V>, __union<0, U, V, 1, 2>>> {
        ParseWithDomainVariantClosure::<T>::call::<U, V, Domain1, Domain0>(this, i)
    }
}

impl<T: Copy>
    Call_9<
        optional_2<
            variant<
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    UnionAvailable<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        0,
                    >,
                >,
            >,
            __optional_move_base<
                variant<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        UnionAvailable<
                            __union_1<
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            0,
                        >,
                    >,
                >,
                __optional_destruct_base<
                    variant<
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits_4<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            UnionAvailable<
                                __union_1<
                                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                                    list<TupleI8, allocator<TupleI8>>,
                                    vector<T, allocator<T>>,
                                >,
                                0,
                            >,
                        >,
                    >,
                >,
            >,
        >,
        (),
        (),
        (),
        (),
        0,
        0,
        (),
    >
    for ParseWithDomainVariantClosure<
        tuple_4<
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
        >,
    >
where
    variant<
        __traits_4<
            ElementOfImplCorpusType,
            list<TupleI8Variant, allocator<TupleI8Variant>>,
            list<TupleI8, allocator<TupleI8>>,
            vector<T, allocator<T>>,
        >,
        __copy_constructor<
            __traits_4<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            UnionAvailable<
                __union_1<
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                0,
            >,
        >,
    >: rt::Destroy,
    VisitationBase: VisitAlt<
            __traits_4<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            UnionAvailable<
                __union_1<
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                0,
            >,
            DestroyClosure<
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
            >,
            *mut __dtor<
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                UnionAvailable<
                    __union_1<
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    0,
                >,
            >,
        > + VisitAltAt<
            __traits_4<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            UnionAvailable<
                __union_1<
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                0,
            >,
            GenericConstructClosure<
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __move_constructor<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    UnionAvailable<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        0,
                    >,
                >,
                UnionAvailable<
                    __union_1<
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    0,
                >,
            >,
        >,
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut optional_2<
            variant<
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    UnionAvailable<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        0,
                    >,
                >,
            >,
            __optional_move_base<
                variant<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        UnionAvailable<
                            __union_1<
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            0,
                        >,
                    >,
                >,
                __optional_destruct_base<
                    variant<
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits_4<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            UnionAvailable<
                                __union_1<
                                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                                    list<TupleI8, allocator<TupleI8>>,
                                    vector<T, allocator<T>>,
                                >,
                                0,
                            >,
                        >,
                    >,
                >,
            >,
        >,
        this: *const Self,
        i: integral_constant<usize>,
    ) {
        ParseWithDomainVariantClosure::<
            tuple_4<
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
            >,
        >::call_3(ret, this, i)
    }
}

rt::forward!(ParseWithDomainVariantClosure<TupleFuzzExtMulPairwiseTree> as Call_10<optional_2<variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>, OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType>, false>: call(this: *const Self, i: integral_constant<usize>) -> optional_2<variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>, OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType> = ParseWithDomainVariantClosure::<TupleFuzzExtMulPairwiseTree>::call_ext_mul_pairwise_tree_closure);
rt::forward!(ParseWithDomainVariantClosure<TupleConstructorOfClosure> as Call_3<optional_2<variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>, OptionalMoveBaseElementOfImplCorpusTypeVariantVariant>, (), (), 0>: call(this: *const Self, i: integral_constant<usize>) -> optional_2<variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>, OptionalMoveBaseElementOfImplCorpusTypeVariantVariant> = ParseWithDomainVariantClosure::<TupleConstructorOfClosure>::call_element_of_impl_corpus_type_tuple);

pub unsafe fn serialize_with_domain_tuple_value(
    ret: *mut IRObject,
    domains: *const TupleValueDomain,
    corpus: *const TupleCopyableAny,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = IRObject::mutable_subs(&raw mut obj);
    apply_index_serialize_with_domain_tuple_closure_1_3(SerializeWithDomainTupleClosure::<
        TupleValueDomain,
        TupleCopyableAny,
    > {
        subs,
        domains,
        corpus,
    });
    IRObject::construct_move(ret, &raw mut obj);
}

pub unsafe fn serialize_with_domain_tuple<T: Copy, U: Copy, const N: usize>(
    ret: *mut IRObject,
    domains: *const T,
    corpus: *const U,
) where
    SerializeWithDomainTupleClosure<T, U>: ApplyIndexUpdateMemoryDictionaryClosure<
            N,
            (),
            (),
            0,
            (),
            (),
            (),
            (),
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
            0,
        >,
{
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = IRObject::mutable_subs(&raw mut obj);
    <SerializeWithDomainTupleClosure<T, U> as ApplyIndexUpdateMemoryDictionaryClosure<
        N,
        (),
        (),
        0,
        (),
        (),
        (),
        (),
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
        0,
    >>::apply_index(SerializeWithDomainTupleClosure::<T, U> { subs, domains, corpus });
    IRObject::construct_move(ret, &raw mut obj);
}

pub unsafe fn serialize_with_domain_tuple_simd128(
    ret: *mut IRObject,
    domains: *const TupleSimd128DomainDomain,
    corpus: *const tuple<CopyableAny, CopyableAny, CopyableAny>,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = IRObject::mutable_subs(&raw mut obj);
    apply_index_serialize_with_domain_tuple_closure_3(SerializeWithDomainTupleClosureSimd128 { subs, domains, corpus });
    IRObject::construct_move(ret, &raw mut obj);
}

pub unsafe fn serialize_with_domain_tuple_i32_array(
    ret: *mut IRObject,
    domains: *const TupleAggregateOfImpl<AggregateOfImplI32ArbitraryImpl>,
    corpus: *const TupleArray<array<i32, 4>>,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = IRObject::mutable_subs(&raw mut obj);
    apply_index_serialize_with_domain_tuple_closure_1_7(SerializeWithDomainTupleClosureI32ArbitraryImpl {
        subs,
        domains,
        corpus,
    });
    IRObject::construct_move(ret, &raw mut obj);
}

pub unsafe fn serialize_with_domain_tuple_module_graph_spec(
    ret: *mut IRObject,
    domains: *const TupleAggregateOfImpl<AggregateOfImplDriverActionSpec>,
    corpus: *const TupleU8Tuple,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = IRObject::mutable_subs(&raw mut obj);
    apply_index_serialize_with_domain_tuple_closure_1_13(SerializeWithDomainTupleClosure::<
        TupleAggregateOfImpl<AggregateOfImplDriverActionSpec>,
        TupleU8Tuple,
    > {
        subs,
        domains,
        corpus,
    });
    IRObject::construct_move(ret, &raw mut obj);
}

pub unsafe fn serialize_with_domain_tuple_field_type(
    ret: *mut IRObject,
    domains: *const TupleAggregateOfImpl<AggregateOfImplConstructorOfClosure>,
    corpus: *const TupleElementOfImplCorpusTypeTuple,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = IRObject::mutable_subs(&raw mut obj);
    apply_index_serialize_with_domain_tuple_closure_1_12(SerializeWithDomainTupleClosure::<
        TupleAggregateOfImpl<AggregateOfImplConstructorOfClosure>,
        TupleElementOfImplCorpusTypeTuple,
    > {
        subs,
        domains,
        corpus,
    });
    IRObject::construct_move(ret, &raw mut obj);
}

pub unsafe fn serialize_with_domain_tuple_num_type_aggregate_of_impl(
    ret: *mut IRObject,
    domains: *const TupleAggregateOfImpl<AggregateOfImpl_2>,
    corpus: *const TupleTuple<tuple_1_4>,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = IRObject::mutable_subs(&raw mut obj);
    apply_index_serialize_with_domain_tuple_closure_1_10(SerializeWithDomainTupleClosure::<
        TupleAggregateOfImpl<AggregateOfImpl_2>,
        TupleTuple<tuple_1_4>,
    > {
        subs,
        domains,
        corpus,
    });
    IRObject::construct_move(ret, &raw mut obj);
}

pub unsafe fn serialize_with_domain_tuple_tuple<T: Copy, U: Copy, Domain0: Copy, V: Copy, W: Copy>(
    ret: *mut IRObject,
    domains: *const T,
    corpus: *const U,
) where
    IRObject: New<V>,
    *const T: GetI32Array<Domain0>,
    *const U: GetOperation<*const V, V>,
{
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = IRObject::mutable_subs(&raw mut obj);
    apply_index_serialize_with_domain_tuple_closure_1::<T, U, Domain0, V, W>(SerializeWithDomainTupleClosure::<T, U> {
        subs,
        domains,
        corpus,
    });
    IRObject::construct_move(ret, &raw mut obj);
}

pub unsafe fn serialize_with_domain_tuple_tuple_2<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    Domain0: Copy,
>(
    ret: *mut IRObject,
    domains: *const T,
    corpus: *const U,
) where
    ContainerOfImplBase<V, W, X, Y, Z, T2>: SerializeCorpus<Y>,
    *const T: GetI32Array<Domain0>,
    *const U: GetOperation<*const Y, Y>,
{
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = IRObject::mutable_subs(&raw mut obj);
    apply_index_serialize_with_domain_tuple_closure_1_2::<T, U, V, W, X, Y, Z, T2, Domain0>(
        SerializeWithDomainTupleClosure::<T, U> { subs, domains, corpus },
    );
    IRObject::construct_move(ret, &raw mut obj);
}

pub unsafe fn serialize_with_domain_tuple_op_kind(
    ret: *mut IRObject,
    domains: *const TupleThenSettleKind,
    corpus: *const tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = IRObject::mutable_subs(&raw mut obj);
    apply_index_serialize_with_domain_tuple_closure_3_4(SerializeWithDomainTupleClosureThenSettleKind {
        subs,
        domains,
        corpus,
    });
    IRObject::construct_move(ret, &raw mut obj);
}

pub unsafe fn serialize_with_domain_tuple_value_type(
    ret: *mut IRObject,
    domains: *const TupleValueTypeElementOfImpl,
    corpus: *const tuple_1_4,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = IRObject::mutable_subs(&raw mut obj);
    apply_index_serialize_with_domain_tuple_closure_1_4(SerializeWithDomainTupleClosure::<
        TupleValueTypeElementOfImpl,
        tuple_1_4,
    > {
        subs,
        domains,
        corpus,
    });
    IRObject::construct_move(ret, &raw mut obj);
}

pub unsafe fn serialize_with_domain_tuple_float32(
    ret: *mut IRObject,
    domains: *const TupleWasmOpcodeElementOfImplWasmOpcode,
    corpus: *const tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = IRObject::mutable_subs(&raw mut obj);
    apply_index_serialize_with_domain_tuple_closure_3_2(SerializeWithDomainTupleClosureWasmOpcode {
        subs,
        domains,
        corpus,
    });
    IRObject::construct_move(ret, &raw mut obj);
}

pub unsafe fn serialize_with_domain_tuple_i32_in_range_impl(
    ret: *mut IRObject,
    domains: *const TupleI32InRangeImpl,
    corpus: *const tuple<i32, i32, tuple_1_3>,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = IRObject::mutable_subs(&raw mut obj);
    apply_index_serialize_with_domain_tuple_closure_3_3(SerializeWithDomainTupleClosureI32 { subs, domains, corpus });
    IRObject::construct_move(ret, &raw mut obj);
}

pub unsafe fn serialize_with_domain_tuple_fn(
    ret: *mut IRObject,
    domains: *const TupleFnMapImpl,
    corpus: *const TupleTuple<TupleCopyableAny>,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = IRObject::mutable_subs(&raw mut obj);
    apply_index_serialize_with_domain_tuple_closure_1_8(SerializeWithDomainTupleClosure::<
        TupleFnMapImpl,
        TupleTuple<TupleCopyableAny>,
    > {
        subs,
        domains,
        corpus,
    });
    IRObject::construct_move(ret, &raw mut obj);
}

pub unsafe fn serialize_with_domain_tuple_flag(
    ret: *mut IRObject,
    domains: *const TupleOneOfImpl<OneOfImplFlag>,
    corpus: *const TupleFlagVariant,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = IRObject::mutable_subs(&raw mut obj);
    apply_index_serialize_with_domain_tuple_closure_1_6(SerializeWithDomainTupleClosure::<
        TupleOneOfImpl<OneOfImplFlag>,
        TupleFlagVariant,
    > {
        subs,
        domains,
        corpus,
    });
    IRObject::construct_move(ret, &raw mut obj);
}

pub unsafe fn serialize_with_domain_tuple_i8(
    ret: *mut IRObject,
    domains: *const TupleOneOfImpl<OneOfImplI8>,
    corpus: *const TupleI8Variant,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = IRObject::mutable_subs(&raw mut obj);
    apply_index_serialize_with_domain_tuple_closure_1_5(SerializeWithDomainTupleClosure::<
        TupleOneOfImpl<OneOfImplI8>,
        TupleI8Variant,
    > {
        subs,
        domains,
        corpus,
    });
    IRObject::construct_move(ret, &raw mut obj);
}

pub unsafe fn serialize_with_domain_tuple_synthetic_module_kind(
    ret: *mut IRObject,
    domains: *const tuple<
        SequenceContainerOfImplSourceModuleSpec,
        SequenceContainerOfImplSyntheticModuleKind,
        SequenceContainerOfImplDriverActionSpec,
    >,
    corpus: *const TupleU8ListTupleU8,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = IRObject::mutable_subs(&raw mut obj);
    apply_index_serialize_with_domain_tuple_closure_3_8(SerializeWithDomainTupleClosureSourceModuleSpec {
        subs,
        domains,
        corpus,
    });
    IRObject::construct_move(ret, &raw mut obj);
}

pub unsafe fn serialize_with_domain_tuple_module(
    ret: *mut IRObject,
    domains: *const TupleVector<SequenceContainerOfImplModule>,
    corpus: *const TupleList<list<CopyableAny, allocator<CopyableAny>>>,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = IRObject::mutable_subs(&raw mut obj);
    apply_index_serialize_with_domain_tuple_closure_1_9(SerializeWithDomainTupleClosureModule {
        subs,
        domains,
        corpus,
    });
    IRObject::construct_move(ret, &raw mut obj);
}

pub unsafe fn serialize_with_domain_tuple_shared_flag(
    ret: *mut IRObject,
    domains: *const TupleGenericKind,
    corpus: *const TupleElementOfImplCorpusTypeVariant,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = IRObject::mutable_subs(&raw mut obj);
    apply_index_serialize_with_domain_tuple_closure_3_7(SerializeWithDomainTupleClosure::<
        TupleGenericKind,
        TupleElementOfImplCorpusTypeVariant,
    > {
        subs,
        domains,
        corpus,
    });
    IRObject::construct_move(ret, &raw mut obj);
}

pub unsafe fn serialize_with_domain_tuple_bool(
    ret: *mut IRObject,
    domains: *const tuple<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>,
    corpus: *const TupleElementOfImplCorpusTypeVariantList,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = IRObject::mutable_subs(&raw mut obj);
    apply_index_serialize_with_domain_tuple_closure_3_9(SerializeWithDomainTupleClosureFunctionType {
        subs,
        domains,
        corpus,
    });
    IRObject::construct_move(ret, &raw mut obj);
}

pub unsafe fn serialize_with_domain_tuple_num_type_variant(
    ret: *mut IRObject,
    domains: *const TupleNumTypeVariant,
    corpus: *const crate::test_::unittests::copies::lib::tuple::TupleElementOfImplCorpusTypeVariant,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = IRObject::mutable_subs(&raw mut obj);
    apply_index_serialize_with_domain_tuple_closure_1_11(SerializeWithDomainTupleClosure::<
        TupleNumTypeVariant,
        crate::test_::unittests::copies::lib::tuple::TupleElementOfImplCorpusTypeVariant,
    > {
        subs,
        domains,
        corpus,
    });
    IRObject::construct_move(ret, &raw mut obj);
}

pub unsafe fn serialize_with_domain_tuple_flags_u8(
    ret: *mut IRObject,
    domains: *const TuplePatternNodeU8,
    corpus: *const tuple<ASTNode, CopyableAny, CopyableAny>,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = IRObject::mutable_subs(&raw mut obj);
    apply_index_serialize_with_domain_tuple_closure_3_5(SerializeWithDomainTupleClosurePatternNodeU8 {
        subs,
        domains,
        corpus,
    });
    IRObject::construct_move(ret, &raw mut obj);
}

pub unsafe fn serialize_with_domain_tuple_flags_u16(
    ret: *mut IRObject,
    domains: *const TuplePatternNodeU16,
    corpus: *const tuple<ASTNode, CopyableAny, CopyableAny>,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = IRObject::mutable_subs(&raw mut obj);
    apply_index_serialize_with_domain_tuple_closure_3_6(SerializeWithDomainTupleClosurePatternNodeU16 {
        subs,
        domains,
        corpus,
    });
    IRObject::construct_move(ret, &raw mut obj);
}

pub trait ApplyIndexUpdateMemoryDictionaryClosure<
    const N: usize,
    T,
    U,
    const M: usize,
    V,
    W,
    X,
    Y,
    const K: i32,
    Z,
    T2,
    T2_2,
    T2_3,
    T2_4,
    T2_5,
    T2_6,
    T2_7,
    T2_8,
    T2_9,
    T2_10,
    T2_11,
    T2_12,
    T2_13,
    T2_14,
    T2_15,
    T2_16,
    T2_17,
    T2_18,
    T2_19,
    T2_20,
    T2_21,
    T2_22,
    const L: usize,
>: Sized
{
    unsafe fn apply_index(f: Self);
}

rt::forward!(*mut IRObject as SerializeWithDomainTuple<TupleValueDomain, TupleCopyableAny>: serialize_with_domain_tuple(ret: Self, domains: *const TupleValueDomain, corpus: *const TupleCopyableAny) = serialize_with_domain_tuple_value);
rt::forward!(*mut IRObject as aggregate_of_impl::SerializeWithDomainTuple<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>, CopyableAny, CopyableAny, CopyableAny>: serialize_with_domain_tuple(ret: Self, domains: *const TupleSimd128DomainDomain, corpus: *const tuple<CopyableAny, CopyableAny, CopyableAny>) = serialize_with_domain_tuple_simd128);
rt::forward!(*mut IRObject as SerializeWithDomainTupleModuleGraphSpec<TupleAggregateOfImpl<AggregateOfImplDriverActionSpec>, TupleU8Tuple>: serialize_with_domain_tuple(ret: Self, domains: *const TupleAggregateOfImpl<AggregateOfImplDriverActionSpec>, corpus: *const TupleU8Tuple) = serialize_with_domain_tuple_module_graph_spec);
rt::forward!(*mut IRObject as SerializeWithDomainTupleModuleGraphSpec<TupleAggregateOfImpl<AggregateOfImplConstructorOfClosure>, TupleElementOfImplCorpusTypeTuple>: serialize_with_domain_tuple(ret: Self, domains: *const TupleAggregateOfImpl<AggregateOfImplConstructorOfClosure>, corpus: *const TupleElementOfImplCorpusTypeTuple) = serialize_with_domain_tuple_field_type);
rt::forward!(*mut IRObject as SerializeWithDomainTuple<TupleAggregateOfImpl<AggregateOfImpl_2>, TupleTuple<tuple_1_4>>: serialize_with_domain_tuple(ret: Self, domains: *const TupleAggregateOfImpl<AggregateOfImpl_2>, corpus: *const TupleTuple<tuple_1_4>) = serialize_with_domain_tuple_num_type_aggregate_of_impl);
rt::forward!(*mut IRObject as aggregate_of_impl::SerializeWithDomainTuple<ElementOfImpl<ThenSettleKind>, ElementOfImpl<OpKind>, ArbitraryImpl<u8>, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>: serialize_with_domain_tuple(ret: Self, domains: *const TupleThenSettleKind, corpus: *const tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>) = serialize_with_domain_tuple_op_kind);
rt::forward!(*mut IRObject as SerializeWithDomainTupleI32<InRangeImpl<i32>, InRangeImpl<i32>, MapImplI32, i32, i32, tuple_1_3>: serialize_with_domain_tuple(ret: Self, domains: *const TupleI32InRangeImpl, corpus: *const tuple<i32, i32, tuple_1_3>) = serialize_with_domain_tuple_i32_in_range_impl);
rt::forward!(*mut IRObject as SerializeWithDomainTupleModuleGraphSpec<TupleFnMapImpl, TupleTuple<TupleCopyableAny>>: serialize_with_domain_tuple(ret: Self, domains: *const TupleFnMapImpl, corpus: *const TupleTuple<TupleCopyableAny>) = serialize_with_domain_tuple_fn);
rt::forward!(*mut IRObject as SerializeWithDomainTuple<TupleOneOfImpl<OneOfImplFlag>, TupleFlagVariant>: serialize_with_domain_tuple(ret: Self, domains: *const TupleOneOfImpl<OneOfImplFlag>, corpus: *const TupleFlagVariant) = serialize_with_domain_tuple_flag);
rt::forward!(*mut IRObject as SerializeWithDomainTuple<TupleOneOfImpl<OneOfImplI8>, TupleI8Variant>: serialize_with_domain_tuple(ret: Self, domains: *const TupleOneOfImpl<OneOfImplI8>, corpus: *const TupleI8Variant) = serialize_with_domain_tuple_i8);
rt::forward!(*mut IRObject as aggregate_of_impl::SerializeWithDomainTuple<SequenceContainerOfImplSourceModuleSpec, SequenceContainerOfImplSyntheticModuleKind, SequenceContainerOfImplDriverActionSpec, list<TupleU8ListU8, allocator<TupleU8ListU8>>, list<ElementOfImplCorpusType, allocator<usize>>, list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>>: serialize_with_domain_tuple(ret: Self, domains: *const tuple<SequenceContainerOfImplSourceModuleSpec, SequenceContainerOfImplSyntheticModuleKind, SequenceContainerOfImplDriverActionSpec>, corpus: *const TupleU8ListTupleU8) = serialize_with_domain_tuple_synthetic_module_kind);
rt::forward!(*mut IRObject as SerializeWithDomainTupleI32<VariantOfImplGenericKind, ElementOfImpl<SharedFlag>, ElementOfImpl<Nullability>, variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>, ElementOfImplCorpusType, ElementOfImplCorpusType>: serialize_with_domain_tuple(ret: Self, domains: *const TupleGenericKind, corpus: *const TupleElementOfImplCorpusTypeVariant) = serialize_with_domain_tuple_shared_flag);
rt::forward!(*mut IRObject as SerializeWithDomainTupleI32<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32, VariantElementOfImplCorpusType, bool, variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>: serialize_with_domain_tuple(ret: Self, domains: *const tuple<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>, corpus: *const TupleElementOfImplCorpusTypeVariantList) = serialize_with_domain_tuple_bool);
rt::forward!(*mut IRObject as SerializeWithDomainTuple<TupleNumTypeVariant, crate::test_::unittests::copies::lib::tuple::TupleElementOfImplCorpusTypeVariant>: serialize_with_domain_tuple(ret: Self, domains: *const TupleNumTypeVariant, corpus: *const crate::test_::unittests::copies::lib::tuple::TupleElementOfImplCorpusTypeVariant) = serialize_with_domain_tuple_num_type_variant);
rt::forward!(*mut IRObject as aggregate_of_impl::SerializeWithDomainTuple<InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<u8, allocator<u8>>>, ASTNode, CopyableAny, CopyableAny>: serialize_with_domain_tuple(ret: Self, domains: *const TuplePatternNodeU8, corpus: *const tuple<ASTNode, CopyableAny, CopyableAny>) = serialize_with_domain_tuple_flags_u8);
rt::forward!(*mut IRObject as aggregate_of_impl::SerializeWithDomainTuple<InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<u16, allocator<u16>>>, ASTNode, CopyableAny, CopyableAny>: serialize_with_domain_tuple(ret: Self, domains: *const TuplePatternNodeU16, corpus: *const tuple<ASTNode, CopyableAny, CopyableAny>) = serialize_with_domain_tuple_flags_u16);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTupleClosure<T, U> {
    pub subs: *mut vector<IRObject, allocator<IRObject>>,
    pub domains: *const T,
    pub corpus: *const U,
}

impl<T: Copy, U: Copy> SerializeWithDomainTupleClosure<T, U> {
    #[inline]
    pub unsafe fn call<Domain0: Copy, V: Copy>(this: *const Self, i: integral_constant<usize>)
    where
        Domain0: container_of_impl::SerializeCorpus<V>,
        *const T: GetI32Array<Domain0>,
        *const U: GetOperation<*const V, V>,
    {
        {
            rt::temp!(t, IRObject);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                <Domain0 as container_of_impl::SerializeCorpus<V>>::serialize_corpus(
                    t.p(),
                    <*const T as GetI32Array<Domain0>>::get((*this).domains),
                    <*const U as GetOperation<*const V, V>>::get((*this).corpus),
                );
                t.live()
            });
        }
    }

    #[inline]
    pub unsafe fn call_usize<Domain0: Copy, V: Copy, W: Copy>(this: *const Self, i: integral_constant<usize>)
    where
        IRObject: New<V>,
        *const T: GetI32Array<Domain0>,
        *const U: GetOperation<*const V, V>,
    {
        {
            rt::temp!(t, IRObject);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                DomainBase::<Domain0, V, V, W, W>::serialize_corpus(
                    t.p(),
                    <*const T as GetI32Array<Domain0>>::get((*this).domains) as *const DomainBase<Domain0, V, V, W, W>,
                    *<*const U as GetOperation<*const V, V>>::get((*this).corpus),
                );
                t.live()
            });
        }
    }

    #[inline]
    pub unsafe fn call_usize_2<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, Domain0: Copy>(
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        ContainerOfImplBase<V, W, X, Y, Z, T2>: SerializeCorpus<Y>,
        *const T: GetI32Array<Domain0>,
        *const U: GetOperation<*const Y, Y>,
    {
        {
            rt::temp!(t, IRObject);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                <ContainerOfImplBase<V, W, X, Y, Z, T2> as SerializeCorpus<Y>>::serialize_corpus(
                    t.p(),
                    <*const T as GetI32Array<Domain0>>::get((*this).domains)
                        as *const ContainerOfImplBase<V, W, X, Y, Z, T2>,
                    <*const U as GetOperation<*const Y, Y>>::get((*this).corpus),
                );
                t.live()
            });
        }
    }
}

impl SerializeWithDomainTupleClosureSimd128Domain {
    #[inline]
    pub unsafe fn call_simd128_domain(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_3, IRObject);
            rt::temp!(t_4, IRObject);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                Domain::<Simd128>::serialize_corpus::<ReversibleMapImplArbitrarySimdClosure>(
                    t.p(),
                    get_copy_0_3::<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>((*this).domains),
                    get_copy_0_3::<CopyableAny, CopyableAny, CopyableAny, CopyableAny>((*this).corpus),
                );
                t.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                Domain::<Simd128>::serialize_corpus::<ReversibleMapImplArbitrarySimdClosure>(
                    t_2.p(),
                    get_copy_1_3::<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>((*this).domains),
                    get_copy_1_3::<CopyableAny, CopyableAny, CopyableAny, CopyableAny>((*this).corpus),
                );
                t_2.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                Domain::<Simd128>::serialize_corpus::<ReversibleMapImplArbitrarySimdClosure>(
                    t_3.p(),
                    get_copy_2_tuple::<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>(
                        (*this).domains,
                    ),
                    get_copy_2_tuple::<CopyableAny, CopyableAny, CopyableAny, CopyableAny>((*this).corpus),
                );
                t_3.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                Domain::<Simd128>::serialize_corpus::<ReversibleMapImplArbitrarySimdClosure>(
                    t_4.p(),
                    get_copy_3_2::<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>((*this).domains),
                    get_copy_3_2::<CopyableAny, CopyableAny, CopyableAny, CopyableAny>((*this).corpus),
                );
                t_4.live()
            });
        }
    }
}

impl SerializeWithDomainTupleClosureSimd128 {
    #[inline]
    pub unsafe fn call_simd128_domain(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_3, IRObject);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                Domain::<Simd128>::serialize_corpus::<ReversibleMapImplArbitrarySimdClosure>(
                    t.p(),
                    get_copy_0_tuple::<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>((*this).domains),
                    get_copy_0_tuple::<CopyableAny, CopyableAny, CopyableAny>((*this).corpus),
                );
                t.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                Domain::<Simd128>::serialize_corpus::<ReversibleMapImplArbitrarySimdClosure>(
                    t_2.p(),
                    get_copy_1_tuple::<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>((*this).domains),
                    get_copy_1_tuple::<CopyableAny, CopyableAny, CopyableAny>((*this).corpus),
                );
                t_2.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                Domain::<Simd128>::serialize_corpus::<ReversibleMapImplArbitrarySimdClosure>(
                    t_3.p(),
                    get_copy_2_2::<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>((*this).domains),
                    get_copy_2_2::<CopyableAny, CopyableAny, CopyableAny>((*this).corpus),
                );
                t_3.live()
            });
        }
    }
}

impl SerializeWithDomainTupleClosure<TupleSimd128Domain, TupleCopyableAnyCopyableAny> {
    #[inline]
    pub unsafe fn call_simd128(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                Domain::<Simd128>::serialize_corpus::<ReversibleMapImplArbitrarySimdClosure>(
                    t.p(),
                    get_copy_simd128_0((*this).domains),
                    get_copy_copyable_any_copyable_any_0((*this).corpus),
                );
                t.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                Domain::<Simd128>::serialize_corpus::<ReversibleMapImplArbitrarySimdClosure>(
                    t_2.p(),
                    get_copy_simd128_1((*this).domains),
                    get_copy_copyable_any_copyable_any_1((*this).corpus),
                );
                t_2.live()
            });
        }
    }
}

impl SerializeWithDomainTupleClosureI32ArbitraryImpl {
    #[inline]
    pub unsafe fn call_i32_arbitrary_impl(this: *const Self, i: integral_constant<usize>) {
        {
            rt::temp!(t, IRObject);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                AggregateOfImplI32ArbitraryImpl::serialize_corpus_2(
                    t.p(),
                    get_copy_aggregate_of_impl::<AggregateOfImplI32ArbitraryImpl>((*this).domains),
                    get_copy_array::<i32, 4>((*this).corpus),
                );
                t.live()
            });
        }
    }
}

impl SerializeWithDomainTupleClosure<TupleSimd128AggregateOfImpl, TupleCopyableAnyTupleCopyableAny> {
    #[inline]
    pub unsafe fn call_simd128_array(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_3, IRObject);
            rt::temp!(t_4, IRObject);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                AggregateOfImplSimd128DomainSimd128Domain::serialize_corpus(
                    t.p(),
                    get_copy_0_4::<
                        AggregateOfImplSimd128DomainSimd128Domain,
                        Domain<FuzzExtMulPairwiseTree>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains),
                    get_copy_0_4::<tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>, CopyableAny, i32, bool>(
                        (*this).corpus,
                    ),
                );
                t.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                Domain::<FuzzExtMulPairwiseTree>::serialize_corpus_2(
                    t_2.p(),
                    get_copy_1_4::<
                        AggregateOfImplSimd128DomainSimd128Domain,
                        Domain<FuzzExtMulPairwiseTree>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains),
                    get_copy_1_4::<tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>, CopyableAny, i32, bool>(
                        (*this).corpus,
                    ),
                );
                t_2.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                DomainBaseI32InRangeImpl::serialize_corpus(
                    t_3.p(),
                    get_copy_2::<
                        AggregateOfImplSimd128DomainSimd128Domain,
                        Domain<FuzzExtMulPairwiseTree>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        InRangeImpl<i32>,
                        2,
                        96,
                    >((*this).domains) as *const DomainBaseI32InRangeImpl,
                    *get_copy_2::<
                        tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                        CopyableAny,
                        i32,
                        bool,
                        i32,
                        2,
                        80,
                    >((*this).corpus),
                );
                t_3.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                DomainBaseBoolArbitraryImpl::serialize_corpus(
                    t_4.p(),
                    get_copy_2::<
                        AggregateOfImplSimd128DomainSimd128Domain,
                        Domain<FuzzExtMulPairwiseTree>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        ArbitraryImplBool,
                        3,
                        232,
                    >((*this).domains) as *const DomainBaseBoolArbitraryImpl,
                    *get_copy_2::<
                        tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                        CopyableAny,
                        i32,
                        bool,
                        bool,
                        3,
                        84,
                    >((*this).corpus),
                );
                t_4.live()
            });
        }
    }
}

impl SerializeWithDomainTupleClosure<TupleStringArbitraryImplValue, TupleStringBasicStringCopyableAny> {
    #[inline]
    pub unsafe fn call_string(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                ContainerOfImplBaseI8CharTraits::serialize_corpus(
                    t.p(),
                    get_copy_value_0((*this).domains) as *const ContainerOfImplBaseI8CharTraits,
                    get_copy_copyable_any_string_0((*this).corpus),
                );
                t.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                Domain::<Value>::serialize_corpus_2(
                    t_2.p(),
                    get_copy_value_1((*this).domains),
                    get_copy_copyable_any_string_1((*this).corpus),
                );
                t_2.live()
            });
        }
    }
}

impl SerializeWithDomainTupleClosure<TupleU8ArbitraryImpl, TupleU8ElementOfImplCorpusType> {
    #[inline]
    pub unsafe fn call_u8(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                DomainBaseU8ArbitraryImpl::serialize_corpus(
                    t.p(),
                    get_copy_edge_kind_0((*this).domains) as *const DomainBaseU8ArbitraryImpl,
                    *get_copy_element_of_impl_corpus_type_0_u8((*this).corpus),
                );
                t.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                <ElementOfImpl<EdgeKind>>::serialize_corpus(
                    t_2.p(),
                    get_copy_edge_kind_1((*this).domains),
                    *get_copy_element_of_impl_corpus_type_1_u8((*this).corpus),
                );
                t_2.live()
            });
        }
    }
}

impl SerializeWithDomainTupleClosureI32InRangeImpl {
    #[inline]
    pub unsafe fn call_i32_set(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                ContainerOfImplBaseI32Allocator::serialize_corpus_i32(
                    t.p(),
                    get_copy_i32_set_0((*this).domains) as *const ContainerOfImplBaseI32Allocator,
                    get_copy_list_0::<i32>((*this).corpus),
                );
                t.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                ContainerOfImplBaseI32Allocator::serialize_corpus_i32(
                    t_2.p(),
                    get_copy_i32_set_1((*this).domains) as *const ContainerOfImplBaseI32Allocator,
                    get_copy_list_1::<i32>((*this).corpus),
                );
                t_2.live()
            });
        }
    }
}

impl SerializeWithDomainTupleClosureU8 {
    #[inline]
    pub unsafe fn call_driver_action_kind(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                <ElementOfImpl<DriverActionKind>>::serialize_corpus(
                    t.p(),
                    get_copy_arbitrary_impl_0::<DriverActionKind, u8>((*this).domains),
                    *get_copy_u8_0((*this).corpus),
                );
                t.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                DomainBaseU8ArbitraryImpl::serialize_corpus(
                    t_2.p(),
                    get_copy_arbitrary_impl_1::<DriverActionKind, u8>((*this).domains)
                        as *const DomainBaseU8ArbitraryImpl,
                    *get_copy_u8_1((*this).corpus),
                );
                t_2.live()
            });
        }
    }
}

impl SerializeWithDomainTupleClosureThenSettleKind {
    #[inline]
    pub unsafe fn call_op_kind(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_3, IRObject);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                <ElementOfImpl<ThenSettleKind>>::serialize_corpus(
                    t.p(),
                    get_copy_0_tuple_2::<ElementOfImpl<ThenSettleKind>, ElementOfImpl<OpKind>, ArbitraryImpl<u8>>(
                        (*this).domains,
                    ),
                    *get_copy_0_tuple::<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>((*this).corpus),
                );
                t.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                <ElementOfImpl<OpKind>>::serialize_corpus(
                    t_2.p(),
                    get_copy_1_tuple_2::<ElementOfImpl<ThenSettleKind>, ElementOfImpl<OpKind>, ArbitraryImpl<u8>>(
                        (*this).domains,
                    ),
                    *get_copy_1_tuple::<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>((*this).corpus),
                );
                t_2.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                DomainBaseU8ArbitraryImpl::serialize_corpus(
                    t_3.p(),
                    get_copy_2_3::<ElementOfImpl<ThenSettleKind>, ElementOfImpl<OpKind>, ArbitraryImpl<u8>, 160>(
                        (*this).domains,
                    ) as *const DomainBaseU8ArbitraryImpl,
                    *get_copy_2_2::<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>((*this).corpus),
                );
                t_3.live()
            });
        }
    }
}

impl SerializeWithDomainTupleClosureU8ArbitraryImpl {
    #[inline]
    pub unsafe fn call_wrapper_kind(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_3, IRObject);
            rt::temp!(t_4, IRObject);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                <ElementOfImpl<WrapperKind>>::serialize_corpus(
                    t.p(),
                    get_copy_0_4::<
                        ElementOfImpl<WrapperKind>,
                        ElementOfImpl<OpKind>,
                        ElementOfImpl<OpKind>,
                        ArbitraryImpl<u8>,
                    >((*this).domains),
                    *get_copy_0_3::<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>(
                        (*this).corpus,
                    ),
                );
                t.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                <ElementOfImpl<OpKind>>::serialize_corpus(
                    t_2.p(),
                    get_copy_1_4::<
                        ElementOfImpl<WrapperKind>,
                        ElementOfImpl<OpKind>,
                        ElementOfImpl<OpKind>,
                        ArbitraryImpl<u8>,
                    >((*this).domains),
                    *get_copy_1_3::<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>(
                        (*this).corpus,
                    ),
                );
                t_2.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                <ElementOfImpl<OpKind>>::serialize_corpus(
                    t_3.p(),
                    get_copy_2::<
                        ElementOfImpl<WrapperKind>,
                        ElementOfImpl<OpKind>,
                        ElementOfImpl<OpKind>,
                        ArbitraryImpl<u8>,
                        ElementOfImpl<OpKind>,
                        2,
                        160,
                    >((*this).domains),
                    *get_copy_2_tuple::<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>(
                        (*this).corpus,
                    ),
                );
                t_3.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                DomainBaseU8ArbitraryImpl::serialize_corpus(
                    t_4.p(),
                    get_copy_2::<
                        ElementOfImpl<WrapperKind>,
                        ElementOfImpl<OpKind>,
                        ElementOfImpl<OpKind>,
                        ArbitraryImpl<u8>,
                        ArbitraryImpl<u8>,
                        3,
                        240,
                    >((*this).domains) as *const DomainBaseU8ArbitraryImpl,
                    *get_copy_3_2::<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>(
                        (*this).corpus,
                    ),
                );
                t_4.live()
            });
        }
    }
}

impl SerializeWithDomainTupleClosure<TupleValueTypeElementOfImpl, tuple_1_4> {
    #[inline]
    pub unsafe fn call_value_type(this: *const Self, i: integral_constant<usize>) {
        {
            rt::temp!(t, IRObject);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                <ElementOfImpl<ValueType>>::serialize_corpus(
                    t.p(),
                    get_copy_value_type((*this).domains),
                    *get_copy_tuple_5((*this).corpus),
                );
                t.live()
            });
        }
    }
}

impl SerializeWithDomainTupleClosureWasmOpcode {
    #[inline]
    pub unsafe fn call_float32(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_3, IRObject);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                ElementOfImplWasmOpcode::serialize_corpus(
                    t.p(),
                    get_copy_0_tuple_2::<ElementOfImplWasmOpcode, Domain<Float32>, Domain<Float32>>((*this).domains),
                    *get_copy_0_tuple::<ElementOfImplCorpusType, CopyableAny, CopyableAny>((*this).corpus),
                );
                t.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                Domain::<Float32>::serialize_corpus::<ReversibleMapImplArbitraryFloat32Closure>(
                    t_2.p(),
                    get_copy_1_tuple_2::<ElementOfImplWasmOpcode, Domain<Float32>, Domain<Float32>>((*this).domains),
                    get_copy_1_tuple::<ElementOfImplCorpusType, CopyableAny, CopyableAny>((*this).corpus),
                );
                t_2.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                Domain::<Float32>::serialize_corpus::<ReversibleMapImplArbitraryFloat32Closure>(
                    t_3.p(),
                    get_copy_2_3::<ElementOfImplWasmOpcode, Domain<Float32>, Domain<Float32>, 88>((*this).domains),
                    get_copy_2_2::<ElementOfImplCorpusType, CopyableAny, CopyableAny>((*this).corpus),
                );
                t_3.live()
            });
        }
    }
}

impl SerializeWithDomainTupleClosure<TupleWasmOpcodeElementOfImplFloat32, TupleElementOfImplCorpusTypeCopyableAny> {
    #[inline]
    pub unsafe fn call_wasm_opcode(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                ElementOfImplWasmOpcode::serialize_corpus(
                    t.p(),
                    get_copy_float32_domain_0((*this).domains),
                    *get_copy_copyable_any_element_of_impl_corpus_type_0((*this).corpus),
                );
                t.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                Domain::<Float32>::serialize_corpus::<ReversibleMapImplArbitraryFloat32Closure>(
                    t_2.p(),
                    get_copy_float32_domain_1((*this).domains),
                    get_copy_copyable_any_element_of_impl_corpus_type_1((*this).corpus),
                );
                t_2.live()
            });
        }
    }
}

impl
    SerializeWithDomainTupleClosure<
        TupleWasmOpcodeElementOfImplBool,
        TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    >
{
    #[inline]
    pub unsafe fn call_wasm_opcode_element_of_impl(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_3, IRObject);
            rt::temp!(t_4, IRObject);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                ElementOfImplWasmOpcode::serialize_corpus(
                    t.p(),
                    get_copy_0_4::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains),
                    *get_copy_0_3::<ElementOfImplCorpusType, tuple<CopyableAny, CopyableAny, CopyableAny>, i32, bool>(
                        (*this).corpus,
                    ),
                );
                t.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                AggregateOfImplSimd128DomainSimd128::serialize_corpus(
                    t_2.p(),
                    get_copy_1_4::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains),
                    get_copy_1_3::<ElementOfImplCorpusType, tuple<CopyableAny, CopyableAny, CopyableAny>, i32, bool>(
                        (*this).corpus,
                    ),
                );
                t_2.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                DomainBaseI32InRangeImpl::serialize_corpus(
                    t_3.p(),
                    get_copy_2::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        InRangeImpl<i32>,
                        2,
                        160,
                    >((*this).domains) as *const DomainBaseI32InRangeImpl,
                    *get_copy_2_tuple::<ElementOfImplCorpusType, tuple<CopyableAny, CopyableAny, CopyableAny>, i32, bool>(
                        (*this).corpus,
                    ),
                );
                t_3.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                DomainBaseBoolArbitraryImpl::serialize_corpus(
                    t_4.p(),
                    get_copy_2::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        ArbitraryImplBool,
                        3,
                        296,
                    >((*this).domains) as *const DomainBaseBoolArbitraryImpl,
                    *get_copy_3_2::<ElementOfImplCorpusType, tuple<CopyableAny, CopyableAny, CopyableAny>, i32, bool>(
                        (*this).corpus,
                    ),
                );
                t_4.live()
            });
        }
    }
}

impl SerializeWithDomainTupleClosureFuzzBinopOp {
    #[inline]
    pub unsafe fn call_wasm_opcode_element_of_impl(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_3, IRObject);
            rt::temp!(t_4, IRObject);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                ElementOfImplWasmOpcode::serialize_corpus(
                    t.p(),
                    get_copy_0_4::<
                        ElementOfImplWasmOpcode,
                        ElementOfImplWasmOpcode,
                        Domain<Simd128>,
                        FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
                    >((*this).domains),
                    *get_copy_0_3::<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>(
                        (*this).corpus,
                    ),
                );
                t.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                ElementOfImplWasmOpcode::serialize_corpus(
                    t_2.p(),
                    get_copy_1_4::<
                        ElementOfImplWasmOpcode,
                        ElementOfImplWasmOpcode,
                        Domain<Simd128>,
                        FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
                    >((*this).domains),
                    *get_copy_1_3::<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>(
                        (*this).corpus,
                    ),
                );
                t_2.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                Domain::<Simd128>::serialize_corpus::<ReversibleMapImplArbitrarySimdClosure>(
                    t_3.p(),
                    get_copy_2::<
                        ElementOfImplWasmOpcode,
                        ElementOfImplWasmOpcode,
                        Domain<Simd128>,
                        FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
                        Domain<Simd128>,
                        2,
                        160,
                    >((*this).domains),
                    get_copy_2_tuple::<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>(
                        (*this).corpus,
                    ),
                );
                t_3.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                FilterImpl::<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>::serialize_corpus(
                    t_4.p(),
                    get_copy_2::<
                        ElementOfImplWasmOpcode,
                        ElementOfImplWasmOpcode,
                        Domain<Simd128>,
                        FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
                        FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
                        3,
                        168,
                    >((*this).domains),
                    get_copy_3_2::<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>(
                        (*this).corpus,
                    ),
                );
                t_4.live()
            });
        }
    }
}

impl
    SerializeWithDomainTupleClosure<
        TupleWasmOpcodeElementOfImplSimd128,
        TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
    >
{
    #[inline]
    pub unsafe fn call_usize_3(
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
    ) {
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_3, IRObject);
            rt::temp!(t_4, IRObject);
            rt::temp!(t_5, IRObject);
            rt::temp!(t_6, IRObject);
            rt::temp!(t_7, IRObject);
            rt::temp!(t_8, IRObject);
            rt::temp!(t_9, IRObject);
            rt::temp!(t_10, IRObject);
            rt::temp!(t_11, IRObject);
            rt::temp!(t_12, IRObject);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                ElementOfImplWasmOpcode::serialize_corpus(
                    t.p(),
                    get_copy_0_9::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImplU8,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains),
                    *get_copy_0_9::<
                        ElementOfImplCorpusType,
                        tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                        array<u8, 16>,
                        i32,
                        bool,
                    >((*this).corpus),
                );
                t.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                ElementOfImplWasmOpcode::serialize_corpus(
                    t_2.p(),
                    get_copy_1_9::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImplU8,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains),
                    *get_copy_1_9::<
                        ElementOfImplCorpusType,
                        tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                        array<u8, 16>,
                        i32,
                        bool,
                    >((*this).corpus),
                );
                t_2.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                ElementOfImplWasmOpcode::serialize_corpus(
                    t_3.p(),
                    get_copy_3::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImplU8,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        ElementOfImplWasmOpcode,
                        2,
                        160,
                    >((*this).domains),
                    *get_copy_3::<
                        ElementOfImplCorpusType,
                        tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                        array<u8, 16>,
                        i32,
                        bool,
                        ElementOfImplCorpusType,
                        2,
                        16,
                    >((*this).corpus),
                );
                t_3.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                AggregateOfImplSimd128DomainSimd128Domain::serialize_corpus(
                    t_4.p(),
                    get_copy_3::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImplU8,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        3,
                        240,
                    >((*this).domains),
                    get_copy_3::<
                        ElementOfImplCorpusType,
                        tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                        array<u8, 16>,
                        i32,
                        bool,
                        tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                        3,
                        24,
                    >((*this).corpus),
                );
                t_4.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                AggregateOfImplU8InRangeImplU8::serialize_corpus(
                    t_5.p(),
                    get_copy_3::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImplU8,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        AggregateOfImplU8InRangeImplU8,
                        4,
                        328,
                    >((*this).domains),
                    get_copy_3::<
                        ElementOfImplCorpusType,
                        tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                        array<u8, 16>,
                        i32,
                        bool,
                        array<u8, 16>,
                        4,
                        88,
                    >((*this).corpus),
                );
                t_5.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                AggregateOfImplU8InRangeImplU8::serialize_corpus(
                    t_6.p(),
                    get_copy_3::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImplU8,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        AggregateOfImplU8InRangeImplU8,
                        5,
                        2560,
                    >((*this).domains),
                    get_copy_3::<
                        ElementOfImplCorpusType,
                        tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                        array<u8, 16>,
                        i32,
                        bool,
                        array<u8, 16>,
                        5,
                        104,
                    >((*this).corpus),
                );
                t_6.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                AggregateOfImplU8InRangeImplU8::serialize_corpus(
                    t_7.p(),
                    get_copy_3::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImplU8,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        AggregateOfImplU8InRangeImplU8,
                        6,
                        4792,
                    >((*this).domains),
                    get_copy_3::<
                        ElementOfImplCorpusType,
                        tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                        array<u8, 16>,
                        i32,
                        bool,
                        array<u8, 16>,
                        6,
                        120,
                    >((*this).corpus),
                );
                t_7.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                AggregateOfImplU8InRangeImplU8::serialize_corpus(
                    t_8.p(),
                    get_copy_3::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImplU8,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        AggregateOfImplU8InRangeImplU8,
                        7,
                        7024,
                    >((*this).domains),
                    get_copy_3::<
                        ElementOfImplCorpusType,
                        tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                        array<u8, 16>,
                        i32,
                        bool,
                        array<u8, 16>,
                        7,
                        136,
                    >((*this).corpus),
                );
                t_8.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                AggregateOfImplU8InRangeImplU8::serialize_corpus(
                    t_9.p(),
                    get_copy_3::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImplU8,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        AggregateOfImplU8InRangeImplU8,
                        8,
                        9256,
                    >((*this).domains),
                    get_copy_3::<
                        ElementOfImplCorpusType,
                        tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                        array<u8, 16>,
                        i32,
                        bool,
                        array<u8, 16>,
                        8,
                        152,
                    >((*this).corpus),
                );
                t_9.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                AggregateOfImplU8InRangeImplU8::serialize_corpus(
                    t_10.p(),
                    get_copy_3::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImplU8,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        AggregateOfImplU8InRangeImplU8,
                        9,
                        11488,
                    >((*this).domains),
                    get_copy_3::<
                        ElementOfImplCorpusType,
                        tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                        array<u8, 16>,
                        i32,
                        bool,
                        array<u8, 16>,
                        9,
                        168,
                    >((*this).corpus),
                );
                t_10.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                DomainBaseI32InRangeImpl::serialize_corpus(
                    t_11.p(),
                    get_copy_3::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImplU8,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        InRangeImpl<i32>,
                        10,
                        13720,
                    >((*this).domains) as *const DomainBaseI32InRangeImpl,
                    *get_copy_3::<
                        ElementOfImplCorpusType,
                        tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                        array<u8, 16>,
                        i32,
                        bool,
                        i32,
                        10,
                        184,
                    >((*this).corpus),
                );
                t_11.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                DomainBaseBoolArbitraryImpl::serialize_corpus(
                    t_12.p(),
                    get_copy_3::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImplU8,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        ArbitraryImplBool,
                        11,
                        13856,
                    >((*this).domains) as *const DomainBaseBoolArbitraryImpl,
                    *get_copy_3::<
                        ElementOfImplCorpusType,
                        tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                        array<u8, 16>,
                        i32,
                        bool,
                        bool,
                        11,
                        188,
                    >((*this).corpus),
                );
                t_12.live()
            });
        }
    }
}

impl
    SerializeWithDomainTupleClosure<
        TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl,
        TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    >
{
    #[inline]
    pub unsafe fn call_usize_3(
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
    ) {
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_3, IRObject);
            rt::temp!(t_4, IRObject);
            rt::temp!(t_5, IRObject);
            rt::temp!(t_6, IRObject);
            rt::temp!(t_7, IRObject);
            rt::temp!(t_8, IRObject);
            rt::temp!(t_9, IRObject);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                ElementOfImplWasmOpcode::serialize_corpus(
                    t.p(),
                    get_copy_0_10::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128,
                        OneOfImplI32,
                        InRangeImpl<u8>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains),
                    *get_copy_0_10::<
                        ElementOfImplCorpusType,
                        TupleCopyableAnyCopyableAny,
                        variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
                        u8,
                        i32,
                        bool,
                    >((*this).corpus),
                );
                t.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                ElementOfImplWasmOpcode::serialize_corpus(
                    t_2.p(),
                    get_copy_1_10::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128,
                        OneOfImplI32,
                        InRangeImpl<u8>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains),
                    *get_copy_1_10::<
                        ElementOfImplCorpusType,
                        TupleCopyableAnyCopyableAny,
                        variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
                        u8,
                        i32,
                        bool,
                    >((*this).corpus),
                );
                t_2.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                ElementOfImplWasmOpcode::serialize_corpus(
                    t_3.p(),
                    get_copy_4::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128,
                        OneOfImplI32,
                        InRangeImpl<u8>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        ElementOfImplWasmOpcode,
                        2,
                        160,
                    >((*this).domains),
                    *get_copy_4::<
                        ElementOfImplCorpusType,
                        TupleCopyableAnyCopyableAny,
                        variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
                        u8,
                        i32,
                        bool,
                        ElementOfImplCorpusType,
                        2,
                        16,
                    >((*this).corpus),
                );
                t_3.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                ElementOfImplWasmOpcode::serialize_corpus(
                    t_4.p(),
                    get_copy_4::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128,
                        OneOfImplI32,
                        InRangeImpl<u8>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        ElementOfImplWasmOpcode,
                        3,
                        240,
                    >((*this).domains),
                    *get_copy_4::<
                        ElementOfImplCorpusType,
                        TupleCopyableAnyCopyableAny,
                        variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
                        u8,
                        i32,
                        bool,
                        ElementOfImplCorpusType,
                        3,
                        24,
                    >((*this).corpus),
                );
                t_4.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                AggregateOfImplSimd128::serialize_corpus(
                    t_5.p(),
                    get_copy_4::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128,
                        OneOfImplI32,
                        InRangeImpl<u8>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        AggregateOfImplSimd128,
                        4,
                        320,
                    >((*this).domains),
                    get_copy_4::<
                        ElementOfImplCorpusType,
                        TupleCopyableAnyCopyableAny,
                        variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
                        u8,
                        i32,
                        bool,
                        TupleCopyableAnyCopyableAny,
                        4,
                        32,
                    >((*this).corpus),
                );
                t_5.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                OneOfImplI32::serialize_corpus(
                    t_6.p(),
                    get_copy_4::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128,
                        OneOfImplI32,
                        InRangeImpl<u8>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        OneOfImplI32,
                        5,
                        392,
                    >((*this).domains),
                    get_copy_4::<
                        ElementOfImplCorpusType,
                        TupleCopyableAnyCopyableAny,
                        variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
                        u8,
                        i32,
                        bool,
                        variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
                        5,
                        64,
                    >((*this).corpus),
                );
                t_6.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                DomainBaseU8InRangeImpl::serialize_corpus(
                    t_7.p(),
                    get_copy_4::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128,
                        OneOfImplI32,
                        InRangeImpl<u8>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        InRangeImpl<u8>,
                        6,
                        640,
                    >((*this).domains) as *const DomainBaseU8InRangeImpl,
                    *get_copy_4::<
                        ElementOfImplCorpusType,
                        TupleCopyableAnyCopyableAny,
                        variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
                        u8,
                        i32,
                        bool,
                        u8,
                        6,
                        80,
                    >((*this).corpus),
                );
                t_7.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                DomainBaseI32InRangeImpl::serialize_corpus(
                    t_8.p(),
                    get_copy_4::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128,
                        OneOfImplI32,
                        InRangeImpl<u8>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        InRangeImpl<i32>,
                        7,
                        776,
                    >((*this).domains) as *const DomainBaseI32InRangeImpl,
                    *get_copy_4::<
                        ElementOfImplCorpusType,
                        TupleCopyableAnyCopyableAny,
                        variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
                        u8,
                        i32,
                        bool,
                        i32,
                        7,
                        84,
                    >((*this).corpus),
                );
                t_8.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                DomainBaseBoolArbitraryImpl::serialize_corpus(
                    t_9.p(),
                    get_copy_4::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128,
                        OneOfImplI32,
                        InRangeImpl<u8>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        ArbitraryImplBool,
                        8,
                        912,
                    >((*this).domains) as *const DomainBaseBoolArbitraryImpl,
                    *get_copy_4::<
                        ElementOfImplCorpusType,
                        TupleCopyableAnyCopyableAny,
                        variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
                        u8,
                        i32,
                        bool,
                        bool,
                        8,
                        88,
                    >((*this).corpus),
                );
                t_9.live()
            });
        }
    }
}

impl SerializeWithDomainTupleClosureU8InRangeImpl {
    #[inline]
    pub unsafe fn call_usize_3(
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
    ) {
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_3, IRObject);
            rt::temp!(t_4, IRObject);
            rt::temp!(t_5, IRObject);
            rt::temp!(t_6, IRObject);
            rt::temp!(t_7, IRObject);
            rt::temp!(t_8, IRObject);
            rt::temp!(t_9, IRObject);
            rt::temp!(t_10, IRObject);
            rt::temp!(t_11, IRObject);
            rt::temp!(t_12, IRObject);
            rt::temp!(t_13, IRObject);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                ElementOfImplWasmOpcode::serialize_corpus(
                    t.p(),
                    get_copy_0_8::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>((*this).domains),
                    *get_copy_0_8::<ElementOfImplCorpusType, u8, bool>((*this).corpus),
                );
                t.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                ElementOfImplWasmOpcode::serialize_corpus(
                    t_2.p(),
                    get_copy_1_7::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>((*this).domains),
                    *get_copy_1_7::<ElementOfImplCorpusType, u8, bool>((*this).corpus),
                );
                t_2.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                DomainBaseU8InRangeImpl::serialize_corpus(
                    t_3.p(),
                    get_copy::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, InRangeImpl<u8>, 2, 160>(
                        (*this).domains,
                    ) as *const DomainBaseU8InRangeImpl,
                    *get_copy::<ElementOfImplCorpusType, u8, bool, u8, 2, 16>((*this).corpus),
                );
                t_3.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                DomainBaseU8InRangeImpl::serialize_corpus(
                    t_4.p(),
                    get_copy::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, InRangeImpl<u8>, 3, 296>(
                        (*this).domains,
                    ) as *const DomainBaseU8InRangeImpl,
                    *get_copy::<ElementOfImplCorpusType, u8, bool, u8, 3, 17>((*this).corpus),
                );
                t_4.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                ElementOfImplWasmOpcode::serialize_corpus(
                    t_5.p(),
                    get_copy::<
                        ElementOfImplWasmOpcode,
                        InRangeImpl<u8>,
                        ArbitraryImplBool,
                        ElementOfImplWasmOpcode,
                        4,
                        432,
                    >((*this).domains),
                    *get_copy::<ElementOfImplCorpusType, u8, bool, ElementOfImplCorpusType, 4, 24>((*this).corpus),
                );
                t_5.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                ElementOfImplWasmOpcode::serialize_corpus(
                    t_6.p(),
                    get_copy::<
                        ElementOfImplWasmOpcode,
                        InRangeImpl<u8>,
                        ArbitraryImplBool,
                        ElementOfImplWasmOpcode,
                        5,
                        512,
                    >((*this).domains),
                    *get_copy::<ElementOfImplCorpusType, u8, bool, ElementOfImplCorpusType, 5, 32>((*this).corpus),
                );
                t_6.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                DomainBaseU8InRangeImpl::serialize_corpus(
                    t_7.p(),
                    get_copy::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, InRangeImpl<u8>, 6, 592>(
                        (*this).domains,
                    ) as *const DomainBaseU8InRangeImpl,
                    *get_copy::<ElementOfImplCorpusType, u8, bool, u8, 6, 40>((*this).corpus),
                );
                t_7.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                DomainBaseU8InRangeImpl::serialize_corpus(
                    t_8.p(),
                    get_copy::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, InRangeImpl<u8>, 7, 728>(
                        (*this).domains,
                    ) as *const DomainBaseU8InRangeImpl,
                    *get_copy::<ElementOfImplCorpusType, u8, bool, u8, 7, 41>((*this).corpus),
                );
                t_8.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                ElementOfImplWasmOpcode::serialize_corpus(
                    t_9.p(),
                    get_copy::<
                        ElementOfImplWasmOpcode,
                        InRangeImpl<u8>,
                        ArbitraryImplBool,
                        ElementOfImplWasmOpcode,
                        8,
                        864,
                    >((*this).domains),
                    *get_copy::<ElementOfImplCorpusType, u8, bool, ElementOfImplCorpusType, 8, 48>((*this).corpus),
                );
                t_9.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                DomainBaseU8InRangeImpl::serialize_corpus(
                    t_10.p(),
                    get_copy::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, InRangeImpl<u8>, 9, 944>(
                        (*this).domains,
                    ) as *const DomainBaseU8InRangeImpl,
                    *get_copy::<ElementOfImplCorpusType, u8, bool, u8, 9, 56>((*this).corpus),
                );
                t_10.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                DomainBaseBoolArbitraryImpl::serialize_corpus(
                    t_11.p(),
                    get_copy::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, ArbitraryImplBool, 10, 1080>(
                        (*this).domains,
                    ) as *const DomainBaseBoolArbitraryImpl,
                    *get_copy::<ElementOfImplCorpusType, u8, bool, bool, 10, 57>((*this).corpus),
                );
                t_11.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                ElementOfImplWasmOpcode::serialize_corpus(
                    t_12.p(),
                    get_copy::<
                        ElementOfImplWasmOpcode,
                        InRangeImpl<u8>,
                        ArbitraryImplBool,
                        ElementOfImplWasmOpcode,
                        11,
                        1136,
                    >((*this).domains),
                    *get_copy::<ElementOfImplCorpusType, u8, bool, ElementOfImplCorpusType, 11, 64>((*this).corpus),
                );
                t_12.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                DomainBaseBoolArbitraryImpl::serialize_corpus(
                    t_13.p(),
                    get_copy::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, ArbitraryImplBool, 12, 1216>(
                        (*this).domains,
                    ) as *const DomainBaseBoolArbitraryImpl,
                    *get_copy::<ElementOfImplCorpusType, u8, bool, bool, 12, 72>((*this).corpus),
                );
                t_13.live()
            });
        }
    }
}

impl SerializeWithDomainTupleClosureI32 {
    #[inline]
    pub unsafe fn call_i32_in_range_impl(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_3, IRObject);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                DomainBaseI32InRangeImpl::serialize_corpus(
                    t.p(),
                    get_copy_0_tuple_2::<InRangeImpl<i32>, InRangeImpl<i32>, MapImplI32>((*this).domains)
                        as *const DomainBaseI32InRangeImpl,
                    *get_copy_0_tuple::<i32, i32, tuple_1_3>((*this).corpus),
                );
                t.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                DomainBaseI32InRangeImpl::serialize_corpus(
                    t_2.p(),
                    get_copy_1_tuple_2::<InRangeImpl<i32>, InRangeImpl<i32>, MapImplI32>((*this).domains)
                        as *const DomainBaseI32InRangeImpl,
                    *get_copy_1_tuple::<i32, i32, tuple_1_3>((*this).corpus),
                );
                t_2.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                MapImplI32::serialize_corpus_2::<i32, vector<i32, allocator<i32>>>(
                    t_3.p(),
                    get_copy_2_3::<InRangeImpl<i32>, InRangeImpl<i32>, MapImplI32, 272>((*this).domains),
                    get_copy_2_2::<i32, i32, tuple_1_3>((*this).corpus),
                );
                t_3.live()
            });
        }
    }
}

impl SerializeWithDomainTupleClosure<TupleConstructorOfClosureOneOfImpl, TupleElementOfImplCorpusTypeVariantVariant> {
    #[inline]
    pub unsafe fn call_constructor_of_closure(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                OneOfImplConstructorOfClosure::serialize_corpus(
                    t.p(),
                    get_copy_bool_arbitrary_impl_0((*this).domains),
                    get_copy_bool_0_element_of_impl_corpus_type((*this).corpus),
                );
                t.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                DomainBaseBoolArbitraryImpl::serialize_corpus(
                    t_2.p(),
                    get_copy_bool_arbitrary_impl_1((*this).domains) as *const DomainBaseBoolArbitraryImpl,
                    *get_copy_bool_1_element_of_impl_corpus_type((*this).corpus),
                );
                t_2.live()
            });
        }
    }
}

impl SerializeWithDomainTupleClosure<TupleEdgeSpecSequenceContainerOfImpl, TupleU8ListU8> {
    #[inline]
    pub unsafe fn call_usize_3(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
        i_5: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_3, IRObject);
            rt::temp!(t_4, IRObject);
            rt::temp!(t_5, IRObject);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                ContainerOfImplBaseEdgeSpec::serialize_corpus(
                    t.p(),
                    get_copy_0_7::<
                        SequenceContainerOfImplEdgeSpec,
                        ElementOfImpl<DefaultExportKind>,
                        InRangeImpl<u8>,
                        AggregateOfImplU8ArbitraryImpl,
                        SequenceContainerOfImplStmtSpec,
                    >((*this).domains) as *const ContainerOfImplBaseEdgeSpec,
                    get_copy_0_7::<
                        list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
                        ElementOfImplCorpusType,
                        u8,
                        tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
                        ListElementOfImplCorpusType,
                    >((*this).corpus),
                );
                t.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                <ElementOfImpl<DefaultExportKind>>::serialize_corpus(
                    t_2.p(),
                    get_copy_1_8::<
                        SequenceContainerOfImplEdgeSpec,
                        ElementOfImpl<DefaultExportKind>,
                        InRangeImpl<u8>,
                        AggregateOfImplU8ArbitraryImpl,
                        SequenceContainerOfImplStmtSpec,
                    >((*this).domains),
                    *get_copy_1_8::<
                        list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
                        ElementOfImplCorpusType,
                        u8,
                        tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
                        ListElementOfImplCorpusType,
                    >((*this).corpus),
                );
                t_2.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                DomainBaseU8InRangeImpl::serialize_corpus(
                    t_3.p(),
                    get_copy_tuple::<
                        SequenceContainerOfImplEdgeSpec,
                        ElementOfImpl<DefaultExportKind>,
                        InRangeImpl<u8>,
                        AggregateOfImplU8ArbitraryImpl,
                        SequenceContainerOfImplStmtSpec,
                        InRangeImpl<u8>,
                        2,
                        464,
                    >((*this).domains) as *const DomainBaseU8InRangeImpl,
                    *get_copy_tuple::<
                        list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
                        ElementOfImplCorpusType,
                        u8,
                        tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
                        ListElementOfImplCorpusType,
                        u8,
                        2,
                        32,
                    >((*this).corpus),
                );
                t_3.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                AggregateOfImplU8ArbitraryImpl::serialize_corpus(
                    t_4.p(),
                    get_copy_tuple::<
                        SequenceContainerOfImplEdgeSpec,
                        ElementOfImpl<DefaultExportKind>,
                        InRangeImpl<u8>,
                        AggregateOfImplU8ArbitraryImpl,
                        SequenceContainerOfImplStmtSpec,
                        AggregateOfImplU8ArbitraryImpl,
                        3,
                        600,
                    >((*this).domains),
                    get_copy_tuple::<
                        list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
                        ElementOfImplCorpusType,
                        u8,
                        tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
                        ListElementOfImplCorpusType,
                        tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
                        3,
                        40,
                    >((*this).corpus),
                );
                t_4.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                ContainerOfImplBaseOpKind::serialize_corpus(
                    t_5.p(),
                    get_copy_tuple::<
                        SequenceContainerOfImplEdgeSpec,
                        ElementOfImpl<DefaultExportKind>,
                        InRangeImpl<u8>,
                        AggregateOfImplU8ArbitraryImpl,
                        SequenceContainerOfImplStmtSpec,
                        SequenceContainerOfImplStmtSpec,
                        4,
                        928,
                    >((*this).domains) as *const ContainerOfImplBaseOpKind,
                    get_copy_tuple::<
                        list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
                        ElementOfImplCorpusType,
                        u8,
                        tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
                        ListElementOfImplCorpusType,
                        ListElementOfImplCorpusType,
                        4,
                        64,
                    >((*this).corpus),
                );
                t_5.live()
            });
        }
    }
}

impl SerializeWithDomainTupleClosureSourceModuleSpec {
    #[inline]
    pub unsafe fn call_synthetic_module_kind(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_3, IRObject);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                ContainerOfImplBaseU8InRangeImpl::serialize_corpus(
                    t.p(),
                    get_copy_0_tuple_2::<
                        SequenceContainerOfImplSourceModuleSpec,
                        SequenceContainerOfImplSyntheticModuleKind,
                        SequenceContainerOfImplDriverActionSpec,
                    >((*this).domains) as *const ContainerOfImplBaseU8InRangeImpl,
                    get_copy_0_tuple_2::<
                        list<TupleU8ListU8, allocator<TupleU8ListU8>>,
                        list<ElementOfImplCorpusType, allocator<usize>>,
                        list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
                    >((*this).corpus),
                );
                t.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                ContainerOfImplBaseSyntheticModuleKind::serialize_corpus_synthetic_module_kind(
                    t_2.p(),
                    get_copy_1_tuple_2::<
                        SequenceContainerOfImplSourceModuleSpec,
                        SequenceContainerOfImplSyntheticModuleKind,
                        SequenceContainerOfImplDriverActionSpec,
                    >((*this).domains) as *const ContainerOfImplBaseSyntheticModuleKind,
                    get_copy_1_tuple_2::<
                        list<TupleU8ListU8, allocator<TupleU8ListU8>>,
                        list<ElementOfImplCorpusType, allocator<usize>>,
                        list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
                    >((*this).corpus),
                );
                t_2.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                ContainerOfImplBaseDriverActionSpec::serialize_corpus(
                    t_3.p(),
                    get_copy_2_3::<
                        SequenceContainerOfImplSourceModuleSpec,
                        SequenceContainerOfImplSyntheticModuleKind,
                        SequenceContainerOfImplDriverActionSpec,
                        1880,
                    >((*this).domains) as *const ContainerOfImplBaseDriverActionSpec,
                    get_copy_2_3::<
                        list<TupleU8ListU8, allocator<TupleU8ListU8>>,
                        list<ElementOfImplCorpusType, allocator<usize>>,
                        list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
                        48,
                    >((*this).corpus),
                );
                t_3.live()
            });
        }
    }
}

impl SerializeWithDomainTupleClosureModule {
    #[inline]
    pub unsafe fn call_module(this: *const Self, i: integral_constant<usize>) {
        {
            rt::temp!(t, IRObject);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                ContainerOfImplBaseModule::serialize_corpus_copyable_any::<AggregateOfImplRecursionGroup>(
                    t.p(),
                    get_copy_vector::<Module, Domain<Module>, CopyableAny>((*this).domains)
                        as *const ContainerOfImplBaseModule,
                    get_copy_list_tuple::<CopyableAny>((*this).corpus),
                );
                t.live()
            });
        }
    }
}

impl SerializeWithDomainTupleClosure<TupleSubTypeSequenceContainerOfImpl, TupleVariant> {
    #[inline]
    pub unsafe fn call_sub_type(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                ContainerOfImplBaseSubType::serialize_corpus(
                    t.p(),
                    get_copy_bool_element_of_impl_0((*this).domains) as *const ContainerOfImplBaseSubType,
                    get_copy_element_of_impl_corpus_type_0_variant((*this).corpus),
                );
                t.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                ElementOfImpl::<bool, VectorBool>::serialize_corpus(
                    t_2.p(),
                    get_copy_bool_element_of_impl_1((*this).domains),
                    *get_copy_element_of_impl_corpus_type_1_variant((*this).corpus),
                );
                t_2.live()
            });
        }
    }
}

impl SerializeWithDomainTupleClosureConstructorOfClosure {
    #[inline]
    pub unsafe fn call_val_type(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                ContainerOfImplBaseConstructorOfClosure::serialize_corpus(
                    t.p(),
                    get_copy_sequence_container_of_impl_0::<
                        vector<ValType, allocator<ValType>>,
                        MapImplNumTypeVariant,
                        list<
                            crate::test_::unittests::copies::lib::tuple::TupleElementOfImplCorpusTypeVariant,
                            allocator<crate::test_::unittests::copies::lib::tuple::TupleElementOfImplCorpusTypeVariant>,
                        >,
                        bool,
                        optional<bool>,
                    >((*this).domains) as *const ContainerOfImplBaseConstructorOfClosure,
                    get_copy_list_0::<crate::test_::unittests::copies::lib::tuple::TupleElementOfImplCorpusTypeVariant>(
                        (*this).corpus,
                    ),
                );
                t.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                ContainerOfImplBaseConstructorOfClosure::serialize_corpus(
                    t_2.p(),
                    get_copy_sequence_container_of_impl_1::<
                        vector<ValType, allocator<ValType>>,
                        MapImplNumTypeVariant,
                        list<
                            crate::test_::unittests::copies::lib::tuple::TupleElementOfImplCorpusTypeVariant,
                            allocator<crate::test_::unittests::copies::lib::tuple::TupleElementOfImplCorpusTypeVariant>,
                        >,
                        bool,
                        optional<bool>,
                    >((*this).domains) as *const ContainerOfImplBaseConstructorOfClosure,
                    get_copy_list_1::<crate::test_::unittests::copies::lib::tuple::TupleElementOfImplCorpusTypeVariant>(
                        (*this).corpus,
                    ),
                );
                t_2.live()
            });
        }
    }
}

impl SerializeWithDomainTupleClosure<TupleGenericKind, TupleElementOfImplCorpusTypeVariant> {
    #[inline]
    pub unsafe fn call_shared_flag(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_3, IRObject);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                VariantOfImplGenericKind::serialize_corpus(
                    t.p(),
                    get_copy_0_tuple_2::<VariantOfImplGenericKind, ElementOfImpl<SharedFlag>, ElementOfImpl<Nullability>>(
                        (*this).domains,
                    ),
                    get_copy_0_tuple::<
                        variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
                        ElementOfImplCorpusType,
                        ElementOfImplCorpusType,
                    >((*this).corpus),
                );
                t.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                <ElementOfImpl<SharedFlag>>::serialize_corpus(
                    t_2.p(),
                    get_copy_1_tuple_2::<VariantOfImplGenericKind, ElementOfImpl<SharedFlag>, ElementOfImpl<Nullability>>(
                        (*this).domains,
                    ),
                    *get_copy_1_tuple::<
                        variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
                        ElementOfImplCorpusType,
                        ElementOfImplCorpusType,
                    >((*this).corpus),
                );
                t_2.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                <ElementOfImpl<Nullability>>::serialize_corpus(
                    t_3.p(),
                    get_copy_2_3::<VariantOfImplGenericKind, ElementOfImpl<SharedFlag>, ElementOfImpl<Nullability>, 352>(
                        (*this).domains,
                    ),
                    *get_copy_2_2::<
                        variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
                        ElementOfImplCorpusType,
                        ElementOfImplCorpusType,
                    >((*this).corpus),
                );
                t_3.live()
            });
        }
    }
}

impl SerializeWithDomainTupleClosureFunctionType {
    #[inline]
    pub unsafe fn call_bool(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_3, IRObject);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                VariantOfImplFunctionType::serialize_corpus(
                    t.p(),
                    get_copy_0_tuple_2::<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>((*this).domains),
                    get_copy_0_tuple_2::<
                        VariantElementOfImplCorpusType,
                        bool,
                        variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
                    >((*this).corpus),
                );
                t.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                DomainBaseBoolArbitraryImpl::serialize_corpus(
                    t_2.p(),
                    get_copy_1_tuple_2::<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>((*this).domains)
                        as *const DomainBaseBoolArbitraryImpl,
                    *get_copy_1_tuple_2::<
                        VariantElementOfImplCorpusType,
                        bool,
                        variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
                    >((*this).corpus),
                );
                t_2.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                OneOfImplU32::serialize_corpus(
                    t_3.p(),
                    get_copy_2_3::<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32, 4592>((*this).domains),
                    get_copy_2_3::<
                        VariantElementOfImplCorpusType,
                        bool,
                        variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
                        96,
                    >((*this).corpus),
                );
                t_3.live()
            });
        }
    }
}

impl<T: Copy>
    SerializeWithDomainTupleClosure<
        tuple<InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<T, allocator<T>>>>,
        tuple<ASTNode, CopyableAny, CopyableAny>,
    >
{
    #[inline]
    pub unsafe fn call_usize_3(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_3, IRObject);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                InGrammarImpl::serialize_corpus(
                    t.p(),
                    get_copy_0_tuple_2::<InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<T, allocator<T>>>>(
                        (*this).domains,
                    ),
                    get_copy_0_tuple_2::<ASTNode, CopyableAny, CopyableAny>((*this).corpus),
                );
                t.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                Domain::<Flags<i32, i32, i32>>::serialize_corpus_2(
                    t_2.p(),
                    get_copy_1_tuple_2::<InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<T, allocator<T>>>>(
                        (*this).domains,
                    ),
                    get_copy_1_tuple_2::<ASTNode, CopyableAny, CopyableAny>((*this).corpus),
                );
                t_2.live()
            });
            vector::<IRObject, allocator<IRObject>>::push_back_move_2((*this).subs, {
                Domain::<vector<T, allocator<T>>>::serialize_corpus_2(
                    t_3.p(),
                    get_copy_2_3::<InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<T, allocator<T>>>, 64>(
                        (*this).domains,
                    ),
                    get_copy_2_3::<ASTNode, CopyableAny, CopyableAny, 56>((*this).corpus),
                );
                t_3.live()
            });
        }
    }
}

pub type SerializeWithDomainTupleClosureValue = SerializeWithDomainTupleClosure<
    TupleVector<SequenceContainerOfImplValue>,
    TupleList<list<CopyableAny, allocator<CopyableAny>>>,
>;

pub type SerializeWithDomainTupleClosureThenSettleKind =
    SerializeWithDomainTupleClosure<TupleThenSettleKind, tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>;

pub type SerializeWithDomainTupleClosureFunctionType = SerializeWithDomainTupleClosure<
    tuple<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>,
    TupleElementOfImplCorpusTypeVariantList,
>;

pub type SerializeWithDomainTupleClosurePatternNodeU8 =
    SerializeWithDomainTupleClosure<TuplePatternNodeU8, tuple<ASTNode, CopyableAny, CopyableAny>>;

pub type SerializeWithDomainTupleClosureSimd128Domain = SerializeWithDomainTupleClosure<
    TupleSimd128DomainDomainDomain,
    tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
>;

pub type SerializeWithDomainTupleClosureI32InRangeImpl =
    SerializeWithDomainTupleClosure<TupleI32SetAssociativeContainerOfImpl, TupleListList<list<i32, allocator<i32>>>>;

pub type SerializeWithDomainTupleClosureU8 = SerializeWithDomainTupleClosure<
    TupleElementOfImplArbitraryImpl<ElementOfImpl<DriverActionKind>, ArbitraryImpl<u8>>,
    TupleElementOfImplCorpusTypeU8,
>;

pub type SerializeWithDomainTupleClosureFuzzBinopOp = SerializeWithDomainTupleClosure<
    TupleWasmOpcodeElementOfImplFuzzBinopOp,
    tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>,
>;

pub type SerializeWithDomainTupleClosureFieldType = SerializeWithDomainTupleClosure<
    TupleVector<SequenceContainerOfImplFieldType>,
    TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>,
>;

pub type SerializeWithDomainTupleClosureU8ArbitraryImpl = SerializeWithDomainTupleClosure<
    TupleWrapperKind,
    tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
>;

pub type SerializeWithDomainTupleClosurePatternNodeU16 =
    SerializeWithDomainTupleClosure<TuplePatternNodeU16, tuple<ASTNode, CopyableAny, CopyableAny>>;

pub type SerializeWithDomainTupleClosureConstructorOfClosure = SerializeWithDomainTupleClosure<
    TupleSequenceContainerOfImpl<SequenceContainerOfImplConstructorOfClosureValType>,
    TupleListList<
        list<
            crate::test_::unittests::copies::lib::tuple::TupleElementOfImplCorpusTypeVariant,
            allocator<crate::test_::unittests::copies::lib::tuple::TupleElementOfImplCorpusTypeVariant>,
        >,
    >,
>;

pub type SerializeWithDomainTupleClosureI32 =
    SerializeWithDomainTupleClosure<TupleI32InRangeImpl, tuple<i32, i32, tuple_1_3>>;

pub type SerializeWithDomainTupleClosureU8InRangeImpl = SerializeWithDomainTupleClosure<
    tuple_13<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>,
    tuple_13<ElementOfImplCorpusType, u8, bool>,
>;

pub type SerializeWithDomainTupleClosureRecursionGroup = SerializeWithDomainTupleClosure<
    TupleVector<SequenceContainerOfImplRecursionGroup>,
    TupleList<list<VariantVariant, allocator<VariantVariant>>>,
>;

pub type SerializeWithDomainTupleClosureString = SerializeWithDomainTupleClosure<
    TupleStringMap,
    TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
>;

pub type SerializeWithDomainTupleClosureModule = SerializeWithDomainTupleClosure<
    TupleVector<SequenceContainerOfImplModule>,
    TupleList<list<CopyableAny, allocator<CopyableAny>>>,
>;

pub type SerializeWithDomainTupleClosureSimd128 =
    SerializeWithDomainTupleClosure<TupleSimd128DomainDomain, tuple<CopyableAny, CopyableAny, CopyableAny>>;

pub type SerializeWithDomainTupleClosureWasmOpcode = SerializeWithDomainTupleClosure<
    TupleWasmOpcodeElementOfImplWasmOpcode,
    tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
>;

pub type SerializeWithDomainTupleClosureSourceModuleSpec = SerializeWithDomainTupleClosure<
    tuple<
        SequenceContainerOfImplSourceModuleSpec,
        SequenceContainerOfImplSyntheticModuleKind,
        SequenceContainerOfImplDriverActionSpec,
    >,
    TupleU8ListTupleU8,
>;

pub type SerializeWithDomainTupleClosureI32ArbitraryImpl =
    SerializeWithDomainTupleClosure<TupleAggregateOfImpl<AggregateOfImplI32ArbitraryImpl>, TupleArray<array<i32, 4>>>;

rt::forward!(SerializeWithDomainTupleClosureSimd128Domain as CallWith3I_2<(), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), 0, 0>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = Self::call_simd128_domain);
rt::forward!(SerializeWithDomainTupleClosure<TupleSimd128Domain, TupleCopyableAnyCopyableAny> as CallWithI_2<(), (), (), (), 0, (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), 0>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) = SerializeWithDomainTupleClosure::<TupleSimd128Domain, TupleCopyableAnyCopyableAny>::call_simd128);
rt::forward!(SerializeWithDomainTupleClosure<TupleSimd128AggregateOfImpl, TupleCopyableAnyTupleCopyableAny> as CallWith3I_2<(), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), 0, 0>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = SerializeWithDomainTupleClosure::<TupleSimd128AggregateOfImpl, TupleCopyableAnyTupleCopyableAny>::call_simd128_array);
rt::forward!(SerializeWithDomainTupleClosure<TupleStringArbitraryImplValue, TupleStringBasicStringCopyableAny> as CallWithI_2<(), (), (), (), 0, (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), 0>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) = SerializeWithDomainTupleClosure::<TupleStringArbitraryImplValue, TupleStringBasicStringCopyableAny>::call_string);
rt::forward!(SerializeWithDomainTupleClosure<TupleU8ArbitraryImpl, TupleU8ElementOfImplCorpusType> as CallWithI_2<(), (), (), (), 0, (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), 0>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) = SerializeWithDomainTupleClosure::<TupleU8ArbitraryImpl, TupleU8ElementOfImplCorpusType>::call_u8);
rt::forward!(SerializeWithDomainTupleClosureI32InRangeImpl as CallWithI_2<(), (), (), (), 0, (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), 0>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) = Self::call_i32_set);
rt::forward!(SerializeWithDomainTupleClosureU8 as CallWithI_2<(), (), (), (), 0, (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), 0>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) = Self::call_driver_action_kind);
rt::forward!(SerializeWithDomainTupleClosureU8ArbitraryImpl as CallWith3I_2<(), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), 0, 0>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = Self::call_wrapper_kind);
rt::forward!(SerializeWithDomainTupleClosure<TupleWasmOpcodeElementOfImplFloat32, TupleElementOfImplCorpusTypeCopyableAny> as CallWithI_2<(), (), (), (), 0, (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), 0>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) = SerializeWithDomainTupleClosure::<TupleWasmOpcodeElementOfImplFloat32, TupleElementOfImplCorpusTypeCopyableAny>::call_wasm_opcode);
rt::forward!(SerializeWithDomainTupleClosure<TupleWasmOpcodeElementOfImplBool, TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny> as CallWith3I_2<(), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), 0, 0>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = SerializeWithDomainTupleClosure::<TupleWasmOpcodeElementOfImplBool, TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>::call_wasm_opcode_element_of_impl);
rt::forward!(SerializeWithDomainTupleClosureFuzzBinopOp as CallWith3I_2<(), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), 0, 0>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = Self::call_wasm_opcode_element_of_impl);
rt::forward!(SerializeWithDomainTupleClosure<TupleWasmOpcodeElementOfImplSimd128, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2> as CallWith11I: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>, i_5: integral_constant<usize>, i_6: integral_constant<usize>, i_7: integral_constant<usize>, i_8: integral_constant<usize>, i_9: integral_constant<usize>, i_10: integral_constant<usize>, i_11: integral_constant<usize>, i_12: integral_constant<usize>) = SerializeWithDomainTupleClosure::<TupleWasmOpcodeElementOfImplSimd128, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>::call_usize_3);
rt::forward!(SerializeWithDomainTupleClosure<TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny> as CallWith8I: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>, i_5: integral_constant<usize>, i_6: integral_constant<usize>, i_7: integral_constant<usize>, i_8: integral_constant<usize>, i_9: integral_constant<usize>) = SerializeWithDomainTupleClosure::<TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>::call_usize_3);
rt::forward!(SerializeWithDomainTupleClosureU8InRangeImpl as CallWith12I: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>, i_5: integral_constant<usize>, i_6: integral_constant<usize>, i_7: integral_constant<usize>, i_8: integral_constant<usize>, i_9: integral_constant<usize>, i_10: integral_constant<usize>, i_11: integral_constant<usize>, i_12: integral_constant<usize>, i_13: integral_constant<usize>) = Self::call_usize_3);
rt::forward!(SerializeWithDomainTupleClosure<TupleConstructorOfClosureOneOfImpl, TupleElementOfImplCorpusTypeVariantVariant> as CallWithI_2<(), (), (), (), 0, (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), 0>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) = SerializeWithDomainTupleClosure::<TupleConstructorOfClosureOneOfImpl, TupleElementOfImplCorpusTypeVariantVariant>::call_constructor_of_closure);
rt::forward!(SerializeWithDomainTupleClosure<TupleEdgeSpecSequenceContainerOfImpl, TupleU8ListU8> as CallWith4I: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>, i_5: integral_constant<usize>) = SerializeWithDomainTupleClosure::<TupleEdgeSpecSequenceContainerOfImpl, TupleU8ListU8>::call_usize_3);
rt::forward!(SerializeWithDomainTupleClosure<TupleSubTypeSequenceContainerOfImpl, TupleVariant> as CallWithI_2<(), (), (), (), 0, (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), 0>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) = SerializeWithDomainTupleClosure::<TupleSubTypeSequenceContainerOfImpl, TupleVariant>::call_sub_type);
rt::forward!(SerializeWithDomainTupleClosureConstructorOfClosure as CallWithI_2<(), (), (), (), 0, (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), 0>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) = Self::call_val_type);

/// Parse a corpus given a tuple of domains, skipping the first `skip` subs.
pub unsafe fn parse_with_domain_tuple_tuple_3<T: Copy, U: Copy, V: Copy, Domain0: Copy>(
    ret: *mut optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>,
    domains: *const U,
    obj: *const IRObject,
    mut skip: i32,
) where
    optional_2<V, __optional_move_base<V, __optional_destruct_base<V>>>: rt::Destroy,
    ParseWithDomainTupleClosureUsize<Domain0>:
        Call<T, V, optional_2<V, __optional_move_base<V, __optional_destruct_base<V>>>>,
    Domain0: container_of_impl::ParseCorpus_2<V, (), (), ()>,
    *const U: GetI32Array<Domain0>,
{
    let mut subs = IRObject::subs(obj);
    if !optional::<Span<IRObject>>::to_bool_2(&raw const subs)
        || (*optional::<Span<IRObject>>::arrow_mut(&raw mut subs)).size() != 1usize.wrapping_add(skip as usize)
    {
        *ret = optional_2::<T, __optional_move_base<T, __optional_destruct_base<T>>>::from_nullopt_t(NULLOPT);
        return;
    }
    apply_index_parse_with_domain_tuple_closure_1_2::<T, U, V, Domain0>(
        ret,
        ParseWithDomainTupleClosure::<U> { domains, subs: &raw mut subs, skip: &raw mut skip },
    );
}

pub unsafe fn parse_with_domain_tuple<T: Copy, U: Copy, const N: usize, V: Copy, W: Copy, X: Copy>(
    ret: *mut optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>,
    domains: *const U,
    obj: *const IRObject,
    mut skip: i32,
) where
    *mut optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>:
        domain_core::ApplyIndex<ParseWithDomainTupleClosure<U>, N, V, W, X, (), (), (), ()>,
{
    let mut subs = IRObject::subs(obj);
    if !optional::<Span<IRObject>>::to_bool_2(&raw const subs)
        || (*optional::<Span<IRObject>>::arrow_mut(&raw mut subs)).size() != N.wrapping_add(skip as usize)
    {
        *ret = optional_2::<T, __optional_move_base<T, __optional_destruct_base<T>>>::from_nullopt_t(NULLOPT);
        return;
    }
    <*mut optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>> as domain_core::ApplyIndex<
        ParseWithDomainTupleClosure<U>,
        N,
        V,
        W,
        X,
        (),
        (),
        (),
        (),
    >>::apply_index(ret, ParseWithDomainTupleClosure::<U> { domains, subs: &raw mut subs, skip: &raw mut skip });
}

pub unsafe fn parse_with_domain_tuple_tuple_4<T: Copy, U: Copy, Domain0: Copy, V: Copy>(
    domains: *const T,
    obj: *const IRObject,
    mut skip: i32,
) -> optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>
where
    U: NewWithU<V, V>,
    Domain0: ParseCorpus_2<V>,
    *const T: GetI32Array<Domain0>,
{
    let mut subs = IRObject::subs(obj);
    if !optional::<Span<IRObject>>::to_bool_2(&raw const subs)
        || (*optional::<Span<IRObject>>::arrow_mut(&raw mut subs)).size() != 1usize.wrapping_add(skip as usize)
    {
        return optional_2::<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>::from_nullopt_t(NULLOPT);
    }
    apply_index_parse_with_domain_tuple_closure_1_4::<T, U, Domain0, V>(ParseWithDomainTupleClosure::<T> {
        domains,
        subs: &raw mut subs,
        skip: &raw mut skip,
    })
}

pub unsafe fn parse_with_domain_tuple_tuple<
    T: Copy,
    U: Copy,
    const N: usize,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
>(
    domains: *const T,
    obj: *const IRObject,
    mut skip: i32,
) -> optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>
where
    ParseWithDomainTupleClosure<T>:
        ApplyIndex<optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>, N, V, W, X, Y, Z>,
{
    let mut subs = IRObject::subs(obj);
    if !optional::<Span<IRObject>>::to_bool_2(&raw const subs)
        || (*optional::<Span<IRObject>>::arrow_mut(&raw mut subs)).size() != N.wrapping_add(skip as usize)
    {
        return optional_2::<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>::from_nullopt_t(NULLOPT);
    }
    <ParseWithDomainTupleClosure<T> as ApplyIndex<
        optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>,
        N,
        V,
        W,
        X,
        Y,
        Z,
    >>::apply_index(ParseWithDomainTupleClosure::<T> { domains, subs: &raw mut subs, skip: &raw mut skip })
}

pub unsafe fn parse_with_domain_tuple_num_type(
    domains: *const TupleAggregateOfImpl<AggregateOfImpl_2>,
    obj: *const IRObject,
    mut skip: i32,
) -> optional_2<TupleTuple<tuple_1_4>, OptionalMoveBaseElementOfImplCorpusTypeTuple> {
    let mut subs = IRObject::subs(obj);
    if !optional::<Span<IRObject>>::to_bool_2(&raw const subs)
        || (*optional::<Span<IRObject>>::arrow_mut(&raw mut subs)).size() != 1usize.wrapping_add(skip as usize)
    {
        return optional_2::<TupleTuple<tuple_1_4>, OptionalMoveBaseElementOfImplCorpusTypeTuple>::from_nullopt_t(
            NULLOPT,
        );
    }
    apply_index_parse_with_domain_tuple_closure_1_5(ParseWithDomainTupleClosure::<
        TupleAggregateOfImpl<AggregateOfImpl_2>,
    > {
        domains,
        subs: &raw mut subs,
        skip: &raw mut skip,
    })
}

pub unsafe fn parse_with_domain_tuple_tuple_2<T: Copy, U: Copy, Domain0: Copy, V: Copy, W: Copy>(
    domains: *const T,
    obj: *const IRObject,
    mut skip: i32,
) -> optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>
where
    U: NewWithU<V, V>,
    IRObject: domain_base::ToCorpus<V>,
    *const T: GetI32Array<Domain0>,
{
    let mut subs = IRObject::subs(obj);
    if !optional::<Span<IRObject>>::to_bool_2(&raw const subs)
        || (*optional::<Span<IRObject>>::arrow_mut(&raw mut subs)).size() != 1usize.wrapping_add(skip as usize)
    {
        return optional_2::<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>::from_nullopt_t(NULLOPT);
    }
    apply_index_parse_with_domain_tuple_closure_1::<T, U, Domain0, V, W>(ParseWithDomainTupleClosure::<T> {
        domains,
        subs: &raw mut subs,
        skip: &raw mut skip,
    })
}

pub unsafe fn parse_with_domain_tuple_tuple_5<
    T: Copy,
    U: Copy,
    V: Copy,
    Domain0: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
>(
    ret: *mut optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>,
    domains: *const U,
    obj: *const IRObject,
    mut skip: i32,
) where
    optional_2<V, __optional_move_base<V, __optional_destruct_base<V>>>: rt::Destroy,
    ParseWithDomainTupleClosureUsize<Domain0>:
        Call<T, V, optional_2<V, __optional_move_base<V, __optional_destruct_base<V>>>>,
    ContainerOfImplBase<SequenceContainerOfImpl<W, X, V, Y, Z>, W, X, V, Y, Z>: ParseCorpus_3<V>,
    *const U: GetI32Array<Domain0>,
{
    let mut subs = IRObject::subs(obj);
    if !optional::<Span<IRObject>>::to_bool_2(&raw const subs)
        || (*optional::<Span<IRObject>>::arrow_mut(&raw mut subs)).size() != 1usize.wrapping_add(skip as usize)
    {
        *ret = optional_2::<T, __optional_move_base<T, __optional_destruct_base<T>>>::from_nullopt_t(NULLOPT);
        return;
    }
    apply_index_parse_with_domain_tuple_closure_1_3::<T, U, V, Domain0, W, X, Y, Z>(
        ret,
        ParseWithDomainTupleClosure::<U> { domains, subs: &raw mut subs, skip: &raw mut skip },
    );
}

pub unsafe fn parse_with_domain_tuple_edge_kind(
    domains: *const TupleU8ArbitraryImpl,
    obj: *const IRObject,
    mut skip: i32,
) -> OptionalU8Tuple {
    let mut subs = IRObject::subs(obj);
    if !optional::<Span<IRObject>>::to_bool_2(&raw const subs)
        || (*optional::<Span<IRObject>>::arrow_mut(&raw mut subs)).size() != 2usize.wrapping_add(skip as usize)
    {
        return OptionalU8Tuple::from_nullopt_t(NULLOPT);
    }
    apply_index_parse_with_domain_tuple_closure_2(ParseWithDomainTupleClosure::<TupleU8ArbitraryImpl> {
        domains,
        subs: &raw mut subs,
        skip: &raw mut skip,
    })
}

pub unsafe fn parse_with_domain_tuple_float32(
    ret: *mut OptionalElementOfImplCorpusTypeTupleCopyableAny,
    domains: *const TupleWasmOpcodeElementOfImplWasmOpcode,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::subs(obj);
    if !optional::<Span<IRObject>>::to_bool_2(&raw const subs)
        || (*optional::<Span<IRObject>>::arrow_mut(&raw mut subs)).size() != 3usize.wrapping_add(skip as usize)
    {
        *ret = OptionalElementOfImplCorpusTypeTupleCopyableAny::from_nullopt_t(NULLOPT);
        return;
    }
    apply_index_parse_with_domain_tuple_closure_3(
        ret,
        ParseWithDomainTupleClosure::<TupleWasmOpcodeElementOfImplWasmOpcode> {
            domains,
            subs: &raw mut subs,
            skip: &raw mut skip,
        },
    );
}

pub unsafe fn parse_with_domain_tuple_wasm_opcode(
    ret: *mut OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple,
    domains: *const TupleWasmOpcodeElementOfImplSimd128,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::subs(obj);
    if !optional::<Span<IRObject>>::to_bool_2(&raw const subs)
        || (*optional::<Span<IRObject>>::arrow_mut(&raw mut subs)).size() != 12usize.wrapping_add(skip as usize)
    {
        OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple::construct_from_nullopt_t(ret, NULLOPT);
        return;
    }
    apply_index_12_2::<
        OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple,
        ParseWithDomainTupleClosure<TupleWasmOpcodeElementOfImplSimd128>,
    >(
        ret,
        ParseWithDomainTupleClosure::<TupleWasmOpcodeElementOfImplSimd128> {
            domains,
            subs: &raw mut subs,
            skip: &raw mut skip,
        },
    );
}

pub trait ApplyIndex<T, const N: usize, U, V, W, X, Y>: Sized {
    unsafe fn apply_index(f: Self) -> T;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTupleClosure<T> {
    pub domains: *const T,
    pub subs: *mut optional<Span<IRObject>>,
    pub skip: *mut i32,
}

impl<T: Copy> ParseWithDomainTupleClosure<T> {
    #[inline]
    pub unsafe fn call_4<U: Copy, V: Copy, Domain0: Copy>(
        ret: *mut optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>,
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        optional_2<V, __optional_move_base<V, __optional_destruct_base<V>>>: rt::Destroy,
        ParseWithDomainTupleClosureUsize<Domain0>:
            Call<U, V, optional_2<V, __optional_move_base<V, __optional_destruct_base<V>>>>,
        Domain0: container_of_impl::ParseCorpus_2<V, (), (), ()>,
        *const T: GetI32Array<Domain0>,
    {
        {
            rt::temp!(t, optional_2<V, __optional_move_base<V, __optional_destruct_base<V>>>);
            <ParseWithDomainTupleClosureUsize<Domain0> as Call<
                U,
                V,
                optional_2<V, __optional_move_base<V, __optional_destruct_base<V>>>,
            >>::call(
                ret,
                &ParseWithDomainTupleClosureUsize::<Domain0> { _empty: 0, _of: std::marker::PhantomData },
                {
                    <Domain0 as container_of_impl::ParseCorpus_2<V, (), (), ()>>::parse_corpus(
                        t.p(),
                        <*const T as GetI32Array<Domain0>>::get((*this).domains),
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                    );
                    t.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn call_5<U: Copy, Domain0: Copy, V: Copy>(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>
    where
        U: NewWithU<V, V>,
        Domain0: ParseCorpus_2<V>,
        *const T: GetI32Array<Domain0>,
    {
        ParseWithDomainTupleClosureUsize::<Domain0>::call_optional_2::<V, U>(
            &ParseWithDomainTupleClosureUsize::<Domain0> { _empty: 0, _of: std::marker::PhantomData },
            <Domain0 as ParseCorpus_2<V>>::parse_corpus(
                <*const T as GetI32Array<Domain0>>::get((*this).domains),
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }

    #[inline]
    pub unsafe fn call_2<U: Copy, Domain0: Copy, V: Copy>(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>
    where
        ParseWithDomainTupleClosureUsize<Domain0>: CallBool<V, U>,
        Domain0: container_of_impl::ParseCorpus<V>,
        *const T: GetI32Array<Domain0>,
    {
        <ParseWithDomainTupleClosureUsize<Domain0> as CallBool<V, U>>::call(
            &ParseWithDomainTupleClosureUsize::<Domain0> { _empty: 0, _of: std::marker::PhantomData },
            <Domain0 as container_of_impl::ParseCorpus<V>>::parse_corpus(
                <*const T as GetI32Array<Domain0>>::get((*this).domains),
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }

    #[inline]
    pub unsafe fn call<U: Copy, Domain0: Copy, V: Copy, W: Copy>(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>
    where
        U: NewWithU<V, V>,
        IRObject: domain_base::ToCorpus<V>,
        *const T: GetI32Array<Domain0>,
    {
        ParseWithDomainTupleClosureUsize::<Domain0>::call_optional::<V, U>(
            &ParseWithDomainTupleClosureUsize::<Domain0> { _empty: 0, _of: std::marker::PhantomData },
            DomainBase::<Domain0, V, V, W, W>::parse_corpus(
                <*const T as GetI32Array<Domain0>>::get((*this).domains) as *const DomainBase<Domain0, V, V, W, W>,
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }

    #[inline]
    pub unsafe fn call_6<U: Copy, V: Copy, Domain0: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        ret: *mut optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>,
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        optional_2<V, __optional_move_base<V, __optional_destruct_base<V>>>: rt::Destroy,
        ParseWithDomainTupleClosureUsize<Domain0>:
            Call<U, V, optional_2<V, __optional_move_base<V, __optional_destruct_base<V>>>>,
        ContainerOfImplBase<SequenceContainerOfImpl<W, X, V, Y, Z>, W, X, V, Y, Z>: ParseCorpus_3<V>,
        *const T: GetI32Array<Domain0>,
    {
        {
            rt::temp!(t, optional_2<V, __optional_move_base<V, __optional_destruct_base<V>>>);
            <ParseWithDomainTupleClosureUsize<Domain0> as Call<
                U,
                V,
                optional_2<V, __optional_move_base<V, __optional_destruct_base<V>>>,
            >>::call(
                ret,
                &ParseWithDomainTupleClosureUsize::<Domain0> { _empty: 0, _of: std::marker::PhantomData },
                {
                    <ContainerOfImplBase<SequenceContainerOfImpl<W, X, V, Y, Z>, W, X, V, Y, Z> as ParseCorpus_3<V>>::parse_corpus(t.p(), <*const T as GetI32Array<Domain0>>::get((*this).domains) as *const ContainerOfImplBase<SequenceContainerOfImpl<W, X, V, Y, Z>, W, X, V, Y, Z>, (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)));
                    t.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn call_3<U: Copy, Domain0: Copy, V: Copy, W: Copy>(
        ret: *mut optional_2<
            TupleList<list<U, allocator<U>>>,
            __optional_move_base<
                TupleList<list<U, allocator<U>>>,
                __optional_destruct_base<TupleList<list<U, allocator<U>>>>,
            >,
        >,
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        TupleList<list<U, allocator<U>>>: rt::Destroy,
        list<U, allocator<U>>: rt::Destroy,
        optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>: rt::Destroy,
        optional_2<
            list<U, allocator<U>>,
            __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
        >: rt::Destroy,
        W: container_of_impl::ParseCorpus_2<U, (), (), ()>,
        __list_imp<U, allocator<U>>: CreateNode<U, *mut U, U>,
        *const T: GetI32Array<Domain0>,
    {
        {
            rt::temp!(
                t,
                optional_2<
                    list<U, allocator<U>>,
                    __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
                >
            );
            ParseWithDomainTupleClosureUsize::<Domain0>::call_list::<U>(
                ret,
                &ParseWithDomainTupleClosureUsize::<Domain0> { _empty: 0, _of: std::marker::PhantomData },
                {
                    <ContainerOfImplBase<Domain0, V, W, list<U, allocator<U>>>>::parse_corpus_ir_object(
                        t.p(),
                        <*const T as GetI32Array<Domain0>>::get((*this).domains)
                            as *const ContainerOfImplBase<Domain0, V, W, list<U, allocator<U>>>,
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                    );
                    t.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn call_usize<U: Copy, Domain0: Copy, V: Copy, W: Copy>(
        ret: *mut optional_2<
            TupleListList<list<U, allocator<U>>>,
            __optional_move_base<
                TupleListList<list<U, allocator<U>>>,
                __optional_destruct_base<TupleListList<list<U, allocator<U>>>>,
            >,
        >,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) where
        optional_2<
            list<U, allocator<U>>,
            __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
        >: rt::Destroy,
        ContainerOfImplBase<Domain0, V, W, list<U, allocator<U>>>: ParseCorpus_4<U>,
        *const T: GetI32<Domain0, 0, Domain0, Domain0> + GetI32<Domain0, 1, Domain0, Domain0>,
    {
        {
            rt::temp!(
                t,
                optional_2<
                    list<U, allocator<U>>,
                    __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
                >
            );
            rt::temp!(
                t_2,
                optional_2<
                    list<U, allocator<U>>,
                    __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
                >
            );
            ParseWithDomainTupleClosure0::<Domain0, Domain0>::call_list::<U>(
                ret,
                &ParseWithDomainTupleClosure0::<Domain0, Domain0> { _empty: 0, _of: std::marker::PhantomData },
                {
                    <ContainerOfImplBase<Domain0, V, W, list<U, allocator<U>>> as ParseCorpus_4<U>>::parse_corpus(
                        t.p(),
                        <*const T as GetI32<Domain0, 0, Domain0, Domain0>>::get((*this).domains)
                            as *const ContainerOfImplBase<Domain0, V, W, list<U, allocator<U>>>,
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                    );
                    t.live()
                },
                {
                    <ContainerOfImplBase<Domain0, V, W, list<U, allocator<U>>> as ParseCorpus_4<U>>::parse_corpus(
                        t_2.p(),
                        <*const T as GetI32<Domain0, 1, Domain0, Domain0>>::get((*this).domains)
                            as *const ContainerOfImplBase<Domain0, V, W, list<U, allocator<U>>>,
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_2.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn call_usize_2<U: Copy, Domain0: Copy, Domain1: Copy, V: Copy, W: Copy, X: Copy>(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) -> optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>
    where
        ParseWithDomainTupleClosure0<Domain0, Domain1>: CallU8<V, W, U, optional<W>>,
        Domain0: container_of_impl::ParseCorpus<V>,
        *const T: GetI32<Domain0, 0, Domain0, Domain1> + GetI32<Domain1, 1, Domain0, Domain1>,
        IRObject: domain_base::ToCorpus<W>,
    {
        <ParseWithDomainTupleClosure0<Domain0, Domain1> as CallU8<V, W, U, optional<W>>>::call(
            &ParseWithDomainTupleClosure0::<Domain0, Domain1> { _empty: 0, _of: std::marker::PhantomData },
            <Domain0 as container_of_impl::ParseCorpus<V>>::parse_corpus(
                <*const T as GetI32<Domain0, 0, Domain0, Domain1>>::get((*this).domains),
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
            ),
            DomainBase::<Domain1, W, W, X, X>::parse_corpus(
                <*const T as GetI32<Domain1, 1, Domain0, Domain1>>::get((*this).domains)
                    as *const DomainBase<Domain1, W, W, X, X>,
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }
}

impl ParseWithDomainTupleClosure<TupleSimd128DomainDomainDomain> {
    #[inline]
    pub unsafe fn call_simd128_domain(
        ret: *mut OptionalCopyableAnyTupleCopyableAnyCopyableAny,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, OptionalCopyableAny);
            rt::temp!(t_2, OptionalCopyableAny);
            rt::temp!(t_3, OptionalCopyableAny);
            rt::temp!(t_4, OptionalCopyableAny);
            ParseWithDomainTupleClosureSimd128DomainUsize::call(
                ret,
                &ParseWithDomainTupleClosureSimd128DomainUsize { _empty: 0, _of: std::marker::PhantomData },
                {
                    Domain::<Simd128>::parse_corpus::<ReversibleMapImplArbitrarySimdClosure>(
                        t.p(),
                        get_copy_0_3::<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>(
                            (*this).domains,
                        ),
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                    );
                    t.live()
                },
                {
                    Domain::<Simd128>::parse_corpus::<ReversibleMapImplArbitrarySimdClosure>(
                        t_2.p(),
                        get_copy_1_3::<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>(
                            (*this).domains,
                        ),
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_2.live()
                },
                {
                    Domain::<Simd128>::parse_corpus::<ReversibleMapImplArbitrarySimdClosure>(
                        t_3.p(),
                        get_copy_2_tuple::<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>(
                            (*this).domains,
                        ),
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i_3.to_usize::<2>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_3.live()
                },
                {
                    Domain::<Simd128>::parse_corpus::<ReversibleMapImplArbitrarySimdClosure>(
                        t_4.p(),
                        get_copy_3_2::<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>(
                            (*this).domains,
                        ),
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i_4.to_usize::<3>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_4.live()
                },
            );
        }
    }
}

impl ParseWithDomainTupleClosure<TupleSimd128DomainDomain> {
    #[inline]
    pub unsafe fn call_simd128_domain(
        ret: *mut OptionalCopyableAnyTupleCopyableAnyCopyableAny_2,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, OptionalCopyableAny);
            rt::temp!(t_2, OptionalCopyableAny);
            rt::temp!(t_3, OptionalCopyableAny);
            ParseWithDomainTupleClosureSimd128DomainSimd128::call_simd128(
                ret,
                &ParseWithDomainTupleClosureSimd128DomainSimd128 { _empty: 0, _of: std::marker::PhantomData },
                {
                    Domain::<Simd128>::parse_corpus::<ReversibleMapImplArbitrarySimdClosure>(
                        t.p(),
                        get_copy_0_tuple::<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>((*this).domains),
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                    );
                    t.live()
                },
                {
                    Domain::<Simd128>::parse_corpus::<ReversibleMapImplArbitrarySimdClosure>(
                        t_2.p(),
                        get_copy_1_tuple::<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>((*this).domains),
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_2.live()
                },
                {
                    Domain::<Simd128>::parse_corpus::<ReversibleMapImplArbitrarySimdClosure>(
                        t_3.p(),
                        get_copy_2_2::<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>((*this).domains),
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i_3.to_usize::<2>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_3.live()
                },
            );
        }
    }
}

impl ParseWithDomainTupleClosure<TupleSimd128Domain> {
    #[inline]
    pub unsafe fn call_simd128(
        ret: *mut OptionalCopyableAnyTupleCopyableAny,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, OptionalCopyableAny);
            rt::temp!(t_2, OptionalCopyableAny);
            ParseWithDomainTupleClosure0::<Domain<Simd128>, Domain<Simd128>>::call::<
                TupleCopyableAnyCopyableAny,
                CopyableAny,
            >(
                ret,
                &ParseWithDomainTupleClosure0::<Domain<Simd128>, Domain<Simd128>> {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
                {
                    Domain::<Simd128>::parse_corpus::<ReversibleMapImplArbitrarySimdClosure>(
                        t.p(),
                        get_copy_simd128_0((*this).domains),
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                    );
                    t.live()
                },
                {
                    Domain::<Simd128>::parse_corpus::<ReversibleMapImplArbitrarySimdClosure>(
                        t_2.p(),
                        get_copy_simd128_1((*this).domains),
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_2.live()
                },
            );
        }
    }
}

impl ParseWithDomainTupleClosure<TupleSimd128AggregateOfImpl> {
    #[inline]
    pub unsafe fn call_fuzz_ext_mul_pairwise_tree(
        ret: *mut OptionalCopyableAnyTupleTuple,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, OptionalCopyableAnyTupleCopyableAnyCopyableAny);
            rt::temp!(t_2, OptionalCopyableAny);
            ParseWithDomainTupleClosureFuzzExtMulPairwiseTree::call(
                ret,
                &ParseWithDomainTupleClosureFuzzExtMulPairwiseTree { _empty: 0, _of: std::marker::PhantomData },
                {
                    AggregateOfImplSimd128DomainSimd128Domain::parse_corpus(
                        t.p(),
                        get_copy_0_4::<
                            AggregateOfImplSimd128DomainSimd128Domain,
                            Domain<FuzzExtMulPairwiseTree>,
                            InRangeImpl<i32>,
                            ArbitraryImplBool,
                        >((*this).domains),
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                    );
                    t.live()
                },
                {
                    Domain::<FuzzExtMulPairwiseTree>::parse_corpus_2(
                        t_2.p(),
                        get_copy_1_4::<
                            AggregateOfImplSimd128DomainSimd128Domain,
                            Domain<FuzzExtMulPairwiseTree>,
                            InRangeImpl<i32>,
                            ArbitraryImplBool,
                        >((*this).domains),
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_2.live()
                },
                DomainBaseI32InRangeImpl::parse_corpus(
                    get_copy_2::<
                        AggregateOfImplSimd128DomainSimd128Domain,
                        Domain<FuzzExtMulPairwiseTree>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        InRangeImpl<i32>,
                        2,
                        96,
                    >((*this).domains) as *const DomainBaseI32InRangeImpl,
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_3.to_usize::<2>().wrapping_add(*(*this).skip as usize)),
                ),
                DomainBaseBoolArbitraryImpl::parse_corpus(
                    get_copy_2::<
                        AggregateOfImplSimd128DomainSimd128Domain,
                        Domain<FuzzExtMulPairwiseTree>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        ArbitraryImplBool,
                        3,
                        232,
                    >((*this).domains) as *const DomainBaseBoolArbitraryImpl,
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_4.to_usize::<3>().wrapping_add(*(*this).skip as usize)),
                ),
            );
        }
    }
}

impl ParseWithDomainTupleClosure<TupleAggregateOfImpl<AggregateOfImpl_2>> {
    #[inline]
    pub unsafe fn call_value_type(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> optional_2<TupleTuple<tuple_1_4>, OptionalMoveBaseElementOfImplCorpusTypeTuple> {
        ParseWithDomainTupleClosureUsize::<AggregateOfImpl_2>::call_element_of_impl_corpus_type(
            &ParseWithDomainTupleClosureUsize::<AggregateOfImpl_2> { _empty: 0, _of: std::marker::PhantomData },
            AggregateOfImpl_2::parse_corpus::<optional<usize>>(
                get_copy_aggregate_of_impl::<AggregateOfImpl_2>((*this).domains),
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }
}

impl ParseWithDomainTupleClosure<TupleStringArbitraryImplValue> {
    #[inline]
    pub unsafe fn call_void(
        ret: *mut OptionalStringTupleCopyableAny,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, OptionalStringBasicString);
            rt::temp!(t_2, OptionalCopyableAny);
            ParseWithDomainTupleClosure0::<ArbitraryImplString, Domain<Value>>::call::<
                TupleStringBasicStringCopyableAny,
                string,
            >(
                ret,
                &ParseWithDomainTupleClosure0::<ArbitraryImplString, Domain<Value>> {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
                {
                    ContainerOfImplBaseI8CharTraits::parse_corpus(
                        t.p(),
                        get_copy_value_0((*this).domains) as *const ContainerOfImplBaseI8CharTraits,
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                    );
                    t.live()
                },
                {
                    Domain::<Value>::parse_corpus_2(
                        t_2.p(),
                        get_copy_value_1((*this).domains),
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_2.live()
                },
            );
        }
    }
}

impl ParseWithDomainTupleClosure<TupleU8ArbitraryImpl> {
    #[inline]
    pub unsafe fn call_void(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) -> OptionalU8Tuple {
        ParseWithDomainTupleClosure0::<ArbitraryImpl<u8>, ElementOfImpl<EdgeKind>>::call_optional::<
            u8,
            ElementOfImplCorpusType,
            TupleU8ElementOfImplCorpusType,
        >(
            &ParseWithDomainTupleClosure0::<ArbitraryImpl<u8>, ElementOfImpl<EdgeKind>> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
            DomainBaseU8ArbitraryImpl::parse_corpus(
                get_copy_edge_kind_0((*this).domains) as *const DomainBaseU8ArbitraryImpl,
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
            ),
            <ElementOfImpl<EdgeKind>>::parse_corpus(
                get_copy_edge_kind_1((*this).domains),
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }
}

impl ParseWithDomainTupleClosure<TupleThenSettleKind> {
    #[inline]
    pub unsafe fn call_u8(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) -> OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2 {
        ParseWithDomainTupleClosureU8ArbitraryImpl::call_then_settle_kind(
            &ParseWithDomainTupleClosureU8ArbitraryImpl { _empty: 0, _of: std::marker::PhantomData },
            <ElementOfImpl<ThenSettleKind>>::parse_corpus(
                get_copy_0_tuple_2::<ElementOfImpl<ThenSettleKind>, ElementOfImpl<OpKind>, ArbitraryImpl<u8>>(
                    (*this).domains,
                ),
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
            ),
            <ElementOfImpl<OpKind>>::parse_corpus(
                get_copy_1_tuple_2::<ElementOfImpl<ThenSettleKind>, ElementOfImpl<OpKind>, ArbitraryImpl<u8>>(
                    (*this).domains,
                ),
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
            ),
            DomainBaseU8ArbitraryImpl::parse_corpus(
                get_copy_2_3::<ElementOfImpl<ThenSettleKind>, ElementOfImpl<OpKind>, ArbitraryImpl<u8>, 160>(
                    (*this).domains,
                ) as *const DomainBaseU8ArbitraryImpl,
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i_3.to_usize::<2>().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }
}

impl ParseWithDomainTupleClosure<TupleWrapperKind> {
    #[inline]
    pub unsafe fn call_op_kind(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) -> OptionalElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType {
        ParseWithDomainTupleClosureOpKind::call(
            &ParseWithDomainTupleClosureOpKind { _empty: 0, _of: std::marker::PhantomData },
            <ElementOfImpl<WrapperKind>>::parse_corpus(
                get_copy_0_4::<
                    ElementOfImpl<WrapperKind>,
                    ElementOfImpl<OpKind>,
                    ElementOfImpl<OpKind>,
                    ArbitraryImpl<u8>,
                >((*this).domains),
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
            ),
            <ElementOfImpl<OpKind>>::parse_corpus(
                get_copy_1_4::<
                    ElementOfImpl<WrapperKind>,
                    ElementOfImpl<OpKind>,
                    ElementOfImpl<OpKind>,
                    ArbitraryImpl<u8>,
                >((*this).domains),
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
            ),
            <ElementOfImpl<OpKind>>::parse_corpus(
                get_copy_2::<
                    ElementOfImpl<WrapperKind>,
                    ElementOfImpl<OpKind>,
                    ElementOfImpl<OpKind>,
                    ArbitraryImpl<u8>,
                    ElementOfImpl<OpKind>,
                    2,
                    160,
                >((*this).domains),
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i_3.to_usize::<2>().wrapping_add(*(*this).skip as usize)),
            ),
            DomainBaseU8ArbitraryImpl::parse_corpus(
                get_copy_2::<
                    ElementOfImpl<WrapperKind>,
                    ElementOfImpl<OpKind>,
                    ElementOfImpl<OpKind>,
                    ArbitraryImpl<u8>,
                    ArbitraryImpl<u8>,
                    3,
                    240,
                >((*this).domains) as *const DomainBaseU8ArbitraryImpl,
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i_4.to_usize::<3>().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }
}

impl ParseWithDomainTupleClosure<TupleWasmOpcodeElementOfImplWasmOpcode> {
    #[inline]
    pub unsafe fn call_float32_domain(
        ret: *mut OptionalElementOfImplCorpusTypeTupleCopyableAny,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, OptionalCopyableAny);
            rt::temp!(t_2, OptionalCopyableAny);
            ParseWithDomainTupleClosureFloat32::call_wasm_opcode(
                ret,
                &ParseWithDomainTupleClosureFloat32 { _empty: 0, _of: std::marker::PhantomData },
                ElementOfImplWasmOpcode::parse_corpus(
                    get_copy_0_tuple_2::<ElementOfImplWasmOpcode, Domain<Float32>, Domain<Float32>>((*this).domains),
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                ),
                {
                    Domain::<Float32>::parse_corpus::<ReversibleMapImplArbitraryFloat32Closure>(
                        t.p(),
                        get_copy_1_tuple_2::<ElementOfImplWasmOpcode, Domain<Float32>, Domain<Float32>>(
                            (*this).domains,
                        ),
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
                    );
                    t.live()
                },
                {
                    Domain::<Float32>::parse_corpus::<ReversibleMapImplArbitraryFloat32Closure>(
                        t_2.p(),
                        get_copy_2_3::<ElementOfImplWasmOpcode, Domain<Float32>, Domain<Float32>, 88>((*this).domains),
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i_3.to_usize::<2>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_2.live()
                },
            );
        }
    }
}

impl ParseWithDomainTupleClosure<TupleWasmOpcodeElementOfImplFloat32> {
    #[inline]
    pub unsafe fn call_float32(
        ret: *mut OptionalElementOfImplCorpusTypeTupleCopyableAny_2,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, OptionalCopyableAny);
            ParseWithDomainTupleClosure0::<ElementOfImplWasmOpcode, Domain<Float32>>::call_usize(
                ret,
                &ParseWithDomainTupleClosure0::<ElementOfImplWasmOpcode, Domain<Float32>> {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
                ElementOfImplWasmOpcode::parse_corpus(
                    get_copy_float32_domain_0((*this).domains),
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                ),
                {
                    Domain::<Float32>::parse_corpus::<ReversibleMapImplArbitraryFloat32Closure>(
                        t.p(),
                        get_copy_float32_domain_1((*this).domains),
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
                    );
                    t.live()
                },
            );
        }
    }
}

impl ParseWithDomainTupleClosure<TupleWasmOpcodeElementOfImplBool> {
    #[inline]
    pub unsafe fn call_simd128_array(
        ret: *mut OptionalElementOfImplCorpusTypeTupleBool,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, OptionalCopyableAnyTupleCopyableAnyCopyableAny_2);
            ParseWithDomainTupleClosureSimd128Array::call(
                ret,
                &ParseWithDomainTupleClosureSimd128Array { _empty: 0, _of: std::marker::PhantomData },
                ElementOfImplWasmOpcode::parse_corpus(
                    get_copy_0_4::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains),
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                ),
                {
                    AggregateOfImplSimd128DomainSimd128::parse_corpus(
                        t.p(),
                        get_copy_1_4::<
                            ElementOfImplWasmOpcode,
                            AggregateOfImplSimd128DomainSimd128,
                            InRangeImpl<i32>,
                            ArbitraryImplBool,
                        >((*this).domains),
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
                    );
                    t.live()
                },
                DomainBaseI32InRangeImpl::parse_corpus(
                    get_copy_2::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        InRangeImpl<i32>,
                        2,
                        160,
                    >((*this).domains) as *const DomainBaseI32InRangeImpl,
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_3.to_usize::<2>().wrapping_add(*(*this).skip as usize)),
                ),
                DomainBaseBoolArbitraryImpl::parse_corpus(
                    get_copy_2::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        ArbitraryImplBool,
                        3,
                        296,
                    >((*this).domains) as *const DomainBaseBoolArbitraryImpl,
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_4.to_usize::<3>().wrapping_add(*(*this).skip as usize)),
                ),
            );
        }
    }
}

impl ParseWithDomainTupleClosure<TupleWasmOpcodeElementOfImplFuzzBinopOp> {
    #[inline]
    pub unsafe fn call_wasm_opcode(
        ret: *mut OptionalElementOfImplCorpusTypeTupleCopyableAny_3,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, OptionalCopyableAny);
            rt::temp!(t_2, OptionalCopyableAny);
            ParseWithDomainTupleClosureWasmOpcodeUsize::call(
                ret,
                &ParseWithDomainTupleClosureWasmOpcodeUsize { _empty: 0, _of: std::marker::PhantomData },
                ElementOfImplWasmOpcode::parse_corpus(
                    get_copy_0_4::<
                        ElementOfImplWasmOpcode,
                        ElementOfImplWasmOpcode,
                        Domain<Simd128>,
                        FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
                    >((*this).domains),
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                ),
                ElementOfImplWasmOpcode::parse_corpus(
                    get_copy_1_4::<
                        ElementOfImplWasmOpcode,
                        ElementOfImplWasmOpcode,
                        Domain<Simd128>,
                        FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
                    >((*this).domains),
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
                ),
                {
                    Domain::<Simd128>::parse_corpus::<ReversibleMapImplArbitrarySimdClosure>(
                        t.p(),
                        get_copy_2::<
                            ElementOfImplWasmOpcode,
                            ElementOfImplWasmOpcode,
                            Domain<Simd128>,
                            FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
                            Domain<Simd128>,
                            2,
                            160,
                        >((*this).domains),
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i_3.to_usize::<2>().wrapping_add(*(*this).skip as usize)),
                    );
                    t.live()
                },
                {
                    FilterImpl::<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>::parse_corpus(
                        t_2.p(),
                        get_copy_2::<
                            ElementOfImplWasmOpcode,
                            ElementOfImplWasmOpcode,
                            Domain<Simd128>,
                            FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
                            FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
                            3,
                            168,
                        >((*this).domains),
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i_4.to_usize::<3>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_2.live()
                },
            );
        }
    }
}

impl ParseWithDomainTupleClosure<TupleWasmOpcodeElementOfImplSimd128> {
    #[inline]
    pub unsafe fn call_usize_3(
        ret: *mut OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple,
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
    ) {
        {
            rt::temp!(t, OptionalCopyableAnyTupleCopyableAnyCopyableAny);
            ParseWithDomainTupleClosureUsizeU8Array::call(
                ret,
                &ParseWithDomainTupleClosureUsizeU8Array { _empty: 0 },
                ElementOfImplWasmOpcode::parse_corpus(
                    get_copy_0_9::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImplU8,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains),
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                ),
                ElementOfImplWasmOpcode::parse_corpus(
                    get_copy_1_9::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImplU8,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains),
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
                ),
                ElementOfImplWasmOpcode::parse_corpus(
                    get_copy_3::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImplU8,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        ElementOfImplWasmOpcode,
                        2,
                        160,
                    >((*this).domains),
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_3.to_usize::<2>().wrapping_add(*(*this).skip as usize)),
                ),
                {
                    AggregateOfImplSimd128DomainSimd128Domain::parse_corpus(
                        t.p(),
                        get_copy_3::<
                            ElementOfImplWasmOpcode,
                            AggregateOfImplSimd128DomainSimd128Domain,
                            AggregateOfImplU8InRangeImplU8,
                            InRangeImpl<i32>,
                            ArbitraryImplBool,
                            AggregateOfImplSimd128DomainSimd128Domain,
                            3,
                            240,
                        >((*this).domains),
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i_4.to_usize::<3>().wrapping_add(*(*this).skip as usize)),
                    );
                    t.live()
                },
                AggregateOfImplU8InRangeImplU8::parse_corpus(
                    get_copy_3::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImplU8,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        AggregateOfImplU8InRangeImplU8,
                        4,
                        328,
                    >((*this).domains),
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_5.to_usize::<4>().wrapping_add(*(*this).skip as usize)),
                ),
                AggregateOfImplU8InRangeImplU8::parse_corpus(
                    get_copy_3::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImplU8,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        AggregateOfImplU8InRangeImplU8,
                        5,
                        2560,
                    >((*this).domains),
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_6.to_usize::<5>().wrapping_add(*(*this).skip as usize)),
                ),
                AggregateOfImplU8InRangeImplU8::parse_corpus(
                    get_copy_3::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImplU8,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        AggregateOfImplU8InRangeImplU8,
                        6,
                        4792,
                    >((*this).domains),
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_7.to_usize::<6>().wrapping_add(*(*this).skip as usize)),
                ),
                AggregateOfImplU8InRangeImplU8::parse_corpus(
                    get_copy_3::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImplU8,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        AggregateOfImplU8InRangeImplU8,
                        7,
                        7024,
                    >((*this).domains),
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_8.to_usize::<7>().wrapping_add(*(*this).skip as usize)),
                ),
                AggregateOfImplU8InRangeImplU8::parse_corpus(
                    get_copy_3::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImplU8,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        AggregateOfImplU8InRangeImplU8,
                        8,
                        9256,
                    >((*this).domains),
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_9.to_usize::<8>().wrapping_add(*(*this).skip as usize)),
                ),
                AggregateOfImplU8InRangeImplU8::parse_corpus(
                    get_copy_3::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImplU8,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        AggregateOfImplU8InRangeImplU8,
                        9,
                        11488,
                    >((*this).domains),
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_10.to_usize::<9>().wrapping_add(*(*this).skip as usize)),
                ),
                DomainBaseI32InRangeImpl::parse_corpus(
                    get_copy_3::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImplU8,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        InRangeImpl<i32>,
                        10,
                        13720,
                    >((*this).domains) as *const DomainBaseI32InRangeImpl,
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_11.to_usize::<10>().wrapping_add(*(*this).skip as usize)),
                ),
                DomainBaseBoolArbitraryImpl::parse_corpus(
                    get_copy_3::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImplU8,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        ArbitraryImplBool,
                        11,
                        13856,
                    >((*this).domains) as *const DomainBaseBoolArbitraryImpl,
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_12.to_usize::<11>().wrapping_add(*(*this).skip as usize)),
                ),
            );
        }
    }
}

impl ParseWithDomainTupleClosure<TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl> {
    #[inline]
    pub unsafe fn call_usize_3(
        ret: *mut OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType,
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
    ) {
        {
            rt::temp!(t, OptionalCopyableAnyTupleCopyableAny);
            ParseWithDomainTupleClosureUsizeI32::call(
                ret,
                &ParseWithDomainTupleClosureUsizeI32 { _empty: 0 },
                ElementOfImplWasmOpcode::parse_corpus(
                    get_copy_0_10::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128,
                        OneOfImplI32,
                        InRangeImpl<u8>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains),
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                ),
                ElementOfImplWasmOpcode::parse_corpus(
                    get_copy_1_10::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128,
                        OneOfImplI32,
                        InRangeImpl<u8>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains),
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
                ),
                ElementOfImplWasmOpcode::parse_corpus(
                    get_copy_4::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128,
                        OneOfImplI32,
                        InRangeImpl<u8>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        ElementOfImplWasmOpcode,
                        2,
                        160,
                    >((*this).domains),
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_3.to_usize::<2>().wrapping_add(*(*this).skip as usize)),
                ),
                ElementOfImplWasmOpcode::parse_corpus(
                    get_copy_4::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128,
                        OneOfImplI32,
                        InRangeImpl<u8>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        ElementOfImplWasmOpcode,
                        3,
                        240,
                    >((*this).domains),
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_4.to_usize::<3>().wrapping_add(*(*this).skip as usize)),
                ),
                {
                    AggregateOfImplSimd128::parse_corpus::<(), (), ()>(
                        t.p(),
                        get_copy_4::<
                            ElementOfImplWasmOpcode,
                            AggregateOfImplSimd128,
                            OneOfImplI32,
                            InRangeImpl<u8>,
                            InRangeImpl<i32>,
                            ArbitraryImplBool,
                            AggregateOfImplSimd128,
                            4,
                            320,
                        >((*this).domains),
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i_5.to_usize::<4>().wrapping_add(*(*this).skip as usize)),
                    );
                    t.live()
                },
                OneOfImplI32::parse_corpus(
                    get_copy_4::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128,
                        OneOfImplI32,
                        InRangeImpl<u8>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        OneOfImplI32,
                        5,
                        392,
                    >((*this).domains),
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_6.to_usize::<5>().wrapping_add(*(*this).skip as usize)),
                ),
                DomainBaseU8InRangeImpl::parse_corpus(
                    get_copy_4::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128,
                        OneOfImplI32,
                        InRangeImpl<u8>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        InRangeImpl<u8>,
                        6,
                        640,
                    >((*this).domains) as *const DomainBaseU8InRangeImpl,
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_7.to_usize::<6>().wrapping_add(*(*this).skip as usize)),
                ),
                DomainBaseI32InRangeImpl::parse_corpus(
                    get_copy_4::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128,
                        OneOfImplI32,
                        InRangeImpl<u8>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        InRangeImpl<i32>,
                        7,
                        776,
                    >((*this).domains) as *const DomainBaseI32InRangeImpl,
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_8.to_usize::<7>().wrapping_add(*(*this).skip as usize)),
                ),
                DomainBaseBoolArbitraryImpl::parse_corpus(
                    get_copy_4::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128,
                        OneOfImplI32,
                        InRangeImpl<u8>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        ArbitraryImplBool,
                        8,
                        912,
                    >((*this).domains) as *const DomainBaseBoolArbitraryImpl,
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_9.to_usize::<8>().wrapping_add(*(*this).skip as usize)),
                ),
            );
        }
    }
}

impl ParseWithDomainTupleClosureWasmOpcodeWasmOpcode {
    #[inline]
    pub unsafe fn call_usize_3(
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
    ) -> OptionalElementOfImplCorpusTypeTupleU8U8 {
        ParseWithDomainTupleClosureUsizeU8InRangeImpl::call(
            &ParseWithDomainTupleClosureUsizeU8InRangeImpl { _empty: 0 },
            ElementOfImplWasmOpcode::parse_corpus(
                get_copy_0_8::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>((*this).domains),
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
            ),
            ElementOfImplWasmOpcode::parse_corpus(
                get_copy_1_7::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>((*this).domains),
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
            ),
            DomainBaseU8InRangeImpl::parse_corpus(
                get_copy::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, InRangeImpl<u8>, 2, 160>(
                    (*this).domains,
                ) as *const DomainBaseU8InRangeImpl,
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i_3.to_usize::<2>().wrapping_add(*(*this).skip as usize)),
            ),
            DomainBaseU8InRangeImpl::parse_corpus(
                get_copy::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, InRangeImpl<u8>, 3, 296>(
                    (*this).domains,
                ) as *const DomainBaseU8InRangeImpl,
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i_4.to_usize::<3>().wrapping_add(*(*this).skip as usize)),
            ),
            ElementOfImplWasmOpcode::parse_corpus(
                get_copy::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, ElementOfImplWasmOpcode, 4, 432>(
                    (*this).domains,
                ),
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i_5.to_usize::<4>().wrapping_add(*(*this).skip as usize)),
            ),
            ElementOfImplWasmOpcode::parse_corpus(
                get_copy::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, ElementOfImplWasmOpcode, 5, 512>(
                    (*this).domains,
                ),
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i_6.to_usize::<5>().wrapping_add(*(*this).skip as usize)),
            ),
            DomainBaseU8InRangeImpl::parse_corpus(
                get_copy::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, InRangeImpl<u8>, 6, 592>(
                    (*this).domains,
                ) as *const DomainBaseU8InRangeImpl,
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i_7.to_usize::<6>().wrapping_add(*(*this).skip as usize)),
            ),
            DomainBaseU8InRangeImpl::parse_corpus(
                get_copy::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, InRangeImpl<u8>, 7, 728>(
                    (*this).domains,
                ) as *const DomainBaseU8InRangeImpl,
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i_8.to_usize::<7>().wrapping_add(*(*this).skip as usize)),
            ),
            ElementOfImplWasmOpcode::parse_corpus(
                get_copy::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, ElementOfImplWasmOpcode, 8, 864>(
                    (*this).domains,
                ),
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i_9.to_usize::<8>().wrapping_add(*(*this).skip as usize)),
            ),
            DomainBaseU8InRangeImpl::parse_corpus(
                get_copy::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, InRangeImpl<u8>, 9, 944>(
                    (*this).domains,
                ) as *const DomainBaseU8InRangeImpl,
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i_10.to_usize::<9>().wrapping_add(*(*this).skip as usize)),
            ),
            DomainBaseBoolArbitraryImpl::parse_corpus(
                get_copy::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, ArbitraryImplBool, 10, 1080>(
                    (*this).domains,
                ) as *const DomainBaseBoolArbitraryImpl,
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i_11.to_usize::<10>().wrapping_add(*(*this).skip as usize)),
            ),
            ElementOfImplWasmOpcode::parse_corpus(
                get_copy::<
                    ElementOfImplWasmOpcode,
                    InRangeImpl<u8>,
                    ArbitraryImplBool,
                    ElementOfImplWasmOpcode,
                    11,
                    1136,
                >((*this).domains),
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i_12.to_usize::<11>().wrapping_add(*(*this).skip as usize)),
            ),
            DomainBaseBoolArbitraryImpl::parse_corpus(
                get_copy::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, ArbitraryImplBool, 12, 1216>(
                    (*this).domains,
                ) as *const DomainBaseBoolArbitraryImpl,
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i_13.to_usize::<12>().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }
}

impl ParseWithDomainTupleClosure<TupleI32InRangeImpl> {
    #[inline]
    pub unsafe fn call_arbitrary_binop_structure_closure(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) -> OptionalI32TupleI32 {
        ParseWithDomainTupleClosureArbitraryBinopStructureClosure::call_i32(
            &ParseWithDomainTupleClosureArbitraryBinopStructureClosure { _empty: 0, _of: std::marker::PhantomData },
            DomainBaseI32InRangeImpl::parse_corpus(
                get_copy_0_tuple_2::<InRangeImpl<i32>, InRangeImpl<i32>, MapImplI32>((*this).domains)
                    as *const DomainBaseI32InRangeImpl,
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
            ),
            DomainBaseI32InRangeImpl::parse_corpus(
                get_copy_1_tuple_2::<InRangeImpl<i32>, InRangeImpl<i32>, MapImplI32>((*this).domains)
                    as *const DomainBaseI32InRangeImpl,
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
            ),
            MapImplI32::parse_corpus::<i32, vector<i32, allocator<i32>>>(
                get_copy_2_3::<InRangeImpl<i32>, InRangeImpl<i32>, MapImplI32, 272>((*this).domains),
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i_3.to_usize::<2>().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }
}

impl ParseWithDomainTupleClosure<TupleEdgeSpecSequenceContainerOfImpl> {
    #[inline]
    pub unsafe fn call_edge_spec(
        ret: *mut OptionalU8TupleList_2,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
        i_5: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, OptionalU8List);
            rt::temp!(t_2, OptionalElementOfImplCorpusTypeListElementOfImplCorpusType);
            ParseWithDomainTupleClosureEdgeSpec::call(
                ret,
                &ParseWithDomainTupleClosureEdgeSpec { _empty: 0 },
                {
                    ContainerOfImplBaseEdgeSpec::parse_corpus(
                        t.p(),
                        get_copy_0_7::<
                            SequenceContainerOfImplEdgeSpec,
                            ElementOfImpl<DefaultExportKind>,
                            InRangeImpl<u8>,
                            AggregateOfImplU8ArbitraryImpl,
                            SequenceContainerOfImplStmtSpec,
                        >((*this).domains) as *const ContainerOfImplBaseEdgeSpec,
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                    );
                    t.live()
                },
                <ElementOfImpl<DefaultExportKind>>::parse_corpus(
                    get_copy_1_8::<
                        SequenceContainerOfImplEdgeSpec,
                        ElementOfImpl<DefaultExportKind>,
                        InRangeImpl<u8>,
                        AggregateOfImplU8ArbitraryImpl,
                        SequenceContainerOfImplStmtSpec,
                    >((*this).domains),
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
                ),
                DomainBaseU8InRangeImpl::parse_corpus(
                    get_copy_tuple::<
                        SequenceContainerOfImplEdgeSpec,
                        ElementOfImpl<DefaultExportKind>,
                        InRangeImpl<u8>,
                        AggregateOfImplU8ArbitraryImpl,
                        SequenceContainerOfImplStmtSpec,
                        InRangeImpl<u8>,
                        2,
                        464,
                    >((*this).domains) as *const DomainBaseU8InRangeImpl,
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_3.to_usize::<2>().wrapping_add(*(*this).skip as usize)),
                ),
                AggregateOfImplU8ArbitraryImpl::parse_corpus_then_export_spec(
                    get_copy_tuple::<
                        SequenceContainerOfImplEdgeSpec,
                        ElementOfImpl<DefaultExportKind>,
                        InRangeImpl<u8>,
                        AggregateOfImplU8ArbitraryImpl,
                        SequenceContainerOfImplStmtSpec,
                        AggregateOfImplU8ArbitraryImpl,
                        3,
                        600,
                    >((*this).domains),
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_4.to_usize::<3>().wrapping_add(*(*this).skip as usize)),
                ),
                {
                    ContainerOfImplBaseOpKind::parse_corpus(
                        t_2.p(),
                        get_copy_tuple::<
                            SequenceContainerOfImplEdgeSpec,
                            ElementOfImpl<DefaultExportKind>,
                            InRangeImpl<u8>,
                            AggregateOfImplU8ArbitraryImpl,
                            SequenceContainerOfImplStmtSpec,
                            SequenceContainerOfImplStmtSpec,
                            4,
                            928,
                        >((*this).domains) as *const ContainerOfImplBaseOpKind,
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i_5.to_usize::<4>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_2.live()
                },
            );
        }
    }
}

impl
    ParseWithDomainTupleClosure<
        tuple<
            SequenceContainerOfImplSourceModuleSpec,
            SequenceContainerOfImplSyntheticModuleKind,
            SequenceContainerOfImplDriverActionSpec,
        >,
    >
{
    #[inline]
    pub unsafe fn call_driver_action_spec(
        ret: *mut OptionalU8TupleList,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, OptionalU8ListTuple);
            rt::temp!(t_2, OptionalElementOfImplCorpusTypeList);
            rt::temp!(t_3, OptionalElementOfImplCorpusTypeListU8);
            ParseWithDomainTupleClosure_2::<
                SequenceContainerOfImplSourceModuleSpec,
                SequenceContainerOfImplSyntheticModuleKind,
                SequenceContainerOfImplDriverActionSpec,
            >::call::<
                list<TupleU8ListU8, allocator<TupleU8ListU8>>,
                list<ElementOfImplCorpusType, allocator<usize>>,
                list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
            >(
                ret,
                &ParseWithDomainTupleClosure_2::<
                    SequenceContainerOfImplSourceModuleSpec,
                    SequenceContainerOfImplSyntheticModuleKind,
                    SequenceContainerOfImplDriverActionSpec,
                > {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
                {
                    ContainerOfImplBaseU8InRangeImpl::parse_corpus_source_module_spec(
                        t.p(),
                        get_copy_0_tuple_2::<
                            SequenceContainerOfImplSourceModuleSpec,
                            SequenceContainerOfImplSyntheticModuleKind,
                            SequenceContainerOfImplDriverActionSpec,
                        >((*this).domains) as *const ContainerOfImplBaseU8InRangeImpl,
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                    );
                    t.live()
                },
                {
                    ContainerOfImplBaseSyntheticModuleKind::parse_corpus_synthetic_module_kind(
                        t_2.p(),
                        get_copy_1_tuple_2::<
                            SequenceContainerOfImplSourceModuleSpec,
                            SequenceContainerOfImplSyntheticModuleKind,
                            SequenceContainerOfImplDriverActionSpec,
                        >((*this).domains) as *const ContainerOfImplBaseSyntheticModuleKind,
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_2.live()
                },
                {
                    ContainerOfImplBaseDriverActionSpec::parse_corpus(
                        t_3.p(),
                        get_copy_2_3::<
                            SequenceContainerOfImplSourceModuleSpec,
                            SequenceContainerOfImplSyntheticModuleKind,
                            SequenceContainerOfImplDriverActionSpec,
                            1880,
                        >((*this).domains) as *const ContainerOfImplBaseDriverActionSpec,
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i_3.to_usize::<2>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_3.live()
                },
            );
        }
    }
}

impl ParseWithDomainTupleClosure<TupleSubTypeSequenceContainerOfImpl> {
    #[inline]
    pub unsafe fn call_constructor_of_closure(
        ret: *mut OptionalTupleList,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, OptionalVariantTuple);
            ParseWithDomainTupleClosure0::<
                SequenceContainerOfImplConstructorOfClosureSubType,
                ElementOfImpl<bool, VectorBool>,
            >::call(
                ret,
                &ParseWithDomainTupleClosure0::<
                    SequenceContainerOfImplConstructorOfClosureSubType,
                    ElementOfImpl<bool, VectorBool>,
                > {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
                {
                    ContainerOfImplBaseSubType::parse_corpus_sub_type(
                        t.p(),
                        get_copy_bool_element_of_impl_0((*this).domains) as *const ContainerOfImplBaseSubType,
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                    );
                    t.live()
                },
                ElementOfImpl::<bool, VectorBool>::parse_corpus(
                    get_copy_bool_element_of_impl_1((*this).domains),
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
                ),
            );
        }
    }
}

impl ParseWithDomainTupleClosure<TupleGenericKind> {
    #[inline]
    pub unsafe fn call_nullability(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) -> OptionalElementOfImplCorpusTypeTuple_2 {
        ParseWithDomainTupleClosureNullability::call_generic_kind(
            &ParseWithDomainTupleClosureNullability { _empty: 0, _of: std::marker::PhantomData },
            VariantOfImplGenericKind::parse_corpus(
                get_copy_0_tuple_2::<VariantOfImplGenericKind, ElementOfImpl<SharedFlag>, ElementOfImpl<Nullability>>(
                    (*this).domains,
                ),
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
            ),
            <ElementOfImpl<SharedFlag>>::parse_corpus(
                get_copy_1_tuple_2::<VariantOfImplGenericKind, ElementOfImpl<SharedFlag>, ElementOfImpl<Nullability>>(
                    (*this).domains,
                ),
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
            ),
            <ElementOfImpl<Nullability>>::parse_corpus(
                get_copy_2_3::<VariantOfImplGenericKind, ElementOfImpl<SharedFlag>, ElementOfImpl<Nullability>, 352>(
                    (*this).domains,
                ),
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i_3.to_usize::<2>().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }
}

impl ParseWithDomainTupleClosure<tuple<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>> {
    #[inline]
    pub unsafe fn call_u32(
        ret: *mut OptionalTupleVariantList_2,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, OptionalElementOfImplCorpusTypeVariantVariant);
            ParseWithDomainTupleClosure_2::<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>::call_function_type(ret, &ParseWithDomainTupleClosure_2::<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32> { _empty: 0, _of: std::marker::PhantomData }, {
                VariantOfImplFunctionType::parse_corpus(t.p(), get_copy_0_tuple_2::<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>((*this).domains), (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)));
                t.live()
            }, DomainBaseBoolArbitraryImpl::parse_corpus(get_copy_1_tuple_2::<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>((*this).domains) as *const DomainBaseBoolArbitraryImpl, (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(i_2.to_usize::<1>().wrapping_add(*(*this).skip as usize))), OneOfImplU32::parse_corpus(get_copy_2_3::<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32, 4592>((*this).domains), (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(i_3.to_usize::<2>().wrapping_add(*(*this).skip as usize))));
        }
    }
}

impl<T: Copy>
    ParseWithDomainTupleClosure<tuple<InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<T, allocator<T>>>>>
{
    #[inline]
    pub unsafe fn call_usize_3(
        ret: *mut OptionalASTNodeTuple,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, OptionalASTNode);
            rt::temp!(t_2, OptionalCopyableAny);
            rt::temp!(t_3, OptionalCopyableAny);
            ParseWithDomainTupleClosure_2::<InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<T, allocator<T>>>>::call::<ASTNode, CopyableAny, CopyableAny>(ret, &ParseWithDomainTupleClosure_2::<InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<T, allocator<T>>>> { _empty: 0, _of: std::marker::PhantomData }, {
                InGrammarImpl::parse_corpus(t.p(), get_copy_0_tuple_2::<InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<T, allocator<T>>>>((*this).domains), (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)));
                t.live()
            }, {
                Domain::<Flags<i32, i32, i32>>::parse_corpus_2(t_2.p(), get_copy_1_tuple_2::<InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<T, allocator<T>>>>((*this).domains), (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(i_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)));
                t_2.live()
            }, {
                Domain::<vector<T, allocator<T>>>::parse_corpus_2(t_3.p(), get_copy_2_3::<InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<T, allocator<T>>>, 64>((*this).domains), (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(i_3.to_usize::<2>().wrapping_add(*(*this).skip as usize)));
                t_3.live()
            });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTupleClosure_2<Domain0, Domain1, Domain2> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Domain0, Domain1, Domain2)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTupleClosure0<Domain0, Domain1> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Domain0, Domain1)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTupleClosureUsizeU8InRangeImpl {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTupleClosureUsize_2<Domain0, Domain1, Domain2, Domain3> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Domain0, Domain1, Domain2, Domain3)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTupleClosureUsize<Domain0> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Domain0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTupleClosureEdgeSpec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTupleClosureUsizeI32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTupleClosureUsizeU8Array {
    pub _empty: u8,
}

impl<Domain0: Copy> ParseWithDomainTupleClosureUsize<Domain0> {
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy>(
        ret: *mut optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>,
        this: *const Self,
        opts: *mut optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>,
    ) where
        T: rt::Destroy + NewWithZone<*mut T, (), false, (), (), false> + NewWithP<*mut U, U, (), ()>,
    {
        *ret = {
            if !optional_2::<U, __optional_move_base<U, __optional_destruct_base<U>>>::to_bool(opts) {
                optional_2::<T, __optional_move_base<T, __optional_destruct_base<T>>>::from_nullopt_t(NULLOPT)
            } else {
                optional_2::<T, __optional_move_base<T, __optional_destruct_base<T>>>::from_v(
                    &mut rt::scoped(<T as NewWithP<*mut U, U, (), ()>>::new(optional_2::<
                        U,
                        __optional_move_base<U, __optional_destruct_base<U>>,
                    >::deref_move(opts)))
                    .0,
                )
            }
        };
    }

    #[inline]
    pub unsafe fn call_optional_2<T: Copy, U: Copy>(
        this: *const Self,
        mut opts: optional<T>,
    ) -> optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>
    where
        U: NewWithU<T, T>,
    {
        if !optional::<T>::to_bool_2(&raw const opts) {
            optional_2::<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>::from_nullopt_t(NULLOPT)
        } else {
            optional_2::<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>::from_v(<U as NewWithU<T, T>>::new(
                *optional::<T>::deref_move_2(&raw mut opts),
            ))
        }
    }

    #[inline]
    pub unsafe fn call_optional<T: Copy, U: Copy>(
        this: *const Self,
        mut opts: optional<T>,
    ) -> optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>
    where
        U: NewWithU<T, T>,
    {
        if !opts.to_bool() {
            optional_2::<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>::from_nullopt_t(NULLOPT)
        } else {
            optional_2::<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>::from_v(<U as NewWithU<T, T>>::new(
                *optional::<T>::deref_move(&raw mut opts),
            ))
        }
    }

    #[inline]
    pub unsafe fn call_list<T: Copy>(
        ret: *mut optional_2<
            TupleList<list<T, allocator<T>>>,
            __optional_move_base<
                TupleList<list<T, allocator<T>>>,
                __optional_destruct_base<TupleList<list<T, allocator<T>>>>,
            >,
        >,
        this: *const Self,
        opts: *mut optional_2<
            list<T, allocator<T>>,
            __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
        >,
    ) where
        TupleList<list<T, allocator<T>>>: rt::Destroy,
    {
        {
            rt::temp!(t, TupleList<list<T, allocator<T>>>);
            if !optional_2::<
                list<T, allocator<T>>,
                __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
            >::to_bool(opts)
            {
                *ret = optional_2::<
                    TupleList<list<T, allocator<T>>>,
                    __optional_move_base<
                        TupleList<list<T, allocator<T>>>,
                        __optional_destruct_base<TupleList<list<T, allocator<T>>>>,
                    >,
                >::from_nullopt_t(NULLOPT);
            } else {
                TupleList::<list<T, allocator<T>>>::construct(
                    t.p(),
                    optional_2::<
                        list<T, allocator<T>>,
                        __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
                    >::deref_move(opts),
                );
                optional_2::<
                    TupleList<list<T, allocator<T>>>,
                    __optional_move_base<
                        TupleList<list<T, allocator<T>>>,
                        __optional_destruct_base<TupleList<list<T, allocator<T>>>>,
                    >,
                >::construct_from_v(ret, t.live());
            }
        }
    }
}

impl ParseWithDomainTupleClosureSimd128DomainUsize {
    #[inline]
    pub unsafe fn call(
        ret: *mut OptionalCopyableAnyTupleCopyableAnyCopyableAny,
        this: *const Self,
        opts: *mut OptionalCopyableAny,
        opts_2: *mut OptionalCopyableAny,
        opts_3: *mut OptionalCopyableAny,
        opts_4: *mut OptionalCopyableAny,
    ) {
        *ret = {
            if !OptionalCopyableAny::to_bool(opts)
                || (!OptionalCopyableAny::to_bool(opts_2)
                    || (!OptionalCopyableAny::to_bool(opts_3) || !OptionalCopyableAny::to_bool(opts_4)))
            {
                OptionalCopyableAnyTupleCopyableAnyCopyableAny::from_nullopt_t(NULLOPT)
            } else {
                OptionalCopyableAnyTupleCopyableAnyCopyableAny::from_v(
                    &mut rt::scoped(tuple_4::<CopyableAny, CopyableAny, CopyableAny, CopyableAny>::with_4_u_move(
                        OptionalCopyableAny::deref_move(opts),
                        OptionalCopyableAny::deref_move(opts_2),
                        OptionalCopyableAny::deref_move(opts_3),
                        OptionalCopyableAny::deref_move(opts_4),
                    ))
                    .0,
                )
            }
        };
    }
}

impl ParseWithDomainTupleClosureSimd128DomainSimd128 {
    #[inline]
    pub unsafe fn call_simd128(
        ret: *mut OptionalCopyableAnyTupleCopyableAnyCopyableAny_2,
        this: *const Self,
        opts: *mut OptionalCopyableAny,
        opts_2: *mut OptionalCopyableAny,
        opts_3: *mut OptionalCopyableAny,
    ) {
        *ret = {
            if !OptionalCopyableAny::to_bool(opts)
                || (!OptionalCopyableAny::to_bool(opts_2) || !OptionalCopyableAny::to_bool(opts_3))
            {
                OptionalCopyableAnyTupleCopyableAnyCopyableAny_2::from_nullopt_t(NULLOPT)
            } else {
                OptionalCopyableAnyTupleCopyableAnyCopyableAny_2::from_v(
                    &mut rt::scoped(tuple::<CopyableAny, CopyableAny, CopyableAny>::with_3_u_copyable_any(
                        OptionalCopyableAny::deref_move(opts),
                        OptionalCopyableAny::deref_move(opts_2),
                        OptionalCopyableAny::deref_move(opts_3),
                    ))
                    .0,
                )
            }
        };
    }
}

impl<Domain0: Copy, T: Copy> ParseWithDomainTupleClosure0<Domain0, Domain<T>> {
    #[inline]
    pub unsafe fn call<U: Copy, V: Copy>(
        ret: *mut optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>,
        this: *const Self,
        opts: *mut optional_2<V, __optional_move_base<V, __optional_destruct_base<V>>>,
        opts_2: *mut OptionalCopyableAny,
    ) where
        U: rt::Destroy + NewWithZone<*mut U, (), false, (), (), false> + NewWith2UCopyableAny<V>,
    {
        *ret = {
            if !optional_2::<V, __optional_move_base<V, __optional_destruct_base<V>>>::to_bool(opts)
                || !OptionalCopyableAny::to_bool(opts_2)
            {
                optional_2::<U, __optional_move_base<U, __optional_destruct_base<U>>>::from_nullopt_t(NULLOPT)
            } else {
                optional_2::<U, __optional_move_base<U, __optional_destruct_base<U>>>::from_v(
                    &mut rt::scoped(<U as NewWith2UCopyableAny<V>>::new(
                        optional_2::<V, __optional_move_base<V, __optional_destruct_base<V>>>::deref_move(opts),
                        OptionalCopyableAny::deref_move(opts_2),
                    ))
                    .0,
                )
            }
        };
    }
}

impl ParseWithDomainTupleClosureFuzzExtMulPairwiseTree {
    #[inline]
    pub unsafe fn call(
        ret: *mut OptionalCopyableAnyTupleTuple,
        this: *const Self,
        opts: *mut OptionalCopyableAnyTupleCopyableAnyCopyableAny,
        opts_2: *mut OptionalCopyableAny,
        mut opts_3: optional<i32>,
        mut opts_4: optional<bool>,
    ) {
        *ret = {
            if !OptionalCopyableAnyTupleCopyableAnyCopyableAny::to_bool_2(opts)
                || (!OptionalCopyableAny::to_bool(opts_2) || (!opts_3.to_bool() || !opts_4.to_bool()))
            {
                OptionalCopyableAnyTupleTuple::from_nullopt_t(NULLOPT)
            } else {
                OptionalCopyableAnyTupleTuple::from_v(
                    &mut rt::scoped(TupleCopyableAnyTupleCopyableAny::with_4_u_copyable_any(
                        OptionalCopyableAnyTupleCopyableAnyCopyableAny::deref_move_2(opts),
                        OptionalCopyableAny::deref_move(opts_2),
                        optional::<i32>::deref_move(&raw mut opts_3),
                        optional::<bool>::deref_move(&raw mut opts_4),
                    ))
                    .0,
                )
            }
        };
    }
}

impl ParseWithDomainTupleClosureUsize<AggregateOfImplDriverActionSpec> {
    #[inline]
    pub unsafe fn call_u8(ret: *mut OptionalU8TupleTuple, this: *const Self, opts: *mut OptionalU8TupleList) {
        {
            rt::temp!(t, TupleU8Tuple);
            if !OptionalU8TupleList::to_bool_2(opts) {
                *ret = OptionalU8TupleTuple::from_nullopt_t(NULLOPT);
            } else {
                TupleU8Tuple::construct(t.p(), OptionalU8TupleList::deref_move_2(opts));
                OptionalU8TupleTuple::construct_from_v(ret, t.live());
            }
        }
    }
}

impl ParseWithDomainTupleClosureUsize<AggregateOfImplConstructorOfClosure> {
    #[inline]
    pub unsafe fn call_element_of_impl_corpus_type_tuple(
        this: *const Self,
        mut opts: OptionalElementOfImplCorpusTypeVariant_4,
    ) -> OptionalElementOfImplCorpusTypeVariantTuple {
        if !OptionalElementOfImplCorpusTypeVariant_4::to_bool_3(&raw const opts) {
            OptionalElementOfImplCorpusTypeVariantTuple::from_nullopt_t(NULLOPT)
        } else {
            OptionalElementOfImplCorpusTypeVariantTuple::from_v_3(&mut TupleElementOfImplCorpusTypeTuple::new(
                OptionalElementOfImplCorpusTypeVariant_4::deref_move_3(&raw mut opts),
            ))
        }
    }
}

impl ParseWithDomainTupleClosureUsize<AggregateOfImpl_2> {
    #[inline]
    pub unsafe fn call_element_of_impl_corpus_type(
        this: *const Self,
        mut opts: OptionalElementOfImplCorpusTypeTuple,
    ) -> optional_2<TupleTuple<tuple_1_4>, OptionalMoveBaseElementOfImplCorpusTypeTuple> {
        if !opts.to_bool_2() {
            optional_2::<TupleTuple<tuple_1_4>, OptionalMoveBaseElementOfImplCorpusTypeTuple>::from_nullopt_t(NULLOPT)
        } else {
            optional_2::<TupleTuple<tuple_1_4>, OptionalMoveBaseElementOfImplCorpusTypeTuple>::from_v(TupleTuple::<
                tuple_1_4,
            >::new(
                *OptionalElementOfImplCorpusTypeTuple::deref_move_2(&raw mut opts),
            ))
        }
    }
}

impl<Domain0: Copy, Domain1: Copy> ParseWithDomainTupleClosure0<Domain0, Domain1> {
    #[inline]
    pub unsafe fn call_optional<T: Copy, U: Copy, V: Copy>(
        this: *const Self,
        mut opts: optional<T>,
        mut opts_2: optional<U>,
    ) -> optional_2<V, OptionalMoveBaseTrue<V, __optional_copy_base<V>>>
    where
        V: NewWith2U<T, U>,
    {
        if !opts.to_bool() || !opts_2.to_bool() {
            optional_2::<V, OptionalMoveBaseTrue<V, __optional_copy_base<V>>>::from_nullopt_t(NULLOPT)
        } else {
            optional_2::<V, OptionalMoveBaseTrue<V, __optional_copy_base<V>>>::from_v(<V as NewWith2U<T, U>>::new(
                *optional::<T>::deref_move(&raw mut opts),
                *optional::<U>::deref_move(&raw mut opts_2),
            ))
        }
    }
}

impl<Domain0: Copy> ParseWithDomainTupleClosure0<Domain0, Domain0> {
    #[inline]
    pub unsafe fn call_list<T: Copy>(
        ret: *mut optional_2<
            TupleListList<list<T, allocator<T>>>,
            __optional_move_base<
                TupleListList<list<T, allocator<T>>>,
                __optional_destruct_base<TupleListList<list<T, allocator<T>>>>,
            >,
        >,
        this: *const Self,
        opts: *mut optional_2<
            list<T, allocator<T>>,
            __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
        >,
        opts_2: *mut optional_2<
            list<T, allocator<T>>,
            __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
        >,
    ) {
        {
            rt::temp!(t, TupleListList<list<T, allocator<T>>>);
            if !optional_2::<
                list<T, allocator<T>>,
                __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
            >::to_bool(opts)
                || !optional_2::<
                    list<T, allocator<T>>,
                    __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
                >::to_bool(opts_2)
            {
                *ret = optional_2::<
                    TupleListList<list<T, allocator<T>>>,
                    __optional_move_base<
                        TupleListList<list<T, allocator<T>>>,
                        __optional_destruct_base<TupleListList<list<T, allocator<T>>>>,
                    >,
                >::from_nullopt_t(NULLOPT);
            } else {
                TupleListList::<list<T, allocator<T>>>::construct(
                    t.p(),
                    optional_2::<
                        list<T, allocator<T>>,
                        __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
                    >::deref_move(opts),
                    optional_2::<
                        list<T, allocator<T>>,
                        __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
                    >::deref_move(opts_2),
                );
                optional_2::<
                    TupleListList<list<T, allocator<T>>>,
                    __optional_move_base<
                        TupleListList<list<T, allocator<T>>>,
                        __optional_destruct_base<TupleListList<list<T, allocator<T>>>>,
                    >,
                >::construct_from_v(ret, t.live());
            }
        }
    }
}

impl ParseWithDomainTupleClosureU8ArbitraryImpl {
    #[inline]
    pub unsafe fn call_then_settle_kind(
        this: *const Self,
        mut opts: optional<usize>,
        mut opts_2: optional<usize>,
        mut opts_3: optional<u8>,
    ) -> OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2 {
        if !opts.to_bool() || (!opts_2.to_bool() || !opts_3.to_bool()) {
            OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2::from_nullopt_t(NULLOPT)
        } else {
            OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2::from_v_3(&mut tuple::<
                ElementOfImplCorpusType,
                ElementOfImplCorpusType,
                u8,
            >::with_3_u(
                *optional::<usize>::deref_move(&raw mut opts),
                *optional::<usize>::deref_move(&raw mut opts_2),
                *optional::<u8>::deref_move(&raw mut opts_3),
            ))
        }
    }
}

impl ParseWithDomainTupleClosureOpKind {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        mut opts: optional<usize>,
        mut opts_2: optional<usize>,
        mut opts_3: optional<usize>,
        mut opts_4: optional<u8>,
    ) -> OptionalElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType {
        if !opts.to_bool() || (!opts_2.to_bool() || (!opts_3.to_bool() || !opts_4.to_bool())) {
            OptionalElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType::from_nullopt_t(NULLOPT)
        } else {
            OptionalElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType::from_v_3(&mut tuple_4::<
                ElementOfImplCorpusType,
                ElementOfImplCorpusType,
                ElementOfImplCorpusType,
                u8,
            >::with_4_u(
                *optional::<usize>::deref_move(&raw mut opts),
                *optional::<usize>::deref_move(&raw mut opts_2),
                *optional::<usize>::deref_move(&raw mut opts_3),
                *optional::<u8>::deref_move(&raw mut opts_4),
            ))
        }
    }
}

impl ParseWithDomainTupleClosureFloat32 {
    #[inline]
    pub unsafe fn call_wasm_opcode(
        ret: *mut OptionalElementOfImplCorpusTypeTupleCopyableAny,
        this: *const Self,
        mut opts: optional<usize>,
        opts_2: *mut OptionalCopyableAny,
        opts_3: *mut OptionalCopyableAny,
    ) {
        *ret = {
            if !opts.to_bool() || (!OptionalCopyableAny::to_bool(opts_2) || !OptionalCopyableAny::to_bool(opts_3)) {
                OptionalElementOfImplCorpusTypeTupleCopyableAny::from_nullopt_t(NULLOPT)
            } else {
                OptionalElementOfImplCorpusTypeTupleCopyableAny::from_v(
                    &mut rt::scoped(tuple::<ElementOfImplCorpusType, CopyableAny, CopyableAny>::with_3_u_copyable_any(
                        *optional::<usize>::deref_move(&raw mut opts),
                        OptionalCopyableAny::deref_move(opts_2),
                        OptionalCopyableAny::deref_move(opts_3),
                    ))
                    .0,
                )
            }
        };
    }
}

impl ParseWithDomainTupleClosure0<ElementOfImplWasmOpcode, Domain<Float32>> {
    #[inline]
    pub unsafe fn call_usize(
        ret: *mut OptionalElementOfImplCorpusTypeTupleCopyableAny_2,
        this: *const Self,
        mut opts: optional<usize>,
        opts_2: *mut OptionalCopyableAny,
    ) {
        *ret = {
            if !opts.to_bool() || !OptionalCopyableAny::to_bool(opts_2) {
                OptionalElementOfImplCorpusTypeTupleCopyableAny_2::from_nullopt_t(NULLOPT)
            } else {
                OptionalElementOfImplCorpusTypeTupleCopyableAny_2::from_v(
                    &mut rt::scoped(TupleElementOfImplCorpusTypeCopyableAny::new(
                        *optional::<usize>::deref_move(&raw mut opts),
                        OptionalCopyableAny::deref_move(opts_2),
                    ))
                    .0,
                )
            }
        };
    }
}

impl ParseWithDomainTupleClosureSimd128Array {
    #[inline]
    pub unsafe fn call(
        ret: *mut OptionalElementOfImplCorpusTypeTupleBool,
        this: *const Self,
        mut opts: optional<usize>,
        opts_2: *mut OptionalCopyableAnyTupleCopyableAnyCopyableAny_2,
        mut opts_3: optional<i32>,
        mut opts_4: optional<bool>,
    ) {
        *ret = {
            if !opts.to_bool()
                || (!OptionalCopyableAnyTupleCopyableAnyCopyableAny_2::to_bool(opts_2)
                    || (!opts_3.to_bool() || !opts_4.to_bool()))
            {
                OptionalElementOfImplCorpusTypeTupleBool::from_nullopt_t(NULLOPT)
            } else {
                OptionalElementOfImplCorpusTypeTupleBool::from_v(
                    &mut rt::scoped(
                        TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny::with_4_u_copyable_any_tuple(
                            *optional::<usize>::deref_move(&raw mut opts),
                            OptionalCopyableAnyTupleCopyableAnyCopyableAny_2::deref_move(opts_2),
                            optional::<i32>::deref_move(&raw mut opts_3),
                            optional::<bool>::deref_move(&raw mut opts_4),
                        ),
                    )
                    .0,
                )
            }
        };
    }
}

impl ParseWithDomainTupleClosureWasmOpcodeUsize {
    #[inline]
    pub unsafe fn call(
        ret: *mut OptionalElementOfImplCorpusTypeTupleCopyableAny_3,
        this: *const Self,
        mut opts: optional<usize>,
        mut opts_2: optional<usize>,
        opts_3: *mut OptionalCopyableAny,
        opts_4: *mut OptionalCopyableAny,
    ) {
        *ret = {
            if !opts.to_bool()
                || (!opts_2.to_bool()
                    || (!OptionalCopyableAny::to_bool(opts_3) || !OptionalCopyableAny::to_bool(opts_4)))
            {
                OptionalElementOfImplCorpusTypeTupleCopyableAny_3::from_nullopt_t(NULLOPT)
            } else {
                OptionalElementOfImplCorpusTypeTupleCopyableAny_3::from_v(
                    &mut rt::scoped(tuple_4::<
                        ElementOfImplCorpusType,
                        ElementOfImplCorpusType,
                        CopyableAny,
                        CopyableAny,
                    >::with_4_u_element_of_impl_corpus_type(
                        *optional::<usize>::deref_move(&raw mut opts),
                        *optional::<usize>::deref_move(&raw mut opts_2),
                        OptionalCopyableAny::deref_move(opts_3),
                        OptionalCopyableAny::deref_move(opts_4),
                    ))
                    .0,
                )
            }
        };
    }
}

impl ParseWithDomainTupleClosureUsizeU8Array {
    #[inline]
    pub unsafe fn call(
        ret: *mut OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple,
        this: *const Self,
        mut opts: optional<usize>,
        mut opts_2: optional<usize>,
        mut opts_3: optional<usize>,
        opts_4: *mut OptionalCopyableAnyTupleCopyableAnyCopyableAny,
        mut opts_5: optional<array<u8, 16>>,
        mut opts_6: optional<array<u8, 16>>,
        mut opts_7: optional<array<u8, 16>>,
        mut opts_8: optional<array<u8, 16>>,
        mut opts_9: optional<array<u8, 16>>,
        mut opts_10: optional<array<u8, 16>>,
        mut opts_11: optional<i32>,
        mut opts_12: optional<bool>,
    ) {
        {
            rt::temp!(t, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2);
            if !opts.to_bool()
                || (!opts_2.to_bool()
                    || (!opts_3.to_bool()
                        || (!OptionalCopyableAnyTupleCopyableAnyCopyableAny::to_bool_2(opts_4)
                            || (!optional::<array<u8, 16>>::to_bool_2(&raw const opts_5)
                                || (!optional::<array<u8, 16>>::to_bool_2(&raw const opts_6)
                                    || (!optional::<array<u8, 16>>::to_bool_2(&raw const opts_7)
                                        || (!optional::<array<u8, 16>>::to_bool_2(&raw const opts_8)
                                            || (!optional::<array<u8, 16>>::to_bool_2(&raw const opts_9)
                                                || (!optional::<array<u8, 16>>::to_bool_2(&raw const opts_10)
                                                    || (!opts_11.to_bool() || !opts_12.to_bool()))))))))))
            {
                OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple::construct_from_nullopt_t(ret, NULLOPT);
            } else {
                TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2::construct_with_12_u::<
                    ElementOfImplCorpusType,
                    *mut array<u8, 16>,
                    *mut i32,
                    *mut bool,
                >(
                    t.p(),
                    *optional::<usize>::deref_move(&raw mut opts),
                    *optional::<usize>::deref_move(&raw mut opts_2),
                    *optional::<usize>::deref_move(&raw mut opts_3),
                    OptionalCopyableAnyTupleCopyableAnyCopyableAny::deref_move_2(opts_4),
                    optional::<array<u8, 16>>::deref_move_2(&raw mut opts_5),
                    optional::<array<u8, 16>>::deref_move_2(&raw mut opts_6),
                    optional::<array<u8, 16>>::deref_move_2(&raw mut opts_7),
                    optional::<array<u8, 16>>::deref_move_2(&raw mut opts_8),
                    optional::<array<u8, 16>>::deref_move_2(&raw mut opts_9),
                    optional::<array<u8, 16>>::deref_move_2(&raw mut opts_10),
                    optional::<i32>::deref_move(&raw mut opts_11),
                    optional::<bool>::deref_move(&raw mut opts_12),
                );
                OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple::construct_from_v(ret, t.live());
            }
        }
    }
}

impl ParseWithDomainTupleClosureUsizeI32 {
    #[inline]
    pub unsafe fn call(
        ret: *mut OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType,
        this: *const Self,
        mut opts: optional<usize>,
        mut opts_2: optional<usize>,
        mut opts_3: optional<usize>,
        mut opts_4: optional<usize>,
        opts_5: *mut OptionalCopyableAnyTupleCopyableAny,
        mut opts_6: OptionalElementOfImplCorpusTypeVariantI32,
        mut opts_7: optional<u8>,
        mut opts_8: optional<i32>,
        mut opts_9: optional<bool>,
    ) {
        *ret = {
            if !opts.to_bool()
                || (!opts_2.to_bool()
                    || (!opts_3.to_bool()
                        || (!opts_4.to_bool()
                            || (!OptionalCopyableAnyTupleCopyableAny::to_bool(opts_5)
                                || (!OptionalElementOfImplCorpusTypeVariantI32::to_bool_2(&raw const opts_6)
                                    || (!opts_7.to_bool() || (!opts_8.to_bool() || !opts_9.to_bool())))))))
            {
                OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType::from_nullopt_t(NULLOPT)
            } else {
                OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType::from_v(
                    &mut rt::scoped(TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny::new(
                        *optional::<usize>::deref_move(&raw mut opts),
                        *optional::<usize>::deref_move(&raw mut opts_2),
                        *optional::<usize>::deref_move(&raw mut opts_3),
                        *optional::<usize>::deref_move(&raw mut opts_4),
                        OptionalCopyableAnyTupleCopyableAny::deref_move(opts_5),
                        OptionalElementOfImplCorpusTypeVariantI32::deref_move_2(&raw mut opts_6),
                        optional::<u8>::deref_move(&raw mut opts_7),
                        optional::<i32>::deref_move(&raw mut opts_8),
                        optional::<bool>::deref_move(&raw mut opts_9),
                    ))
                    .0,
                )
            }
        };
    }
}

impl ParseWithDomainTupleClosureUsizeU8InRangeImpl {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        mut opts: optional<usize>,
        mut opts_2: optional<usize>,
        mut opts_3: optional<u8>,
        mut opts_4: optional<u8>,
        mut opts_5: optional<usize>,
        mut opts_6: optional<usize>,
        mut opts_7: optional<u8>,
        mut opts_8: optional<u8>,
        mut opts_9: optional<usize>,
        mut opts_10: optional<u8>,
        mut opts_11: optional<bool>,
        mut opts_12: optional<usize>,
        mut opts_13: optional<bool>,
    ) -> OptionalElementOfImplCorpusTypeTupleU8U8 {
        if !opts.to_bool()
            || (!opts_2.to_bool()
                || (!opts_3.to_bool()
                    || (!opts_4.to_bool()
                        || (!opts_5.to_bool()
                            || (!opts_6.to_bool()
                                || (!opts_7.to_bool()
                                    || (!opts_8.to_bool()
                                        || (!opts_9.to_bool()
                                            || (!opts_10.to_bool()
                                                || (!opts_11.to_bool()
                                                    || (!opts_12.to_bool() || !opts_13.to_bool())))))))))))
        {
            OptionalElementOfImplCorpusTypeTupleU8U8::from_nullopt_t(NULLOPT)
        } else {
            OptionalElementOfImplCorpusTypeTupleU8U8::from_v_3(&mut tuple_13::<ElementOfImplCorpusType, u8, bool>::new(
                *optional::<usize>::deref_move(&raw mut opts),
                *optional::<usize>::deref_move(&raw mut opts_2),
                *optional::<u8>::deref_move(&raw mut opts_3),
                *optional::<u8>::deref_move(&raw mut opts_4),
                *optional::<usize>::deref_move(&raw mut opts_5),
                *optional::<usize>::deref_move(&raw mut opts_6),
                *optional::<u8>::deref_move(&raw mut opts_7),
                *optional::<u8>::deref_move(&raw mut opts_8),
                *optional::<usize>::deref_move(&raw mut opts_9),
                *optional::<u8>::deref_move(&raw mut opts_10),
                *optional::<bool>::deref_move(&raw mut opts_11),
                *optional::<usize>::deref_move(&raw mut opts_12),
                *optional::<bool>::deref_move(&raw mut opts_13),
            ))
        }
    }
}

impl ParseWithDomainTupleClosureArbitraryBinopStructureClosure {
    #[inline]
    pub unsafe fn call_i32(
        this: *const Self,
        mut opts: optional<i32>,
        mut opts_2: optional<i32>,
        mut opts_3: OptionalI32Tuple,
    ) -> OptionalI32TupleI32 {
        if !opts.to_bool() || (!opts_2.to_bool() || !opts_3.to_bool_2()) {
            OptionalI32TupleI32::from_nullopt_t(NULLOPT)
        } else {
            OptionalI32TupleI32::from_v(tuple::<i32, i32, tuple_1_3>::with_3_u(
                *optional::<i32>::deref_move(&raw mut opts),
                *optional::<i32>::deref_move(&raw mut opts_2),
                *OptionalI32Tuple::deref_move_2(&raw mut opts_3),
            ))
        }
    }
}

impl ParseWithDomainTupleClosure0<OneOfImplConstructorOfClosure, ArbitraryImplBool> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        mut opts: optional_2<
            variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
            OptionalMoveBaseElementOfImplCorpusTypeVariantVariant,
        >,
        mut opts_2: optional<bool>,
    ) -> OptionalElementOfImplCorpusTypeVariant_4 {
        if !optional_2::<
            variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
            OptionalMoveBaseElementOfImplCorpusTypeVariantVariant,
        >::to_bool_3(&raw const opts)
            || !opts_2.to_bool()
        {
            OptionalElementOfImplCorpusTypeVariant_4::from_nullopt_t(NULLOPT)
        } else {
            OptionalElementOfImplCorpusTypeVariant_4::from_v_3(&mut TupleElementOfImplCorpusTypeVariantVariant::new(
                optional_2::<
                    variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
                    OptionalMoveBaseElementOfImplCorpusTypeVariantVariant,
                >::deref_move_3(&raw mut opts),
                *optional::<bool>::deref_move(&raw mut opts_2),
            ))
        }
    }
}

impl ParseWithDomainTupleClosureEdgeSpec {
    #[inline]
    pub unsafe fn call(
        ret: *mut OptionalU8TupleList_2,
        this: *const Self,
        opts: *mut OptionalU8List,
        mut opts_2: optional<usize>,
        mut opts_3: optional<u8>,
        mut opts_4: OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2,
        opts_5: *mut OptionalElementOfImplCorpusTypeListElementOfImplCorpusType,
    ) {
        {
            rt::temp!(t, TupleU8ListU8);
            if !OptionalU8List::to_bool(opts)
                || (!opts_2.to_bool()
                    || (!opts_3.to_bool()
                        || (!OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2::to_bool(
                            &raw const opts_4,
                        ) || !OptionalElementOfImplCorpusTypeListElementOfImplCorpusType::to_bool(opts_5))))
            {
                *ret = OptionalU8TupleList_2::from_nullopt_t(NULLOPT);
            } else {
                TupleU8ListU8::construct(
                    t.p(),
                    OptionalU8List::deref_move(opts),
                    optional::<usize>::deref_move(&raw mut opts_2),
                    optional::<u8>::deref_move(&raw mut opts_3),
                    OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2::deref_move(&raw mut opts_4),
                    OptionalElementOfImplCorpusTypeListElementOfImplCorpusType::deref_move(opts_5),
                );
                OptionalU8TupleList_2::construct_from_v(ret, t.live());
            }
        }
    }
}

impl<Domain0: Copy, Domain1: Copy, Domain2: Copy> ParseWithDomainTupleClosure_2<Domain0, Domain1, Domain2> {
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, V: Copy>(
        ret: *mut optional_2<
            tuple<T, U, V>,
            __optional_move_base<tuple<T, U, V>, __optional_destruct_base<tuple<T, U, V>>>,
        >,
        this: *const Self,
        opts: *mut optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>,
        opts_2: *mut optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>,
        opts_3: *mut optional_2<V, __optional_move_base<V, __optional_destruct_base<V>>>,
    ) where
        tuple<T, U, V>: rt::Destroy
            + ConstructBool<*mut T, *mut U, V, T>
            + ConstructMove<*mut tuple<T, U, V>, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        {
            rt::temp!(t, tuple<T, U, V>);
            if !optional_2::<T, __optional_move_base<T, __optional_destruct_base<T>>>::to_bool(opts)
                || (!optional_2::<U, __optional_move_base<U, __optional_destruct_base<U>>>::to_bool(opts_2)
                    || !optional_2::<V, __optional_move_base<V, __optional_destruct_base<V>>>::to_bool(opts_3))
            {
                *ret = optional_2::<
                    tuple<T, U, V>,
                    __optional_move_base<tuple<T, U, V>, __optional_destruct_base<tuple<T, U, V>>>,
                >::from_nullopt_t(NULLOPT);
            } else {
                <tuple<T, U, V> as ConstructBool<*mut T, *mut U, V, T>>::construct(
                    t.p(),
                    optional_2::<T, __optional_move_base<T, __optional_destruct_base<T>>>::deref_move(opts),
                    optional_2::<U, __optional_move_base<U, __optional_destruct_base<U>>>::deref_move(opts_2),
                    optional_2::<V, __optional_move_base<V, __optional_destruct_base<V>>>::deref_move(opts_3),
                );
                optional_2::<
                    tuple<T, U, V>,
                    __optional_move_base<tuple<T, U, V>, __optional_destruct_base<tuple<T, U, V>>>,
                >::construct_from_v(ret, t.live());
            }
        }
    }
}

impl ParseWithDomainTupleClosure0<SequenceContainerOfImplConstructorOfClosureSubType, ElementOfImpl<bool, VectorBool>> {
    #[inline]
    pub unsafe fn call(
        ret: *mut OptionalTupleList,
        this: *const Self,
        opts: *mut OptionalVariantTuple,
        mut opts_2: optional<usize>,
    ) {
        {
            rt::temp!(t, TupleVariant);
            if !OptionalVariantTuple::to_bool(opts) || !opts_2.to_bool() {
                *ret = OptionalTupleList::from_nullopt_t(NULLOPT);
            } else {
                TupleVariant::construct(
                    t.p(),
                    OptionalVariantTuple::deref_move(opts),
                    optional::<usize>::deref_move(&raw mut opts_2),
                );
                OptionalTupleList::construct_from_v(ret, t.live());
            }
        }
    }
}

impl ParseWithDomainTupleClosureNullability {
    #[inline]
    pub unsafe fn call_generic_kind(
        this: *const Self,
        mut opts: OptionalElementOfImplCorpusTypeVariantU32,
        mut opts_2: optional<usize>,
        mut opts_3: optional<usize>,
    ) -> OptionalElementOfImplCorpusTypeTuple_2 {
        if !OptionalElementOfImplCorpusTypeVariantU32::to_bool_2(&raw const opts)
            || (!opts_2.to_bool() || !opts_3.to_bool())
        {
            OptionalElementOfImplCorpusTypeTuple_2::from_nullopt_t(NULLOPT)
        } else {
            OptionalElementOfImplCorpusTypeTuple_2::from_v_3(&mut TupleElementOfImplCorpusTypeVariant::with_3_u(
                *OptionalElementOfImplCorpusTypeVariantU32::deref_move_2(&raw mut opts),
                *optional::<usize>::deref_move(&raw mut opts_2),
                *optional::<usize>::deref_move(&raw mut opts_3),
            ))
        }
    }
}

impl ParseWithDomainTupleClosure_2<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32> {
    #[inline]
    pub unsafe fn call_function_type(
        ret: *mut OptionalTupleVariantList_2,
        this: *const Self,
        opts: *mut OptionalElementOfImplCorpusTypeVariantVariant,
        mut opts_2: optional<bool>,
        mut opts_3: OptionalElementOfImplCorpusTypeVariantU32,
    ) {
        {
            rt::temp!(t, TupleElementOfImplCorpusTypeVariantList);
            if !OptionalElementOfImplCorpusTypeVariantVariant::to_bool_2(opts)
                || (!opts_2.to_bool() || !OptionalElementOfImplCorpusTypeVariantU32::to_bool_2(&raw const opts_3))
            {
                *ret = OptionalTupleVariantList_2::from_nullopt_t(NULLOPT);
            } else {
                TupleElementOfImplCorpusTypeVariantList::construct_with_3_u_element_of_impl_corpus_type(
                    t.p(),
                    OptionalElementOfImplCorpusTypeVariantVariant::deref_move_2(opts),
                    optional::<bool>::deref_move(&raw mut opts_2),
                    OptionalElementOfImplCorpusTypeVariantU32::deref_move_2(&raw mut opts_3),
                );
                OptionalTupleVariantList_2::construct_from_v(ret, t.live());
            }
        }
    }
}

impl ParseWithDomainTupleClosureUsize<VariantOfImplNumType> {
    #[inline]
    pub unsafe fn call_element_of_impl_corpus_type_optional(
        this: *const Self,
        mut opts: optional_2<
            variant_3<8, CopyAssignmentElementOfImplCorpusType>,
            OptionalMoveBaseElementOfImplCorpusTypeVariant,
        >,
    ) -> OptionalElementOfImplCorpusTypeVariant_3 {
        if !optional_2::<
            variant_3<8, CopyAssignmentElementOfImplCorpusType>,
            OptionalMoveBaseElementOfImplCorpusTypeVariant,
        >::to_bool(&raw const opts)
        {
            OptionalElementOfImplCorpusTypeVariant_3::from_nullopt_t(NULLOPT)
        } else {
            OptionalElementOfImplCorpusTypeVariant_3::from_v_3(
                &mut crate::test_::unittests::copies::lib::tuple::TupleElementOfImplCorpusTypeVariant::new(
                    optional_2::<
                        variant_3<8, CopyAssignmentElementOfImplCorpusType>,
                        OptionalMoveBaseElementOfImplCorpusTypeVariant,
                    >::deref_move(&raw mut opts),
                ),
            )
        }
    }
}

pub trait ParseCorpus_2<T>: Sized {
    unsafe fn parse_corpus(this: *const Self, obj: *const IRObject) -> optional<T>;
}

pub trait ParseCorpus_4<T>: Sized {
    unsafe fn parse_corpus(
        ret: *mut optional_2<
            list<T, allocator<T>>,
            __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
        >,
        this: *const Self,
        obj: *const IRObject,
    );
}

pub trait ParseCorpus_3<T>: Sized {
    unsafe fn parse_corpus(
        ret: *mut optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>,
        this: *const Self,
        obj: *const IRObject,
    );
}

pub type ParseWithDomainTupleClosureDriverActionKind =
    ParseWithDomainTupleClosure<TupleElementOfImplArbitraryImpl<ElementOfImpl<DriverActionKind>, ArbitraryImpl<u8>>>;

pub type ParseWithDomainTupleClosureWasmOpcodeWasmOpcode =
    ParseWithDomainTupleClosure<tuple_13<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>>;

pub trait Call<T, U, opts_auto0>: Sized {
    unsafe fn call(
        ret: *mut optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>,
        this: *const Self,
        opts: *mut opts_auto0,
    );
}

pub trait CallBool<opts_auto0, T>: Sized {
    unsafe fn call(
        this: *const Self,
        opts: opts_auto0,
    ) -> optional_2<T, OptionalMoveBaseTrue<T, __optional_copy_base<T>>>;
}

pub trait CallU8<opts_auto0, T, U, opts_auto1>: Sized {
    unsafe fn call(
        this: *const Self,
        opts: opts_auto0,
        opts_2: opts_auto1,
    ) -> optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>;
}

rt::forward!(ParseWithDomainTupleClosure<TupleSimd128DomainDomainDomain> as CallWith3I_3<OptionalCopyableAnyTupleCopyableAnyCopyableAny>: call(ret: *mut OptionalCopyableAnyTupleCopyableAnyCopyableAny, this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = ParseWithDomainTupleClosure::<TupleSimd128DomainDomainDomain>::call_simd128_domain);
rt::forward!(ParseWithDomainTupleClosure<TupleSimd128DomainDomain> as CallWithIsAndIs<OptionalCopyableAnyTupleCopyableAnyCopyableAny_2>: call(ret: *mut OptionalCopyableAnyTupleCopyableAnyCopyableAny_2, this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) = ParseWithDomainTupleClosure::<TupleSimd128DomainDomain>::call_simd128_domain);
rt::forward!(ParseWithDomainTupleClosure<TupleSimd128Domain> as CallWithIs<OptionalCopyableAnyTupleCopyableAny, (), (), (), (), (), ()>: call(ret: *mut OptionalCopyableAnyTupleCopyableAny, this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) = ParseWithDomainTupleClosure::<TupleSimd128Domain>::call_simd128);
rt::forward!(ParseWithDomainTupleClosure<TupleSimd128AggregateOfImpl> as CallWith3I_3<OptionalCopyableAnyTupleTuple>: call(ret: *mut OptionalCopyableAnyTupleTuple, this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = ParseWithDomainTupleClosure::<TupleSimd128AggregateOfImpl>::call_fuzz_ext_mul_pairwise_tree);

impl<U: Copy, T: Copy, Domain0: Copy, V: Copy>
    meta::Call<optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>, Domain0, V>
    for ParseWithDomainTupleClosure<T>
where
    ParseWithDomainTupleClosureUsize<Domain0>: CallBool<V, U>,
    Domain0: container_of_impl::ParseCorpus<V>,
    *const T: GetI32Array<Domain0>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>> {
        ParseWithDomainTupleClosure::<T>::call_2::<U, Domain0, V>(this, i)
    }
}

rt::forward!(ParseWithDomainTupleClosure<TupleStringArbitraryImplValue> as CallWithIs<OptionalStringTupleCopyableAny, (), (), (), (), (), ()>: call(ret: *mut OptionalStringTupleCopyableAny, this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) = ParseWithDomainTupleClosure::<TupleStringArbitraryImplValue>::call_void);

impl<U: Copy, T: Copy, Domain0: Copy, V: Copy, W: Copy>
    Call_2<
        optional_2<
            TupleList<list<U, allocator<U>>>,
            __optional_move_base<
                TupleList<list<U, allocator<U>>>,
                __optional_destruct_base<TupleList<list<U, allocator<U>>>>,
            >,
        >,
        Domain0,
        V,
        W,
    > for ParseWithDomainTupleClosure<T>
where
    TupleList<list<U, allocator<U>>>: rt::Destroy,
    list<U, allocator<U>>: rt::Destroy,
    optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>: rt::Destroy,
    optional_2<
        list<U, allocator<U>>,
        __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
    >: rt::Destroy,
    W: container_of_impl::ParseCorpus_2<U, (), (), ()>,
    __list_imp<U, allocator<U>>: CreateNode<U, *mut U, U>,
    *const T: GetI32Array<Domain0>,
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut optional_2<
            TupleList<list<U, allocator<U>>>,
            __optional_move_base<
                TupleList<list<U, allocator<U>>>,
                __optional_destruct_base<TupleList<list<U, allocator<U>>>>,
            >,
        >,
        this: *const Self,
        i: integral_constant<usize>,
    ) {
        ParseWithDomainTupleClosure::<T>::call_3::<U, Domain0, V, W>(ret, this, i)
    }
}

impl<U: Copy, T: Copy, Domain0: Copy, V: Copy, W: Copy>
    CallWithIs<
        optional_2<
            TupleListList<list<U, allocator<U>>>,
            __optional_move_base<
                TupleListList<list<U, allocator<U>>>,
                __optional_destruct_base<TupleListList<list<U, allocator<U>>>>,
            >,
        >,
        Domain0,
        V,
        W,
        (),
        (),
        (),
    > for ParseWithDomainTupleClosure<T>
where
    optional_2<
        list<U, allocator<U>>,
        __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
    >: rt::Destroy,
    ContainerOfImplBase<Domain0, V, W, list<U, allocator<U>>>: ParseCorpus_4<U>,
    *const T: GetI32<Domain0, 0, Domain0, Domain0> + GetI32<Domain0, 1, Domain0, Domain0>,
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut optional_2<
            TupleListList<list<U, allocator<U>>>,
            __optional_move_base<
                TupleListList<list<U, allocator<U>>>,
                __optional_destruct_base<TupleListList<list<U, allocator<U>>>>,
            >,
        >,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) {
        ParseWithDomainTupleClosure::<T>::call_usize::<U, Domain0, V, W>(ret, this, i, i_2)
    }
}

impl<U: Copy, T: Copy, Domain0: Copy, Domain1: Copy, V: Copy, W: Copy, X: Copy>
    CallWithI<optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>, Domain0, Domain1, V, W, X>
    for ParseWithDomainTupleClosure<T>
where
    ParseWithDomainTupleClosure0<Domain0, Domain1>: CallU8<V, W, U, optional<W>>,
    Domain0: container_of_impl::ParseCorpus<V>,
    *const T: GetI32<Domain0, 0, Domain0, Domain1> + GetI32<Domain1, 1, Domain0, Domain1>,
    IRObject: domain_base::ToCorpus<W>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) -> optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>> {
        ParseWithDomainTupleClosure::<T>::call_usize_2::<U, Domain0, Domain1, V, W, X>(this, i, i_2)
    }
}

rt::forward!(ParseWithDomainTupleClosure<TupleThenSettleKind> as CallWith2I<OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) -> OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2 = ParseWithDomainTupleClosure::<TupleThenSettleKind>::call_u8);
rt::forward!(ParseWithDomainTupleClosure<TupleWrapperKind> as CallWith3I<OptionalElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) -> OptionalElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType = ParseWithDomainTupleClosure::<TupleWrapperKind>::call_op_kind);
rt::forward!(ParseWithDomainTupleClosure<TupleWasmOpcodeElementOfImplFloat32> as CallWithIs<OptionalElementOfImplCorpusTypeTupleCopyableAny_2, (), (), (), (), (), ()>: call(ret: *mut OptionalElementOfImplCorpusTypeTupleCopyableAny_2, this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) = ParseWithDomainTupleClosure::<TupleWasmOpcodeElementOfImplFloat32>::call_float32);
rt::forward!(ParseWithDomainTupleClosure<TupleWasmOpcodeElementOfImplBool> as CallWith3I_3<OptionalElementOfImplCorpusTypeTupleBool>: call(ret: *mut OptionalElementOfImplCorpusTypeTupleBool, this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = ParseWithDomainTupleClosure::<TupleWasmOpcodeElementOfImplBool>::call_simd128_array);
rt::forward!(ParseWithDomainTupleClosure<TupleWasmOpcodeElementOfImplFuzzBinopOp> as CallWith3I_3<OptionalElementOfImplCorpusTypeTupleCopyableAny_3>: call(ret: *mut OptionalElementOfImplCorpusTypeTupleCopyableAny_3, this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = ParseWithDomainTupleClosure::<TupleWasmOpcodeElementOfImplFuzzBinopOp>::call_wasm_opcode);
rt::forward!(ParseWithDomainTupleClosure<TupleWasmOpcodeElementOfImplSimd128> as CallWithIsAnd10Is<OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple>: call(ret: *mut OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple, this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>, i_5: integral_constant<usize>, i_6: integral_constant<usize>, i_7: integral_constant<usize>, i_8: integral_constant<usize>, i_9: integral_constant<usize>, i_10: integral_constant<usize>, i_11: integral_constant<usize>, i_12: integral_constant<usize>) = ParseWithDomainTupleClosure::<TupleWasmOpcodeElementOfImplSimd128>::call_usize_3);
rt::forward!(ParseWithDomainTupleClosure<TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl> as CallWithIsAnd7Is<OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType>: call(ret: *mut OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType, this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>, i_5: integral_constant<usize>, i_6: integral_constant<usize>, i_7: integral_constant<usize>, i_8: integral_constant<usize>, i_9: integral_constant<usize>) = ParseWithDomainTupleClosure::<TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl>::call_usize_3);
rt::forward!(ParseWithDomainTupleClosureWasmOpcodeWasmOpcode as CallWith12I_2<OptionalElementOfImplCorpusTypeTupleU8U8>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>, i_5: integral_constant<usize>, i_6: integral_constant<usize>, i_7: integral_constant<usize>, i_8: integral_constant<usize>, i_9: integral_constant<usize>, i_10: integral_constant<usize>, i_11: integral_constant<usize>, i_12: integral_constant<usize>, i_13: integral_constant<usize>) -> OptionalElementOfImplCorpusTypeTupleU8U8 = Self::call_usize_3);
rt::forward!(ParseWithDomainTupleClosure<TupleI32InRangeImpl> as CallWith2I<OptionalI32TupleI32>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) -> OptionalI32TupleI32 = ParseWithDomainTupleClosure::<TupleI32InRangeImpl>::call_arbitrary_binop_structure_closure);
rt::forward!(ParseWithDomainTupleClosure<TupleEdgeSpecSequenceContainerOfImpl> as CallWithIsAnd3Is<OptionalU8TupleList_2>: call(ret: *mut OptionalU8TupleList_2, this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>, i_5: integral_constant<usize>) = ParseWithDomainTupleClosure::<TupleEdgeSpecSequenceContainerOfImpl>::call_edge_spec);
rt::forward!(ParseWithDomainTupleClosure<tuple<SequenceContainerOfImplSourceModuleSpec, SequenceContainerOfImplSyntheticModuleKind, SequenceContainerOfImplDriverActionSpec>> as CallWithIsAndIs<OptionalU8TupleList>: call(ret: *mut OptionalU8TupleList, this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) = ParseWithDomainTupleClosure::<tuple<SequenceContainerOfImplSourceModuleSpec, SequenceContainerOfImplSyntheticModuleKind, SequenceContainerOfImplDriverActionSpec>>::call_driver_action_spec);
rt::forward!(ParseWithDomainTupleClosure<TupleSubTypeSequenceContainerOfImpl> as CallWithIs<OptionalTupleList, (), (), (), (), (), ()>: call(ret: *mut OptionalTupleList, this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) = ParseWithDomainTupleClosure::<TupleSubTypeSequenceContainerOfImpl>::call_constructor_of_closure);
rt::forward!(ParseWithDomainTupleClosure<TupleGenericKind> as CallWith2I<OptionalElementOfImplCorpusTypeTuple_2>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) -> OptionalElementOfImplCorpusTypeTuple_2 = ParseWithDomainTupleClosure::<TupleGenericKind>::call_nullability);
rt::forward!(ParseWithDomainTupleClosure<tuple<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>> as CallWithIsAndIs<OptionalTupleVariantList_2>: call(ret: *mut OptionalTupleVariantList_2, this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) = ParseWithDomainTupleClosure::<tuple<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>>::call_u32);

impl<T: Copy> CallWithIsAndIs<OptionalASTNodeTuple>
    for ParseWithDomainTupleClosure<tuple<InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<T, allocator<T>>>>>
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut OptionalASTNodeTuple,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        ParseWithDomainTupleClosure::<tuple<InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<T, allocator<T>>>>>::call_usize_3(ret, this, i, i_2, i_3)
    }
}

pub type ParseWithDomainTupleClosureNullability =
    ParseWithDomainTupleClosure_2<VariantOfImplGenericKind, ElementOfImpl<SharedFlag>, ElementOfImpl<Nullability>>;

pub type ParseWithDomainTupleClosureWasmOpcodeUsize = ParseWithDomainTupleClosureUsize_2<
    ElementOfImplWasmOpcode,
    ElementOfImplWasmOpcode,
    Domain<Simd128>,
    FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
>;

pub type ParseWithDomainTupleClosureSimd128DomainUsize =
    ParseWithDomainTupleClosureUsize_2<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>;

pub type ParseWithDomainTupleClosureArbitraryBinopStructureClosure =
    ParseWithDomainTupleClosure_2<InRangeImpl<i32>, InRangeImpl<i32>, MapImplI32>;

pub type ParseWithDomainTupleClosureFloat32 =
    ParseWithDomainTupleClosure_2<ElementOfImplWasmOpcode, Domain<Float32>, Domain<Float32>>;

pub type ParseWithDomainTupleClosureFuzzExtMulPairwiseTree = ParseWithDomainTupleClosureUsize_2<
    AggregateOfImplSimd128DomainSimd128Domain,
    Domain<FuzzExtMulPairwiseTree>,
    InRangeImpl<i32>,
    ArbitraryImplBool,
>;

pub type ParseWithDomainTupleClosureOpKind = ParseWithDomainTupleClosureUsize_2<
    ElementOfImpl<WrapperKind>,
    ElementOfImpl<OpKind>,
    ElementOfImpl<OpKind>,
    ArbitraryImpl<u8>,
>;

pub type ParseWithDomainTupleClosureU8ArbitraryImpl =
    ParseWithDomainTupleClosure_2<ElementOfImpl<ThenSettleKind>, ElementOfImpl<OpKind>, ArbitraryImpl<u8>>;

pub type ParseWithDomainTupleClosure0I32 = ParseWithDomainTupleClosure0<
    AssociativeContainerOfImpl<SetI32Allocator, InRangeImpl<i32>, i32>,
    AssociativeContainerOfImpl<SetI32Allocator, InRangeImpl<i32>, i32>,
>;

pub type ParseWithDomainTupleClosureU8Vector =
    ParseWithDomainTupleClosure_2<InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<u8, allocator<u8>>>>;

pub type ParseWithDomainTupleClosureU16 =
    ParseWithDomainTupleClosure_2<InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<u16, allocator<u16>>>>;

pub type ParseWithDomainTupleClosureSimd128DomainSimd128 =
    ParseWithDomainTupleClosure_2<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>;

pub type ParseWithDomainTupleClosureSimd128Array = ParseWithDomainTupleClosureUsize_2<
    ElementOfImplWasmOpcode,
    AggregateOfImplSimd128DomainSimd128,
    InRangeImpl<i32>,
    ArbitraryImplBool,
>;

rt::forward!(ParseWithDomainTupleClosureUsize<Domain<Value>> as Call<TupleCopyableAny, CopyableAny, OptionalCopyableAny>: call(ret: *mut OptionalCopyableAnyTuple, this: *const Self, opts: *mut OptionalCopyableAny) = Self::call::<TupleCopyableAny, CopyableAny>);
rt::forward!(ParseWithDomainTupleClosureUsize<ArbitraryImplString> as Call<TupleStringBasicStringI8, string, OptionalStringBasicString>: call(ret: *mut OptionalStringTupleI8, this: *const Self, opts: *mut OptionalStringBasicString) = Self::call::<TupleStringBasicStringI8, string>);
rt::forward!(ParseWithDomainTupleClosureUsize<MapImplValue> as Call<TupleTuple<TupleCopyableAny>, TupleCopyableAny, OptionalCopyableAnyTuple>: call(ret: *mut optional_2<TupleTuple<TupleCopyableAny>, OptionalMoveBaseCopyableAnyTupleTuple>, this: *const Self, opts: *mut OptionalCopyableAnyTuple) = Self::call::<TupleTuple<TupleCopyableAny>, TupleCopyableAny>);
rt::forward!(ParseWithDomainTupleClosureUsize<AggregateOfImplDriverActionSpec> as Call<TupleU8Tuple, TupleU8ListTupleU8, OptionalU8TupleList>: call(ret: *mut OptionalU8TupleTuple, this: *const Self, opts: *mut OptionalU8TupleList) = ParseWithDomainTupleClosureUsize::<AggregateOfImplDriverActionSpec>::call_u8);
rt::forward!(ParseWithDomainTupleClosureUsize<AggregateOfImplConstructorOfClosure> as CallBool<OptionalElementOfImplCorpusTypeVariant_4, TupleElementOfImplCorpusTypeTuple>: call(this: *const Self, opts: OptionalElementOfImplCorpusTypeVariant_4) -> OptionalElementOfImplCorpusTypeVariantTuple = ParseWithDomainTupleClosureUsize::<AggregateOfImplConstructorOfClosure>::call_element_of_impl_corpus_type_tuple);

impl<T: Copy, U: Copy, Domain0: Copy> CallBool<optional<T>, U> for ParseWithDomainTupleClosureUsize<Domain0>
where
    U: NewWithU<T, T>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        opts: optional<T>,
    ) -> optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>> {
        ParseWithDomainTupleClosureUsize::<Domain0>::call_optional::<T, U>(this, opts)
    }
}

impl<T: Copy, U: Copy, V: Copy, Domain0: Copy, Domain1: Copy> CallU8<optional<T>, U, V, optional<U>>
    for ParseWithDomainTupleClosure0<Domain0, Domain1>
where
    V: NewWith2U<T, U>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        opts: optional<T>,
        opts_2: optional<U>,
    ) -> optional_2<V, OptionalMoveBaseTrue<V, __optional_copy_base<V>>> {
        ParseWithDomainTupleClosure0::<Domain0, Domain1>::call_optional::<T, U, V>(this, opts, opts_2)
    }
}

impl<T: Copy, Domain0: Copy>
    Call<
        TupleList<list<T, allocator<T>>>,
        list<T, allocator<T>>,
        optional_2<
            list<T, allocator<T>>,
            __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
        >,
    > for ParseWithDomainTupleClosureUsize<Domain0>
where
    TupleList<list<T, allocator<T>>>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut optional_2<
            TupleList<list<T, allocator<T>>>,
            __optional_move_base<
                TupleList<list<T, allocator<T>>>,
                __optional_destruct_base<TupleList<list<T, allocator<T>>>>,
            >,
        >,
        this: *const Self,
        opts: *mut optional_2<
            list<T, allocator<T>>,
            __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
        >,
    ) {
        ParseWithDomainTupleClosureUsize::<Domain0>::call_list::<T>(ret, this, opts)
    }
}

rt::forward!(ParseWithDomainTupleClosure0<OneOfImplConstructorOfClosure, ArbitraryImplBool> as CallU8<optional_2<variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>, OptionalMoveBaseElementOfImplCorpusTypeVariantVariant>, bool, TupleElementOfImplCorpusTypeVariantVariant, optional<bool>>: call(this: *const Self, opts: optional_2<variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>, OptionalMoveBaseElementOfImplCorpusTypeVariantVariant>, opts_2: optional<bool>) -> OptionalElementOfImplCorpusTypeVariant_4 = ParseWithDomainTupleClosure0::<OneOfImplConstructorOfClosure, ArbitraryImplBool>::call);
rt::forward!(ParseWithDomainTupleClosureUsize<VariantOfImplNumType> as CallBool<optional_2<variant_3<8, CopyAssignmentElementOfImplCorpusType>, OptionalMoveBaseElementOfImplCorpusTypeVariant>, crate::test_::unittests::copies::lib::tuple::TupleElementOfImplCorpusTypeVariant>: call(this: *const Self, opts: optional_2<variant_3<8, CopyAssignmentElementOfImplCorpusType>, OptionalMoveBaseElementOfImplCorpusTypeVariant>) -> OptionalElementOfImplCorpusTypeVariant_3 = ParseWithDomainTupleClosureUsize::<VariantOfImplNumType>::call_element_of_impl_corpus_type_optional);
