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

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, EdgeKind, OpKind, ThenSettleKind, WrapperKind,
};
use crate::experimental::redline::base::json_parser::{Construct, ConstructCopy};
use crate::include::v8_persistent_handle;
use crate::include::cppgc::cross_thread_persistent::ToBool;
use crate::lib::absl::types::span::Span;
use crate::lib::array::array;
use crate::lib::json::value::Value;
use crate::lib::list::{
    End, Insert, ListCopyableAny, ListElementOfImplCorpusTypeAllocator,
    ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType, ListElementOfImplCorpusTypeTupleAllocatorU8,
    ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator, ListI32Allocator, ListI8TupleAllocator,
    ListI8VariantTupleAllocator, ListString, ListU8TupleAllocator, ListU8TupleListTupleAllocator, ListVariant, list,
};
use crate::lib::map::MapValueString;
use crate::lib::memory::allocator;
use crate::lib::optional::{
    Deref, NULLOPT, OptionalCopyableAnyListTuple, OptionalCopyableAnyTuple, OptionalCopyableAnyTupleCopyableAny,
    OptionalCopyableAnyTupleTuple, OptionalElementOfImplCorpusTypeTuple,
    OptionalElementOfImplCorpusTypeTupleCopyableAny, OptionalElementOfImplCorpusTypeTupleTuple,
    OptionalElementOfImplCorpusTypeTupleVariantTuple, OptionalElementOfImplCorpusTypeTupleVariantTupleListTuple,
    OptionalElementOfImplCorpusTypeTupleVariantTupleVariantTuple, OptionalI32Tuple, OptionalMoveBaseASTNode,
    OptionalMoveBaseASTNodeTuple, OptionalMoveBaseCopyableAny, OptionalMoveBaseCopyableAnyTupleCopyableAnyCopyableAny,
    OptionalMoveBaseCopyableAnyTupleCopyableAnyCopyableAny_2, OptionalMoveBaseCopyableAnyTupleTupleI32,
    OptionalMoveBaseCopyableAnyVariantCopyableAny, OptionalMoveBaseCopyableAnyVariantCopyableAnyListTuple,
    OptionalMoveBaseElementOfImplCorpusTypeList, OptionalMoveBaseElementOfImplCorpusTypeTupleBool,
    OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny,
    OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAnyTuple,
    OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny_3,
    OptionalMoveBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType,
    OptionalMoveBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType_2,
    OptionalMoveBaseElementOfImplCorpusTypeTupleListElementOfImplCorpusType,
    OptionalMoveBaseElementOfImplCorpusTypeTupleListU8,
    OptionalMoveBaseElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType,
    OptionalMoveBaseElementOfImplCorpusTypeTupleU8U8, OptionalMoveBaseElementOfImplCorpusTypeTupleVariant,
    OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleListTupleVariant,
    OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariant,
    OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariantTupleTuple,
    OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
    OptionalMoveBaseElementOfImplCorpusTypeVariantTuple, OptionalMoveBaseI32TupleI32, OptionalMoveBaseI8TupleList,
    OptionalMoveBaseI8VariantTupleList, OptionalMoveBaseStringTupleCopyableAny, OptionalMoveBaseTrue,
    OptionalMoveBaseTupleVariantTupleListTupleVariantTuple, OptionalMoveBaseU8TupleList,
    OptionalMoveBaseU8TupleListTuple, OptionalMoveBaseU8TupleListTupleList, OptionalMoveBaseU8TupleListTupleListTuple,
    OptionalMoveBaseVariantTupleListTupleVariantTupleList, OptionalStringBasicString, OptionalStringDictionaryEntry,
    OptionalStringTuple, OptionalStringTupleListTuple, OptionalTupleListTupleVariantTupleListTuple,
    OptionalTupleVariantTupleVariantTupleListTuple, OptionalU8Array, OptionalU8Tuple,
    OptionalU8TupleListTupleListTupleTuple, OptionalVariant, __optional_copy_base, __optional_destruct_base,
    __optional_move_base, nullopt_t, optional, optional_2,
};
use crate::lib::string::{BasicStringShortI8, CharTraitsI8, basic_string};
use crate::lib::tuple::{
    Get, Get_2, Get_3, TupleBoolArbitraryImpl, TupleBoolElementOfImpl, TupleBoolElementOfImplCorpusType,
    TupleCopyableAnyASTNode_2, TupleCopyableAnyCopyableAnyCopyableAny_2, TupleCopyableAnyCopyableAnyTupleCopyableAny,
    TupleCopyableAnyCopyableAny_2, TupleCopyableAnyElementOfImplCorpusType_2, TupleCopyableAnyStringBasicString,
    TupleCopyableAnyTupleCopyableAny, TupleDefaultExportKindElementOfImpl, TupleEdgeKind,
    TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny, TupleElementOfImplCorpusTypeCopyableAny_2,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant, TupleElementOfImplCorpusTypeElementOfImplCorpusType_3,
    TupleElementOfImplCorpusTypeListU8,
    TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
    TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2, TupleElementOfImplCorpusTypeU8U8, TupleFlagsDomainU16,
    TupleFlagsDomainU8, TupleFloat32Domain, TupleFloat32DomainFloat32, TupleFuzzExtMulPairwiseTreeElementOfImpl,
    TupleI32I32Tuple, TupleI32InRangeImplI32InRangeImpl, TupleOpKindElementOfImplThenSettleKind,
    TupleOpKindElementOfImplWrapperKind, TupleSharedFlagElementOfImpl, TupleSimd128Domain, TupleSimd128DomainSimd128,
    TupleString_2, TupleSyntheticModuleKindVectorSequenceContainerOfImpl, TupleU8ArbitraryImpl, TupleValueDomainString,
    TupleValueDomainValue, TupleWasmOpcodeElementOfImplSimd128, TupleWasmOpcodeElementOfImplU8,
    TupleWasmOpcodeElementOfImplWasmOpcode, get_t, get_t_0_2, get_t_0_5, get_t_0_6, get_t_0_7, get_t_0_8,
    get_t_0_tuple, get_t_0_tuple_2, get_t_1, get_t_10, get_t_10_tuple, get_t_11, get_t_11_tuple, get_t_12, get_t_1_4,
    get_t_1_5, get_t_1_6, get_t_1_7, get_t_1_tuple, get_t_1_tuple_2, get_t_2_2, get_t_2_5, get_t_2_6, get_t_2_7,
    get_t_2_8, get_t_2_tuple, get_t_3, get_t_3_4, get_t_3_5, get_t_3_6, get_t_3_tuple_2, get_t_4, get_t_4_2, get_t_4_3,
    get_t_4_4, get_t_5_3, get_t_5_4, get_t_5_tuple, get_t_6, get_t_6_2, get_t_6_tuple, get_t_7, get_t_7_2,
    get_t_7_tuple, get_t_8, get_t_8_2, get_t_8_tuple, get_t_9, get_t_9_tuple, tuple, tuple_2, tuple_3, tuple_4,
};
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::in_place_index_t;
use crate::lib::variant::{
    AccessBase, Construct_3, CopyAssignmentTriviallyAvailable, CtorGenericConstructClosure, DestroyClosure, GetAlt_17,
    GetAlt_2, GetAlt_6, GetAlt_7, ImplCopyableAnyCopyableAny, ImplTuple, Index, UnionAvailable, UnionAvailable_2,
    UnionAvailable_3, UnionAvailable_5, UnionTriviallyAvailable, UnionTriviallyAvailable_2,
    UnionTupleListTupleVariantTupleListTuple0, ValuelessByException, VariantCopyableAny, VariantCopyableAnyListTuple,
    VariantElementOfImplCorpusTypeElementOfImplCorpusType, VariantElementOfImplCorpusTypeI8, VariantFlag, VariantI32,
    VariantI8U16, VariantI8U8, VariantTupleListTupleVariantTupleListTuple,
    VariantTupleVariantTupleVariantTupleListTuple, VariantU32ElementOfImplCorpusType, VisitAlt, VisitAltAt,
    VisitationBase, __base, __base_2, __base_3, __copy_assignment, __copy_constructor, __dtor, __impl, __impl_3,
    __move_constructor, __traits, __traits_2, __traits_3, __union, __variant, get_v, get_v_2, variant, variant_2,
    variant_3,
};
use crate::lib::vector::{
    VectorFieldTypeAllocator, VectorFuzzBinopOpAllocator, VectorI32Allocator, VectorIRObject,
    VectorRecursionGroupAllocator, VectorU16Allocator, VectorValTypeAllocator, VectorWasmType, vector,
};
use crate::src::base::flags::FlagsPropertyHandlerFlags;
use crate::src::common::simd128::Simd128;
use crate::src::copies::lib::utility::{IN_PLACE_INDEX_0, IN_PLACE_INDEX_1, IN_PLACE_INDEX_2, IN_PLACE_INDEX_3};
use crate::src::copies::lib::vector::VectorBoolAllocator;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::value_type::{Nullability, ValueType};
use crate::test_::unittests::copies::lib::list::ListTuple;
use crate::test_::unittests::copies::lib::optional::OptionalMoveBaseList;
use crate::test_::unittests::copies::lib::variant::{
    UnionCopyableAny0CopyableAny, VariantElementOfImplCorpusTypeTupleTuple, VariantElementOfImplCorpusTypeVariantTuple,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImplGenericKind, ElementOfImplWasmOpcode,
};
use crate::test_::unittests::regexp::regexp_fuzzer::ArbitraryBytesClosure;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::FuzzExtMulPairwiseTree;
use crate::third_party::fuzztest::src::fuzztest::domain_core;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::{
    aggregate_of_impl, container_of_impl, domain_base, element_of_impl, in_grammar_impl, map_impl, one_of_impl,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplConstructorOfClosure, AggregateOfImplFieldTypeAggregateOfImpl,
    AggregateOfImplFieldTypeVectorSequenceContainerOfImpl, AggregateOfImplI32ArbitraryImplI32,
    AggregateOfImplSimd128Domain, AggregateOfImplSimd128DomainSimd128, AggregateOfImplSimd128DomainSimd128Domain,
    AggregateOfImplSourceModuleSpec, AggregateOfImplStringArbitraryImplStringPair, AggregateOfImplSubType,
    AggregateOfImplThenSettleKind, AggregateOfImplU8InRangeImpl, AggregateOfImplValType, AggregateOfImplValueType,
    Call_10, Call_12, Call_13, Call_14, Call_15, Call_16, Call_22, Call_23, Call_5, Call_6, Call_9, ParseCorpus,
    ParseCorpus_2, SerializeCorpus,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImpl, ArbitraryImplBool, ArbitraryImplString,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::bit_flag_combination_of_impl::BitFlagCombinationOfImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImpl, AssociativeContainerOfImplI32, ContainerOfImplBase,
    ContainerOfImplBaseConstructorOfClosure, ContainerOfImplBaseDriverActionSpec, ContainerOfImplBaseEdgeSpec,
    ContainerOfImplBaseI32Allocator, ContainerOfImplBaseI8CharTraits, ContainerOfImplBaseOpKind,
    ContainerOfImplBaseSubType, ContainerOfImplBaseSyntheticModuleKind, ContainerOfImplBaseU8,
    ContainerOfImplBaseU8InRangeImpl, SequenceContainerOfImpl,
    SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl,
    SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl,
    SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl,
    SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl,
    SequenceContainerOfImplConstructorOfClosureSubType, SequenceContainerOfImplConstructorOfClosureValType,
    SequenceContainerOfImplDriverActionSpec, SequenceContainerOfImplEdgeSpec, SequenceContainerOfImplFieldType,
    SequenceContainerOfImplRecursionGroup, SequenceContainerOfImplSourceModuleSpec, SequenceContainerOfImplStmtSpec,
    SequenceContainerOfImplSyntheticModuleKind, SequenceContainerOfImplU16, SequenceContainerOfImplU8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase, DomainBaseBoolArbitraryImpl, DomainBaseI32InRangeImpl, DomainBaseU8ArbitraryImpl,
    DomainBaseU8InRangeImpl,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType, ElementOfImplSharedFlag,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::FilterImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::{ASTNode, InGrammarImpl};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImpl, MapImplI32, MapImplNullability, MapImplNumType, MapImplNumTypeVariant, MapImplStringMap, MapImplU8,
    MapImplValue, MapImplValueVector, ReversibleMapImplArbitraryFloat32Closure, ReversibleMapImplArbitrarySimdClosure,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    Call_4, OneOfImplConstructorOfClosure, OneOfImplI32, OneOfImplI8, OneOfImplRecursionGroup, OneOfImplU32,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::variant_of_impl::{
    VariantOfImplFunctionType, VariantOfImplGenericKind, VariantOfImplNumType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{
    ApplyIndex_7, SwitchClosure, apply_index, apply_index_1, apply_index_12, apply_index_12_3, apply_index_13,
    apply_index_13_2, apply_index_1_2, apply_index_2_2, apply_index_2_3, apply_index_3, apply_index_3_2, apply_index_4,
    apply_index_4_2, apply_index_5, apply_index_5_2, apply_index_9, apply_index_9_3,
    apply_index_parse_with_domain_tuple_closure_1, apply_index_parse_with_domain_tuple_closure_1_2,
    apply_index_parse_with_domain_tuple_closure_1_3, apply_index_parse_with_domain_tuple_closure_1_4,
    apply_index_parse_with_domain_tuple_closure_1_5, apply_index_parse_with_domain_tuple_closure_1_6,
    apply_index_parse_with_domain_tuple_closure_2, apply_index_parse_with_domain_tuple_closure_3,
    apply_index_serialize_with_domain_tuple_closure_1, apply_index_serialize_with_domain_tuple_closure_1_11,
    apply_index_serialize_with_domain_tuple_closure_1_3, apply_index_serialize_with_domain_tuple_closure_2,
    apply_index_serialize_with_domain_tuple_closure_2_2, apply_index_serialize_with_domain_tuple_closure_2_3,
    apply_index_serialize_with_domain_tuple_closure_2_4, apply_index_serialize_with_domain_tuple_closure_2_5,
    apply_index_serialize_with_domain_tuple_closure_2_6, apply_index_serialize_with_domain_tuple_closure_2_7,
    apply_index_serialize_with_domain_tuple_closure_2_8, apply_index_serialize_with_domain_tuple_closure_2_9,
    apply_index_serialize_with_domain_tuple_closure_3, apply_index_serialize_with_domain_tuple_closure_3_2,
    apply_index_serialize_with_domain_tuple_closure_3_3, apply_index_serialize_with_domain_tuple_closure_3_4,
    apply_index_serialize_with_domain_tuple_closure_3_5, apply_index_serialize_with_domain_tuple_closure_3_6,
    apply_index_serialize_with_domain_tuple_closure_3_7, apply_index_serialize_with_domain_tuple_closure_3_8,
    apply_index_serialize_with_domain_tuple_closure_3_9, switch, switch_2, switch_3,
};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::{IRObject, New, ToCorpus, ToCorpus_2};
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    ContainerDictionary, DictionaryEntry,
};

// Helper serialization functions for common patterns: optional/variant/tuple.

pub unsafe fn serialize_with_domain_variant<
    Domain0: Copy,
    Domain1: Copy,
    Domain2: Copy,
    Domain3: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
>(
    ret: *mut IRObject,
    domains: *const tuple_4<Domain0, Domain1, Domain2, Domain3>,
    v: *const variant_3<
        T,
        U,
        V,
        W,
        __copy_assignment<__traits<T, U, V, W>, __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>>,
    >,
) where
    SwitchClosure<4, SerializeWithDomainVariantClosure_2<Domain0, Domain1, Domain2, Domain3, T, U, V, W, X>>:
        aggregate_of_impl::Call_3<
                *const Option<
                    unsafe fn(
                        *mut SerializeWithDomainVariantClosure_2<Domain0, Domain1, Domain2, Domain3, T, U, V, W, X>,
                    ),
                >,
            >,
{
    *ret = IRObject::new();
    let _obj = rt::guard(ret);
    let subs = IRObject::mutable_subs(ret);
    {
        rt::temp!(t, IRObject);
        IRObject::from_corpus::<usize>(
            t.p(),
            variant_3::<
                T,
                U,
                V,
                W,
                __copy_assignment<
                    __traits<T, U, V, W>,
                    __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
                >,
            >::index(v),
        );
        VectorIRObject::push_back_move_move_3(subs, t.live());
    }
    switch::<SerializeWithDomainVariantClosure_2<Domain0, Domain1, Domain2, Domain3, T, U, V, W, X>, 4>(
        variant_3::<
            T,
            U,
            V,
            W,
            __copy_assignment<
                __traits<T, U, V, W>,
                __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
            >,
        >::index(v),
        SerializeWithDomainVariantClosure_2::<Domain0, Domain1, Domain2, Domain3, T, U, V, W, X> {
            subs,
            domains,
            v,
            _of: std::marker::PhantomData,
        },
    );
    core::mem::forget(_obj);
}

pub unsafe fn serialize_with_domain_variant_tuple<Domain0: Copy, Domain1: Copy, Domain2: Copy, T: Copy>(
    ret: *mut IRObject,
    domains: *const tuple_3<Domain0, Domain1, Domain2>,
    v: *const T,
) where
    T: Index,
    SwitchClosure<3, SerializeWithDomainVariantClosure_3<Domain0, Domain1, Domain2, T>>: aggregate_of_impl::Call_2<
            *const Option<unsafe fn(*mut SerializeWithDomainVariantClosure_3<Domain0, Domain1, Domain2, T>)>,
        >,
{
    *ret = IRObject::new();
    let _obj = rt::guard(ret);
    let subs = IRObject::mutable_subs(ret);
    {
        rt::temp!(t, IRObject);
        IRObject::from_corpus::<usize>(t.p(), <T as Index>::index(v));
        VectorIRObject::push_back_move_move_3(subs, t.live());
    }
    switch::<SerializeWithDomainVariantClosure_3<Domain0, Domain1, Domain2, T>, 3>(
        <T as Index>::index(v),
        SerializeWithDomainVariantClosure_3::<Domain0, Domain1, Domain2, T> { subs, domains, v },
    );
    core::mem::forget(_obj);
}

pub unsafe fn serialize_with_domain_variant_tuple_variant<Domain0: Copy, Domain1: Copy, T: Copy>(
    ret: *mut IRObject,
    domains: *const tuple_2<Domain0, Domain1>,
    v: *const T,
) where
    T: Index,
    SwitchClosure<2, SerializeWithDomainVariantClosure<Domain0, Domain1, T>>: aggregate_of_impl::Call<
            *const Option<unsafe fn(*mut SerializeWithDomainVariantClosure<Domain0, Domain1, T>)>,
            (),
            (),
        >,
{
    *ret = IRObject::new();
    let _obj = rt::guard(ret);
    let subs = IRObject::mutable_subs(ret);
    {
        rt::temp!(t, IRObject);
        IRObject::from_corpus::<usize>(t.p(), <T as Index>::index(v));
        VectorIRObject::push_back_move_move_3(subs, t.live());
    }
    switch::<SerializeWithDomainVariantClosure<Domain0, Domain1, T>, 2>(
        <T as Index>::index(v),
        SerializeWithDomainVariantClosure::<Domain0, Domain1, T> { subs, domains, v },
    );
    core::mem::forget(_obj);
}

pub trait SerializeWithDomainVariant<Domain0, Domain1, T>: Sized {
    unsafe fn serialize_with_domain_variant(ret: *mut IRObject, domains: *const tuple_2<Domain0, Domain1>, v: *const T);
}

pub unsafe fn serialize_with_domain_variant_tuple_2(
    ret: *mut IRObject,
    domains: *const tuple_2<AggregateOfImplSubType, AggregateOfImplSubType>,
    v: *const VariantTupleListTupleVariantTupleListTuple,
) {
    *ret = IRObject::new();
    let _obj = rt::guard(ret);
    let subs = IRObject::mutable_subs(ret);
    {
        rt::temp!(t, IRObject);
        IRObject::from_corpus::<usize>(t.p(), VariantTupleListTupleVariantTupleListTuple::index(v));
        VectorIRObject::push_back_move_move_3(subs, t.live());
    }
    switch::<SerializeWithDomainVariantClosureRecursionGroup, 2>(
        VariantTupleListTupleVariantTupleListTuple::index(v),
        SerializeWithDomainVariantClosureRecursionGroup { subs, domains, v },
    );
    core::mem::forget(_obj);
}

pub unsafe fn serialize_with_domain_variant_variant<Domain0: Copy, Domain1: Copy, T: Copy, U: Copy, V: Copy>(
    ret: *mut IRObject,
    domains: *const tuple_2<Domain0, Domain1>,
    v: *const variant_2<T, U, V>,
) where
    SwitchClosure<2, SerializeWithDomainVariantClosure<Domain0, Domain1, variant_2<T, U, V>>>: aggregate_of_impl::Call<
            *const Option<unsafe fn(*mut SerializeWithDomainVariantClosure<Domain0, Domain1, variant_2<T, U, V>>)>,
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
        VectorIRObject::push_back_move_move_3(subs, t.live());
    }
    switch::<SerializeWithDomainVariantClosure<Domain0, Domain1, variant_2<T, U, V>>, 2>(
        (*v).index(),
        SerializeWithDomainVariantClosure::<Domain0, Domain1, variant_2<T, U, V>> { subs, domains, v },
    );
    core::mem::forget(_obj);
}

impl
    SerializeWithDomainVariant<AggregateOfImplValueType, MapImplNullability, VariantElementOfImplCorpusTypeVariantTuple>
    for *mut IRObject
{
    #[inline(always)]
    unsafe fn serialize_with_domain_variant(
        ret: Self,
        domains: *const tuple_2<AggregateOfImplValueType, MapImplNullability>,
        v: *const VariantElementOfImplCorpusTypeVariantTuple,
    ) {
        serialize_with_domain_variant_tuple_variant::<
            AggregateOfImplValueType,
            MapImplNullability,
            VariantElementOfImplCorpusTypeVariantTuple,
        >(ret, domains, v)
    }
}

impl SerializeWithDomainVariant<MapImplNumTypeVariant, MapImplNumType, VariantElementOfImplCorpusTypeTupleTuple>
    for *mut IRObject
{
    #[inline(always)]
    unsafe fn serialize_with_domain_variant(
        ret: Self,
        domains: *const tuple_2<MapImplNumTypeVariant, MapImplNumType>,
        v: *const VariantElementOfImplCorpusTypeTupleTuple,
    ) {
        serialize_with_domain_variant_tuple_variant::<
            MapImplNumTypeVariant,
            MapImplNumType,
            VariantElementOfImplCorpusTypeTupleTuple,
        >(ret, domains, v)
    }
}

impl<Domain0: Copy, Domain1: Copy, T: Copy, U: Copy, V: Copy>
    SerializeWithDomainVariant<Domain0, Domain1, variant_2<T, U, V>> for *mut IRObject
where
    SwitchClosure<2, SerializeWithDomainVariantClosure<Domain0, Domain1, variant_2<T, U, V>>>: aggregate_of_impl::Call<
            *const Option<unsafe fn(*mut SerializeWithDomainVariantClosure<Domain0, Domain1, variant_2<T, U, V>>)>,
            (),
            (),
        >,
{
    #[inline(always)]
    unsafe fn serialize_with_domain_variant(
        ret: Self,
        domains: *const tuple_2<Domain0, Domain1>,
        v: *const variant_2<T, U, V>,
    ) {
        serialize_with_domain_variant_variant::<Domain0, Domain1, T, U, V>(ret, domains, v)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainVariantClosureRecursionGroup {
    pub subs: *mut VectorIRObject,
    pub domains: *const tuple_2<AggregateOfImplSubType, AggregateOfImplSubType>,
    pub v: *const VariantTupleListTupleVariantTupleListTuple,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainVariantClosure_2<
    Domain0,
    Domain1,
    Domain2,
    Domain3,
    T = ElementOfImplCorpusType,
    U = list<
        tuple<variant_2<i8, T, UnionTriviallyAvailable_2<0, i8, T, 1, 2>>>,
        allocator<tuple<variant_2<i8, T, UnionTriviallyAvailable_2<0, i8, T, 1, 2>>>>,
    >,
    V = list<tuple<i8>, allocator<tuple<i8>>>,
    W = vector<u16, allocator<u16>>,
    X = __union<0, U, V, W, UnionAvailable_3<1, U, V, W, UnionAvailable_2<2, V, W, UnionAvailable_5<3, W, 4>>>>,
> {
    pub subs: *mut VectorIRObject,
    pub domains: *const tuple_4<Domain0, Domain1, Domain2, Domain3>,
    pub v: *const variant_3<
        T,
        U,
        V,
        W,
        __copy_assignment<__traits<T, U, V, W>, __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>>,
    >,
    pub _of: std::marker::PhantomData<(T, U, V, W)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainVariantClosure<
    Domain0,
    Domain1,
    T = variant_2<ElementOfImplCorpusType, u32, UnionTriviallyAvailable<0, ElementOfImplCorpusType, u32, 1, 2>>,
> {
    pub subs: *mut VectorIRObject,
    pub domains: *const tuple_2<Domain0, Domain1>,
    pub v: *const T,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainVariantClosure_3<
    Domain0,
    Domain1,
    Domain2,
    T = variant<
        CopyableAny,
        tuple<list<CopyableAny, allocator<CopyableAny>>>,
        tuple<
            list<
                tuple_2<basic_string<i8, CharTraitsI8, BasicStringShortI8>, CopyableAny>,
                allocator<tuple_2<basic_string<i8, CharTraitsI8, BasicStringShortI8>, CopyableAny>>,
            >,
        >,
        __copy_assignment<
            __traits_2<
                CopyableAny,
                tuple<list<CopyableAny, allocator<CopyableAny>>>,
                tuple<
                    list<
                        tuple_2<basic_string<i8, CharTraitsI8, BasicStringShortI8>, CopyableAny>,
                        allocator<tuple_2<basic_string<i8, CharTraitsI8, BasicStringShortI8>, CopyableAny>>,
                    >,
                >,
            >,
            __copy_constructor<
                __traits_2<
                    CopyableAny,
                    tuple<list<CopyableAny, allocator<CopyableAny>>>,
                    tuple<
                        list<
                            tuple_2<basic_string<i8, CharTraitsI8, BasicStringShortI8>, CopyableAny>,
                            allocator<tuple_2<basic_string<i8, CharTraitsI8, BasicStringShortI8>, CopyableAny>>,
                        >,
                    >,
                >,
                __base<
                    1,
                    CopyableAny,
                    tuple<list<CopyableAny, allocator<CopyableAny>>>,
                    tuple<
                        list<
                            tuple_2<basic_string<i8, CharTraitsI8, BasicStringShortI8>, CopyableAny>,
                            allocator<tuple_2<basic_string<i8, CharTraitsI8, BasicStringShortI8>, CopyableAny>>,
                        >,
                    >,
                    UnionAvailable<
                        0,
                        CopyableAny,
                        tuple<list<CopyableAny, allocator<CopyableAny>>>,
                        tuple<
                            list<
                                tuple_2<basic_string<i8, CharTraitsI8, BasicStringShortI8>, CopyableAny>,
                                allocator<tuple_2<basic_string<i8, CharTraitsI8, BasicStringShortI8>, CopyableAny>>,
                            >,
                        >,
                        1,
                        2,
                        3,
                    >,
                >,
            >,
        >,
    >,
> {
    pub subs: *mut VectorIRObject,
    pub domains: *const tuple_3<Domain0, Domain1, Domain2>,
    pub v: *const T,
}

impl SerializeWithDomainVariantClosureValue {
    #[inline]
    pub unsafe fn call_usize<const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        *const TupleValueDomainValue:
            Get_3<*const Domain<Value>, N, Domain<Value>, Domain<Value>, Domain<Value>, Domain<Value>>,
        AccessBase: GetAlt_7<
                CopyableAny,
                CopyableAny,
                CopyableAny,
                CopyableAny,
                UnionCopyableAny0CopyableAny,
                N,
                CopyableAny,
                *const ImplCopyableAnyCopyableAny,
            >,
    {
        {
            rt::temp!(t, IRObject);
            VectorIRObject::push_back_move_move_3((*this).subs, {
                Domain::<Value>::serialize_corpus_2(
                    t.p(),
                    <*const TupleValueDomainValue as Get_3<
                        *const Domain<Value>,
                        N,
                        Domain<Value>,
                        Domain<Value>,
                        Domain<Value>,
                        Domain<Value>,
                    >>::get((*this).domains),
                    get_v::<VariantCopyableAny, CopyableAny, N>((*this).v),
                );
                t.live()
            });
        }
    }
}

impl<Domain0: Copy, Domain1: Copy, Domain2: Copy, T: Copy>
    SerializeWithDomainVariantClosure_3<Domain0, Domain1, Domain2, T>
{
    #[inline]
    pub unsafe fn call<U: Copy, V: Copy, W: Copy, const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        U: SerializeCorpus<V, W>,
        *const tuple_3<Domain0, Domain1, Domain2>: Get<*const U, N, Domain0, Domain1, Domain2>,
        T: Index + ValuelessByException,
        __variant: GetAlt_2<T, N, V, *const T>,
    {
        {
            rt::temp!(t, IRObject);
            VectorIRObject::push_back_move_move_3((*this).subs, {
                <U as SerializeCorpus<V, W>>::serialize_corpus(
                    t.p(),
                    <*const tuple_3<Domain0, Domain1, Domain2> as Get<*const U, N, Domain0, Domain1, Domain2>>::get(
                        (*this).domains,
                    ),
                    get_v::<T, V, N>((*this).v),
                );
                t.live()
            });
        }
    }
}

impl<Domain0: Copy, Domain1: Copy, T: Copy> SerializeWithDomainVariantClosure<Domain0, Domain1, T> {
    #[inline]
    pub unsafe fn call_2<U: Copy, V: Copy, const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        U: SerializeCorpus<V, ()>,
        *const tuple_2<Domain0, Domain1>: Get_2<*const U, N, Domain0, Domain1>,
        T: Index + ValuelessByException,
        __variant: GetAlt_2<T, N, V, *const T>,
    {
        {
            rt::temp!(t, IRObject);
            VectorIRObject::push_back_move_move_3((*this).subs, {
                <U as SerializeCorpus<V, ()>>::serialize_corpus(
                    t.p(),
                    <*const tuple_2<Domain0, Domain1> as Get_2<*const U, N, Domain0, Domain1>>::get((*this).domains),
                    get_v::<T, V, N>((*this).v),
                );
                t.live()
            });
        }
    }
}

impl SerializeWithDomainVariantClosureRecursionGroup {
    #[inline]
    pub unsafe fn call<const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        *const tuple_2<AggregateOfImplSubType, AggregateOfImplSubType>:
            Get_2<*const AggregateOfImplSubType, N, AggregateOfImplSubType, AggregateOfImplSubType>,
        AccessBase: GetAlt_17<
                tuple_2<ListVariant, ElementOfImplCorpusType>,
                tuple_2<ListVariant, ElementOfImplCorpusType>,
                UnionTupleListTupleVariantTupleListTuple0,
                N,
                tuple_2<ListVariant, ElementOfImplCorpusType>,
                *const ImplTuple,
            >,
    {
        {
            rt::temp!(t, IRObject);
            VectorIRObject::push_back_move_move_3((*this).subs, {
                AggregateOfImplSubType::serialize_corpus(
                    t.p(),
                    <*const tuple_2<AggregateOfImplSubType, AggregateOfImplSubType> as Get_2<
                        *const AggregateOfImplSubType,
                        N,
                        AggregateOfImplSubType,
                        AggregateOfImplSubType,
                    >>::get((*this).domains),
                    get_v::<VariantTupleListTupleVariantTupleListTuple, tuple_2<ListVariant, ElementOfImplCorpusType>, N>(
                        (*this).v,
                    ),
                );
                t.live()
            });
        }
    }
}

impl<Domain0: Copy, Domain1: Copy, T: Copy, U: Copy, V: Copy>
    SerializeWithDomainVariantClosure<Domain0, Domain1, variant_2<T, U, V>>
{
    #[inline]
    pub unsafe fn call<W: Copy, X: Copy, const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        IRObject: New<X>,
        *const tuple_2<Domain0, Domain1>: Get_2<*const W, N, Domain0, Domain1>,
        AccessBase: GetAlt_6<
                T,
                U,
                V,
                N,
                X,
                *const __impl<T, U, CopyAssignmentTriviallyAvailable<__traits_3<T, U>, __base_2<0, T, U, V>>>,
            >,
    {
        {
            rt::temp!(t, IRObject);
            VectorIRObject::push_back_move_move_3((*this).subs, {
                DomainBase::<W, X, X, vector<X, allocator<X>>, vector<X, allocator<X>>>::serialize_corpus(
                    t.p(),
                    <*const tuple_2<Domain0, Domain1> as Get_2<*const W, N, Domain0, Domain1>>::get((*this).domains)
                        as *const DomainBase<W, X, X, vector<X, allocator<X>>, vector<X, allocator<X>>>,
                    *get_v_2::<T, U, V, X, N>((*this).v),
                );
                t.live()
            });
        }
    }

    #[inline]
    pub unsafe fn call_3<W: Copy, const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        W: element_of_impl::SerializeCorpus,
        *const tuple_2<Domain0, Domain1>: Get_2<*const W, N, Domain0, Domain1>,
        AccessBase: GetAlt_6<
                T,
                U,
                V,
                N,
                ElementOfImplCorpusType,
                *const __impl<T, U, CopyAssignmentTriviallyAvailable<__traits_3<T, U>, __base_2<0, T, U, V>>>,
            >,
    {
        {
            rt::temp!(t, IRObject);
            VectorIRObject::push_back_move_move_3((*this).subs, {
                <W as element_of_impl::SerializeCorpus>::serialize_corpus(
                    t.p(),
                    <*const tuple_2<Domain0, Domain1> as Get_2<*const W, N, Domain0, Domain1>>::get((*this).domains),
                    *get_v_2::<T, U, V, ElementOfImplCorpusType, N>((*this).v),
                );
                t.live()
            });
        }
    }
}

impl<T: Copy>
    SerializeWithDomainVariantClosure_2<
        ElementOfImpl<vector<T, allocator<T>>>,
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<
                ArbitraryBytesClosure<T>,
                OneOfImplI8,
                T,
                VariantElementOfImplCorpusTypeI8,
                vector<T, allocator<T>>,
            >,
            ListI8VariantTupleAllocator,
        >,
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>,
            ListI8TupleAllocator,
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
        ElementOfImplCorpusType,
        ListI8VariantTupleAllocator,
        ListI8TupleAllocator,
        vector<T, allocator<T>>,
    >
{
    #[inline]
    pub unsafe fn call_usize_2(this: *const Self, i: integral_constant<usize>) {
        {
            rt::temp!(t, IRObject);
            VectorIRObject::push_back_move_move_3((*this).subs, {
                <ElementOfImpl<vector<T, allocator<T>>>>::serialize_corpus(
                    t.p(),
                    get_t_0_tuple::<
                        ElementOfImpl<vector<T, allocator<T>>>,
                        SequenceContainerOfImpl<
                            vector<T, allocator<T>>,
                            MapImpl<
                                ArbitraryBytesClosure<T>,
                                OneOfImplI8,
                                T,
                                VariantElementOfImplCorpusTypeI8,
                                vector<T, allocator<T>>,
                            >,
                            ListI8VariantTupleAllocator,
                        >,
                        SequenceContainerOfImpl<
                            vector<T, allocator<T>>,
                            MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>,
                            ListI8TupleAllocator,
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
                    *get_v::<
                        variant_3<
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                            __copy_assignment<
                                __traits<
                                    ElementOfImplCorpusType,
                                    ListI8VariantTupleAllocator,
                                    ListI8TupleAllocator,
                                    vector<T, allocator<T>>,
                                >,
                                __copy_constructor<
                                    __traits<
                                        ElementOfImplCorpusType,
                                        ListI8VariantTupleAllocator,
                                        ListI8TupleAllocator,
                                        vector<T, allocator<T>>,
                                    >,
                                    __base_3<
                                        1,
                                        ElementOfImplCorpusType,
                                        ListI8VariantTupleAllocator,
                                        ListI8TupleAllocator,
                                        vector<T, allocator<T>>,
                                        __union<
                                            0,
                                            ListI8VariantTupleAllocator,
                                            ListI8TupleAllocator,
                                            vector<T, allocator<T>>,
                                        >,
                                    >,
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
    pub unsafe fn call<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, const N: usize>(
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
        >: container_of_impl::SerializeCorpus<V, Y>,
        *const tuple_4<
            ElementOfImpl<vector<T, allocator<T>>>,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    OneOfImplI8,
                    T,
                    VariantElementOfImplCorpusTypeI8,
                    vector<T, allocator<T>>,
                >,
                ListI8VariantTupleAllocator,
            >,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>,
                ListI8TupleAllocator,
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
        >: Get_3<
                *const SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>,
                N,
                ElementOfImpl<vector<T, allocator<T>>>,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        OneOfImplI8,
                        T,
                        VariantElementOfImplCorpusTypeI8,
                        vector<T, allocator<T>>,
                    >,
                    ListI8VariantTupleAllocator,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>,
                    ListI8TupleAllocator,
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
        AccessBase: GetAlt_7<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
                __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                N,
                V,
                *const __impl_3<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                    __copy_assignment<
                        __traits<
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits<
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<T, allocator<T>>,
                            >,
                            __base_3<
                                1,
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<T, allocator<T>>,
                                __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                            >,
                        >,
                    >,
                >,
            >,
    {
        {
            rt::temp!(t, IRObject);
            VectorIRObject::push_back_move_move_3((*this).subs, {
                <ContainerOfImplBase<
                    SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>,
                    vector<T, allocator<T>>,
                    U,
                    V,
                    W,
                    X,
                > as container_of_impl::SerializeCorpus<V, Y>>::serialize_corpus(
                    t.p(),
                    <*const tuple_4<
                        ElementOfImpl<vector<T, allocator<T>>>,
                        SequenceContainerOfImpl<
                            vector<T, allocator<T>>,
                            MapImpl<
                                ArbitraryBytesClosure<T>,
                                OneOfImplI8,
                                T,
                                VariantElementOfImplCorpusTypeI8,
                                vector<T, allocator<T>>,
                            >,
                            ListI8VariantTupleAllocator,
                        >,
                        SequenceContainerOfImpl<
                            vector<T, allocator<T>>,
                            MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>,
                            ListI8TupleAllocator,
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
                    > as Get_3<
                        *const SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>,
                        N,
                        ElementOfImpl<vector<T, allocator<T>>>,
                        SequenceContainerOfImpl<
                            vector<T, allocator<T>>,
                            MapImpl<
                                ArbitraryBytesClosure<T>,
                                OneOfImplI8,
                                T,
                                VariantElementOfImplCorpusTypeI8,
                                vector<T, allocator<T>>,
                            >,
                            ListI8VariantTupleAllocator,
                        >,
                        SequenceContainerOfImpl<
                            vector<T, allocator<T>>,
                            MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>,
                            ListI8TupleAllocator,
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
                    >>::get((*this).domains)
                        as *const ContainerOfImplBase<
                            SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>,
                            vector<T, allocator<T>>,
                            U,
                            V,
                            W,
                            X,
                        >,
                    get_v::<
                        variant_3<
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                            __copy_assignment<
                                __traits<
                                    ElementOfImplCorpusType,
                                    ListI8VariantTupleAllocator,
                                    ListI8TupleAllocator,
                                    vector<T, allocator<T>>,
                                >,
                                __copy_constructor<
                                    __traits<
                                        ElementOfImplCorpusType,
                                        ListI8VariantTupleAllocator,
                                        ListI8TupleAllocator,
                                        vector<T, allocator<T>>,
                                    >,
                                    __base_3<
                                        1,
                                        ElementOfImplCorpusType,
                                        ListI8VariantTupleAllocator,
                                        ListI8TupleAllocator,
                                        vector<T, allocator<T>>,
                                        __union<
                                            0,
                                            ListI8VariantTupleAllocator,
                                            ListI8TupleAllocator,
                                            vector<T, allocator<T>>,
                                        >,
                                    >,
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

impl SerializeWithDomainVariantClosureU8 {
    #[inline]
    pub unsafe fn call_u8(this: *const Self, i: integral_constant<usize>) {
        {
            rt::temp!(t, IRObject);
            VectorIRObject::push_back_move_move_3((*this).subs, {
                ContainerOfImplBaseU8::serialize_corpus_u8(
                    t.p(),
                    get_t_3::<
                        ElementOfImpl<VectorWasmType>,
                        SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl,
                        SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl,
                        SequenceContainerOfImplU8,
                    >((*this).domains) as *const ContainerOfImplBaseU8,
                    get_v::<VariantI8U8, VectorWasmType, 3>((*this).v),
                );
                t.live()
            });
        }
    }
}

impl SerializeWithDomainVariantClosureExtMulPairwiseTreeClosure {
    #[inline]
    pub unsafe fn call_2<const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        *const TupleFuzzExtMulPairwiseTreeElementOfImpl: Get<
                *const ElementOfImpl<FuzzExtMulPairwiseTree>,
                N,
                ElementOfImpl<FuzzExtMulPairwiseTree>,
                ElementOfImpl<FuzzExtMulPairwiseTree>,
                MapImplU8,
            >,
        __variant: GetAlt_2<
                VariantElementOfImplCorpusTypeElementOfImplCorpusType,
                N,
                ElementOfImplCorpusType,
                *const VariantElementOfImplCorpusTypeElementOfImplCorpusType,
            >,
    {
        {
            rt::temp!(t, IRObject);
            VectorIRObject::push_back_move_move_3((*this).subs, {
                <ElementOfImpl<FuzzExtMulPairwiseTree>>::serialize_corpus(
                    t.p(),
                    <*const TupleFuzzExtMulPairwiseTreeElementOfImpl as Get<
                        *const ElementOfImpl<FuzzExtMulPairwiseTree>,
                        N,
                        ElementOfImpl<FuzzExtMulPairwiseTree>,
                        ElementOfImpl<FuzzExtMulPairwiseTree>,
                        MapImplU8,
                    >>::get((*this).domains),
                    *get_v::<VariantElementOfImplCorpusTypeElementOfImplCorpusType, ElementOfImplCorpusType, N>(
                        (*this).v,
                    ),
                );
                t.live()
            });
        }
    }
}

pub type SerializeWithDomainVariantClosureU16 = SerializeWithDomainVariantClosure_2<
    ElementOfImpl<VectorU16Allocator>,
    SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl,
    SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl,
    SequenceContainerOfImplU16,
>;

pub type SerializeWithDomainVariantClosureConstructorOfClosure =
    SerializeWithDomainVariantClosure<MapImplNumTypeVariant, MapImplNumType, VariantElementOfImplCorpusTypeTupleTuple>;

pub type SerializeWithDomainVariantClosureU32 = SerializeWithDomainVariantClosure<ElementOfImpl<u32>, InRangeImpl<u32>>;

pub type SerializeWithDomainVariantClosureExtMulPairwiseTreeClosure = SerializeWithDomainVariantClosure_3<
    ElementOfImpl<FuzzExtMulPairwiseTree>,
    ElementOfImpl<FuzzExtMulPairwiseTree>,
    MapImplU8,
    VariantElementOfImplCorpusTypeElementOfImplCorpusType,
>;

pub type SerializeWithDomainVariantClosureGenericKind =
    SerializeWithDomainVariantClosure<ElementOfImplGenericKind, InRangeImpl<u32>>;

pub type SerializeWithDomainVariantClosureI8 =
    SerializeWithDomainVariantClosure<InRangeImpl<i8>, ElementOfImpl<i8>, VariantElementOfImplCorpusTypeI8>;

pub type SerializeWithDomainVariantClosureFn =
    SerializeWithDomainVariantClosure_3<Domain<Value>, MapImplValueVector, MapImplStringMap>;

pub type SerializeWithDomainVariantClosureNumType = SerializeWithDomainVariantClosure<
    AggregateOfImplValueType,
    MapImplNullability,
    VariantElementOfImplCorpusTypeVariantTuple,
>;

pub type SerializeWithDomainVariantClosureValue = SerializeWithDomainVariantClosure_2<
    Domain<Value>,
    Domain<Value>,
    Domain<Value>,
    Domain<Value>,
    CopyableAny,
    CopyableAny,
    CopyableAny,
    CopyableAny,
    UnionCopyableAny0CopyableAny,
>;

pub type SerializeWithDomainVariantClosureFlag =
    SerializeWithDomainVariantClosure<BitFlagCombinationOfImpl, BitFlagCombinationOfImpl, VariantFlag>;

pub type SerializeWithDomainVariantClosureU8 = SerializeWithDomainVariantClosure_2<
    ElementOfImpl<VectorWasmType>,
    SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl,
    SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl,
    SequenceContainerOfImplU8,
    ElementOfImplCorpusType,
    ListI8VariantTupleAllocator,
    ListI8TupleAllocator,
    VectorWasmType,
>;

pub type SerializeWithDomainVariantClosureArrayType = SerializeWithDomainVariantClosure_3<
    AggregateOfImplValType,
    AggregateOfImplFieldTypeVectorSequenceContainerOfImpl,
    AggregateOfImplFieldTypeAggregateOfImpl,
    VariantTupleVariantTupleVariantTupleListTuple,
>;

pub type SerializeWithDomainVariantClosureI32 =
    SerializeWithDomainVariantClosure<ElementOfImpl<i32>, ArbitraryImpl<i32>, VariantI32>;

impl<const N: usize> Call_12<(), (), (), N, (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), false, 0>
    for SerializeWithDomainVariantClosureValue
where
    *const TupleValueDomainValue:
        Get_3<*const Domain<Value>, N, Domain<Value>, Domain<Value>, Domain<Value>, Domain<Value>>,
    AccessBase: GetAlt_7<
            CopyableAny,
            CopyableAny,
            CopyableAny,
            CopyableAny,
            UnionCopyableAny0CopyableAny,
            N,
            CopyableAny,
            *const ImplCopyableAnyCopyableAny,
        >,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        SerializeWithDomainVariantClosureValue::call_usize::<N>(this, i)
    }
}

impl<Domain0: Copy, Domain1: Copy, Domain2: Copy, T: Copy, U: Copy, V: Copy, W: Copy, const N: usize>
    Call_13<U, V, W, (), 0, (), (), (), N> for SerializeWithDomainVariantClosure_3<Domain0, Domain1, Domain2, T>
where
    U: SerializeCorpus<V, W>,
    *const tuple_3<Domain0, Domain1, Domain2>: Get<*const U, N, Domain0, Domain1, Domain2>,
    T: Index + ValuelessByException,
    __variant: GetAlt_2<T, N, V, *const T>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        SerializeWithDomainVariantClosure_3::<Domain0, Domain1, Domain2, T>::call::<U, V, W, N>(this, i)
    }
}

impl<const N: usize> Call_9<(), (), (), (), 0, (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), N>
    for SerializeWithDomainVariantClosureRecursionGroup
where
    *const tuple_2<AggregateOfImplSubType, AggregateOfImplSubType>:
        Get_2<*const AggregateOfImplSubType, N, AggregateOfImplSubType, AggregateOfImplSubType>,
    AccessBase: GetAlt_17<
            tuple_2<ListVariant, ElementOfImplCorpusType>,
            tuple_2<ListVariant, ElementOfImplCorpusType>,
            UnionTupleListTupleVariantTupleListTuple0,
            N,
            tuple_2<ListVariant, ElementOfImplCorpusType>,
            *const ImplTuple,
        >,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        SerializeWithDomainVariantClosureRecursionGroup::call::<N>(this, i)
    }
}

impl<Domain0: Copy, Domain1: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, const N: usize>
    Call_9<W, X, (), (), 0, (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), N>
    for SerializeWithDomainVariantClosure<Domain0, Domain1, variant_2<T, U, V>>
where
    IRObject: New<X>,
    *const tuple_2<Domain0, Domain1>: Get_2<*const W, N, Domain0, Domain1>,
    AccessBase: GetAlt_6<
            T,
            U,
            V,
            N,
            X,
            *const __impl<T, U, CopyAssignmentTriviallyAvailable<__traits_3<T, U>, __base_2<0, T, U, V>>>,
        >,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        SerializeWithDomainVariantClosure::<Domain0, Domain1, variant_2<T, U, V>>::call::<W, X, N>(this, i)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, const N: usize>
    Call_12<U, V, W, N, X, Y, (), (), (), (), (), (), (), (), (), (), (), (), (), (), false, 0>
    for SerializeWithDomainVariantClosure_2<
        ElementOfImpl<vector<T, allocator<T>>>,
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<
                ArbitraryBytesClosure<T>,
                OneOfImplI8,
                T,
                VariantElementOfImplCorpusTypeI8,
                vector<T, allocator<T>>,
            >,
            ListI8VariantTupleAllocator,
        >,
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>,
            ListI8TupleAllocator,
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
        ElementOfImplCorpusType,
        ListI8VariantTupleAllocator,
        ListI8TupleAllocator,
        vector<T, allocator<T>>,
    >
where
    ContainerOfImplBase<
        SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>,
        vector<T, allocator<T>>,
        U,
        V,
        W,
        X,
    >: container_of_impl::SerializeCorpus<V, Y>,
    *const tuple_4<
        ElementOfImpl<vector<T, allocator<T>>>,
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<
                ArbitraryBytesClosure<T>,
                OneOfImplI8,
                T,
                VariantElementOfImplCorpusTypeI8,
                vector<T, allocator<T>>,
            >,
            ListI8VariantTupleAllocator,
        >,
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>,
            ListI8TupleAllocator,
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
    >: Get_3<
            *const SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>,
            N,
            ElementOfImpl<vector<T, allocator<T>>>,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    OneOfImplI8,
                    T,
                    VariantElementOfImplCorpusTypeI8,
                    vector<T, allocator<T>>,
                >,
                ListI8VariantTupleAllocator,
            >,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>,
                ListI8TupleAllocator,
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
    AccessBase: GetAlt_7<
            ElementOfImplCorpusType,
            ListI8VariantTupleAllocator,
            ListI8TupleAllocator,
            vector<T, allocator<T>>,
            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
            N,
            V,
            *const __impl_3<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
                __copy_assignment<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits<
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                        >,
                        __base_3<
                            1,
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                        >,
                    >,
                >,
            >,
        >,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        <SerializeWithDomainVariantClosure_2<
            ElementOfImpl<vector<T, allocator<T>>>,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    OneOfImplI8,
                    T,
                    VariantElementOfImplCorpusTypeI8,
                    vector<T, allocator<T>>,
                >,
                ListI8VariantTupleAllocator,
            >,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>,
                ListI8TupleAllocator,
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
            ElementOfImplCorpusType,
            ListI8VariantTupleAllocator,
            ListI8TupleAllocator,
            vector<T, allocator<T>>,
        >>::call::<U, V, W, X, Y, N>(this, i)
    }
}

pub unsafe fn parse_with_domain_variant<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Domain0: Copy,
    Domain1: Copy,
    Domain2: Copy,
    Domain3: Copy,
>(
    ret: *mut optional_2<
        variant_3<
            T,
            U,
            V,
            W,
            __copy_assignment<
                __traits<T, U, V, W>,
                __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
            >,
        >,
        __optional_move_base<
            variant_3<
                T,
                U,
                V,
                W,
                __copy_assignment<
                    __traits<T, U, V, W>,
                    __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
                >,
            >,
            __optional_destruct_base<
                variant_3<
                    T,
                    U,
                    V,
                    W,
                    __copy_assignment<
                        __traits<T, U, V, W>,
                        __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
                    >,
                >,
            >,
        >,
    >,
    domains: *const tuple_4<Domain0, Domain1, Domain2, Domain3>,
    obj: *const IRObject,
) where
    SwitchClosure<
        4,
        ParseWithDomainVariantClosure_2<
            Domain0,
            Domain1,
            Domain2,
            Domain3,
            variant_3<
                T,
                U,
                V,
                W,
                __copy_assignment<
                    __traits<T, U, V, W>,
                    __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
                >,
            >,
        >,
    >: aggregate_of_impl::Call_3<
            *const Option<
                unsafe fn(
                    *mut optional_2<
                        variant_3<
                            T,
                            U,
                            V,
                            W,
                            __copy_assignment<
                                __traits<T, U, V, W>,
                                __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
                            >,
                        >,
                        __optional_move_base<
                            variant_3<
                                T,
                                U,
                                V,
                                W,
                                __copy_assignment<
                                    __traits<T, U, V, W>,
                                    __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
                                >,
                            >,
                            __optional_destruct_base<
                                variant_3<
                                    T,
                                    U,
                                    V,
                                    W,
                                    __copy_assignment<
                                        __traits<T, U, V, W>,
                                        __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
                                    >,
                                >,
                            >,
                        >,
                    >,
                    *mut ParseWithDomainVariantClosure_2<
                        Domain0,
                        Domain1,
                        Domain2,
                        Domain3,
                        variant_3<
                            T,
                            U,
                            V,
                            W,
                            __copy_assignment<
                                __traits<T, U, V, W>,
                                __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
                            >,
                        >,
                    >,
                ),
            >,
        >,
{
    let mut subs = IRObject::subs(obj);
    if !optional::<Span<IRObject>>::to_bool_2(&raw const subs)
        || (*optional::<Span<IRObject>>::arrow_mut(&raw mut subs)).size() != 2
    {
        *ret = optional_2::<
            variant_3<
                T,
                U,
                V,
                W,
                __copy_assignment<
                    __traits<T, U, V, W>,
                    __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
                >,
            >,
            __optional_move_base<
                variant_3<
                    T,
                    U,
                    V,
                    W,
                    __copy_assignment<
                        __traits<T, U, V, W>,
                        __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
                    >,
                >,
                __optional_destruct_base<
                    variant_3<
                        T,
                        U,
                        V,
                        W,
                        __copy_assignment<
                            __traits<T, U, V, W>,
                            __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
                        >,
                    >,
                >,
            >,
        >::from_nullopt_t(NULLOPT);
        return;
    }
    let mut alternative =
        IRObject::get_scalar::<usize, 1>((*optional::<Span<IRObject>>::deref_mut_2(&raw mut subs)).index(0));
    if !alternative.to_bool() || *optional::<usize>::deref_mut(&raw mut alternative) >= 4 {
        *ret = optional_2::<
            variant_3<
                T,
                U,
                V,
                W,
                __copy_assignment<
                    __traits<T, U, V, W>,
                    __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
                >,
            >,
            __optional_move_base<
                variant_3<
                    T,
                    U,
                    V,
                    W,
                    __copy_assignment<
                        __traits<T, U, V, W>,
                        __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
                    >,
                >,
                __optional_destruct_base<
                    variant_3<
                        T,
                        U,
                        V,
                        W,
                        __copy_assignment<
                            __traits<T, U, V, W>,
                            __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
                        >,
                    >,
                >,
            >,
        >::from_nullopt_t(NULLOPT);
        return;
    }
    switch_2::<
        optional_2<
            variant_3<
                T,
                U,
                V,
                W,
                __copy_assignment<
                    __traits<T, U, V, W>,
                    __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
                >,
            >,
            __optional_move_base<
                variant_3<
                    T,
                    U,
                    V,
                    W,
                    __copy_assignment<
                        __traits<T, U, V, W>,
                        __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
                    >,
                >,
                __optional_destruct_base<
                    variant_3<
                        T,
                        U,
                        V,
                        W,
                        __copy_assignment<
                            __traits<T, U, V, W>,
                            __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
                        >,
                    >,
                >,
            >,
        >,
        ParseWithDomainVariantClosure_2<
            Domain0,
            Domain1,
            Domain2,
            Domain3,
            variant_3<
                T,
                U,
                V,
                W,
                __copy_assignment<
                    __traits<T, U, V, W>,
                    __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
                >,
            >,
        >,
        4,
    >(
        ret,
        *optional::<usize>::deref_mut(&raw mut alternative),
        ParseWithDomainVariantClosure_2::<
            Domain0,
            Domain1,
            Domain2,
            Domain3,
            variant_3<
                T,
                U,
                V,
                W,
                __copy_assignment<
                    __traits<T, U, V, W>,
                    __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
                >,
            >,
        > {
            domains,
            subs: &raw mut subs,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn parse_with_domain_variant_variant<ReturnT: Copy, Domain0: Copy, Domain1: Copy, Domain2: Copy>(
    ret: *mut optional_2<ReturnT, __optional_move_base<ReturnT, __optional_destruct_base<ReturnT>>>,
    domains: *const tuple_3<Domain0, Domain1, Domain2>,
    obj: *const IRObject,
) where
    SwitchClosure<3, ParseWithDomainVariantClosureVariant<Domain0, Domain1, Domain2, ReturnT>>:
        aggregate_of_impl::Call_2<
                *const Option<
                    unsafe fn(
                        *mut optional_2<ReturnT, __optional_move_base<ReturnT, __optional_destruct_base<ReturnT>>>,
                        *mut ParseWithDomainVariantClosureVariant<Domain0, Domain1, Domain2, ReturnT>,
                    ),
                >,
            >,
{
    let mut subs = IRObject::subs(obj);
    if !optional::<Span<IRObject>>::to_bool_2(&raw const subs)
        || (*optional::<Span<IRObject>>::arrow_mut(&raw mut subs)).size() != 2
    {
        *ret = optional_2::<ReturnT, __optional_move_base<ReturnT, __optional_destruct_base<ReturnT>>>::from_nullopt_t(
            NULLOPT,
        );
        return;
    }
    let mut alternative =
        IRObject::get_scalar::<usize, 1>((*optional::<Span<IRObject>>::deref_mut_2(&raw mut subs)).index(0));
    if !alternative.to_bool() || *optional::<usize>::deref_mut(&raw mut alternative) >= 3 {
        *ret = optional_2::<ReturnT, __optional_move_base<ReturnT, __optional_destruct_base<ReturnT>>>::from_nullopt_t(
            NULLOPT,
        );
        return;
    }
    switch_2::<
        optional_2<ReturnT, __optional_move_base<ReturnT, __optional_destruct_base<ReturnT>>>,
        ParseWithDomainVariantClosureVariant<Domain0, Domain1, Domain2, ReturnT>,
        3,
    >(
        ret,
        *optional::<usize>::deref_mut(&raw mut alternative),
        ParseWithDomainVariantClosureVariant::<Domain0, Domain1, Domain2, ReturnT> {
            domains,
            subs: &raw mut subs,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn parse_with_domain_variant_tuple<Domain0: Copy, Domain1: Copy, T: Copy, ReturnT: Copy>(
    domains: *const tuple_2<Domain0, Domain1>,
    obj: *const IRObject,
) -> T
where
    T: modules_fuzztest::New<nullopt_t, false, (), (), (), false>,
    SwitchClosure<2, ParseWithDomainVariantClosure<Domain0, Domain1, ReturnT>>: aggregate_of_impl::Call<
            *const Option<unsafe fn(*mut ParseWithDomainVariantClosure<Domain0, Domain1, ReturnT>) -> T>,
            (),
            (),
        >,
{
    let mut subs = IRObject::subs(obj);
    if !optional::<Span<IRObject>>::to_bool_2(&raw const subs)
        || (*optional::<Span<IRObject>>::arrow_mut(&raw mut subs)).size() != 2
    {
        return <T as modules_fuzztest::New<nullopt_t, false, (), (), (), false>>::new(NULLOPT);
    }
    let mut alternative =
        IRObject::get_scalar::<usize, 1>((*optional::<Span<IRObject>>::deref_mut_2(&raw mut subs)).index(0));
    if !alternative.to_bool() || *optional::<usize>::deref_mut(&raw mut alternative) >= 2 {
        return <T as modules_fuzztest::New<nullopt_t, false, (), (), (), false>>::new(NULLOPT);
    }
    switch_3::<ParseWithDomainVariantClosure<Domain0, Domain1, ReturnT>, T, 2>(
        *optional::<usize>::deref_mut(&raw mut alternative),
        ParseWithDomainVariantClosure::<Domain0, Domain1, ReturnT> {
            domains,
            subs: &raw mut subs,
            _of: std::marker::PhantomData,
        },
    )
}

pub unsafe fn parse_with_domain_variant_recursion_group(
    ret: *mut optional_2<VariantTupleListTupleVariantTupleListTuple, OptionalMoveBaseList>,
    domains: *const tuple_2<AggregateOfImplSubType, AggregateOfImplSubType>,
    obj: *const IRObject,
) {
    let mut subs = IRObject::subs(obj);
    if !optional::<Span<IRObject>>::to_bool_2(&raw const subs)
        || (*optional::<Span<IRObject>>::arrow_mut(&raw mut subs)).size() != 2
    {
        *ret = optional_2::<VariantTupleListTupleVariantTupleListTuple, OptionalMoveBaseList>::from_nullopt_t(NULLOPT);
        return;
    }
    let mut alternative =
        IRObject::get_scalar::<usize, 1>((*optional::<Span<IRObject>>::deref_mut_2(&raw mut subs)).index(0));
    if !alternative.to_bool() || *optional::<usize>::deref_mut(&raw mut alternative) >= 2 {
        *ret = optional_2::<VariantTupleListTupleVariantTupleListTuple, OptionalMoveBaseList>::from_nullopt_t(NULLOPT);
        return;
    }
    switch_2::<
        optional_2<VariantTupleListTupleVariantTupleListTuple, OptionalMoveBaseList>,
        ParseWithDomainVariantClosureRecursionGroup,
        2,
    >(
        ret,
        *optional::<usize>::deref_mut(&raw mut alternative),
        ParseWithDomainVariantClosureRecursionGroup { domains, subs: &raw mut subs },
    );
}

pub unsafe fn parse_with_domain_variant_element_of_impl_corpus_type(
    domains: *const TupleFuzzExtMulPairwiseTreeElementOfImpl,
    obj: *const IRObject,
) -> optional_2<
    VariantElementOfImplCorpusTypeElementOfImplCorpusType,
    OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
> {
    let mut subs = IRObject::subs(obj);
    if !optional::<Span<IRObject>>::to_bool_2(&raw const subs)
        || (*optional::<Span<IRObject>>::arrow_mut(&raw mut subs)).size() != 2
    {
        return optional_2::<
            VariantElementOfImplCorpusTypeElementOfImplCorpusType,
            OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
        >::from_nullopt_t(NULLOPT);
    }
    let mut alternative =
        IRObject::get_scalar::<usize, 1>((*optional::<Span<IRObject>>::deref_mut_2(&raw mut subs)).index(0));
    if !alternative.to_bool() || *optional::<usize>::deref_mut(&raw mut alternative) >= 3 {
        return optional_2::<
            VariantElementOfImplCorpusTypeElementOfImplCorpusType,
            OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
        >::from_nullopt_t(NULLOPT);
    }
    switch_3::<
        ParseWithDomainVariantClosureElementOfImplCorpusTypeVariant,
        optional_2<
            VariantElementOfImplCorpusTypeElementOfImplCorpusType,
            OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
        >,
        3,
    >(
        *optional::<usize>::deref_mut(&raw mut alternative),
        ParseWithDomainVariantClosureElementOfImplCorpusTypeVariant {
            domains,
            subs: &raw mut subs,
            _of: std::marker::PhantomData,
        },
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainVariantClosureRecursionGroup {
    pub domains: *const tuple_2<AggregateOfImplSubType, AggregateOfImplSubType>,
    pub subs: *mut optional<Span<IRObject>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainVariantClosure_2<
    Domain0,
    Domain1,
    Domain2,
    Domain3,
    ReturnT = variant_3<
        CopyableAny,
        CopyableAny,
        CopyableAny,
        CopyableAny,
        __copy_assignment<
            __traits<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
            __copy_constructor<
                __traits<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                __base_3<1, CopyableAny, CopyableAny, CopyableAny, CopyableAny, UnionCopyableAny0CopyableAny>,
            >,
        >,
    >,
> {
    pub domains: *const tuple_4<Domain0, Domain1, Domain2, Domain3>,
    pub subs: *mut optional<Span<IRObject>>,
    pub _of: std::marker::PhantomData<ReturnT>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainVariantClosure<
    Domain0,
    Domain1,
    ReturnT = variant_2<ElementOfImplCorpusType, u32, UnionTriviallyAvailable<0, ElementOfImplCorpusType, u32, 1, 2>>,
> {
    pub domains: *const tuple_2<Domain0, Domain1>,
    pub subs: *mut optional<Span<IRObject>>,
    pub _of: std::marker::PhantomData<ReturnT>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainVariantClosureVariant<
    Domain0,
    Domain1,
    Domain2,
    ReturnT = variant<
        CopyableAny,
        tuple<list<CopyableAny, allocator<CopyableAny>>>,
        tuple<
            list<
                tuple_2<basic_string<i8, CharTraitsI8, BasicStringShortI8>, CopyableAny>,
                allocator<tuple_2<basic_string<i8, CharTraitsI8, BasicStringShortI8>, CopyableAny>>,
            >,
        >,
        __copy_assignment<
            __traits_2<
                CopyableAny,
                tuple<list<CopyableAny, allocator<CopyableAny>>>,
                tuple<
                    list<
                        tuple_2<basic_string<i8, CharTraitsI8, BasicStringShortI8>, CopyableAny>,
                        allocator<tuple_2<basic_string<i8, CharTraitsI8, BasicStringShortI8>, CopyableAny>>,
                    >,
                >,
            >,
            __copy_constructor<
                __traits_2<
                    CopyableAny,
                    tuple<list<CopyableAny, allocator<CopyableAny>>>,
                    tuple<
                        list<
                            tuple_2<basic_string<i8, CharTraitsI8, BasicStringShortI8>, CopyableAny>,
                            allocator<tuple_2<basic_string<i8, CharTraitsI8, BasicStringShortI8>, CopyableAny>>,
                        >,
                    >,
                >,
                __base<
                    1,
                    CopyableAny,
                    tuple<list<CopyableAny, allocator<CopyableAny>>>,
                    tuple<
                        list<
                            tuple_2<basic_string<i8, CharTraitsI8, BasicStringShortI8>, CopyableAny>,
                            allocator<tuple_2<basic_string<i8, CharTraitsI8, BasicStringShortI8>, CopyableAny>>,
                        >,
                    >,
                    UnionAvailable<
                        0,
                        CopyableAny,
                        tuple<list<CopyableAny, allocator<CopyableAny>>>,
                        tuple<
                            list<
                                tuple_2<basic_string<i8, CharTraitsI8, BasicStringShortI8>, CopyableAny>,
                                allocator<tuple_2<basic_string<i8, CharTraitsI8, BasicStringShortI8>, CopyableAny>>,
                            >,
                        >,
                        1,
                        2,
                        3,
                    >,
                >,
            >,
        >,
    >,
> {
    pub domains: *const tuple_3<Domain0, Domain1, Domain2>,
    pub subs: *mut optional<Span<IRObject>>,
    pub _of: std::marker::PhantomData<ReturnT>,
}

impl ParseWithDomainVariantClosureValue {
    #[inline]
    pub unsafe fn call_value(
        ret: *mut optional_2<VariantCopyableAny, OptionalMoveBaseCopyableAnyVariantCopyableAny>,
        this: *const Self,
        i: integral_constant<usize>,
    ) {
        let mut inner_corpus = rt::room!(optional_2<CopyableAny, OptionalMoveBaseCopyableAny>);
        Domain::<Value>::parse_corpus(
            &raw mut inner_corpus,
            get_t_0_tuple::<Domain<Value>, Domain<Value>, Domain<Value>, Domain<Value>>((*this).domains),
            (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::to_bool(&raw const inner_corpus) {
            *ret = optional_2::<VariantCopyableAny, OptionalMoveBaseCopyableAnyVariantCopyableAny>::from_nullopt_t(
                NULLOPT,
            );
            return;
        }
        optional_2::<VariantCopyableAny, OptionalMoveBaseCopyableAnyVariantCopyableAny>::construct_from_v(
            ret,
            &mut rt::scoped(VariantCopyableAny::new_in_place_index_t::<*mut CopyableAny>(
                IN_PLACE_INDEX_0,
                optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::deref_mut_6(&raw mut inner_corpus),
            ))
            .0,
        );
    }

    #[inline]
    pub unsafe fn call_value_2(
        ret: *mut optional_2<VariantCopyableAny, OptionalMoveBaseCopyableAnyVariantCopyableAny>,
        this: *const Self,
        i: integral_constant<usize>,
    ) {
        let mut inner_corpus = rt::room!(optional_2<CopyableAny, OptionalMoveBaseCopyableAny>);
        Domain::<Value>::parse_corpus(
            &raw mut inner_corpus,
            get_t_1_tuple::<Domain<Value>, Domain<Value>, Domain<Value>, Domain<Value>>((*this).domains),
            (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::to_bool(&raw const inner_corpus) {
            *ret = optional_2::<VariantCopyableAny, OptionalMoveBaseCopyableAnyVariantCopyableAny>::from_nullopt_t(
                NULLOPT,
            );
            return;
        }
        optional_2::<VariantCopyableAny, OptionalMoveBaseCopyableAnyVariantCopyableAny>::construct_from_v(
            ret,
            &mut rt::scoped(VariantCopyableAny::new_in_place_index_t_1(
                IN_PLACE_INDEX_1,
                optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::deref_mut_6(&raw mut inner_corpus),
            ))
            .0,
        );
    }

    #[inline]
    pub unsafe fn call_value_3(
        ret: *mut optional_2<VariantCopyableAny, OptionalMoveBaseCopyableAnyVariantCopyableAny>,
        this: *const Self,
        i: integral_constant<usize>,
    ) {
        let mut inner_corpus = rt::room!(optional_2<CopyableAny, OptionalMoveBaseCopyableAny>);
        Domain::<Value>::parse_corpus(
            &raw mut inner_corpus,
            get_t_2_tuple::<Domain<Value>, Domain<Value>, Domain<Value>, Domain<Value>>((*this).domains),
            (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::to_bool(&raw const inner_corpus) {
            *ret = optional_2::<VariantCopyableAny, OptionalMoveBaseCopyableAnyVariantCopyableAny>::from_nullopt_t(
                NULLOPT,
            );
            return;
        }
        optional_2::<VariantCopyableAny, OptionalMoveBaseCopyableAnyVariantCopyableAny>::construct_from_v(
            ret,
            &mut rt::scoped(VariantCopyableAny::new_in_place_index_t_2(
                IN_PLACE_INDEX_2,
                optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::deref_mut_6(&raw mut inner_corpus),
            ))
            .0,
        );
    }

    #[inline]
    pub unsafe fn call_value_4(
        ret: *mut optional_2<VariantCopyableAny, OptionalMoveBaseCopyableAnyVariantCopyableAny>,
        this: *const Self,
        i: integral_constant<usize>,
    ) {
        let mut inner_corpus = rt::room!(optional_2<CopyableAny, OptionalMoveBaseCopyableAny>);
        Domain::<Value>::parse_corpus(
            &raw mut inner_corpus,
            get_t_3::<Domain<Value>, Domain<Value>, Domain<Value>, Domain<Value>>((*this).domains),
            (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::to_bool(&raw const inner_corpus) {
            *ret = optional_2::<VariantCopyableAny, OptionalMoveBaseCopyableAnyVariantCopyableAny>::from_nullopt_t(
                NULLOPT,
            );
            return;
        }
        optional_2::<VariantCopyableAny, OptionalMoveBaseCopyableAnyVariantCopyableAny>::construct_from_v(
            ret,
            &mut rt::scoped(VariantCopyableAny::new_in_place_index_t_3(
                IN_PLACE_INDEX_3,
                optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::deref_mut_6(&raw mut inner_corpus),
            ))
            .0,
        );
    }
}

impl ParseWithDomainVariantClosureCopyableAny {
    #[inline]
    pub unsafe fn call_value(
        ret: *mut optional_2<VariantCopyableAnyListTuple, OptionalMoveBaseCopyableAnyVariantCopyableAnyListTuple>,
        this: *const Self,
        i: integral_constant<usize>,
    ) {
        let mut inner_corpus = rt::room!(optional_2<CopyableAny, OptionalMoveBaseCopyableAny>);
        Domain::<Value>::parse_corpus(
            &raw mut inner_corpus,
            get_t_0_2::<Domain<Value>, MapImplValueVector, MapImplStringMap>((*this).domains),
            (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::to_bool(&raw const inner_corpus) {
            *ret = optional_2::<VariantCopyableAnyListTuple, OptionalMoveBaseCopyableAnyVariantCopyableAnyListTuple>::from_nullopt_t(NULLOPT);
            return;
        }
        optional_2::<VariantCopyableAnyListTuple, OptionalMoveBaseCopyableAnyVariantCopyableAnyListTuple>::construct_from_v(ret, &mut rt::scoped(VariantCopyableAnyListTuple::with_in_place_index_t::<*mut CopyableAny>(IN_PLACE_INDEX_0, optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::deref_mut_6(&raw mut inner_corpus))).0);
    }

    #[inline]
    pub unsafe fn call_value_2(
        ret: *mut optional_2<VariantCopyableAnyListTuple, OptionalMoveBaseCopyableAnyVariantCopyableAnyListTuple>,
        this: *const Self,
        i: integral_constant<usize>,
    ) {
        let mut inner_corpus = rt::room!(OptionalStringTupleListTuple);
        MapImplStringMap::parse_corpus_ir_object(
            &raw mut inner_corpus,
            get_t_2_2::<Domain<Value>, MapImplValueVector, MapImplStringMap>((*this).domains),
            (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !OptionalStringTupleListTuple::to_bool(&raw const inner_corpus) {
            *ret = optional_2::<VariantCopyableAnyListTuple, OptionalMoveBaseCopyableAnyVariantCopyableAnyListTuple>::from_nullopt_t(NULLOPT);
            return;
        }
        {
            rt::temp!(t, VariantCopyableAnyListTuple);
            VariantCopyableAnyListTuple::construct_in_place_index_t_2(
                t.p(),
                IN_PLACE_INDEX_2,
                OptionalStringTupleListTuple::deref_mut_6(&raw mut inner_corpus),
            );
            optional_2::<VariantCopyableAnyListTuple, OptionalMoveBaseCopyableAnyVariantCopyableAnyListTuple>::construct_from_v(ret, t.live());
        }
    }
}

impl<Domain0: Copy, Domain1: Copy, Domain2: Copy, ReturnT: Copy>
    ParseWithDomainVariantClosureVariant<Domain0, Domain1, Domain2, ReturnT>
{
    #[inline]
    pub unsafe fn call<T: Copy>(
        ret: *mut optional_2<ReturnT, __optional_move_base<ReturnT, __optional_destruct_base<ReturnT>>>,
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        optional_2<
            tuple<list<T, allocator<T>>>,
            __optional_move_base<tuple<list<T, allocator<T>>>, __optional_destruct_base<tuple<list<T, allocator<T>>>>>,
        >: rt::Destroy,
        ReturnT: rt::Destroy
            + Construct_3<1, tuple<list<T, allocator<T>>>>
            + ConstructCopy<*mut ReturnT, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        Domain1: ParseCorpus<
                tuple<list<T, allocator<T>>>,
                __optional_move_base<
                    tuple<list<T, allocator<T>>>,
                    __optional_destruct_base<tuple<list<T, allocator<T>>>>,
                >,
                (),
                (),
            >,
    {
        let mut inner_corpus = rt::room::<
            optional_2<
                tuple<list<T, allocator<T>>>,
                __optional_move_base<
                    tuple<list<T, allocator<T>>>,
                    __optional_destruct_base<tuple<list<T, allocator<T>>>>,
                >,
            >,
        >();
        <Domain1 as ParseCorpus<
            tuple<list<T, allocator<T>>>,
            __optional_move_base<tuple<list<T, allocator<T>>>, __optional_destruct_base<tuple<list<T, allocator<T>>>>>,
            (),
            (),
        >>::parse_corpus(
            &raw mut inner_corpus,
            get_t_1::<Domain0, Domain1, Domain2>((*this).domains),
            (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !optional_2::<
            tuple<list<T, allocator<T>>>,
            __optional_move_base<tuple<list<T, allocator<T>>>, __optional_destruct_base<tuple<list<T, allocator<T>>>>>,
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
            <ReturnT as Construct_3<1, tuple<list<T, allocator<T>>>>>::construct(
                t.p(),
                IN_PLACE_INDEX_1,
                optional_2::<
                    tuple<list<T, allocator<T>>>,
                    __optional_move_base<
                        tuple<list<T, allocator<T>>>,
                        __optional_destruct_base<tuple<list<T, allocator<T>>>>,
                    >,
                >::deref_mut_6(&raw mut inner_corpus),
            );
            optional_2::<ReturnT, __optional_move_base<ReturnT, __optional_destruct_base<ReturnT>>>::construct_from_v(
                ret,
                t.live(),
            );
        }
    }
}

impl ParseWithDomainVariantClosureElementOfImplCorpusTypeTupleVariantTupleListTupleVariant {
    #[inline]
    pub unsafe fn call_function_type(
        ret: *mut optional_2<
            VariantTupleVariantTupleVariantTupleListTuple,
            OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleListTupleVariant,
        >,
        this: *const Self,
        i: integral_constant<usize>,
    ) {
        let mut inner_corpus = rt::room!(OptionalElementOfImplCorpusTypeTupleVariantTupleListTuple);
        AggregateOfImplValType::parse_corpus::<VectorValTypeAllocator, MapImplNumTypeVariant>(
            &raw mut inner_corpus,
            get_t_0_2::<
                AggregateOfImplValType,
                AggregateOfImplFieldTypeVectorSequenceContainerOfImpl,
                AggregateOfImplFieldTypeAggregateOfImpl,
            >((*this).domains),
            (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !OptionalElementOfImplCorpusTypeTupleVariantTupleListTuple::to_bool(&raw const inner_corpus) {
            *ret = optional_2::<
                VariantTupleVariantTupleVariantTupleListTuple,
                OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleListTupleVariant,
            >::from_nullopt_t(NULLOPT);
            return;
        }
        {
            rt::temp!(t, VariantTupleVariantTupleVariantTupleListTuple);
            VariantTupleVariantTupleVariantTupleListTuple::construct_0(
                t.p(),
                IN_PLACE_INDEX_0,
                OptionalElementOfImplCorpusTypeTupleVariantTupleListTuple::deref_mut_6(&raw mut inner_corpus),
            );
            optional_2::<
                VariantTupleVariantTupleVariantTupleListTuple,
                OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleListTupleVariant,
            >::construct_from_v(ret, t.live());
        }
    }

    #[inline]
    pub unsafe fn call_function_type_2(
        ret: *mut optional_2<
            VariantTupleVariantTupleVariantTupleListTuple,
            OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleListTupleVariant,
        >,
        this: *const Self,
        i: integral_constant<usize>,
    ) {
        let mut inner_corpus = AggregateOfImplFieldTypeAggregateOfImpl::parse_corpus_ir_object::<
            OptionalElementOfImplCorpusTypeTupleVariantTupleVariantTuple,
        >(
            get_t_2_2::<
                AggregateOfImplValType,
                AggregateOfImplFieldTypeVectorSequenceContainerOfImpl,
                AggregateOfImplFieldTypeAggregateOfImpl,
            >((*this).domains),
            (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(1),
        );
        if !optional_2::<
            TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
            OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariantTupleTuple,
        >::to_bool_5(&raw const inner_corpus)
        {
            *ret = optional_2::<
                VariantTupleVariantTupleVariantTupleListTuple,
                OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleListTupleVariant,
            >::from_nullopt_t(NULLOPT);
            return;
        }
        optional_2::<
            VariantTupleVariantTupleVariantTupleListTuple,
            OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleListTupleVariant,
        >::construct_from_v(
            ret,
            &mut rt::scoped(VariantTupleVariantTupleVariantTupleListTuple::new(
                IN_PLACE_INDEX_2,
                optional_2::<
                    TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
                    OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariantTupleTuple,
                >::deref_mut_10(&raw mut inner_corpus),
            ))
            .0,
        );
    }
}

impl ParseWithDomainVariantClosureNumType {
    #[inline]
    pub unsafe fn call_num_type(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> optional_2<VariantElementOfImplCorpusTypeVariantTuple, OptionalMoveBaseElementOfImplCorpusTypeTupleVariant>
    {
        let mut inner_corpus = AggregateOfImplValueType::parse_corpus_ir_object::<optional<usize>>(
            get_t_0_tuple_2::<AggregateOfImplValueType, MapImplNullability>((*this).domains),
            (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(1),
        );
        if !inner_corpus.to_bool_3() {
            return optional_2::<
                VariantElementOfImplCorpusTypeVariantTuple,
                OptionalMoveBaseElementOfImplCorpusTypeTupleVariant,
            >::from_nullopt_t(NULLOPT);
        }
        optional_2::from_v_3(&mut VariantElementOfImplCorpusTypeVariantTuple::new_0(
            IN_PLACE_INDEX_0,
            *OptionalElementOfImplCorpusTypeTuple::deref_mut_7(&raw mut inner_corpus),
        ))
    }

    #[inline]
    pub unsafe fn call_num_type_2(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> optional_2<VariantElementOfImplCorpusTypeVariantTuple, OptionalMoveBaseElementOfImplCorpusTypeTupleVariant>
    {
        let mut inner_corpus = MapImplNullability::parse_corpus(
            get_t_1_tuple_2::<AggregateOfImplValueType, MapImplNullability>((*this).domains),
            (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(1),
        );
        if !optional_2::<
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant,
            OptionalMoveBaseElementOfImplCorpusTypeVariantTuple,
        >::to_bool_4(&raw const inner_corpus)
        {
            return optional_2::<
                VariantElementOfImplCorpusTypeVariantTuple,
                OptionalMoveBaseElementOfImplCorpusTypeTupleVariant,
            >::from_nullopt_t(NULLOPT);
        }
        optional_2::from_v_3(&mut VariantElementOfImplCorpusTypeVariantTuple::new_1(
            IN_PLACE_INDEX_1,
            optional_2::<
                TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant,
                OptionalMoveBaseElementOfImplCorpusTypeVariantTuple,
            >::deref_mut_9(&raw mut inner_corpus),
        ))
    }
}

impl ParseWithDomainVariantClosureRecursionGroup {
    #[inline]
    pub unsafe fn call(
        ret: *mut optional_2<VariantTupleListTupleVariantTupleListTuple, OptionalMoveBaseList>,
        this: *const Self,
        i: integral_constant<usize>,
    ) {
        let mut inner_corpus = rt::room!(OptionalTupleListTupleVariantTupleListTuple);
        AggregateOfImplSubType::parse_corpus::<(), ()>(
            &raw mut inner_corpus,
            get_t_0_tuple_2::<AggregateOfImplSubType, AggregateOfImplSubType>((*this).domains),
            (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !OptionalTupleListTupleVariantTupleListTuple::to_bool(&raw const inner_corpus) {
            *ret =
                optional_2::<VariantTupleListTupleVariantTupleListTuple, OptionalMoveBaseList>::from_nullopt_t(NULLOPT);
            return;
        }
        {
            rt::temp!(t, VariantTupleListTupleVariantTupleListTuple);
            VariantTupleListTupleVariantTupleListTuple::construct_in_place_index_t_0(
                t.p(),
                IN_PLACE_INDEX_0,
                OptionalTupleListTupleVariantTupleListTuple::deref_mut_6(&raw mut inner_corpus),
            );
            optional_2::<VariantTupleListTupleVariantTupleListTuple, OptionalMoveBaseList>::construct_from_v_list(
                ret,
                t.live(),
            );
        }
    }

    #[inline]
    pub unsafe fn call_2(
        ret: *mut optional_2<VariantTupleListTupleVariantTupleListTuple, OptionalMoveBaseList>,
        this: *const Self,
        i: integral_constant<usize>,
    ) {
        let mut inner_corpus = rt::room!(OptionalTupleListTupleVariantTupleListTuple);
        AggregateOfImplSubType::parse_corpus::<(), ()>(
            &raw mut inner_corpus,
            get_t_1_tuple_2::<AggregateOfImplSubType, AggregateOfImplSubType>((*this).domains),
            (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !OptionalTupleListTupleVariantTupleListTuple::to_bool(&raw const inner_corpus) {
            *ret =
                optional_2::<VariantTupleListTupleVariantTupleListTuple, OptionalMoveBaseList>::from_nullopt_t(NULLOPT);
            return;
        }
        {
            rt::temp!(t, VariantTupleListTupleVariantTupleListTuple);
            VariantTupleListTupleVariantTupleListTuple::construct_in_place_index_t_1(
                t.p(),
                IN_PLACE_INDEX_1,
                OptionalTupleListTupleVariantTupleListTuple::deref_mut_6(&raw mut inner_corpus),
            );
            optional_2::<VariantTupleListTupleVariantTupleListTuple, OptionalMoveBaseList>::construct_from_v_list(
                ret,
                t.live(),
            );
        }
    }
}

impl<Domain0: Copy, Domain1: Copy, T: Copy, U: Copy, V: Copy>
    ParseWithDomainVariantClosure<Domain0, Domain1, variant_2<T, U, V>>
{
    #[inline]
    pub unsafe fn call_usize(this: *const Self, i: integral_constant<usize>) -> optional<variant_2<T, U, V>>
    where
        DomainBase<Domain0, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>: domain_base::ParseCorpus<T>,
        V: v8_persistent_handle::New<in_place_index_t<0>, T, T>,
    {
        let mut inner_corpus =
            <DomainBase<Domain0, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>> as domain_base::ParseCorpus<
                T,
            >>::parse_corpus(
                get_t_0_tuple_2::<Domain0, Domain1>((*this).domains)
                    as *const DomainBase<Domain0, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>,
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(1),
            );
        if !inner_corpus.to_bool() {
            return optional::from_nullopt_t(NULLOPT);
        }
        optional::from_v(variant_2::<T, U, V>::new_in_place_index_t(
            IN_PLACE_INDEX_0,
            *optional::<T>::deref_mut_3(&raw mut inner_corpus),
        ))
    }
}

impl<Domain0: Copy, Domain1: Copy, T: Copy, U: Copy>
    ParseWithDomainVariantClosure<Domain0, Domain1, variant_2<T, U, UnionTriviallyAvailable<0, T, U, 1, 2>>>
{
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> optional<variant_2<T, U, UnionTriviallyAvailable<0, T, U, 1, 2>>>
    where
        DomainBase<Domain1, U, U, vector<U, allocator<U>>, vector<U, allocator<U>>>: domain_base::ParseCorpus<U>,
    {
        let mut inner_corpus =
            <DomainBase<Domain1, U, U, vector<U, allocator<U>>, vector<U, allocator<U>>> as domain_base::ParseCorpus<
                U,
            >>::parse_corpus(
                get_t_1_tuple_2::<Domain0, Domain1>((*this).domains)
                    as *const DomainBase<Domain1, U, U, vector<U, allocator<U>>, vector<U, allocator<U>>>,
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(1),
            );
        if !inner_corpus.to_bool() {
            return optional::from_nullopt_t(NULLOPT);
        }
        optional::from_v(variant_2::<T, U, UnionTriviallyAvailable<0, T, U, 1, 2>>::new_in_place_index_t_1(
            IN_PLACE_INDEX_1,
            *optional::<U>::deref_mut_3(&raw mut inner_corpus),
        ))
    }
}

impl<Domain0: Copy, Domain1: Copy, T: Copy>
    ParseWithDomainVariantClosure<
        Domain0,
        Domain1,
        variant_2<ElementOfImplCorpusType, T, UnionTriviallyAvailable<0, ElementOfImplCorpusType, T, 1, 2>>,
    >
{
    #[inline]
    pub unsafe fn call_usize_2(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> optional<variant_2<ElementOfImplCorpusType, T, UnionTriviallyAvailable<0, ElementOfImplCorpusType, T, 1, 2>>>
    where
        Domain0: ParseCorpus_2<optional<usize>>,
    {
        let mut inner_corpus = <Domain0 as ParseCorpus_2<optional<usize>>>::parse_corpus(
            get_t_0_tuple_2::<Domain0, Domain1>((*this).domains),
            (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(1),
        );
        if !inner_corpus.to_bool() {
            return optional::from_nullopt_t(NULLOPT);
        }
        optional::from_v(variant_2::<
            ElementOfImplCorpusType,
            T,
            UnionTriviallyAvailable<0, ElementOfImplCorpusType, T, 1, 2>,
        >::new_in_place_index_t(
            IN_PLACE_INDEX_0, *optional::<usize>::deref_mut_3(&raw mut inner_corpus)
        ))
    }
}

impl<T: Copy>
    ParseWithDomainVariantClosure_2<
        ElementOfImpl<vector<T, allocator<T>>>,
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<
                ArbitraryBytesClosure<T>,
                OneOfImplI8,
                T,
                VariantElementOfImplCorpusTypeI8,
                vector<T, allocator<T>>,
            >,
            ListI8VariantTupleAllocator,
        >,
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>,
            ListI8TupleAllocator,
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
        variant_3<
            ElementOfImplCorpusType,
            ListI8VariantTupleAllocator,
            ListI8TupleAllocator,
            vector<T, allocator<T>>,
            __copy_assignment<
                __traits<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                    >,
                    __base_3<
                        1,
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                        __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                    >,
                >,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn call(
        ret: *mut optional_2<
            variant_3<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
                __copy_assignment<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits<
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                        >,
                        __base_3<
                            1,
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                        >,
                    >,
                >,
            >,
            __optional_move_base<
                variant_3<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                    __copy_assignment<
                        __traits<
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits<
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<T, allocator<T>>,
                            >,
                            __base_3<
                                1,
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<T, allocator<T>>,
                                __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                            >,
                        >,
                    >,
                >,
                __optional_destruct_base<
                    variant_3<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                        __copy_assignment<
                            __traits<
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<T, allocator<T>>,
                            >,
                            __copy_constructor<
                                __traits<
                                    ElementOfImplCorpusType,
                                    ListI8VariantTupleAllocator,
                                    ListI8TupleAllocator,
                                    vector<T, allocator<T>>,
                                >,
                                __base_3<
                                    1,
                                    ElementOfImplCorpusType,
                                    ListI8VariantTupleAllocator,
                                    ListI8TupleAllocator,
                                    vector<T, allocator<T>>,
                                    __union<
                                        0,
                                        ListI8VariantTupleAllocator,
                                        ListI8TupleAllocator,
                                        vector<T, allocator<T>>,
                                    >,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
        >,
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        variant_3<
            ElementOfImplCorpusType,
            ListI8VariantTupleAllocator,
            ListI8TupleAllocator,
            vector<T, allocator<T>>,
            __copy_assignment<
                __traits<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                    >,
                    __base_3<
                        1,
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                        __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                    >,
                >,
            >,
        >: rt::Destroy,
        VisitationBase: VisitAlt<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
                __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                DestroyClosure<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                    >,
                >,
                *mut __dtor<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                    >,
                    __base_3<
                        1,
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                        __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                    >,
                >,
            > + VisitAltAt<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
                __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                CtorGenericConstructClosure<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                    >,
                    __move_constructor<
                        __traits<
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                        >,
                        __base_3<
                            1,
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                        >,
                    >,
                    __base_3<
                        1,
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                        __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                    >,
                >,
            >,
    {
        let mut inner_corpus = <ElementOfImpl<vector<T, allocator<T>>>>::parse_corpus(
            get_t_0_tuple::<
                ElementOfImpl<vector<T, allocator<T>>>,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        OneOfImplI8,
                        T,
                        VariantElementOfImplCorpusTypeI8,
                        vector<T, allocator<T>>,
                    >,
                    ListI8VariantTupleAllocator,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>,
                    ListI8TupleAllocator,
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
                variant_3<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                    __copy_assignment<
                        __traits<
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits<
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<T, allocator<T>>,
                            >,
                            __base_3<
                                1,
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<T, allocator<T>>,
                                __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                            >,
                        >,
                    >,
                >,
                __optional_move_base<
                    variant_3<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                        __copy_assignment<
                            __traits<
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<T, allocator<T>>,
                            >,
                            __copy_constructor<
                                __traits<
                                    ElementOfImplCorpusType,
                                    ListI8VariantTupleAllocator,
                                    ListI8TupleAllocator,
                                    vector<T, allocator<T>>,
                                >,
                                __base_3<
                                    1,
                                    ElementOfImplCorpusType,
                                    ListI8VariantTupleAllocator,
                                    ListI8TupleAllocator,
                                    vector<T, allocator<T>>,
                                    __union<
                                        0,
                                        ListI8VariantTupleAllocator,
                                        ListI8TupleAllocator,
                                        vector<T, allocator<T>>,
                                    >,
                                >,
                            >,
                        >,
                    >,
                    __optional_destruct_base<
                        variant_3<
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                            __copy_assignment<
                                __traits<
                                    ElementOfImplCorpusType,
                                    ListI8VariantTupleAllocator,
                                    ListI8TupleAllocator,
                                    vector<T, allocator<T>>,
                                >,
                                __copy_constructor<
                                    __traits<
                                        ElementOfImplCorpusType,
                                        ListI8VariantTupleAllocator,
                                        ListI8TupleAllocator,
                                        vector<T, allocator<T>>,
                                    >,
                                    __base_3<
                                        1,
                                        ElementOfImplCorpusType,
                                        ListI8VariantTupleAllocator,
                                        ListI8TupleAllocator,
                                        vector<T, allocator<T>>,
                                        __union<
                                            0,
                                            ListI8VariantTupleAllocator,
                                            ListI8TupleAllocator,
                                            vector<T, allocator<T>>,
                                        >,
                                    >,
                                >,
                            >,
                        >,
                    >,
                >,
            >::from_nullopt_t(NULLOPT);
            return;
        }
        optional_2::<
            variant_3<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
                __copy_assignment<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits<
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                        >,
                        __base_3<
                            1,
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                        >,
                    >,
                >,
            >,
            __optional_move_base<
                variant_3<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                    __copy_assignment<
                        __traits<
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits<
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<T, allocator<T>>,
                            >,
                            __base_3<
                                1,
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<T, allocator<T>>,
                                __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                            >,
                        >,
                    >,
                >,
                __optional_destruct_base<
                    variant_3<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                        __copy_assignment<
                            __traits<
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<T, allocator<T>>,
                            >,
                            __copy_constructor<
                                __traits<
                                    ElementOfImplCorpusType,
                                    ListI8VariantTupleAllocator,
                                    ListI8TupleAllocator,
                                    vector<T, allocator<T>>,
                                >,
                                __base_3<
                                    1,
                                    ElementOfImplCorpusType,
                                    ListI8VariantTupleAllocator,
                                    ListI8TupleAllocator,
                                    vector<T, allocator<T>>,
                                    __union<
                                        0,
                                        ListI8VariantTupleAllocator,
                                        ListI8TupleAllocator,
                                        vector<T, allocator<T>>,
                                    >,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
        >::construct_from_v(
            ret,
            &mut rt::scoped(variant_3::<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
                __copy_assignment<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits<
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                        >,
                        __base_3<
                            1,
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                        >,
                    >,
                >,
            >::new_in_place_index_t::<ElementOfImplCorpusType>(
                IN_PLACE_INDEX_0,
                *optional::<usize>::deref_mut_3(&raw mut inner_corpus),
            ))
            .0,
        );
    }

    #[inline]
    pub unsafe fn call_usize(
        ret: *mut optional_2<
            variant_3<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
                __copy_assignment<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits<
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                        >,
                        __base_3<
                            1,
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                        >,
                    >,
                >,
            >,
            __optional_move_base<
                variant_3<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                    __copy_assignment<
                        __traits<
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits<
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<T, allocator<T>>,
                            >,
                            __base_3<
                                1,
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<T, allocator<T>>,
                                __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                            >,
                        >,
                    >,
                >,
                __optional_destruct_base<
                    variant_3<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                        __copy_assignment<
                            __traits<
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<T, allocator<T>>,
                            >,
                            __copy_constructor<
                                __traits<
                                    ElementOfImplCorpusType,
                                    ListI8VariantTupleAllocator,
                                    ListI8TupleAllocator,
                                    vector<T, allocator<T>>,
                                >,
                                __base_3<
                                    1,
                                    ElementOfImplCorpusType,
                                    ListI8VariantTupleAllocator,
                                    ListI8TupleAllocator,
                                    vector<T, allocator<T>>,
                                    __union<
                                        0,
                                        ListI8VariantTupleAllocator,
                                        ListI8TupleAllocator,
                                        vector<T, allocator<T>>,
                                    >,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
        >,
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        variant_3<
            ElementOfImplCorpusType,
            ListI8VariantTupleAllocator,
            ListI8TupleAllocator,
            vector<T, allocator<T>>,
            __copy_assignment<
                __traits<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                    >,
                    __base_3<
                        1,
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                        __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                    >,
                >,
            >,
        >: rt::Destroy,
        VisitationBase: VisitAlt<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
                __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                DestroyClosure<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                    >,
                >,
                *mut __dtor<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                    >,
                    __base_3<
                        1,
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                        __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                    >,
                >,
            > + VisitAltAt<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
                __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                CtorGenericConstructClosure<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                    >,
                    __move_constructor<
                        __traits<
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                        >,
                        __base_3<
                            1,
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                        >,
                    >,
                    __base_3<
                        1,
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                        __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                    >,
                >,
            >,
    {
        let mut inner_corpus = rt::room!(optional_2<ListI8VariantTupleAllocator, OptionalMoveBaseI8VariantTupleList>);
        <ContainerOfImplBase<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    OneOfImplI8,
                    T,
                    VariantElementOfImplCorpusTypeI8,
                    vector<T, allocator<T>>,
                >,
                ListI8VariantTupleAllocator,
            >,
            vector<T, allocator<T>>,
            MapImpl<
                ArbitraryBytesClosure<T>,
                OneOfImplI8,
                T,
                VariantElementOfImplCorpusTypeI8,
                vector<T, allocator<T>>,
            >,
            ListI8VariantTupleAllocator,
        >>::parse_corpus(
            &raw mut inner_corpus,
            get_t_1_tuple::<
                ElementOfImpl<vector<T, allocator<T>>>,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        OneOfImplI8,
                        T,
                        VariantElementOfImplCorpusTypeI8,
                        vector<T, allocator<T>>,
                    >,
                    ListI8VariantTupleAllocator,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>,
                    ListI8TupleAllocator,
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
                            VariantElementOfImplCorpusTypeI8,
                            vector<T, allocator<T>>,
                        >,
                        ListI8VariantTupleAllocator,
                    >,
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        OneOfImplI8,
                        T,
                        VariantElementOfImplCorpusTypeI8,
                        vector<T, allocator<T>>,
                    >,
                    ListI8VariantTupleAllocator,
                >,
            (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !optional_2::<ListI8VariantTupleAllocator, OptionalMoveBaseI8VariantTupleList>::to_bool(
            &raw const inner_corpus,
        ) {
            *ret = optional_2::<
                variant_3<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                    __copy_assignment<
                        __traits<
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits<
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<T, allocator<T>>,
                            >,
                            __base_3<
                                1,
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<T, allocator<T>>,
                                __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                            >,
                        >,
                    >,
                >,
                __optional_move_base<
                    variant_3<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                        __copy_assignment<
                            __traits<
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<T, allocator<T>>,
                            >,
                            __copy_constructor<
                                __traits<
                                    ElementOfImplCorpusType,
                                    ListI8VariantTupleAllocator,
                                    ListI8TupleAllocator,
                                    vector<T, allocator<T>>,
                                >,
                                __base_3<
                                    1,
                                    ElementOfImplCorpusType,
                                    ListI8VariantTupleAllocator,
                                    ListI8TupleAllocator,
                                    vector<T, allocator<T>>,
                                    __union<
                                        0,
                                        ListI8VariantTupleAllocator,
                                        ListI8TupleAllocator,
                                        vector<T, allocator<T>>,
                                    >,
                                >,
                            >,
                        >,
                    >,
                    __optional_destruct_base<
                        variant_3<
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                            __copy_assignment<
                                __traits<
                                    ElementOfImplCorpusType,
                                    ListI8VariantTupleAllocator,
                                    ListI8TupleAllocator,
                                    vector<T, allocator<T>>,
                                >,
                                __copy_constructor<
                                    __traits<
                                        ElementOfImplCorpusType,
                                        ListI8VariantTupleAllocator,
                                        ListI8TupleAllocator,
                                        vector<T, allocator<T>>,
                                    >,
                                    __base_3<
                                        1,
                                        ElementOfImplCorpusType,
                                        ListI8VariantTupleAllocator,
                                        ListI8TupleAllocator,
                                        vector<T, allocator<T>>,
                                        __union<
                                            0,
                                            ListI8VariantTupleAllocator,
                                            ListI8TupleAllocator,
                                            vector<T, allocator<T>>,
                                        >,
                                    >,
                                >,
                            >,
                        >,
                    >,
                >,
            >::from_nullopt_t(NULLOPT);
            return;
        }
        {
            rt::temp!(t, variant_3<ElementOfImplCorpusType, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>, __copy_assignment<__traits<ElementOfImplCorpusType, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>, __copy_constructor<__traits<ElementOfImplCorpusType, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>, __base_3<1, ElementOfImplCorpusType, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>, __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>>>>>);
            variant_3::<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
                __copy_assignment<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits<
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                        >,
                        __base_3<
                            1,
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                        >,
                    >,
                >,
            >::construct(
                t.p(),
                IN_PLACE_INDEX_1,
                optional_2::<ListI8VariantTupleAllocator, OptionalMoveBaseI8VariantTupleList>::deref_mut_6(
                    &raw mut inner_corpus,
                ),
            );
            optional_2::<
                variant_3<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                    __copy_assignment<
                        __traits<
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits<
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<T, allocator<T>>,
                            >,
                            __base_3<
                                1,
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<T, allocator<T>>,
                                __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                            >,
                        >,
                    >,
                >,
                __optional_move_base<
                    variant_3<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                        __copy_assignment<
                            __traits<
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<T, allocator<T>>,
                            >,
                            __copy_constructor<
                                __traits<
                                    ElementOfImplCorpusType,
                                    ListI8VariantTupleAllocator,
                                    ListI8TupleAllocator,
                                    vector<T, allocator<T>>,
                                >,
                                __base_3<
                                    1,
                                    ElementOfImplCorpusType,
                                    ListI8VariantTupleAllocator,
                                    ListI8TupleAllocator,
                                    vector<T, allocator<T>>,
                                    __union<
                                        0,
                                        ListI8VariantTupleAllocator,
                                        ListI8TupleAllocator,
                                        vector<T, allocator<T>>,
                                    >,
                                >,
                            >,
                        >,
                    >,
                    __optional_destruct_base<
                        variant_3<
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                            __copy_assignment<
                                __traits<
                                    ElementOfImplCorpusType,
                                    ListI8VariantTupleAllocator,
                                    ListI8TupleAllocator,
                                    vector<T, allocator<T>>,
                                >,
                                __copy_constructor<
                                    __traits<
                                        ElementOfImplCorpusType,
                                        ListI8VariantTupleAllocator,
                                        ListI8TupleAllocator,
                                        vector<T, allocator<T>>,
                                    >,
                                    __base_3<
                                        1,
                                        ElementOfImplCorpusType,
                                        ListI8VariantTupleAllocator,
                                        ListI8TupleAllocator,
                                        vector<T, allocator<T>>,
                                        __union<
                                            0,
                                            ListI8VariantTupleAllocator,
                                            ListI8TupleAllocator,
                                            vector<T, allocator<T>>,
                                        >,
                                    >,
                                >,
                            >,
                        >,
                    >,
                >,
            >::construct_from_v(ret, t.live());
        }
    }

    #[inline]
    pub unsafe fn call_usize_2(
        ret: *mut optional_2<
            variant_3<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
                __copy_assignment<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits<
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                        >,
                        __base_3<
                            1,
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                        >,
                    >,
                >,
            >,
            __optional_move_base<
                variant_3<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                    __copy_assignment<
                        __traits<
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits<
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<T, allocator<T>>,
                            >,
                            __base_3<
                                1,
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<T, allocator<T>>,
                                __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                            >,
                        >,
                    >,
                >,
                __optional_destruct_base<
                    variant_3<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                        __copy_assignment<
                            __traits<
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<T, allocator<T>>,
                            >,
                            __copy_constructor<
                                __traits<
                                    ElementOfImplCorpusType,
                                    ListI8VariantTupleAllocator,
                                    ListI8TupleAllocator,
                                    vector<T, allocator<T>>,
                                >,
                                __base_3<
                                    1,
                                    ElementOfImplCorpusType,
                                    ListI8VariantTupleAllocator,
                                    ListI8TupleAllocator,
                                    vector<T, allocator<T>>,
                                    __union<
                                        0,
                                        ListI8VariantTupleAllocator,
                                        ListI8TupleAllocator,
                                        vector<T, allocator<T>>,
                                    >,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
        >,
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        variant_3<
            ElementOfImplCorpusType,
            ListI8VariantTupleAllocator,
            ListI8TupleAllocator,
            vector<T, allocator<T>>,
            __copy_assignment<
                __traits<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                    >,
                    __base_3<
                        1,
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                        __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                    >,
                >,
            >,
        >: rt::Destroy,
        VisitationBase: VisitAlt<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
                __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                DestroyClosure<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                    >,
                >,
                *mut __dtor<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                    >,
                    __base_3<
                        1,
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                        __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                    >,
                >,
            > + VisitAltAt<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
                __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                CtorGenericConstructClosure<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                    >,
                    __move_constructor<
                        __traits<
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                        >,
                        __base_3<
                            1,
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                        >,
                    >,
                    __base_3<
                        1,
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                        __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                    >,
                >,
            >,
    {
        let mut inner_corpus = rt::room!(optional_2<ListI8TupleAllocator, OptionalMoveBaseI8TupleList>);
        <ContainerOfImplBase<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>,
                ListI8TupleAllocator,
            >,
            vector<T, allocator<T>>,
            MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>,
            ListI8TupleAllocator,
        >>::parse_corpus_ir_object_3(
            &raw mut inner_corpus,
            get_t_2_tuple::<
                ElementOfImpl<vector<T, allocator<T>>>,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        OneOfImplI8,
                        T,
                        VariantElementOfImplCorpusTypeI8,
                        vector<T, allocator<T>>,
                    >,
                    ListI8VariantTupleAllocator,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>,
                    ListI8TupleAllocator,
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
                        MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>,
                        ListI8TupleAllocator,
                    >,
                    vector<T, allocator<T>>,
                    MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>,
                    ListI8TupleAllocator,
                >,
            (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !optional_2::<ListI8TupleAllocator, OptionalMoveBaseI8TupleList>::to_bool(&raw const inner_corpus) {
            *ret = optional_2::<
                variant_3<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                    __copy_assignment<
                        __traits<
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits<
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<T, allocator<T>>,
                            >,
                            __base_3<
                                1,
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<T, allocator<T>>,
                                __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                            >,
                        >,
                    >,
                >,
                __optional_move_base<
                    variant_3<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                        __copy_assignment<
                            __traits<
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<T, allocator<T>>,
                            >,
                            __copy_constructor<
                                __traits<
                                    ElementOfImplCorpusType,
                                    ListI8VariantTupleAllocator,
                                    ListI8TupleAllocator,
                                    vector<T, allocator<T>>,
                                >,
                                __base_3<
                                    1,
                                    ElementOfImplCorpusType,
                                    ListI8VariantTupleAllocator,
                                    ListI8TupleAllocator,
                                    vector<T, allocator<T>>,
                                    __union<
                                        0,
                                        ListI8VariantTupleAllocator,
                                        ListI8TupleAllocator,
                                        vector<T, allocator<T>>,
                                    >,
                                >,
                            >,
                        >,
                    >,
                    __optional_destruct_base<
                        variant_3<
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                            __copy_assignment<
                                __traits<
                                    ElementOfImplCorpusType,
                                    ListI8VariantTupleAllocator,
                                    ListI8TupleAllocator,
                                    vector<T, allocator<T>>,
                                >,
                                __copy_constructor<
                                    __traits<
                                        ElementOfImplCorpusType,
                                        ListI8VariantTupleAllocator,
                                        ListI8TupleAllocator,
                                        vector<T, allocator<T>>,
                                    >,
                                    __base_3<
                                        1,
                                        ElementOfImplCorpusType,
                                        ListI8VariantTupleAllocator,
                                        ListI8TupleAllocator,
                                        vector<T, allocator<T>>,
                                        __union<
                                            0,
                                            ListI8VariantTupleAllocator,
                                            ListI8TupleAllocator,
                                            vector<T, allocator<T>>,
                                        >,
                                    >,
                                >,
                            >,
                        >,
                    >,
                >,
            >::from_nullopt_t(NULLOPT);
            return;
        }
        {
            rt::temp!(t, variant_3<ElementOfImplCorpusType, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>, __copy_assignment<__traits<ElementOfImplCorpusType, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>, __copy_constructor<__traits<ElementOfImplCorpusType, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>, __base_3<1, ElementOfImplCorpusType, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>, __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>>>>>);
            variant_3::<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
                __copy_assignment<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits<
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                        >,
                        __base_3<
                            1,
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                        >,
                    >,
                >,
            >::construct_2(
                t.p(),
                IN_PLACE_INDEX_2,
                optional_2::<ListI8TupleAllocator, OptionalMoveBaseI8TupleList>::deref_mut_6(&raw mut inner_corpus),
            );
            optional_2::<
                variant_3<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                    __copy_assignment<
                        __traits<
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits<
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<T, allocator<T>>,
                            >,
                            __base_3<
                                1,
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<T, allocator<T>>,
                                __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                            >,
                        >,
                    >,
                >,
                __optional_move_base<
                    variant_3<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                        __copy_assignment<
                            __traits<
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<T, allocator<T>>,
                            >,
                            __copy_constructor<
                                __traits<
                                    ElementOfImplCorpusType,
                                    ListI8VariantTupleAllocator,
                                    ListI8TupleAllocator,
                                    vector<T, allocator<T>>,
                                >,
                                __base_3<
                                    1,
                                    ElementOfImplCorpusType,
                                    ListI8VariantTupleAllocator,
                                    ListI8TupleAllocator,
                                    vector<T, allocator<T>>,
                                    __union<
                                        0,
                                        ListI8VariantTupleAllocator,
                                        ListI8TupleAllocator,
                                        vector<T, allocator<T>>,
                                    >,
                                >,
                            >,
                        >,
                    >,
                    __optional_destruct_base<
                        variant_3<
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                            __copy_assignment<
                                __traits<
                                    ElementOfImplCorpusType,
                                    ListI8VariantTupleAllocator,
                                    ListI8TupleAllocator,
                                    vector<T, allocator<T>>,
                                >,
                                __copy_constructor<
                                    __traits<
                                        ElementOfImplCorpusType,
                                        ListI8VariantTupleAllocator,
                                        ListI8TupleAllocator,
                                        vector<T, allocator<T>>,
                                    >,
                                    __base_3<
                                        1,
                                        ElementOfImplCorpusType,
                                        ListI8VariantTupleAllocator,
                                        ListI8TupleAllocator,
                                        vector<T, allocator<T>>,
                                        __union<
                                            0,
                                            ListI8VariantTupleAllocator,
                                            ListI8TupleAllocator,
                                            vector<T, allocator<T>>,
                                        >,
                                    >,
                                >,
                            >,
                        >,
                    >,
                >,
            >::construct_from_v(ret, t.live());
        }
    }

    #[inline]
    pub unsafe fn call_usize_3(
        ret: *mut optional_2<
            variant_3<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
                __copy_assignment<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits<
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                        >,
                        __base_3<
                            1,
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                        >,
                    >,
                >,
            >,
            __optional_move_base<
                variant_3<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                    __copy_assignment<
                        __traits<
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits<
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<T, allocator<T>>,
                            >,
                            __base_3<
                                1,
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<T, allocator<T>>,
                                __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                            >,
                        >,
                    >,
                >,
                __optional_destruct_base<
                    variant_3<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                        __copy_assignment<
                            __traits<
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<T, allocator<T>>,
                            >,
                            __copy_constructor<
                                __traits<
                                    ElementOfImplCorpusType,
                                    ListI8VariantTupleAllocator,
                                    ListI8TupleAllocator,
                                    vector<T, allocator<T>>,
                                >,
                                __base_3<
                                    1,
                                    ElementOfImplCorpusType,
                                    ListI8VariantTupleAllocator,
                                    ListI8TupleAllocator,
                                    vector<T, allocator<T>>,
                                    __union<
                                        0,
                                        ListI8VariantTupleAllocator,
                                        ListI8TupleAllocator,
                                        vector<T, allocator<T>>,
                                    >,
                                >,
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
        variant_3<
            ElementOfImplCorpusType,
            ListI8VariantTupleAllocator,
            ListI8TupleAllocator,
            vector<T, allocator<T>>,
            __copy_assignment<
                __traits<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                    >,
                    __base_3<
                        1,
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                        __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                    >,
                >,
            >,
        >: rt::Destroy,
        IRObject: ToCorpus_2<vector<T, allocator<T>>>,
        VisitationBase: VisitAlt<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
                __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                DestroyClosure<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                    >,
                >,
                *mut __dtor<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                    >,
                    __base_3<
                        1,
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                        __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                    >,
                >,
            > + VisitAltAt<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
                __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                CtorGenericConstructClosure<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                    >,
                    __move_constructor<
                        __traits<
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                        >,
                        __base_3<
                            1,
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                        >,
                    >,
                    __base_3<
                        1,
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                        __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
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
        >::parse_corpus_ir_object_2(
            &raw mut inner_corpus,
            get_t_3::<
                ElementOfImpl<vector<T, allocator<T>>>,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        OneOfImplI8,
                        T,
                        VariantElementOfImplCorpusTypeI8,
                        vector<T, allocator<T>>,
                    >,
                    ListI8VariantTupleAllocator,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>,
                    ListI8TupleAllocator,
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
                variant_3<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                    __copy_assignment<
                        __traits<
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits<
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<T, allocator<T>>,
                            >,
                            __base_3<
                                1,
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<T, allocator<T>>,
                                __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                            >,
                        >,
                    >,
                >,
                __optional_move_base<
                    variant_3<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                        __copy_assignment<
                            __traits<
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<T, allocator<T>>,
                            >,
                            __copy_constructor<
                                __traits<
                                    ElementOfImplCorpusType,
                                    ListI8VariantTupleAllocator,
                                    ListI8TupleAllocator,
                                    vector<T, allocator<T>>,
                                >,
                                __base_3<
                                    1,
                                    ElementOfImplCorpusType,
                                    ListI8VariantTupleAllocator,
                                    ListI8TupleAllocator,
                                    vector<T, allocator<T>>,
                                    __union<
                                        0,
                                        ListI8VariantTupleAllocator,
                                        ListI8TupleAllocator,
                                        vector<T, allocator<T>>,
                                    >,
                                >,
                            >,
                        >,
                    >,
                    __optional_destruct_base<
                        variant_3<
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                            __copy_assignment<
                                __traits<
                                    ElementOfImplCorpusType,
                                    ListI8VariantTupleAllocator,
                                    ListI8TupleAllocator,
                                    vector<T, allocator<T>>,
                                >,
                                __copy_constructor<
                                    __traits<
                                        ElementOfImplCorpusType,
                                        ListI8VariantTupleAllocator,
                                        ListI8TupleAllocator,
                                        vector<T, allocator<T>>,
                                    >,
                                    __base_3<
                                        1,
                                        ElementOfImplCorpusType,
                                        ListI8VariantTupleAllocator,
                                        ListI8TupleAllocator,
                                        vector<T, allocator<T>>,
                                        __union<
                                            0,
                                            ListI8VariantTupleAllocator,
                                            ListI8TupleAllocator,
                                            vector<T, allocator<T>>,
                                        >,
                                    >,
                                >,
                            >,
                        >,
                    >,
                >,
            >::from_nullopt_t(NULLOPT);
            return;
        }
        optional_2::<
            variant_3<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
                __copy_assignment<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits<
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                        >,
                        __base_3<
                            1,
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                        >,
                    >,
                >,
            >,
            __optional_move_base<
                variant_3<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                    __copy_assignment<
                        __traits<
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits<
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<T, allocator<T>>,
                            >,
                            __base_3<
                                1,
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<T, allocator<T>>,
                                __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                            >,
                        >,
                    >,
                >,
                __optional_destruct_base<
                    variant_3<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                        __copy_assignment<
                            __traits<
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<T, allocator<T>>,
                            >,
                            __copy_constructor<
                                __traits<
                                    ElementOfImplCorpusType,
                                    ListI8VariantTupleAllocator,
                                    ListI8TupleAllocator,
                                    vector<T, allocator<T>>,
                                >,
                                __base_3<
                                    1,
                                    ElementOfImplCorpusType,
                                    ListI8VariantTupleAllocator,
                                    ListI8TupleAllocator,
                                    vector<T, allocator<T>>,
                                    __union<
                                        0,
                                        ListI8VariantTupleAllocator,
                                        ListI8TupleAllocator,
                                        vector<T, allocator<T>>,
                                    >,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
        >::construct_from_v(
            ret,
            &mut rt::scoped(variant_3::<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
                __copy_assignment<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits<
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                        >,
                        __base_3<
                            1,
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                        >,
                    >,
                >,
            >::new_in_place_index_t_3(
                IN_PLACE_INDEX_3,
                optional_2::<
                    vector<T, allocator<T>>,
                    __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
                >::deref_mut_6(&raw mut inner_corpus),
            ))
            .0,
        );
    }
}

impl ParseWithDomainVariantClosureElementOfImplCorpusTypeVariant {
    #[inline]
    pub unsafe fn call_fuzz_ext_mul_pairwise_tree(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> optional_2<
        VariantElementOfImplCorpusTypeElementOfImplCorpusType,
        OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
    > {
        let mut inner_corpus = <ElementOfImpl<FuzzExtMulPairwiseTree>>::parse_corpus(
            get_t_0_2::<ElementOfImpl<FuzzExtMulPairwiseTree>, ElementOfImpl<FuzzExtMulPairwiseTree>, MapImplU8>(
                (*this).domains,
            ),
            (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(1),
        );
        if !inner_corpus.to_bool() {
            return optional_2::<
                VariantElementOfImplCorpusTypeElementOfImplCorpusType,
                OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
            >::from_nullopt_t(NULLOPT);
        }
        optional_2::from_v_3(&mut VariantElementOfImplCorpusTypeElementOfImplCorpusType::with_in_place_index_t::<
            ElementOfImplCorpusType,
        >(IN_PLACE_INDEX_0, *optional::<usize>::deref_mut_3(&raw mut inner_corpus)))
    }

    #[inline]
    pub unsafe fn call_fuzz_ext_mul_pairwise_tree_2(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> optional_2<
        VariantElementOfImplCorpusTypeElementOfImplCorpusType,
        OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
    > {
        let mut inner_corpus = <ElementOfImpl<FuzzExtMulPairwiseTree>>::parse_corpus(
            get_t_1::<ElementOfImpl<FuzzExtMulPairwiseTree>, ElementOfImpl<FuzzExtMulPairwiseTree>, MapImplU8>(
                (*this).domains,
            ),
            (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(1),
        );
        if !inner_corpus.to_bool() {
            return optional_2::<
                VariantElementOfImplCorpusTypeElementOfImplCorpusType,
                OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
            >::from_nullopt_t(NULLOPT);
        }
        optional_2::from_v_3(&mut VariantElementOfImplCorpusTypeElementOfImplCorpusType::with_in_place_index_t_1(
            IN_PLACE_INDEX_1,
            *optional::<usize>::deref_mut_3(&raw mut inner_corpus),
        ))
    }

    #[inline]
    pub unsafe fn call_fuzz_ext_mul_pairwise_tree_3(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> optional_2<
        VariantElementOfImplCorpusTypeElementOfImplCorpusType,
        OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
    > {
        let mut inner_corpus = MapImplU8::parse_corpus(
            get_t_2_2::<ElementOfImpl<FuzzExtMulPairwiseTree>, ElementOfImpl<FuzzExtMulPairwiseTree>, MapImplU8>(
                (*this).domains,
            ),
            (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(1),
        );
        if !optional_2::<TupleElementOfImplCorpusTypeU8U8, OptionalMoveBaseElementOfImplCorpusTypeTupleU8U8>::to_bool_5(
            &raw const inner_corpus,
        ) {
            return optional_2::<
                VariantElementOfImplCorpusTypeElementOfImplCorpusType,
                OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
            >::from_nullopt_t(NULLOPT);
        }
        optional_2::from_v_3(&mut VariantElementOfImplCorpusTypeElementOfImplCorpusType::with_in_place_index_t_2(IN_PLACE_INDEX_2, optional_2::<TupleElementOfImplCorpusTypeU8U8, OptionalMoveBaseElementOfImplCorpusTypeTupleU8U8>::deref_mut_10(&raw mut inner_corpus)))
    }
}

impl ParseWithDomainVariantClosureI8 {
    #[inline]
    pub unsafe fn call_i8(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> optional<VariantElementOfImplCorpusTypeI8> {
        let mut inner_corpus = <ElementOfImpl<i8>>::parse_corpus(
            get_t_1_tuple_2::<InRangeImpl<i8>, ElementOfImpl<i8>>((*this).domains),
            (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(1),
        );
        if !inner_corpus.to_bool() {
            return optional::from_nullopt_t(NULLOPT);
        }
        optional::from_v(VariantElementOfImplCorpusTypeI8::new_in_place_index_t_1_element_of_impl_corpus_type(
            IN_PLACE_INDEX_1,
            *optional::<usize>::deref_mut_3(&raw mut inner_corpus),
        ))
    }
}

impl ParseWithDomainVariantClosureConstructorOfClosure {
    #[inline]
    pub unsafe fn call_constructor_of_closure(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> optional_2<
        VariantElementOfImplCorpusTypeTupleTuple,
        OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariant,
    > {
        let mut inner_corpus = MapImplNumTypeVariant::parse_corpus_ir_object_2::<
            optional_2<VariantElementOfImplCorpusTypeVariantTuple, OptionalMoveBaseElementOfImplCorpusTypeTupleVariant>,
        >(
            get_t_0_tuple_2::<MapImplNumTypeVariant, MapImplNumType>((*this).domains),
            (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(1),
        );
        if !OptionalElementOfImplCorpusTypeTupleVariantTuple::to_bool_4(&raw const inner_corpus) {
            return optional_2::<
                VariantElementOfImplCorpusTypeTupleTuple,
                OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariant,
            >::from_nullopt_t(NULLOPT);
        }
        optional_2::from_v_3(&mut VariantElementOfImplCorpusTypeTupleTuple::new_0(
            IN_PLACE_INDEX_0,
            OptionalElementOfImplCorpusTypeTupleVariantTuple::deref_mut_9(&raw mut inner_corpus),
        ))
    }

    #[inline]
    pub unsafe fn call_constructor_of_closure_2(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> optional_2<
        VariantElementOfImplCorpusTypeTupleTuple,
        OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariant,
    > {
        let mut inner_corpus = MapImplNumType::parse_corpus_constructor_of_closure(
            get_t_1_tuple_2::<MapImplNumTypeVariant, MapImplNumType>((*this).domains),
            (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(1),
        );
        if !inner_corpus.to_bool_3() {
            return optional_2::<
                VariantElementOfImplCorpusTypeTupleTuple,
                OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariant,
            >::from_nullopt_t(NULLOPT);
        }
        optional_2::from_v_3(&mut VariantElementOfImplCorpusTypeTupleTuple::new_1(
            IN_PLACE_INDEX_1,
            *OptionalElementOfImplCorpusTypeTupleTuple::deref_mut_7(&raw mut inner_corpus),
        ))
    }
}

pub type ParseWithDomainVariantClosureU16 = ParseWithDomainVariantClosure_2<
    ElementOfImpl<VectorU16Allocator>,
    SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl,
    SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl,
    SequenceContainerOfImplU16,
    VariantI8U16,
>;

pub type ParseWithDomainVariantClosureConstructorOfClosure =
    ParseWithDomainVariantClosure<MapImplNumTypeVariant, MapImplNumType, VariantElementOfImplCorpusTypeTupleTuple>;

pub type ParseWithDomainVariantClosureU32 = ParseWithDomainVariantClosure<ElementOfImpl<u32>, InRangeImpl<u32>>;

pub type ParseWithDomainVariantClosureElementOfImplCorpusTypeVariant = ParseWithDomainVariantClosureVariant<
    ElementOfImpl<FuzzExtMulPairwiseTree>,
    ElementOfImpl<FuzzExtMulPairwiseTree>,
    MapImplU8,
    VariantElementOfImplCorpusTypeElementOfImplCorpusType,
>;

pub type ParseWithDomainVariantClosureGenericKind =
    ParseWithDomainVariantClosure<ElementOfImplGenericKind, InRangeImpl<u32>>;

pub type ParseWithDomainVariantClosureI8 =
    ParseWithDomainVariantClosure<InRangeImpl<i8>, ElementOfImpl<i8>, VariantElementOfImplCorpusTypeI8>;

pub type ParseWithDomainVariantClosureCopyableAny =
    ParseWithDomainVariantClosureVariant<Domain<Value>, MapImplValueVector, MapImplStringMap>;

pub type ParseWithDomainVariantClosureNumType = ParseWithDomainVariantClosure<
    AggregateOfImplValueType,
    MapImplNullability,
    VariantElementOfImplCorpusTypeVariantTuple,
>;

pub type ParseWithDomainVariantClosureValue =
    ParseWithDomainVariantClosure_2<Domain<Value>, Domain<Value>, Domain<Value>, Domain<Value>>;

pub type ParseWithDomainVariantClosureFlag =
    ParseWithDomainVariantClosure<BitFlagCombinationOfImpl, BitFlagCombinationOfImpl, VariantFlag>;

pub type ParseWithDomainVariantClosureU8 = ParseWithDomainVariantClosure_2<
    ElementOfImpl<VectorWasmType>,
    SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl,
    SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl,
    SequenceContainerOfImplU8,
    VariantI8U8,
>;

pub type ParseWithDomainVariantClosureElementOfImplCorpusTypeTupleVariantTupleListTupleVariant =
    ParseWithDomainVariantClosureVariant<
        AggregateOfImplValType,
        AggregateOfImplFieldTypeVectorSequenceContainerOfImpl,
        AggregateOfImplFieldTypeAggregateOfImpl,
        VariantTupleVariantTupleVariantTupleListTuple,
    >;

pub type ParseWithDomainVariantClosureI32 =
    ParseWithDomainVariantClosure<ElementOfImpl<i32>, ArbitraryImpl<i32>, VariantI32>;

impl one_of_impl::Call<optional_2<VariantCopyableAny, OptionalMoveBaseCopyableAnyVariantCopyableAny>, 0, (), (), (), ()>
    for ParseWithDomainVariantClosureValue
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut optional_2<VariantCopyableAny, OptionalMoveBaseCopyableAnyVariantCopyableAny>,
        this: *const Self,
        i: integral_constant<usize>,
    ) {
        ParseWithDomainVariantClosureValue::call_value(ret, this, i)
    }
}

impl<ReturnT: Copy, Domain0: Copy, Domain1: Copy, Domain2: Copy, T: Copy>
    one_of_impl::Call_3<
        optional_2<ReturnT, __optional_move_base<ReturnT, __optional_destruct_base<ReturnT>>>,
        T,
        (),
        (),
        0,
    > for ParseWithDomainVariantClosureVariant<Domain0, Domain1, Domain2, ReturnT>
where
    optional_2<
        tuple<list<T, allocator<T>>>,
        __optional_move_base<tuple<list<T, allocator<T>>>, __optional_destruct_base<tuple<list<T, allocator<T>>>>>,
    >: rt::Destroy,
    ReturnT: rt::Destroy
        + Construct_3<1, tuple<list<T, allocator<T>>>>
        + ConstructCopy<*mut ReturnT, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    Domain1: ParseCorpus<
            tuple<list<T, allocator<T>>>,
            __optional_move_base<tuple<list<T, allocator<T>>>, __optional_destruct_base<tuple<list<T, allocator<T>>>>>,
            (),
            (),
        >,
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut optional_2<ReturnT, __optional_move_base<ReturnT, __optional_destruct_base<ReturnT>>>,
        this: *const Self,
        i: integral_constant<usize>,
    ) {
        ParseWithDomainVariantClosureVariant::<Domain0, Domain1, Domain2, ReturnT>::call::<T>(ret, this, i)
    }
}

impl
    one_of_impl::Call_2<
        optional_2<VariantElementOfImplCorpusTypeVariantTuple, OptionalMoveBaseElementOfImplCorpusTypeTupleVariant>,
        (),
        0,
    > for ParseWithDomainVariantClosureNumType
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> optional_2<VariantElementOfImplCorpusTypeVariantTuple, OptionalMoveBaseElementOfImplCorpusTypeTupleVariant>
    {
        ParseWithDomainVariantClosureNumType::call_num_type(this, i)
    }
}

impl Call_4<optional_2<VariantTupleListTupleVariantTupleListTuple, OptionalMoveBaseList>, (), (), 0>
    for ParseWithDomainVariantClosureRecursionGroup
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut optional_2<VariantTupleListTupleVariantTupleListTuple, OptionalMoveBaseList>,
        this: *const Self,
        i: integral_constant<usize>,
    ) {
        ParseWithDomainVariantClosureRecursionGroup::call(ret, this, i)
    }
}

impl<T: Copy, U: Copy, Domain0: Copy, Domain1: Copy>
    one_of_impl::Call_2<optional<variant_2<T, U, UnionTriviallyAvailable<0, T, U, 1, 2>>>, (), 0>
    for ParseWithDomainVariantClosure<Domain0, Domain1, variant_2<T, U, UnionTriviallyAvailable<0, T, U, 1, 2>>>
where
    DomainBase<Domain1, U, U, vector<U, allocator<U>>, vector<U, allocator<U>>>: domain_base::ParseCorpus<U>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> optional<variant_2<T, U, UnionTriviallyAvailable<0, T, U, 1, 2>>> {
        ParseWithDomainVariantClosure::<Domain0, Domain1, variant_2<T, U, UnionTriviallyAvailable<0, T, U, 1, 2>>>::call(
            this, i,
        )
    }
}

impl<T: Copy>
    one_of_impl::Call<
        optional_2<
            variant_3<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
                __copy_assignment<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits<
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                        >,
                        __base_3<
                            1,
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                        >,
                    >,
                >,
            >,
            __optional_move_base<
                variant_3<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                    __copy_assignment<
                        __traits<
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits<
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<T, allocator<T>>,
                            >,
                            __base_3<
                                1,
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<T, allocator<T>>,
                                __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                            >,
                        >,
                    >,
                >,
                __optional_destruct_base<
                    variant_3<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                        __copy_assignment<
                            __traits<
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<T, allocator<T>>,
                            >,
                            __copy_constructor<
                                __traits<
                                    ElementOfImplCorpusType,
                                    ListI8VariantTupleAllocator,
                                    ListI8TupleAllocator,
                                    vector<T, allocator<T>>,
                                >,
                                __base_3<
                                    1,
                                    ElementOfImplCorpusType,
                                    ListI8VariantTupleAllocator,
                                    ListI8TupleAllocator,
                                    vector<T, allocator<T>>,
                                    __union<
                                        0,
                                        ListI8VariantTupleAllocator,
                                        ListI8TupleAllocator,
                                        vector<T, allocator<T>>,
                                    >,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
        >,
        0,
        (),
        (),
        (),
        (),
    >
    for ParseWithDomainVariantClosure_2<
        ElementOfImpl<vector<T, allocator<T>>>,
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<
                ArbitraryBytesClosure<T>,
                OneOfImplI8,
                T,
                VariantElementOfImplCorpusTypeI8,
                vector<T, allocator<T>>,
            >,
            ListI8VariantTupleAllocator,
        >,
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>,
            ListI8TupleAllocator,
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
        variant_3<
            ElementOfImplCorpusType,
            ListI8VariantTupleAllocator,
            ListI8TupleAllocator,
            vector<T, allocator<T>>,
            __copy_assignment<
                __traits<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                    >,
                    __base_3<
                        1,
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                        __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                    >,
                >,
            >,
        >,
    >
where
    variant_3<
        ElementOfImplCorpusType,
        ListI8VariantTupleAllocator,
        ListI8TupleAllocator,
        vector<T, allocator<T>>,
        __copy_assignment<
            __traits<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                >,
                __base_3<
                    1,
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                    __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                >,
            >,
        >,
    >: rt::Destroy,
    VisitationBase: VisitAlt<
            ElementOfImplCorpusType,
            ListI8VariantTupleAllocator,
            ListI8TupleAllocator,
            vector<T, allocator<T>>,
            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
            DestroyClosure<
                __traits<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                >,
            >,
            *mut __dtor<
                __traits<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                >,
                __base_3<
                    1,
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                    __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                >,
            >,
        > + VisitAltAt<
            ElementOfImplCorpusType,
            ListI8VariantTupleAllocator,
            ListI8TupleAllocator,
            vector<T, allocator<T>>,
            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
            CtorGenericConstructClosure<
                __traits<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                >,
                __move_constructor<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                    >,
                    __base_3<
                        1,
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                        __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                    >,
                >,
                __base_3<
                    1,
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                    __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                >,
            >,
        >,
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut optional_2<
            variant_3<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
                __copy_assignment<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits<
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                        >,
                        __base_3<
                            1,
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                        >,
                    >,
                >,
            >,
            __optional_move_base<
                variant_3<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                    __copy_assignment<
                        __traits<
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits<
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<T, allocator<T>>,
                            >,
                            __base_3<
                                1,
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<T, allocator<T>>,
                                __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                            >,
                        >,
                    >,
                >,
                __optional_destruct_base<
                    variant_3<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                        __copy_assignment<
                            __traits<
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<T, allocator<T>>,
                            >,
                            __copy_constructor<
                                __traits<
                                    ElementOfImplCorpusType,
                                    ListI8VariantTupleAllocator,
                                    ListI8TupleAllocator,
                                    vector<T, allocator<T>>,
                                >,
                                __base_3<
                                    1,
                                    ElementOfImplCorpusType,
                                    ListI8VariantTupleAllocator,
                                    ListI8TupleAllocator,
                                    vector<T, allocator<T>>,
                                    __union<
                                        0,
                                        ListI8VariantTupleAllocator,
                                        ListI8TupleAllocator,
                                        vector<T, allocator<T>>,
                                    >,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
        >,
        this: *const Self,
        i: integral_constant<usize>,
    ) {
        ParseWithDomainVariantClosure_2::<
            ElementOfImpl<vector<T, allocator<T>>>,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    OneOfImplI8,
                    T,
                    VariantElementOfImplCorpusTypeI8,
                    vector<T, allocator<T>>,
                >,
                ListI8VariantTupleAllocator,
            >,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>,
                ListI8TupleAllocator,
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
            variant_3<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
                __copy_assignment<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits<
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                        >,
                        __base_3<
                            1,
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                        >,
                    >,
                >,
            >,
        >::call(ret, this, i)
    }
}

impl
    in_grammar_impl::Call<
        optional_2<
            VariantElementOfImplCorpusTypeElementOfImplCorpusType,
            OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
        >,
        false,
        0,
    > for ParseWithDomainVariantClosureElementOfImplCorpusTypeVariant
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> optional_2<
        VariantElementOfImplCorpusTypeElementOfImplCorpusType,
        OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
    > {
        ParseWithDomainVariantClosureElementOfImplCorpusTypeVariant::call_fuzz_ext_mul_pairwise_tree(this, i)
    }
}

impl
    one_of_impl::Call_2<
        optional_2<
            VariantElementOfImplCorpusTypeTupleTuple,
            OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariant,
        >,
        (),
        0,
    > for ParseWithDomainVariantClosureConstructorOfClosure
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> optional_2<
        VariantElementOfImplCorpusTypeTupleTuple,
        OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariant,
    > {
        ParseWithDomainVariantClosureConstructorOfClosure::call_constructor_of_closure(this, i)
    }
}

pub unsafe fn serialize_with_domain_tuple<Domain0: Copy, T: Copy>(
    ret: *mut IRObject,
    domains: *const tuple<Domain0>,
    corpus: *const tuple<T>,
) where
    SerializeWithDomainTupleClosure<Domain0, T>: ApplyIndex_7,
{
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = IRObject::mutable_subs(&raw mut obj);
    <SerializeWithDomainTupleClosure<Domain0, T> as ApplyIndex_7>::apply_index(SerializeWithDomainTupleClosure::<
        Domain0,
        T,
    > {
        subs,
        domains,
        corpus,
    });
    IRObject::construct_move(ret, &raw mut obj);
}

pub unsafe fn serialize_with_domain_tuple_2<
    Domain0: Copy,
    Domain1: Copy,
    Domain2: Copy,
    Domain3: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
>(
    ret: *mut IRObject,
    domains: *const tuple_4<Domain0, Domain1, Domain2, Domain3>,
    corpus: *const tuple_4<T, U, V, W>,
) where
    SerializeWithDomainTupleClosure_4<Domain0, Domain1, Domain2, Domain3, T, U, V, W>: aggregate_of_impl::Call_4<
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
            (),
            (),
            (),
            (),
            (),
            (),
        >,
{
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = IRObject::mutable_subs(&raw mut obj);
    apply_index::<
        SerializeWithDomainTupleClosure_4<Domain0, Domain1, Domain2, Domain3, T, U, V, W>,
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
        (),
        (),
        (),
        (),
        (),
        (),
    >(SerializeWithDomainTupleClosure_4::<Domain0, Domain1, Domain2, Domain3, T, U, V, W> {
        subs,
        domains,
        corpus,
    });
    IRObject::construct_move(ret, &raw mut obj);
}

pub trait SerializeWithDomainTuple_2<Domain0, Domain1, Domain2, T, U, V>: Sized {
    unsafe fn serialize_with_domain_tuple(
        ret: *mut IRObject,
        domains: *const tuple_3<Domain0, Domain1, Domain2>,
        corpus: *const tuple_3<T, U, V>,
    );
}

pub unsafe fn serialize_with_domain_tuple_simd128_domain(
    ret: *mut IRObject,
    domains: *const TupleSimd128Domain,
    corpus: *const TupleCopyableAnyCopyableAny_2,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = IRObject::mutable_subs(&raw mut obj);
    apply_index_serialize_with_domain_tuple_closure_3(
        SerializeWithDomainTupleClosureSimd128DomainSimd128DomainSimd128 { subs, domains, corpus },
    );
    IRObject::construct_move(ret, &raw mut obj);
}

pub trait SerializeWithDomainTuple<Domain0, Domain1, T, U>: Sized {
    unsafe fn serialize_with_domain_tuple(
        ret: *mut IRObject,
        domains: *const tuple_2<Domain0, Domain1>,
        corpus: *const tuple_2<T, U>,
    );
}

pub unsafe fn serialize_with_domain_tuple_simd128_domain_tuple(
    ret: *mut IRObject,
    domains: *const TupleSimd128DomainSimd128,
    corpus: *const tuple_2<CopyableAny, CopyableAny>,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = IRObject::mutable_subs(&raw mut obj);
    apply_index_serialize_with_domain_tuple_closure_2(SerializeWithDomainTupleClosureSimd128DomainSimd128 {
        subs,
        domains,
        corpus,
    });
    IRObject::construct_move(ret, &raw mut obj);
}

pub unsafe fn serialize_with_domain_tuple_tuple<Domain0: Copy, T: Copy, U: Copy>(
    ret: *mut IRObject,
    domains: *const tuple<Domain0>,
    corpus: *const tuple<T>,
) where
    IRObject: New<T>,
{
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = IRObject::mutable_subs(&raw mut obj);
    apply_index_serialize_with_domain_tuple_closure_1::<Domain0, T, U>(SerializeWithDomainTupleClosure::<Domain0, T> {
        subs,
        domains,
        corpus,
    });
    IRObject::construct_move(ret, &raw mut obj);
}

pub unsafe fn serialize_with_domain_tuple_string(
    ret: *mut IRObject,
    domains: *const TupleValueDomainString,
    corpus: *const TupleCopyableAnyStringBasicString,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = IRObject::mutable_subs(&raw mut obj);
    apply_index_serialize_with_domain_tuple_closure_2_6(SerializeWithDomainTupleClosureValueDomain {
        subs,
        domains,
        corpus,
    });
    IRObject::construct_move(ret, &raw mut obj);
}

pub unsafe fn serialize_with_domain_tuple_tuple_2<
    Domain0: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
>(
    ret: *mut IRObject,
    domains: *const tuple<Domain0>,
    corpus: *const tuple<T>,
) where
    ContainerOfImplBase<U, V, W, T, X, Y>: container_of_impl::SerializeCorpus<T, Z>,
{
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = IRObject::mutable_subs(&raw mut obj);
    apply_index_serialize_with_domain_tuple_closure_1_11::<Domain0, T, U, V, W, X, Y, Z>(
        SerializeWithDomainTupleClosure::<Domain0, T> { subs, domains, corpus },
    );
    IRObject::construct_move(ret, &raw mut obj);
}

pub unsafe fn serialize_with_domain_tuple_u8_arbitrary_impl_tuple(
    ret: *mut IRObject,
    domains: *const TupleEdgeKind,
    corpus: *const tuple_2<u8, ElementOfImplCorpusType>,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = IRObject::mutable_subs(&raw mut obj);
    apply_index_serialize_with_domain_tuple_closure_2_2(SerializeWithDomainTupleClosureEdgeKind {
        subs,
        domains,
        corpus,
    });
    IRObject::construct_move(ret, &raw mut obj);
}

pub unsafe fn serialize_with_domain_tuple_i32(
    ret: *mut IRObject,
    domains: *const tuple_2<AssociativeContainerOfImplI32, AssociativeContainerOfImplI32>,
    corpus: *const tuple_2<ListI32Allocator, ListI32Allocator>,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = IRObject::mutable_subs(&raw mut obj);
    apply_index_serialize_with_domain_tuple_closure_2_5(
        SerializeWithDomainTupleClosureI32SetAssociativeContainerOfImpl { subs, domains, corpus },
    );
    IRObject::construct_move(ret, &raw mut obj);
}

pub unsafe fn serialize_with_domain_tuple_driver_action_kind(
    ret: *mut IRObject,
    domains: *const TupleU8ArbitraryImpl,
    corpus: *const tuple_2<ElementOfImplCorpusType, u8>,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = IRObject::mutable_subs(&raw mut obj);
    apply_index_serialize_with_domain_tuple_closure_2_4(SerializeWithDomainTupleClosureU8 { subs, domains, corpus });
    IRObject::construct_move(ret, &raw mut obj);
}

pub unsafe fn serialize_with_domain_tuple_u8_arbitrary_impl(
    ret: *mut IRObject,
    domains: *const TupleOpKindElementOfImplThenSettleKind,
    corpus: *const TupleElementOfImplCorpusTypeElementOfImplCorpusType_3,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = IRObject::mutable_subs(&raw mut obj);
    apply_index_serialize_with_domain_tuple_closure_3_4(SerializeWithDomainTupleClosureOpKindThenSettleKind {
        subs,
        domains,
        corpus,
    });
    IRObject::construct_move(ret, &raw mut obj);
}

pub unsafe fn serialize_with_domain_tuple_element_of_impl_corpus_type(
    ret: *mut IRObject,
    domains: *const tuple<ElementOfImpl<ValueType>>,
    corpus: *const tuple<usize>,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = IRObject::mutable_subs(&raw mut obj);
    apply_index_serialize_with_domain_tuple_closure_1_3(SerializeWithDomainTupleClosureValueType {
        subs,
        domains,
        corpus,
    });
    IRObject::construct_move(ret, &raw mut obj);
}

pub unsafe fn serialize_with_domain_tuple_float32(
    ret: *mut IRObject,
    domains: *const TupleFloat32DomainFloat32,
    corpus: *const TupleCopyableAnyElementOfImplCorpusType_2,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = IRObject::mutable_subs(&raw mut obj);
    apply_index_serialize_with_domain_tuple_closure_3_2(SerializeWithDomainTupleClosureFloat32Float32 {
        subs,
        domains,
        corpus,
    });
    IRObject::construct_move(ret, &raw mut obj);
}

pub unsafe fn serialize_with_domain_tuple_wasm_opcode_element_of_impl_tuple(
    ret: *mut IRObject,
    domains: *const TupleFloat32Domain,
    corpus: *const tuple_2<ElementOfImplCorpusType, CopyableAny>,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = IRObject::mutable_subs(&raw mut obj);
    apply_index_serialize_with_domain_tuple_closure_2_3(SerializeWithDomainTupleClosureFloat32WasmOpcode {
        subs,
        domains,
        corpus,
    });
    IRObject::construct_move(ret, &raw mut obj);
}

pub unsafe fn serialize_with_domain_tuple_wasm_opcode_element_of_impl_simd128(
    ret: *mut IRObject,
    domains: *const TupleWasmOpcodeElementOfImplSimd128,
    corpus: *const TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = IRObject::mutable_subs(&raw mut obj);
    apply_index_12::<SerializeWithDomainTupleClosureWasmOpcodeSimd128>(
        SerializeWithDomainTupleClosureWasmOpcodeSimd128 { subs, domains, corpus },
    );
    IRObject::construct_move(ret, &raw mut obj);
}

pub unsafe fn serialize_with_domain_tuple_wasm_opcode_element_of_impl_wasm_opcode(
    ret: *mut IRObject,
    domains: *const TupleWasmOpcodeElementOfImplWasmOpcode,
    corpus: *const TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = IRObject::mutable_subs(&raw mut obj);
    apply_index_9::<SerializeWithDomainTupleClosureWasmOpcodeWasmOpcode>(
        SerializeWithDomainTupleClosureWasmOpcodeWasmOpcode { subs, domains, corpus },
    );
    IRObject::construct_move(ret, &raw mut obj);
}

pub unsafe fn serialize_with_domain_tuple_u8_in_range_impl_wasm_opcode(
    ret: *mut IRObject,
    domains: *const TupleWasmOpcodeElementOfImplU8,
    corpus: *const TupleElementOfImplCorpusTypeU8U8,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = IRObject::mutable_subs(&raw mut obj);
    apply_index_13::<SerializeWithDomainTupleClosureWasmOpcodeU8>(SerializeWithDomainTupleClosureWasmOpcodeU8 {
        subs,
        domains,
        corpus,
    });
    IRObject::construct_move(ret, &raw mut obj);
}

pub trait SerializeWithDomainTuple_3<Domain0, Domain1, Domain2, T, U, V>: Sized {
    unsafe fn serialize_with_domain_tuple(
        ret: *mut IRObject,
        domains: *const tuple_3<Domain0, Domain1, Domain2>,
        corpus: *const tuple_3<T, U, V>,
    );
}

pub unsafe fn serialize_with_domain_tuple_arbitrary_binop_structure_closure(
    ret: *mut IRObject,
    domains: *const TupleI32InRangeImplI32InRangeImpl,
    corpus: *const TupleI32I32Tuple,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = IRObject::mutable_subs(&raw mut obj);
    apply_index_serialize_with_domain_tuple_closure_3_3(SerializeWithDomainTupleClosureI32InRangeImpl {
        subs,
        domains,
        corpus,
    });
    IRObject::construct_move(ret, &raw mut obj);
}

pub unsafe fn serialize_with_domain_tuple_constructor_of_closure(
    ret: *mut IRObject,
    domains: *const tuple_2<OneOfImplConstructorOfClosure, ArbitraryImplBool>,
    corpus: *const tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = IRObject::mutable_subs(&raw mut obj);
    apply_index_serialize_with_domain_tuple_closure_2_8(
        SerializeWithDomainTupleClosureBoolArbitraryImplConstructorOfClosure { subs, domains, corpus },
    );
    IRObject::construct_move(ret, &raw mut obj);
}

pub unsafe fn serialize_with_domain_tuple_u8_in_range_impl_edge_spec(
    ret: *mut IRObject,
    domains: *const TupleDefaultExportKindElementOfImpl,
    corpus: *const TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = IRObject::mutable_subs(&raw mut obj);
    apply_index_5::<SerializeWithDomainTupleClosureDefaultExportKind>(
        SerializeWithDomainTupleClosureDefaultExportKind { subs, domains, corpus },
    );
    IRObject::construct_move(ret, &raw mut obj);
}

pub unsafe fn serialize_with_domain_tuple_driver_action_spec(
    ret: *mut IRObject,
    domains: *const TupleSyntheticModuleKindVectorSequenceContainerOfImpl,
    corpus: *const TupleElementOfImplCorpusTypeListU8,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = IRObject::mutable_subs(&raw mut obj);
    apply_index_serialize_with_domain_tuple_closure_3_8(SerializeWithDomainTupleClosureSyntheticModuleKind {
        subs,
        domains,
        corpus,
    });
    IRObject::construct_move(ret, &raw mut obj);
}

pub unsafe fn serialize_with_domain_tuple_sub_type(
    ret: *mut IRObject,
    domains: *const TupleBoolElementOfImpl,
    corpus: *const tuple_2<ListVariant, ElementOfImplCorpusType>,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = IRObject::mutable_subs(&raw mut obj);
    apply_index_serialize_with_domain_tuple_closure_2_9(SerializeWithDomainTupleClosureBoolElementOfImpl {
        subs,
        domains,
        corpus,
    });
    IRObject::construct_move(ret, &raw mut obj);
}

pub unsafe fn serialize_with_domain_tuple_val_type(
    ret: *mut IRObject,
    domains: *const tuple_2<
        SequenceContainerOfImplConstructorOfClosureValType,
        SequenceContainerOfImplConstructorOfClosureValType,
    >,
    corpus: *const tuple_2<
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    >,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = IRObject::mutable_subs(&raw mut obj);
    apply_index_serialize_with_domain_tuple_closure_2_7(SerializeWithDomainTupleClosureValType {
        subs,
        domains,
        corpus,
    });
    IRObject::construct_move(ret, &raw mut obj);
}

pub unsafe fn serialize_with_domain_tuple_nullability(
    ret: *mut IRObject,
    domains: *const TupleSharedFlagElementOfImpl,
    corpus: *const TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = IRObject::mutable_subs(&raw mut obj);
    apply_index_serialize_with_domain_tuple_closure_3_7(SerializeWithDomainTupleClosureSharedFlag {
        subs,
        domains,
        corpus,
    });
    IRObject::construct_move(ret, &raw mut obj);
}

pub unsafe fn serialize_with_domain_tuple_u32(
    ret: *mut IRObject,
    domains: *const TupleBoolArbitraryImpl,
    corpus: *const TupleBoolElementOfImplCorpusType,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = IRObject::mutable_subs(&raw mut obj);
    apply_index_serialize_with_domain_tuple_closure_3_9(SerializeWithDomainTupleClosureBoolArbitraryImplFunctionType {
        subs,
        domains,
        corpus,
    });
    IRObject::construct_move(ret, &raw mut obj);
}

pub unsafe fn serialize_with_domain_tuple_u8_vector_domain(
    ret: *mut IRObject,
    domains: *const TupleFlagsDomainU8,
    corpus: *const TupleCopyableAnyASTNode_2,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = IRObject::mutable_subs(&raw mut obj);
    apply_index_serialize_with_domain_tuple_closure_3_5(SerializeWithDomainTupleClosureFlagsU8 {
        subs,
        domains,
        corpus,
    });
    IRObject::construct_move(ret, &raw mut obj);
}

pub unsafe fn serialize_with_domain_tuple_u16(
    ret: *mut IRObject,
    domains: *const TupleFlagsDomainU16,
    corpus: *const TupleCopyableAnyASTNode_2,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = IRObject::mutable_subs(&raw mut obj);
    apply_index_serialize_with_domain_tuple_closure_3_6(SerializeWithDomainTupleClosureFlagsU16 {
        subs,
        domains,
        corpus,
    });
    IRObject::construct_move(ret, &raw mut obj);
}

impl
    SerializeWithDomainTuple_2<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>, CopyableAny, CopyableAny, CopyableAny>
    for *mut IRObject
{
    #[inline(always)]
    unsafe fn serialize_with_domain_tuple(
        ret: Self,
        domains: *const TupleSimd128Domain,
        corpus: *const TupleCopyableAnyCopyableAny_2,
    ) {
        serialize_with_domain_tuple_simd128_domain(ret, domains, corpus)
    }
}

impl SerializeWithDomainTuple<Domain<Simd128>, Domain<Simd128>, CopyableAny, CopyableAny> for *mut IRObject {
    #[inline(always)]
    unsafe fn serialize_with_domain_tuple(
        ret: Self,
        domains: *const TupleSimd128DomainSimd128,
        corpus: *const tuple_2<CopyableAny, CopyableAny>,
    ) {
        serialize_with_domain_tuple_simd128_domain_tuple(ret, domains, corpus)
    }
}

impl SerializeWithDomainTuple<ArbitraryImplString, Domain<Value>, basic_string<i8>, CopyableAny> for *mut IRObject {
    #[inline(always)]
    unsafe fn serialize_with_domain_tuple(
        ret: Self,
        domains: *const TupleValueDomainString,
        corpus: *const TupleCopyableAnyStringBasicString,
    ) {
        serialize_with_domain_tuple_string(ret, domains, corpus)
    }
}

impl SerializeWithDomainTuple<ArbitraryImpl<u8>, ElementOfImpl<EdgeKind>, u8, ElementOfImplCorpusType>
    for *mut IRObject
{
    #[inline(always)]
    unsafe fn serialize_with_domain_tuple(
        ret: Self,
        domains: *const TupleEdgeKind,
        corpus: *const tuple_2<u8, ElementOfImplCorpusType>,
    ) {
        serialize_with_domain_tuple_u8_arbitrary_impl_tuple(ret, domains, corpus)
    }
}

impl
    SerializeWithDomainTuple<
        AssociativeContainerOfImplI32,
        AssociativeContainerOfImplI32,
        ListI32Allocator,
        ListI32Allocator,
    > for *mut IRObject
{
    #[inline(always)]
    unsafe fn serialize_with_domain_tuple(
        ret: Self,
        domains: *const tuple_2<AssociativeContainerOfImplI32, AssociativeContainerOfImplI32>,
        corpus: *const tuple_2<ListI32Allocator, ListI32Allocator>,
    ) {
        serialize_with_domain_tuple_i32(ret, domains, corpus)
    }
}

impl SerializeWithDomainTuple<ElementOfImpl<DriverActionKind>, ArbitraryImpl<u8>, ElementOfImplCorpusType, u8>
    for *mut IRObject
{
    #[inline(always)]
    unsafe fn serialize_with_domain_tuple(
        ret: Self,
        domains: *const TupleU8ArbitraryImpl,
        corpus: *const tuple_2<ElementOfImplCorpusType, u8>,
    ) {
        serialize_with_domain_tuple_driver_action_kind(ret, domains, corpus)
    }
}

impl
    SerializeWithDomainTuple_2<
        ElementOfImpl<ThenSettleKind>,
        ElementOfImpl<OpKind>,
        ArbitraryImpl<u8>,
        ElementOfImplCorpusType,
        ElementOfImplCorpusType,
        u8,
    > for *mut IRObject
{
    #[inline(always)]
    unsafe fn serialize_with_domain_tuple(
        ret: Self,
        domains: *const TupleOpKindElementOfImplThenSettleKind,
        corpus: *const TupleElementOfImplCorpusTypeElementOfImplCorpusType_3,
    ) {
        serialize_with_domain_tuple_u8_arbitrary_impl(ret, domains, corpus)
    }
}

impl SerializeWithDomainTuple<ElementOfImplWasmOpcode, Domain<Float32>, ElementOfImplCorpusType, CopyableAny>
    for *mut IRObject
{
    #[inline(always)]
    unsafe fn serialize_with_domain_tuple(
        ret: Self,
        domains: *const TupleFloat32Domain,
        corpus: *const tuple_2<ElementOfImplCorpusType, CopyableAny>,
    ) {
        serialize_with_domain_tuple_wasm_opcode_element_of_impl_tuple(ret, domains, corpus)
    }
}

impl SerializeWithDomainTuple_3<InRangeImpl<i32>, InRangeImpl<i32>, MapImplI32, i32, i32, tuple<i32>>
    for *mut IRObject
{
    #[inline(always)]
    unsafe fn serialize_with_domain_tuple(
        ret: Self,
        domains: *const TupleI32InRangeImplI32InRangeImpl,
        corpus: *const TupleI32I32Tuple,
    ) {
        serialize_with_domain_tuple_arbitrary_binop_structure_closure(ret, domains, corpus)
    }
}

impl
    SerializeWithDomainTuple<
        OneOfImplConstructorOfClosure,
        ArbitraryImplBool,
        VariantElementOfImplCorpusTypeTupleTuple,
        bool,
    > for *mut IRObject
{
    #[inline(always)]
    unsafe fn serialize_with_domain_tuple(
        ret: Self,
        domains: *const tuple_2<OneOfImplConstructorOfClosure, ArbitraryImplBool>,
        corpus: *const tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>,
    ) {
        serialize_with_domain_tuple_constructor_of_closure(ret, domains, corpus)
    }
}

impl
    SerializeWithDomainTuple_2<
        SequenceContainerOfImplSourceModuleSpec,
        SequenceContainerOfImplSyntheticModuleKind,
        SequenceContainerOfImplDriverActionSpec,
        ListU8TupleListTupleAllocator,
        ListElementOfImplCorpusTypeAllocator,
        ListElementOfImplCorpusTypeTupleAllocatorU8,
    > for *mut IRObject
{
    #[inline(always)]
    unsafe fn serialize_with_domain_tuple(
        ret: Self,
        domains: *const TupleSyntheticModuleKindVectorSequenceContainerOfImpl,
        corpus: *const TupleElementOfImplCorpusTypeListU8,
    ) {
        serialize_with_domain_tuple_driver_action_spec(ret, domains, corpus)
    }
}

impl
    SerializeWithDomainTuple<
        SequenceContainerOfImplConstructorOfClosureSubType,
        ElementOfImpl<bool, VectorBoolAllocator>,
        ListVariant,
        ElementOfImplCorpusType,
    > for *mut IRObject
{
    #[inline(always)]
    unsafe fn serialize_with_domain_tuple(
        ret: Self,
        domains: *const TupleBoolElementOfImpl,
        corpus: *const tuple_2<ListVariant, ElementOfImplCorpusType>,
    ) {
        serialize_with_domain_tuple_sub_type(ret, domains, corpus)
    }
}

impl
    SerializeWithDomainTuple<
        SequenceContainerOfImplConstructorOfClosureValType,
        SequenceContainerOfImplConstructorOfClosureValType,
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    > for *mut IRObject
{
    #[inline(always)]
    unsafe fn serialize_with_domain_tuple(
        ret: Self,
        domains: *const tuple_2<
            SequenceContainerOfImplConstructorOfClosureValType,
            SequenceContainerOfImplConstructorOfClosureValType,
        >,
        corpus: *const tuple_2<
            ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
            ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        >,
    ) {
        serialize_with_domain_tuple_val_type(ret, domains, corpus)
    }
}

impl
    SerializeWithDomainTuple_3<
        VariantOfImplGenericKind,
        ElementOfImplSharedFlag,
        ElementOfImpl<Nullability>,
        VariantU32ElementOfImplCorpusType,
        ElementOfImplCorpusType,
        ElementOfImplCorpusType,
    > for *mut IRObject
{
    #[inline(always)]
    unsafe fn serialize_with_domain_tuple(
        ret: Self,
        domains: *const TupleSharedFlagElementOfImpl,
        corpus: *const TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant,
    ) {
        serialize_with_domain_tuple_nullability(ret, domains, corpus)
    }
}

impl
    SerializeWithDomainTuple_3<
        VariantOfImplFunctionType,
        ArbitraryImplBool,
        OneOfImplU32,
        VariantTupleVariantTupleVariantTupleListTuple,
        bool,
        VariantU32ElementOfImplCorpusType,
    > for *mut IRObject
{
    #[inline(always)]
    unsafe fn serialize_with_domain_tuple(
        ret: Self,
        domains: *const TupleBoolArbitraryImpl,
        corpus: *const TupleBoolElementOfImplCorpusType,
    ) {
        serialize_with_domain_tuple_u32(ret, domains, corpus)
    }
}

impl
    SerializeWithDomainTuple_2<
        InGrammarImpl,
        Domain<FlagsPropertyHandlerFlags>,
        Domain<VectorWasmType>,
        ASTNode,
        CopyableAny,
        CopyableAny,
    > for *mut IRObject
{
    #[inline(always)]
    unsafe fn serialize_with_domain_tuple(
        ret: Self,
        domains: *const TupleFlagsDomainU8,
        corpus: *const TupleCopyableAnyASTNode_2,
    ) {
        serialize_with_domain_tuple_u8_vector_domain(ret, domains, corpus)
    }
}

impl
    SerializeWithDomainTuple_2<
        InGrammarImpl,
        Domain<FlagsPropertyHandlerFlags>,
        Domain<VectorU16Allocator>,
        ASTNode,
        CopyableAny,
        CopyableAny,
    > for *mut IRObject
{
    #[inline(always)]
    unsafe fn serialize_with_domain_tuple(
        ret: Self,
        domains: *const TupleFlagsDomainU16,
        corpus: *const TupleCopyableAnyASTNode_2,
    ) {
        serialize_with_domain_tuple_u16(ret, domains, corpus)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTupleClosure<Domain0, T> {
    pub subs: *mut VectorIRObject,
    pub domains: *const tuple<Domain0>,
    pub corpus: *const tuple<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTupleClosure_2<Domain0, Domain1, Domain2, T, U = CopyableAny, V = U> {
    pub subs: *mut VectorIRObject,
    pub domains: *const tuple_3<Domain0, Domain1, Domain2>,
    pub corpus: *const tuple_3<T, U, V>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTupleClosure_4<
    Domain0,
    Domain1,
    Domain2,
    Domain3,
    T = ElementOfImplCorpusType,
    U = T,
    V = T,
    W = bool,
> {
    pub subs: *mut VectorIRObject,
    pub domains: *const tuple_4<Domain0, Domain1, Domain2, Domain3>,
    pub corpus: *const tuple_4<T, U, V, W>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTupleClosure_3<Domain0, Domain1, T, U = T> {
    pub subs: *mut VectorIRObject,
    pub domains: *const tuple_2<Domain0, Domain1>,
    pub corpus: *const tuple_2<T, U>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTupleClosureWasmOpcodeSimd128 {
    pub subs: *mut VectorIRObject,
    pub domains: *const TupleWasmOpcodeElementOfImplSimd128,
    pub corpus: *const TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTupleClosureWasmOpcodeWasmOpcode {
    pub subs: *mut VectorIRObject,
    pub domains: *const TupleWasmOpcodeElementOfImplWasmOpcode,
    pub corpus: *const TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTupleClosureWasmOpcodeU8 {
    pub subs: *mut VectorIRObject,
    pub domains: *const TupleWasmOpcodeElementOfImplU8,
    pub corpus: *const TupleElementOfImplCorpusTypeU8U8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTupleClosureDefaultExportKind {
    pub subs: *mut VectorIRObject,
    pub domains: *const TupleDefaultExportKindElementOfImpl,
    pub corpus: *const TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8,
}

impl<Domain0: Copy, T: Copy> SerializeWithDomainTupleClosure<Domain0, T> {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>)
    where
        Domain0: SerializeCorpus<T, ()>,
    {
        {
            rt::temp!(t, IRObject);
            VectorIRObject::push_back_move_move_3((*this).subs, {
                <Domain0 as SerializeCorpus<T, ()>>::serialize_corpus(
                    t.p(),
                    get_t::<Domain0>((*this).domains),
                    get_t::<T>((*this).corpus),
                );
                t.live()
            });
        }
    }

    #[inline]
    pub unsafe fn call_usize<U: Copy>(this: *const Self, i: integral_constant<usize>)
    where
        IRObject: New<T>,
    {
        {
            rt::temp!(t, IRObject);
            VectorIRObject::push_back_move_move_3((*this).subs, {
                DomainBase::<Domain0, T, T, U, U>::serialize_corpus(
                    t.p(),
                    get_t::<Domain0>((*this).domains) as *const DomainBase<Domain0, T, T, U, U>,
                    *get_t::<T>((*this).corpus),
                );
                t.live()
            });
        }
    }

    #[inline]
    pub unsafe fn call_usize_2<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        ContainerOfImplBase<U, V, W, T, X, Y>: container_of_impl::SerializeCorpus<T, Z>,
    {
        {
            rt::temp!(t, IRObject);
            VectorIRObject::push_back_move_move_3((*this).subs, {
                <ContainerOfImplBase<U, V, W, T, X, Y> as container_of_impl::SerializeCorpus<T, Z>>::serialize_corpus(
                    t.p(),
                    get_t::<Domain0>((*this).domains) as *const ContainerOfImplBase<U, V, W, T, X, Y>,
                    get_t::<T>((*this).corpus),
                );
                t.live()
            });
        }
    }
}

impl SerializeWithDomainTupleClosureSimd128DomainSimd128DomainSimd128Domain {
    #[inline]
    pub unsafe fn call(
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
            VectorIRObject::push_back_move_move_3((*this).subs, {
                Domain::<Simd128>::serialize_corpus::<ReversibleMapImplArbitrarySimdClosure>(
                    t.p(),
                    get_t_0_tuple::<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>(
                        (*this).domains,
                    ),
                    get_t_0_tuple::<CopyableAny, CopyableAny, CopyableAny, CopyableAny>((*this).corpus),
                );
                t.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                Domain::<Simd128>::serialize_corpus::<ReversibleMapImplArbitrarySimdClosure>(
                    t_2.p(),
                    get_t_1_tuple::<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>(
                        (*this).domains,
                    ),
                    get_t_1_tuple::<CopyableAny, CopyableAny, CopyableAny, CopyableAny>((*this).corpus),
                );
                t_2.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                Domain::<Simd128>::serialize_corpus::<ReversibleMapImplArbitrarySimdClosure>(
                    t_3.p(),
                    get_t_2_tuple::<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>(
                        (*this).domains,
                    ),
                    get_t_2_tuple::<CopyableAny, CopyableAny, CopyableAny, CopyableAny>((*this).corpus),
                );
                t_3.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                Domain::<Simd128>::serialize_corpus::<ReversibleMapImplArbitrarySimdClosure>(
                    t_4.p(),
                    get_t_3::<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>((*this).domains),
                    get_t_3::<CopyableAny, CopyableAny, CopyableAny, CopyableAny>((*this).corpus),
                );
                t_4.live()
            });
        }
    }
}

impl<Domain0: Copy, T: Copy, U: Copy, V: Copy>
    SerializeWithDomainTupleClosure_2<Domain0, Domain<T>, Domain<U>, V, CopyableAny, CopyableAny>
{
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) where
        Domain0: SerializeCorpus<V, ()>,
        Domain<T>: SerializeCorpus<CopyableAny, ()>,
        Domain<U>: SerializeCorpus<CopyableAny, ()>,
    {
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_3, IRObject);
            VectorIRObject::push_back_move_move_3((*this).subs, {
                <Domain0 as SerializeCorpus<V, ()>>::serialize_corpus(
                    t.p(),
                    get_t_0_2::<Domain0, Domain<T>, Domain<U>>((*this).domains),
                    get_t_0_2::<V, CopyableAny, CopyableAny>((*this).corpus),
                );
                t.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                <Domain<T> as SerializeCorpus<CopyableAny, ()>>::serialize_corpus(
                    t_2.p(),
                    get_t_1::<Domain0, Domain<T>, Domain<U>>((*this).domains),
                    get_t_1::<V, CopyableAny, CopyableAny>((*this).corpus),
                );
                t_2.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                <Domain<U> as SerializeCorpus<CopyableAny, ()>>::serialize_corpus(
                    t_3.p(),
                    get_t_2_2::<Domain0, Domain<T>, Domain<U>>((*this).domains),
                    get_t_2_2::<V, CopyableAny, CopyableAny>((*this).corpus),
                );
                t_3.live()
            });
        }
    }
}

impl SerializeWithDomainTupleClosureSimd128DomainSimd128 {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            VectorIRObject::push_back_move_move_3((*this).subs, {
                Domain::<Simd128>::serialize_corpus::<ReversibleMapImplArbitrarySimdClosure>(
                    t.p(),
                    get_t_0_tuple_2::<Domain<Simd128>, Domain<Simd128>>((*this).domains),
                    get_t_0_tuple_2::<CopyableAny, CopyableAny>((*this).corpus),
                );
                t.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                Domain::<Simd128>::serialize_corpus::<ReversibleMapImplArbitrarySimdClosure>(
                    t_2.p(),
                    get_t_1_tuple_2::<Domain<Simd128>, Domain<Simd128>>((*this).domains),
                    get_t_1_tuple_2::<CopyableAny, CopyableAny>((*this).corpus),
                );
                t_2.live()
            });
        }
    }
}

impl SerializeWithDomainTupleClosureFuzzExtMulPairwiseTree {
    #[inline]
    pub unsafe fn call(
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
            VectorIRObject::push_back_move_move_3((*this).subs, {
                AggregateOfImplSimd128DomainSimd128Domain::serialize_corpus(
                    t.p(),
                    get_t_0_tuple::<
                        AggregateOfImplSimd128DomainSimd128Domain,
                        Domain<FuzzExtMulPairwiseTree>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains),
                    get_t_0_tuple::<TupleCopyableAnyCopyableAnyCopyableAny_2, CopyableAny, i32, bool>((*this).corpus),
                );
                t.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                Domain::<FuzzExtMulPairwiseTree>::serialize_corpus_2(
                    t_2.p(),
                    get_t_1_tuple::<
                        AggregateOfImplSimd128DomainSimd128Domain,
                        Domain<FuzzExtMulPairwiseTree>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains),
                    get_t_1_tuple::<TupleCopyableAnyCopyableAnyCopyableAny_2, CopyableAny, i32, bool>((*this).corpus),
                );
                t_2.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                DomainBaseI32InRangeImpl::serialize_corpus(
                    t_3.p(),
                    get_t_2_tuple::<
                        AggregateOfImplSimd128DomainSimd128Domain,
                        Domain<FuzzExtMulPairwiseTree>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains) as *const DomainBaseI32InRangeImpl,
                    *get_t_2_tuple::<TupleCopyableAnyCopyableAnyCopyableAny_2, CopyableAny, i32, bool>((*this).corpus),
                );
                t_3.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                DomainBaseBoolArbitraryImpl::serialize_corpus(
                    t_4.p(),
                    get_t_3::<
                        AggregateOfImplSimd128DomainSimd128Domain,
                        Domain<FuzzExtMulPairwiseTree>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains) as *const DomainBaseBoolArbitraryImpl,
                    *get_t_3::<TupleCopyableAnyCopyableAnyCopyableAny_2, CopyableAny, i32, bool>((*this).corpus),
                );
                t_4.live()
            });
        }
    }
}

impl SerializeWithDomainTupleClosureValueDomain {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            VectorIRObject::push_back_move_move_3((*this).subs, {
                ContainerOfImplBaseI8CharTraits::serialize_corpus_2(
                    t.p(),
                    get_t_0_tuple_2::<ArbitraryImplString, Domain<Value>>((*this).domains)
                        as *const ContainerOfImplBaseI8CharTraits,
                    get_t_0_tuple_2::<basic_string<i8>, CopyableAny>((*this).corpus),
                );
                t.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                Domain::<Value>::serialize_corpus_2(
                    t_2.p(),
                    get_t_1_tuple_2::<ArbitraryImplString, Domain<Value>>((*this).domains),
                    get_t_1_tuple_2::<basic_string<i8>, CopyableAny>((*this).corpus),
                );
                t_2.live()
            });
        }
    }
}

impl SerializeWithDomainTupleClosureEdgeKind {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            VectorIRObject::push_back_move_move_3((*this).subs, {
                DomainBaseU8ArbitraryImpl::serialize_corpus(
                    t.p(),
                    get_t_0_tuple_2::<ArbitraryImpl<u8>, ElementOfImpl<EdgeKind>>((*this).domains)
                        as *const DomainBaseU8ArbitraryImpl,
                    *get_t_0_tuple_2::<u8, ElementOfImplCorpusType>((*this).corpus),
                );
                t.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                <ElementOfImpl<EdgeKind>>::serialize_corpus(
                    t_2.p(),
                    get_t_1_tuple_2::<ArbitraryImpl<u8>, ElementOfImpl<EdgeKind>>((*this).domains),
                    *get_t_1_tuple_2::<u8, ElementOfImplCorpusType>((*this).corpus),
                );
                t_2.live()
            });
        }
    }
}

impl SerializeWithDomainTupleClosureI32SetAssociativeContainerOfImpl {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            VectorIRObject::push_back_move_move_3((*this).subs, {
                ContainerOfImplBaseI32Allocator::serialize_corpus_i32(
                    t.p(),
                    get_t_0_tuple_2::<AssociativeContainerOfImplI32, AssociativeContainerOfImplI32>((*this).domains)
                        as *const ContainerOfImplBaseI32Allocator,
                    get_t_0_tuple_2::<ListI32Allocator, ListI32Allocator>((*this).corpus),
                );
                t.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                ContainerOfImplBaseI32Allocator::serialize_corpus_i32(
                    t_2.p(),
                    get_t_1_tuple_2::<AssociativeContainerOfImplI32, AssociativeContainerOfImplI32>((*this).domains)
                        as *const ContainerOfImplBaseI32Allocator,
                    get_t_1_tuple_2::<ListI32Allocator, ListI32Allocator>((*this).corpus),
                );
                t_2.live()
            });
        }
    }
}

impl SerializeWithDomainTupleClosureU8 {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            VectorIRObject::push_back_move_move_3((*this).subs, {
                <ElementOfImpl<DriverActionKind>>::serialize_corpus(
                    t.p(),
                    get_t_0_tuple_2::<ElementOfImpl<DriverActionKind>, ArbitraryImpl<u8>>((*this).domains),
                    *get_t_0_tuple_2::<ElementOfImplCorpusType, u8>((*this).corpus),
                );
                t.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                DomainBaseU8ArbitraryImpl::serialize_corpus(
                    t_2.p(),
                    get_t_1_tuple_2::<ElementOfImpl<DriverActionKind>, ArbitraryImpl<u8>>((*this).domains)
                        as *const DomainBaseU8ArbitraryImpl,
                    *get_t_1_tuple_2::<ElementOfImplCorpusType, u8>((*this).corpus),
                );
                t_2.live()
            });
        }
    }
}

impl SerializeWithDomainTupleClosureOpKindThenSettleKind {
    #[inline]
    pub unsafe fn call_then_settle_kind(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_3, IRObject);
            VectorIRObject::push_back_move_move_3((*this).subs, {
                <ElementOfImpl<ThenSettleKind>>::serialize_corpus(
                    t.p(),
                    get_t_0_2::<ElementOfImpl<ThenSettleKind>, ElementOfImpl<OpKind>, ArbitraryImpl<u8>>(
                        (*this).domains,
                    ),
                    *get_t_0_2::<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>((*this).corpus),
                );
                t.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                <ElementOfImpl<OpKind>>::serialize_corpus(
                    t_2.p(),
                    get_t_1::<ElementOfImpl<ThenSettleKind>, ElementOfImpl<OpKind>, ArbitraryImpl<u8>>((*this).domains),
                    *get_t_1::<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>((*this).corpus),
                );
                t_2.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                DomainBaseU8ArbitraryImpl::serialize_corpus(
                    t_3.p(),
                    get_t_2_2::<ElementOfImpl<ThenSettleKind>, ElementOfImpl<OpKind>, ArbitraryImpl<u8>>(
                        (*this).domains,
                    ) as *const DomainBaseU8ArbitraryImpl,
                    *get_t_2_2::<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>((*this).corpus),
                );
                t_3.live()
            });
        }
    }
}

impl SerializeWithDomainTupleClosureOpKindWrapperKind {
    #[inline]
    pub unsafe fn call(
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
            VectorIRObject::push_back_move_move_3((*this).subs, {
                <ElementOfImpl<WrapperKind>>::serialize_corpus(
                    t.p(),
                    get_t_0_tuple::<
                        ElementOfImpl<WrapperKind>,
                        ElementOfImpl<OpKind>,
                        ElementOfImpl<OpKind>,
                        ArbitraryImpl<u8>,
                    >((*this).domains),
                    *get_t_0_tuple::<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>(
                        (*this).corpus,
                    ),
                );
                t.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                <ElementOfImpl<OpKind>>::serialize_corpus(
                    t_2.p(),
                    get_t_1_tuple::<
                        ElementOfImpl<WrapperKind>,
                        ElementOfImpl<OpKind>,
                        ElementOfImpl<OpKind>,
                        ArbitraryImpl<u8>,
                    >((*this).domains),
                    *get_t_1_tuple::<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>(
                        (*this).corpus,
                    ),
                );
                t_2.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                <ElementOfImpl<OpKind>>::serialize_corpus(
                    t_3.p(),
                    get_t_2_tuple::<
                        ElementOfImpl<WrapperKind>,
                        ElementOfImpl<OpKind>,
                        ElementOfImpl<OpKind>,
                        ArbitraryImpl<u8>,
                    >((*this).domains),
                    *get_t_2_tuple::<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>(
                        (*this).corpus,
                    ),
                );
                t_3.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                DomainBaseU8ArbitraryImpl::serialize_corpus(
                    t_4.p(),
                    get_t_3::<ElementOfImpl<WrapperKind>, ElementOfImpl<OpKind>, ElementOfImpl<OpKind>, ArbitraryImpl<u8>>(
                        (*this).domains,
                    ) as *const DomainBaseU8ArbitraryImpl,
                    *get_t_3::<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>(
                        (*this).corpus,
                    ),
                );
                t_4.live()
            });
        }
    }
}

impl SerializeWithDomainTupleClosureValueType {
    #[inline]
    pub unsafe fn call_value_type(this: *const Self, i: integral_constant<usize>) {
        {
            rt::temp!(t, IRObject);
            VectorIRObject::push_back_move_move_3((*this).subs, {
                <ElementOfImpl<ValueType>>::serialize_corpus(
                    t.p(),
                    get_t::<ElementOfImpl<ValueType>>((*this).domains),
                    *get_t::<ElementOfImplCorpusType>((*this).corpus),
                );
                t.live()
            });
        }
    }
}

impl SerializeWithDomainTupleClosureFloat32Float32 {
    #[inline]
    pub unsafe fn call_wasm_opcode(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_3, IRObject);
            VectorIRObject::push_back_move_move_3((*this).subs, {
                ElementOfImplWasmOpcode::serialize_corpus(
                    t.p(),
                    get_t_0_2::<ElementOfImplWasmOpcode, Domain<Float32>, Domain<Float32>>((*this).domains),
                    *get_t_0_2::<ElementOfImplCorpusType, CopyableAny, CopyableAny>((*this).corpus),
                );
                t.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                Domain::<Float32>::serialize_corpus::<ReversibleMapImplArbitraryFloat32Closure>(
                    t_2.p(),
                    get_t_1::<ElementOfImplWasmOpcode, Domain<Float32>, Domain<Float32>>((*this).domains),
                    get_t_1::<ElementOfImplCorpusType, CopyableAny, CopyableAny>((*this).corpus),
                );
                t_2.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                Domain::<Float32>::serialize_corpus::<ReversibleMapImplArbitraryFloat32Closure>(
                    t_3.p(),
                    get_t_2_2::<ElementOfImplWasmOpcode, Domain<Float32>, Domain<Float32>>((*this).domains),
                    get_t_2_2::<ElementOfImplCorpusType, CopyableAny, CopyableAny>((*this).corpus),
                );
                t_3.live()
            });
        }
    }
}

impl SerializeWithDomainTupleClosureFloat32WasmOpcode {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            VectorIRObject::push_back_move_move_3((*this).subs, {
                ElementOfImplWasmOpcode::serialize_corpus(
                    t.p(),
                    get_t_0_tuple_2::<ElementOfImplWasmOpcode, Domain<Float32>>((*this).domains),
                    *get_t_0_tuple_2::<ElementOfImplCorpusType, CopyableAny>((*this).corpus),
                );
                t.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                Domain::<Float32>::serialize_corpus::<ReversibleMapImplArbitraryFloat32Closure>(
                    t_2.p(),
                    get_t_1_tuple_2::<ElementOfImplWasmOpcode, Domain<Float32>>((*this).domains),
                    get_t_1_tuple_2::<ElementOfImplCorpusType, CopyableAny>((*this).corpus),
                );
                t_2.live()
            });
        }
    }
}

impl SerializeWithDomainTupleClosureSimd128ArrayAggregateOfImpl {
    #[inline]
    pub unsafe fn call(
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
            VectorIRObject::push_back_move_move_3((*this).subs, {
                ElementOfImplWasmOpcode::serialize_corpus(
                    t.p(),
                    get_t_0_tuple::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128Domain,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains),
                    *get_t_0_tuple::<ElementOfImplCorpusType, TupleCopyableAnyCopyableAny_2, i32, bool>((*this).corpus),
                );
                t.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                AggregateOfImplSimd128Domain::serialize_corpus(
                    t_2.p(),
                    get_t_1_tuple::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128Domain,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains),
                    get_t_1_tuple::<ElementOfImplCorpusType, TupleCopyableAnyCopyableAny_2, i32, bool>((*this).corpus),
                );
                t_2.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                DomainBaseI32InRangeImpl::serialize_corpus(
                    t_3.p(),
                    get_t_2_tuple::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128Domain,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains) as *const DomainBaseI32InRangeImpl,
                    *get_t_2_tuple::<ElementOfImplCorpusType, TupleCopyableAnyCopyableAny_2, i32, bool>((*this).corpus),
                );
                t_3.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                DomainBaseBoolArbitraryImpl::serialize_corpus(
                    t_4.p(),
                    get_t_3::<ElementOfImplWasmOpcode, AggregateOfImplSimd128Domain, InRangeImpl<i32>, ArbitraryImplBool>(
                        (*this).domains,
                    ) as *const DomainBaseBoolArbitraryImpl,
                    *get_t_3::<ElementOfImplCorpusType, TupleCopyableAnyCopyableAny_2, i32, bool>((*this).corpus),
                );
                t_4.live()
            });
        }
    }
}

impl SerializeWithDomainTupleClosureWasmOpcodeFuzzBinopOp {
    #[inline]
    pub unsafe fn call(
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
            VectorIRObject::push_back_move_move_3((*this).subs, {
                ElementOfImplWasmOpcode::serialize_corpus(
                    t.p(),
                    get_t_0_tuple::<
                        ElementOfImplWasmOpcode,
                        ElementOfImplWasmOpcode,
                        Domain<Simd128>,
                        FilterImpl<VectorFuzzBinopOpAllocator>,
                    >((*this).domains),
                    *get_t_0_tuple::<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>(
                        (*this).corpus,
                    ),
                );
                t.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                ElementOfImplWasmOpcode::serialize_corpus(
                    t_2.p(),
                    get_t_1_tuple::<
                        ElementOfImplWasmOpcode,
                        ElementOfImplWasmOpcode,
                        Domain<Simd128>,
                        FilterImpl<VectorFuzzBinopOpAllocator>,
                    >((*this).domains),
                    *get_t_1_tuple::<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>(
                        (*this).corpus,
                    ),
                );
                t_2.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                Domain::<Simd128>::serialize_corpus::<ReversibleMapImplArbitrarySimdClosure>(
                    t_3.p(),
                    get_t_2_tuple::<
                        ElementOfImplWasmOpcode,
                        ElementOfImplWasmOpcode,
                        Domain<Simd128>,
                        FilterImpl<VectorFuzzBinopOpAllocator>,
                    >((*this).domains),
                    get_t_2_tuple::<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>(
                        (*this).corpus,
                    ),
                );
                t_3.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                FilterImpl::<VectorFuzzBinopOpAllocator>::serialize_corpus(
                    t_4.p(),
                    get_t_3::<
                        ElementOfImplWasmOpcode,
                        ElementOfImplWasmOpcode,
                        Domain<Simd128>,
                        FilterImpl<VectorFuzzBinopOpAllocator>,
                    >((*this).domains),
                    get_t_3::<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>(
                        (*this).corpus,
                    ),
                );
                t_4.live()
            });
        }
    }
}

impl SerializeWithDomainTupleClosureWasmOpcodeSimd128 {
    #[inline]
    pub unsafe fn call(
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
            VectorIRObject::push_back_move_move_3((*this).subs, {
                ElementOfImplWasmOpcode::serialize_corpus(
                    t.p(),
                    get_t_0_5::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImpl,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains),
                    *get_t_0_5::<
                        ElementOfImplCorpusType,
                        TupleCopyableAnyCopyableAnyCopyableAny_2,
                        array<u8, 16>,
                        i32,
                        bool,
                    >((*this).corpus),
                );
                t.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                ElementOfImplWasmOpcode::serialize_corpus(
                    t_2.p(),
                    get_t_1_4::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImpl,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains),
                    *get_t_1_4::<
                        ElementOfImplCorpusType,
                        TupleCopyableAnyCopyableAnyCopyableAny_2,
                        array<u8, 16>,
                        i32,
                        bool,
                    >((*this).corpus),
                );
                t_2.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                ElementOfImplWasmOpcode::serialize_corpus(
                    t_3.p(),
                    get_t_2_5::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImpl,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains),
                    *get_t_2_5::<
                        ElementOfImplCorpusType,
                        TupleCopyableAnyCopyableAnyCopyableAny_2,
                        array<u8, 16>,
                        i32,
                        bool,
                    >((*this).corpus),
                );
                t_3.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                AggregateOfImplSimd128DomainSimd128Domain::serialize_corpus(
                    t_4.p(),
                    get_t_3_4::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImpl,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains),
                    get_t_3_4::<
                        ElementOfImplCorpusType,
                        TupleCopyableAnyCopyableAnyCopyableAny_2,
                        array<u8, 16>,
                        i32,
                        bool,
                    >((*this).corpus),
                );
                t_4.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                AggregateOfImplU8InRangeImpl::serialize_corpus(
                    t_5.p(),
                    get_t_4_2::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImpl,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains),
                    get_t_4_2::<
                        ElementOfImplCorpusType,
                        TupleCopyableAnyCopyableAnyCopyableAny_2,
                        array<u8, 16>,
                        i32,
                        bool,
                    >((*this).corpus),
                );
                t_5.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                AggregateOfImplU8InRangeImpl::serialize_corpus(
                    t_6.p(),
                    get_t_5_tuple::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImpl,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains),
                    get_t_5_tuple::<
                        ElementOfImplCorpusType,
                        TupleCopyableAnyCopyableAnyCopyableAny_2,
                        array<u8, 16>,
                        i32,
                        bool,
                    >((*this).corpus),
                );
                t_6.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                AggregateOfImplU8InRangeImpl::serialize_corpus(
                    t_7.p(),
                    get_t_6_tuple::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImpl,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains),
                    get_t_6_tuple::<
                        ElementOfImplCorpusType,
                        TupleCopyableAnyCopyableAnyCopyableAny_2,
                        array<u8, 16>,
                        i32,
                        bool,
                    >((*this).corpus),
                );
                t_7.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                AggregateOfImplU8InRangeImpl::serialize_corpus(
                    t_8.p(),
                    get_t_7_tuple::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImpl,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains),
                    get_t_7_tuple::<
                        ElementOfImplCorpusType,
                        TupleCopyableAnyCopyableAnyCopyableAny_2,
                        array<u8, 16>,
                        i32,
                        bool,
                    >((*this).corpus),
                );
                t_8.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                AggregateOfImplU8InRangeImpl::serialize_corpus(
                    t_9.p(),
                    get_t_8_tuple::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImpl,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains),
                    get_t_8_tuple::<
                        ElementOfImplCorpusType,
                        TupleCopyableAnyCopyableAnyCopyableAny_2,
                        array<u8, 16>,
                        i32,
                        bool,
                    >((*this).corpus),
                );
                t_9.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                AggregateOfImplU8InRangeImpl::serialize_corpus(
                    t_10.p(),
                    get_t_9_tuple::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImpl,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains),
                    get_t_9_tuple::<
                        ElementOfImplCorpusType,
                        TupleCopyableAnyCopyableAnyCopyableAny_2,
                        array<u8, 16>,
                        i32,
                        bool,
                    >((*this).corpus),
                );
                t_10.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                DomainBaseI32InRangeImpl::serialize_corpus(
                    t_11.p(),
                    get_t_10_tuple::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImpl,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains) as *const DomainBaseI32InRangeImpl,
                    *get_t_10_tuple::<
                        ElementOfImplCorpusType,
                        TupleCopyableAnyCopyableAnyCopyableAny_2,
                        array<u8, 16>,
                        i32,
                        bool,
                    >((*this).corpus),
                );
                t_11.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                DomainBaseBoolArbitraryImpl::serialize_corpus(
                    t_12.p(),
                    get_t_11_tuple::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImpl,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains) as *const DomainBaseBoolArbitraryImpl,
                    *get_t_11_tuple::<
                        ElementOfImplCorpusType,
                        TupleCopyableAnyCopyableAnyCopyableAny_2,
                        array<u8, 16>,
                        i32,
                        bool,
                    >((*this).corpus),
                );
                t_12.live()
            });
        }
    }
}

impl SerializeWithDomainTupleClosureWasmOpcodeWasmOpcode {
    #[inline]
    pub unsafe fn call(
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
            VectorIRObject::push_back_move_move_3((*this).subs, {
                ElementOfImplWasmOpcode::serialize_corpus(
                    t.p(),
                    get_t_0_6::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128,
                        OneOfImplI32,
                        InRangeImpl<u8>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains),
                    *get_t_0_6::<ElementOfImplCorpusType, tuple_2<CopyableAny, CopyableAny>, VariantI32, u8, i32, bool>(
                        (*this).corpus,
                    ),
                );
                t.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                ElementOfImplWasmOpcode::serialize_corpus(
                    t_2.p(),
                    get_t_1_5::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128,
                        OneOfImplI32,
                        InRangeImpl<u8>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains),
                    *get_t_1_5::<ElementOfImplCorpusType, tuple_2<CopyableAny, CopyableAny>, VariantI32, u8, i32, bool>(
                        (*this).corpus,
                    ),
                );
                t_2.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                ElementOfImplWasmOpcode::serialize_corpus(
                    t_3.p(),
                    get_t_2_6::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128,
                        OneOfImplI32,
                        InRangeImpl<u8>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains),
                    *get_t_2_6::<ElementOfImplCorpusType, tuple_2<CopyableAny, CopyableAny>, VariantI32, u8, i32, bool>(
                        (*this).corpus,
                    ),
                );
                t_3.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                ElementOfImplWasmOpcode::serialize_corpus(
                    t_4.p(),
                    get_t_3_5::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128,
                        OneOfImplI32,
                        InRangeImpl<u8>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains),
                    *get_t_3_5::<ElementOfImplCorpusType, tuple_2<CopyableAny, CopyableAny>, VariantI32, u8, i32, bool>(
                        (*this).corpus,
                    ),
                );
                t_4.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                AggregateOfImplSimd128DomainSimd128::serialize_corpus(
                    t_5.p(),
                    get_t_4_3::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128,
                        OneOfImplI32,
                        InRangeImpl<u8>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains),
                    get_t_4_3::<ElementOfImplCorpusType, tuple_2<CopyableAny, CopyableAny>, VariantI32, u8, i32, bool>(
                        (*this).corpus,
                    ),
                );
                t_5.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                OneOfImplI32::serialize_corpus(
                    t_6.p(),
                    get_t_5_3::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128,
                        OneOfImplI32,
                        InRangeImpl<u8>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains),
                    get_t_5_3::<ElementOfImplCorpusType, tuple_2<CopyableAny, CopyableAny>, VariantI32, u8, i32, bool>(
                        (*this).corpus,
                    ),
                );
                t_6.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                DomainBaseU8InRangeImpl::serialize_corpus(
                    t_7.p(),
                    get_t_6::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128,
                        OneOfImplI32,
                        InRangeImpl<u8>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains) as *const DomainBaseU8InRangeImpl,
                    *get_t_6::<ElementOfImplCorpusType, tuple_2<CopyableAny, CopyableAny>, VariantI32, u8, i32, bool>(
                        (*this).corpus,
                    ),
                );
                t_7.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                DomainBaseI32InRangeImpl::serialize_corpus(
                    t_8.p(),
                    get_t_7::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128,
                        OneOfImplI32,
                        InRangeImpl<u8>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains) as *const DomainBaseI32InRangeImpl,
                    *get_t_7::<ElementOfImplCorpusType, tuple_2<CopyableAny, CopyableAny>, VariantI32, u8, i32, bool>(
                        (*this).corpus,
                    ),
                );
                t_8.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                DomainBaseBoolArbitraryImpl::serialize_corpus(
                    t_9.p(),
                    get_t_8::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128,
                        OneOfImplI32,
                        InRangeImpl<u8>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains) as *const DomainBaseBoolArbitraryImpl,
                    *get_t_8::<ElementOfImplCorpusType, tuple_2<CopyableAny, CopyableAny>, VariantI32, u8, i32, bool>(
                        (*this).corpus,
                    ),
                );
                t_9.live()
            });
        }
    }
}

impl SerializeWithDomainTupleClosureWasmOpcodeU8 {
    #[inline]
    pub unsafe fn call(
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
            VectorIRObject::push_back_move_move_3((*this).subs, {
                ElementOfImplWasmOpcode::serialize_corpus(
                    t.p(),
                    get_t_0_7::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>((*this).domains),
                    *get_t_0_7::<ElementOfImplCorpusType, u8, bool>((*this).corpus),
                );
                t.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                ElementOfImplWasmOpcode::serialize_corpus(
                    t_2.p(),
                    get_t_1_6::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>((*this).domains),
                    *get_t_1_6::<ElementOfImplCorpusType, u8, bool>((*this).corpus),
                );
                t_2.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                DomainBaseU8InRangeImpl::serialize_corpus(
                    t_3.p(),
                    get_t_2_7::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>((*this).domains)
                        as *const DomainBaseU8InRangeImpl,
                    *get_t_2_7::<ElementOfImplCorpusType, u8, bool>((*this).corpus),
                );
                t_3.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                DomainBaseU8InRangeImpl::serialize_corpus(
                    t_4.p(),
                    get_t_3_6::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>((*this).domains)
                        as *const DomainBaseU8InRangeImpl,
                    *get_t_3_6::<ElementOfImplCorpusType, u8, bool>((*this).corpus),
                );
                t_4.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                ElementOfImplWasmOpcode::serialize_corpus(
                    t_5.p(),
                    get_t_4_4::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>((*this).domains),
                    *get_t_4_4::<ElementOfImplCorpusType, u8, bool>((*this).corpus),
                );
                t_5.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                ElementOfImplWasmOpcode::serialize_corpus(
                    t_6.p(),
                    get_t_5_4::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>((*this).domains),
                    *get_t_5_4::<ElementOfImplCorpusType, u8, bool>((*this).corpus),
                );
                t_6.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                DomainBaseU8InRangeImpl::serialize_corpus(
                    t_7.p(),
                    get_t_6_2::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>((*this).domains)
                        as *const DomainBaseU8InRangeImpl,
                    *get_t_6_2::<ElementOfImplCorpusType, u8, bool>((*this).corpus),
                );
                t_7.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                DomainBaseU8InRangeImpl::serialize_corpus(
                    t_8.p(),
                    get_t_7_2::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>((*this).domains)
                        as *const DomainBaseU8InRangeImpl,
                    *get_t_7_2::<ElementOfImplCorpusType, u8, bool>((*this).corpus),
                );
                t_8.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                ElementOfImplWasmOpcode::serialize_corpus(
                    t_9.p(),
                    get_t_8_2::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>((*this).domains),
                    *get_t_8_2::<ElementOfImplCorpusType, u8, bool>((*this).corpus),
                );
                t_9.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                DomainBaseU8InRangeImpl::serialize_corpus(
                    t_10.p(),
                    get_t_9::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>((*this).domains)
                        as *const DomainBaseU8InRangeImpl,
                    *get_t_9::<ElementOfImplCorpusType, u8, bool>((*this).corpus),
                );
                t_10.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                DomainBaseBoolArbitraryImpl::serialize_corpus(
                    t_11.p(),
                    get_t_10::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>((*this).domains)
                        as *const DomainBaseBoolArbitraryImpl,
                    *get_t_10::<ElementOfImplCorpusType, u8, bool>((*this).corpus),
                );
                t_11.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                ElementOfImplWasmOpcode::serialize_corpus(
                    t_12.p(),
                    get_t_11::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>((*this).domains),
                    *get_t_11::<ElementOfImplCorpusType, u8, bool>((*this).corpus),
                );
                t_12.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                DomainBaseBoolArbitraryImpl::serialize_corpus(
                    t_13.p(),
                    get_t_12::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>((*this).domains)
                        as *const DomainBaseBoolArbitraryImpl,
                    *get_t_12::<ElementOfImplCorpusType, u8, bool>((*this).corpus),
                );
                t_13.live()
            });
        }
    }
}

impl SerializeWithDomainTupleClosureI32InRangeImpl {
    #[inline]
    pub unsafe fn call_i32(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_3, IRObject);
            VectorIRObject::push_back_move_move_3((*this).subs, {
                DomainBaseI32InRangeImpl::serialize_corpus(
                    t.p(),
                    get_t_0_2::<InRangeImpl<i32>, InRangeImpl<i32>, MapImplI32>((*this).domains)
                        as *const DomainBaseI32InRangeImpl,
                    *get_t_0_2::<i32, i32, tuple<i32>>((*this).corpus),
                );
                t.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                DomainBaseI32InRangeImpl::serialize_corpus(
                    t_2.p(),
                    get_t_1::<InRangeImpl<i32>, InRangeImpl<i32>, MapImplI32>((*this).domains)
                        as *const DomainBaseI32InRangeImpl,
                    *get_t_1::<i32, i32, tuple<i32>>((*this).corpus),
                );
                t_2.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                MapImplI32::serialize_corpus_2::<VectorI32Allocator>(
                    t_3.p(),
                    get_t_2_2::<InRangeImpl<i32>, InRangeImpl<i32>, MapImplI32>((*this).domains),
                    get_t_2_2::<i32, i32, tuple<i32>>((*this).corpus),
                );
                t_3.live()
            });
        }
    }
}

impl SerializeWithDomainTupleClosureBoolArbitraryImplConstructorOfClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            VectorIRObject::push_back_move_move_3((*this).subs, {
                OneOfImplConstructorOfClosure::serialize_corpus(
                    t.p(),
                    get_t_0_tuple_2::<OneOfImplConstructorOfClosure, ArbitraryImplBool>((*this).domains),
                    get_t_0_tuple_2::<VariantElementOfImplCorpusTypeTupleTuple, bool>((*this).corpus),
                );
                t.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                DomainBaseBoolArbitraryImpl::serialize_corpus(
                    t_2.p(),
                    get_t_1_tuple_2::<OneOfImplConstructorOfClosure, ArbitraryImplBool>((*this).domains)
                        as *const DomainBaseBoolArbitraryImpl,
                    *get_t_1_tuple_2::<VariantElementOfImplCorpusTypeTupleTuple, bool>((*this).corpus),
                );
                t_2.live()
            });
        }
    }
}

impl SerializeWithDomainTupleClosureDefaultExportKind {
    #[inline]
    pub unsafe fn call(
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
            VectorIRObject::push_back_move_move_3((*this).subs, {
                ContainerOfImplBaseEdgeSpec::serialize_corpus::<tuple_2<u8, ElementOfImplCorpusType>>(
                    t.p(),
                    get_t_0_8::<
                        SequenceContainerOfImplEdgeSpec,
                        ElementOfImpl<DefaultExportKind>,
                        InRangeImpl<u8>,
                        AggregateOfImplThenSettleKind,
                        SequenceContainerOfImplStmtSpec,
                    >((*this).domains) as *const ContainerOfImplBaseEdgeSpec,
                    get_t_0_8::<
                        ListU8TupleAllocator,
                        ElementOfImplCorpusType,
                        u8,
                        TupleElementOfImplCorpusTypeElementOfImplCorpusType_3,
                        ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType,
                    >((*this).corpus),
                );
                t.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                <ElementOfImpl<DefaultExportKind>>::serialize_corpus(
                    t_2.p(),
                    get_t_1_7::<
                        SequenceContainerOfImplEdgeSpec,
                        ElementOfImpl<DefaultExportKind>,
                        InRangeImpl<u8>,
                        AggregateOfImplThenSettleKind,
                        SequenceContainerOfImplStmtSpec,
                    >((*this).domains),
                    *get_t_1_7::<
                        ListU8TupleAllocator,
                        ElementOfImplCorpusType,
                        u8,
                        TupleElementOfImplCorpusTypeElementOfImplCorpusType_3,
                        ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType,
                    >((*this).corpus),
                );
                t_2.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                DomainBaseU8InRangeImpl::serialize_corpus(
                    t_3.p(),
                    get_t_2_8::<
                        SequenceContainerOfImplEdgeSpec,
                        ElementOfImpl<DefaultExportKind>,
                        InRangeImpl<u8>,
                        AggregateOfImplThenSettleKind,
                        SequenceContainerOfImplStmtSpec,
                    >((*this).domains) as *const DomainBaseU8InRangeImpl,
                    *get_t_2_8::<
                        ListU8TupleAllocator,
                        ElementOfImplCorpusType,
                        u8,
                        TupleElementOfImplCorpusTypeElementOfImplCorpusType_3,
                        ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType,
                    >((*this).corpus),
                );
                t_3.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                AggregateOfImplThenSettleKind::serialize_corpus(
                    t_4.p(),
                    get_t_3_tuple_2::<
                        SequenceContainerOfImplEdgeSpec,
                        ElementOfImpl<DefaultExportKind>,
                        InRangeImpl<u8>,
                        AggregateOfImplThenSettleKind,
                        SequenceContainerOfImplStmtSpec,
                    >((*this).domains),
                    get_t_3_tuple_2::<
                        ListU8TupleAllocator,
                        ElementOfImplCorpusType,
                        u8,
                        TupleElementOfImplCorpusTypeElementOfImplCorpusType_3,
                        ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType,
                    >((*this).corpus),
                );
                t_4.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                ContainerOfImplBaseOpKind::serialize_corpus::<TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2>(
                    t_5.p(),
                    get_t_4::<
                        SequenceContainerOfImplEdgeSpec,
                        ElementOfImpl<DefaultExportKind>,
                        InRangeImpl<u8>,
                        AggregateOfImplThenSettleKind,
                        SequenceContainerOfImplStmtSpec,
                    >((*this).domains) as *const ContainerOfImplBaseOpKind,
                    get_t_4::<
                        ListU8TupleAllocator,
                        ElementOfImplCorpusType,
                        u8,
                        TupleElementOfImplCorpusTypeElementOfImplCorpusType_3,
                        ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType,
                    >((*this).corpus),
                );
                t_5.live()
            });
        }
    }
}

impl SerializeWithDomainTupleClosureSyntheticModuleKind {
    #[inline]
    pub unsafe fn call_source_module_spec(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_3, IRObject);
            VectorIRObject::push_back_move_move_3((*this).subs, {
                ContainerOfImplBaseU8InRangeImpl::serialize_corpus::<
                    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8,
                >(
                    t.p(),
                    get_t_0_2::<
                        SequenceContainerOfImplSourceModuleSpec,
                        SequenceContainerOfImplSyntheticModuleKind,
                        SequenceContainerOfImplDriverActionSpec,
                    >((*this).domains) as *const ContainerOfImplBaseU8InRangeImpl,
                    get_t_0_2::<
                        ListU8TupleListTupleAllocator,
                        ListElementOfImplCorpusTypeAllocator,
                        ListElementOfImplCorpusTypeTupleAllocatorU8,
                    >((*this).corpus),
                );
                t.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                ContainerOfImplBaseSyntheticModuleKind::serialize_corpus_synthetic_module_kind(
                    t_2.p(),
                    get_t_1::<
                        SequenceContainerOfImplSourceModuleSpec,
                        SequenceContainerOfImplSyntheticModuleKind,
                        SequenceContainerOfImplDriverActionSpec,
                    >((*this).domains) as *const ContainerOfImplBaseSyntheticModuleKind,
                    get_t_1::<
                        ListU8TupleListTupleAllocator,
                        ListElementOfImplCorpusTypeAllocator,
                        ListElementOfImplCorpusTypeTupleAllocatorU8,
                    >((*this).corpus),
                );
                t_2.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                ContainerOfImplBaseDriverActionSpec::serialize_corpus::<tuple_2<ElementOfImplCorpusType, u8>>(
                    t_3.p(),
                    get_t_2_2::<
                        SequenceContainerOfImplSourceModuleSpec,
                        SequenceContainerOfImplSyntheticModuleKind,
                        SequenceContainerOfImplDriverActionSpec,
                    >((*this).domains) as *const ContainerOfImplBaseDriverActionSpec,
                    get_t_2_2::<
                        ListU8TupleListTupleAllocator,
                        ListElementOfImplCorpusTypeAllocator,
                        ListElementOfImplCorpusTypeTupleAllocatorU8,
                    >((*this).corpus),
                );
                t_3.live()
            });
        }
    }
}

impl SerializeWithDomainTupleClosureBoolElementOfImpl {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            VectorIRObject::push_back_move_move_3((*this).subs, {
                ContainerOfImplBaseSubType::serialize_corpus::<TupleBoolElementOfImplCorpusType>(
                    t.p(),
                    get_t_0_tuple_2::<
                        SequenceContainerOfImplConstructorOfClosureSubType,
                        ElementOfImpl<bool, VectorBoolAllocator>,
                    >((*this).domains) as *const ContainerOfImplBaseSubType,
                    get_t_0_tuple_2::<ListVariant, ElementOfImplCorpusType>((*this).corpus),
                );
                t.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                ElementOfImpl::<bool, VectorBoolAllocator>::serialize_corpus(
                    t_2.p(),
                    get_t_1_tuple_2::<
                        SequenceContainerOfImplConstructorOfClosureSubType,
                        ElementOfImpl<bool, VectorBoolAllocator>,
                    >((*this).domains),
                    *get_t_1_tuple_2::<ListVariant, ElementOfImplCorpusType>((*this).corpus),
                );
                t_2.live()
            });
        }
    }
}

impl SerializeWithDomainTupleClosureValType {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            VectorIRObject::push_back_move_move_3((*this).subs, {
                ContainerOfImplBaseConstructorOfClosure::serialize_corpus::<
                    tuple<VariantElementOfImplCorpusTypeVariantTuple>,
                >(
                    t.p(),
                    get_t_0_tuple_2::<
                        SequenceContainerOfImplConstructorOfClosureValType,
                        SequenceContainerOfImplConstructorOfClosureValType,
                    >((*this).domains) as *const ContainerOfImplBaseConstructorOfClosure,
                    get_t_0_tuple_2::<
                        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
                        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
                    >((*this).corpus),
                );
                t.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                ContainerOfImplBaseConstructorOfClosure::serialize_corpus::<
                    tuple<VariantElementOfImplCorpusTypeVariantTuple>,
                >(
                    t_2.p(),
                    get_t_1_tuple_2::<
                        SequenceContainerOfImplConstructorOfClosureValType,
                        SequenceContainerOfImplConstructorOfClosureValType,
                    >((*this).domains) as *const ContainerOfImplBaseConstructorOfClosure,
                    get_t_1_tuple_2::<
                        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
                        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
                    >((*this).corpus),
                );
                t_2.live()
            });
        }
    }
}

impl SerializeWithDomainTupleClosureSharedFlag {
    #[inline]
    pub unsafe fn call_generic_kind(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_3, IRObject);
            VectorIRObject::push_back_move_move_3((*this).subs, {
                VariantOfImplGenericKind::serialize_corpus(
                    t.p(),
                    get_t_0_2::<VariantOfImplGenericKind, ElementOfImplSharedFlag, ElementOfImpl<Nullability>>(
                        (*this).domains,
                    ),
                    get_t_0_2::<VariantU32ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType>(
                        (*this).corpus,
                    ),
                );
                t.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                ElementOfImplSharedFlag::serialize_corpus(
                    t_2.p(),
                    get_t_1::<VariantOfImplGenericKind, ElementOfImplSharedFlag, ElementOfImpl<Nullability>>(
                        (*this).domains,
                    ),
                    *get_t_1::<VariantU32ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType>(
                        (*this).corpus,
                    ),
                );
                t_2.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                <ElementOfImpl<Nullability>>::serialize_corpus(
                    t_3.p(),
                    get_t_2_2::<VariantOfImplGenericKind, ElementOfImplSharedFlag, ElementOfImpl<Nullability>>(
                        (*this).domains,
                    ),
                    *get_t_2_2::<VariantU32ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType>(
                        (*this).corpus,
                    ),
                );
                t_3.live()
            });
        }
    }
}

impl SerializeWithDomainTupleClosureBoolArbitraryImplFunctionType {
    #[inline]
    pub unsafe fn call_function_type(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_3, IRObject);
            VectorIRObject::push_back_move_move_3((*this).subs, {
                VariantOfImplFunctionType::serialize_corpus(
                    t.p(),
                    get_t_0_2::<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>((*this).domains),
                    get_t_0_2::<VariantTupleVariantTupleVariantTupleListTuple, bool, VariantU32ElementOfImplCorpusType>(
                        (*this).corpus,
                    ),
                );
                t.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                DomainBaseBoolArbitraryImpl::serialize_corpus(
                    t_2.p(),
                    get_t_1::<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>((*this).domains)
                        as *const DomainBaseBoolArbitraryImpl,
                    *get_t_1::<VariantTupleVariantTupleVariantTupleListTuple, bool, VariantU32ElementOfImplCorpusType>(
                        (*this).corpus,
                    ),
                );
                t_2.live()
            });
            VectorIRObject::push_back_move_move_3((*this).subs, {
                OneOfImplU32::serialize_corpus(
                    t_3.p(),
                    get_t_2_2::<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>((*this).domains),
                    get_t_2_2::<VariantTupleVariantTupleVariantTupleListTuple, bool, VariantU32ElementOfImplCorpusType>(
                        (*this).corpus,
                    ),
                );
                t_3.live()
            });
        }
    }
}

pub type SerializeWithDomainTupleClosureValue = SerializeWithDomainTupleClosure<Domain<Value>, CopyableAny>;

pub type SerializeWithDomainTupleClosureOpKindThenSettleKind = SerializeWithDomainTupleClosure_2<
    ElementOfImpl<ThenSettleKind>,
    ElementOfImpl<OpKind>,
    ArbitraryImpl<u8>,
    ElementOfImplCorpusType,
    ElementOfImplCorpusType,
    u8,
>;

pub type SerializeWithDomainTupleClosureBoolArbitraryImplFunctionType = SerializeWithDomainTupleClosure_2<
    VariantOfImplFunctionType,
    ArbitraryImplBool,
    OneOfImplU32,
    VariantTupleVariantTupleVariantTupleListTuple,
    bool,
    VariantU32ElementOfImplCorpusType,
>;

pub type SerializeWithDomainTupleClosureFlagsU8 = SerializeWithDomainTupleClosure_2<
    InGrammarImpl,
    Domain<FlagsPropertyHandlerFlags>,
    Domain<VectorWasmType>,
    ASTNode,
>;

pub type SerializeWithDomainTupleClosureNumType =
    SerializeWithDomainTupleClosure<AggregateOfImplValueType, tuple<usize>>;

pub type SerializeWithDomainTupleClosureSimd128DomainSimd128DomainSimd128Domain = SerializeWithDomainTupleClosure_4<
    Domain<Simd128>,
    Domain<Simd128>,
    Domain<Simd128>,
    Domain<Simd128>,
    CopyableAny,
    CopyableAny,
    CopyableAny,
    CopyableAny,
>;

pub type SerializeWithDomainTupleClosureI32SetAssociativeContainerOfImpl =
    SerializeWithDomainTupleClosure_3<AssociativeContainerOfImplI32, AssociativeContainerOfImplI32, ListI32Allocator>;

pub type SerializeWithDomainTupleClosureI8 = SerializeWithDomainTupleClosure<InRangeImpl<i8>, i8>;

pub type SerializeWithDomainTupleClosureU8 =
    SerializeWithDomainTupleClosure_3<ElementOfImpl<DriverActionKind>, ArbitraryImpl<u8>, ElementOfImplCorpusType, u8>;

pub type SerializeWithDomainTupleClosureFuzzExtMulPairwiseTree = SerializeWithDomainTupleClosure_4<
    AggregateOfImplSimd128DomainSimd128Domain,
    Domain<FuzzExtMulPairwiseTree>,
    InRangeImpl<i32>,
    ArbitraryImplBool,
    TupleCopyableAnyCopyableAnyCopyableAny_2,
    CopyableAny,
    i32,
>;

pub type SerializeWithDomainTupleClosureValueDomain =
    SerializeWithDomainTupleClosure_3<ArbitraryImplString, Domain<Value>, basic_string<i8>, CopyableAny>;

pub type SerializeWithDomainTupleClosureBoolArbitraryImplConstructorOfClosure = SerializeWithDomainTupleClosure_3<
    OneOfImplConstructorOfClosure,
    ArbitraryImplBool,
    VariantElementOfImplCorpusTypeTupleTuple,
    bool,
>;

pub type SerializeWithDomainTupleClosureEdgeKind =
    SerializeWithDomainTupleClosure_3<ArbitraryImpl<u8>, ElementOfImpl<EdgeKind>, u8, ElementOfImplCorpusType>;

pub type SerializeWithDomainTupleClosureBoolElementOfImpl = SerializeWithDomainTupleClosure_3<
    SequenceContainerOfImplConstructorOfClosureSubType,
    ElementOfImpl<bool, VectorBoolAllocator>,
    ListVariant,
    ElementOfImplCorpusType,
>;

pub type SerializeWithDomainTupleClosureWasmOpcodeFuzzBinopOp = SerializeWithDomainTupleClosure_4<
    ElementOfImplWasmOpcode,
    ElementOfImplWasmOpcode,
    Domain<Simd128>,
    FilterImpl<VectorFuzzBinopOpAllocator>,
    ElementOfImplCorpusType,
    ElementOfImplCorpusType,
    CopyableAny,
    CopyableAny,
>;

pub type SerializeWithDomainTupleClosureSharedFlag = SerializeWithDomainTupleClosure_2<
    VariantOfImplGenericKind,
    ElementOfImplSharedFlag,
    ElementOfImpl<Nullability>,
    VariantU32ElementOfImplCorpusType,
    ElementOfImplCorpusType,
>;

pub type SerializeWithDomainTupleClosureOpKindWrapperKind = SerializeWithDomainTupleClosure_4<
    ElementOfImpl<WrapperKind>,
    ElementOfImpl<OpKind>,
    ElementOfImpl<OpKind>,
    ArbitraryImpl<u8>,
    ElementOfImplCorpusType,
    ElementOfImplCorpusType,
    ElementOfImplCorpusType,
    u8,
>;

pub type SerializeWithDomainTupleClosureI32 = SerializeWithDomainTupleClosure<InRangeImpl<i32>, i32>;

pub type SerializeWithDomainTupleClosureFlagsU16 = SerializeWithDomainTupleClosure_2<
    InGrammarImpl,
    Domain<FlagsPropertyHandlerFlags>,
    Domain<VectorU16Allocator>,
    ASTNode,
>;

pub type SerializeWithDomainTupleClosureValueType =
    SerializeWithDomainTupleClosure<ElementOfImpl<ValueType>, ElementOfImplCorpusType>;

pub type SerializeWithDomainTupleClosureSimd128ArrayAggregateOfImpl = SerializeWithDomainTupleClosure_4<
    ElementOfImplWasmOpcode,
    AggregateOfImplSimd128Domain,
    InRangeImpl<i32>,
    ArbitraryImplBool,
    ElementOfImplCorpusType,
    TupleCopyableAnyCopyableAny_2,
    i32,
>;

pub type SerializeWithDomainTupleClosureValType = SerializeWithDomainTupleClosure_3<
    SequenceContainerOfImplConstructorOfClosureValType,
    SequenceContainerOfImplConstructorOfClosureValType,
    ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
>;

pub type SerializeWithDomainTupleClosureI32InRangeImpl =
    SerializeWithDomainTupleClosure_2<InRangeImpl<i32>, InRangeImpl<i32>, MapImplI32, i32, i32, tuple<i32>>;

pub type SerializeWithDomainTupleClosureStringMap = SerializeWithDomainTupleClosure<
    AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringArbitraryImplStringPair>,
    ListString,
>;

pub type SerializeWithDomainTupleClosureStringBasicString =
    SerializeWithDomainTupleClosure<ArbitraryImplString, basic_string<i8>>;

pub type SerializeWithDomainTupleClosureFieldType = SerializeWithDomainTupleClosure<
    AggregateOfImplConstructorOfClosure,
    tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>,
>;

pub type SerializeWithDomainTupleClosureFloat32WasmOpcode =
    SerializeWithDomainTupleClosure_3<ElementOfImplWasmOpcode, Domain<Float32>, ElementOfImplCorpusType, CopyableAny>;

pub type SerializeWithDomainTupleClosureSimd128DomainSimd128 =
    SerializeWithDomainTupleClosure_3<Domain<Simd128>, Domain<Simd128>, CopyableAny>;

pub type SerializeWithDomainTupleClosureSimd128DomainSimd128DomainSimd128 = SerializeWithDomainTupleClosure_2<
    Domain<Simd128>,
    Domain<Simd128>,
    Domain<Simd128>,
    CopyableAny,
    CopyableAny,
    CopyableAny,
>;

pub type SerializeWithDomainTupleClosureU32 = SerializeWithDomainTupleClosure<ArbitraryImpl<u32>, u32>;

pub type SerializeWithDomainTupleClosureFn = SerializeWithDomainTupleClosure<MapImplValue, tuple<CopyableAny>>;

pub type SerializeWithDomainTupleClosureFloat32Float32 = SerializeWithDomainTupleClosure_2<
    ElementOfImplWasmOpcode,
    Domain<Float32>,
    Domain<Float32>,
    ElementOfImplCorpusType,
>;

pub type SerializeWithDomainTupleClosureSyntheticModuleKind = SerializeWithDomainTupleClosure_2<
    SequenceContainerOfImplSourceModuleSpec,
    SequenceContainerOfImplSyntheticModuleKind,
    SequenceContainerOfImplDriverActionSpec,
    ListU8TupleListTupleAllocator,
    ListElementOfImplCorpusTypeAllocator,
    ListElementOfImplCorpusTypeTupleAllocatorU8,
>;

pub type SerializeWithDomainTupleClosureI32Array =
    SerializeWithDomainTupleClosure<AggregateOfImplI32ArbitraryImplI32, array<i32, 4>>;

impl
    aggregate_of_impl::Call_4<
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
        (),
        (),
        (),
        (),
        (),
        (),
    > for SerializeWithDomainTupleClosureSimd128DomainSimd128DomainSimd128Domain
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        SerializeWithDomainTupleClosureSimd128DomainSimd128DomainSimd128Domain::call(this, i, i_2, i_3, i_4)
    }
}

impl
    aggregate_of_impl::Call_4<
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
        (),
        (),
        (),
        (),
        (),
        (),
    > for SerializeWithDomainTupleClosureFuzzExtMulPairwiseTree
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        SerializeWithDomainTupleClosureFuzzExtMulPairwiseTree::call(this, i, i_2, i_3, i_4)
    }
}

impl
    aggregate_of_impl::Call_4<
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
        (),
        (),
        (),
        (),
        (),
        (),
    > for SerializeWithDomainTupleClosureOpKindWrapperKind
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        SerializeWithDomainTupleClosureOpKindWrapperKind::call(this, i, i_2, i_3, i_4)
    }
}

impl
    aggregate_of_impl::Call_4<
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
        (),
        (),
        (),
        (),
        (),
        (),
    > for SerializeWithDomainTupleClosureSimd128ArrayAggregateOfImpl
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        SerializeWithDomainTupleClosureSimd128ArrayAggregateOfImpl::call(this, i, i_2, i_3, i_4)
    }
}

impl
    aggregate_of_impl::Call_4<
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
        (),
        (),
        (),
        (),
        (),
        (),
    > for SerializeWithDomainTupleClosureWasmOpcodeFuzzBinopOp
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        SerializeWithDomainTupleClosureWasmOpcodeFuzzBinopOp::call(this, i, i_2, i_3, i_4)
    }
}

impl Call_15 for SerializeWithDomainTupleClosureWasmOpcodeSimd128 {
    #[inline(always)]
    unsafe fn call(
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
        SerializeWithDomainTupleClosureWasmOpcodeSimd128::call(
            this, i, i_2, i_3, i_4, i_5, i_6, i_7, i_8, i_9, i_10, i_11, i_12,
        )
    }
}

impl Call_14 for SerializeWithDomainTupleClosureWasmOpcodeWasmOpcode {
    #[inline(always)]
    unsafe fn call(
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
        SerializeWithDomainTupleClosureWasmOpcodeWasmOpcode::call(this, i, i_2, i_3, i_4, i_5, i_6, i_7, i_8, i_9)
    }
}

impl map_impl::Call for SerializeWithDomainTupleClosureWasmOpcodeU8 {
    #[inline(always)]
    unsafe fn call(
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
        SerializeWithDomainTupleClosureWasmOpcodeU8::call(
            this, i, i_2, i_3, i_4, i_5, i_6, i_7, i_8, i_9, i_10, i_11, i_12, i_13,
        )
    }
}

impl Call_10 for SerializeWithDomainTupleClosureDefaultExportKind {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
        i_5: integral_constant<usize>,
    ) {
        SerializeWithDomainTupleClosureDefaultExportKind::call(this, i, i_2, i_3, i_4, i_5)
    }
}

/// Parse a corpus given a tuple of domains, skipping the first `skip` subs.
pub unsafe fn parse_with_domain_tuple_tuple_3<T: Copy, Domain0: Copy>(
    ret: *mut optional_2<tuple<T>, __optional_move_base<tuple<T>, __optional_destruct_base<tuple<T>>>>,
    domains: *const tuple<Domain0>,
    obj: *const IRObject,
    mut skip: i32,
) where
    tuple<T>: rt::Destroy,
    optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>: rt::Destroy,
    T: modules_fuzztest::New<*mut T, false, (), (), (), false>,
    Domain0: ParseCorpus<T, __optional_move_base<T, __optional_destruct_base<T>>, (), ()>,
{
    let mut subs = IRObject::subs(obj);
    if !optional::<Span<IRObject>>::to_bool_2(&raw const subs)
        || (*optional::<Span<IRObject>>::arrow_mut(&raw mut subs)).size() != 1usize.wrapping_add(skip as usize)
    {
        *ret =
            optional_2::<tuple<T>, __optional_move_base<tuple<T>, __optional_destruct_base<tuple<T>>>>::from_nullopt_t(
                NULLOPT,
            );
        return;
    }
    apply_index_parse_with_domain_tuple_closure_1_4::<T, Domain0>(
        ret,
        ParseWithDomainTupleClosure::<Domain0> { domains, subs: &raw mut subs, skip: &raw mut skip },
    );
}

pub trait ParseWithDomainTuple<Domain0>: Sized {
    unsafe fn parse_with_domain_tuple(ret: Self, domains: *const tuple<Domain0>, obj: *const IRObject, skip: i32);
}

pub unsafe fn parse_with_domain_tuple_2<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    Domain0: Copy,
    Domain1: Copy,
    Domain2: Copy,
    Domain3: Copy,
>(
    ret: *mut optional_2<
        tuple_4<T, U, V, W>,
        __optional_move_base<tuple_4<T, U, V, W>, __optional_destruct_base<tuple_4<T, U, V, W>>>,
    >,
    domains: *const tuple_4<Domain0, Domain1, Domain2, Domain3>,
    obj: *const IRObject,
    mut skip: i32,
) where
    ParseWithDomainTupleClosure_4<Domain0, Domain1, Domain2, Domain3>: domain_core::Call_3<
            optional_2<
                tuple_4<T, U, V, W>,
                __optional_move_base<tuple_4<T, U, V, W>, __optional_destruct_base<tuple_4<T, U, V, W>>>,
            >,
        >,
{
    let mut subs = IRObject::subs(obj);
    if !optional::<Span<IRObject>>::to_bool_2(&raw const subs)
        || (*optional::<Span<IRObject>>::arrow_mut(&raw mut subs)).size() != 4usize.wrapping_add(skip as usize)
    {
        *ret = optional_2::<
            tuple_4<T, U, V, W>,
            __optional_move_base<tuple_4<T, U, V, W>, __optional_destruct_base<tuple_4<T, U, V, W>>>,
        >::from_nullopt_t(NULLOPT);
        return;
    }
    apply_index_4::<
        optional_2<
            tuple_4<T, U, V, W>,
            __optional_move_base<tuple_4<T, U, V, W>, __optional_destruct_base<tuple_4<T, U, V, W>>>,
        >,
        ParseWithDomainTupleClosure_4<Domain0, Domain1, Domain2, Domain3>,
    >(
        ret,
        ParseWithDomainTupleClosure_4::<Domain0, Domain1, Domain2, Domain3> {
            domains,
            subs: &raw mut subs,
            skip: &raw mut skip,
        },
    );
}

pub unsafe fn parse_with_domain_tuple_tuple<T: Copy, U: Copy, V: Copy, Domain0: Copy, Domain1: Copy, Domain2: Copy>(
    ret: *mut optional_2<
        tuple_3<T, U, V>,
        __optional_move_base<tuple_3<T, U, V>, __optional_destruct_base<tuple_3<T, U, V>>>,
    >,
    domains: *const tuple_3<Domain0, Domain1, Domain2>,
    obj: *const IRObject,
    mut skip: i32,
) where
    ParseWithDomainTupleClosure_3<Domain0, Domain1, Domain2>: domain_core::Call_2<
            optional_2<
                tuple_3<T, U, V>,
                __optional_move_base<tuple_3<T, U, V>, __optional_destruct_base<tuple_3<T, U, V>>>,
            >,
            (),
        >,
{
    let mut subs = IRObject::subs(obj);
    if !optional::<Span<IRObject>>::to_bool_2(&raw const subs)
        || (*optional::<Span<IRObject>>::arrow_mut(&raw mut subs)).size() != 3usize.wrapping_add(skip as usize)
    {
        *ret = optional_2::<
            tuple_3<T, U, V>,
            __optional_move_base<tuple_3<T, U, V>, __optional_destruct_base<tuple_3<T, U, V>>>,
        >::from_nullopt_t(NULLOPT);
        return;
    }
    apply_index_3::<
        optional_2<
            tuple_3<T, U, V>,
            __optional_move_base<tuple_3<T, U, V>, __optional_destruct_base<tuple_3<T, U, V>>>,
        >,
        ParseWithDomainTupleClosure_3<Domain0, Domain1, Domain2>,
        (),
    >(
        ret,
        ParseWithDomainTupleClosure_3::<Domain0, Domain1, Domain2> {
            domains,
            subs: &raw mut subs,
            skip: &raw mut skip,
        },
    );
}

pub unsafe fn parse_with_domain_tuple_ir_object<T: Copy, U: Copy, Domain0: Copy, Domain1: Copy, V: Copy, W: Copy>(
    ret: *mut optional_2<tuple_2<T, U>, __optional_move_base<tuple_2<T, U>, __optional_destruct_base<tuple_2<T, U>>>>,
    domains: *const tuple_2<Domain0, Domain1>,
    obj: *const IRObject,
    mut skip: i32,
) where
    ParseWithDomainTupleClosure_2<Domain0, Domain1>: domain_core::Call<
            optional_2<tuple_2<T, U>, __optional_move_base<tuple_2<T, U>, __optional_destruct_base<tuple_2<T, U>>>>,
            V,
            W,
        >,
{
    let mut subs = IRObject::subs(obj);
    if !optional::<Span<IRObject>>::to_bool_2(&raw const subs)
        || (*optional::<Span<IRObject>>::arrow_mut(&raw mut subs)).size() != 2usize.wrapping_add(skip as usize)
    {
        *ret = optional_2::<tuple_2<T, U>, __optional_move_base<tuple_2<T, U>, __optional_destruct_base<tuple_2<T, U>>>>::from_nullopt_t(NULLOPT);
        return;
    }
    apply_index_2_2::<
        optional_2<tuple_2<T, U>, __optional_move_base<tuple_2<T, U>, __optional_destruct_base<tuple_2<T, U>>>>,
        ParseWithDomainTupleClosure_2<Domain0, Domain1>,
        V,
        W,
        W,
    >(ret, ParseWithDomainTupleClosure_2::<Domain0, Domain1> { domains, subs: &raw mut subs, skip: &raw mut skip });
}

pub unsafe fn parse_with_domain_tuple_tuple_4<Domain0: Copy, T: Copy>(
    domains: *const tuple<Domain0>,
    obj: *const IRObject,
    mut skip: i32,
) -> optional_2<tuple<T>, OptionalMoveBaseTrue<tuple<T>, __optional_copy_base<tuple<T>>>>
where
    Domain0: ParseCorpus_2<optional<T>>,
{
    let mut subs = IRObject::subs(obj);
    if !optional::<Span<IRObject>>::to_bool_2(&raw const subs)
        || (*optional::<Span<IRObject>>::arrow_mut(&raw mut subs)).size() != 1usize.wrapping_add(skip as usize)
    {
        return optional_2::<tuple<T>, OptionalMoveBaseTrue<tuple<T>, __optional_copy_base<tuple<T>>>>::from_nullopt_t(
            NULLOPT,
        );
    }
    apply_index_parse_with_domain_tuple_closure_1_3::<Domain0, T>(ParseWithDomainTupleClosure::<Domain0> {
        domains,
        subs: &raw mut subs,
        skip: &raw mut skip,
    })
}

pub unsafe fn parse_with_domain_tuple_module_graph_spec(
    ret: *mut OptionalU8TupleListTupleListTupleTuple,
    domains: *const tuple<AggregateOfImplSourceModuleSpec>,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::subs(obj);
    if !optional::<Span<IRObject>>::to_bool_2(&raw const subs)
        || (*optional::<Span<IRObject>>::arrow_mut(&raw mut subs)).size() != 1usize.wrapping_add(skip as usize)
    {
        *ret = OptionalU8TupleListTupleListTupleTuple::from_nullopt_t(NULLOPT);
        return;
    }
    apply_index_parse_with_domain_tuple_closure_1_6(
        ret,
        ParseWithDomainTupleClosure::<AggregateOfImplSourceModuleSpec> {
            domains,
            subs: &raw mut subs,
            skip: &raw mut skip,
        },
    );
}

pub unsafe fn parse_with_domain_tuple_tuple_5<Domain0: Copy, T: Copy, U: Copy>(
    domains: *const tuple<Domain0>,
    obj: *const IRObject,
    mut skip: i32,
) -> optional_2<tuple<T>, OptionalMoveBaseTrue<tuple<T>, __optional_copy_base<tuple<T>>>>
where
    ParseWithDomainTupleClosureUsize_2<Domain0>: Call<U, T>,
    Domain0: ParseCorpus_2<U>,
{
    let mut subs = IRObject::subs(obj);
    if !optional::<Span<IRObject>>::to_bool_2(&raw const subs)
        || (*optional::<Span<IRObject>>::arrow_mut(&raw mut subs)).size() != 1usize.wrapping_add(skip as usize)
    {
        return optional_2::<tuple<T>, OptionalMoveBaseTrue<tuple<T>, __optional_copy_base<tuple<T>>>>::from_nullopt_t(
            NULLOPT,
        );
    }
    apply_index_1::<
        ParseWithDomainTupleClosure<Domain0>,
        optional_2<tuple<T>, OptionalMoveBaseTrue<tuple<T>, __optional_copy_base<tuple<T>>>>,
        U,
        (),
    >(ParseWithDomainTupleClosure::<Domain0> { domains, subs: &raw mut subs, skip: &raw mut skip })
}

pub unsafe fn parse_with_domain_tuple_num_type(
    domains: *const tuple<AggregateOfImplValueType>,
    obj: *const IRObject,
    mut skip: i32,
) -> OptionalElementOfImplCorpusTypeTupleTuple {
    let mut subs = IRObject::subs(obj);
    if !optional::<Span<IRObject>>::to_bool_2(&raw const subs)
        || (*optional::<Span<IRObject>>::arrow_mut(&raw mut subs)).size() != 1usize.wrapping_add(skip as usize)
    {
        return OptionalElementOfImplCorpusTypeTupleTuple::from_nullopt_t(NULLOPT);
    }
    apply_index_parse_with_domain_tuple_closure_1_5(ParseWithDomainTupleClosure::<AggregateOfImplValueType> {
        domains,
        subs: &raw mut subs,
        skip: &raw mut skip,
    })
}

pub unsafe fn parse_with_domain_tuple_tuple_6<Domain0: Copy, T: Copy, U: Copy>(
    domains: *const tuple<Domain0>,
    obj: *const IRObject,
    mut skip: i32,
) -> optional_2<tuple<T>, OptionalMoveBaseTrue<tuple<T>, __optional_copy_base<tuple<T>>>>
where
    IRObject: ToCorpus<T>,
{
    let mut subs = IRObject::subs(obj);
    if !optional::<Span<IRObject>>::to_bool_2(&raw const subs)
        || (*optional::<Span<IRObject>>::arrow_mut(&raw mut subs)).size() != 1usize.wrapping_add(skip as usize)
    {
        return optional_2::<tuple<T>, OptionalMoveBaseTrue<tuple<T>, __optional_copy_base<tuple<T>>>>::from_nullopt_t(
            NULLOPT,
        );
    }
    apply_index_parse_with_domain_tuple_closure_1::<Domain0, T, U>(ParseWithDomainTupleClosure::<Domain0> {
        domains,
        subs: &raw mut subs,
        skip: &raw mut skip,
    })
}

pub unsafe fn parse_with_domain_tuple_tuple_7<T: Copy, Domain0: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    ret: *mut optional_2<tuple<T>, __optional_move_base<tuple<T>, __optional_destruct_base<tuple<T>>>>,
    domains: *const tuple<Domain0>,
    obj: *const IRObject,
    mut skip: i32,
) where
    tuple<T>: rt::Destroy + ConstructCopy<*mut tuple<T>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>: rt::Destroy,
    T: ConstructCopy<*mut T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    ContainerOfImplBase<SequenceContainerOfImpl<U, V, T, W, X>, U, V, T, W, X>: container_of_impl::ParseCorpus<T>,
{
    let mut subs = IRObject::subs(obj);
    if !optional::<Span<IRObject>>::to_bool_2(&raw const subs)
        || (*optional::<Span<IRObject>>::arrow_mut(&raw mut subs)).size() != 1usize.wrapping_add(skip as usize)
    {
        *ret =
            optional_2::<tuple<T>, __optional_move_base<tuple<T>, __optional_destruct_base<tuple<T>>>>::from_nullopt_t(
                NULLOPT,
            );
        return;
    }
    apply_index_parse_with_domain_tuple_closure_1_2::<T, Domain0, U, V, W, X>(
        ret,
        ParseWithDomainTupleClosure::<Domain0> { domains, subs: &raw mut subs, skip: &raw mut skip },
    );
}

pub unsafe fn parse_with_domain_tuple_edge_kind(
    domains: *const TupleEdgeKind,
    obj: *const IRObject,
    mut skip: i32,
) -> OptionalU8Tuple {
    let mut subs = IRObject::subs(obj);
    if !optional::<Span<IRObject>>::to_bool_2(&raw const subs)
        || (*optional::<Span<IRObject>>::arrow_mut(&raw mut subs)).size() != 2usize.wrapping_add(skip as usize)
    {
        return OptionalU8Tuple::from_nullopt_t(NULLOPT);
    }
    apply_index_parse_with_domain_tuple_closure_2(ParseWithDomainTupleClosureU8 {
        domains,
        subs: &raw mut subs,
        skip: &raw mut skip,
    })
}

pub unsafe fn parse_with_domain_tuple<T: Copy, Domain0: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    ret: *mut optional_2<tuple<T>, __optional_move_base<tuple<T>, __optional_destruct_base<tuple<T>>>>,
    domains: *const tuple<Domain0>,
    obj: *const IRObject,
    mut skip: i32,
) where
    tuple<T>: rt::Destroy + ConstructCopy<*mut tuple<T>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    T: rt::Destroy
        + ConstructCopy<*mut T, 0, (), (), (), (), (), (), (), (), (), (), 0>
        + Construct
        + Insert<W>
        + End<W>,
    optional_2<W, X>: rt::Destroy + ToBool + Deref<W>,
    optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>: rt::Destroy,
    V: ParseCorpus<W, X, (), ()>,
{
    let mut subs = IRObject::subs(obj);
    if !optional::<Span<IRObject>>::to_bool_2(&raw const subs)
        || (*optional::<Span<IRObject>>::arrow_mut(&raw mut subs)).size() != 1usize.wrapping_add(skip as usize)
    {
        *ret =
            optional_2::<tuple<T>, __optional_move_base<tuple<T>, __optional_destruct_base<tuple<T>>>>::from_nullopt_t(
                NULLOPT,
            );
        return;
    }
    apply_index_1_2::<
        optional_2<tuple<T>, __optional_move_base<tuple<T>, __optional_destruct_base<tuple<T>>>>,
        ParseWithDomainTupleClosure<Domain0>,
        U,
        V,
        W,
        X,
    >(ret, ParseWithDomainTupleClosure::<Domain0> { domains, subs: &raw mut subs, skip: &raw mut skip });
}

pub unsafe fn parse_with_domain_tuple_arbitrary_impl<Domain0: Copy, Domain1: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    domains: *const tuple_2<Domain0, Domain1>,
    obj: *const IRObject,
    mut skip: i32,
) -> optional_2<tuple_2<T, U>, OptionalMoveBaseTrue<tuple_2<T, U>, __optional_copy_base<tuple_2<T, U>>>>
where
    ParseWithDomainTupleClosure0<Domain0, Domain1>: Call_2<V, U, T, optional<U>>,
    Domain0: ParseCorpus_2<V>,
    IRObject: ToCorpus<U>,
{
    let mut subs = IRObject::subs(obj);
    if !optional::<Span<IRObject>>::to_bool_2(&raw const subs)
        || (*optional::<Span<IRObject>>::arrow_mut(&raw mut subs)).size() != 2usize.wrapping_add(skip as usize)
    {
        return optional_2::<tuple_2<T, U>, OptionalMoveBaseTrue<tuple_2<T, U>, __optional_copy_base<tuple_2<T, U>>>>::from_nullopt_t(NULLOPT);
    }
    apply_index_2_3::<
        ParseWithDomainTupleClosure_2<Domain0, Domain1>,
        optional_2<tuple_2<T, U>, OptionalMoveBaseTrue<tuple_2<T, U>, __optional_copy_base<tuple_2<T, U>>>>,
        V,
        W,
    >(ParseWithDomainTupleClosure_2::<Domain0, Domain1> { domains, subs: &raw mut subs, skip: &raw mut skip })
}

pub unsafe fn parse_with_domain_tuple_tuple_2<Domain0: Copy, Domain1: Copy, Domain2: Copy, T: Copy, U: Copy, V: Copy>(
    domains: *const tuple_3<Domain0, Domain1, Domain2>,
    obj: *const IRObject,
    mut skip: i32,
) -> optional_2<tuple_3<T, U, V>, OptionalMoveBaseTrue<tuple_3<T, U, V>, __optional_copy_base<tuple_3<T, U, V>>>>
where
    ParseWithDomainTupleClosure_3<Domain0, Domain1, Domain2>: aggregate_of_impl::Call_2<
            optional_2<
                tuple_3<T, U, V>,
                OptionalMoveBaseTrue<tuple_3<T, U, V>, __optional_copy_base<tuple_3<T, U, V>>>,
            >,
        >,
{
    let mut subs = IRObject::subs(obj);
    if !optional::<Span<IRObject>>::to_bool_2(&raw const subs)
        || (*optional::<Span<IRObject>>::arrow_mut(&raw mut subs)).size() != 3usize.wrapping_add(skip as usize)
    {
        return optional_2::<
            tuple_3<T, U, V>,
            OptionalMoveBaseTrue<tuple_3<T, U, V>, __optional_copy_base<tuple_3<T, U, V>>>,
        >::from_nullopt_t(NULLOPT);
    }
    apply_index_3_2::<
        ParseWithDomainTupleClosure_3<Domain0, Domain1, Domain2>,
        optional_2<tuple_3<T, U, V>, OptionalMoveBaseTrue<tuple_3<T, U, V>, __optional_copy_base<tuple_3<T, U, V>>>>,
    >(ParseWithDomainTupleClosure_3::<Domain0, Domain1, Domain2> {
        domains,
        subs: &raw mut subs,
        skip: &raw mut skip,
    })
}

pub unsafe fn parse_with_domain_tuple_op_kind(
    domains: *const TupleOpKindElementOfImplWrapperKind,
    obj: *const IRObject,
    mut skip: i32,
) -> optional_2<
    TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2,
    OptionalMoveBaseElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType,
> {
    let mut subs = IRObject::subs(obj);
    if !optional::<Span<IRObject>>::to_bool_2(&raw const subs)
        || (*optional::<Span<IRObject>>::arrow_mut(&raw mut subs)).size() != 4usize.wrapping_add(skip as usize)
    {
        return optional_2::<
            TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2,
            OptionalMoveBaseElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType,
        >::from_nullopt_t(NULLOPT);
    }
    apply_index_4_2::<
        ParseWithDomainTupleClosureOpKind,
        optional_2<
            TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2,
            OptionalMoveBaseElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType,
        >,
    >(ParseWithDomainTupleClosureOpKind { domains, subs: &raw mut subs, skip: &raw mut skip })
}

pub unsafe fn parse_with_domain_tuple_float32(
    ret: *mut optional_2<
        TupleCopyableAnyElementOfImplCorpusType_2,
        OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny,
    >,
    domains: *const TupleFloat32DomainFloat32,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::subs(obj);
    if !optional::<Span<IRObject>>::to_bool_2(&raw const subs)
        || (*optional::<Span<IRObject>>::arrow_mut(&raw mut subs)).size() != 3usize.wrapping_add(skip as usize)
    {
        *ret = optional_2::<
            TupleCopyableAnyElementOfImplCorpusType_2,
            OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny,
        >::from_nullopt_t(NULLOPT);
        return;
    }
    apply_index_parse_with_domain_tuple_closure_3(
        ret,
        ParseWithDomainTupleClosureFloat32 { domains, subs: &raw mut subs, skip: &raw mut skip },
    );
}

pub unsafe fn parse_with_domain_tuple_wasm_opcode_simd128(
    ret: *mut optional_2<
        TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
        OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAnyTuple,
    >,
    domains: *const TupleWasmOpcodeElementOfImplSimd128,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::subs(obj);
    if !optional::<Span<IRObject>>::to_bool_2(&raw const subs)
        || (*optional::<Span<IRObject>>::arrow_mut(&raw mut subs)).size() != 12usize.wrapping_add(skip as usize)
    {
        optional_2::<
            TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
            OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAnyTuple,
        >::construct_from_nullopt_t(ret, NULLOPT);
        return;
    }
    apply_index_12_3::<
        optional_2<
            TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
            OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAnyTuple,
        >,
        ParseWithDomainTupleClosureU8ArrayAggregateOfImpl,
    >(ret, ParseWithDomainTupleClosureU8ArrayAggregateOfImpl { domains, subs: &raw mut subs, skip: &raw mut skip });
}

pub unsafe fn parse_with_domain_tuple_wasm_opcode_wasm_opcode(
    ret: *mut optional_2<
        TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
        OptionalMoveBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType_2,
    >,
    domains: *const TupleWasmOpcodeElementOfImplWasmOpcode,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::subs(obj);
    if !optional::<Span<IRObject>>::to_bool_2(&raw const subs)
        || (*optional::<Span<IRObject>>::arrow_mut(&raw mut subs)).size() != 9usize.wrapping_add(skip as usize)
    {
        *ret = optional_2::<
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
            OptionalMoveBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType_2,
        >::from_nullopt_t(NULLOPT);
        return;
    }
    apply_index_9_3::<
        optional_2<
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
            OptionalMoveBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType_2,
        >,
        ParseWithDomainTupleClosureI32,
    >(ret, ParseWithDomainTupleClosureI32 { domains, subs: &raw mut subs, skip: &raw mut skip });
}

pub unsafe fn parse_with_domain_tuple_wasm_opcode_u8(
    domains: *const TupleWasmOpcodeElementOfImplU8,
    obj: *const IRObject,
    mut skip: i32,
) -> optional_2<TupleElementOfImplCorpusTypeU8U8, OptionalMoveBaseElementOfImplCorpusTypeTupleU8U8> {
    let mut subs = IRObject::subs(obj);
    if !optional::<Span<IRObject>>::to_bool_2(&raw const subs)
        || (*optional::<Span<IRObject>>::arrow_mut(&raw mut subs)).size() != 13usize.wrapping_add(skip as usize)
    {
        return optional_2::<TupleElementOfImplCorpusTypeU8U8, OptionalMoveBaseElementOfImplCorpusTypeTupleU8U8>::from_nullopt_t(NULLOPT);
    }
    apply_index_13_2::<
        ParseWithDomainTupleClosureWasmOpcodeElementOfImplWasmOpcode,
        optional_2<TupleElementOfImplCorpusTypeU8U8, OptionalMoveBaseElementOfImplCorpusTypeTupleU8U8>,
    >(ParseWithDomainTupleClosureWasmOpcodeElementOfImplWasmOpcode {
        domains,
        subs: &raw mut subs,
        skip: &raw mut skip,
    })
}

pub unsafe fn parse_with_domain_tuple_default_export_kind(
    ret: *mut optional_2<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8, OptionalMoveBaseU8TupleListTuple>,
    domains: *const TupleDefaultExportKindElementOfImpl,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::subs(obj);
    if !optional::<Span<IRObject>>::to_bool_2(&raw const subs)
        || (*optional::<Span<IRObject>>::arrow_mut(&raw mut subs)).size() != 5usize.wrapping_add(skip as usize)
    {
        *ret = optional_2::<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8, OptionalMoveBaseU8TupleListTuple>::from_nullopt_t(NULLOPT);
        return;
    }
    apply_index_5_2::<
        optional_2<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8, OptionalMoveBaseU8TupleListTuple>,
        ParseWithDomainTupleClosureEdgeSpecVector,
    >(ret, ParseWithDomainTupleClosureEdgeSpecVector { domains, subs: &raw mut subs, skip: &raw mut skip });
}

impl ParseWithDomainTuple<Domain<Value>> for *mut OptionalCopyableAnyTuple {
    #[inline(always)]
    unsafe fn parse_with_domain_tuple(
        ret: Self,
        domains: *const tuple<Domain<Value>>,
        obj: *const IRObject,
        skip: i32,
    ) {
        parse_with_domain_tuple_tuple_3::<CopyableAny, Domain<Value>>(ret, domains, obj, skip)
    }
}

impl ParseWithDomainTuple<MapImplValue> for *mut OptionalCopyableAnyTupleTuple {
    #[inline(always)]
    unsafe fn parse_with_domain_tuple(ret: Self, domains: *const tuple<MapImplValue>, obj: *const IRObject, skip: i32) {
        parse_with_domain_tuple_tuple_3::<tuple<CopyableAny>, MapImplValue>(ret, domains, obj, skip)
    }
}

impl ParseWithDomainTuple<AggregateOfImplSourceModuleSpec> for *mut OptionalU8TupleListTupleListTupleTuple {
    #[inline(always)]
    unsafe fn parse_with_domain_tuple(
        ret: Self,
        domains: *const tuple<AggregateOfImplSourceModuleSpec>,
        obj: *const IRObject,
        skip: i32,
    ) {
        parse_with_domain_tuple_module_graph_spec(ret, domains, obj, skip)
    }
}

impl ParseWithDomainTuple<ArbitraryImplString> for *mut OptionalStringTuple {
    #[inline(always)]
    unsafe fn parse_with_domain_tuple(
        ret: Self,
        domains: *const tuple<ArbitraryImplString>,
        obj: *const IRObject,
        skip: i32,
    ) {
        parse_with_domain_tuple_tuple_7::<
            basic_string<i8>,
            ArbitraryImplString,
            basic_string<i8>,
            ArbitraryImpl<i8>,
            ContainerDictionary<basic_string<i8>>,
            OptionalStringDictionaryEntry,
        >(ret, domains, obj, skip)
    }
}

impl ParseWithDomainTuple<SequenceContainerOfImplFieldType> for *mut OptionalTupleVariantTupleVariantTupleListTuple {
    #[inline(always)]
    unsafe fn parse_with_domain_tuple(
        ret: Self,
        domains: *const tuple<SequenceContainerOfImplFieldType>,
        obj: *const IRObject,
        skip: i32,
    ) {
        parse_with_domain_tuple_tuple_7::<
            ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator,
            SequenceContainerOfImplFieldType,
            VectorFieldTypeAllocator,
            AggregateOfImplConstructorOfClosure,
            bool,
            optional<bool>,
        >(ret, domains, obj, skip)
    }
}

impl ParseWithDomainTuple<AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringArbitraryImplStringPair>>
    for *mut OptionalStringTupleListTuple
{
    #[inline(always)]
    unsafe fn parse_with_domain_tuple(ret: Self, domains: *const TupleString_2, obj: *const IRObject, skip: i32) {
        parse_with_domain_tuple::<
            ListString,
            AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringArbitraryImplStringPair>,
            MapValueString,
            AggregateOfImplStringArbitraryImplStringPair,
            TupleCopyableAnyStringBasicString,
            OptionalMoveBaseStringTupleCopyableAny,
        >(ret, domains, obj, skip)
    }
}

impl<T: Copy> ParseWithDomainTuple<SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, ListCopyableAny>>
    for *mut OptionalCopyableAnyListTuple
where
    Domain<T>: ParseCorpus<CopyableAny, OptionalMoveBaseCopyableAny, (), ()>,
{
    #[inline(always)]
    unsafe fn parse_with_domain_tuple(
        ret: Self,
        domains: *const tuple<SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, ListCopyableAny>>,
        obj: *const IRObject,
        skip: i32,
    ) {
        parse_with_domain_tuple::<
            ListCopyableAny,
            SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, ListCopyableAny>,
            vector<T, allocator<T>>,
            Domain<T>,
            CopyableAny,
            OptionalMoveBaseCopyableAny,
        >(ret, domains, obj, skip)
    }
}

impl ParseWithDomainTuple<SequenceContainerOfImplRecursionGroup> for *mut OptionalVariant {
    #[inline(always)]
    unsafe fn parse_with_domain_tuple(
        ret: Self,
        domains: *const tuple<SequenceContainerOfImplRecursionGroup>,
        obj: *const IRObject,
        skip: i32,
    ) {
        parse_with_domain_tuple::<
            ListTuple,
            SequenceContainerOfImplRecursionGroup,
            VectorRecursionGroupAllocator,
            OneOfImplRecursionGroup,
            VariantTupleListTupleVariantTupleListTuple,
            OptionalMoveBaseList,
        >(ret, domains, obj, skip)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTupleClosure<Domain0> {
    pub domains: *const tuple<Domain0>,
    pub subs: *mut optional<Span<IRObject>>,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTupleClosure_3<Domain0, Domain1, Domain2> {
    pub domains: *const tuple_3<Domain0, Domain1, Domain2>,
    pub subs: *mut optional<Span<IRObject>>,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTupleClosure_4<Domain0, Domain1, Domain2, Domain3> {
    pub domains: *const tuple_4<Domain0, Domain1, Domain2, Domain3>,
    pub subs: *mut optional<Span<IRObject>>,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTupleClosure_2<Domain0, Domain1> {
    pub domains: *const tuple_2<Domain0, Domain1>,
    pub subs: *mut optional<Span<IRObject>>,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTupleClosureU8ArrayAggregateOfImpl {
    pub domains: *const TupleWasmOpcodeElementOfImplSimd128,
    pub subs: *mut optional<Span<IRObject>>,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTupleClosureI32 {
    pub domains: *const TupleWasmOpcodeElementOfImplWasmOpcode,
    pub subs: *mut optional<Span<IRObject>>,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTupleClosureWasmOpcodeElementOfImplWasmOpcode {
    pub domains: *const TupleWasmOpcodeElementOfImplU8,
    pub subs: *mut optional<Span<IRObject>>,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTupleClosureEdgeSpecVector {
    pub domains: *const TupleDefaultExportKindElementOfImpl,
    pub subs: *mut optional<Span<IRObject>>,
    pub skip: *mut i32,
}

impl<Domain0: Copy> ParseWithDomainTupleClosure<Domain0> {
    #[inline]
    pub unsafe fn call_usize<T: Copy>(
        ret: *mut optional_2<tuple<T>, __optional_move_base<tuple<T>, __optional_destruct_base<tuple<T>>>>,
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        tuple<T>: rt::Destroy,
        optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>: rt::Destroy,
        T: modules_fuzztest::New<*mut T, false, (), (), (), false>,
        Domain0: ParseCorpus<T, __optional_move_base<T, __optional_destruct_base<T>>, (), ()>,
    {
        {
            rt::temp!(t, optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>);
            ParseWithDomainTupleClosureUsize_2::<Domain0>::call_optional::<T>(
                ret,
                &ParseWithDomainTupleClosureUsize_2::<Domain0> { _empty: 0, _of: std::marker::PhantomData },
                {
                    <Domain0 as ParseCorpus<T, __optional_move_base<T, __optional_destruct_base<T>>, (), ()>>::parse_corpus(t.p(), get_t::<Domain0>((*this).domains), (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)));
                    t.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn call_usize_2<T: Copy>(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> optional_2<tuple<T>, OptionalMoveBaseTrue<tuple<T>, __optional_copy_base<tuple<T>>>>
    where
        Domain0: ParseCorpus_2<optional<T>>,
    {
        ParseWithDomainTupleClosureUsize_2::<Domain0>::call_optional_2::<T>(
            &ParseWithDomainTupleClosureUsize_2::<Domain0> { _empty: 0, _of: std::marker::PhantomData },
            <Domain0 as ParseCorpus_2<optional<T>>>::parse_corpus(
                get_t::<Domain0>((*this).domains),
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }

    #[inline]
    pub unsafe fn call_usize_3<T: Copy, U: Copy>(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> optional_2<tuple<T>, OptionalMoveBaseTrue<tuple<T>, __optional_copy_base<tuple<T>>>>
    where
        ParseWithDomainTupleClosureUsize_2<Domain0>: Call<U, T>,
        Domain0: ParseCorpus_2<U>,
    {
        <ParseWithDomainTupleClosureUsize_2<Domain0> as Call<U, T>>::call(
            &ParseWithDomainTupleClosureUsize_2::<Domain0> { _empty: 0, _of: std::marker::PhantomData },
            <Domain0 as ParseCorpus_2<U>>::parse_corpus(
                get_t::<Domain0>((*this).domains),
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }

    #[inline]
    pub unsafe fn call<T: Copy, U: Copy>(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> optional_2<tuple<T>, OptionalMoveBaseTrue<tuple<T>, __optional_copy_base<tuple<T>>>>
    where
        IRObject: ToCorpus<T>,
    {
        ParseWithDomainTupleClosureUsize_2::<Domain0>::call::<T>(
            &ParseWithDomainTupleClosureUsize_2::<Domain0> { _empty: 0, _of: std::marker::PhantomData },
            DomainBase::<Domain0, T, T, U, U>::parse_corpus(
                get_t::<Domain0>((*this).domains) as *const DomainBase<Domain0, T, T, U, U>,
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }

    #[inline]
    pub unsafe fn call_usize_4<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        ret: *mut optional_2<tuple<T>, __optional_move_base<tuple<T>, __optional_destruct_base<tuple<T>>>>,
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        tuple<T>: rt::Destroy + ConstructCopy<*mut tuple<T>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>: rt::Destroy,
        T: ConstructCopy<*mut T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        ContainerOfImplBase<SequenceContainerOfImpl<U, V, T, W, X>, U, V, T, W, X>: container_of_impl::ParseCorpus<T>,
    {
        {
            rt::temp!(t, optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>);
            ParseWithDomainTupleClosureUsize_2::<Domain0>::call_optional_3::<T>(
                ret,
                &ParseWithDomainTupleClosureUsize_2::<Domain0> { _empty: 0, _of: std::marker::PhantomData },
                {
                    <ContainerOfImplBase<SequenceContainerOfImpl<U, V, T, W, X>, U, V, T, W, X> as container_of_impl::ParseCorpus<T>>::parse_corpus(t.p(), get_t::<Domain0>((*this).domains) as *const ContainerOfImplBase<SequenceContainerOfImpl<U, V, T, W, X>, U, V, T, W, X>, (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)));
                    t.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn call_usize_5<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        ret: *mut optional_2<tuple<T>, __optional_move_base<tuple<T>, __optional_destruct_base<tuple<T>>>>,
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        tuple<T>: rt::Destroy + ConstructCopy<*mut tuple<T>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        T: rt::Destroy
            + ConstructCopy<*mut T, 0, (), (), (), (), (), (), (), (), (), (), 0>
            + Construct
            + Insert<W>
            + End<W>,
        optional_2<W, X>: rt::Destroy + ToBool + Deref<W>,
        optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>: rt::Destroy,
        V: ParseCorpus<W, X, (), ()>,
    {
        {
            rt::temp!(t, optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>);
            ParseWithDomainTupleClosureUsize_2::<Domain0>::call_optional_3::<T>(
                ret,
                &ParseWithDomainTupleClosureUsize_2::<Domain0> { _empty: 0, _of: std::marker::PhantomData },
                {
                    <ContainerOfImplBase<Domain0, U, V, T>>::parse_corpus_ir_object::<W, X>(
                        t.p(),
                        get_t::<Domain0>((*this).domains) as *const ContainerOfImplBase<Domain0, U, V, T>,
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                    );
                    t.live()
                },
            );
        }
    }
}

impl ParseWithDomainTupleClosureSimd128Simd128Domain {
    #[inline]
    pub unsafe fn call(
        ret: *mut optional_2<
            TupleCopyableAnyCopyableAnyCopyableAny_2,
            OptionalMoveBaseCopyableAnyTupleCopyableAnyCopyableAny,
        >,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, optional_2<CopyableAny, OptionalMoveBaseCopyableAny>);
            rt::temp!(t_2, optional_2<CopyableAny, OptionalMoveBaseCopyableAny>);
            rt::temp!(t_3, optional_2<CopyableAny, OptionalMoveBaseCopyableAny>);
            rt::temp!(t_4, optional_2<CopyableAny, OptionalMoveBaseCopyableAny>);
            ParseWithDomainTupleClosureSimd128DomainUsize::call(
                ret,
                &ParseWithDomainTupleClosureSimd128DomainUsize { _empty: 0, _of: std::marker::PhantomData },
                {
                    Domain::<Simd128>::parse_corpus_2::<ReversibleMapImplArbitrarySimdClosure>(
                        t.p(),
                        get_t_0_tuple::<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>(
                            (*this).domains,
                        ),
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                    );
                    t.live()
                },
                {
                    Domain::<Simd128>::parse_corpus_2::<ReversibleMapImplArbitrarySimdClosure>(
                        t_2.p(),
                        get_t_1_tuple::<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>(
                            (*this).domains,
                        ),
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_2.live()
                },
                {
                    Domain::<Simd128>::parse_corpus_2::<ReversibleMapImplArbitrarySimdClosure>(
                        t_3.p(),
                        get_t_2_tuple::<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>(
                            (*this).domains,
                        ),
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i_3.to_usize::<2>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_3.live()
                },
                {
                    Domain::<Simd128>::parse_corpus_2::<ReversibleMapImplArbitrarySimdClosure>(
                        t_4.p(),
                        get_t_3::<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>((*this).domains),
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i_4.to_usize::<3>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_4.live()
                },
            );
        }
    }
}

impl<Domain0: Copy, T: Copy, U: Copy> ParseWithDomainTupleClosure_3<Domain0, Domain<T>, Domain<U>> {
    #[inline]
    pub unsafe fn call<V: Copy>(
        ret: *mut optional_2<
            tuple_3<V, CopyableAny, CopyableAny>,
            __optional_move_base<
                tuple_3<V, CopyableAny, CopyableAny>,
                __optional_destruct_base<tuple_3<V, CopyableAny, CopyableAny>>,
            >,
        >,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) where
        optional_2<V, __optional_move_base<V, __optional_destruct_base<V>>>: rt::Destroy,
        ParseWithDomainTupleClosureUsize<Domain0, Domain<T>, Domain<U>>: Call_3<
                V,
                CopyableAny,
                CopyableAny,
                optional_2<V, __optional_move_base<V, __optional_destruct_base<V>>>,
                optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
                optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
            >,
        Domain0: ParseCorpus<V, __optional_move_base<V, __optional_destruct_base<V>>, (), ()>,
        Domain<T>: ParseCorpus<CopyableAny, OptionalMoveBaseCopyableAny, (), ()>,
        Domain<U>: ParseCorpus<CopyableAny, OptionalMoveBaseCopyableAny, (), ()>,
    {
        {
            rt::temp!(t, optional_2<V, __optional_move_base<V, __optional_destruct_base<V>>>);
            rt::temp!(t_2, optional_2<CopyableAny, OptionalMoveBaseCopyableAny>);
            rt::temp!(t_3, optional_2<CopyableAny, OptionalMoveBaseCopyableAny>);
            <ParseWithDomainTupleClosureUsize<Domain0, Domain<T>, Domain<U>> as Call_3<
                V,
                CopyableAny,
                CopyableAny,
                optional_2<V, __optional_move_base<V, __optional_destruct_base<V>>>,
                optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
                optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
            >>::call(
                ret,
                &ParseWithDomainTupleClosureUsize::<Domain0, Domain<T>, Domain<U>> {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
                {
                    <Domain0 as ParseCorpus<V, __optional_move_base<V, __optional_destruct_base<V>>, (), ()>>::parse_corpus(t.p(), get_t_0_2::<Domain0, Domain<T>, Domain<U>>((*this).domains), (*optional::<Span<IRObject>>::deref_mut_2((*this).subs)).index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)));
                    t.live()
                },
                {
                    <Domain<T> as ParseCorpus<CopyableAny, OptionalMoveBaseCopyableAny, (), ()>>::parse_corpus(
                        t_2.p(),
                        get_t_1::<Domain0, Domain<T>, Domain<U>>((*this).domains),
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_2.live()
                },
                {
                    <Domain<U> as ParseCorpus<CopyableAny, OptionalMoveBaseCopyableAny, (), ()>>::parse_corpus(
                        t_3.p(),
                        get_t_2_2::<Domain0, Domain<T>, Domain<U>>((*this).domains),
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i_3.to_usize::<2>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_3.live()
                },
            );
        }
    }
}

impl ParseWithDomainTupleClosureSimd128 {
    #[inline]
    pub unsafe fn call_simd128(
        ret: *mut OptionalCopyableAnyTupleCopyableAny,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, optional_2<CopyableAny, OptionalMoveBaseCopyableAny>);
            rt::temp!(t_2, optional_2<CopyableAny, OptionalMoveBaseCopyableAny>);
            ParseWithDomainTupleClosure0Simd128::call_copyable_any(
                ret,
                &ParseWithDomainTupleClosure0Simd128 { _empty: 0, _of: std::marker::PhantomData },
                {
                    Domain::<Simd128>::parse_corpus_2::<ReversibleMapImplArbitrarySimdClosure>(
                        t.p(),
                        get_t_0_tuple_2::<Domain<Simd128>, Domain<Simd128>>((*this).domains),
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                    );
                    t.live()
                },
                {
                    Domain::<Simd128>::parse_corpus_2::<ReversibleMapImplArbitrarySimdClosure>(
                        t_2.p(),
                        get_t_1_tuple_2::<Domain<Simd128>, Domain<Simd128>>((*this).domains),
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_2.live()
                },
            );
        }
    }
}

impl ParseWithDomainTupleClosureNo {
    #[inline]
    pub unsafe fn call(
        ret: *mut optional_2<TupleCopyableAnyCopyableAnyTupleCopyableAny, OptionalMoveBaseCopyableAnyTupleTupleI32>,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, optional_2<TupleCopyableAnyCopyableAnyCopyableAny_2, OptionalMoveBaseCopyableAnyTupleCopyableAnyCopyableAny>);
            rt::temp!(t_2, optional_2<CopyableAny, OptionalMoveBaseCopyableAny>);
            ParseWithDomainTupleClosureFuzzExtMulPairwiseTree::call(
                ret,
                &ParseWithDomainTupleClosureFuzzExtMulPairwiseTree { _empty: 0, _of: std::marker::PhantomData },
                {
                    AggregateOfImplSimd128DomainSimd128Domain::parse_corpus(
                        t.p(),
                        get_t_0_tuple::<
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
                    Domain::<FuzzExtMulPairwiseTree>::parse_corpus(
                        t_2.p(),
                        get_t_1_tuple::<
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
                    get_t_2_tuple::<
                        AggregateOfImplSimd128DomainSimd128Domain,
                        Domain<FuzzExtMulPairwiseTree>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains) as *const DomainBaseI32InRangeImpl,
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_3.to_usize::<2>().wrapping_add(*(*this).skip as usize)),
                ),
                DomainBaseBoolArbitraryImpl::parse_corpus(
                    get_t_3::<
                        AggregateOfImplSimd128DomainSimd128Domain,
                        Domain<FuzzExtMulPairwiseTree>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains) as *const DomainBaseBoolArbitraryImpl,
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_4.to_usize::<3>().wrapping_add(*(*this).skip as usize)),
                ),
            );
        }
    }
}

impl ParseWithDomainTupleClosure<AggregateOfImplSourceModuleSpec> {
    #[inline]
    pub unsafe fn call_module_graph_spec(
        ret: *mut OptionalU8TupleListTupleListTupleTuple,
        this: *const Self,
        i: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, optional_2<TupleElementOfImplCorpusTypeListU8, OptionalMoveBaseU8TupleListTupleListTuple>);
            ParseWithDomainTupleClosureUsize_2::<AggregateOfImplSourceModuleSpec>::call_u8(
                ret,
                &ParseWithDomainTupleClosureUsize_2::<AggregateOfImplSourceModuleSpec> {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
                {
                    AggregateOfImplSourceModuleSpec::parse_corpus(
                        t.p(),
                        get_t::<AggregateOfImplSourceModuleSpec>((*this).domains),
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                    );
                    t.live()
                },
            );
        }
    }
}

impl ParseWithDomainTupleClosure<AggregateOfImplValueType> {
    #[inline]
    pub unsafe fn call_num_type(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> OptionalElementOfImplCorpusTypeTupleTuple {
        ParseWithDomainTupleClosureUsize_2::<AggregateOfImplValueType>::call_element_of_impl_corpus_type_tuple_optional(
            &ParseWithDomainTupleClosureUsize_2::<AggregateOfImplValueType> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
            AggregateOfImplValueType::parse_corpus_ir_object::<optional<usize>>(
                get_t::<AggregateOfImplValueType>((*this).domains),
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }
}

impl ParseWithDomainTupleClosureI8 {
    #[inline]
    pub unsafe fn call_string(
        ret: *mut optional_2<TupleCopyableAnyStringBasicString, OptionalMoveBaseStringTupleCopyableAny>,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, OptionalStringBasicString);
            rt::temp!(t_2, optional_2<CopyableAny, OptionalMoveBaseCopyableAny>);
            ParseWithDomainTupleClosure0String::call_string(
                ret,
                &ParseWithDomainTupleClosure0String { _empty: 0, _of: std::marker::PhantomData },
                {
                    ContainerOfImplBaseI8CharTraits::parse_corpus_ir_object_2(
                        t.p(),
                        get_t_0_tuple_2::<ArbitraryImplString, Domain<Value>>((*this).domains)
                            as *const ContainerOfImplBaseI8CharTraits,
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                    );
                    t.live()
                },
                {
                    Domain::<Value>::parse_corpus(
                        t_2.p(),
                        get_t_1_tuple_2::<ArbitraryImplString, Domain<Value>>((*this).domains),
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_2.live()
                },
            );
        }
    }
}

impl ParseWithDomainTupleClosureU8 {
    #[inline]
    pub unsafe fn call_u8(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) -> OptionalU8Tuple {
        ParseWithDomainTupleClosure0U8::call::<u8, ElementOfImplCorpusType>(
            &ParseWithDomainTupleClosure0U8 { _empty: 0, _of: std::marker::PhantomData },
            DomainBaseU8ArbitraryImpl::parse_corpus(
                get_t_0_tuple_2::<ArbitraryImpl<u8>, ElementOfImpl<EdgeKind>>((*this).domains)
                    as *const DomainBaseU8ArbitraryImpl,
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
            ),
            <ElementOfImpl<EdgeKind>>::parse_corpus(
                get_t_1_tuple_2::<ArbitraryImpl<u8>, ElementOfImpl<EdgeKind>>((*this).domains),
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }
}

impl<Domain0: Copy> ParseWithDomainTupleClosure_2<Domain0, Domain0> {
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, V: Copy>(
        ret: *mut optional_2<
            tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
            __optional_move_base<
                tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
                __optional_destruct_base<tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>>,
            >,
        >,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) where
        tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>: rt::Destroy
            + ConstructCopy<
                *mut tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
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
            >,
        optional_2<
            list<T, allocator<T>>,
            __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
        >: rt::Destroy,
        ContainerOfImplBase<Domain0, U, V, list<T, allocator<T>>>: container_of_impl::ParseCorpus_2<T>,
    {
        {
            rt::temp!(
                t,
                optional_2<
                    list<T, allocator<T>>,
                    __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
                >
            );
            rt::temp!(
                t_2,
                optional_2<
                    list<T, allocator<T>>,
                    __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
                >
            );
            ParseWithDomainTupleClosure0::<Domain0, Domain0>::call_list_optional::<T>(
                ret,
                &ParseWithDomainTupleClosure0::<Domain0, Domain0> { _empty: 0, _of: std::marker::PhantomData },
                {
                    <ContainerOfImplBase<Domain0, U, V, list<T, allocator<T>>> as container_of_impl::ParseCorpus_2<
                        T,
                    >>::parse_corpus(
                        t.p(),
                        get_t_0_tuple_2::<Domain0, Domain0>((*this).domains)
                            as *const ContainerOfImplBase<Domain0, U, V, list<T, allocator<T>>>,
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                    );
                    t.live()
                },
                {
                    <ContainerOfImplBase<Domain0, U, V, list<T, allocator<T>>> as container_of_impl::ParseCorpus_2<
                        T,
                    >>::parse_corpus(
                        t_2.p(),
                        get_t_1_tuple_2::<Domain0, Domain0>((*this).domains)
                            as *const ContainerOfImplBase<Domain0, U, V, list<T, allocator<T>>>,
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_2.live()
                },
            );
        }
    }
}

impl<Domain0: Copy, Domain1: Copy> ParseWithDomainTupleClosure_2<Domain0, Domain1> {
    #[inline]
    pub unsafe fn call_usize<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) -> optional_2<tuple_2<T, U>, OptionalMoveBaseTrue<tuple_2<T, U>, __optional_copy_base<tuple_2<T, U>>>>
    where
        ParseWithDomainTupleClosure0<Domain0, Domain1>: Call_2<V, U, T, optional<U>>,
        Domain0: ParseCorpus_2<V>,
        IRObject: ToCorpus<U>,
    {
        <ParseWithDomainTupleClosure0<Domain0, Domain1> as Call_2<V, U, T, optional<U>>>::call(
            &ParseWithDomainTupleClosure0::<Domain0, Domain1> { _empty: 0, _of: std::marker::PhantomData },
            <Domain0 as ParseCorpus_2<V>>::parse_corpus(
                get_t_0_tuple_2::<Domain0, Domain1>((*this).domains),
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
            ),
            DomainBase::<Domain1, U, U, W, W>::parse_corpus(
                get_t_1_tuple_2::<Domain0, Domain1>((*this).domains) as *const DomainBase<Domain1, U, U, W, W>,
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }
}

impl ParseWithDomainTupleClosureU8_2 {
    #[inline]
    pub unsafe fn call_then_settle_kind(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) -> optional_2<
        TupleElementOfImplCorpusTypeElementOfImplCorpusType_3,
        OptionalMoveBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType,
    > {
        ParseWithDomainTupleClosureU8ArbitraryImpl::call_then_settle_kind(
            &ParseWithDomainTupleClosureU8ArbitraryImpl { _empty: 0, _of: std::marker::PhantomData },
            <ElementOfImpl<ThenSettleKind>>::parse_corpus(
                get_t_0_2::<ElementOfImpl<ThenSettleKind>, ElementOfImpl<OpKind>, ArbitraryImpl<u8>>((*this).domains),
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
            ),
            <ElementOfImpl<OpKind>>::parse_corpus(
                get_t_1::<ElementOfImpl<ThenSettleKind>, ElementOfImpl<OpKind>, ArbitraryImpl<u8>>((*this).domains),
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
            ),
            DomainBaseU8ArbitraryImpl::parse_corpus(
                get_t_2_2::<ElementOfImpl<ThenSettleKind>, ElementOfImpl<OpKind>, ArbitraryImpl<u8>>((*this).domains)
                    as *const DomainBaseU8ArbitraryImpl,
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i_3.to_usize::<2>().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }
}

impl ParseWithDomainTupleClosureOpKind {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) -> optional_2<
        TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2,
        OptionalMoveBaseElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType,
    > {
        ParseWithDomainTupleClosureOpKindElementOfImpl::call(
            &ParseWithDomainTupleClosureOpKindElementOfImpl { _empty: 0, _of: std::marker::PhantomData },
            <ElementOfImpl<WrapperKind>>::parse_corpus(
                get_t_0_tuple::<
                    ElementOfImpl<WrapperKind>,
                    ElementOfImpl<OpKind>,
                    ElementOfImpl<OpKind>,
                    ArbitraryImpl<u8>,
                >((*this).domains),
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
            ),
            <ElementOfImpl<OpKind>>::parse_corpus(
                get_t_1_tuple::<
                    ElementOfImpl<WrapperKind>,
                    ElementOfImpl<OpKind>,
                    ElementOfImpl<OpKind>,
                    ArbitraryImpl<u8>,
                >((*this).domains),
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
            ),
            <ElementOfImpl<OpKind>>::parse_corpus(
                get_t_2_tuple::<
                    ElementOfImpl<WrapperKind>,
                    ElementOfImpl<OpKind>,
                    ElementOfImpl<OpKind>,
                    ArbitraryImpl<u8>,
                >((*this).domains),
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i_3.to_usize::<2>().wrapping_add(*(*this).skip as usize)),
            ),
            DomainBaseU8ArbitraryImpl::parse_corpus(
                get_t_3::<ElementOfImpl<WrapperKind>, ElementOfImpl<OpKind>, ElementOfImpl<OpKind>, ArbitraryImpl<u8>>(
                    (*this).domains,
                ) as *const DomainBaseU8ArbitraryImpl,
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i_4.to_usize::<3>().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }
}

impl ParseWithDomainTupleClosureFloat32 {
    #[inline]
    pub unsafe fn call_wasm_opcode(
        ret: *mut optional_2<
            TupleCopyableAnyElementOfImplCorpusType_2,
            OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny,
        >,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, optional_2<CopyableAny, OptionalMoveBaseCopyableAny>);
            rt::temp!(t_2, optional_2<CopyableAny, OptionalMoveBaseCopyableAny>);
            ParseWithDomainTupleClosureFloat32Domain::call_wasm_opcode(
                ret,
                &ParseWithDomainTupleClosureFloat32Domain { _empty: 0, _of: std::marker::PhantomData },
                ElementOfImplWasmOpcode::parse_corpus(
                    get_t_0_2::<ElementOfImplWasmOpcode, Domain<Float32>, Domain<Float32>>((*this).domains),
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                ),
                {
                    Domain::<Float32>::parse_corpus_2::<ReversibleMapImplArbitraryFloat32Closure>(
                        t.p(),
                        get_t_1::<ElementOfImplWasmOpcode, Domain<Float32>, Domain<Float32>>((*this).domains),
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
                    );
                    t.live()
                },
                {
                    Domain::<Float32>::parse_corpus_2::<ReversibleMapImplArbitraryFloat32Closure>(
                        t_2.p(),
                        get_t_2_2::<ElementOfImplWasmOpcode, Domain<Float32>, Domain<Float32>>((*this).domains),
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i_3.to_usize::<2>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_2.live()
                },
            );
        }
    }
}

impl ParseWithDomainTupleClosureWasmOpcode_2 {
    #[inline]
    pub unsafe fn call_wasm_opcode(
        ret: *mut OptionalElementOfImplCorpusTypeTupleCopyableAny,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, optional_2<CopyableAny, OptionalMoveBaseCopyableAny>);
            ParseWithDomainTupleClosure0WasmOpcode::call_element_of_impl_corpus_type_optional(
                ret,
                &ParseWithDomainTupleClosure0WasmOpcode { _empty: 0, _of: std::marker::PhantomData },
                ElementOfImplWasmOpcode::parse_corpus(
                    get_t_0_tuple_2::<ElementOfImplWasmOpcode, Domain<Float32>>((*this).domains),
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                ),
                {
                    Domain::<Float32>::parse_corpus_2::<ReversibleMapImplArbitraryFloat32Closure>(
                        t.p(),
                        get_t_1_tuple_2::<ElementOfImplWasmOpcode, Domain<Float32>>((*this).domains),
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
                    );
                    t.live()
                },
            );
        }
    }
}

impl ParseWithDomainTupleClosureSimd128Array {
    #[inline]
    pub unsafe fn call(
        ret: *mut optional_2<TupleCopyableAnyTupleCopyableAny, OptionalMoveBaseElementOfImplCorpusTypeTupleBool>,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, optional_2<TupleCopyableAnyCopyableAny_2, OptionalMoveBaseCopyableAnyTupleCopyableAnyCopyableAny_2>);
            ParseWithDomainTupleClosureSimd128ArrayAggregateOfImpl::call(
                ret,
                &ParseWithDomainTupleClosureSimd128ArrayAggregateOfImpl { _empty: 0, _of: std::marker::PhantomData },
                ElementOfImplWasmOpcode::parse_corpus(
                    get_t_0_tuple::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128Domain,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains),
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                ),
                {
                    AggregateOfImplSimd128Domain::parse_corpus(
                        t.p(),
                        get_t_1_tuple::<
                            ElementOfImplWasmOpcode,
                            AggregateOfImplSimd128Domain,
                            InRangeImpl<i32>,
                            ArbitraryImplBool,
                        >((*this).domains),
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
                    );
                    t.live()
                },
                DomainBaseI32InRangeImpl::parse_corpus(
                    get_t_2_tuple::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128Domain,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains) as *const DomainBaseI32InRangeImpl,
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_3.to_usize::<2>().wrapping_add(*(*this).skip as usize)),
                ),
                DomainBaseBoolArbitraryImpl::parse_corpus(
                    get_t_3::<ElementOfImplWasmOpcode, AggregateOfImplSimd128Domain, InRangeImpl<i32>, ArbitraryImplBool>(
                        (*this).domains,
                    ) as *const DomainBaseBoolArbitraryImpl,
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_4.to_usize::<3>().wrapping_add(*(*this).skip as usize)),
                ),
            );
        }
    }
}

impl ParseWithDomainTupleClosureWasmOpcode {
    #[inline]
    pub unsafe fn call(
        ret: *mut optional_2<
            TupleElementOfImplCorpusTypeCopyableAny_2,
            OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny_3,
        >,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, optional_2<CopyableAny, OptionalMoveBaseCopyableAny>);
            rt::temp!(t_2, optional_2<CopyableAny, OptionalMoveBaseCopyableAny>);
            ParseWithDomainTupleClosureWasmOpcodeElementOfImplUsize::call(
                ret,
                &ParseWithDomainTupleClosureWasmOpcodeElementOfImplUsize { _empty: 0, _of: std::marker::PhantomData },
                ElementOfImplWasmOpcode::parse_corpus(
                    get_t_0_tuple::<
                        ElementOfImplWasmOpcode,
                        ElementOfImplWasmOpcode,
                        Domain<Simd128>,
                        FilterImpl<VectorFuzzBinopOpAllocator>,
                    >((*this).domains),
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                ),
                ElementOfImplWasmOpcode::parse_corpus(
                    get_t_1_tuple::<
                        ElementOfImplWasmOpcode,
                        ElementOfImplWasmOpcode,
                        Domain<Simd128>,
                        FilterImpl<VectorFuzzBinopOpAllocator>,
                    >((*this).domains),
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
                ),
                {
                    Domain::<Simd128>::parse_corpus_2::<ReversibleMapImplArbitrarySimdClosure>(
                        t.p(),
                        get_t_2_tuple::<
                            ElementOfImplWasmOpcode,
                            ElementOfImplWasmOpcode,
                            Domain<Simd128>,
                            FilterImpl<VectorFuzzBinopOpAllocator>,
                        >((*this).domains),
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i_3.to_usize::<2>().wrapping_add(*(*this).skip as usize)),
                    );
                    t.live()
                },
                {
                    FilterImpl::<VectorFuzzBinopOpAllocator>::parse_corpus(
                        t_2.p(),
                        get_t_3::<
                            ElementOfImplWasmOpcode,
                            ElementOfImplWasmOpcode,
                            Domain<Simd128>,
                            FilterImpl<VectorFuzzBinopOpAllocator>,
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

impl ParseWithDomainTupleClosureU8ArrayAggregateOfImpl {
    #[inline]
    pub unsafe fn call(
        ret: *mut optional_2<
            TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
            OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAnyTuple,
        >,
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
            rt::temp!(t, optional_2<TupleCopyableAnyCopyableAnyCopyableAny_2, OptionalMoveBaseCopyableAnyTupleCopyableAnyCopyableAny>);
            ParseWithDomainTupleClosureUsizeU8ArrayAggregateOfImpl::call(
                ret,
                &ParseWithDomainTupleClosureUsizeU8ArrayAggregateOfImpl { _empty: 0 },
                ElementOfImplWasmOpcode::parse_corpus(
                    get_t_0_5::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImpl,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains),
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                ),
                ElementOfImplWasmOpcode::parse_corpus(
                    get_t_1_4::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImpl,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains),
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
                ),
                ElementOfImplWasmOpcode::parse_corpus(
                    get_t_2_5::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImpl,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains),
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_3.to_usize::<2>().wrapping_add(*(*this).skip as usize)),
                ),
                {
                    AggregateOfImplSimd128DomainSimd128Domain::parse_corpus(
                        t.p(),
                        get_t_3_4::<
                            ElementOfImplWasmOpcode,
                            AggregateOfImplSimd128DomainSimd128Domain,
                            AggregateOfImplU8InRangeImpl,
                            InRangeImpl<i32>,
                            ArbitraryImplBool,
                        >((*this).domains),
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i_4.to_usize::<3>().wrapping_add(*(*this).skip as usize)),
                    );
                    t.live()
                },
                AggregateOfImplU8InRangeImpl::parse_corpus(
                    get_t_4_2::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImpl,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains),
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_5.to_usize::<4>().wrapping_add(*(*this).skip as usize)),
                ),
                AggregateOfImplU8InRangeImpl::parse_corpus(
                    get_t_5_tuple::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImpl,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains),
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_6.to_usize::<5>().wrapping_add(*(*this).skip as usize)),
                ),
                AggregateOfImplU8InRangeImpl::parse_corpus(
                    get_t_6_tuple::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImpl,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains),
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_7.to_usize::<6>().wrapping_add(*(*this).skip as usize)),
                ),
                AggregateOfImplU8InRangeImpl::parse_corpus(
                    get_t_7_tuple::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImpl,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains),
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_8.to_usize::<7>().wrapping_add(*(*this).skip as usize)),
                ),
                AggregateOfImplU8InRangeImpl::parse_corpus(
                    get_t_8_tuple::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImpl,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains),
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_9.to_usize::<8>().wrapping_add(*(*this).skip as usize)),
                ),
                AggregateOfImplU8InRangeImpl::parse_corpus(
                    get_t_9_tuple::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImpl,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains),
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_10.to_usize::<9>().wrapping_add(*(*this).skip as usize)),
                ),
                DomainBaseI32InRangeImpl::parse_corpus(
                    get_t_10_tuple::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImpl,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains) as *const DomainBaseI32InRangeImpl,
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_11.to_usize::<10>().wrapping_add(*(*this).skip as usize)),
                ),
                DomainBaseBoolArbitraryImpl::parse_corpus(
                    get_t_11_tuple::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImpl,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains) as *const DomainBaseBoolArbitraryImpl,
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_12.to_usize::<11>().wrapping_add(*(*this).skip as usize)),
                ),
            );
        }
    }
}

impl ParseWithDomainTupleClosureI32 {
    #[inline]
    pub unsafe fn call(
        ret: *mut optional_2<
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
            OptionalMoveBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType_2,
        >,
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
                    get_t_0_6::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128,
                        OneOfImplI32,
                        InRangeImpl<u8>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains),
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                ),
                ElementOfImplWasmOpcode::parse_corpus(
                    get_t_1_5::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128,
                        OneOfImplI32,
                        InRangeImpl<u8>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains),
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
                ),
                ElementOfImplWasmOpcode::parse_corpus(
                    get_t_2_6::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128,
                        OneOfImplI32,
                        InRangeImpl<u8>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains),
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_3.to_usize::<2>().wrapping_add(*(*this).skip as usize)),
                ),
                ElementOfImplWasmOpcode::parse_corpus(
                    get_t_3_5::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128,
                        OneOfImplI32,
                        InRangeImpl<u8>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains),
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_4.to_usize::<3>().wrapping_add(*(*this).skip as usize)),
                ),
                {
                    AggregateOfImplSimd128DomainSimd128::parse_corpus::<(), ()>(
                        t.p(),
                        get_t_4_3::<
                            ElementOfImplWasmOpcode,
                            AggregateOfImplSimd128DomainSimd128,
                            OneOfImplI32,
                            InRangeImpl<u8>,
                            InRangeImpl<i32>,
                            ArbitraryImplBool,
                        >((*this).domains),
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i_5.to_usize::<4>().wrapping_add(*(*this).skip as usize)),
                    );
                    t.live()
                },
                OneOfImplI32::parse_corpus::<optional<VariantI32>>(
                    get_t_5_3::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128,
                        OneOfImplI32,
                        InRangeImpl<u8>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains),
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_6.to_usize::<5>().wrapping_add(*(*this).skip as usize)),
                ),
                DomainBaseU8InRangeImpl::parse_corpus(
                    get_t_6::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128,
                        OneOfImplI32,
                        InRangeImpl<u8>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains) as *const DomainBaseU8InRangeImpl,
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_7.to_usize::<6>().wrapping_add(*(*this).skip as usize)),
                ),
                DomainBaseI32InRangeImpl::parse_corpus(
                    get_t_7::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128,
                        OneOfImplI32,
                        InRangeImpl<u8>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains) as *const DomainBaseI32InRangeImpl,
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_8.to_usize::<7>().wrapping_add(*(*this).skip as usize)),
                ),
                DomainBaseBoolArbitraryImpl::parse_corpus(
                    get_t_8::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128,
                        OneOfImplI32,
                        InRangeImpl<u8>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >((*this).domains) as *const DomainBaseBoolArbitraryImpl,
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_9.to_usize::<8>().wrapping_add(*(*this).skip as usize)),
                ),
            );
        }
    }
}

impl ParseWithDomainTupleClosureWasmOpcodeElementOfImplWasmOpcode {
    #[inline]
    pub unsafe fn call(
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
    ) -> optional_2<TupleElementOfImplCorpusTypeU8U8, OptionalMoveBaseElementOfImplCorpusTypeTupleU8U8> {
        ParseWithDomainTupleClosureUsizeU8InRangeImpl::call(
            &ParseWithDomainTupleClosureUsizeU8InRangeImpl { _empty: 0 },
            ElementOfImplWasmOpcode::parse_corpus(
                get_t_0_7::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>((*this).domains),
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
            ),
            ElementOfImplWasmOpcode::parse_corpus(
                get_t_1_6::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>((*this).domains),
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
            ),
            DomainBaseU8InRangeImpl::parse_corpus(
                get_t_2_7::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>((*this).domains)
                    as *const DomainBaseU8InRangeImpl,
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i_3.to_usize::<2>().wrapping_add(*(*this).skip as usize)),
            ),
            DomainBaseU8InRangeImpl::parse_corpus(
                get_t_3_6::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>((*this).domains)
                    as *const DomainBaseU8InRangeImpl,
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i_4.to_usize::<3>().wrapping_add(*(*this).skip as usize)),
            ),
            ElementOfImplWasmOpcode::parse_corpus(
                get_t_4_4::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>((*this).domains),
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i_5.to_usize::<4>().wrapping_add(*(*this).skip as usize)),
            ),
            ElementOfImplWasmOpcode::parse_corpus(
                get_t_5_4::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>((*this).domains),
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i_6.to_usize::<5>().wrapping_add(*(*this).skip as usize)),
            ),
            DomainBaseU8InRangeImpl::parse_corpus(
                get_t_6_2::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>((*this).domains)
                    as *const DomainBaseU8InRangeImpl,
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i_7.to_usize::<6>().wrapping_add(*(*this).skip as usize)),
            ),
            DomainBaseU8InRangeImpl::parse_corpus(
                get_t_7_2::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>((*this).domains)
                    as *const DomainBaseU8InRangeImpl,
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i_8.to_usize::<7>().wrapping_add(*(*this).skip as usize)),
            ),
            ElementOfImplWasmOpcode::parse_corpus(
                get_t_8_2::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>((*this).domains),
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i_9.to_usize::<8>().wrapping_add(*(*this).skip as usize)),
            ),
            DomainBaseU8InRangeImpl::parse_corpus(
                get_t_9::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>((*this).domains)
                    as *const DomainBaseU8InRangeImpl,
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i_10.to_usize::<9>().wrapping_add(*(*this).skip as usize)),
            ),
            DomainBaseBoolArbitraryImpl::parse_corpus(
                get_t_10::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>((*this).domains)
                    as *const DomainBaseBoolArbitraryImpl,
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i_11.to_usize::<10>().wrapping_add(*(*this).skip as usize)),
            ),
            ElementOfImplWasmOpcode::parse_corpus(
                get_t_11::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>((*this).domains),
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i_12.to_usize::<11>().wrapping_add(*(*this).skip as usize)),
            ),
            DomainBaseBoolArbitraryImpl::parse_corpus(
                get_t_12::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>((*this).domains)
                    as *const DomainBaseBoolArbitraryImpl,
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i_13.to_usize::<12>().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }
}

impl ParseWithDomainTupleClosureArbitraryBinopStructureClosure {
    #[inline]
    pub unsafe fn call_i32(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) -> optional_2<TupleI32I32Tuple, OptionalMoveBaseI32TupleI32> {
        ParseWithDomainTupleClosureArbitraryBinopStructureClosureMapImpl::call_i32(
            &ParseWithDomainTupleClosureArbitraryBinopStructureClosureMapImpl {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
            DomainBaseI32InRangeImpl::parse_corpus(
                get_t_0_2::<InRangeImpl<i32>, InRangeImpl<i32>, MapImplI32>((*this).domains)
                    as *const DomainBaseI32InRangeImpl,
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
            ),
            DomainBaseI32InRangeImpl::parse_corpus(
                get_t_1::<InRangeImpl<i32>, InRangeImpl<i32>, MapImplI32>((*this).domains)
                    as *const DomainBaseI32InRangeImpl,
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
            ),
            MapImplI32::parse_corpus::<VectorI32Allocator>(
                get_t_2_2::<InRangeImpl<i32>, InRangeImpl<i32>, MapImplI32>((*this).domains),
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i_3.to_usize::<2>().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }
}

impl ParseWithDomainTupleClosureEdgeSpecVector {
    #[inline]
    pub unsafe fn call(
        ret: *mut optional_2<
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8,
            OptionalMoveBaseU8TupleListTuple,
        >,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
        i_5: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, optional_2<ListU8TupleAllocator, OptionalMoveBaseU8TupleList>);
            rt::temp!(t_2, optional_2<ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType, OptionalMoveBaseElementOfImplCorpusTypeTupleListElementOfImplCorpusType>);
            ParseWithDomainTupleClosureEdgeSpecVectorSequenceContainerOfImpl::call(
                ret,
                &ParseWithDomainTupleClosureEdgeSpecVectorSequenceContainerOfImpl { _empty: 0 },
                {
                    ContainerOfImplBaseEdgeSpec::parse_corpus(
                        t.p(),
                        get_t_0_8::<
                            SequenceContainerOfImplEdgeSpec,
                            ElementOfImpl<DefaultExportKind>,
                            InRangeImpl<u8>,
                            AggregateOfImplThenSettleKind,
                            SequenceContainerOfImplStmtSpec,
                        >((*this).domains) as *const ContainerOfImplBaseEdgeSpec,
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                    );
                    t.live()
                },
                <ElementOfImpl<DefaultExportKind>>::parse_corpus(
                    get_t_1_7::<
                        SequenceContainerOfImplEdgeSpec,
                        ElementOfImpl<DefaultExportKind>,
                        InRangeImpl<u8>,
                        AggregateOfImplThenSettleKind,
                        SequenceContainerOfImplStmtSpec,
                    >((*this).domains),
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
                ),
                DomainBaseU8InRangeImpl::parse_corpus(
                    get_t_2_8::<
                        SequenceContainerOfImplEdgeSpec,
                        ElementOfImpl<DefaultExportKind>,
                        InRangeImpl<u8>,
                        AggregateOfImplThenSettleKind,
                        SequenceContainerOfImplStmtSpec,
                    >((*this).domains) as *const DomainBaseU8InRangeImpl,
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_3.to_usize::<2>().wrapping_add(*(*this).skip as usize)),
                ),
                AggregateOfImplThenSettleKind::parse_corpus_then_export_spec(
                    get_t_3_tuple_2::<
                        SequenceContainerOfImplEdgeSpec,
                        ElementOfImpl<DefaultExportKind>,
                        InRangeImpl<u8>,
                        AggregateOfImplThenSettleKind,
                        SequenceContainerOfImplStmtSpec,
                    >((*this).domains),
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_4.to_usize::<3>().wrapping_add(*(*this).skip as usize)),
                ),
                {
                    ContainerOfImplBaseOpKind::parse_corpus(
                        t_2.p(),
                        get_t_4::<
                            SequenceContainerOfImplEdgeSpec,
                            ElementOfImpl<DefaultExportKind>,
                            InRangeImpl<u8>,
                            AggregateOfImplThenSettleKind,
                            SequenceContainerOfImplStmtSpec,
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

impl ParseWithDomainTupleClosureSyntheticModuleKind {
    #[inline]
    pub unsafe fn call_source_module_spec(
        ret: *mut optional_2<TupleElementOfImplCorpusTypeListU8, OptionalMoveBaseU8TupleListTupleListTuple>,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, optional_2<ListU8TupleListTupleAllocator, OptionalMoveBaseU8TupleListTupleList>);
            rt::temp!(t_2, optional_2<ListElementOfImplCorpusTypeAllocator, OptionalMoveBaseElementOfImplCorpusTypeList>);
            rt::temp!(t_3, optional_2<ListElementOfImplCorpusTypeTupleAllocatorU8, OptionalMoveBaseElementOfImplCorpusTypeTupleListU8>);
            ParseWithDomainTupleClosureDriverActionSpec::call::<
                ListU8TupleListTupleAllocator,
                ListElementOfImplCorpusTypeAllocator,
                ListElementOfImplCorpusTypeTupleAllocatorU8,
            >(
                ret,
                &ParseWithDomainTupleClosureDriverActionSpec { _empty: 0, _of: std::marker::PhantomData },
                {
                    ContainerOfImplBaseU8InRangeImpl::parse_corpus_source_module_spec(
                        t.p(),
                        get_t_0_2::<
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
                        get_t_1::<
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
                        get_t_2_2::<
                            SequenceContainerOfImplSourceModuleSpec,
                            SequenceContainerOfImplSyntheticModuleKind,
                            SequenceContainerOfImplDriverActionSpec,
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

impl ParseWithDomainTupleClosureSubType {
    #[inline]
    pub unsafe fn call_sub_type(
        ret: *mut OptionalTupleListTupleVariantTupleListTuple,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, optional_2<ListVariant, OptionalMoveBaseVariantTupleListTupleVariantTupleList>);
            ParseWithDomainTupleClosure0SubType::call_tuple(
                ret,
                &ParseWithDomainTupleClosure0SubType { _empty: 0, _of: std::marker::PhantomData },
                {
                    ContainerOfImplBaseSubType::parse_corpus_sub_type(
                        t.p(),
                        get_t_0_tuple_2::<
                            SequenceContainerOfImplConstructorOfClosureSubType,
                            ElementOfImpl<bool, VectorBoolAllocator>,
                        >((*this).domains) as *const ContainerOfImplBaseSubType,
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                    );
                    t.live()
                },
                ElementOfImpl::<bool, VectorBoolAllocator>::parse_corpus(
                    get_t_1_tuple_2::<
                        SequenceContainerOfImplConstructorOfClosureSubType,
                        ElementOfImpl<bool, VectorBoolAllocator>,
                    >((*this).domains),
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
                ),
            );
        }
    }
}

impl ParseWithDomainTupleClosureU32InRangeImpl {
    #[inline]
    pub unsafe fn call_generic_kind(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) -> optional_2<
        TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant,
        OptionalMoveBaseElementOfImplCorpusTypeVariantTuple,
    > {
        ParseWithDomainTupleClosureNullability::call_generic_kind(
            &ParseWithDomainTupleClosureNullability { _empty: 0, _of: std::marker::PhantomData },
            VariantOfImplGenericKind::parse_corpus::<optional<VariantU32ElementOfImplCorpusType>>(
                get_t_0_2::<VariantOfImplGenericKind, ElementOfImplSharedFlag, ElementOfImpl<Nullability>>(
                    (*this).domains,
                ),
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
            ),
            ElementOfImplSharedFlag::parse_corpus(
                get_t_1::<VariantOfImplGenericKind, ElementOfImplSharedFlag, ElementOfImpl<Nullability>>(
                    (*this).domains,
                ),
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
            ),
            <ElementOfImpl<Nullability>>::parse_corpus(
                get_t_2_2::<VariantOfImplGenericKind, ElementOfImplSharedFlag, ElementOfImpl<Nullability>>(
                    (*this).domains,
                ),
                (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                    .index(i_3.to_usize::<2>().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }
}

impl ParseWithDomainTupleClosureStructType {
    #[inline]
    pub unsafe fn call_function_type(
        ret: *mut optional_2<TupleBoolElementOfImplCorpusType, OptionalMoveBaseTupleVariantTupleListTupleVariantTuple>,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, optional_2<VariantTupleVariantTupleVariantTupleListTuple, OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleListTupleVariant>);
            ParseWithDomainTupleClosureU32ElementOfImplOneOfImpl::call_function_type(
                ret,
                &ParseWithDomainTupleClosureU32ElementOfImplOneOfImpl { _empty: 0, _of: std::marker::PhantomData },
                {
                    VariantOfImplFunctionType::parse_corpus(
                        t.p(),
                        get_t_0_2::<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>((*this).domains),
                        (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                            .index(i.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                    );
                    t.live()
                },
                DomainBaseBoolArbitraryImpl::parse_corpus(
                    get_t_1::<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>((*this).domains)
                        as *const DomainBaseBoolArbitraryImpl,
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
                ),
                OneOfImplU32::parse_corpus::<optional<VariantU32ElementOfImplCorpusType>>(
                    get_t_2_2::<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>((*this).domains),
                    (*optional::<Span<IRObject>>::deref_mut_2((*this).subs))
                        .index(i_3.to_usize::<2>().wrapping_add(*(*this).skip as usize)),
                ),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTupleClosureUsize<Domain0, Domain1, Domain2> {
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
pub struct ParseWithDomainTupleClosureUsize_3<Domain0, Domain1, Domain2, Domain3> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Domain0, Domain1, Domain2, Domain3)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTupleClosureUsize_2<Domain0> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Domain0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTupleClosureEdgeSpecVectorSequenceContainerOfImpl {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTupleClosureUsizeI32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTupleClosureUsizeU8ArrayAggregateOfImpl {
    pub _empty: u8,
}

impl<Domain0: Copy> ParseWithDomainTupleClosureUsize_2<Domain0> {
    #[inline]
    pub unsafe fn call_optional<T: Copy>(
        ret: *mut optional_2<tuple<T>, __optional_move_base<tuple<T>, __optional_destruct_base<tuple<T>>>>,
        this: *const Self,
        opts: *mut optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>,
    ) where
        tuple<T>: rt::Destroy,
        T: modules_fuzztest::New<*mut T, false, (), (), (), false>,
    {
        *ret = {
            if !optional_2::<T, __optional_move_base<T, __optional_destruct_base<T>>>::to_bool(opts) {
                optional_2::<tuple<T>, __optional_move_base<tuple<T>, __optional_destruct_base<tuple<T>>>>::from_nullopt_t(NULLOPT)
            } else {
                optional_2::<tuple<T>, __optional_move_base<tuple<T>, __optional_destruct_base<tuple<T>>>>::from_v(
                    &mut rt::scoped(tuple::<T>::from_u_3::<*mut T>(optional_2::<
                        T,
                        __optional_move_base<T, __optional_destruct_base<T>>,
                    >::deref_mut_6(opts)))
                    .0,
                )
            }
        };
    }

    #[inline]
    pub unsafe fn call_optional_2<T: Copy>(
        this: *const Self,
        mut opts: optional<T>,
    ) -> optional_2<tuple<T>, OptionalMoveBaseTrue<tuple<T>, __optional_copy_base<tuple<T>>>> {
        if !optional::<T>::to_bool_2(&raw const opts) {
            optional_2::<tuple<T>, OptionalMoveBaseTrue<tuple<T>, __optional_copy_base<tuple<T>>>>::from_nullopt_t(
                NULLOPT,
            )
        } else {
            optional_2::<tuple<T>, OptionalMoveBaseTrue<tuple<T>, __optional_copy_base<tuple<T>>>>::from_v_move(
                tuple::<T>::from_u_2(*optional::<T>::deref_mut_4(&raw mut opts)),
            )
        }
    }

    #[inline]
    pub unsafe fn call<T: Copy>(
        this: *const Self,
        mut opts: optional<T>,
    ) -> optional_2<tuple<T>, OptionalMoveBaseTrue<tuple<T>, __optional_copy_base<tuple<T>>>> {
        if !opts.to_bool() {
            optional_2::<tuple<T>, OptionalMoveBaseTrue<tuple<T>, __optional_copy_base<tuple<T>>>>::from_nullopt_t(
                NULLOPT,
            )
        } else {
            optional_2::<tuple<T>, OptionalMoveBaseTrue<tuple<T>, __optional_copy_base<tuple<T>>>>::from_v_move(
                tuple::<T>::from_u_2(*optional::<T>::deref_mut_3(&raw mut opts)),
            )
        }
    }

    #[inline]
    pub unsafe fn call_optional_3<T: Copy>(
        ret: *mut optional_2<tuple<T>, __optional_move_base<tuple<T>, __optional_destruct_base<tuple<T>>>>,
        this: *const Self,
        opts: *mut optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>,
    ) where
        tuple<T>: rt::Destroy + ConstructCopy<*mut tuple<T>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        T: ConstructCopy<*mut T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        {
            rt::temp!(t, tuple<T>);
            if !optional_2::<T, __optional_move_base<T, __optional_destruct_base<T>>>::to_bool(opts) {
                *ret = optional_2::<tuple<T>, __optional_move_base<tuple<T>, __optional_destruct_base<tuple<T>>>>::from_nullopt_t(NULLOPT);
            } else {
                tuple::<T>::construct_from_move(
                    t.p(),
                    optional_2::<T, __optional_move_base<T, __optional_destruct_base<T>>>::deref_mut_6(opts),
                );
                optional_2::<tuple<T>, __optional_move_base<tuple<T>, __optional_destruct_base<tuple<T>>>>::construct_from_v(ret, t.live());
            }
        }
    }
}

impl ParseWithDomainTupleClosureSimd128DomainUsize {
    #[inline]
    pub unsafe fn call(
        ret: *mut optional_2<
            TupleCopyableAnyCopyableAnyCopyableAny_2,
            OptionalMoveBaseCopyableAnyTupleCopyableAnyCopyableAny,
        >,
        this: *const Self,
        opts: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
        opts_2: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
        opts_3: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
        opts_4: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
    ) {
        *ret = {
            if !optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::to_bool(opts)
                || (!optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::to_bool(opts_2)
                    || (!optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::to_bool(opts_3)
                        || !optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::to_bool(opts_4)))
            {
                optional_2::<
                    TupleCopyableAnyCopyableAnyCopyableAny_2,
                    OptionalMoveBaseCopyableAnyTupleCopyableAnyCopyableAny,
                >::from_nullopt_t(NULLOPT)
            } else {
                optional_2::<
                    TupleCopyableAnyCopyableAnyCopyableAny_2,
                    OptionalMoveBaseCopyableAnyTupleCopyableAnyCopyableAny,
                >::from_v(
                    &mut rt::scoped(TupleCopyableAnyCopyableAnyCopyableAny_2::with_u_move(
                        optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::deref_mut_6(opts),
                        optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::deref_mut_6(opts_2),
                        optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::deref_mut_6(opts_3),
                        optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::deref_mut_6(opts_4),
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
        ret: *mut optional_2<TupleCopyableAnyCopyableAny_2, OptionalMoveBaseCopyableAnyTupleCopyableAnyCopyableAny_2>,
        this: *const Self,
        opts: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
        opts_2: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
        opts_3: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
    ) {
        *ret = {
            if !optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::to_bool(opts)
                || (!optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::to_bool(opts_2)
                    || !optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::to_bool(opts_3))
            {
                optional_2::<TupleCopyableAnyCopyableAny_2, OptionalMoveBaseCopyableAnyTupleCopyableAnyCopyableAny_2>::from_nullopt_t(NULLOPT)
            } else {
                optional_2::<TupleCopyableAnyCopyableAny_2, OptionalMoveBaseCopyableAnyTupleCopyableAnyCopyableAny_2>::from_v(&mut rt::scoped(TupleCopyableAnyCopyableAny_2::with_u_copyable_any(optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::deref_mut_6(opts), optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::deref_mut_6(opts_2), optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::deref_mut_6(opts_3))).0)
            }
        };
    }
}

impl ParseWithDomainTupleClosure0Simd128 {
    #[inline]
    pub unsafe fn call_copyable_any(
        ret: *mut OptionalCopyableAnyTupleCopyableAny,
        this: *const Self,
        opts: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
        opts_2: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
    ) {
        *ret = {
            if !optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::to_bool(opts)
                || !optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::to_bool(opts_2)
            {
                OptionalCopyableAnyTupleCopyableAny::from_nullopt_t(NULLOPT)
            } else {
                OptionalCopyableAnyTupleCopyableAny::from_v(
                    &mut rt::scoped(tuple_2::<CopyableAny, CopyableAny>::with_u_move_move(
                        optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::deref_mut_6(opts),
                        optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::deref_mut_6(opts_2),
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
        ret: *mut optional_2<TupleCopyableAnyCopyableAnyTupleCopyableAny, OptionalMoveBaseCopyableAnyTupleTupleI32>,
        this: *const Self,
        opts: *mut optional_2<
            TupleCopyableAnyCopyableAnyCopyableAny_2,
            OptionalMoveBaseCopyableAnyTupleCopyableAnyCopyableAny,
        >,
        opts_2: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
        mut opts_3: optional<i32>,
        mut opts_4: optional<bool>,
    ) {
        *ret = {
            if !optional_2::<
                TupleCopyableAnyCopyableAnyCopyableAny_2,
                OptionalMoveBaseCopyableAnyTupleCopyableAnyCopyableAny,
            >::to_bool_2(opts)
                || (!optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::to_bool(opts_2)
                    || (!opts_3.to_bool() || !opts_4.to_bool()))
            {
                optional_2::<TupleCopyableAnyCopyableAnyTupleCopyableAny, OptionalMoveBaseCopyableAnyTupleTupleI32>::from_nullopt_t(NULLOPT)
            } else {
                optional_2::<TupleCopyableAnyCopyableAnyTupleCopyableAny, OptionalMoveBaseCopyableAnyTupleTupleI32>::from_v(&mut rt::scoped(TupleCopyableAnyCopyableAnyTupleCopyableAny::with_u_copyable_any(optional_2::<TupleCopyableAnyCopyableAnyCopyableAny_2, OptionalMoveBaseCopyableAnyTupleCopyableAnyCopyableAny>::deref_mut_8(opts), optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::deref_mut_6(opts_2), optional::<i32>::deref_mut_3(&raw mut opts_3), optional::<bool>::deref_mut_3(&raw mut opts_4))).0)
            }
        };
    }
}

impl ParseWithDomainTupleClosureUsize_2<AggregateOfImplSourceModuleSpec> {
    #[inline]
    pub unsafe fn call_u8(
        ret: *mut OptionalU8TupleListTupleListTupleTuple,
        this: *const Self,
        opts: *mut optional_2<TupleElementOfImplCorpusTypeListU8, OptionalMoveBaseU8TupleListTupleListTuple>,
    ) {
        {
            rt::temp!(t, tuple<TupleElementOfImplCorpusTypeListU8>);
            if !optional_2::<TupleElementOfImplCorpusTypeListU8, OptionalMoveBaseU8TupleListTupleListTuple>::to_bool_2(
                opts,
            ) {
                *ret = OptionalU8TupleListTupleListTupleTuple::from_nullopt_t(NULLOPT);
            } else {
                tuple::<TupleElementOfImplCorpusTypeListU8>::construct_from_move(t.p(), optional_2::<TupleElementOfImplCorpusTypeListU8, OptionalMoveBaseU8TupleListTupleListTuple>::deref_mut_8(opts));
                OptionalU8TupleListTupleListTupleTuple::construct_from_v(ret, t.live());
            }
        }
    }
}

impl ParseWithDomainTupleClosureUsize_2<AggregateOfImplConstructorOfClosure> {
    #[inline]
    pub unsafe fn call_element_of_impl_corpus_type_tuple_variant_tuple_variant_tuple_optional(
        this: *const Self,
        mut opts: OptionalElementOfImplCorpusTypeTupleVariantTupleVariantTuple,
    ) -> optional_2<
        TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
        OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariantTupleTuple,
    > {
        if !OptionalElementOfImplCorpusTypeTupleVariantTupleVariantTuple::to_bool_5(&raw const opts) {
            optional_2::<
                TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
                OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariantTupleTuple,
            >::from_nullopt_t(NULLOPT)
        } else {
            optional_2::<TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType, OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariantTupleTuple>::from_v_3(&mut TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType::from_u_element_of_impl_corpus_type(OptionalElementOfImplCorpusTypeTupleVariantTupleVariantTuple::deref_mut_10(&raw mut opts)))
        }
    }
}

impl ParseWithDomainTupleClosureUsize_2<AggregateOfImplValueType> {
    #[inline]
    pub unsafe fn call_element_of_impl_corpus_type_tuple_optional(
        this: *const Self,
        mut opts: OptionalElementOfImplCorpusTypeTuple,
    ) -> OptionalElementOfImplCorpusTypeTupleTuple {
        if !opts.to_bool_3() {
            OptionalElementOfImplCorpusTypeTupleTuple::from_nullopt_t(NULLOPT)
        } else {
            OptionalElementOfImplCorpusTypeTupleTuple::from_v_move(tuple::<tuple<usize>>::from_u_2(
                *OptionalElementOfImplCorpusTypeTuple::deref_mut_7(&raw mut opts),
            ))
        }
    }
}

impl ParseWithDomainTupleClosure0String {
    #[inline]
    pub unsafe fn call_string(
        ret: *mut optional_2<TupleCopyableAnyStringBasicString, OptionalMoveBaseStringTupleCopyableAny>,
        this: *const Self,
        opts: *mut OptionalStringBasicString,
        opts_2: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
    ) {
        {
            rt::temp!(t, TupleCopyableAnyStringBasicString);
            if !OptionalStringBasicString::to_bool(opts)
                || !optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::to_bool(opts_2)
            {
                *ret = optional_2::<TupleCopyableAnyStringBasicString, OptionalMoveBaseStringTupleCopyableAny>::from_nullopt_t(NULLOPT);
            } else {
                TupleCopyableAnyStringBasicString::construct_with_u_move_2(
                    t.p(),
                    OptionalStringBasicString::deref_mut_6(opts),
                    optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::deref_mut_6(opts_2),
                );
                optional_2::<TupleCopyableAnyStringBasicString, OptionalMoveBaseStringTupleCopyableAny>::construct_from_v(ret, t.live());
            }
        }
    }
}

impl<Domain0: Copy, Domain1: Copy> ParseWithDomainTupleClosure0<Domain0, Domain1> {
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy>(
        this: *const Self,
        mut opts: optional<T>,
        mut opts_2: optional<U>,
    ) -> optional_2<tuple_2<T, U>, OptionalMoveBaseTrue<tuple_2<T, U>, __optional_copy_base<tuple_2<T, U>>>> {
        if !opts.to_bool() || !opts_2.to_bool() {
            optional_2::<tuple_2<T, U>, OptionalMoveBaseTrue<tuple_2<T, U>, __optional_copy_base<tuple_2<T, U>>>>::from_nullopt_t(NULLOPT)
        } else {
            optional_2::<tuple_2<T, U>, OptionalMoveBaseTrue<tuple_2<T, U>, __optional_copy_base<tuple_2<T, U>>>>::from_v_move(tuple_2::<T, U>::with_u(*optional::<T>::deref_mut_3(&raw mut opts), *optional::<U>::deref_mut_3(&raw mut opts_2)))
        }
    }
}

impl<Domain0: Copy> ParseWithDomainTupleClosure0<Domain0, Domain0> {
    #[inline]
    pub unsafe fn call_list_optional<T: Copy>(
        ret: *mut optional_2<
            tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
            __optional_move_base<
                tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
                __optional_destruct_base<tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>>,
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
    ) where
        tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>: rt::Destroy
            + ConstructCopy<
                *mut tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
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
            >,
    {
        {
            rt::temp!(t, tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>);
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
                    tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
                    __optional_move_base<
                        tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
                        __optional_destruct_base<tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>>,
                    >,
                >::from_nullopt_t(NULLOPT);
            } else {
                tuple_2::<list<T, allocator<T>>, list<T, allocator<T>>>::construct_with_u(
                    t.p(),
                    optional_2::<
                        list<T, allocator<T>>,
                        __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
                    >::deref_mut_6(opts),
                    optional_2::<
                        list<T, allocator<T>>,
                        __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
                    >::deref_mut_6(opts_2),
                );
                optional_2::<
                    tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
                    __optional_move_base<
                        tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
                        __optional_destruct_base<tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>>,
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
    ) -> optional_2<
        TupleElementOfImplCorpusTypeElementOfImplCorpusType_3,
        OptionalMoveBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType,
    > {
        if !opts.to_bool() || (!opts_2.to_bool() || !opts_3.to_bool()) {
            optional_2::<
                TupleElementOfImplCorpusTypeElementOfImplCorpusType_3,
                OptionalMoveBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType,
            >::from_nullopt_t(NULLOPT)
        } else {
            optional_2::<
                TupleElementOfImplCorpusTypeElementOfImplCorpusType_3,
                OptionalMoveBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType,
            >::from_v_3(&mut TupleElementOfImplCorpusTypeElementOfImplCorpusType_3::with_u(
                *optional::<usize>::deref_mut_3(&raw mut opts),
                *optional::<usize>::deref_mut_3(&raw mut opts_2),
                *optional::<u8>::deref_mut_3(&raw mut opts_3),
            ))
        }
    }
}

impl ParseWithDomainTupleClosureOpKindElementOfImpl {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        mut opts: optional<usize>,
        mut opts_2: optional<usize>,
        mut opts_3: optional<usize>,
        mut opts_4: optional<u8>,
    ) -> optional_2<
        TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2,
        OptionalMoveBaseElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType,
    > {
        if !opts.to_bool() || (!opts_2.to_bool() || (!opts_3.to_bool() || !opts_4.to_bool())) {
            optional_2::<
                TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2,
                OptionalMoveBaseElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType,
            >::from_nullopt_t(NULLOPT)
        } else {
            optional_2::<
                TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2,
                OptionalMoveBaseElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType,
            >::from_v_3(&mut TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2::with_u(
                *optional::<usize>::deref_mut_3(&raw mut opts),
                *optional::<usize>::deref_mut_3(&raw mut opts_2),
                *optional::<usize>::deref_mut_3(&raw mut opts_3),
                *optional::<u8>::deref_mut_3(&raw mut opts_4),
            ))
        }
    }
}

impl ParseWithDomainTupleClosureFloat32Domain {
    #[inline]
    pub unsafe fn call_wasm_opcode(
        ret: *mut optional_2<
            TupleCopyableAnyElementOfImplCorpusType_2,
            OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny,
        >,
        this: *const Self,
        mut opts: optional<usize>,
        opts_2: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
        opts_3: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
    ) {
        *ret = {
            if !opts.to_bool()
                || (!optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::to_bool(opts_2)
                    || !optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::to_bool(opts_3))
            {
                optional_2::<
                    TupleCopyableAnyElementOfImplCorpusType_2,
                    OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny,
                >::from_nullopt_t(NULLOPT)
            } else {
                optional_2::<
                    TupleCopyableAnyElementOfImplCorpusType_2,
                    OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny,
                >::from_v(
                    &mut rt::scoped(TupleCopyableAnyElementOfImplCorpusType_2::with_u_copyable_any(
                        *optional::<usize>::deref_mut_3(&raw mut opts),
                        optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::deref_mut_6(opts_2),
                        optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::deref_mut_6(opts_3),
                    ))
                    .0,
                )
            }
        };
    }
}

impl ParseWithDomainTupleClosure0WasmOpcode {
    #[inline]
    pub unsafe fn call_element_of_impl_corpus_type_optional(
        ret: *mut OptionalElementOfImplCorpusTypeTupleCopyableAny,
        this: *const Self,
        mut opts: optional<usize>,
        opts_2: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
    ) {
        *ret = {
            if !opts.to_bool() || !optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::to_bool(opts_2) {
                OptionalElementOfImplCorpusTypeTupleCopyableAny::from_nullopt_t(NULLOPT)
            } else {
                OptionalElementOfImplCorpusTypeTupleCopyableAny::from_v(
                    &mut rt::scoped(
                        tuple_2::<ElementOfImplCorpusType, CopyableAny>::with_u_element_of_impl_corpus_type(
                            *optional::<usize>::deref_mut_3(&raw mut opts),
                            optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::deref_mut_6(opts_2),
                        ),
                    )
                    .0,
                )
            }
        };
    }
}

impl ParseWithDomainTupleClosureSimd128ArrayAggregateOfImpl {
    #[inline]
    pub unsafe fn call(
        ret: *mut optional_2<TupleCopyableAnyTupleCopyableAny, OptionalMoveBaseElementOfImplCorpusTypeTupleBool>,
        this: *const Self,
        mut opts: optional<usize>,
        opts_2: *mut optional_2<
            TupleCopyableAnyCopyableAny_2,
            OptionalMoveBaseCopyableAnyTupleCopyableAnyCopyableAny_2,
        >,
        mut opts_3: optional<i32>,
        mut opts_4: optional<bool>,
    ) {
        *ret = {
            if !opts.to_bool()
                || (!optional_2::<
                    TupleCopyableAnyCopyableAny_2,
                    OptionalMoveBaseCopyableAnyTupleCopyableAnyCopyableAny_2,
                >::to_bool(opts_2)
                    || (!opts_3.to_bool() || !opts_4.to_bool()))
            {
                optional_2::<TupleCopyableAnyTupleCopyableAny, OptionalMoveBaseElementOfImplCorpusTypeTupleBool>::from_nullopt_t(NULLOPT)
            } else {
                optional_2::<TupleCopyableAnyTupleCopyableAny, OptionalMoveBaseElementOfImplCorpusTypeTupleBool>::from_v(
                    &mut rt::scoped(TupleCopyableAnyTupleCopyableAny::with_u_copyable_any_tuple(
                        *optional::<usize>::deref_mut_3(&raw mut opts),
                        optional_2::<
                            TupleCopyableAnyCopyableAny_2,
                            OptionalMoveBaseCopyableAnyTupleCopyableAnyCopyableAny_2,
                        >::deref_mut_6(opts_2),
                        optional::<i32>::deref_mut_3(&raw mut opts_3),
                        optional::<bool>::deref_mut_3(&raw mut opts_4),
                    ))
                    .0,
                )
            }
        };
    }
}

impl ParseWithDomainTupleClosureWasmOpcodeElementOfImplUsize {
    #[inline]
    pub unsafe fn call(
        ret: *mut optional_2<
            TupleElementOfImplCorpusTypeCopyableAny_2,
            OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny_3,
        >,
        this: *const Self,
        mut opts: optional<usize>,
        mut opts_2: optional<usize>,
        opts_3: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
        opts_4: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
    ) {
        *ret = {
            if !opts.to_bool()
                || (!opts_2.to_bool()
                    || (!optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::to_bool(opts_3)
                        || !optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::to_bool(opts_4)))
            {
                optional_2::<
                    TupleElementOfImplCorpusTypeCopyableAny_2,
                    OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny_3,
                >::from_nullopt_t(NULLOPT)
            } else {
                optional_2::<
                    TupleElementOfImplCorpusTypeCopyableAny_2,
                    OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny_3,
                >::from_v(
                    &mut rt::scoped(TupleElementOfImplCorpusTypeCopyableAny_2::with_u_element_of_impl_corpus_type(
                        *optional::<usize>::deref_mut_3(&raw mut opts),
                        *optional::<usize>::deref_mut_3(&raw mut opts_2),
                        optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::deref_mut_6(opts_3),
                        optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::deref_mut_6(opts_4),
                    ))
                    .0,
                )
            }
        };
    }
}

impl ParseWithDomainTupleClosureUsizeU8ArrayAggregateOfImpl {
    #[inline]
    pub unsafe fn call(
        ret: *mut optional_2<
            TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
            OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAnyTuple,
        >,
        this: *const Self,
        mut opts: optional<usize>,
        mut opts_2: optional<usize>,
        mut opts_3: optional<usize>,
        opts_4: *mut optional_2<
            TupleCopyableAnyCopyableAnyCopyableAny_2,
            OptionalMoveBaseCopyableAnyTupleCopyableAnyCopyableAny,
        >,
        mut opts_5: OptionalU8Array,
        mut opts_6: OptionalU8Array,
        mut opts_7: OptionalU8Array,
        mut opts_8: OptionalU8Array,
        mut opts_9: OptionalU8Array,
        mut opts_10: OptionalU8Array,
        mut opts_11: optional<i32>,
        mut opts_12: optional<bool>,
    ) {
        {
            rt::temp!(t, TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny);
            if !opts.to_bool()
                || (!opts_2.to_bool()
                    || (!opts_3.to_bool()
                        || (!optional_2::<
                            TupleCopyableAnyCopyableAnyCopyableAny_2,
                            OptionalMoveBaseCopyableAnyTupleCopyableAnyCopyableAny,
                        >::to_bool_2(opts_4)
                            || (!OptionalU8Array::to_bool_2(&raw const opts_5)
                                || (!OptionalU8Array::to_bool_2(&raw const opts_6)
                                    || (!OptionalU8Array::to_bool_2(&raw const opts_7)
                                        || (!OptionalU8Array::to_bool_2(&raw const opts_8)
                                            || (!OptionalU8Array::to_bool_2(&raw const opts_9)
                                                || (!OptionalU8Array::to_bool_2(&raw const opts_10)
                                                    || (!opts_11.to_bool() || !opts_12.to_bool()))))))))))
            {
                optional_2::<
                    TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
                    OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAnyTuple,
                >::construct_from_nullopt_t(ret, NULLOPT);
            } else {
                TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny::construct_with_u::<
                    ElementOfImplCorpusType,
                    *mut array<u8, 16>,
                    *mut i32,
                    *mut bool,
                >(
                    t.p(),
                    *optional::<usize>::deref_mut_3(&raw mut opts),
                    *optional::<usize>::deref_mut_3(&raw mut opts_2),
                    *optional::<usize>::deref_mut_3(&raw mut opts_3),
                    optional_2::<
                        TupleCopyableAnyCopyableAnyCopyableAny_2,
                        OptionalMoveBaseCopyableAnyTupleCopyableAnyCopyableAny,
                    >::deref_mut_8(opts_4),
                    OptionalU8Array::deref_mut_4(&raw mut opts_5),
                    OptionalU8Array::deref_mut_4(&raw mut opts_6),
                    OptionalU8Array::deref_mut_4(&raw mut opts_7),
                    OptionalU8Array::deref_mut_4(&raw mut opts_8),
                    OptionalU8Array::deref_mut_4(&raw mut opts_9),
                    OptionalU8Array::deref_mut_4(&raw mut opts_10),
                    optional::<i32>::deref_mut_3(&raw mut opts_11),
                    optional::<bool>::deref_mut_3(&raw mut opts_12),
                );
                optional_2::<
                    TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
                    OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAnyTuple,
                >::construct_from_v(ret, t.live());
            }
        }
    }
}

impl ParseWithDomainTupleClosureUsizeI32 {
    #[inline]
    pub unsafe fn call(
        ret: *mut optional_2<
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
            OptionalMoveBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType_2,
        >,
        this: *const Self,
        mut opts: optional<usize>,
        mut opts_2: optional<usize>,
        mut opts_3: optional<usize>,
        mut opts_4: optional<usize>,
        opts_5: *mut OptionalCopyableAnyTupleCopyableAny,
        mut opts_6: optional<VariantI32>,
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
                                || (!optional::<VariantI32>::to_bool_2(&raw const opts_6)
                                    || (!opts_7.to_bool() || (!opts_8.to_bool() || !opts_9.to_bool())))))))
            {
                optional_2::<
                    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
                    OptionalMoveBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType_2,
                >::from_nullopt_t(NULLOPT)
            } else {
                optional_2::<
                    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
                    OptionalMoveBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType_2,
                >::from_v(
                    &mut rt::scoped(TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny::with_u(
                        *optional::<usize>::deref_mut_3(&raw mut opts),
                        *optional::<usize>::deref_mut_3(&raw mut opts_2),
                        *optional::<usize>::deref_mut_3(&raw mut opts_3),
                        *optional::<usize>::deref_mut_3(&raw mut opts_4),
                        OptionalCopyableAnyTupleCopyableAny::deref_mut_6(opts_5),
                        optional::<VariantI32>::deref_mut_4(&raw mut opts_6),
                        optional::<u8>::deref_mut_3(&raw mut opts_7),
                        optional::<i32>::deref_mut_3(&raw mut opts_8),
                        optional::<bool>::deref_mut_3(&raw mut opts_9),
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
    ) -> optional_2<TupleElementOfImplCorpusTypeU8U8, OptionalMoveBaseElementOfImplCorpusTypeTupleU8U8> {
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
            optional_2::<TupleElementOfImplCorpusTypeU8U8, OptionalMoveBaseElementOfImplCorpusTypeTupleU8U8>::from_nullopt_t(NULLOPT)
        } else {
            optional_2::<TupleElementOfImplCorpusTypeU8U8, OptionalMoveBaseElementOfImplCorpusTypeTupleU8U8>::from_v_3(
                &mut TupleElementOfImplCorpusTypeU8U8::new(
                    *optional::<usize>::deref_mut_3(&raw mut opts),
                    *optional::<usize>::deref_mut_3(&raw mut opts_2),
                    *optional::<u8>::deref_mut_3(&raw mut opts_3),
                    *optional::<u8>::deref_mut_3(&raw mut opts_4),
                    *optional::<usize>::deref_mut_3(&raw mut opts_5),
                    *optional::<usize>::deref_mut_3(&raw mut opts_6),
                    *optional::<u8>::deref_mut_3(&raw mut opts_7),
                    *optional::<u8>::deref_mut_3(&raw mut opts_8),
                    *optional::<usize>::deref_mut_3(&raw mut opts_9),
                    *optional::<u8>::deref_mut_3(&raw mut opts_10),
                    *optional::<bool>::deref_mut_3(&raw mut opts_11),
                    *optional::<usize>::deref_mut_3(&raw mut opts_12),
                    *optional::<bool>::deref_mut_3(&raw mut opts_13),
                ),
            )
        }
    }
}

impl ParseWithDomainTupleClosureArbitraryBinopStructureClosureMapImpl {
    #[inline]
    pub unsafe fn call_i32(
        this: *const Self,
        mut opts: optional<i32>,
        mut opts_2: optional<i32>,
        mut opts_3: OptionalI32Tuple,
    ) -> optional_2<TupleI32I32Tuple, OptionalMoveBaseI32TupleI32> {
        if !opts.to_bool() || (!opts_2.to_bool() || !opts_3.to_bool_3()) {
            optional_2::<TupleI32I32Tuple, OptionalMoveBaseI32TupleI32>::from_nullopt_t(NULLOPT)
        } else {
            optional_2::<TupleI32I32Tuple, OptionalMoveBaseI32TupleI32>::from_v_move(TupleI32I32Tuple::with_u(
                *optional::<i32>::deref_mut_3(&raw mut opts),
                *optional::<i32>::deref_mut_3(&raw mut opts_2),
                *OptionalI32Tuple::deref_mut_7(&raw mut opts_3),
            ))
        }
    }
}

impl ParseWithDomainTupleClosure0<OneOfImplConstructorOfClosure, ArbitraryImplBool> {
    #[inline]
    pub unsafe fn call_element_of_impl_corpus_type_tuple_variant_tuple_variant_optional(
        this: *const Self,
        mut opts: optional_2<
            VariantElementOfImplCorpusTypeTupleTuple,
            OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariant,
        >,
        mut opts_2: optional<bool>,
    ) -> OptionalElementOfImplCorpusTypeTupleVariantTupleVariantTuple {
        if !optional_2::<
            VariantElementOfImplCorpusTypeTupleTuple,
            OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariant,
        >::to_bool_5(&raw const opts)
            || !opts_2.to_bool()
        {
            OptionalElementOfImplCorpusTypeTupleVariantTupleVariantTuple::from_nullopt_t(NULLOPT)
        } else {
            OptionalElementOfImplCorpusTypeTupleVariantTupleVariantTuple::from_v_3(&mut tuple_2::<
                VariantElementOfImplCorpusTypeTupleTuple,
                bool,
            >::with_u_move_3(
                optional_2::<
                    VariantElementOfImplCorpusTypeTupleTuple,
                    OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariant,
                >::deref_mut_10(&raw mut opts),
                *optional::<bool>::deref_mut_3(&raw mut opts_2),
            ))
        }
    }
}

impl ParseWithDomainTupleClosureEdgeSpecVectorSequenceContainerOfImpl {
    #[inline]
    pub unsafe fn call(
        ret: *mut optional_2<
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8,
            OptionalMoveBaseU8TupleListTuple,
        >,
        this: *const Self,
        opts: *mut optional_2<ListU8TupleAllocator, OptionalMoveBaseU8TupleList>,
        mut opts_2: optional<usize>,
        mut opts_3: optional<u8>,
        mut opts_4: optional_2<
            TupleElementOfImplCorpusTypeElementOfImplCorpusType_3,
            OptionalMoveBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType,
        >,
        opts_5: *mut optional_2<
            ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType,
            OptionalMoveBaseElementOfImplCorpusTypeTupleListElementOfImplCorpusType,
        >,
    ) {
        {
            rt::temp!(t, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8);
            if !optional_2::<ListU8TupleAllocator, OptionalMoveBaseU8TupleList>::to_bool(opts)
                || (!opts_2.to_bool()
                    || (!opts_3.to_bool()
                        || (!optional_2::<
                            TupleElementOfImplCorpusTypeElementOfImplCorpusType_3,
                            OptionalMoveBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType,
                        >::to_bool_4(&raw const opts_4)
                            || !optional_2::<
                                ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType,
                                OptionalMoveBaseElementOfImplCorpusTypeTupleListElementOfImplCorpusType,
                            >::to_bool(opts_5))))
            {
                *ret = optional_2::<
                    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8,
                    OptionalMoveBaseU8TupleListTuple,
                >::from_nullopt_t(NULLOPT);
            } else {
                TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8::construct(
                    t.p(),
                    optional_2::<ListU8TupleAllocator, OptionalMoveBaseU8TupleList>::deref_mut_6(opts),
                    optional::<usize>::deref_mut_3(&raw mut opts_2),
                    optional::<u8>::deref_mut_3(&raw mut opts_3),
                    optional_2::<
                        TupleElementOfImplCorpusTypeElementOfImplCorpusType_3,
                        OptionalMoveBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType,
                    >::deref_mut_9(&raw mut opts_4),
                    optional_2::<
                        ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType,
                        OptionalMoveBaseElementOfImplCorpusTypeTupleListElementOfImplCorpusType,
                    >::deref_mut_6(opts_5),
                );
                optional_2::<
                    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8,
                    OptionalMoveBaseU8TupleListTuple,
                >::construct_from_v(ret, t.live());
            }
        }
    }
}

impl<Domain0: Copy, Domain1: Copy, Domain2: Copy> ParseWithDomainTupleClosureUsize<Domain0, Domain1, Domain2> {
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, V: Copy>(
        ret: *mut optional_2<
            tuple_3<T, U, V>,
            __optional_move_base<tuple_3<T, U, V>, __optional_destruct_base<tuple_3<T, U, V>>>,
        >,
        this: *const Self,
        opts: *mut optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>,
        opts_2: *mut optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>,
        opts_3: *mut optional_2<V, __optional_move_base<V, __optional_destruct_base<V>>>,
    ) where
        tuple_3<T, U, V>: rt::Destroy
            + crate::lib::tuple::Construct<*mut T, *mut U, V>
            + ConstructCopy<*mut tuple_3<T, U, V>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        {
            rt::temp!(t, tuple_3<T, U, V>);
            if !optional_2::<T, __optional_move_base<T, __optional_destruct_base<T>>>::to_bool(opts)
                || (!optional_2::<U, __optional_move_base<U, __optional_destruct_base<U>>>::to_bool(opts_2)
                    || !optional_2::<V, __optional_move_base<V, __optional_destruct_base<V>>>::to_bool(opts_3))
            {
                *ret = optional_2::<
                    tuple_3<T, U, V>,
                    __optional_move_base<tuple_3<T, U, V>, __optional_destruct_base<tuple_3<T, U, V>>>,
                >::from_nullopt_t(NULLOPT);
            } else {
                <tuple_3<T, U, V> as crate::lib::tuple::Construct<*mut T, *mut U, V>>::construct(
                    t.p(),
                    optional_2::<T, __optional_move_base<T, __optional_destruct_base<T>>>::deref_mut_6(opts),
                    optional_2::<U, __optional_move_base<U, __optional_destruct_base<U>>>::deref_mut_6(opts_2),
                    optional_2::<V, __optional_move_base<V, __optional_destruct_base<V>>>::deref_mut_6(opts_3),
                );
                optional_2::<
                    tuple_3<T, U, V>,
                    __optional_move_base<tuple_3<T, U, V>, __optional_destruct_base<tuple_3<T, U, V>>>,
                >::construct_from_v(ret, t.live());
            }
        }
    }
}

impl ParseWithDomainTupleClosure0SubType {
    #[inline]
    pub unsafe fn call_tuple(
        ret: *mut OptionalTupleListTupleVariantTupleListTuple,
        this: *const Self,
        opts: *mut optional_2<ListVariant, OptionalMoveBaseVariantTupleListTupleVariantTupleList>,
        mut opts_2: optional<usize>,
    ) {
        {
            rt::temp!(t, tuple_2<ListVariant, ElementOfImplCorpusType>);
            if !optional_2::<ListVariant, OptionalMoveBaseVariantTupleListTupleVariantTupleList>::to_bool(opts)
                || !opts_2.to_bool()
            {
                *ret = OptionalTupleListTupleVariantTupleListTuple::from_nullopt_t(NULLOPT);
            } else {
                tuple_2::<ListVariant, ElementOfImplCorpusType>::construct_with_u_move_3(
                    t.p(),
                    optional_2::<ListVariant, OptionalMoveBaseVariantTupleListTupleVariantTupleList>::deref_mut_6(opts),
                    optional::<usize>::deref_mut_3(&raw mut opts_2),
                );
                OptionalTupleListTupleVariantTupleListTuple::construct_from_v(ret, t.live());
            }
        }
    }
}

impl ParseWithDomainTupleClosureNullability {
    #[inline]
    pub unsafe fn call_generic_kind(
        this: *const Self,
        mut opts: optional<VariantU32ElementOfImplCorpusType>,
        mut opts_2: optional<usize>,
        mut opts_3: optional<usize>,
    ) -> optional_2<
        TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant,
        OptionalMoveBaseElementOfImplCorpusTypeVariantTuple,
    > {
        if !optional::<VariantU32ElementOfImplCorpusType>::to_bool_2(&raw const opts)
            || (!opts_2.to_bool() || !opts_3.to_bool())
        {
            optional_2::<
                TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant,
                OptionalMoveBaseElementOfImplCorpusTypeVariantTuple,
            >::from_nullopt_t(NULLOPT)
        } else {
            optional_2::<
                TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant,
                OptionalMoveBaseElementOfImplCorpusTypeVariantTuple,
            >::from_v_3(&mut TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant::with_u(
                *optional::<VariantU32ElementOfImplCorpusType>::deref_mut_4(&raw mut opts),
                *optional::<usize>::deref_mut_3(&raw mut opts_2),
                *optional::<usize>::deref_mut_3(&raw mut opts_3),
            ))
        }
    }
}

impl ParseWithDomainTupleClosureU32ElementOfImplOneOfImpl {
    #[inline]
    pub unsafe fn call_function_type(
        ret: *mut optional_2<TupleBoolElementOfImplCorpusType, OptionalMoveBaseTupleVariantTupleListTupleVariantTuple>,
        this: *const Self,
        opts: *mut optional_2<
            VariantTupleVariantTupleVariantTupleListTuple,
            OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleListTupleVariant,
        >,
        mut opts_2: optional<bool>,
        mut opts_3: optional<VariantU32ElementOfImplCorpusType>,
    ) {
        {
            rt::temp!(t, TupleBoolElementOfImplCorpusType);
            if !optional_2::<
                VariantTupleVariantTupleVariantTupleListTuple,
                OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleListTupleVariant,
            >::to_bool_2(opts)
                || (!opts_2.to_bool() || !optional::<VariantU32ElementOfImplCorpusType>::to_bool_2(&raw const opts_3))
            {
                *ret = optional_2::<
                    TupleBoolElementOfImplCorpusType,
                    OptionalMoveBaseTupleVariantTupleListTupleVariantTuple,
                >::from_nullopt_t(NULLOPT);
            } else {
                TupleBoolElementOfImplCorpusType::construct_with_u_element_of_impl_corpus_type(
                    t.p(),
                    optional_2::<
                        VariantTupleVariantTupleVariantTupleListTuple,
                        OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleListTupleVariant,
                    >::deref_mut_8(opts),
                    optional::<bool>::deref_mut_3(&raw mut opts_2),
                    optional::<VariantU32ElementOfImplCorpusType>::deref_mut_4(&raw mut opts_3),
                );
                optional_2::<TupleBoolElementOfImplCorpusType, OptionalMoveBaseTupleVariantTupleListTupleVariantTuple>::construct_from_v(ret, t.live());
            }
        }
    }
}

impl ParseWithDomainTupleClosureUsize_2<VariantOfImplNumType> {
    #[inline]
    pub unsafe fn call_element_of_impl_corpus_type_tuple_variant_optional(
        this: *const Self,
        mut opts: optional_2<
            VariantElementOfImplCorpusTypeVariantTuple,
            OptionalMoveBaseElementOfImplCorpusTypeTupleVariant,
        >,
    ) -> OptionalElementOfImplCorpusTypeTupleVariantTuple {
        if !optional_2::<VariantElementOfImplCorpusTypeVariantTuple, OptionalMoveBaseElementOfImplCorpusTypeTupleVariant>::to_bool_4(&raw const opts) { OptionalElementOfImplCorpusTypeTupleVariantTuple::from_nullopt_t(NULLOPT) } else { OptionalElementOfImplCorpusTypeTupleVariantTuple::from_v_3(&mut tuple::<VariantElementOfImplCorpusTypeVariantTuple>::from_u_move_2(optional_2::<VariantElementOfImplCorpusTypeVariantTuple, OptionalMoveBaseElementOfImplCorpusTypeTupleVariant>::deref_mut_9(&raw mut opts))) }
    }
}

pub type ParseWithDomainTupleClosureU8_2 =
    ParseWithDomainTupleClosure_3<ElementOfImpl<ThenSettleKind>, ElementOfImpl<OpKind>, ArbitraryImpl<u8>>;

pub type ParseWithDomainTupleClosureStructType =
    ParseWithDomainTupleClosure_3<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>;

pub type ParseWithDomainTupleClosureU8Vector =
    ParseWithDomainTupleClosure_3<InGrammarImpl, Domain<FlagsPropertyHandlerFlags>, Domain<VectorWasmType>>;

pub type ParseWithDomainTupleClosureSimd128Simd128Domain =
    ParseWithDomainTupleClosure_4<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>;

pub type ParseWithDomainTupleClosureDriverActionKind =
    ParseWithDomainTupleClosure_2<ElementOfImpl<DriverActionKind>, ArbitraryImpl<u8>>;

pub type ParseWithDomainTupleClosureNo = ParseWithDomainTupleClosure_4<
    AggregateOfImplSimd128DomainSimd128Domain,
    Domain<FuzzExtMulPairwiseTree>,
    InRangeImpl<i32>,
    ArbitraryImplBool,
>;

pub type ParseWithDomainTupleClosureI8 = ParseWithDomainTupleClosure_2<ArbitraryImplString, Domain<Value>>;

pub type ParseWithDomainTupleClosureU8 = ParseWithDomainTupleClosure_2<ArbitraryImpl<u8>, ElementOfImpl<EdgeKind>>;

pub type ParseWithDomainTupleClosureSubType = ParseWithDomainTupleClosure_2<
    SequenceContainerOfImplConstructorOfClosureSubType,
    ElementOfImpl<bool, VectorBoolAllocator>,
>;

pub type ParseWithDomainTupleClosureWasmOpcode = ParseWithDomainTupleClosure_4<
    ElementOfImplWasmOpcode,
    ElementOfImplWasmOpcode,
    Domain<Simd128>,
    FilterImpl<VectorFuzzBinopOpAllocator>,
>;

pub type ParseWithDomainTupleClosureU32InRangeImpl =
    ParseWithDomainTupleClosure_3<VariantOfImplGenericKind, ElementOfImplSharedFlag, ElementOfImpl<Nullability>>;

pub type ParseWithDomainTupleClosureOpKind = ParseWithDomainTupleClosure_4<
    ElementOfImpl<WrapperKind>,
    ElementOfImpl<OpKind>,
    ElementOfImpl<OpKind>,
    ArbitraryImpl<u8>,
>;

pub type ParseWithDomainTupleClosureU16Vector =
    ParseWithDomainTupleClosure_3<InGrammarImpl, Domain<FlagsPropertyHandlerFlags>, Domain<VectorU16Allocator>>;

pub type ParseWithDomainTupleClosureSimd128Array = ParseWithDomainTupleClosure_4<
    ElementOfImplWasmOpcode,
    AggregateOfImplSimd128Domain,
    InRangeImpl<i32>,
    ArbitraryImplBool,
>;

pub type ParseWithDomainTupleClosureArbitraryBinopStructureClosure =
    ParseWithDomainTupleClosure_3<InRangeImpl<i32>, InRangeImpl<i32>, MapImplI32>;

pub type ParseWithDomainTupleClosureStringLess = ParseWithDomainTupleClosure<
    AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringArbitraryImplStringPair>,
>;

pub type ParseWithDomainTupleClosureWasmOpcode_2 =
    ParseWithDomainTupleClosure_2<ElementOfImplWasmOpcode, Domain<Float32>>;

pub type ParseWithDomainTupleClosureSimd128 = ParseWithDomainTupleClosure_2<Domain<Simd128>, Domain<Simd128>>;

pub type ParseWithDomainTupleClosureSimd128Simd128 =
    ParseWithDomainTupleClosure_3<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>;

pub type ParseWithDomainTupleClosureFloat32 =
    ParseWithDomainTupleClosure_3<ElementOfImplWasmOpcode, Domain<Float32>, Domain<Float32>>;

pub type ParseWithDomainTupleClosureSyntheticModuleKind = ParseWithDomainTupleClosure_3<
    SequenceContainerOfImplSourceModuleSpec,
    SequenceContainerOfImplSyntheticModuleKind,
    SequenceContainerOfImplDriverActionSpec,
>;

impl
    domain_core::Call_3<
        optional_2<TupleCopyableAnyCopyableAnyCopyableAny_2, OptionalMoveBaseCopyableAnyTupleCopyableAnyCopyableAny>,
    > for ParseWithDomainTupleClosureSimd128Simd128Domain
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut optional_2<
            TupleCopyableAnyCopyableAnyCopyableAny_2,
            OptionalMoveBaseCopyableAnyTupleCopyableAnyCopyableAny,
        >,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        ParseWithDomainTupleClosureSimd128Simd128Domain::call(ret, this, i, i_2, i_3, i_4)
    }
}

impl<V: Copy, Domain0: Copy, T: Copy, U: Copy>
    domain_core::Call_2<
        optional_2<
            tuple_3<V, CopyableAny, CopyableAny>,
            __optional_move_base<
                tuple_3<V, CopyableAny, CopyableAny>,
                __optional_destruct_base<tuple_3<V, CopyableAny, CopyableAny>>,
            >,
        >,
        (),
    > for ParseWithDomainTupleClosure_3<Domain0, Domain<T>, Domain<U>>
where
    optional_2<V, __optional_move_base<V, __optional_destruct_base<V>>>: rt::Destroy,
    ParseWithDomainTupleClosureUsize<Domain0, Domain<T>, Domain<U>>: Call_3<
            V,
            CopyableAny,
            CopyableAny,
            optional_2<V, __optional_move_base<V, __optional_destruct_base<V>>>,
            optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
            optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
        >,
    Domain0: ParseCorpus<V, __optional_move_base<V, __optional_destruct_base<V>>, (), ()>,
    Domain<T>: ParseCorpus<CopyableAny, OptionalMoveBaseCopyableAny, (), ()>,
    Domain<U>: ParseCorpus<CopyableAny, OptionalMoveBaseCopyableAny, (), ()>,
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut optional_2<
            tuple_3<V, CopyableAny, CopyableAny>,
            __optional_move_base<
                tuple_3<V, CopyableAny, CopyableAny>,
                __optional_destruct_base<tuple_3<V, CopyableAny, CopyableAny>>,
            >,
        >,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        ParseWithDomainTupleClosure_3::<Domain0, Domain<T>, Domain<U>>::call::<V>(ret, this, i, i_2, i_3)
    }
}

impl domain_core::Call<OptionalCopyableAnyTupleCopyableAny, (), ()> for ParseWithDomainTupleClosureSimd128 {
    #[inline(always)]
    unsafe fn call(
        ret: *mut OptionalCopyableAnyTupleCopyableAny,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) {
        ParseWithDomainTupleClosureSimd128::call_simd128(ret, this, i, i_2)
    }
}

impl
    domain_core::Call_3<
        optional_2<TupleCopyableAnyCopyableAnyTupleCopyableAny, OptionalMoveBaseCopyableAnyTupleTupleI32>,
    > for ParseWithDomainTupleClosureNo
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut optional_2<TupleCopyableAnyCopyableAnyTupleCopyableAny, OptionalMoveBaseCopyableAnyTupleTupleI32>,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        ParseWithDomainTupleClosureNo::call(ret, this, i, i_2, i_3, i_4)
    }
}

impl<T: Copy, Domain0: Copy, U: Copy>
    Call_5<optional_2<tuple<T>, OptionalMoveBaseTrue<tuple<T>, __optional_copy_base<tuple<T>>>>, U, ()>
    for ParseWithDomainTupleClosure<Domain0>
where
    ParseWithDomainTupleClosureUsize_2<Domain0>: Call<U, T>,
    Domain0: ParseCorpus_2<U>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> optional_2<tuple<T>, OptionalMoveBaseTrue<tuple<T>, __optional_copy_base<tuple<T>>>> {
        ParseWithDomainTupleClosure::<Domain0>::call_usize_3::<T, U>(this, i)
    }
}

impl domain_core::Call<optional_2<TupleCopyableAnyStringBasicString, OptionalMoveBaseStringTupleCopyableAny>, (), ()>
    for ParseWithDomainTupleClosureI8
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut optional_2<TupleCopyableAnyStringBasicString, OptionalMoveBaseStringTupleCopyableAny>,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) {
        ParseWithDomainTupleClosureI8::call_string(ret, this, i, i_2)
    }
}

impl<T: Copy, Domain0: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    Call_6<optional_2<tuple<T>, __optional_move_base<tuple<T>, __optional_destruct_base<tuple<T>>>>, U, V, W, X>
    for ParseWithDomainTupleClosure<Domain0>
where
    tuple<T>: rt::Destroy + ConstructCopy<*mut tuple<T>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    T: rt::Destroy
        + ConstructCopy<*mut T, 0, (), (), (), (), (), (), (), (), (), (), 0>
        + Construct
        + Insert<W>
        + End<W>,
    optional_2<W, X>: rt::Destroy + ToBool + Deref<W>,
    optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>: rt::Destroy,
    V: ParseCorpus<W, X, (), ()>,
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut optional_2<tuple<T>, __optional_move_base<tuple<T>, __optional_destruct_base<tuple<T>>>>,
        this: *const Self,
        i: integral_constant<usize>,
    ) {
        ParseWithDomainTupleClosure::<Domain0>::call_usize_5::<T, U, V, W, X>(ret, this, i)
    }
}

impl<T: Copy, Domain0: Copy, U: Copy, V: Copy>
    domain_core::Call<
        optional_2<
            tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
            __optional_move_base<
                tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
                __optional_destruct_base<tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>>,
            >,
        >,
        U,
        V,
    > for ParseWithDomainTupleClosure_2<Domain0, Domain0>
where
    tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>: rt::Destroy
        + ConstructCopy<
            *mut tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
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
        >,
    optional_2<
        list<T, allocator<T>>,
        __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
    >: rt::Destroy,
    ContainerOfImplBase<Domain0, U, V, list<T, allocator<T>>>: container_of_impl::ParseCorpus_2<T>,
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut optional_2<
            tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
            __optional_move_base<
                tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
                __optional_destruct_base<tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>>,
            >,
        >,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) {
        ParseWithDomainTupleClosure_2::<Domain0, Domain0>::call::<T, U, V>(ret, this, i, i_2)
    }
}

impl<T: Copy, U: Copy, Domain0: Copy, Domain1: Copy, V: Copy, W: Copy>
    aggregate_of_impl::Call<
        optional_2<tuple_2<T, U>, OptionalMoveBaseTrue<tuple_2<T, U>, __optional_copy_base<tuple_2<T, U>>>>,
        V,
        W,
    > for ParseWithDomainTupleClosure_2<Domain0, Domain1>
where
    ParseWithDomainTupleClosure0<Domain0, Domain1>: Call_2<V, U, T, optional<U>>,
    Domain0: ParseCorpus_2<V>,
    IRObject: ToCorpus<U>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) -> optional_2<tuple_2<T, U>, OptionalMoveBaseTrue<tuple_2<T, U>, __optional_copy_base<tuple_2<T, U>>>> {
        ParseWithDomainTupleClosure_2::<Domain0, Domain1>::call_usize::<T, U, V, W>(this, i, i_2)
    }
}

impl
    aggregate_of_impl::Call_2<
        optional_2<
            TupleElementOfImplCorpusTypeElementOfImplCorpusType_3,
            OptionalMoveBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType,
        >,
    > for ParseWithDomainTupleClosureU8_2
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) -> optional_2<
        TupleElementOfImplCorpusTypeElementOfImplCorpusType_3,
        OptionalMoveBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType,
    > {
        ParseWithDomainTupleClosureU8_2::call_then_settle_kind(this, i, i_2, i_3)
    }
}

impl
    aggregate_of_impl::Call_3<
        optional_2<
            TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2,
            OptionalMoveBaseElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType,
        >,
    > for ParseWithDomainTupleClosureOpKind
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) -> optional_2<
        TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2,
        OptionalMoveBaseElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType,
    > {
        ParseWithDomainTupleClosureOpKind::call(this, i, i_2, i_3, i_4)
    }
}

impl domain_core::Call<OptionalElementOfImplCorpusTypeTupleCopyableAny, (), ()>
    for ParseWithDomainTupleClosureWasmOpcode_2
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut OptionalElementOfImplCorpusTypeTupleCopyableAny,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) {
        ParseWithDomainTupleClosureWasmOpcode_2::call_wasm_opcode(ret, this, i, i_2)
    }
}

impl domain_core::Call_3<optional_2<TupleCopyableAnyTupleCopyableAny, OptionalMoveBaseElementOfImplCorpusTypeTupleBool>>
    for ParseWithDomainTupleClosureSimd128Array
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut optional_2<TupleCopyableAnyTupleCopyableAny, OptionalMoveBaseElementOfImplCorpusTypeTupleBool>,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        ParseWithDomainTupleClosureSimd128Array::call(ret, this, i, i_2, i_3, i_4)
    }
}

impl
    domain_core::Call_3<
        optional_2<
            TupleElementOfImplCorpusTypeCopyableAny_2,
            OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny_3,
        >,
    > for ParseWithDomainTupleClosureWasmOpcode
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut optional_2<
            TupleElementOfImplCorpusTypeCopyableAny_2,
            OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny_3,
        >,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        ParseWithDomainTupleClosureWasmOpcode::call(ret, this, i, i_2, i_3, i_4)
    }
}

impl
    Call_22<
        optional_2<
            TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
            OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAnyTuple,
        >,
    > for ParseWithDomainTupleClosureU8ArrayAggregateOfImpl
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut optional_2<
            TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
            OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAnyTuple,
        >,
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
        ParseWithDomainTupleClosureU8ArrayAggregateOfImpl::call(
            ret, this, i, i_2, i_3, i_4, i_5, i_6, i_7, i_8, i_9, i_10, i_11, i_12,
        )
    }
}

impl
    Call_23<
        optional_2<
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
            OptionalMoveBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType_2,
        >,
    > for ParseWithDomainTupleClosureI32
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut optional_2<
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
            OptionalMoveBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType_2,
        >,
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
        ParseWithDomainTupleClosureI32::call(ret, this, i, i_2, i_3, i_4, i_5, i_6, i_7, i_8, i_9)
    }
}

impl map_impl::Call_2<optional_2<TupleElementOfImplCorpusTypeU8U8, OptionalMoveBaseElementOfImplCorpusTypeTupleU8U8>>
    for ParseWithDomainTupleClosureWasmOpcodeElementOfImplWasmOpcode
{
    #[inline(always)]
    unsafe fn call(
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
    ) -> optional_2<TupleElementOfImplCorpusTypeU8U8, OptionalMoveBaseElementOfImplCorpusTypeTupleU8U8> {
        ParseWithDomainTupleClosureWasmOpcodeElementOfImplWasmOpcode::call(
            this, i, i_2, i_3, i_4, i_5, i_6, i_7, i_8, i_9, i_10, i_11, i_12, i_13,
        )
    }
}

impl aggregate_of_impl::Call_2<optional_2<TupleI32I32Tuple, OptionalMoveBaseI32TupleI32>>
    for ParseWithDomainTupleClosureArbitraryBinopStructureClosure
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) -> optional_2<TupleI32I32Tuple, OptionalMoveBaseI32TupleI32> {
        ParseWithDomainTupleClosureArbitraryBinopStructureClosure::call_i32(this, i, i_2, i_3)
    }
}

impl Call_16<optional_2<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8, OptionalMoveBaseU8TupleListTuple>>
    for ParseWithDomainTupleClosureEdgeSpecVector
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut optional_2<
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8,
            OptionalMoveBaseU8TupleListTuple,
        >,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
        i_5: integral_constant<usize>,
    ) {
        ParseWithDomainTupleClosureEdgeSpecVector::call(ret, this, i, i_2, i_3, i_4, i_5)
    }
}

impl domain_core::Call_2<optional_2<TupleElementOfImplCorpusTypeListU8, OptionalMoveBaseU8TupleListTupleListTuple>, ()>
    for ParseWithDomainTupleClosureSyntheticModuleKind
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut optional_2<TupleElementOfImplCorpusTypeListU8, OptionalMoveBaseU8TupleListTupleListTuple>,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        ParseWithDomainTupleClosureSyntheticModuleKind::call_source_module_spec(ret, this, i, i_2, i_3)
    }
}

impl domain_core::Call<OptionalTupleListTupleVariantTupleListTuple, (), ()> for ParseWithDomainTupleClosureSubType {
    #[inline(always)]
    unsafe fn call(
        ret: *mut OptionalTupleListTupleVariantTupleListTuple,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) {
        ParseWithDomainTupleClosureSubType::call_sub_type(ret, this, i, i_2)
    }
}

impl
    aggregate_of_impl::Call_2<
        optional_2<
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant,
            OptionalMoveBaseElementOfImplCorpusTypeVariantTuple,
        >,
    > for ParseWithDomainTupleClosureU32InRangeImpl
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) -> optional_2<
        TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant,
        OptionalMoveBaseElementOfImplCorpusTypeVariantTuple,
    > {
        ParseWithDomainTupleClosureU32InRangeImpl::call_generic_kind(this, i, i_2, i_3)
    }
}

impl
    domain_core::Call_2<
        optional_2<TupleBoolElementOfImplCorpusType, OptionalMoveBaseTupleVariantTupleListTupleVariantTuple>,
        (),
    > for ParseWithDomainTupleClosureStructType
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut optional_2<TupleBoolElementOfImplCorpusType, OptionalMoveBaseTupleVariantTupleListTupleVariantTuple>,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        ParseWithDomainTupleClosureStructType::call_function_type(ret, this, i, i_2, i_3)
    }
}

pub type ParseWithDomainTupleClosureNullability =
    ParseWithDomainTupleClosureUsize<VariantOfImplGenericKind, ElementOfImplSharedFlag, ElementOfImpl<Nullability>>;

pub type ParseWithDomainTupleClosure0WasmOpcode =
    ParseWithDomainTupleClosure0<ElementOfImplWasmOpcode, Domain<Float32>>;

pub type ParseWithDomainTupleClosureWasmOpcodeElementOfImplUsize = ParseWithDomainTupleClosureUsize_3<
    ElementOfImplWasmOpcode,
    ElementOfImplWasmOpcode,
    Domain<Simd128>,
    FilterImpl<VectorFuzzBinopOpAllocator>,
>;

pub type ParseWithDomainTupleClosureU32ElementOfImplOneOfImpl =
    ParseWithDomainTupleClosureUsize<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>;

pub type ParseWithDomainTupleClosure0U8 = ParseWithDomainTupleClosure0<ArbitraryImpl<u8>, ElementOfImpl<EdgeKind>>;

pub type ParseWithDomainTupleClosure0Simd128 = ParseWithDomainTupleClosure0<Domain<Simd128>, Domain<Simd128>>;

pub type ParseWithDomainTupleClosureSimd128DomainUsize =
    ParseWithDomainTupleClosureUsize_3<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>;

pub type ParseWithDomainTupleClosureArbitraryBinopStructureClosureMapImpl =
    ParseWithDomainTupleClosureUsize<InRangeImpl<i32>, InRangeImpl<i32>, MapImplI32>;

pub type ParseWithDomainTupleClosureFloat32Domain =
    ParseWithDomainTupleClosureUsize<ElementOfImplWasmOpcode, Domain<Float32>, Domain<Float32>>;

pub type ParseWithDomainTupleClosure0String = ParseWithDomainTupleClosure0<ArbitraryImplString, Domain<Value>>;

pub type ParseWithDomainTupleClosureFuzzExtMulPairwiseTree = ParseWithDomainTupleClosureUsize_3<
    AggregateOfImplSimd128DomainSimd128Domain,
    Domain<FuzzExtMulPairwiseTree>,
    InRangeImpl<i32>,
    ArbitraryImplBool,
>;

pub type ParseWithDomainTupleClosureOpKindElementOfImpl = ParseWithDomainTupleClosureUsize_3<
    ElementOfImpl<WrapperKind>,
    ElementOfImpl<OpKind>,
    ElementOfImpl<OpKind>,
    ArbitraryImpl<u8>,
>;

pub type ParseWithDomainTupleClosureStringPairAggregateOfImpl = ParseWithDomainTupleClosureUsize_2<
    AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringArbitraryImplStringPair>,
>;

pub type ParseWithDomainTupleClosureU8ArbitraryImpl =
    ParseWithDomainTupleClosureUsize<ElementOfImpl<ThenSettleKind>, ElementOfImpl<OpKind>, ArbitraryImpl<u8>>;

pub type ParseWithDomainTupleClosureDriverActionSpec = ParseWithDomainTupleClosureUsize<
    SequenceContainerOfImplSourceModuleSpec,
    SequenceContainerOfImplSyntheticModuleKind,
    SequenceContainerOfImplDriverActionSpec,
>;

pub type ParseWithDomainTupleClosure0SubType = ParseWithDomainTupleClosure0<
    SequenceContainerOfImplConstructorOfClosureSubType,
    ElementOfImpl<bool, VectorBoolAllocator>,
>;

pub type ParseWithDomainTupleClosureU8VectorDomain =
    ParseWithDomainTupleClosureUsize<InGrammarImpl, Domain<FlagsPropertyHandlerFlags>, Domain<VectorWasmType>>;

pub type ParseWithDomainTupleClosureU16VectorDomain =
    ParseWithDomainTupleClosureUsize<InGrammarImpl, Domain<FlagsPropertyHandlerFlags>, Domain<VectorU16Allocator>>;

pub type ParseWithDomainTupleClosure0DriverActionKind =
    ParseWithDomainTupleClosure0<ElementOfImpl<DriverActionKind>, ArbitraryImpl<u8>>;

pub type ParseWithDomainTupleClosureSimd128DomainSimd128 =
    ParseWithDomainTupleClosureUsize<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>;

pub type ParseWithDomainTupleClosureSimd128ArrayAggregateOfImpl = ParseWithDomainTupleClosureUsize_3<
    ElementOfImplWasmOpcode,
    AggregateOfImplSimd128Domain,
    InRangeImpl<i32>,
    ArbitraryImplBool,
>;

pub trait Call_3<T, U, V, opts_auto0, opts_auto1, opts_auto2>: Sized {
    unsafe fn call(
        ret: *mut optional_2<
            tuple_3<T, U, V>,
            __optional_move_base<tuple_3<T, U, V>, __optional_destruct_base<tuple_3<T, U, V>>>,
        >,
        this: *const Self,
        opts: *mut opts_auto0,
        opts_2: *mut opts_auto1,
        opts_3: *mut opts_auto2,
    );
}

pub trait Call<opts_auto0, T>: Sized {
    unsafe fn call(
        this: *const Self,
        opts: opts_auto0,
    ) -> optional_2<tuple<T>, OptionalMoveBaseTrue<tuple<T>, __optional_copy_base<tuple<T>>>>;
}

pub trait Call_2<opts_auto0, T, U, opts_auto1>: Sized {
    unsafe fn call(
        this: *const Self,
        opts: opts_auto0,
        opts_2: opts_auto1,
    ) -> optional_2<tuple_2<U, T>, OptionalMoveBaseTrue<tuple_2<U, T>, __optional_copy_base<tuple_2<U, T>>>>;
}

impl
    Call_3<
        CopyableAny,
        CopyableAny,
        CopyableAny,
        optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
        optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
        optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
    > for ParseWithDomainTupleClosureSimd128DomainSimd128
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut optional_2<TupleCopyableAnyCopyableAny_2, OptionalMoveBaseCopyableAnyTupleCopyableAnyCopyableAny_2>,
        this: *const Self,
        opts: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
        opts_2: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
        opts_3: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
    ) {
        ParseWithDomainTupleClosureSimd128DomainSimd128::call_simd128(ret, this, opts, opts_2, opts_3)
    }
}

impl
    Call<
        OptionalElementOfImplCorpusTypeTupleVariantTupleVariantTuple,
        tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>,
    > for ParseWithDomainTupleClosureUsize_2<AggregateOfImplConstructorOfClosure>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        opts: OptionalElementOfImplCorpusTypeTupleVariantTupleVariantTuple,
    ) -> optional_2<
        TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
        OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariantTupleTuple,
    > {
        ParseWithDomainTupleClosureUsize_2::<AggregateOfImplConstructorOfClosure>::call_element_of_impl_corpus_type_tuple_variant_tuple_variant_tuple_optional(this, opts)
    }
}

impl<T: Copy, Domain0: Copy> Call<optional<T>, T> for ParseWithDomainTupleClosureUsize_2<Domain0> {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        opts: optional<T>,
    ) -> optional_2<tuple<T>, OptionalMoveBaseTrue<tuple<T>, __optional_copy_base<tuple<T>>>> {
        ParseWithDomainTupleClosureUsize_2::<Domain0>::call::<T>(this, opts)
    }
}

impl<T: Copy, U: Copy, Domain0: Copy, Domain1: Copy> Call_2<optional<T>, U, T, optional<U>>
    for ParseWithDomainTupleClosure0<Domain0, Domain1>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        opts: optional<T>,
        opts_2: optional<U>,
    ) -> optional_2<tuple_2<T, U>, OptionalMoveBaseTrue<tuple_2<T, U>, __optional_copy_base<tuple_2<T, U>>>> {
        ParseWithDomainTupleClosure0::<Domain0, Domain1>::call::<T, U>(this, opts, opts_2)
    }
}

impl
    Call_2<
        optional_2<
            VariantElementOfImplCorpusTypeTupleTuple,
            OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariant,
        >,
        bool,
        VariantElementOfImplCorpusTypeTupleTuple,
        optional<bool>,
    > for ParseWithDomainTupleClosure0<OneOfImplConstructorOfClosure, ArbitraryImplBool>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        opts: optional_2<
            VariantElementOfImplCorpusTypeTupleTuple,
            OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariant,
        >,
        opts_2: optional<bool>,
    ) -> OptionalElementOfImplCorpusTypeTupleVariantTupleVariantTuple {
        ParseWithDomainTupleClosure0::<OneOfImplConstructorOfClosure, ArbitraryImplBool>::call_element_of_impl_corpus_type_tuple_variant_tuple_variant_optional(this, opts, opts_2)
    }
}

impl
    Call_3<
        ListU8TupleListTupleAllocator,
        ListElementOfImplCorpusTypeAllocator,
        ListElementOfImplCorpusTypeTupleAllocatorU8,
        optional_2<ListU8TupleListTupleAllocator, OptionalMoveBaseU8TupleListTupleList>,
        optional_2<ListElementOfImplCorpusTypeAllocator, OptionalMoveBaseElementOfImplCorpusTypeList>,
        optional_2<ListElementOfImplCorpusTypeTupleAllocatorU8, OptionalMoveBaseElementOfImplCorpusTypeTupleListU8>,
    > for ParseWithDomainTupleClosureDriverActionSpec
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut optional_2<TupleElementOfImplCorpusTypeListU8, OptionalMoveBaseU8TupleListTupleListTuple>,
        this: *const Self,
        opts: *mut optional_2<ListU8TupleListTupleAllocator, OptionalMoveBaseU8TupleListTupleList>,
        opts_2: *mut optional_2<ListElementOfImplCorpusTypeAllocator, OptionalMoveBaseElementOfImplCorpusTypeList>,
        opts_3: *mut optional_2<
            ListElementOfImplCorpusTypeTupleAllocatorU8,
            OptionalMoveBaseElementOfImplCorpusTypeTupleListU8,
        >,
    ) {
        ParseWithDomainTupleClosureDriverActionSpec::call::<
            ListU8TupleListTupleAllocator,
            ListElementOfImplCorpusTypeAllocator,
            ListElementOfImplCorpusTypeTupleAllocatorU8,
        >(ret, this, opts, opts_2, opts_3)
    }
}

impl<T: Copy>
    Call_3<
        ASTNode,
        CopyableAny,
        CopyableAny,
        optional_2<ASTNode, OptionalMoveBaseASTNode>,
        optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
        optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
    >
    for ParseWithDomainTupleClosureUsize<
        InGrammarImpl,
        Domain<FlagsPropertyHandlerFlags>,
        Domain<vector<T, allocator<T>>>,
    >
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut optional_2<TupleCopyableAnyASTNode_2, OptionalMoveBaseASTNodeTuple>,
        this: *const Self,
        opts: *mut optional_2<ASTNode, OptionalMoveBaseASTNode>,
        opts_2: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
        opts_3: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
    ) {
        ParseWithDomainTupleClosureUsize::<
            InGrammarImpl,
            Domain<FlagsPropertyHandlerFlags>,
            Domain<vector<T, allocator<T>>>,
        >::call::<ASTNode, CopyableAny, CopyableAny>(ret, this, opts, opts_2, opts_3)
    }
}

impl
    Call<
        optional_2<VariantElementOfImplCorpusTypeVariantTuple, OptionalMoveBaseElementOfImplCorpusTypeTupleVariant>,
        VariantElementOfImplCorpusTypeVariantTuple,
    > for ParseWithDomainTupleClosureUsize_2<VariantOfImplNumType>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        opts: optional_2<
            VariantElementOfImplCorpusTypeVariantTuple,
            OptionalMoveBaseElementOfImplCorpusTypeTupleVariant,
        >,
    ) -> OptionalElementOfImplCorpusTypeTupleVariantTuple {
        ParseWithDomainTupleClosureUsize_2::<VariantOfImplNumType>::call_element_of_impl_corpus_type_tuple_variant_optional(this, opts)
    }
}
