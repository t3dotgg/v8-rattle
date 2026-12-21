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

use std::marker::PhantomData;
use crate::experimental::fuzztests::modules_fuzztest::{DriverActionKind, EdgeKind, OpKind, ThenSettleKind, WrapperKind};
use crate::include::v8_maybe::NewWithZone;
use crate::lib::tuple;
use crate::lib::absl::types::span::Span;
use crate::lib::array::array;
use crate::lib::json::value::Value;
use crate::lib::list::{ListElementOfImplCorpusType, list};
use crate::lib::map::MapValueString;
use crate::lib::memory::{NewWithIsolate, allocator};
use crate::lib::optional::{
    NULLOPT, OptionalASTNode, OptionalASTNodeTuple, OptionalBool, OptionalCopyableAny, OptionalCopyableAnyListTuple,
    OptionalCopyableAnyTuple, OptionalCopyableAnyTupleCopyableAny, OptionalCopyableAnyTupleCopyableAnyCopyableAny,
    OptionalCopyableAnyTupleCopyableAnyCopyableAny_2, OptionalCopyableAnyTupleTuple, OptionalCopyableAnyVariant,
    OptionalElementOfImplCorpusTypeList, OptionalElementOfImplCorpusTypeListElementOfImplCorpusType,
    OptionalElementOfImplCorpusTypeListU8, OptionalElementOfImplCorpusTypeTuple,
    OptionalElementOfImplCorpusTypeTupleBool, OptionalElementOfImplCorpusTypeTupleCopyableAny,
    OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple, OptionalElementOfImplCorpusTypeTupleCopyableAny_2,
    OptionalElementOfImplCorpusTypeTupleCopyableAny_3, OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType,
    OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2, OptionalElementOfImplCorpusTypeTupleU8,
    OptionalElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType, OptionalElementOfImplCorpusTypeTupleU8U8,
    OptionalElementOfImplCorpusTypeTuple_2, OptionalElementOfImplCorpusTypeVariantI32,
    OptionalElementOfImplCorpusTypeVariantTuple, OptionalElementOfImplCorpusTypeVariantU32,
    OptionalElementOfImplCorpusTypeVariantVariant, OptionalElementOfImplCorpusTypeVariant_2,
    OptionalElementOfImplCorpusTypeVariant_3, OptionalElementOfImplCorpusTypeVariant_4, OptionalF64Tuple, OptionalFlag,
    OptionalFlagTuple, OptionalI32Array, OptionalI32Tuple, OptionalI32TupleI32, OptionalI8List, OptionalI8TupleList,
    OptionalI8Tuple_2, OptionalI8Variant, OptionalList, OptionalMoveBaseCopyableAnyTupleTuple,
    OptionalMoveBaseCopyableAnyVariant, OptionalMoveBaseElementOfImplCorpusTypeTuple,
    OptionalMoveBaseElementOfImplCorpusTypeVariant,
    OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
    OptionalMoveBaseElementOfImplCorpusTypeVariantVariant, OptionalMoveBaseStringDictionaryEntry, OptionalMoveBaseTrue,
    OptionalStringBasicString, OptionalStringTupleCopyableAny, OptionalStringTupleI8, OptionalStringTupleList,
    OptionalTupleList, OptionalTupleVariantList_2, OptionalTupleVariantVariant, OptionalU32Tuple, OptionalU8List,
    OptionalU8ListTuple, OptionalU8Tuple, OptionalU8TupleList, OptionalU8TupleList_2, OptionalU8TupleTuple,
    OptionalVariantTuple, __optional_copy_base, __optional_destruct_base, __optional_move_base, nullopt_t, optional,
    optional_2, optional_3,
};
use crate::lib::set::SetI32AllocatorI32;
use crate::lib::string::string;
use crate::lib::tuple::{
    ConstructForwardArgs, ConstructMoveUsize, TupleAggregateOfImpl, TupleArray, TupleCopyableAnyTupleCopyableAny,
    TupleEdgeSpecSequenceContainerOfImpl, TupleElementOfImplArbitraryImpl,
    TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2, TupleElementOfImplCorpusTypeVariantList,
    TupleElementOfImplU32, TupleFlagVariant, TupleFuzzExtMulPairwiseTree, TupleGenericKind, TupleI32InRangeImpl,
    TupleI8Variant, TupleInRangeImpl, TupleList, TupleListList, TupleOneOfImpl, TuplePatternNodeU16,
    TuplePatternNodeU8, TupleSequenceContainerOfImpl, TupleSimd128AggregateOfImpl, TupleSimd128DomainDomain,
    TupleSimd128DomainDomainDomain, TupleThenSettleKind, TupleTuple, TupleU8ListTupleU8, TupleU8ListU8,
    TupleValueDomainDomain, TupleVector, TupleWasmOpcodeElementOfImplBool, TupleWasmOpcodeElementOfImplFuzzBinopOp,
    TupleWasmOpcodeElementOfImplSimd128, TupleWasmOpcodeElementOfImplWasmOpcode,
    TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl, TupleWrapperKind, __tuple_impl_3, get_copy, get_copy_0_2,
    get_copy_0_3, get_copy_0_6, get_copy_0_7, get_copy_0_8, get_copy_0_9, get_copy_0_tuple, get_copy_0_tuple_2,
    get_copy_1_2, get_copy_1_3, get_copy_1_6, get_copy_1_7, get_copy_1_8, get_copy_1_9, get_copy_1_tuple,
    get_copy_1_tuple_2, get_copy_2, get_copy_2_2, get_copy_2_3, get_copy_2_tuple, get_copy_3, get_copy_3_2, get_copy_4,
    get_copy_aggregate_of_impl, get_copy_arbitrary_impl_0, get_copy_arbitrary_impl_1, get_copy_array, get_copy_list_0,
    get_copy_list_1, get_copy_one_of_impl, get_copy_tuple, get_copy_tuple_5, get_copy_tuple_tuple, get_copy_u32_0,
    get_copy_variant, tuple_13, tuple_1_2, tuple_1_3, tuple_1_4, tuple_4,
};
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::in_place_index_t;
use crate::lib::variant::{
    AccessBase, CopyAssignmentCopyableAny, CopyAssignmentElementOfImplCorpusType,
    CopyAssignmentElementOfImplCorpusTypeTuple, CopyAssignmentVariant, CopyConstructorElementOfImplCorpusType,
    CopyConstructorStringTuple, DestroyClosure, GenericConstructClosure, GetAlt, GetAltVariant,
    TraitsElementOfImplCorpusType, TraitsString, UnionAvailable, UnionCopyableAnyList, UnionElementOfImplCorpusTypeI32,
    UnionElementOfImplCorpusTypeU32, UnionFlag, UnionI8, UnionTriviallyAvailable, VariantCopyableAny,
    VariantElementOfImplCorpusType, VariantVariant, VisitAlt, VisitAltAt, VisitationBase, __copy_assignment,
    __copy_assignment_2, __copy_constructor, __dtor, __impl, __move_constructor, __traits, __traits_2, __union_1,
    __variant, get, variant, variant_2, variant_3,
};
use crate::lib::vector::vector;
use crate::src::base::flags::Flags;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::common::simd128::Simd128;
use crate::src::compiler::turboshaft::fast_hash;
use crate::src::copies::lib::tuple::TupleBool;
use crate::src::copies::lib::utility::{IN_PLACE_INDEX_0, IN_PLACE_INDEX_1, IN_PLACE_INDEX_2, IN_PLACE_INDEX_3};
use crate::src::copies::lib::vector::VectorBool;
use crate::src::regexp::regexp_flags::Flag;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::value_type::{Nullability, ValueType};
use crate::test_::unittests::copies::lib::tuple::{
    TupleBoolArbitraryImpl, TupleConstructorOfClosure, TupleConstructorOfClosureOneOfImpl, TupleCopyableAny,
    TupleCopyableAnyCopyableAny, TupleElementOfImplCorpusTypeCopyableAny, TupleElementOfImplCorpusTypeTuple,
    TupleElementOfImplCorpusTypeU8, TupleElementOfImplCorpusTypeVariant, TupleElementOfImplCorpusTypeVariantVariant,
    TupleF64, TupleF64ArbitraryImpl, TupleFlagBitFlagCombinationOfImpl, TupleFnMapImpl,
    TupleI32SetAssociativeContainerOfImpl, TupleI8, TupleI8InRangeImpl, TupleNumTypeAggregateOfImpl,
    TupleNumTypeVariant, TupleRecursionGroup, TupleSimd128Domain, TupleStringArbitraryImplString,
    TupleStringArbitraryImplValue, TupleStringBasicStringCopyableAny, TupleStringBasicStringI8, TupleStringMap,
    TupleSubTypeSequenceContainerOfImpl, TupleU32ArbitraryImpl, TupleU8ArbitraryImpl, TupleU8ElementOfImplCorpusType,
    TupleU8Tuple, TupleValueDomain, TupleValueTypeElementOfImpl, TupleVariant, TupleWasmOpcodeElementOfImplFloat32,
    get_copy_bool_0_element_of_impl_corpus_type, get_copy_bool_1_element_of_impl_corpus_type,
    get_copy_bool_arbitrary_impl_0, get_copy_bool_arbitrary_impl_1, get_copy_bool_element_of_impl_0,
    get_copy_bool_element_of_impl_1, get_copy_constructor_of_closure_0_constructor_of_closure,
    get_copy_constructor_of_closure_0_num_type, get_copy_constructor_of_closure_1_constructor_of_closure,
    get_copy_constructor_of_closure_1_num_type, get_copy_copyable_any_copyable_any_0,
    get_copy_copyable_any_copyable_any_1, get_copy_copyable_any_element_of_impl_corpus_type_0,
    get_copy_copyable_any_element_of_impl_corpus_type_1, get_copy_copyable_any_string_0,
    get_copy_copyable_any_string_1, get_copy_copyable_any_tuple, get_copy_edge_kind_0, get_copy_edge_kind_1,
    get_copy_element_of_impl_corpus_type_0_u8, get_copy_element_of_impl_corpus_type_0_variant,
    get_copy_element_of_impl_corpus_type_1_u8, get_copy_element_of_impl_corpus_type_1_variant,
    get_copy_element_of_impl_corpus_type_tuple, get_copy_f64_arbitrary_impl, get_copy_f64_tuple,
    get_copy_float32_domain_0, get_copy_float32_domain_1, get_copy_fn_map_impl, get_copy_i8_element_of_impl_1,
    get_copy_num_type, get_copy_recursion_group_0, get_copy_recursion_group_1, get_copy_simd128_0, get_copy_simd128_1,
    get_copy_tuple_list, get_copy_tuple_variant, get_copy_u8_0, get_copy_u8_1, get_copy_value_0, get_copy_value_1,
    get_copy_value_tuple, get_copy_value_type,
};
use crate::test_::unittests::copies::lib::variant::UnionCopyableAny0;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::AggregateOfImplU8InRangeImplU8;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImplGenericKind, ElementOfImplWasmOpcode,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImplConstructorOfClosure, OneOfImplFlag, OneOfImplI32, OneOfImplI8, OneOfImplU32,
};
use crate::test_::unittests::regexp::regexp_fuzzer::ArbitraryBytesClosure;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{FuzzBinopOp, FuzzExtMulPairwiseTree};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{FieldType, ValType};
use crate::third_party::fuzztest::src::fuzztest::domain_core;
use crate::third_party::fuzztest::src::fuzztest::domain_core::ConstructorOfClosureValType;
use crate::third_party::fuzztest::src::fuzztest::internal::serialization;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::{aggregate_of_impl, domain_base, one_of_impl};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplConstructorOfClosure, AggregateOfImplDriverActionSpec, AggregateOfImplFieldType,
    AggregateOfImplI32ArbitraryImpl, AggregateOfImplSimd128, AggregateOfImplSimd128DomainSimd128,
    AggregateOfImplSimd128DomainSimd128Domain, AggregateOfImplStringValue, AggregateOfImplSubType,
    AggregateOfImplU8ArbitraryImpl, AggregateOfImplValType, AggregateOfImplYes, AggregateOfImpl_2, Construct, Deref_2,
    GetI32, GetString, NewWith2Values, NewWith2ValuesCopyableAny, NewWithCopyableAny, NewWithDynamicImportData,
    NewWithScopesClosure, SerializeWithDomainTupleModuleGraphSpec, ToBool,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImpl, ArbitraryImplBool, ArbitraryImplF64, ArbitraryImplString,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImpl, ContainerOfImplBase, ContainerOfImplBaseDriverActionSpec, ContainerOfImplBaseEdgeSpec,
    ContainerOfImplBaseI8CharTraits, ContainerOfImplBaseOpKind, ContainerOfImplBaseSubType,
    ContainerOfImplBaseSyntheticModuleKind, ContainerOfImplBaseU8InRangeImpl, Deref, SequenceContainerOfImpl,
    SequenceContainerOfImplConstructorOfClosureSubType, SequenceContainerOfImplConstructorOfClosureValType,
    SequenceContainerOfImplDriverActionSpec, SequenceContainerOfImplFieldType, SequenceContainerOfImplI8ArbitraryImpl,
    SequenceContainerOfImplModule, SequenceContainerOfImplRecursionGroup, SequenceContainerOfImplSourceModuleSpec,
    SequenceContainerOfImplStmtSpec, SequenceContainerOfImplSyntheticModuleKind, SequenceContainerOfImplValue,
    ToCorpus,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::DomainBase;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::SerializeCorpus;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::FilterImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::{ASTNode, InGrammarImpl};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImpl, MapImplI32, MapImplNumType, MapImplNumTypeVariant, MapImplStringMap, MapImplValue, MapImplValueVector,
    ReversibleMapImplArbitraryFloat32Closure, ReversibleMapImplArbitrarySimdClosure, SerializeWithDomainTuple,
    SerializeWithDomainTupleI32,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{GetBool, GetNumType};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::variant_of_impl::{
    VariantOfImplFunctionType, VariantOfImplGenericKind, VariantOfImplNumType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{
    CallWith2Values_10, CallWith2Values_16, CallWith2Values_3, CallWith3Values_7, CallWith3Values_8, CallWithUsize,
    CallWithUsize_6, CallWithUsize_8, CallWithUsize_9, Call_10, Call_2, Call_24, Call_28, Call_29, Call_3, Call_40,
    Call_41, Call_42, SwitchClosure, apply_index_12_2, apply_index_serialize_with_domain_tuple_closure_1,
    apply_index_serialize_with_domain_tuple_closure_1_10, apply_index_serialize_with_domain_tuple_closure_1_11,
    apply_index_serialize_with_domain_tuple_closure_1_12, apply_index_serialize_with_domain_tuple_closure_1_13,
    apply_index_serialize_with_domain_tuple_closure_1_14, apply_index_serialize_with_domain_tuple_closure_1_15,
    apply_index_serialize_with_domain_tuple_closure_1_16, apply_index_serialize_with_domain_tuple_closure_1_17,
    apply_index_serialize_with_domain_tuple_closure_1_18, apply_index_serialize_with_domain_tuple_closure_1_19,
    apply_index_serialize_with_domain_tuple_closure_1_2, apply_index_serialize_with_domain_tuple_closure_1_20,
    apply_index_serialize_with_domain_tuple_closure_1_21, apply_index_serialize_with_domain_tuple_closure_1_3,
    apply_index_serialize_with_domain_tuple_closure_1_4, apply_index_serialize_with_domain_tuple_closure_1_5,
    apply_index_serialize_with_domain_tuple_closure_1_6, apply_index_serialize_with_domain_tuple_closure_1_7,
    apply_index_serialize_with_domain_tuple_closure_1_8, apply_index_serialize_with_domain_tuple_closure_1_9,
    apply_index_serialize_with_domain_tuple_closure_2, apply_index_serialize_with_domain_tuple_closure_2_2,
    apply_index_serialize_with_domain_tuple_closure_2_3, apply_index_serialize_with_domain_tuple_closure_2_4,
    apply_index_serialize_with_domain_tuple_closure_2_5, apply_index_serialize_with_domain_tuple_closure_2_6,
    apply_index_serialize_with_domain_tuple_closure_2_7, apply_index_serialize_with_domain_tuple_closure_2_8,
    apply_index_serialize_with_domain_tuple_closure_2_9, switch, switch_2, switch_3,
};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    ContainerDictionary, DictionaryEntry,
};
use rt::{Place as _, Ptr, Text as _};

// Helper serialization functions for common patterns: optional/variant/tuple.

pub unsafe fn serialize_with_domain_variant_variant<T: Copy, U: Copy, V: Copy, const N: usize>(
    ret: Ptr<IRObject>,
    domains: Ptr<T>,
    v: Ptr<variant<U, V>>,
) where
    variant<U, V>: one_of_impl::Index,
    SwitchClosure<N, SerializeWithDomainVariantClosure<T, variant<U, V>>>:
        ApplyIndex<Ptr<Option<unsafe fn(*mut SerializeWithDomainVariantClosure<T, variant<U, V>>)>>, N>,
{
    *ret.m() = IRObject::new();
    let _obj = rt::guard(ret);
    let subs = ret.mutable_subs();
    {
        rt::object!(IRObject, t = IRObject::from_corpus::<usize>(<variant<U, V> as one_of_impl::Index>::index(&v)));
        subs.push_back_move_2(t);
    }
    switch::<N, _>(
        <variant<U, V> as one_of_impl::Index>::index(&v),
        SerializeWithDomainVariantClosure::<T, variant<U, V>> { subs, domains, v },
    );
    core::mem::forget(_obj);
}

pub unsafe fn serialize_with_domain_variant_tuple<T: Copy, U: Copy, V: Copy, const N: usize>(
    ret: Ptr<IRObject>,
    domains: Ptr<T>,
    v: Ptr<variant_2<8, __copy_assignment<U, V>>>,
) where
    variant_2<8, __copy_assignment<U, V>>: Index,
    SwitchClosure<N, SerializeWithDomainVariantClosure<T, variant_2<8, __copy_assignment<U, V>>>>: ApplyIndex<
            Ptr<Option<unsafe fn(*mut SerializeWithDomainVariantClosure<T, variant_2<8, __copy_assignment<U, V>>>)>>,
            N,
        >,
{
    *ret.m() = IRObject::new();
    let _obj = rt::guard(ret);
    let subs = ret.mutable_subs();
    {
        rt::object!(
            IRObject,
            t = IRObject::from_corpus::<usize>(<variant_2<8, __copy_assignment<U, V>> as Index>::index(&v))
        );
        subs.push_back_move_2(t);
    }
    switch::<N, _>(
        <variant_2<8, __copy_assignment<U, V>> as Index>::index(&v),
        SerializeWithDomainVariantClosure::<T, variant_2<8, __copy_assignment<U, V>>> { subs, domains, v },
    );
    core::mem::forget(_obj);
}

pub unsafe fn serialize_with_domain_variant<T: Copy, U: Copy, V: Copy, W: Copy>(
    ret: Ptr<IRObject>,
    domains: Ptr<T>,
    v: Ptr<variant_3<__traits_2<U, V>, W>>,
) where
    SwitchClosure<2, SerializeWithDomainVariantClosure<T, variant_3<__traits_2<U, V>, W>>>:
        CallWithUsize<unsafe fn(*mut SerializeWithDomainVariantClosure<T, variant_3<__traits_2<U, V>, W>>)>,
{
    *ret.m() = IRObject::new();
    let _obj = rt::guard(ret);
    let subs = ret.mutable_subs();
    {
        rt::object!(IRObject, t = IRObject::from_corpus::<usize>(v.index()));
        subs.push_back_move_2(t);
    }
    switch::<2, _>(
        v.index(),
        SerializeWithDomainVariantClosure::<T, variant_3<__traits_2<U, V>, W>> { subs, domains, v },
    );
    core::mem::forget(_obj);
}

pub trait Index: Sized {
    unsafe fn index(&self) -> usize;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainVariantClosure<T, U> {
    pub subs: Ptr<vector<IRObject, allocator<IRObject>>>,
    pub domains: Ptr<T>,
    pub v: Ptr<U>,
}

impl SerializeWithDomainVariantClosure<TupleValueDomainDomain, VariantCopyableAny> {
    #[inline]
    pub unsafe fn call_value(&self, i: integral_constant<usize>) {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            get_copy_0_2(self.domains).serialize_corpus_2(t.p(), get::<0, _, CopyableAny, ()>(self.v));
            t.live()
        });
    }

    #[inline]
    pub unsafe fn call<const N: usize>(&self, i: integral_constant<usize>)
    where
        Ptr<TupleValueDomainDomain>: GetBool<Domain<Value>, N>,
        AccessBase: GetAlt<CopyAssignmentCopyableAny, N, CopyableAny, Ptr<__impl<CopyAssignmentCopyableAny>>, ()>,
    {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            <Ptr<TupleValueDomainDomain> as GetBool<Domain<Value>, N>>::get(self.domains)
                .serialize_corpus_2(t.p(), get::<N, _, CopyableAny, ()>(self.v));
            t.live()
        });
    }
}

impl SerializeWithDomainVariantClosureValue {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            get_copy_0_tuple_2(self.domains).serialize_corpus_2(t.p(), get::<0, _, CopyableAny, ()>(self.v));
            t.live()
        });
    }

    #[inline]
    pub unsafe fn call_fn(&self, i: integral_constant<usize>) {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            get_copy_1_tuple_2(self.domains).serialize_corpus(
                t.p(),
                get::<1, _, TupleList<list<CopyableAny, allocator<CopyableAny>>>, Ptr<UnionCopyableAnyList>>(self.v),
            );
            t.live()
        });
    }

    #[inline]
    pub unsafe fn call_fn_2(&self, i: integral_constant<usize>) {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            get_copy_2_3::<_, _, _, 232>(self.domains).serialize_corpus(
                t.p(),
                get::<
                    2,
                    _,
                    TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
                    Ptr<UnionCopyableAnyList>,
                >(self.v),
            );
            t.live()
        });
    }
}

impl SerializeWithDomainVariantClosureFunctionType {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            get_copy_0_tuple_2(self.domains).serialize_corpus(
                t.p(),
                get::<
                    0,
                    _,
                    TupleListList<
                        list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
                    >,
                    _,
                >(self.v),
            );
            t.live()
        });
    }

    #[inline]
    pub unsafe fn call_struct_type(&self, i: integral_constant<usize>) {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            get_copy_1_tuple_2(self.domains).serialize_corpus(
                t.p(),
                get::<
                    1,
                    _,
                    TupleList<
                        list<
                            TupleElementOfImplCorpusTypeVariantVariant,
                            allocator<TupleElementOfImplCorpusTypeVariantVariant>,
                        >,
                    >,
                    _,
                >(self.v),
            );
            t.live()
        });
    }

    #[inline]
    pub unsafe fn call_struct_type_2(&self, i: integral_constant<usize>) {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            get_copy_2_3::<_, _, _, 3256>(self.domains)
                .serialize_corpus(t.p(), get::<2, _, TupleElementOfImplCorpusTypeTuple, _>(self.v));
            t.live()
        });
    }
}

impl
    SerializeWithDomainVariantClosure<TupleNumTypeAggregateOfImpl, variant_2<8, CopyAssignmentElementOfImplCorpusType>>
{
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            get_copy_constructor_of_closure_0_num_type(self.domains)
                .serialize_corpus(t.p(), get::<0, _, tuple_1_3, _>(self.v));
            t.live()
        });
    }

    #[inline]
    pub unsafe fn call_constructor_of_closure(&self, i: integral_constant<usize>) {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            get_copy_constructor_of_closure_1_num_type(self.domains)
                .serialize_corpus(t.p(), get::<1, _, tuple::TupleElementOfImplCorpusTypeVariant, _>(self.v));
            t.live()
        });
    }
}

impl SerializeWithDomainVariantClosure<TupleRecursionGroup, VariantVariant> {
    #[inline]
    pub unsafe fn call<const N: usize>(&self, i: integral_constant<usize>)
    where
        Ptr<TupleRecursionGroup>: GetNumType<AggregateOfImplSubType, N, AggregateOfImplSubType, AggregateOfImplSubType>,
        AccessBase: GetAlt<CopyAssignmentVariant, N, TupleVariant, Ptr<__impl<CopyAssignmentVariant>>, ()>,
    {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            <Ptr<TupleRecursionGroup> as GetNumType<
                AggregateOfImplSubType,
                N,
                AggregateOfImplSubType,
                AggregateOfImplSubType,
            >>::get(self.domains)
            .serialize_corpus(t.p(), get::<N, _, TupleVariant, ()>(self.v));
            t.live()
        });
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> SerializeWithDomainVariantClosure<T, variant_3<__traits_2<U, V>, W>> {
    #[inline]
    pub unsafe fn call<Domain0: Copy, Domain1: Copy, X: Copy, const N: usize, Y: Copy>(
        &self,
        i: integral_constant<usize>,
    ) where
        Ptr<T>: one_of_impl::Get<X, N, Domain0, Domain1>,
        IRObject: serialization::New<Y>,
        AccessBase: GetAlt<
                __copy_assignment_2<__traits_2<U, V>, W>,
                N,
                Y,
                Ptr<__impl<__copy_assignment_2<__traits_2<U, V>, W>>>,
                (),
            >,
    {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            <Ptr<T> as one_of_impl::Get<X, N, Domain0, Domain1>>::get(self.domains)
                .cast::<DomainBase<X, Y, Y, vector<Y, allocator<Y>>, vector<Y, allocator<Y>>>>()
                .serialize_corpus(t.p(), *get::<N, _, Y, ()>(self.v));
            t.live()
        });
    }

    #[inline]
    pub unsafe fn call_2<Domain0: Copy, Domain1: Copy, X: Copy, const N: usize, Y: Copy>(
        &self,
        i: integral_constant<usize>,
    ) where
        Ptr<T>: one_of_impl::Get<ElementOfImpl<X>, N, Domain0, Domain1>,
        AccessBase: GetAlt<
                __copy_assignment_2<__traits_2<U, V>, W>,
                N,
                ElementOfImplCorpusType,
                Ptr<__impl<__copy_assignment_2<__traits_2<U, V>, W>>>,
                Y,
            >,
    {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            <Ptr<T> as one_of_impl::Get<ElementOfImpl<X>, N, Domain0, Domain1>>::get(self.domains)
                .serialize_corpus(t.p(), *get::<N, _, ElementOfImplCorpusType, Y>(self.v));
            t.live()
        });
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
                optional<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
        >,
        variant<
            __traits<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits<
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
    pub unsafe fn call_2(&self, i: integral_constant<usize>) {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            get_copy_0_3(self.domains).serialize_corpus(t.p(), *get::<0, _, ElementOfImplCorpusType, ()>(self.v));
            t.live()
        });
    }

    #[inline]
    pub unsafe fn call_3(&self, i: integral_constant<usize>) {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            get_copy_1_3(self.domains).serialize_corpus(
                t.p(),
                get::<
                    1,
                    _,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    Ptr<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                    >,
                >(self.v),
            );
            t.live()
        });
    }

    #[inline]
    pub unsafe fn call<U: Copy, V: Copy, W: Copy, X: Copy, const N: usize, const M: usize, Y: Copy>(
        &self,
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
        AccessBase: GetAlt<
                __copy_assignment<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits<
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
                M,
                V,
                Ptr<
                    __impl<
                        __copy_assignment<
                            __traits<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            __copy_constructor<
                                __traits<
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
                Y,
            >,
    {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            <ContainerOfImplBase<
                SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>,
                vector<T, allocator<T>>,
                U,
                V,
                W,
                X,
            > as SerializeCorpus<V>>::serialize_corpus(
                &get_copy_2::<M, _, _, _, _, SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>, N>(
                    self.domains,
                ),
                t.p(),
                get::<M, _, V, Y>(self.v),
            );
            t.live()
        });
    }
}

impl
    SerializeWithDomainVariantClosure<
        TupleFuzzExtMulPairwiseTree,
        variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
    >
{
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            get_copy_0_tuple_2(self.domains).serialize_corpus(t.p(), *get::<0, _, ElementOfImplCorpusType, ()>(self.v));
            t.live()
        });
    }

    #[inline]
    pub unsafe fn call_fuzz_ext_mul_pairwise_tree(&self, i: integral_constant<usize>) {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            get_copy_1_tuple_2(self.domains).serialize_corpus(t.p(), *get::<1, _, ElementOfImplCorpusType, ()>(self.v));
            t.live()
        });
    }

    #[inline]
    pub unsafe fn call_fuzz_ext_mul_pairwise_tree_2(&self, i: integral_constant<usize>) {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            get_copy_2_3::<_, _, _, 160>(self.domains)
                .serialize_corpus(t.p(), get::<2, _, tuple_13<ElementOfImplCorpusType, u8, bool>, ()>(self.v));
            t.live()
        });
    }
}

impl SerializeWithDomainVariantClosureGenericKind {
    #[inline]
    pub unsafe fn call_u32(&self, i: integral_constant<usize>) {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            get_copy_u32_0(self.domains).serialize_corpus(t.p(), *get::<0, _, ElementOfImplCorpusType, ()>(self.v));
            t.live()
        });
    }
}

impl
    SerializeWithDomainVariantClosure<
        TupleConstructorOfClosure,
        variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
    >
{
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, V: Copy, const N: usize>(&self, i: integral_constant<usize>)
    where
        Ptr<TupleConstructorOfClosure>: GetNumType<
                MapImpl<ConstructorOfClosureValType<T>, T, ValType, U, V>,
                N,
                MapImplNumTypeVariant,
                MapImplNumType,
            >,
        Ptr<IRObject>: SerializeWithDomainTuple<V, U>,
        __variant: GetAltVariant<
                variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
                N,
                U,
                Ptr<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>>,
                (),
                (),
            >,
    {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            <Ptr<TupleConstructorOfClosure> as GetNumType<
                MapImpl<ConstructorOfClosureValType<T>, T, ValType, U, V>,
                N,
                MapImplNumTypeVariant,
                MapImplNumType,
            >>::get(self.domains)
            .serialize_corpus(t.p(), get::<N, _, U, _>(self.v));
            t.live()
        });
    }
}

pub type SerializeWithDomainVariantClosureU32 = SerializeWithDomainVariantClosure<
    TupleElementOfImplU32<ElementOfImpl<u32>>,
    variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
>;

pub type SerializeWithDomainVariantClosureGenericKind = SerializeWithDomainVariantClosure<
    TupleElementOfImplU32<ElementOfImplGenericKind>,
    variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
>;

pub type SerializeWithDomainVariantClosureI8 =
    SerializeWithDomainVariantClosure<TupleI8InRangeImpl, variant_3<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>>;

pub type SerializeWithDomainVariantClosureValue = SerializeWithDomainVariantClosure<
    tuple::tuple<Domain<Value>, MapImplValueVector, MapImplStringMap>,
    variant<TraitsString, CopyConstructorStringTuple>,
>;

pub type SerializeWithDomainVariantClosureFlag =
    SerializeWithDomainVariantClosure<TupleFlagBitFlagCombinationOfImpl, variant_3<__traits_2<Flag, Flag>, UnionFlag>>;

pub type SerializeWithDomainVariantClosureFunctionType = SerializeWithDomainVariantClosure<
    tuple::tuple<AggregateOfImplValType, AggregateOfImplFieldType, AggregateOfImplYes>,
    VariantElementOfImplCorpusType,
>;

pub type SerializeWithDomainVariantClosureI32 = SerializeWithDomainVariantClosure<
    TupleElementOfImplArbitraryImpl<ElementOfImpl<i32>, ArbitraryImpl<i32>>,
    variant_3<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
>;

impl<const N: usize> Call_42<(), (), (), (), N, 0, ()>
    for SerializeWithDomainVariantClosure<TupleValueDomainDomain, VariantCopyableAny>
where
    Ptr<TupleValueDomainDomain>: GetBool<Domain<Value>, N>,
    AccessBase: GetAlt<CopyAssignmentCopyableAny, N, CopyableAny, Ptr<__impl<CopyAssignmentCopyableAny>>, ()>,
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) {
        SerializeWithDomainVariantClosure::<TupleValueDomainDomain, VariantCopyableAny>::call::<N>(self, i)
    }
}

rt::forward!(SerializeWithDomainVariantClosureValue as Call_29: call(&self, i: integral_constant<usize>) = Self::call_fn);
rt::forward!(SerializeWithDomainVariantClosureFunctionType as Call_29: call(&self, i: integral_constant<usize>) = Self::call_struct_type);
rt::forward!(SerializeWithDomainVariantClosure<TupleNumTypeAggregateOfImpl, variant_2<8, CopyAssignmentElementOfImplCorpusType>> as Call_24<(), 0, (), (), ()>: call(&self, i: integral_constant<usize>) = Self::call_constructor_of_closure);

impl<const N: usize> Call_24<(), N, (), (), ()>
    for SerializeWithDomainVariantClosure<TupleRecursionGroup, VariantVariant>
where
    Ptr<TupleRecursionGroup>: GetNumType<AggregateOfImplSubType, N, AggregateOfImplSubType, AggregateOfImplSubType>,
    AccessBase: GetAlt<CopyAssignmentVariant, N, TupleVariant, Ptr<__impl<CopyAssignmentVariant>>, ()>,
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) {
        SerializeWithDomainVariantClosure::<TupleRecursionGroup, VariantVariant>::call::<N>(self, i)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, const N: usize, Domain0: Copy, Domain1: Copy, Y: Copy>
    Call_24<X, N, Domain0, Domain1, Y> for SerializeWithDomainVariantClosure<T, variant_3<__traits_2<U, V>, W>>
where
    Ptr<T>: one_of_impl::Get<X, N, Domain0, Domain1>,
    IRObject: serialization::New<Y>,
    AccessBase: GetAlt<
            __copy_assignment_2<__traits_2<U, V>, W>,
            N,
            Y,
            Ptr<__impl<__copy_assignment_2<__traits_2<U, V>, W>>>,
            (),
        >,
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) {
        SerializeWithDomainVariantClosure::<T, variant_3<__traits_2<U, V>, W>>::call::<Domain0, Domain1, X, N, Y>(
            self, i,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, const N: usize, const M: usize, Y: Copy> Call_42<U, V, W, X, N, M, Y>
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
                optional<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
        >,
        variant<
            __traits<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits<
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
    AccessBase: GetAlt<
            __copy_assignment<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits<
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
            M,
            V,
            Ptr<
                __impl<
                    __copy_assignment<
                        __traits<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits<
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
            Y,
        >,
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) {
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
                    optional<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_move_base<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                        >,
                    >,
                >,
            >,
            variant<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits<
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
        >::call::<U, V, W, X, N, M, Y>(self, i)
    }
}

rt::forward!(SerializeWithDomainVariantClosure<TupleFuzzExtMulPairwiseTree, variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>> as Call_29: call(&self, i: integral_constant<usize>) = Self::call);

impl<T: Copy, U: Copy, V: Copy, const N: usize> Call_24<T, N, U, V, ()>
    for SerializeWithDomainVariantClosure<
        TupleConstructorOfClosure,
        variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
    >
where
    Ptr<TupleConstructorOfClosure>:
        GetNumType<MapImpl<ConstructorOfClosureValType<T>, T, ValType, U, V>, N, MapImplNumTypeVariant, MapImplNumType>,
    Ptr<IRObject>: SerializeWithDomainTuple<V, U>,
    __variant: GetAltVariant<
            variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
            N,
            U,
            Ptr<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>>,
            (),
            (),
        >,
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) {
        SerializeWithDomainVariantClosure::<
            TupleConstructorOfClosure,
            variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
        >::call::<T, U, V, N>(self, i)
    }
}

pub unsafe fn parse_with_domain_variant_2<T: Copy, U: Copy, const N: usize>(
    ret: Ptr<optional<T, __optional_move_base<T, __optional_destruct_base<T>>>>,
    domains: Ptr<U>,
    obj: Ptr<IRObject>,
) where
    SwitchClosure<N, ParseWithDomainVariantClosure<U>>: ApplyIndex<
            Ptr<
                Option<
                    unsafe fn(
                        *mut optional<T, __optional_move_base<T, __optional_destruct_base<T>>>,
                        *mut ParseWithDomainVariantClosure<U>,
                    ),
                >,
            >,
            N,
        >,
{
    let mut subs = obj.subs();
    if !subs.to_bool_2() || subs.arrow_mut_2().size() != 2 {
        *ret.m() = optional::from_nullopt_t(NULLOPT);
        return;
    }
    let alternative = subs.deref_mut().index(0).get_scalar::<usize, 1>();
    if !alternative.to_bool() || *alternative.deref_mut() >= N {
        *ret.m() = optional::from_nullopt_t(NULLOPT);
        return;
    }
    switch_2::<N, _, _>(ret, *alternative.deref_mut(), ParseWithDomainVariantClosure::<U> { domains, subs: subs.p() });
}

pub unsafe fn parse_with_domain_variant<T: Copy, U: Copy, const N: usize>(domains: Ptr<T>, obj: Ptr<IRObject>) -> U
where
    U: NewWithZone<nullopt_t, false, (), (), (), false>,
    SwitchClosure<N, ParseWithDomainVariantClosure<T>>:
        ApplyIndex<Ptr<Option<unsafe fn(*mut ParseWithDomainVariantClosure<T>) -> U>>, N>,
{
    let mut subs = obj.subs();
    if !subs.to_bool_2() || subs.arrow_mut_2().size() != 2 {
        return <U as NewWithZone<nullopt_t, false, (), (), (), false>>::new(NULLOPT);
    }
    let alternative = subs.deref_mut().index(0).get_scalar::<usize, 1>();
    if !alternative.to_bool() || *alternative.deref_mut() >= N {
        return <U as NewWithZone<nullopt_t, false, (), (), (), false>>::new(NULLOPT);
    }
    switch_3::<N, _, _>(*alternative.deref_mut(), ParseWithDomainVariantClosure::<T> { domains, subs: subs.p() })
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainVariantClosure<T> {
    pub domains: Ptr<T>,
    pub subs: Ptr<optional_3<Span<IRObject>>>,
}

impl ParseWithDomainVariantClosure<TupleValueDomainDomain> {
    #[inline]
    pub unsafe fn call_value(&self, ret: Ptr<OptionalCopyableAnyVariant>, i: integral_constant<usize>) {
        rt::object!(OptionalCopyableAny, mut inner_corpus = get_copy_0_2(self.domains).parse_corpus((*self.subs).deref_mut().index(1)));
        if !inner_corpus.to_bool() {
            *ret.m() = OptionalCopyableAnyVariant::from_nullopt_t(NULLOPT);
            return;
        }
        ret.construct_from_value(Ptr::to(
            &mut rt::scoped(VariantCopyableAny::with_in_place_index_t::<CopyableAny, _>(
                IN_PLACE_INDEX_0,
                inner_corpus.deref_move(),
            ))
            .0,
        ));
    }

    #[inline]
    pub unsafe fn call_value_2(&self, ret: Ptr<OptionalCopyableAnyVariant>, i: integral_constant<usize>) {
        rt::object!(OptionalCopyableAny, mut inner_corpus = get_copy_1_2(self.domains).parse_corpus((*self.subs).deref_mut().index(1)));
        if !inner_corpus.to_bool() {
            *ret.m() = OptionalCopyableAnyVariant::from_nullopt_t(NULLOPT);
            return;
        }
        ret.construct_from_value(Ptr::to(
            &mut rt::scoped(VariantCopyableAny::with_in_place_index_t_1::<CopyableAny, _>(
                IN_PLACE_INDEX_1,
                inner_corpus.deref_move(),
            ))
            .0,
        ));
    }

    #[inline]
    pub unsafe fn call_value_3(&self, ret: Ptr<OptionalCopyableAnyVariant>, i: integral_constant<usize>) {
        rt::object!(OptionalCopyableAny, mut inner_corpus = get_copy_2_tuple(self.domains).parse_corpus((*self.subs).deref_mut().index(1)));
        if !inner_corpus.to_bool() {
            *ret.m() = OptionalCopyableAnyVariant::from_nullopt_t(NULLOPT);
            return;
        }
        ret.construct_from_value(Ptr::to(
            &mut rt::scoped(VariantCopyableAny::with_in_place_index_t_2(IN_PLACE_INDEX_2, inner_corpus.deref_move())).0,
        ));
    }

    #[inline]
    pub unsafe fn call_value_4(&self, ret: Ptr<OptionalCopyableAnyVariant>, i: integral_constant<usize>) {
        rt::object!(OptionalCopyableAny, mut inner_corpus = get_copy_3_2(self.domains).parse_corpus((*self.subs).deref_mut().index(1)));
        if !inner_corpus.to_bool() {
            *ret.m() = OptionalCopyableAnyVariant::from_nullopt_t(NULLOPT);
            return;
        }
        ret.construct_from_value(Ptr::to(
            &mut rt::scoped(VariantCopyableAny::with_in_place_index_t_3(IN_PLACE_INDEX_3, inner_corpus.deref_move())).0,
        ));
    }
}

impl ParseWithDomainVariantClosureValue {
    #[inline]
    pub unsafe fn call_fn(
        &self,
        ret: Ptr<optional<variant<TraitsString, CopyConstructorStringTuple>, OptionalMoveBaseCopyableAnyVariant>>,
        i: integral_constant<usize>,
    ) {
        rt::object!(OptionalCopyableAny, mut inner_corpus = get_copy_0_tuple_2(self.domains).parse_corpus((*self.subs).deref_mut().index(1)));
        if !inner_corpus.to_bool() {
            *ret.m() = optional::from_nullopt_t(NULLOPT);
            return;
        }
        ret.construct_from_value(Ptr::to(
            &mut rt::scoped(variant::<TraitsString, CopyConstructorStringTuple>::with_in_place_index_t_0(
                IN_PLACE_INDEX_0,
                inner_corpus.deref_move(),
            ))
            .0,
        ));
    }

    #[inline]
    pub unsafe fn call_fn_2(
        &self,
        ret: Ptr<optional<variant<TraitsString, CopyConstructorStringTuple>, OptionalMoveBaseCopyableAnyVariant>>,
        i: integral_constant<usize>,
    ) {
        rt::object!(OptionalCopyableAnyListTuple, mut inner_corpus = get_copy_1_tuple_2(self.domains).parse_corpus_2::<SequenceContainerOfImplValue, vector<Value, allocator<Value>>, Domain<Value>>((*self.subs).deref_mut().index(1)));
        if !inner_corpus.to_bool() {
            *ret.m() = optional::from_nullopt_t(NULLOPT);
            return;
        }
        rt::object!(variant<TraitsString, CopyConstructorStringTuple>, t = variant::<TraitsString, CopyConstructorStringTuple>::construct::<TupleList<list<CopyableAny, allocator<CopyableAny>>>>(IN_PLACE_INDEX_1, inner_corpus.deref_move()));
        ret.construct_from_value(t);
    }

    #[inline]
    pub unsafe fn call_fn_3(
        &self,
        ret: Ptr<optional<variant<TraitsString, CopyConstructorStringTuple>, OptionalMoveBaseCopyableAnyVariant>>,
        i: integral_constant<usize>,
    ) {
        rt::object!(OptionalStringTupleList, mut inner_corpus = get_copy_2_3::<_, _, _, 232>(self.domains).parse_corpus_2::<AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>, MapValueString, AggregateOfImplStringValue>((*self.subs).deref_mut().index(1)));
        if !inner_corpus.to_bool() {
            *ret.m() = optional::from_nullopt_t(NULLOPT);
            return;
        }
        rt::object!(variant<TraitsString, CopyConstructorStringTuple>, t = variant::<TraitsString, CopyConstructorStringTuple>::construct_2::<TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>>(IN_PLACE_INDEX_2, inner_corpus.deref_move()));
        ret.construct_from_value(t);
    }
}

impl ParseWithDomainVariantClosure<tuple::tuple<AggregateOfImplValType, AggregateOfImplFieldType, AggregateOfImplYes>> {
    #[inline]
    pub unsafe fn call_array_type(
        &self,
        ret: Ptr<OptionalElementOfImplCorpusTypeVariantVariant>,
        i: integral_constant<usize>,
    ) {
        rt::object!(OptionalElementOfImplCorpusTypeVariant_2, mut inner_corpus = get_copy_0_tuple_2(self.domains).parse_corpus::<SequenceContainerOfImplConstructorOfClosureValType, vector<ValType, allocator<ValType>>, MapImplNumTypeVariant>((*self.subs).deref_mut().index(1)));
        if !inner_corpus.to_bool() {
            *ret.m() = OptionalElementOfImplCorpusTypeVariantVariant::from_nullopt_t(NULLOPT);
            return;
        }
        rt::object!(t = VariantElementOfImplCorpusType::construct_0(IN_PLACE_INDEX_0, inner_corpus.deref_move()));
        ret.construct_from_value(t);
    }

    #[inline]
    pub unsafe fn call_array_type_2(
        &self,
        ret: Ptr<OptionalElementOfImplCorpusTypeVariantVariant>,
        i: integral_constant<usize>,
    ) {
        rt::object!(OptionalTupleVariantVariant, mut inner_corpus = get_copy_1_tuple_2(self.domains).parse_corpus::<SequenceContainerOfImplFieldType, vector<FieldType, allocator<FieldType>>, AggregateOfImplConstructorOfClosure>((*self.subs).deref_mut().index(1)));
        if !inner_corpus.to_bool() {
            *ret.m() = OptionalElementOfImplCorpusTypeVariantVariant::from_nullopt_t(NULLOPT);
            return;
        }
        rt::object!(t = VariantElementOfImplCorpusType::construct_1(IN_PLACE_INDEX_1, inner_corpus.deref_move()));
        ret.construct_from_value(t);
    }

    #[inline]
    pub unsafe fn call_array_type_3(
        &self,
        ret: Ptr<OptionalElementOfImplCorpusTypeVariantVariant>,
        i: integral_constant<usize>,
    ) {
        let inner_corpus =
            get_copy_2_3::<_, _, _, 3256>(self.domains).parse_corpus_ir_object((*self.subs).deref_mut().index(1));
        if !inner_corpus.to_bool_3() {
            *ret.m() = OptionalElementOfImplCorpusTypeVariantVariant::from_nullopt_t(NULLOPT);
            return;
        }
        ret.construct_from_value(Ptr::to(
            &mut rt::scoped(VariantElementOfImplCorpusType::new_in_place_index_t_2(
                IN_PLACE_INDEX_2,
                inner_corpus.deref_move_3(),
            ))
            .0,
        ));
    }
}

impl ParseWithDomainVariantClosure<TupleNumTypeAggregateOfImpl> {
    #[inline]
    pub unsafe fn call_element_of_impl_corpus_type_tuple(
        &self,
        i: integral_constant<usize>,
    ) -> optional<variant_2<8, CopyAssignmentElementOfImplCorpusType>, OptionalMoveBaseElementOfImplCorpusTypeVariant>
    {
        let inner_corpus = get_copy_constructor_of_closure_0_num_type(self.domains)
            .parse_corpus_ir_object((*self.subs).deref_mut().index(1));
        if !inner_corpus.to_bool_2() {
            return optional::from_nullopt_t(NULLOPT);
        }
        optional::<variant_2<8, CopyAssignmentElementOfImplCorpusType>, OptionalMoveBaseElementOfImplCorpusTypeVariant>::from_value_2(Ptr::to(&mut variant_2::<8, CopyAssignmentElementOfImplCorpusType>::new_in_place_index_t::<tuple_1_3, _>(IN_PLACE_INDEX_0, *inner_corpus.deref_move_2())))
    }

    #[inline]
    pub unsafe fn call_element_of_impl_corpus_type_tuple_2(
        &self,
        i: integral_constant<usize>,
    ) -> optional<variant_2<8, CopyAssignmentElementOfImplCorpusType>, OptionalMoveBaseElementOfImplCorpusTypeVariant>
    {
        let inner_corpus =
            get_copy_constructor_of_closure_1_num_type(self.domains).parse_corpus((*self.subs).deref_mut().index(1));
        if !inner_corpus.to_bool() {
            return optional::from_nullopt_t(NULLOPT);
        }
        optional::<variant_2<8, CopyAssignmentElementOfImplCorpusType>, OptionalMoveBaseElementOfImplCorpusTypeVariant>::from_value_2(Ptr::to(&mut variant_2::<8, CopyAssignmentElementOfImplCorpusType>::new_in_place_index_t_element_of_impl_corpus_type_variant(IN_PLACE_INDEX_1, inner_corpus.deref_move())))
    }
}

impl ParseWithDomainVariantClosure<TupleRecursionGroup> {
    #[inline]
    pub unsafe fn call_list(&self, ret: Ptr<OptionalList>, i: integral_constant<usize>) {
        rt::object!(OptionalTupleList, mut inner_corpus = get_copy_recursion_group_0(self.domains).parse_corpus::<(), (), ()>((*self.subs).deref_mut().index(1)));
        if !inner_corpus.to_bool() {
            *ret.m() = OptionalList::from_nullopt_t(NULLOPT);
            return;
        }
        rt::object!(t = VariantVariant::construct_0(IN_PLACE_INDEX_0, inner_corpus.deref_move()));
        ret.construct_from_value(t);
    }

    #[inline]
    pub unsafe fn call_list_2(&self, ret: Ptr<OptionalList>, i: integral_constant<usize>) {
        rt::object!(OptionalTupleList, mut inner_corpus = get_copy_recursion_group_1(self.domains).parse_corpus::<(), (), ()>((*self.subs).deref_mut().index(1)));
        if !inner_corpus.to_bool() {
            *ret.m() = OptionalList::from_nullopt_t(NULLOPT);
            return;
        }
        rt::object!(
            VariantVariant,
            t = VariantVariant::construct::<TupleVariant>(IN_PLACE_INDEX_1, inner_corpus.deref_move())
        );
        ret.construct_from_value(t);
    }
}

impl<T: Copy> ParseWithDomainVariantClosure<T> {
    #[inline]
    pub unsafe fn call_2<Domain0: Copy, Domain1: Copy, U: Copy, V: Copy, W: Copy>(
        &self,
        i: integral_constant<usize>,
    ) -> optional_3<variant_3<__traits_2<U, V>, W>>
    where
        Ptr<T>: one_of_impl::Get<Domain0, 0, Domain0, Domain1>,
        DomainBase<Domain0, U, U, vector<U, allocator<U>>, vector<U, allocator<U>>>: ParseCorpus<U>,
        W: NewWithIsolate<in_place_index_t<0>, U, U>,
    {
        let inner_corpus = <DomainBase<Domain0, U, U, vector<U, allocator<U>>, vector<U, allocator<U>>> as ParseCorpus<U>>::parse_corpus(&<Ptr<T> as one_of_impl::Get<Domain0, 0, Domain0, Domain1>>::get(self.domains).cast::<DomainBase<Domain0, U, U, vector<U, allocator<U>>, vector<U, allocator<U>>>>(), (*self.subs).deref_mut().index(1));
        if !inner_corpus.to_bool() {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        optional_3::from_value(variant_3::<__traits_2<U, V>, W>::new_in_place_index_t(
            IN_PLACE_INDEX_0,
            *inner_corpus.deref_move(),
        ))
    }

    #[inline]
    pub unsafe fn call<Domain0: Copy, Domain1: Copy, U: Copy, V: Copy>(
        &self,
        i: integral_constant<usize>,
    ) -> optional_3<variant_3<__traits_2<U, V>, UnionTriviallyAvailable<0, U, V, 1, 2>>>
    where
        Ptr<T>: one_of_impl::Get<Domain1, 1, Domain0, Domain1>,
        DomainBase<Domain1, V, V, vector<V, allocator<V>>, vector<V, allocator<V>>>: ParseCorpus<V>,
    {
        let inner_corpus = <DomainBase<Domain1, V, V, vector<V, allocator<V>>, vector<V, allocator<V>>> as ParseCorpus<V>>::parse_corpus(&<Ptr<T> as one_of_impl::Get<Domain1, 1, Domain0, Domain1>>::get(self.domains).cast::<DomainBase<Domain1, V, V, vector<V, allocator<V>>, vector<V, allocator<V>>>>(), (*self.subs).deref_mut().index(1));
        if !inner_corpus.to_bool() {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        optional_3::from_value(
            variant_3::<__traits_2<U, V>, UnionTriviallyAvailable<0, U, V, 1, 2>>::new_in_place_index_t_1(
                IN_PLACE_INDEX_1,
                *inner_corpus.deref_move(),
            ),
        )
    }

    #[inline]
    pub unsafe fn call_3<Domain1: Copy, U: Copy>(
        &self,
        i: integral_constant<usize>,
    ) -> optional_3<
        variant_3<__traits_2<ElementOfImplCorpusType, U>, UnionTriviallyAvailable<0, ElementOfImplCorpusType, U, 1, 2>>,
    >
    where
        Ptr<T>: one_of_impl::Get<ElementOfImpl<U>, 0, ElementOfImpl<U>, Domain1>,
    {
        let inner_corpus =
            <Ptr<T> as one_of_impl::Get<ElementOfImpl<U>, 0, ElementOfImpl<U>, Domain1>>::get(self.domains)
                .parse_corpus((*self.subs).deref_mut().index(1));
        if !inner_corpus.to_bool() {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        optional_3::from_value(variant_3::<
            __traits_2<ElementOfImplCorpusType, U>,
            UnionTriviallyAvailable<0, ElementOfImplCorpusType, U, 1, 2>,
        >::new_in_place_index_t(IN_PLACE_INDEX_0, *inner_corpus.deref_move()))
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
                optional<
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
    pub unsafe fn call_4(
        &self,
        ret: Ptr<
            optional<
                variant<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits<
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
                        __traits<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits<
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
                            __traits<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            __copy_constructor<
                                __traits<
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
        >,
        i: integral_constant<usize>,
    ) where
        variant<
            __traits<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits<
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
                __traits<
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
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                >,
                Ptr<
                    __dtor<
                        __traits<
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
            > + VisitAltAt<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __move_constructor<
                    __traits<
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
                __move_constructor<
                    __traits<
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
                GenericConstructClosure<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __move_constructor<
                        __traits<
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
        let inner_corpus = get_copy_0_3(self.domains).parse_corpus((*self.subs).deref_mut().index(1));
        if !inner_corpus.to_bool() {
            *ret.m() = optional::from_nullopt_t(NULLOPT);
            return;
        }
        ret.construct_from_value(Ptr::to(
            &mut rt::scoped(variant::<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits<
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
            >::with_in_place_index_t::<ElementOfImplCorpusType, _>(
                IN_PLACE_INDEX_0, *inner_corpus.deref_move()
            ))
            .0,
        ));
    }

    #[inline]
    pub unsafe fn call_5(
        &self,
        ret: Ptr<
            optional<
                variant<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits<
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
                        __traits<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits<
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
                            __traits<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            __copy_constructor<
                                __traits<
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
        >,
        i: integral_constant<usize>,
    ) where
        variant<
            __traits<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits<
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
                __traits<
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
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                >,
                Ptr<
                    __dtor<
                        __traits<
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
            > + VisitAltAt<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __move_constructor<
                    __traits<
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
                __move_constructor<
                    __traits<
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
                GenericConstructClosure<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __move_constructor<
                        __traits<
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
        rt::object!(OptionalI8TupleList, mut inner_corpus = get_copy_1_3(self.domains).parse_corpus((*self.subs).deref_mut().index(1)));
        if !inner_corpus.to_bool() {
            *ret.m() = optional::from_nullopt_t(NULLOPT);
            return;
        }
        rt::object!(
            variant<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits<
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
            t = variant::<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits<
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
                IN_PLACE_INDEX_1,
                inner_corpus.deref_move()
            )
        );
        ret.construct_from_value(t);
    }

    #[inline]
    pub unsafe fn call_6(
        &self,
        ret: Ptr<
            optional<
                variant<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits<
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
                        __traits<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits<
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
                            __traits<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            __copy_constructor<
                                __traits<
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
        >,
        i: integral_constant<usize>,
    ) where
        variant<
            __traits<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits<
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
                __traits<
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
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                >,
                Ptr<
                    __dtor<
                        __traits<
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
            > + VisitAltAt<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __move_constructor<
                    __traits<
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
                __move_constructor<
                    __traits<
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
                GenericConstructClosure<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __move_constructor<
                        __traits<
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
        rt::object!(OptionalI8List, mut inner_corpus = get_copy_2::<2, _, _, _, _, SequenceContainerOfImpl<vector<T, allocator<T>>, MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, TupleI8, TupleInRangeImpl<InRangeImpl<i8>>, vector<T, allocator<T>>>, list<TupleI8, allocator<TupleI8>>>, 568>(self.domains).parse_corpus((*self.subs).deref_mut().index(1)));
        if !inner_corpus.to_bool() {
            *ret.m() = optional::from_nullopt_t(NULLOPT);
            return;
        }
        rt::object!(
            variant<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits<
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
            t = variant::<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits<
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
                IN_PLACE_INDEX_2, inner_corpus.deref_move()
            )
        );
        ret.construct_from_value(t);
    }

    #[inline]
    pub unsafe fn call_7(
        &self,
        ret: Ptr<
            optional<
                variant<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits<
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
                        __traits<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits<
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
                            __traits<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            __copy_constructor<
                                __traits<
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
        >,
        i: integral_constant<usize>,
    ) where
        optional<
            vector<T, allocator<T>>,
            __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
        >: rt::Destroy,
        variant<
            __traits<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits<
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
                __traits<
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
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                >,
                Ptr<
                    __dtor<
                        __traits<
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
            > + VisitAltAt<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __move_constructor<
                    __traits<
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
                __move_constructor<
                    __traits<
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
                GenericConstructClosure<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __move_constructor<
                        __traits<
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
        rt::object!(optional<vector<T, allocator<T>>, __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>>, mut inner_corpus = get_copy_2::<3, _, _, _, _, SequenceContainerOfImpl<vector<T, allocator<T>>, ArbitraryImpl<T>, vector<T, allocator<T>>, ContainerDictionary<vector<T, allocator<T>>>, optional<DictionaryEntry<vector<T, allocator<T>>>, __optional_move_base<DictionaryEntry<vector<T, allocator<T>>>, __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>>>>, 920>(self.domains).parse_corpus((*self.subs).deref_mut().index(1)));
        if !inner_corpus.to_bool() {
            *ret.m() = optional::from_nullopt_t(NULLOPT);
            return;
        }
        ret.construct_from_value(Ptr::to(
            &mut rt::scoped(variant::<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits<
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
            >::with_in_place_index_t_3(IN_PLACE_INDEX_3, inner_corpus.deref_move()))
            .0,
        ));
    }
}

impl ParseWithDomainVariantClosure<TupleFuzzExtMulPairwiseTree> {
    #[inline]
    pub unsafe fn call_ext_mul_pairwise_tree_closure(
        &self,
        i: integral_constant<usize>,
    ) -> optional<
        variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
        OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
    > {
        let inner_corpus = get_copy_0_tuple_2(self.domains).parse_corpus((*self.subs).deref_mut().index(1));
        if !inner_corpus.to_bool() {
            return optional::from_nullopt_t(NULLOPT);
        }
        optional::<
            variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
            OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
        >::from_value_2(Ptr::to(&mut variant::<
            TraitsElementOfImplCorpusType,
            CopyConstructorElementOfImplCorpusType,
        >::with_in_place_index_t::<ElementOfImplCorpusType, _>(
            IN_PLACE_INDEX_0, *inner_corpus.deref_move()
        )))
    }

    #[inline]
    pub unsafe fn call_ext_mul_pairwise_tree_closure_2(
        &self,
        i: integral_constant<usize>,
    ) -> optional<
        variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
        OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
    > {
        let inner_corpus = get_copy_1_tuple_2(self.domains).parse_corpus((*self.subs).deref_mut().index(1));
        if !inner_corpus.to_bool() {
            return optional::from_nullopt_t(NULLOPT);
        }
        optional::<
            variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
            OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
        >::from_value_2(Ptr::to(&mut variant::<
            TraitsElementOfImplCorpusType,
            CopyConstructorElementOfImplCorpusType,
        >::with_in_place_index_t_1::<ElementOfImplCorpusType, _>(
            IN_PLACE_INDEX_1, *inner_corpus.deref_move()
        )))
    }

    #[inline]
    pub unsafe fn call_ext_mul_pairwise_tree_closure_3(
        &self,
        i: integral_constant<usize>,
    ) -> optional<
        variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
        OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
    > {
        let inner_corpus = get_copy_2_3::<_, _, _, 160>(self.domains).parse_corpus((*self.subs).deref_mut().index(1));
        if !inner_corpus.to_bool_3() {
            return optional::from_nullopt_t(NULLOPT);
        }
        optional::<
            variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
            OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
        >::from_value_2(Ptr::to(&mut variant::<
            TraitsElementOfImplCorpusType,
            CopyConstructorElementOfImplCorpusType,
        >::with_in_place_index_t_2(
            IN_PLACE_INDEX_2, inner_corpus.deref_move_3()
        )))
    }
}

impl ParseWithDomainVariantClosure<TupleElementOfImplU32<ElementOfImplGenericKind>> {
    #[inline]
    pub unsafe fn call_element_of_impl_corpus_type_variant(
        &self,
        i: integral_constant<usize>,
    ) -> OptionalElementOfImplCorpusTypeVariantU32 {
        let inner_corpus = get_copy_u32_0(self.domains).parse_corpus((*self.subs).deref_mut().index(1));
        if !inner_corpus.to_bool() {
            return OptionalElementOfImplCorpusTypeVariantU32::from_nullopt_t(NULLOPT);
        }
        OptionalElementOfImplCorpusTypeVariantU32::from_value(variant_3::<
            __traits_2<ElementOfImplCorpusType, u32>,
            UnionElementOfImplCorpusTypeU32,
        >::new_in_place_index_t(
            IN_PLACE_INDEX_0, *inner_corpus.deref_move()
        ))
    }
}

impl ParseWithDomainVariantClosure<TupleI8InRangeImpl> {
    #[inline]
    pub unsafe fn call_i8(&self, i: integral_constant<usize>) -> OptionalI8Variant {
        let inner_corpus = get_copy_i8_element_of_impl_1(self.domains).parse_corpus((*self.subs).deref_mut().index(1));
        if !inner_corpus.to_bool() {
            return OptionalI8Variant::from_nullopt_t(NULLOPT);
        }
        OptionalI8Variant::from_value(
            variant_3::<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>::new_in_place_index_t_1(
                IN_PLACE_INDEX_1,
                *inner_corpus.deref_move(),
            ),
        )
    }
}

impl ParseWithDomainVariantClosure<TupleConstructorOfClosure> {
    #[inline]
    pub unsafe fn call_element_of_impl_corpus_type_tuple_tuple(
        &self,
        i: integral_constant<usize>,
    ) -> optional<
        variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
        OptionalMoveBaseElementOfImplCorpusTypeVariantVariant,
    > {
        let inner_corpus = get_copy_constructor_of_closure_0_constructor_of_closure(self.domains)
            .parse_corpus((*self.subs).deref_mut().index(1));
        if !inner_corpus.to_bool() {
            return optional::from_nullopt_t(NULLOPT);
        }
        optional::<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>, OptionalMoveBaseElementOfImplCorpusTypeVariantVariant>::from_value_2(Ptr::to(&mut variant_2::<8, CopyAssignmentElementOfImplCorpusTypeTuple>::new_in_place_index_t_element_of_impl_corpus_type_tuple(IN_PLACE_INDEX_0, inner_corpus.deref_move())))
    }

    #[inline]
    pub unsafe fn call_element_of_impl_corpus_type_tuple_tuple_2(
        &self,
        i: integral_constant<usize>,
    ) -> optional<
        variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
        OptionalMoveBaseElementOfImplCorpusTypeVariantVariant,
    > {
        let inner_corpus = get_copy_constructor_of_closure_1_constructor_of_closure(self.domains)
            .parse_corpus((*self.subs).deref_mut().index(1));
        if !inner_corpus.to_bool_2() {
            return optional::from_nullopt_t(NULLOPT);
        }
        optional::<
            variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
            OptionalMoveBaseElementOfImplCorpusTypeVariantVariant,
        >::from_value_2(Ptr::to(
            &mut variant_2::<8, CopyAssignmentElementOfImplCorpusTypeTuple>::new_in_place_index_t_1::<
                TupleTuple<tuple_1_3>,
                _,
            >(IN_PLACE_INDEX_1, *inner_corpus.deref_move_2()),
        ))
    }
}

pub trait ParseCorpus<ValueType>: Sized {
    unsafe fn parse_corpus(&self, obj: Ptr<IRObject>) -> optional_2<ValueType>;
}

pub type ParseWithDomainVariantClosureValue =
    ParseWithDomainVariantClosure<tuple::tuple<Domain<Value>, MapImplValueVector, MapImplStringMap>>;

pub type ParseWithDomainVariantClosureI32 =
    ParseWithDomainVariantClosure<TupleElementOfImplArbitraryImpl<ElementOfImpl<i32>, ArbitraryImpl<i32>>>;

rt::forward!(ParseWithDomainVariantClosure<TupleValueDomainDomain> as Call_41<CopyableAny, CopyableAny, CopyableAny, CopyableAny, UnionCopyableAny0>: call(&self, ret: Ptr<OptionalCopyableAnyVariant>, i: integral_constant<usize>) = Self::call_value);
rt::forward!(ParseWithDomainVariantClosureValue as Call_40<variant<TraitsString, CopyConstructorStringTuple>>: call(&self, ret: Ptr<optional<variant<TraitsString, CopyConstructorStringTuple>, OptionalMoveBaseCopyableAnyVariant>>, i: integral_constant<usize>) = Self::call_fn_2);
rt::forward!(ParseWithDomainVariantClosure<tuple::tuple<AggregateOfImplValType, AggregateOfImplFieldType, AggregateOfImplYes>> as Call_40<VariantElementOfImplCorpusType>: call(&self, ret: Ptr<OptionalElementOfImplCorpusTypeVariantVariant>, i: integral_constant<usize>) = Self::call_array_type);
rt::forward!(ParseWithDomainVariantClosure<TupleNumTypeAggregateOfImpl> as Call_28<optional<variant_2<8, CopyAssignmentElementOfImplCorpusType>, OptionalMoveBaseElementOfImplCorpusTypeVariant>, (), ()>: call(&self, i: integral_constant<usize>) -> optional<variant_2<8, CopyAssignmentElementOfImplCorpusType>, OptionalMoveBaseElementOfImplCorpusTypeVariant> = Self::call_element_of_impl_corpus_type_tuple);

impl<U: Copy, V: Copy, T: Copy, Domain1: Copy, Domain0: Copy>
    Call_28<optional_3<variant_3<__traits_2<U, V>, UnionTriviallyAvailable<0, U, V, 1, 2>>>, Domain1, Domain0>
    for ParseWithDomainVariantClosure<T>
where
    Ptr<T>: one_of_impl::Get<Domain1, 1, Domain0, Domain1>,
    DomainBase<Domain1, V, V, vector<V, allocator<V>>, vector<V, allocator<V>>>: ParseCorpus<V>,
{
    #[inline(always)]
    unsafe fn call(
        &self,
        i: integral_constant<usize>,
    ) -> optional_3<variant_3<__traits_2<U, V>, UnionTriviallyAvailable<0, U, V, 1, 2>>> {
        ParseWithDomainVariantClosure::<T>::call::<Domain0, Domain1, U, V>(self, i)
    }
}

impl<T: Copy>
    Call_41<
        ElementOfImplCorpusType,
        list<TupleI8Variant, allocator<TupleI8Variant>>,
        list<TupleI8, allocator<TupleI8>>,
        vector<T, allocator<T>>,
        UnionAvailable<
            __union_1<
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            0,
        >,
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
                optional<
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
        __traits<
            ElementOfImplCorpusType,
            list<TupleI8Variant, allocator<TupleI8Variant>>,
            list<TupleI8, allocator<TupleI8>>,
            vector<T, allocator<T>>,
        >,
        __copy_constructor<
            __traits<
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
            __traits<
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
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
            >,
            Ptr<
                __dtor<
                    __traits<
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
        > + VisitAltAt<
            __traits<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            __move_constructor<
                __traits<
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
            __move_constructor<
                __traits<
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
            GenericConstructClosure<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __move_constructor<
                    __traits<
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
        &self,
        ret: Ptr<
            optional<
                variant<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits<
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
                        __traits<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits<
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
                            __traits<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            __copy_constructor<
                                __traits<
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
        >,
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
                    optional<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_move_base<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                        >,
                    >,
                >,
            >,
        >::call_4(self, ret, i)
    }
}

rt::forward!(ParseWithDomainVariantClosure<TupleConstructorOfClosure> as Call_28<optional<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>, OptionalMoveBaseElementOfImplCorpusTypeVariantVariant>, (), ()>: call(&self, i: integral_constant<usize>) -> optional<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>, OptionalMoveBaseElementOfImplCorpusTypeVariantVariant> = Self::call_element_of_impl_corpus_type_tuple_tuple);

pub unsafe fn serialize_with_domain_tuple_value_tuple(
    ret: Ptr<IRObject>,
    domains: Ptr<TupleValueDomain>,
    corpus: Ptr<TupleCopyableAny>,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = obj.mutable_subs();
    apply_index_serialize_with_domain_tuple_closure_1_6(SerializeWithDomainTupleClosure::<
        TupleValueDomain,
        TupleCopyableAny,
    > {
        subs,
        domains,
        corpus,
    });
    ret.construct_move(obj.p());
}

pub unsafe fn serialize_with_domain_tuple<T: Copy, U: Copy, const N: usize>(
    ret: Ptr<IRObject>,
    domains: Ptr<T>,
    corpus: Ptr<U>,
) where
    SerializeWithDomainTupleClosure<T, U>: ApplyIndexUpdateMemoryDictionaryClosure<
            N,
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
            0,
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
        >,
{
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = obj.mutable_subs();
    <SerializeWithDomainTupleClosure<T, U> as ApplyIndexUpdateMemoryDictionaryClosure<
        N,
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
        0,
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
    >>::apply_index(SerializeWithDomainTupleClosure::<T, U> { subs, domains, corpus });
    ret.construct_move(obj.p());
}

pub unsafe fn serialize_with_domain_tuple_simd128(
    ret: Ptr<IRObject>,
    domains: Ptr<TupleSimd128Domain>,
    corpus: Ptr<TupleCopyableAnyCopyableAny>,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = obj.mutable_subs();
    apply_index_serialize_with_domain_tuple_closure_2(SerializeWithDomainTupleClosure::<
        TupleSimd128Domain,
        TupleCopyableAnyCopyableAny,
    > {
        subs,
        domains,
        corpus,
    });
    ret.construct_move(obj.p());
}

pub unsafe fn serialize_with_domain_tuple_i32_array(
    ret: Ptr<IRObject>,
    domains: Ptr<TupleAggregateOfImpl<AggregateOfImplI32ArbitraryImpl>>,
    corpus: Ptr<TupleArray<array<i32, 4>>>,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = obj.mutable_subs();
    apply_index_serialize_with_domain_tuple_closure_1_12(SerializeWithDomainTupleClosureI32ArbitraryImpl {
        subs,
        domains,
        corpus,
    });
    ret.construct_move(obj.p());
}

pub unsafe fn serialize_with_domain_tuple_module_graph_spec(
    ret: Ptr<IRObject>,
    domains: Ptr<TupleAggregateOfImpl<AggregateOfImplDriverActionSpec>>,
    corpus: Ptr<TupleU8Tuple>,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = obj.mutable_subs();
    apply_index_serialize_with_domain_tuple_closure_1_20(SerializeWithDomainTupleClosure::<
        TupleAggregateOfImpl<AggregateOfImplDriverActionSpec>,
        TupleU8Tuple,
    > {
        subs,
        domains,
        corpus,
    });
    ret.construct_move(obj.p());
}

pub unsafe fn serialize_with_domain_tuple_field_type_aggregate_of_impl(
    ret: Ptr<IRObject>,
    domains: Ptr<TupleAggregateOfImpl<AggregateOfImplConstructorOfClosure>>,
    corpus: Ptr<TupleElementOfImplCorpusTypeTuple>,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = obj.mutable_subs();
    apply_index_serialize_with_domain_tuple_closure_1_18(SerializeWithDomainTupleClosure::<
        TupleAggregateOfImpl<AggregateOfImplConstructorOfClosure>,
        TupleElementOfImplCorpusTypeTuple,
    > {
        subs,
        domains,
        corpus,
    });
    ret.construct_move(obj.p());
}

pub unsafe fn serialize_with_domain_tuple_num_type_aggregate_of_impl(
    ret: Ptr<IRObject>,
    domains: Ptr<TupleAggregateOfImpl<AggregateOfImpl_2>>,
    corpus: Ptr<TupleTuple<tuple_1_3>>,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = obj.mutable_subs();
    apply_index_serialize_with_domain_tuple_closure_1_15(SerializeWithDomainTupleClosure::<
        TupleAggregateOfImpl<AggregateOfImpl_2>,
        TupleTuple<tuple_1_3>,
    > {
        subs,
        domains,
        corpus,
    });
    ret.construct_move(obj.p());
}

pub unsafe fn serialize_with_domain_tuple_bool_tuple(
    ret: Ptr<IRObject>,
    domains: Ptr<TupleBoolArbitraryImpl>,
    corpus: Ptr<TupleBool>,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = obj.mutable_subs();
    apply_index_serialize_with_domain_tuple_closure_1_3(SerializeWithDomainTupleClosure::<
        TupleBoolArbitraryImpl,
        TupleBool,
    > {
        subs,
        domains,
        corpus,
    });
    ret.construct_move(obj.p());
}

pub unsafe fn serialize_with_domain_tuple_f64(
    ret: Ptr<IRObject>,
    domains: Ptr<TupleF64ArbitraryImpl>,
    corpus: Ptr<TupleF64>,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = obj.mutable_subs();
    apply_index_serialize_with_domain_tuple_closure_1_4(SerializeWithDomainTupleClosure::<
        TupleF64ArbitraryImpl,
        TupleF64,
    > {
        subs,
        domains,
        corpus,
    });
    ret.construct_move(obj.p());
}

pub unsafe fn serialize_with_domain_tuple_value(
    ret: Ptr<IRObject>,
    domains: Ptr<TupleStringArbitraryImplValue>,
    corpus: Ptr<TupleStringBasicStringCopyableAny>,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = obj.mutable_subs();
    apply_index_serialize_with_domain_tuple_closure_2_6(SerializeWithDomainTupleClosure::<
        TupleStringArbitraryImplValue,
        TupleStringBasicStringCopyableAny,
    > {
        subs,
        domains,
        corpus,
    });
    ret.construct_move(obj.p());
}

pub unsafe fn serialize_with_domain_tuple_string_arbitrary_impl(
    ret: Ptr<IRObject>,
    domains: Ptr<TupleStringArbitraryImplString>,
    corpus: Ptr<TupleStringBasicStringI8>,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = obj.mutable_subs();
    apply_index_serialize_with_domain_tuple_closure_1_10(SerializeWithDomainTupleClosure::<
        TupleStringArbitraryImplString,
        TupleStringBasicStringI8,
    > {
        subs,
        domains,
        corpus,
    });
    ret.construct_move(obj.p());
}

pub unsafe fn serialize_with_domain_tuple_edge_kind(
    ret: Ptr<IRObject>,
    domains: Ptr<TupleU8ArbitraryImpl>,
    corpus: Ptr<TupleU8ElementOfImplCorpusType>,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = obj.mutable_subs();
    apply_index_serialize_with_domain_tuple_closure_2_2(SerializeWithDomainTupleClosure::<
        TupleU8ArbitraryImpl,
        TupleU8ElementOfImplCorpusType,
    > {
        subs,
        domains,
        corpus,
    });
    ret.construct_move(obj.p());
}

pub unsafe fn serialize_with_domain_tuple_u32(
    ret: Ptr<IRObject>,
    domains: Ptr<TupleU32ArbitraryImpl>,
    corpus: Ptr<tuple_1_4>,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = obj.mutable_subs();
    apply_index_serialize_with_domain_tuple_closure_1_5(SerializeWithDomainTupleClosure::<
        TupleU32ArbitraryImpl,
        tuple_1_4,
    > {
        subs,
        domains,
        corpus,
    });
    ret.construct_move(obj.p());
}

pub unsafe fn serialize_with_domain_tuple_string_map(
    ret: Ptr<IRObject>,
    domains: Ptr<TupleStringMap>,
    corpus: Ptr<TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>>,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = obj.mutable_subs();
    apply_index_serialize_with_domain_tuple_closure_1_16(SerializeWithDomainTupleClosureString {
        subs,
        domains,
        corpus,
    });
    ret.construct_move(obj.p());
}

pub unsafe fn serialize_with_domain_tuple_i32_set(
    ret: Ptr<IRObject>,
    domains: Ptr<TupleI32SetAssociativeContainerOfImpl>,
    corpus: Ptr<TupleListList<list<i32, allocator<i32>>>>,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = obj.mutable_subs();
    apply_index_serialize_with_domain_tuple_closure_2_5(SerializeWithDomainTupleClosureI32InRangeImpl {
        subs,
        domains,
        corpus,
    });
    ret.construct_move(obj.p());
}

pub unsafe fn serialize_with_domain_tuple_u8(
    ret: Ptr<IRObject>,
    domains: Ptr<TupleElementOfImplArbitraryImpl<ElementOfImpl<DriverActionKind>, ArbitraryImpl<u8>>>,
    corpus: Ptr<TupleElementOfImplCorpusTypeU8>,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = obj.mutable_subs();
    apply_index_serialize_with_domain_tuple_closure_2_4(SerializeWithDomainTupleClosureU8 { subs, domains, corpus });
    ret.construct_move(obj.p());
}

pub unsafe fn serialize_with_domain_tuple_value_type(
    ret: Ptr<IRObject>,
    domains: Ptr<TupleValueTypeElementOfImpl>,
    corpus: Ptr<tuple_1_3>,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = obj.mutable_subs();
    apply_index_serialize_with_domain_tuple_closure_1_7(SerializeWithDomainTupleClosure::<
        TupleValueTypeElementOfImpl,
        tuple_1_3,
    > {
        subs,
        domains,
        corpus,
    });
    ret.construct_move(obj.p());
}

pub unsafe fn serialize_with_domain_tuple_float32(
    ret: Ptr<IRObject>,
    domains: Ptr<TupleWasmOpcodeElementOfImplFloat32>,
    corpus: Ptr<TupleElementOfImplCorpusTypeCopyableAny>,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = obj.mutable_subs();
    apply_index_serialize_with_domain_tuple_closure_2_3(SerializeWithDomainTupleClosure::<
        TupleWasmOpcodeElementOfImplFloat32,
        TupleElementOfImplCorpusTypeCopyableAny,
    > {
        subs,
        domains,
        corpus,
    });
    ret.construct_move(obj.p());
}

pub unsafe fn serialize_with_domain_tuple_i8_tuple(
    ret: Ptr<IRObject>,
    domains: Ptr<TupleInRangeImpl<InRangeImpl<i8>>>,
    corpus: Ptr<TupleI8>,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = obj.mutable_subs();
    apply_index_serialize_with_domain_tuple_closure_1(SerializeWithDomainTupleClosure::<
        TupleInRangeImpl<InRangeImpl<i8>>,
        TupleI8,
    > {
        subs,
        domains,
        corpus,
    });
    ret.construct_move(obj.p());
}

pub unsafe fn serialize_with_domain_tuple_i32_in_range_impl(
    ret: Ptr<IRObject>,
    domains: Ptr<TupleInRangeImpl<InRangeImpl<i32>>>,
    corpus: Ptr<tuple_1_2>,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = obj.mutable_subs();
    apply_index_serialize_with_domain_tuple_closure_1_2(SerializeWithDomainTupleClosure::<
        TupleInRangeImpl<InRangeImpl<i32>>,
        tuple_1_2,
    > {
        subs,
        domains,
        corpus,
    });
    ret.construct_move(obj.p());
}

pub unsafe fn serialize_with_domain_tuple_fn(
    ret: Ptr<IRObject>,
    domains: Ptr<TupleFnMapImpl>,
    corpus: Ptr<TupleTuple<TupleCopyableAny>>,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = obj.mutable_subs();
    apply_index_serialize_with_domain_tuple_closure_1_13(SerializeWithDomainTupleClosure::<
        TupleFnMapImpl,
        TupleTuple<TupleCopyableAny>,
    > {
        subs,
        domains,
        corpus,
    });
    ret.construct_move(obj.p());
}

pub unsafe fn serialize_with_domain_tuple_flag(
    ret: Ptr<IRObject>,
    domains: Ptr<TupleOneOfImpl<OneOfImplFlag>>,
    corpus: Ptr<TupleFlagVariant>,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = obj.mutable_subs();
    apply_index_serialize_with_domain_tuple_closure_1_9(SerializeWithDomainTupleClosure::<
        TupleOneOfImpl<OneOfImplFlag>,
        TupleFlagVariant,
    > {
        subs,
        domains,
        corpus,
    });
    ret.construct_move(obj.p());
}

pub unsafe fn serialize_with_domain_tuple_i8_one_of_impl(
    ret: Ptr<IRObject>,
    domains: Ptr<TupleOneOfImpl<OneOfImplI8>>,
    corpus: Ptr<TupleI8Variant>,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = obj.mutable_subs();
    apply_index_serialize_with_domain_tuple_closure_1_8(SerializeWithDomainTupleClosure::<
        TupleOneOfImpl<OneOfImplI8>,
        TupleI8Variant,
    > {
        subs,
        domains,
        corpus,
    });
    ret.construct_move(obj.p());
}

pub unsafe fn serialize_with_domain_tuple_bool_arbitrary_impl(
    ret: Ptr<IRObject>,
    domains: Ptr<TupleConstructorOfClosureOneOfImpl>,
    corpus: Ptr<TupleElementOfImplCorpusTypeVariantVariant>,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = obj.mutable_subs();
    apply_index_serialize_with_domain_tuple_closure_2_8(SerializeWithDomainTupleClosure::<
        TupleConstructorOfClosureOneOfImpl,
        TupleElementOfImplCorpusTypeVariantVariant,
    > {
        subs,
        domains,
        corpus,
    });
    ret.construct_move(obj.p());
}

pub unsafe fn serialize_with_domain_tuple_value_sequence_container_of_impl(
    ret: Ptr<IRObject>,
    domains: Ptr<TupleVector<SequenceContainerOfImplValue>>,
    corpus: Ptr<TupleList<list<CopyableAny, allocator<CopyableAny>>>>,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = obj.mutable_subs();
    apply_index_serialize_with_domain_tuple_closure_1_11(SerializeWithDomainTupleClosureValue {
        subs,
        domains,
        corpus,
    });
    ret.construct_move(obj.p());
}

pub unsafe fn serialize_with_domain_tuple_field_type_vector(
    ret: Ptr<IRObject>,
    domains: Ptr<TupleVector<SequenceContainerOfImplFieldType>>,
    corpus: Ptr<
        TupleList<
            list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
        >,
    >,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = obj.mutable_subs();
    apply_index_serialize_with_domain_tuple_closure_1_19(SerializeWithDomainTupleClosureFieldType {
        subs,
        domains,
        corpus,
    });
    ret.construct_move(obj.p());
}

pub unsafe fn serialize_with_domain_tuple_module(
    ret: Ptr<IRObject>,
    domains: Ptr<TupleVector<SequenceContainerOfImplModule>>,
    corpus: Ptr<TupleList<list<CopyableAny, allocator<CopyableAny>>>>,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = obj.mutable_subs();
    apply_index_serialize_with_domain_tuple_closure_1_14(SerializeWithDomainTupleClosureModule {
        subs,
        domains,
        corpus,
    });
    ret.construct_move(obj.p());
}

pub unsafe fn serialize_with_domain_tuple_recursion_group(
    ret: Ptr<IRObject>,
    domains: Ptr<TupleVector<SequenceContainerOfImplRecursionGroup>>,
    corpus: Ptr<TupleList<list<VariantVariant, allocator<VariantVariant>>>>,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = obj.mutable_subs();
    apply_index_serialize_with_domain_tuple_closure_1_21(SerializeWithDomainTupleClosureRecursionGroup {
        subs,
        domains,
        corpus,
    });
    ret.construct_move(obj.p());
}

pub unsafe fn serialize_with_domain_tuple_bool_element_of_impl(
    ret: Ptr<IRObject>,
    domains: Ptr<TupleSubTypeSequenceContainerOfImpl>,
    corpus: Ptr<TupleVariant>,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = obj.mutable_subs();
    apply_index_serialize_with_domain_tuple_closure_2_9(SerializeWithDomainTupleClosure::<
        TupleSubTypeSequenceContainerOfImpl,
        TupleVariant,
    > {
        subs,
        domains,
        corpus,
    });
    ret.construct_move(obj.p());
}

pub unsafe fn serialize_with_domain_tuple_val_type(
    ret: Ptr<IRObject>,
    domains: Ptr<TupleSequenceContainerOfImpl<SequenceContainerOfImplConstructorOfClosureValType>>,
    corpus: Ptr<
        TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
    >,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = obj.mutable_subs();
    apply_index_serialize_with_domain_tuple_closure_2_7(SerializeWithDomainTupleClosureConstructorOfClosure {
        subs,
        domains,
        corpus,
    });
    ret.construct_move(obj.p());
}

pub unsafe fn serialize_with_domain_tuple_num_type_variant(
    ret: Ptr<IRObject>,
    domains: Ptr<TupleNumTypeVariant>,
    corpus: Ptr<TupleElementOfImplCorpusTypeVariant>,
) {
    rt::scoped!(IRObject, obj = IRObject::new());
    let subs = obj.mutable_subs();
    apply_index_serialize_with_domain_tuple_closure_1_17(SerializeWithDomainTupleClosure::<
        TupleNumTypeVariant,
        TupleElementOfImplCorpusTypeVariant,
    > {
        subs,
        domains,
        corpus,
    });
    ret.construct_move(obj.p());
}

pub trait ApplyIndexUpdateMemoryDictionaryClosure<
    const N: usize,
    T,
    U,
    V,
    const M: i32,
    W,
    X,
    Y,
    Z,
    T2,
    T2_2,
    T2_3,
    T2_4,
    T2_5,
    T2_6,
    T2_7,
    const K: usize,
    const L: usize,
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
>: Sized
{
    unsafe fn apply_index(f: Self);
}

rt::forward!(Ptr<IRObject> as SerializeWithDomainTuple<TupleValueDomain, TupleCopyableAny>: serialize_with_domain_tuple(ret: Self, domains: Ptr<TupleValueDomain>, corpus: Ptr<TupleCopyableAny>) = serialize_with_domain_tuple_value_tuple);
rt::forward!(Ptr<IRObject> as aggregate_of_impl::SerializeWithDomainTuple<TupleSimd128Domain, TupleCopyableAnyCopyableAny>: serialize_with_domain_tuple(ret: Self, domains: Ptr<TupleSimd128Domain>, corpus: Ptr<TupleCopyableAnyCopyableAny>) = serialize_with_domain_tuple_simd128);
rt::forward!(Ptr<IRObject> as SerializeWithDomainTupleI32<TupleAggregateOfImpl<AggregateOfImplI32ArbitraryImpl>, TupleArray<array<i32, 4>>>: serialize_with_domain_tuple(ret: Self, domains: Ptr<TupleAggregateOfImpl<AggregateOfImplI32ArbitraryImpl>>, corpus: Ptr<TupleArray<array<i32, 4>>>) = serialize_with_domain_tuple_i32_array);
rt::forward!(Ptr<IRObject> as SerializeWithDomainTupleModuleGraphSpec<TupleAggregateOfImpl<AggregateOfImplDriverActionSpec>, TupleU8Tuple>: serialize_with_domain_tuple(ret: Self, domains: Ptr<TupleAggregateOfImpl<AggregateOfImplDriverActionSpec>>, corpus: Ptr<TupleU8Tuple>) = serialize_with_domain_tuple_module_graph_spec);
rt::forward!(Ptr<IRObject> as SerializeWithDomainTupleModuleGraphSpec<TupleAggregateOfImpl<AggregateOfImplConstructorOfClosure>, TupleElementOfImplCorpusTypeTuple>: serialize_with_domain_tuple(ret: Self, domains: Ptr<TupleAggregateOfImpl<AggregateOfImplConstructorOfClosure>>, corpus: Ptr<TupleElementOfImplCorpusTypeTuple>) = serialize_with_domain_tuple_field_type_aggregate_of_impl);
rt::forward!(Ptr<IRObject> as SerializeWithDomainTuple<TupleAggregateOfImpl<AggregateOfImpl_2>, TupleTuple<tuple_1_3>>: serialize_with_domain_tuple(ret: Self, domains: Ptr<TupleAggregateOfImpl<AggregateOfImpl_2>>, corpus: Ptr<TupleTuple<tuple_1_3>>) = serialize_with_domain_tuple_num_type_aggregate_of_impl);
rt::forward!(Ptr<IRObject> as SerializeWithDomainTuple<TupleBoolArbitraryImpl, TupleBool>: serialize_with_domain_tuple(ret: Self, domains: Ptr<TupleBoolArbitraryImpl>, corpus: Ptr<TupleBool>) = serialize_with_domain_tuple_bool_tuple);
rt::forward!(Ptr<IRObject> as SerializeWithDomainTuple<TupleF64ArbitraryImpl, TupleF64>: serialize_with_domain_tuple(ret: Self, domains: Ptr<TupleF64ArbitraryImpl>, corpus: Ptr<TupleF64>) = serialize_with_domain_tuple_f64);
rt::forward!(Ptr<IRObject> as aggregate_of_impl::SerializeWithDomainTuple<TupleStringArbitraryImplValue, TupleStringBasicStringCopyableAny>: serialize_with_domain_tuple(ret: Self, domains: Ptr<TupleStringArbitraryImplValue>, corpus: Ptr<TupleStringBasicStringCopyableAny>) = serialize_with_domain_tuple_value);
rt::forward!(Ptr<IRObject> as SerializeWithDomainTuple<TupleStringArbitraryImplString, TupleStringBasicStringI8>: serialize_with_domain_tuple(ret: Self, domains: Ptr<TupleStringArbitraryImplString>, corpus: Ptr<TupleStringBasicStringI8>) = serialize_with_domain_tuple_string_arbitrary_impl);
rt::forward!(Ptr<IRObject> as aggregate_of_impl::SerializeWithDomainTuple<TupleU8ArbitraryImpl, TupleU8ElementOfImplCorpusType>: serialize_with_domain_tuple(ret: Self, domains: Ptr<TupleU8ArbitraryImpl>, corpus: Ptr<TupleU8ElementOfImplCorpusType>) = serialize_with_domain_tuple_edge_kind);
rt::forward!(Ptr<IRObject> as SerializeWithDomainTupleI32<TupleU32ArbitraryImpl, tuple_1_4>: serialize_with_domain_tuple(ret: Self, domains: Ptr<TupleU32ArbitraryImpl>, corpus: Ptr<tuple_1_4>) = serialize_with_domain_tuple_u32);
rt::forward!(Ptr<IRObject> as SerializeWithDomainTuple<TupleStringMap, TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>>: serialize_with_domain_tuple(ret: Self, domains: Ptr<TupleStringMap>, corpus: Ptr<TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>>) = serialize_with_domain_tuple_string_map);
rt::forward!(Ptr<IRObject> as aggregate_of_impl::SerializeWithDomainTuple<TupleI32SetAssociativeContainerOfImpl, TupleListList<list<i32, allocator<i32>>>>: serialize_with_domain_tuple(ret: Self, domains: Ptr<TupleI32SetAssociativeContainerOfImpl>, corpus: Ptr<TupleListList<list<i32, allocator<i32>>>>) = serialize_with_domain_tuple_i32_set);
rt::forward!(Ptr<IRObject> as aggregate_of_impl::SerializeWithDomainTuple<TupleElementOfImplArbitraryImpl<ElementOfImpl<DriverActionKind>, ArbitraryImpl<u8>>, TupleElementOfImplCorpusTypeU8>: serialize_with_domain_tuple(ret: Self, domains: Ptr<TupleElementOfImplArbitraryImpl<ElementOfImpl<DriverActionKind>, ArbitraryImpl<u8>>>, corpus: Ptr<TupleElementOfImplCorpusTypeU8>) = serialize_with_domain_tuple_u8);
rt::forward!(Ptr<IRObject> as SerializeWithDomainTupleModuleGraphSpec<TupleValueTypeElementOfImpl, tuple_1_3>: serialize_with_domain_tuple(ret: Self, domains: Ptr<TupleValueTypeElementOfImpl>, corpus: Ptr<tuple_1_3>) = serialize_with_domain_tuple_value_type);
rt::forward!(Ptr<IRObject> as aggregate_of_impl::SerializeWithDomainTuple<TupleWasmOpcodeElementOfImplFloat32, TupleElementOfImplCorpusTypeCopyableAny>: serialize_with_domain_tuple(ret: Self, domains: Ptr<TupleWasmOpcodeElementOfImplFloat32>, corpus: Ptr<TupleElementOfImplCorpusTypeCopyableAny>) = serialize_with_domain_tuple_float32);
rt::forward!(Ptr<IRObject> as SerializeWithDomainTuple<TupleInRangeImpl<InRangeImpl<i8>>, TupleI8>: serialize_with_domain_tuple(ret: Self, domains: Ptr<TupleInRangeImpl<InRangeImpl<i8>>>, corpus: Ptr<TupleI8>) = serialize_with_domain_tuple_i8_tuple);
rt::forward!(Ptr<IRObject> as SerializeWithDomainTuple<TupleInRangeImpl<InRangeImpl<i32>>, tuple_1_2>: serialize_with_domain_tuple(ret: Self, domains: Ptr<TupleInRangeImpl<InRangeImpl<i32>>>, corpus: Ptr<tuple_1_2>) = serialize_with_domain_tuple_i32_in_range_impl);
rt::forward!(Ptr<IRObject> as SerializeWithDomainTupleModuleGraphSpec<TupleFnMapImpl, TupleTuple<TupleCopyableAny>>: serialize_with_domain_tuple(ret: Self, domains: Ptr<TupleFnMapImpl>, corpus: Ptr<TupleTuple<TupleCopyableAny>>) = serialize_with_domain_tuple_fn);
rt::forward!(Ptr<IRObject> as SerializeWithDomainTuple<TupleOneOfImpl<OneOfImplFlag>, TupleFlagVariant>: serialize_with_domain_tuple(ret: Self, domains: Ptr<TupleOneOfImpl<OneOfImplFlag>>, corpus: Ptr<TupleFlagVariant>) = serialize_with_domain_tuple_flag);
rt::forward!(Ptr<IRObject> as SerializeWithDomainTuple<TupleOneOfImpl<OneOfImplI8>, TupleI8Variant>: serialize_with_domain_tuple(ret: Self, domains: Ptr<TupleOneOfImpl<OneOfImplI8>>, corpus: Ptr<TupleI8Variant>) = serialize_with_domain_tuple_i8_one_of_impl);
rt::forward!(Ptr<IRObject> as aggregate_of_impl::SerializeWithDomainTuple<TupleConstructorOfClosureOneOfImpl, TupleElementOfImplCorpusTypeVariantVariant>: serialize_with_domain_tuple(ret: Self, domains: Ptr<TupleConstructorOfClosureOneOfImpl>, corpus: Ptr<TupleElementOfImplCorpusTypeVariantVariant>) = serialize_with_domain_tuple_bool_arbitrary_impl);
rt::forward!(Ptr<IRObject> as SerializeWithDomainTuple<TupleVector<SequenceContainerOfImplValue>, TupleList<list<CopyableAny, allocator<CopyableAny>>>>: serialize_with_domain_tuple(ret: Self, domains: Ptr<TupleVector<SequenceContainerOfImplValue>>, corpus: Ptr<TupleList<list<CopyableAny, allocator<CopyableAny>>>>) = serialize_with_domain_tuple_value_sequence_container_of_impl);
rt::forward!(Ptr<IRObject> as SerializeWithDomainTupleModuleGraphSpec<TupleVector<SequenceContainerOfImplFieldType>, TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>>: serialize_with_domain_tuple(ret: Self, domains: Ptr<TupleVector<SequenceContainerOfImplFieldType>>, corpus: Ptr<TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>>) = serialize_with_domain_tuple_field_type_vector);
rt::forward!(Ptr<IRObject> as SerializeWithDomainTupleModuleGraphSpec<TupleVector<SequenceContainerOfImplModule>, TupleList<list<CopyableAny, allocator<CopyableAny>>>>: serialize_with_domain_tuple(ret: Self, domains: Ptr<TupleVector<SequenceContainerOfImplModule>>, corpus: Ptr<TupleList<list<CopyableAny, allocator<CopyableAny>>>>) = serialize_with_domain_tuple_module);
rt::forward!(Ptr<IRObject> as SerializeWithDomainTupleModuleGraphSpec<TupleVector<SequenceContainerOfImplRecursionGroup>, TupleList<list<VariantVariant, allocator<VariantVariant>>>>: serialize_with_domain_tuple(ret: Self, domains: Ptr<TupleVector<SequenceContainerOfImplRecursionGroup>>, corpus: Ptr<TupleList<list<VariantVariant, allocator<VariantVariant>>>>) = serialize_with_domain_tuple_recursion_group);
rt::forward!(Ptr<IRObject> as aggregate_of_impl::SerializeWithDomainTuple<TupleSubTypeSequenceContainerOfImpl, TupleVariant>: serialize_with_domain_tuple(ret: Self, domains: Ptr<TupleSubTypeSequenceContainerOfImpl>, corpus: Ptr<TupleVariant>) = serialize_with_domain_tuple_bool_element_of_impl);
rt::forward!(Ptr<IRObject> as aggregate_of_impl::SerializeWithDomainTuple<TupleSequenceContainerOfImpl<SequenceContainerOfImplConstructorOfClosureValType>, TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>>: serialize_with_domain_tuple(ret: Self, domains: Ptr<TupleSequenceContainerOfImpl<SequenceContainerOfImplConstructorOfClosureValType>>, corpus: Ptr<TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>>) = serialize_with_domain_tuple_val_type);
rt::forward!(Ptr<IRObject> as SerializeWithDomainTuple<TupleNumTypeVariant, TupleElementOfImplCorpusTypeVariant>: serialize_with_domain_tuple(ret: Self, domains: Ptr<TupleNumTypeVariant>, corpus: Ptr<TupleElementOfImplCorpusTypeVariant>) = serialize_with_domain_tuple_num_type_variant);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTupleClosure<T, U> {
    pub subs: Ptr<vector<IRObject, allocator<IRObject>>>,
    pub domains: Ptr<T>,
    pub corpus: Ptr<U>,
}

impl SerializeWithDomainTupleClosure<TupleValueDomain, TupleCopyableAny> {
    #[inline]
    pub unsafe fn call_with_arg_value(&self, i: integral_constant<usize>) {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            get_copy_value_tuple(self.domains).serialize_corpus_2(t.p(), get_copy_copyable_any_tuple(self.corpus));
            t.live()
        });
    }
}

impl SerializeWithDomainTupleClosureSimd128Domain {
    #[inline]
    pub unsafe fn call_with_4_args(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            get_copy_0_2(self.domains)
                .serialize_corpus::<ReversibleMapImplArbitrarySimdClosure>(t.p(), get_copy_0_2(self.corpus));
            t.live()
        });
        rt::temp!(t_2, IRObject);
        self.subs.push_back_move_2({
            get_copy_1_2(self.domains)
                .serialize_corpus::<ReversibleMapImplArbitrarySimdClosure>(t_2.p(), get_copy_1_2(self.corpus));
            t_2.live()
        });
        rt::temp!(t_3, IRObject);
        self.subs.push_back_move_2({
            get_copy_2_tuple(self.domains)
                .serialize_corpus::<ReversibleMapImplArbitrarySimdClosure>(t_3.p(), get_copy_2_tuple(self.corpus));
            t_3.live()
        });
        rt::temp!(t_4, IRObject);
        self.subs.push_back_move_2({
            get_copy_3_2(self.domains)
                .serialize_corpus::<ReversibleMapImplArbitrarySimdClosure>(t_4.p(), get_copy_3_2(self.corpus));
            t_4.live()
        });
    }
}

impl SerializeWithDomainTupleClosureSimd128 {
    #[inline]
    pub unsafe fn call_with_3_args(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            get_copy_0_tuple(self.domains)
                .serialize_corpus::<ReversibleMapImplArbitrarySimdClosure>(t.p(), get_copy_0_tuple(self.corpus));
            t.live()
        });
        rt::temp!(t_2, IRObject);
        self.subs.push_back_move_2({
            get_copy_1_tuple(self.domains)
                .serialize_corpus::<ReversibleMapImplArbitrarySimdClosure>(t_2.p(), get_copy_1_tuple(self.corpus));
            t_2.live()
        });
        rt::temp!(t_3, IRObject);
        self.subs.push_back_move_2({
            get_copy_2_2(self.domains)
                .serialize_corpus::<ReversibleMapImplArbitrarySimdClosure>(t_3.p(), get_copy_2_2(self.corpus));
            t_3.live()
        });
    }
}

impl SerializeWithDomainTupleClosure<TupleSimd128Domain, TupleCopyableAnyCopyableAny> {
    #[inline]
    pub unsafe fn call_with_2_args(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            get_copy_simd128_0(self.domains).serialize_corpus::<ReversibleMapImplArbitrarySimdClosure>(
                t.p(),
                get_copy_copyable_any_copyable_any_0(self.corpus),
            );
            t.live()
        });
        rt::temp!(t_2, IRObject);
        self.subs.push_back_move_2({
            get_copy_simd128_1(self.domains).serialize_corpus::<ReversibleMapImplArbitrarySimdClosure>(
                t_2.p(),
                get_copy_copyable_any_copyable_any_1(self.corpus),
            );
            t_2.live()
        });
    }
}

impl SerializeWithDomainTupleClosureI32ArbitraryImpl {
    #[inline]
    pub unsafe fn call_with_arg_i32(&self, i: integral_constant<usize>) {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            get_copy_aggregate_of_impl(self.domains).serialize_corpus_2(t.p(), get_copy_array(self.corpus));
            t.live()
        });
    }
}

impl SerializeWithDomainTupleClosure<TupleSimd128AggregateOfImpl, TupleCopyableAnyTupleCopyableAny> {
    #[inline]
    pub unsafe fn call_with_4_args(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            get_copy_0_3(self.domains).serialize_corpus(t.p(), get_copy_0_3(self.corpus));
            t.live()
        });
        rt::temp!(t_2, IRObject);
        self.subs.push_back_move_2({
            get_copy_1_3(self.domains).serialize_corpus_2(t_2.p(), get_copy_1_3(self.corpus));
            t_2.live()
        });
        rt::temp!(t_3, IRObject);
        self.subs.push_back_move_2({
            get_copy_2::<2, _, _, _, _, InRangeImpl<i32>, 96>(self.domains)
                .serialize_corpus(t_3.p(), *get_copy_2::<2, _, _, _, _, i32, 80>(self.corpus));
            t_3.live()
        });
        rt::temp!(t_4, IRObject);
        self.subs.push_back_move_2({
            get_copy_2::<3, _, _, _, _, ArbitraryImplBool, 232>(self.domains)
                .serialize_corpus(t_4.p(), *get_copy_2::<3, _, _, _, _, bool, 84>(self.corpus));
            t_4.live()
        });
    }
}

impl SerializeWithDomainTupleClosure<TupleAggregateOfImpl<AggregateOfImplDriverActionSpec>, TupleU8Tuple> {
    #[inline]
    pub unsafe fn call_with_arg_module_graph_spec(&self, i: integral_constant<usize>) {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            get_copy_aggregate_of_impl(self.domains).serialize_corpus(t.p(), get_copy_tuple_list(self.corpus));
            t.live()
        });
    }
}

impl
    SerializeWithDomainTupleClosure<
        TupleAggregateOfImpl<AggregateOfImplConstructorOfClosure>,
        TupleElementOfImplCorpusTypeTuple,
    >
{
    #[inline]
    pub unsafe fn call_with_arg_field_type(&self, i: integral_constant<usize>) {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            get_copy_aggregate_of_impl(self.domains).serialize_corpus(t.p(), get_copy_tuple_variant(self.corpus));
            t.live()
        });
    }
}

impl SerializeWithDomainTupleClosure<TupleAggregateOfImpl<AggregateOfImpl_2>, TupleTuple<tuple_1_3>> {
    #[inline]
    pub unsafe fn call_with_arg_num_type_aggregate_of_impl(&self, i: integral_constant<usize>) {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            get_copy_aggregate_of_impl(self.domains).serialize_corpus(t.p(), get_copy_tuple_tuple(self.corpus));
            t.live()
        });
    }
}

impl<T: Copy, U: Copy> SerializeWithDomainTupleClosure<T, U> {
    #[inline]
    pub unsafe fn call_with_arg_usize<Domain0: Copy, V: Copy, W: Copy>(&self, i: integral_constant<usize>)
    where
        Ptr<T>: Get<Domain0>,
        IRObject: serialization::New<V>,
        Ptr<U>: fast_hash::Get<V, V>,
    {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            <Ptr<T> as Get<Domain0>>::get(self.domains)
                .cast::<DomainBase<Domain0, V, V, W, W>>()
                .serialize_corpus(t.p(), *<Ptr<U> as fast_hash::Get<V, V>>::get(self.corpus));
            t.live()
        });
    }

    #[inline]
    pub unsafe fn call_with_arg<Domain0: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        &self,
        i: integral_constant<usize>,
    ) where
        Ptr<T>: GetI32<Domain0>,
        ContainerOfImplBase<V, W, X, Y, Z, T2>: SerializeCorpus<Y>,
        Ptr<U>: fast_hash::Get<Y, Y>,
    {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            <ContainerOfImplBase<V, W, X, Y, Z, T2> as SerializeCorpus<Y>>::serialize_corpus(
                &<Ptr<T> as GetI32<Domain0>>::get(self.domains).cast::<ContainerOfImplBase<V, W, X, Y, Z, T2>>(),
                t.p(),
                <Ptr<U> as fast_hash::Get<Y, Y>>::get(self.corpus),
            );
            t.live()
        });
    }
}

impl SerializeWithDomainTupleClosure<TupleF64ArbitraryImpl, TupleF64> {
    #[inline]
    pub unsafe fn call_with_arg_f64(&self, i: integral_constant<usize>) {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            get_copy_f64_arbitrary_impl(self.domains).serialize_corpus(t.p(), *get_copy_f64_tuple(self.corpus));
            t.live()
        });
    }
}

impl SerializeWithDomainTupleClosure<TupleStringArbitraryImplValue, TupleStringBasicStringCopyableAny> {
    #[inline]
    pub unsafe fn call_with_2_args(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            ContainerOfImplBaseI8CharTraits::serialize_corpus(
                &*get_copy_value_0(self.domains),
                t.p(),
                get_copy_copyable_any_string_0(self.corpus),
            );
            t.live()
        });
        rt::temp!(t_2, IRObject);
        self.subs.push_back_move_2({
            get_copy_value_1(self.domains).serialize_corpus_2(t_2.p(), get_copy_copyable_any_string_1(self.corpus));
            t_2.live()
        });
    }
}

impl SerializeWithDomainTupleClosure<TupleU8ArbitraryImpl, TupleU8ElementOfImplCorpusType> {
    #[inline]
    pub unsafe fn call_with_2_args(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            get_copy_edge_kind_0(self.domains)
                .serialize_corpus(t.p(), *get_copy_element_of_impl_corpus_type_0_u8(self.corpus));
            t.live()
        });
        rt::temp!(t_2, IRObject);
        self.subs.push_back_move_2({
            get_copy_edge_kind_1(self.domains)
                .serialize_corpus(t_2.p(), *get_copy_element_of_impl_corpus_type_1_u8(self.corpus));
            t_2.live()
        });
    }
}

impl<T: Copy, U: Copy> SerializeWithDomainTupleClosure<T, TupleListList<list<U, allocator<U>>>> {
    #[inline]
    pub unsafe fn call_with_2_args<Domain0: Copy, V: Copy, W: Copy>(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) where
        Ptr<T>: GetString<Domain0, 0, Domain0, Domain0> + GetString<Domain0, 1, Domain0, Domain0>,
        ContainerOfImplBase<Domain0, V, W, list<U, allocator<U>>>: SerializeCorpus<list<U, allocator<U>>>,
    {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            <ContainerOfImplBase<Domain0, V, W, list<U, allocator<U>>> as SerializeCorpus<list<U, allocator<U>>>>::serialize_corpus(&<Ptr<T> as GetString<Domain0, 0, Domain0, Domain0>>::get(self.domains).cast::<ContainerOfImplBase<Domain0, V, W, list<U, allocator<U>>>>(), t.p(), get_copy_list_0(self.corpus));
            t.live()
        });
        rt::temp!(t_2, IRObject);
        self.subs.push_back_move_2({
            <ContainerOfImplBase<Domain0, V, W, list<U, allocator<U>>> as SerializeCorpus<list<U, allocator<U>>>>::serialize_corpus(&<Ptr<T> as GetString<Domain0, 1, Domain0, Domain0>>::get(self.domains).cast::<ContainerOfImplBase<Domain0, V, W, list<U, allocator<U>>>>(), t_2.p(), get_copy_list_1(self.corpus));
            t_2.live()
        });
    }
}

impl SerializeWithDomainTupleClosureU8 {
    #[inline]
    pub unsafe fn call_with_2_args(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            get_copy_arbitrary_impl_0(self.domains).serialize_corpus(t.p(), *get_copy_u8_0(self.corpus));
            t.live()
        });
        rt::temp!(t_2, IRObject);
        self.subs.push_back_move_2({
            get_copy_arbitrary_impl_1(self.domains).serialize_corpus(t_2.p(), *get_copy_u8_1(self.corpus));
            t_2.live()
        });
    }
}

impl SerializeWithDomainTupleClosureThenSettleKind {
    #[inline]
    pub unsafe fn call_with_3_args(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            get_copy_0_tuple_2(self.domains).serialize_corpus(t.p(), *get_copy_0_tuple(self.corpus));
            t.live()
        });
        rt::temp!(t_2, IRObject);
        self.subs.push_back_move_2({
            get_copy_1_tuple_2(self.domains).serialize_corpus(t_2.p(), *get_copy_1_tuple(self.corpus));
            t_2.live()
        });
        rt::temp!(t_3, IRObject);
        self.subs.push_back_move_2({
            get_copy_2_3::<_, _, _, 160>(self.domains).serialize_corpus(t_3.p(), *get_copy_2_2(self.corpus));
            t_3.live()
        });
    }
}

impl SerializeWithDomainTupleClosureU8ArbitraryImpl {
    #[inline]
    pub unsafe fn call_with_4_args(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            get_copy_0_3(self.domains).serialize_corpus(t.p(), *get_copy_0_2(self.corpus));
            t.live()
        });
        rt::temp!(t_2, IRObject);
        self.subs.push_back_move_2({
            get_copy_1_3(self.domains).serialize_corpus(t_2.p(), *get_copy_1_2(self.corpus));
            t_2.live()
        });
        rt::temp!(t_3, IRObject);
        self.subs.push_back_move_2({
            get_copy_2::<2, _, _, _, _, ElementOfImpl<OpKind>, 160>(self.domains)
                .serialize_corpus(t_3.p(), *get_copy_2_tuple(self.corpus));
            t_3.live()
        });
        rt::temp!(t_4, IRObject);
        self.subs.push_back_move_2({
            get_copy_2::<3, _, _, _, _, ArbitraryImpl<u8>, 240>(self.domains)
                .serialize_corpus(t_4.p(), *get_copy_3_2(self.corpus));
            t_4.live()
        });
    }
}

impl SerializeWithDomainTupleClosure<TupleValueTypeElementOfImpl, tuple_1_3> {
    #[inline]
    pub unsafe fn call_with_arg_value_type(&self, i: integral_constant<usize>) {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            get_copy_value_type(self.domains).serialize_corpus(t.p(), *get_copy_tuple_5(self.corpus));
            t.live()
        });
    }
}

impl SerializeWithDomainTupleClosureWasmOpcode {
    #[inline]
    pub unsafe fn call_with_3_args(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            get_copy_0_tuple_2(self.domains).serialize_corpus(t.p(), *get_copy_0_tuple(self.corpus));
            t.live()
        });
        rt::temp!(t_2, IRObject);
        self.subs.push_back_move_2({
            get_copy_1_tuple_2(self.domains)
                .serialize_corpus::<ReversibleMapImplArbitraryFloat32Closure>(t_2.p(), get_copy_1_tuple(self.corpus));
            t_2.live()
        });
        rt::temp!(t_3, IRObject);
        self.subs.push_back_move_2({
            get_copy_2_3::<_, _, _, 88>(self.domains)
                .serialize_corpus::<ReversibleMapImplArbitraryFloat32Closure>(t_3.p(), get_copy_2_2(self.corpus));
            t_3.live()
        });
    }
}

impl SerializeWithDomainTupleClosure<TupleWasmOpcodeElementOfImplFloat32, TupleElementOfImplCorpusTypeCopyableAny> {
    #[inline]
    pub unsafe fn call_with_2_args(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            get_copy_float32_domain_0(self.domains)
                .serialize_corpus(t.p(), *get_copy_copyable_any_element_of_impl_corpus_type_0(self.corpus));
            t.live()
        });
        rt::temp!(t_2, IRObject);
        self.subs.push_back_move_2({
            get_copy_float32_domain_1(self.domains).serialize_corpus::<ReversibleMapImplArbitraryFloat32Closure>(
                t_2.p(),
                get_copy_copyable_any_element_of_impl_corpus_type_1(self.corpus),
            );
            t_2.live()
        });
    }
}

impl
    SerializeWithDomainTupleClosure<
        TupleWasmOpcodeElementOfImplBool,
        TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    >
{
    #[inline]
    pub unsafe fn call_with_4_args(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            get_copy_0_3(self.domains).serialize_corpus(t.p(), *get_copy_0_2(self.corpus));
            t.live()
        });
        rt::temp!(t_2, IRObject);
        self.subs.push_back_move_2({
            get_copy_1_3(self.domains).serialize_corpus(t_2.p(), get_copy_1_2(self.corpus));
            t_2.live()
        });
        rt::temp!(t_3, IRObject);
        self.subs.push_back_move_2({
            get_copy_2::<2, _, _, _, _, InRangeImpl<i32>, 160>(self.domains)
                .serialize_corpus(t_3.p(), *get_copy_2_tuple(self.corpus));
            t_3.live()
        });
        rt::temp!(t_4, IRObject);
        self.subs.push_back_move_2({
            get_copy_2::<3, _, _, _, _, ArbitraryImplBool, 296>(self.domains)
                .serialize_corpus(t_4.p(), *get_copy_3_2(self.corpus));
            t_4.live()
        });
    }
}

impl SerializeWithDomainTupleClosureFuzzBinopOp {
    #[inline]
    pub unsafe fn call_with_4_args(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            get_copy_0_3(self.domains).serialize_corpus(t.p(), *get_copy_0_2(self.corpus));
            t.live()
        });
        rt::temp!(t_2, IRObject);
        self.subs.push_back_move_2({
            get_copy_1_3(self.domains).serialize_corpus(t_2.p(), *get_copy_1_2(self.corpus));
            t_2.live()
        });
        rt::temp!(t_3, IRObject);
        self.subs.push_back_move_2({
            get_copy_2::<2, _, _, _, _, Domain<Simd128>, 160>(self.domains)
                .serialize_corpus::<ReversibleMapImplArbitrarySimdClosure>(t_3.p(), get_copy_2_tuple(self.corpus));
            t_3.live()
        });
        rt::temp!(t_4, IRObject);
        self.subs.push_back_move_2({
            get_copy_2::<3, _, _, _, _, FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>, 168>(self.domains)
                .serialize_corpus(t_4.p(), get_copy_3_2(self.corpus));
            t_4.live()
        });
    }
}

impl
    SerializeWithDomainTupleClosure<
        TupleWasmOpcodeElementOfImplSimd128,
        TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
    >
{
    #[inline]
    pub unsafe fn call_with_12_args(
        &self,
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
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            get_copy_0_8(self.domains).serialize_corpus(t.p(), *get_copy_0_8(self.corpus));
            t.live()
        });
        rt::temp!(t_2, IRObject);
        self.subs.push_back_move_2({
            get_copy_1_8(self.domains).serialize_corpus(t_2.p(), *get_copy_1_8(self.corpus));
            t_2.live()
        });
        rt::temp!(t_3, IRObject);
        self.subs.push_back_move_2({
            get_copy_3::<2, _, _, _, _, _, ElementOfImplWasmOpcode, 160>(self.domains)
                .serialize_corpus(t_3.p(), *get_copy_3::<2, _, _, _, _, _, ElementOfImplCorpusType, 16>(self.corpus));
            t_3.live()
        });
        rt::temp!(t_4, IRObject);
        self.subs.push_back_move_2({
            get_copy_3::<3, _, _, _, _, _, AggregateOfImplSimd128DomainSimd128Domain, 240>(self.domains)
                .serialize_corpus(
                    t_4.p(),
                    get_copy_3::<3, _, _, _, _, _, tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>, 24>(
                        self.corpus,
                    ),
                );
            t_4.live()
        });
        rt::temp!(t_5, IRObject);
        self.subs.push_back_move_2({
            get_copy_3::<4, _, _, _, _, _, AggregateOfImplU8InRangeImplU8, 328>(self.domains)
                .serialize_corpus(t_5.p(), get_copy_3::<4, _, _, _, _, _, array<u8, 16>, 88>(self.corpus));
            t_5.live()
        });
        rt::temp!(t_6, IRObject);
        self.subs.push_back_move_2({
            get_copy_3::<5, _, _, _, _, _, AggregateOfImplU8InRangeImplU8, 2560>(self.domains)
                .serialize_corpus(t_6.p(), get_copy_3::<5, _, _, _, _, _, array<u8, 16>, 104>(self.corpus));
            t_6.live()
        });
        rt::temp!(t_7, IRObject);
        self.subs.push_back_move_2({
            get_copy_3::<6, _, _, _, _, _, AggregateOfImplU8InRangeImplU8, 4792>(self.domains)
                .serialize_corpus(t_7.p(), get_copy_3::<6, _, _, _, _, _, array<u8, 16>, 120>(self.corpus));
            t_7.live()
        });
        rt::temp!(t_8, IRObject);
        self.subs.push_back_move_2({
            get_copy_3::<7, _, _, _, _, _, AggregateOfImplU8InRangeImplU8, 7024>(self.domains)
                .serialize_corpus(t_8.p(), get_copy_3::<7, _, _, _, _, _, array<u8, 16>, 136>(self.corpus));
            t_8.live()
        });
        rt::temp!(t_9, IRObject);
        self.subs.push_back_move_2({
            get_copy_3::<8, _, _, _, _, _, AggregateOfImplU8InRangeImplU8, 9256>(self.domains)
                .serialize_corpus(t_9.p(), get_copy_3::<8, _, _, _, _, _, array<u8, 16>, 152>(self.corpus));
            t_9.live()
        });
        rt::temp!(t_10, IRObject);
        self.subs.push_back_move_2({
            get_copy_3::<9, _, _, _, _, _, AggregateOfImplU8InRangeImplU8, 11488>(self.domains)
                .serialize_corpus(t_10.p(), get_copy_3::<9, _, _, _, _, _, array<u8, 16>, 168>(self.corpus));
            t_10.live()
        });
        rt::temp!(t_11, IRObject);
        self.subs.push_back_move_2({
            get_copy_3::<10, _, _, _, _, _, InRangeImpl<i32>, 13720>(self.domains)
                .serialize_corpus(t_11.p(), *get_copy_3::<10, _, _, _, _, _, i32, 184>(self.corpus));
            t_11.live()
        });
        rt::temp!(t_12, IRObject);
        self.subs.push_back_move_2({
            get_copy_3::<11, _, _, _, _, _, ArbitraryImplBool, 13856>(self.domains)
                .serialize_corpus(t_12.p(), *get_copy_3::<11, _, _, _, _, _, bool, 188>(self.corpus));
            t_12.live()
        });
    }
}

impl
    SerializeWithDomainTupleClosure<
        TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl,
        TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    >
{
    #[inline]
    pub unsafe fn call_with_9_args(
        &self,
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
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            get_copy_0_9(self.domains).serialize_corpus(t.p(), *get_copy_0_9(self.corpus));
            t.live()
        });
        rt::temp!(t_2, IRObject);
        self.subs.push_back_move_2({
            get_copy_1_9(self.domains).serialize_corpus(t_2.p(), *get_copy_1_9(self.corpus));
            t_2.live()
        });
        rt::temp!(t_3, IRObject);
        self.subs.push_back_move_2({
            get_copy_4::<2, _, _, _, _, _, _, ElementOfImplWasmOpcode, 160>(self.domains).serialize_corpus(
                t_3.p(),
                *get_copy_4::<2, _, _, _, _, _, _, ElementOfImplCorpusType, 16>(self.corpus),
            );
            t_3.live()
        });
        rt::temp!(t_4, IRObject);
        self.subs.push_back_move_2({
            get_copy_4::<3, _, _, _, _, _, _, ElementOfImplWasmOpcode, 240>(self.domains).serialize_corpus(
                t_4.p(),
                *get_copy_4::<3, _, _, _, _, _, _, ElementOfImplCorpusType, 24>(self.corpus),
            );
            t_4.live()
        });
        rt::temp!(t_5, IRObject);
        self.subs.push_back_move_2({
            get_copy_4::<4, _, _, _, _, _, _, AggregateOfImplSimd128, 320>(self.domains).serialize_corpus(
                t_5.p(),
                get_copy_4::<4, _, _, _, _, _, _, TupleCopyableAnyCopyableAny, 32>(self.corpus),
            );
            t_5.live()
        });
        rt::temp!(t_6, IRObject);
        self.subs.push_back_move_2({
            get_copy_4::<5, _, _, _, _, _, _, OneOfImplI32, 392>(self.domains).serialize_corpus(
                t_6.p(),
                get_copy_4::<
                    5,
                    _,
                    _,
                    _,
                    _,
                    _,
                    _,
                    variant_3<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
                    64,
                >(self.corpus),
            );
            t_6.live()
        });
        rt::temp!(t_7, IRObject);
        self.subs.push_back_move_2({
            get_copy_4::<6, _, _, _, _, _, _, InRangeImpl<u8>, 640>(self.domains)
                .serialize_corpus(t_7.p(), *get_copy_4::<6, _, _, _, _, _, _, u8, 80>(self.corpus));
            t_7.live()
        });
        rt::temp!(t_8, IRObject);
        self.subs.push_back_move_2({
            get_copy_4::<7, _, _, _, _, _, _, InRangeImpl<i32>, 776>(self.domains)
                .serialize_corpus(t_8.p(), *get_copy_4::<7, _, _, _, _, _, _, i32, 84>(self.corpus));
            t_8.live()
        });
        rt::temp!(t_9, IRObject);
        self.subs.push_back_move_2({
            get_copy_4::<8, _, _, _, _, _, _, ArbitraryImplBool, 912>(self.domains)
                .serialize_corpus(t_9.p(), *get_copy_4::<8, _, _, _, _, _, _, bool, 88>(self.corpus));
            t_9.live()
        });
    }
}

impl SerializeWithDomainTupleClosureU8InRangeImpl {
    #[inline]
    pub unsafe fn call_with_13_args(
        &self,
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
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            get_copy_0_7(self.domains).serialize_corpus(t.p(), *get_copy_0_7(self.corpus));
            t.live()
        });
        rt::temp!(t_2, IRObject);
        self.subs.push_back_move_2({
            get_copy_1_6(self.domains).serialize_corpus(t_2.p(), *get_copy_1_6(self.corpus));
            t_2.live()
        });
        rt::temp!(t_3, IRObject);
        self.subs.push_back_move_2({
            get_copy::<2, _, _, _, InRangeImpl<u8>, 160>(self.domains)
                .serialize_corpus(t_3.p(), *get_copy::<2, _, _, _, u8, 16>(self.corpus));
            t_3.live()
        });
        rt::temp!(t_4, IRObject);
        self.subs.push_back_move_2({
            get_copy::<3, _, _, _, InRangeImpl<u8>, 296>(self.domains)
                .serialize_corpus(t_4.p(), *get_copy::<3, _, _, _, u8, 17>(self.corpus));
            t_4.live()
        });
        rt::temp!(t_5, IRObject);
        self.subs.push_back_move_2({
            get_copy::<4, _, _, _, ElementOfImplWasmOpcode, 432>(self.domains)
                .serialize_corpus(t_5.p(), *get_copy::<4, _, _, _, ElementOfImplCorpusType, 24>(self.corpus));
            t_5.live()
        });
        rt::temp!(t_6, IRObject);
        self.subs.push_back_move_2({
            get_copy::<5, _, _, _, ElementOfImplWasmOpcode, 512>(self.domains)
                .serialize_corpus(t_6.p(), *get_copy::<5, _, _, _, ElementOfImplCorpusType, 32>(self.corpus));
            t_6.live()
        });
        rt::temp!(t_7, IRObject);
        self.subs.push_back_move_2({
            get_copy::<6, _, _, _, InRangeImpl<u8>, 592>(self.domains)
                .serialize_corpus(t_7.p(), *get_copy::<6, _, _, _, u8, 40>(self.corpus));
            t_7.live()
        });
        rt::temp!(t_8, IRObject);
        self.subs.push_back_move_2({
            get_copy::<7, _, _, _, InRangeImpl<u8>, 728>(self.domains)
                .serialize_corpus(t_8.p(), *get_copy::<7, _, _, _, u8, 41>(self.corpus));
            t_8.live()
        });
        rt::temp!(t_9, IRObject);
        self.subs.push_back_move_2({
            get_copy::<8, _, _, _, ElementOfImplWasmOpcode, 864>(self.domains)
                .serialize_corpus(t_9.p(), *get_copy::<8, _, _, _, ElementOfImplCorpusType, 48>(self.corpus));
            t_9.live()
        });
        rt::temp!(t_10, IRObject);
        self.subs.push_back_move_2({
            get_copy::<9, _, _, _, InRangeImpl<u8>, 944>(self.domains)
                .serialize_corpus(t_10.p(), *get_copy::<9, _, _, _, u8, 56>(self.corpus));
            t_10.live()
        });
        rt::temp!(t_11, IRObject);
        self.subs.push_back_move_2({
            get_copy::<10, _, _, _, ArbitraryImplBool, 1080>(self.domains)
                .serialize_corpus(t_11.p(), *get_copy::<10, _, _, _, bool, 57>(self.corpus));
            t_11.live()
        });
        rt::temp!(t_12, IRObject);
        self.subs.push_back_move_2({
            get_copy::<11, _, _, _, ElementOfImplWasmOpcode, 1136>(self.domains)
                .serialize_corpus(t_12.p(), *get_copy::<11, _, _, _, ElementOfImplCorpusType, 64>(self.corpus));
            t_12.live()
        });
        rt::temp!(t_13, IRObject);
        self.subs.push_back_move_2({
            get_copy::<12, _, _, _, ArbitraryImplBool, 1216>(self.domains)
                .serialize_corpus(t_13.p(), *get_copy::<12, _, _, _, bool, 72>(self.corpus));
            t_13.live()
        });
    }
}

impl SerializeWithDomainTupleClosureI32 {
    #[inline]
    pub unsafe fn call_with_3_args(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            get_copy_0_tuple_2(self.domains).serialize_corpus(t.p(), *get_copy_0_tuple(self.corpus));
            t.live()
        });
        rt::temp!(t_2, IRObject);
        self.subs.push_back_move_2({
            get_copy_1_tuple_2(self.domains).serialize_corpus(t_2.p(), *get_copy_1_tuple(self.corpus));
            t_2.live()
        });
        rt::temp!(t_3, IRObject);
        self.subs.push_back_move_2({
            get_copy_2_3::<_, _, _, 272>(self.domains).serialize_corpus(t_3.p(), get_copy_2_2(self.corpus));
            t_3.live()
        });
    }
}

impl SerializeWithDomainTupleClosure<TupleFnMapImpl, TupleTuple<TupleCopyableAny>> {
    #[inline]
    pub unsafe fn call_with_arg_fn(&self, i: integral_constant<usize>) {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            get_copy_fn_map_impl(self.domains).serialize_corpus(t.p(), get_copy_tuple_tuple(self.corpus));
            t.live()
        });
    }
}

impl SerializeWithDomainTupleClosure<TupleOneOfImpl<OneOfImplFlag>, TupleFlagVariant> {
    #[inline]
    pub unsafe fn call_with_arg_flag(&self, i: integral_constant<usize>) {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            get_copy_one_of_impl(self.domains).serialize_corpus(t.p(), get_copy_variant(self.corpus));
            t.live()
        });
    }
}

impl SerializeWithDomainTupleClosure<TupleOneOfImpl<OneOfImplI8>, TupleI8Variant> {
    #[inline]
    pub unsafe fn call_with_arg_i8(&self, i: integral_constant<usize>) {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            get_copy_one_of_impl(self.domains).serialize_corpus(t.p(), get_copy_variant(self.corpus));
            t.live()
        });
    }
}

impl SerializeWithDomainTupleClosure<TupleConstructorOfClosureOneOfImpl, TupleElementOfImplCorpusTypeVariantVariant> {
    #[inline]
    pub unsafe fn call_with_2_args(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            get_copy_bool_arbitrary_impl_0(self.domains)
                .serialize_corpus(t.p(), get_copy_bool_0_element_of_impl_corpus_type(self.corpus));
            t.live()
        });
        rt::temp!(t_2, IRObject);
        self.subs.push_back_move_2({
            get_copy_bool_arbitrary_impl_1(self.domains)
                .serialize_corpus(t_2.p(), *get_copy_bool_1_element_of_impl_corpus_type(self.corpus));
            t_2.live()
        });
    }
}

impl SerializeWithDomainTupleClosure<TupleEdgeSpecSequenceContainerOfImpl, TupleU8ListU8> {
    #[inline]
    pub unsafe fn call_with_5_args(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
        i_5: integral_constant<usize>,
    ) {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            ContainerOfImplBaseEdgeSpec::serialize_corpus(
                &*get_copy_0_6(self.domains),
                t.p(),
                get_copy_0_6(self.corpus),
            );
            t.live()
        });
        rt::temp!(t_2, IRObject);
        self.subs.push_back_move_2({
            get_copy_1_7(self.domains).serialize_corpus(t_2.p(), *get_copy_1_7(self.corpus));
            t_2.live()
        });
        rt::temp!(t_3, IRObject);
        self.subs.push_back_move_2({
            get_copy_tuple::<2, _, _, _, _, _, InRangeImpl<u8>, 464>(self.domains)
                .serialize_corpus(t_3.p(), *get_copy_tuple::<2, _, _, _, _, _, u8, 32>(self.corpus));
            t_3.live()
        });
        rt::temp!(t_4, IRObject);
        self.subs.push_back_move_2({
            get_copy_tuple::<3, _, _, _, _, _, AggregateOfImplU8ArbitraryImpl, 600>(self.domains).serialize_corpus(
                t_4.p(),
                get_copy_tuple::<
                    3,
                    _,
                    _,
                    _,
                    _,
                    _,
                    tuple::tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
                    40,
                >(self.corpus),
            );
            t_4.live()
        });
        rt::temp!(t_5, IRObject);
        self.subs.push_back_move_2({
            ContainerOfImplBaseOpKind::serialize_corpus_stmt_spec(
                &*get_copy_tuple::<4, _, _, _, _, _, SequenceContainerOfImplStmtSpec, 928>(self.domains),
                t_5.p(),
                get_copy_tuple::<4, _, _, _, _, _, ListElementOfImplCorpusType, 64>(self.corpus),
            );
            t_5.live()
        });
    }
}

impl SerializeWithDomainTupleClosureSourceModuleSpec {
    #[inline]
    pub unsafe fn call_with_3_args(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            ContainerOfImplBaseU8InRangeImpl::serialize_corpus_source_module_spec(
                &*get_copy_0_tuple_2(self.domains),
                t.p(),
                get_copy_0_tuple_2(self.corpus),
            );
            t.live()
        });
        rt::temp!(t_2, IRObject);
        self.subs.push_back_move_2({
            ContainerOfImplBaseSyntheticModuleKind::serialize_corpus_synthetic_module_kind(
                &*get_copy_1_tuple_2(self.domains),
                t_2.p(),
                get_copy_1_tuple_2(self.corpus),
            );
            t_2.live()
        });
        rt::temp!(t_3, IRObject);
        self.subs.push_back_move_2({
            ContainerOfImplBaseDriverActionSpec::serialize_corpus(
                &*get_copy_2_3::<_, _, _, 1880>(self.domains),
                t_3.p(),
                get_copy_2_3::<_, _, _, 48>(self.corpus),
            );
            t_3.live()
        });
    }
}

impl SerializeWithDomainTupleClosure<TupleSubTypeSequenceContainerOfImpl, TupleVariant> {
    #[inline]
    pub unsafe fn call_with_2_args(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            ContainerOfImplBaseSubType::serialize_corpus_sub_type(
                &*get_copy_bool_element_of_impl_0(self.domains),
                t.p(),
                get_copy_element_of_impl_corpus_type_0_variant(self.corpus),
            );
            t.live()
        });
        rt::temp!(t_2, IRObject);
        self.subs.push_back_move_2({
            get_copy_bool_element_of_impl_1(self.domains)
                .serialize_corpus(t_2.p(), *get_copy_element_of_impl_corpus_type_1_variant(self.corpus));
            t_2.live()
        });
    }
}

impl SerializeWithDomainTupleClosure<TupleGenericKind, tuple::TupleElementOfImplCorpusTypeVariant> {
    #[inline]
    pub unsafe fn call_with_3_args(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            get_copy_0_tuple_2(self.domains).serialize_corpus(t.p(), get_copy_0_tuple(self.corpus));
            t.live()
        });
        rt::temp!(t_2, IRObject);
        self.subs.push_back_move_2({
            get_copy_1_tuple_2(self.domains).serialize_corpus(t_2.p(), *get_copy_1_tuple(self.corpus));
            t_2.live()
        });
        rt::temp!(t_3, IRObject);
        self.subs.push_back_move_2({
            get_copy_2_3::<_, _, _, 352>(self.domains).serialize_corpus(t_3.p(), *get_copy_2_2(self.corpus));
            t_3.live()
        });
    }
}

impl SerializeWithDomainTupleClosureFunctionType {
    #[inline]
    pub unsafe fn call_with_3_args(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            get_copy_0_tuple_2(self.domains).serialize_corpus(t.p(), get_copy_0_tuple_2(self.corpus));
            t.live()
        });
        rt::temp!(t_2, IRObject);
        self.subs.push_back_move_2({
            get_copy_1_tuple_2(self.domains).serialize_corpus(t_2.p(), *get_copy_1_tuple_2(self.corpus));
            t_2.live()
        });
        rt::temp!(t_3, IRObject);
        self.subs.push_back_move_2({
            get_copy_2_3::<_, _, _, 4592>(self.domains)
                .serialize_corpus(t_3.p(), get_copy_2_3::<_, _, _, 96>(self.corpus));
            t_3.live()
        });
    }
}

impl SerializeWithDomainTupleClosure<TupleNumTypeVariant, TupleElementOfImplCorpusTypeVariant> {
    #[inline]
    pub unsafe fn call_with_arg_num_type_variant(&self, i: integral_constant<usize>) {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            get_copy_num_type(self.domains)
                .serialize_corpus(t.p(), get_copy_element_of_impl_corpus_type_tuple(self.corpus));
            t.live()
        });
    }
}

impl<T: Copy>
    SerializeWithDomainTupleClosure<
        tuple::tuple<InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<T, allocator<T>>>>,
        tuple::tuple<ASTNode, CopyableAny, CopyableAny>,
    >
{
    #[inline]
    pub unsafe fn call_with_3_args(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        rt::temp!(t, IRObject);
        self.subs.push_back_move_2({
            get_copy_0_tuple_2(self.domains).serialize_corpus(t.p(), get_copy_0_tuple_2(self.corpus));
            t.live()
        });
        rt::temp!(t_2, IRObject);
        self.subs.push_back_move_2({
            get_copy_1_tuple_2(self.domains).serialize_corpus_2(t_2.p(), get_copy_1_tuple_2(self.corpus));
            t_2.live()
        });
        rt::temp!(t_3, IRObject);
        self.subs.push_back_move_2({
            get_copy_2_3::<_, _, _, 64>(self.domains)
                .serialize_corpus_2(t_3.p(), get_copy_2_3::<_, _, _, 56>(self.corpus));
            t_3.live()
        });
    }
}

pub type SerializeWithDomainTupleClosureValue = SerializeWithDomainTupleClosure<
    TupleVector<SequenceContainerOfImplValue>,
    TupleList<list<CopyableAny, allocator<CopyableAny>>>,
>;

pub type SerializeWithDomainTupleClosureThenSettleKind = SerializeWithDomainTupleClosure<
    TupleThenSettleKind,
    tuple::tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
>;

pub type SerializeWithDomainTupleClosureFunctionType = SerializeWithDomainTupleClosure<
    tuple::tuple<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>,
    TupleElementOfImplCorpusTypeVariantList,
>;

pub type SerializeWithDomainTupleClosurePatternNodeU8 =
    SerializeWithDomainTupleClosure<TuplePatternNodeU8, tuple::tuple<ASTNode, CopyableAny, CopyableAny>>;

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
    SerializeWithDomainTupleClosure<TuplePatternNodeU16, tuple::tuple<ASTNode, CopyableAny, CopyableAny>>;

pub type SerializeWithDomainTupleClosureConstructorOfClosure = SerializeWithDomainTupleClosure<
    TupleSequenceContainerOfImpl<SequenceContainerOfImplConstructorOfClosureValType>,
    TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
>;

pub type SerializeWithDomainTupleClosureI32 =
    SerializeWithDomainTupleClosure<TupleI32InRangeImpl, tuple::tuple<i32, i32, tuple_1_2>>;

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
    SerializeWithDomainTupleClosure<TupleSimd128DomainDomain, tuple::tuple<CopyableAny, CopyableAny, CopyableAny>>;

pub type SerializeWithDomainTupleClosureWasmOpcode = SerializeWithDomainTupleClosure<
    TupleWasmOpcodeElementOfImplWasmOpcode,
    tuple::tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
>;

pub type SerializeWithDomainTupleClosureSourceModuleSpec = SerializeWithDomainTupleClosure<
    tuple::tuple<
        SequenceContainerOfImplSourceModuleSpec,
        SequenceContainerOfImplSyntheticModuleKind,
        SequenceContainerOfImplDriverActionSpec,
    >,
    TupleU8ListTupleU8,
>;

pub type SerializeWithDomainTupleClosureI32ArbitraryImpl =
    SerializeWithDomainTupleClosure<TupleAggregateOfImpl<AggregateOfImplI32ArbitraryImpl>, TupleArray<array<i32, 4>>>;

pub trait Get<_Tp0>: Sized {
    unsafe fn get(__t: Self) -> Ptr<_Tp0>;
}

rt::forward!(SerializeWithDomainTupleClosure<TupleValueDomain, TupleCopyableAny> as Call_3: call(&self, i: integral_constant<usize>) = Self::call_with_arg_value);
rt::forward!(SerializeWithDomainTupleClosureSimd128Domain as CallWith3Values_7: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = Self::call_with_4_args);
rt::forward!(SerializeWithDomainTupleClosureSimd128 as CallWith2Values_3: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) = Self::call_with_3_args);
rt::forward!(SerializeWithDomainTupleClosure<TupleSimd128Domain, TupleCopyableAnyCopyableAny> as CallWithUsize_6<(), (), ()>: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) = Self::call_with_2_args);
rt::forward!(SerializeWithDomainTupleClosureI32ArbitraryImpl as Call_3: call(&self, i: integral_constant<usize>) = Self::call_with_arg_i32);
rt::forward!(SerializeWithDomainTupleClosure<TupleSimd128AggregateOfImpl, TupleCopyableAnyTupleCopyableAny> as CallWith3Values_7: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = Self::call_with_4_args);
rt::forward!(SerializeWithDomainTupleClosure<TupleAggregateOfImpl<AggregateOfImplDriverActionSpec>, TupleU8Tuple> as Call_3: call(&self, i: integral_constant<usize>) = Self::call_with_arg_module_graph_spec);
rt::forward!(SerializeWithDomainTupleClosure<TupleAggregateOfImpl<AggregateOfImplConstructorOfClosure>, TupleElementOfImplCorpusTypeTuple> as Call_3: call(&self, i: integral_constant<usize>) = Self::call_with_arg_field_type);
rt::forward!(SerializeWithDomainTupleClosure<TupleAggregateOfImpl<AggregateOfImpl_2>, TupleTuple<tuple_1_3>> as Call_3: call(&self, i: integral_constant<usize>) = Self::call_with_arg_num_type_aggregate_of_impl);
rt::forward!(SerializeWithDomainTupleClosure<TupleBoolArbitraryImpl, TupleBool> as Call_3: call(&self, i: integral_constant<usize>) = Self::call_with_arg_usize::<ArbitraryImplBool, bool, VectorBool>);
rt::forward!(SerializeWithDomainTupleClosure<TupleU32ArbitraryImpl, tuple_1_4> as Call_3: call(&self, i: integral_constant<usize>) = Self::call_with_arg_usize::<ArbitraryImpl<u32>, u32, vector<u32, allocator<u32>>>);

impl<T: Copy, U: Copy> Call_3 for SerializeWithDomainTupleClosure<TupleInRangeImpl<InRangeImpl<T>>, U>
where
    IRObject: serialization::New<T>,
    Ptr<U>: fast_hash::Get<T, T>,
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) {
        SerializeWithDomainTupleClosure::<TupleInRangeImpl<InRangeImpl<T>>, U>::call_with_arg_usize::<
            InRangeImpl<T>,
            T,
            vector<T, allocator<T>>,
        >(self, i)
    }
}

rt::forward!(SerializeWithDomainTupleClosure<TupleF64ArbitraryImpl, TupleF64> as Call_3: call(&self, i: integral_constant<usize>) = Self::call_with_arg_f64);
rt::forward!(SerializeWithDomainTupleClosure<TupleStringArbitraryImplValue, TupleStringBasicStringCopyableAny> as CallWithUsize_6<(), (), ()>: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) = Self::call_with_2_args);
rt::forward!(SerializeWithDomainTupleClosure<TupleStringArbitraryImplString, TupleStringBasicStringI8> as Call_3: call(&self, i: integral_constant<usize>) = Self::call_with_arg::<ArbitraryImplString, SequenceContainerOfImplI8ArbitraryImpl, string, ArbitraryImpl<i8>, string, ContainerDictionary<string>, optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>>);
rt::forward!(SerializeWithDomainTupleClosureString as Call_3: call(&self, i: integral_constant<usize>) = Self::call_with_arg::<AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>, AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>, MapValueString, AggregateOfImplStringValue, list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>, bool, optional_2<bool>>);

impl<T: Copy, U: Copy, V: Copy> Call_3
    for SerializeWithDomainTupleClosure<
        TupleVector<SequenceContainerOfImpl<vector<T, allocator<T>>, U, list<V, allocator<V>>>>,
        TupleList<list<V, allocator<V>>>,
    >
where
    ContainerOfImplBase<
        SequenceContainerOfImpl<vector<T, allocator<T>>, U, list<V, allocator<V>>>,
        vector<T, allocator<T>>,
        U,
        list<V, allocator<V>>,
    >: SerializeCorpus<list<V, allocator<V>>>,
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) {
        SerializeWithDomainTupleClosure::<
            TupleVector<SequenceContainerOfImpl<vector<T, allocator<T>>, U, list<V, allocator<V>>>>,
            TupleList<list<V, allocator<V>>>,
        >::call_with_arg::<
            SequenceContainerOfImpl<vector<T, allocator<T>>, U, list<V, allocator<V>>>,
            SequenceContainerOfImpl<vector<T, allocator<T>>, U, list<V, allocator<V>>>,
            vector<T, allocator<T>>,
            U,
            list<V, allocator<V>>,
            bool,
            optional_2<bool>,
        >(self, i)
    }
}

rt::forward!(SerializeWithDomainTupleClosure<TupleU8ArbitraryImpl, TupleU8ElementOfImplCorpusType> as CallWithUsize_6<(), (), ()>: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) = Self::call_with_2_args);

impl<T: Copy, U: Copy, Domain0: Copy, V: Copy, W: Copy> CallWithUsize_6<Domain0, V, W>
    for SerializeWithDomainTupleClosure<T, TupleListList<list<U, allocator<U>>>>
where
    Ptr<T>: GetString<Domain0, 0, Domain0, Domain0> + GetString<Domain0, 1, Domain0, Domain0>,
    ContainerOfImplBase<Domain0, V, W, list<U, allocator<U>>>: SerializeCorpus<list<U, allocator<U>>>,
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        SerializeWithDomainTupleClosure::<T, TupleListList<list<U, allocator<U>>>>::call_with_2_args::<Domain0, V, W>(
            self, i, i_2,
        )
    }
}

rt::forward!(SerializeWithDomainTupleClosureU8 as CallWithUsize_6<(), (), ()>: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) = Self::call_with_2_args);
rt::forward!(SerializeWithDomainTupleClosureThenSettleKind as CallWith2Values_3: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) = Self::call_with_3_args);
rt::forward!(SerializeWithDomainTupleClosureU8ArbitraryImpl as CallWith3Values_7: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = Self::call_with_4_args);
rt::forward!(SerializeWithDomainTupleClosure<TupleValueTypeElementOfImpl, tuple_1_3> as Call_3: call(&self, i: integral_constant<usize>) = Self::call_with_arg_value_type);
rt::forward!(SerializeWithDomainTupleClosureWasmOpcode as CallWith2Values_3: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) = Self::call_with_3_args);
rt::forward!(SerializeWithDomainTupleClosure<TupleWasmOpcodeElementOfImplFloat32, TupleElementOfImplCorpusTypeCopyableAny> as CallWithUsize_6<(), (), ()>: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) = Self::call_with_2_args);
rt::forward!(SerializeWithDomainTupleClosure<TupleWasmOpcodeElementOfImplBool, TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny> as CallWith3Values_7: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = Self::call_with_4_args);
rt::forward!(SerializeWithDomainTupleClosureFuzzBinopOp as CallWith3Values_7: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = Self::call_with_4_args);
rt::forward!(SerializeWithDomainTupleClosureI32 as CallWith2Values_3: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) = Self::call_with_3_args);
rt::forward!(SerializeWithDomainTupleClosure<TupleFnMapImpl, TupleTuple<TupleCopyableAny>> as Call_3: call(&self, i: integral_constant<usize>) = Self::call_with_arg_fn);
rt::forward!(SerializeWithDomainTupleClosure<TupleOneOfImpl<OneOfImplFlag>, TupleFlagVariant> as Call_3: call(&self, i: integral_constant<usize>) = Self::call_with_arg_flag);
rt::forward!(SerializeWithDomainTupleClosure<TupleOneOfImpl<OneOfImplI8>, TupleI8Variant> as Call_3: call(&self, i: integral_constant<usize>) = Self::call_with_arg_i8);
rt::forward!(SerializeWithDomainTupleClosure<TupleConstructorOfClosureOneOfImpl, TupleElementOfImplCorpusTypeVariantVariant> as CallWithUsize_6<(), (), ()>: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) = Self::call_with_2_args);
rt::forward!(SerializeWithDomainTupleClosureSourceModuleSpec as CallWith2Values_3: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) = Self::call_with_3_args);
rt::forward!(SerializeWithDomainTupleClosure<TupleSubTypeSequenceContainerOfImpl, TupleVariant> as CallWithUsize_6<(), (), ()>: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) = Self::call_with_2_args);
rt::forward!(SerializeWithDomainTupleClosure<TupleGenericKind, tuple::TupleElementOfImplCorpusTypeVariant> as CallWith2Values_3: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) = Self::call_with_3_args);
rt::forward!(SerializeWithDomainTupleClosureFunctionType as CallWith2Values_3: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) = Self::call_with_3_args);
rt::forward!(SerializeWithDomainTupleClosure<TupleNumTypeVariant, TupleElementOfImplCorpusTypeVariant> as Call_3: call(&self, i: integral_constant<usize>) = Self::call_with_arg_num_type_variant);

impl<T: Copy> CallWith2Values_3
    for SerializeWithDomainTupleClosure<
        tuple::tuple<InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<T, allocator<T>>>>,
        tuple::tuple<ASTNode, CopyableAny, CopyableAny>,
    >
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) {
        SerializeWithDomainTupleClosure::<
            tuple::tuple<InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<T, allocator<T>>>>,
            tuple::tuple<ASTNode, CopyableAny, CopyableAny>,
        >::call_with_3_args(self, i, i_2, i_3)
    }
}

/// Parse a corpus given a tuple of domains, skipping the first `skip` subs.
pub unsafe fn parse_with_domain_tuple<T: Copy, U: Copy, const N: usize, V: Copy, W: Copy, X: Copy>(
    ret: Ptr<optional<T, __optional_move_base<T, __optional_destruct_base<T>>>>,
    domains: Ptr<U>,
    obj: Ptr<IRObject>,
    mut skip: i32,
) where
    Ptr<optional<T, __optional_move_base<T, __optional_destruct_base<T>>>>:
        domain_core::ApplyIndex<ParseWithDomainTupleClosure<U>, N, V, W, X>,
{
    let mut subs = obj.subs();
    if !subs.to_bool_2() || subs.arrow_mut_2().size() != N.wrapping_add(skip as usize) {
        *ret.m() = optional::from_nullopt_t(NULLOPT);
        return;
    }
    <Ptr<optional<T, __optional_move_base<T, __optional_destruct_base<T>>>> as domain_core::ApplyIndex<
        ParseWithDomainTupleClosure<U>,
        N,
        V,
        W,
        X,
    >>::apply_index(ret, ParseWithDomainTupleClosure::<U> { domains, subs: subs.p(), skip: skip.p() });
}

pub unsafe fn parse_with_domain_tuple_2<T: Copy, U: Copy, const N: usize>(
    domains: Ptr<T>,
    obj: Ptr<IRObject>,
    mut skip: i32,
) -> optional<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>
where
    ParseWithDomainTupleClosure<T>: ApplyIndex<optional<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>, N>,
{
    let mut subs = obj.subs();
    if !subs.to_bool_2() || subs.arrow_mut_2().size() != N.wrapping_add(skip as usize) {
        return optional::from_nullopt_t(NULLOPT);
    }
    <ParseWithDomainTupleClosure<T> as ApplyIndex<optional<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>, N>>::apply_index(ParseWithDomainTupleClosure::<T> { domains, subs: subs.p(), skip: skip.p() })
}

pub unsafe fn parse_with_domain_tuple_wasm_opcode(
    ret: Ptr<OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple>,
    domains: Ptr<TupleWasmOpcodeElementOfImplSimd128>,
    obj: Ptr<IRObject>,
    mut skip: i32,
) {
    let mut subs = obj.subs();
    if !subs.to_bool_2() || subs.arrow_mut_2().size() != 12usize.wrapping_add(skip as usize) {
        ret.construct_from_nullopt_t(NULLOPT);
        return;
    }
    apply_index_12_2(
        ret,
        ParseWithDomainTupleClosure::<TupleWasmOpcodeElementOfImplSimd128> { domains, subs: subs.p(), skip: skip.p() },
    );
}

pub trait ApplyIndex<T, const N: usize>: Sized {
    unsafe fn apply_index(f: Self) -> T;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTupleClosure<T> {
    pub domains: Ptr<T>,
    pub subs: Ptr<optional_3<Span<IRObject>>>,
    pub skip: Ptr<i32>,
}

impl ParseWithDomainTupleClosure<TupleValueDomain> {
    #[inline]
    pub unsafe fn call_with_arg_value(&self, ret: Ptr<OptionalCopyableAnyTuple>, i: integral_constant<usize>) {
        let a = ParseWithDomainTupleClosureUsize::<Domain<Value>> { _empty: 0, _of: PhantomData };
        rt::object!(
            OptionalCopyableAny,
            t = get_copy_value_tuple(self.domains)
                .parse_corpus((*self.subs).deref_mut().index(i.to_value_type::<0>().wrapping_add(*self.skip as usize)))
        );
        a.call(ret, t);
    }
}

impl ParseWithDomainTupleClosure<TupleSimd128DomainDomainDomain> {
    #[inline]
    pub unsafe fn call_with_4_args(
        &self,
        ret: Ptr<OptionalCopyableAnyTupleCopyableAnyCopyableAny>,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        let a = ParseWithDomainTupleClosureSimd128DomainUsize { _empty: 0, _of: PhantomData };
        rt::object!(
            OptionalCopyableAny,
            t = get_copy_0_2(self.domains).parse_corpus_2::<ReversibleMapImplArbitrarySimdClosure>(
                (*self.subs).deref_mut().index(i.to_value_type::<0>().wrapping_add(*self.skip as usize))
            )
        );
        rt::object!(
            OptionalCopyableAny,
            t_2 = get_copy_1_2(self.domains).parse_corpus_2::<ReversibleMapImplArbitrarySimdClosure>(
                (*self.subs).deref_mut().index(i_2.to_value_type::<1>().wrapping_add(*self.skip as usize))
            )
        );
        rt::object!(
            OptionalCopyableAny,
            t_3 = get_copy_2_tuple(self.domains).parse_corpus_2::<ReversibleMapImplArbitrarySimdClosure>(
                (*self.subs).deref_mut().index(i_3.to_value_type::<2>().wrapping_add(*self.skip as usize))
            )
        );
        rt::object!(
            OptionalCopyableAny,
            t_4 = get_copy_3_2(self.domains).parse_corpus_2::<ReversibleMapImplArbitrarySimdClosure>(
                (*self.subs).deref_mut().index(i_4.to_value_type::<3>().wrapping_add(*self.skip as usize))
            )
        );
        a.call(ret, t, t_2, t_3, t_4);
    }
}

impl ParseWithDomainTupleClosure<TupleSimd128DomainDomain> {
    #[inline]
    pub unsafe fn call_with_3_args(
        &self,
        ret: Ptr<OptionalCopyableAnyTupleCopyableAnyCopyableAny_2>,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        let a = ParseWithDomainTupleClosureSimd128DomainSimd128 { _empty: 0, _of: PhantomData };
        rt::object!(
            OptionalCopyableAny,
            t = get_copy_0_tuple(self.domains).parse_corpus_2::<ReversibleMapImplArbitrarySimdClosure>(
                (*self.subs).deref_mut().index(i.to_value_type::<0>().wrapping_add(*self.skip as usize))
            )
        );
        rt::object!(
            OptionalCopyableAny,
            t_2 = get_copy_1_tuple(self.domains).parse_corpus_2::<ReversibleMapImplArbitrarySimdClosure>(
                (*self.subs).deref_mut().index(i_2.to_value_type::<1>().wrapping_add(*self.skip as usize))
            )
        );
        rt::object!(
            OptionalCopyableAny,
            t_3 = get_copy_2_2(self.domains).parse_corpus_2::<ReversibleMapImplArbitrarySimdClosure>(
                (*self.subs).deref_mut().index(i_3.to_value_type::<2>().wrapping_add(*self.skip as usize))
            )
        );
        a.call_simd128(ret, t, t_2, t_3);
    }
}

impl ParseWithDomainTupleClosure<TupleSimd128Domain> {
    #[inline]
    pub unsafe fn call_with_2_args_simd128(
        &self,
        ret: Ptr<OptionalCopyableAnyTupleCopyableAny>,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) {
        let a = ParseWithDomainTupleClosure0::<Domain<Simd128>, Domain<Simd128>> { _empty: 0, _of: PhantomData };
        rt::object!(
            OptionalCopyableAny,
            t = get_copy_simd128_0(self.domains).parse_corpus_2::<ReversibleMapImplArbitrarySimdClosure>(
                (*self.subs).deref_mut().index(i.to_value_type::<0>().wrapping_add(*self.skip as usize))
            )
        );
        rt::object!(
            OptionalCopyableAny,
            t_2 = get_copy_simd128_1(self.domains).parse_corpus_2::<ReversibleMapImplArbitrarySimdClosure>(
                (*self.subs).deref_mut().index(i_2.to_value_type::<1>().wrapping_add(*self.skip as usize))
            )
        );
        a.call(ret, t, t_2);
    }
}

impl ParseWithDomainTupleClosure<TupleAggregateOfImpl<AggregateOfImplI32ArbitraryImpl>> {
    #[inline]
    pub unsafe fn call_with_arg_i32(&self, i: integral_constant<usize>) -> OptionalI32Array {
        ParseWithDomainTupleClosureUsize::<AggregateOfImplI32ArbitraryImpl> { _empty: 0, _of: PhantomData }
            .call_optional_3::<_, TupleArray<array<i32, 4>>>(
                get_copy_aggregate_of_impl(self.domains).parse_corpus_i32_array(
                    (*self.subs).deref_mut().index(i.to_value_type::<0>().wrapping_add(*self.skip as usize)),
                ),
            )
    }
}

impl ParseWithDomainTupleClosure<TupleSimd128AggregateOfImpl> {
    #[inline]
    pub unsafe fn call_with_4_args(
        &self,
        ret: Ptr<OptionalCopyableAnyTupleTuple>,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        let a = ParseWithDomainTupleClosureFuzzExtMulPairwiseTree { _empty: 0, _of: PhantomData };
        rt::object!(
            OptionalCopyableAnyTupleCopyableAnyCopyableAny,
            t = get_copy_0_3(self.domains)
                .parse_corpus((*self.subs).deref_mut().index(i.to_value_type::<0>().wrapping_add(*self.skip as usize)))
        );
        rt::object!(
            OptionalCopyableAny,
            t_2 = get_copy_1_3(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_2.to_value_type::<1>().wrapping_add(*self.skip as usize))
            )
        );
        a.call(
            ret,
            t,
            t_2,
            get_copy_2::<2, _, _, _, _, InRangeImpl<i32>, 96>(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_3.to_value_type::<2>().wrapping_add(*self.skip as usize)),
            ),
            get_copy_2::<3, _, _, _, _, ArbitraryImplBool, 232>(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_4.to_value_type::<3>().wrapping_add(*self.skip as usize)),
            ),
        );
    }
}

impl ParseWithDomainTupleClosure<TupleAggregateOfImpl<AggregateOfImplDriverActionSpec>> {
    #[inline]
    pub unsafe fn call_with_arg_module_graph_spec(&self, ret: Ptr<OptionalU8TupleTuple>, i: integral_constant<usize>) {
        let a = ParseWithDomainTupleClosureUsize::<AggregateOfImplDriverActionSpec> { _empty: 0, _of: PhantomData };
        rt::object!(
            OptionalU8TupleList,
            t = get_copy_aggregate_of_impl(self.domains)
                .parse_corpus((*self.subs).deref_mut().index(i.to_value_type::<0>().wrapping_add(*self.skip as usize)))
        );
        a.call_optional(ret, t);
    }
}

impl ParseWithDomainTupleClosure<TupleAggregateOfImpl<AggregateOfImplConstructorOfClosure>> {
    #[inline]
    pub unsafe fn call_with_arg_field_type(
        &self,
        i: integral_constant<usize>,
    ) -> OptionalElementOfImplCorpusTypeVariantTuple {
        ParseWithDomainTupleClosureUsize::<AggregateOfImplConstructorOfClosure> { _empty: 0, _of: PhantomData }
            .call_optional_4::<_, TupleElementOfImplCorpusTypeTuple>(
            get_copy_aggregate_of_impl(self.domains).parse_corpus_2(
                (*self.subs).deref_mut().index(i.to_value_type::<0>().wrapping_add(*self.skip as usize)),
            ),
        )
    }
}

impl ParseWithDomainTupleClosure<TupleAggregateOfImpl<AggregateOfImpl_2>> {
    #[inline]
    pub unsafe fn call_with_arg_num_type_aggregate_of_impl(
        &self,
        i: integral_constant<usize>,
    ) -> optional<TupleTuple<tuple_1_3>, OptionalMoveBaseElementOfImplCorpusTypeTuple> {
        ParseWithDomainTupleClosureUsize::<AggregateOfImpl_2> { _empty: 0, _of: PhantomData }
            .call_element_of_impl_corpus_type(get_copy_aggregate_of_impl(self.domains).parse_corpus_ir_object(
                (*self.subs).deref_mut().index(i.to_value_type::<0>().wrapping_add(*self.skip as usize)),
            ))
    }
}

impl<T: Copy> ParseWithDomainTupleClosure<T> {
    #[inline]
    pub unsafe fn call_with_arg<Domain0: Copy, U: Copy, V: Copy, W: Copy>(
        &self,
        i: integral_constant<usize>,
    ) -> optional<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>
    where
        U: NewWithScopesClosure<V, V>,
        Ptr<T>: Get<Domain0>,
        IRObject: domain_base::ToCorpus<V>,
    {
        ParseWithDomainTupleClosureUsize::<Domain0> { _empty: 0, _of: PhantomData }.call_optional_2::<_, U>(
            <Ptr<T> as Get<Domain0>>::get(self.domains)
                .cast::<DomainBase<Domain0, V, V, W, W>>()
                .parse_corpus((*self.subs).deref_mut().index(i.to_value_type::<0>().wrapping_add(*self.skip as usize))),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg_usize<Domain0: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        &self,
        ret: Ptr<optional<U, __optional_move_base<U, __optional_destruct_base<U>>>>,
        i: integral_constant<usize>,
    ) where
        optional<V, __optional_move_base<V, __optional_destruct_base<V>>>: rt::Destroy,
        Ptr<T>: GetI32<Domain0>,
        ContainerOfImplBase<W, X, Y, V, Z, T2>: ParseCorpus_2<V>,
        ParseWithDomainTupleClosureUsize<Domain0>:
            Call<U, V, optional<V, __optional_move_base<V, __optional_destruct_base<V>>>>,
    {
        let a = ParseWithDomainTupleClosureUsize::<Domain0> { _empty: 0, _of: PhantomData };
        rt::object!(optional<V, __optional_move_base<V, __optional_destruct_base<V>>>, t => <ContainerOfImplBase<W, X, Y, V, Z, T2> as ParseCorpus_2<V>>::parse_corpus(&<Ptr<T> as GetI32<Domain0>>::get(self.domains).cast::<ContainerOfImplBase<W, X, Y, V, Z, T2>>(), t, (*self.subs).deref_mut().index(i.to_value_type::<0>().wrapping_add(*self.skip as usize))));
        <ParseWithDomainTupleClosureUsize<Domain0> as Call<
            U,
            V,
            optional<V, __optional_move_base<V, __optional_destruct_base<V>>>,
        >>::call(&a, ret, t);
    }

    #[inline]
    pub unsafe fn call_with_2_args<Domain0: Copy, U: Copy, V: Copy, W: Copy>(
        &self,
        ret: Ptr<
            optional<
                TupleListList<list<U, allocator<U>>>,
                __optional_move_base<
                    TupleListList<list<U, allocator<U>>>,
                    __optional_destruct_base<TupleListList<list<U, allocator<U>>>>,
                >,
            >,
        >,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) where
        TupleListList<list<U, allocator<U>>>: rt::Destroy,
        optional<
            list<U, allocator<U>>,
            __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
        >: rt::Destroy,
        Ptr<T>: GetString<Domain0, 0, Domain0, Domain0> + GetString<Domain0, 1, Domain0, Domain0>,
        ContainerOfImplBase<Domain0, V, W, list<U, allocator<U>>>: ParseCorpus_3<U>,
    {
        let a = ParseWithDomainTupleClosure0::<Domain0, Domain0> { _empty: 0, _of: PhantomData };
        rt::object!(optional<list<U, allocator<U>>, __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>>, t => <ContainerOfImplBase<Domain0, V, W, list<U, allocator<U>>> as ParseCorpus_3<U>>::parse_corpus(&<Ptr<T> as GetString<Domain0, 0, Domain0, Domain0>>::get(self.domains).cast::<ContainerOfImplBase<Domain0, V, W, list<U, allocator<U>>>>(), t, (*self.subs).deref_mut().index(i.to_value_type::<0>().wrapping_add(*self.skip as usize))));
        rt::object!(optional<list<U, allocator<U>>, __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>>, t_2 => <ContainerOfImplBase<Domain0, V, W, list<U, allocator<U>>> as ParseCorpus_3<U>>::parse_corpus(&<Ptr<T> as GetString<Domain0, 1, Domain0, Domain0>>::get(self.domains).cast::<ContainerOfImplBase<Domain0, V, W, list<U, allocator<U>>>>(), t_2, (*self.subs).deref_mut().index(i_2.to_value_type::<1>().wrapping_add(*self.skip as usize))));
        a.call_list(ret, t, t_2);
    }
}

impl ParseWithDomainTupleClosure<TupleStringArbitraryImplValue> {
    #[inline]
    pub unsafe fn call_with_2_args_string(
        &self,
        ret: Ptr<OptionalStringTupleCopyableAny>,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) {
        let a = ParseWithDomainTupleClosure0::<ArbitraryImplString, Domain<Value>> { _empty: 0, _of: PhantomData };
        rt::object!(OptionalStringBasicString, t => ContainerOfImplBaseI8CharTraits::parse_corpus(&*get_copy_value_0(self.domains), t, (*self.subs).deref_mut().index(i.to_value_type::<0>().wrapping_add(*self.skip as usize))));
        rt::object!(
            OptionalCopyableAny,
            t_2 = get_copy_value_1(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_2.to_value_type::<1>().wrapping_add(*self.skip as usize))
            )
        );
        a.call(ret, t, t_2);
    }
}

impl ParseWithDomainTupleClosure<TupleU8ArbitraryImpl> {
    #[inline]
    pub unsafe fn call_with_2_args_u8(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) -> OptionalU8Tuple {
        ParseWithDomainTupleClosure0::<ArbitraryImpl<u8>, ElementOfImpl<EdgeKind>> { _empty: 0, _of: PhantomData }
            .call_optional::<_, _, TupleU8ElementOfImplCorpusType>(
            get_copy_edge_kind_0(self.domains)
                .parse_corpus((*self.subs).deref_mut().index(i.to_value_type::<0>().wrapping_add(*self.skip as usize))),
            get_copy_edge_kind_1(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_2.to_value_type::<1>().wrapping_add(*self.skip as usize)),
            ),
        )
    }
}

impl ParseWithDomainTupleClosureDriverActionKind {
    #[inline]
    pub unsafe fn call_with_2_args_driver_action_kind(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) -> OptionalElementOfImplCorpusTypeTupleU8 {
        ParseWithDomainTupleClosure0::<ElementOfImpl<DriverActionKind>, ArbitraryImpl<u8>> {
            _empty: 0,
            _of: PhantomData,
        }
        .call_optional::<_, _, TupleElementOfImplCorpusTypeU8>(
            get_copy_arbitrary_impl_0(self.domains)
                .parse_corpus((*self.subs).deref_mut().index(i.to_value_type::<0>().wrapping_add(*self.skip as usize))),
            get_copy_arbitrary_impl_1(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_2.to_value_type::<1>().wrapping_add(*self.skip as usize)),
            ),
        )
    }
}

impl ParseWithDomainTupleClosure<TupleThenSettleKind> {
    #[inline]
    pub unsafe fn call_with_3_args(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) -> OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2 {
        ParseWithDomainTupleClosureU8ArbitraryImpl { _empty: 0, _of: PhantomData }.call_then_settle_kind(
            get_copy_0_tuple_2(self.domains)
                .parse_corpus((*self.subs).deref_mut().index(i.to_value_type::<0>().wrapping_add(*self.skip as usize))),
            get_copy_1_tuple_2(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_2.to_value_type::<1>().wrapping_add(*self.skip as usize)),
            ),
            get_copy_2_3::<_, _, _, 160>(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_3.to_value_type::<2>().wrapping_add(*self.skip as usize)),
            ),
        )
    }
}

impl ParseWithDomainTupleClosure<TupleWrapperKind> {
    #[inline]
    pub unsafe fn call_with_4_args(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) -> OptionalElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType {
        ParseWithDomainTupleClosureOpKind { _empty: 0, _of: PhantomData }.call(
            get_copy_0_3(self.domains)
                .parse_corpus((*self.subs).deref_mut().index(i.to_value_type::<0>().wrapping_add(*self.skip as usize))),
            get_copy_1_3(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_2.to_value_type::<1>().wrapping_add(*self.skip as usize)),
            ),
            get_copy_2::<2, _, _, _, _, ElementOfImpl<OpKind>, 160>(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_3.to_value_type::<2>().wrapping_add(*self.skip as usize)),
            ),
            get_copy_2::<3, _, _, _, _, ArbitraryImpl<u8>, 240>(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_4.to_value_type::<3>().wrapping_add(*self.skip as usize)),
            ),
        )
    }
}

impl ParseWithDomainTupleClosure<TupleValueTypeElementOfImpl> {
    #[inline]
    pub unsafe fn call_with_arg_value_type(&self, i: integral_constant<usize>) -> OptionalElementOfImplCorpusTypeTuple {
        ParseWithDomainTupleClosureUsize::<ElementOfImpl<ValueType>> { _empty: 0, _of: PhantomData }
            .call_optional_2::<_, tuple_1_3>(
                get_copy_value_type(self.domains).parse_corpus(
                    (*self.subs).deref_mut().index(i.to_value_type::<0>().wrapping_add(*self.skip as usize)),
                ),
            )
    }
}

impl ParseWithDomainTupleClosure<TupleWasmOpcodeElementOfImplWasmOpcode> {
    #[inline]
    pub unsafe fn call_with_3_args(
        &self,
        ret: Ptr<OptionalElementOfImplCorpusTypeTupleCopyableAny>,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        let a = ParseWithDomainTupleClosureFloat32 { _empty: 0, _of: PhantomData };
        let a_2 = get_copy_0_tuple_2(self.domains)
            .parse_corpus((*self.subs).deref_mut().index(i.to_value_type::<0>().wrapping_add(*self.skip as usize)));
        rt::object!(
            OptionalCopyableAny,
            t = get_copy_1_tuple_2(self.domains).parse_corpus_2::<ReversibleMapImplArbitraryFloat32Closure>(
                (*self.subs).deref_mut().index(i_2.to_value_type::<1>().wrapping_add(*self.skip as usize))
            )
        );
        rt::object!(
            OptionalCopyableAny,
            t_2 = get_copy_2_3::<_, _, _, 88>(self.domains).parse_corpus_2::<ReversibleMapImplArbitraryFloat32Closure>(
                (*self.subs).deref_mut().index(i_3.to_value_type::<2>().wrapping_add(*self.skip as usize))
            )
        );
        a.call_wasm_opcode(ret, a_2, t, t_2);
    }
}

impl ParseWithDomainTupleClosure<TupleWasmOpcodeElementOfImplFloat32> {
    #[inline]
    pub unsafe fn call_with_2_args_wasm_opcode(
        &self,
        ret: Ptr<OptionalElementOfImplCorpusTypeTupleCopyableAny_2>,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) {
        let a =
            ParseWithDomainTupleClosure0::<ElementOfImplWasmOpcode, Domain<Float32>> { _empty: 0, _of: PhantomData };
        let a_2 = get_copy_float32_domain_0(self.domains)
            .parse_corpus((*self.subs).deref_mut().index(i.to_value_type::<0>().wrapping_add(*self.skip as usize)));
        rt::object!(
            OptionalCopyableAny,
            t = get_copy_float32_domain_1(self.domains).parse_corpus_2::<ReversibleMapImplArbitraryFloat32Closure>(
                (*self.subs).deref_mut().index(i_2.to_value_type::<1>().wrapping_add(*self.skip as usize))
            )
        );
        a.call_usize(ret, a_2, t);
    }
}

impl ParseWithDomainTupleClosure<TupleWasmOpcodeElementOfImplBool> {
    #[inline]
    pub unsafe fn call_with_4_args(
        &self,
        ret: Ptr<OptionalElementOfImplCorpusTypeTupleBool>,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        let a = ParseWithDomainTupleClosureSimd128Array { _empty: 0, _of: PhantomData };
        let a_2 = get_copy_0_3(self.domains)
            .parse_corpus((*self.subs).deref_mut().index(i.to_value_type::<0>().wrapping_add(*self.skip as usize)));
        rt::object!(
            OptionalCopyableAnyTupleCopyableAnyCopyableAny_2,
            t = get_copy_1_3(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_2.to_value_type::<1>().wrapping_add(*self.skip as usize))
            )
        );
        a.call(
            ret,
            a_2,
            t,
            get_copy_2::<2, _, _, _, _, InRangeImpl<i32>, 160>(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_3.to_value_type::<2>().wrapping_add(*self.skip as usize)),
            ),
            get_copy_2::<3, _, _, _, _, ArbitraryImplBool, 296>(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_4.to_value_type::<3>().wrapping_add(*self.skip as usize)),
            ),
        );
    }
}

impl ParseWithDomainTupleClosure<TupleWasmOpcodeElementOfImplFuzzBinopOp> {
    #[inline]
    pub unsafe fn call_with_4_args(
        &self,
        ret: Ptr<OptionalElementOfImplCorpusTypeTupleCopyableAny_3>,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        rt::temp!(t, OptionalCopyableAny);
        rt::temp!(t_2, OptionalCopyableAny);
        ParseWithDomainTupleClosureWasmOpcodeUsize { _empty: 0, _of: PhantomData }.call(
            ret,
            get_copy_0_3(self.domains)
                .parse_corpus((*self.subs).deref_mut().index(i.to_value_type::<0>().wrapping_add(*self.skip as usize))),
            get_copy_1_3(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_2.to_value_type::<1>().wrapping_add(*self.skip as usize)),
            ),
            {
                get_copy_2::<2, _, _, _, _, Domain<Simd128>, 160>(self.domains)
                    .parse_corpus_2::<ReversibleMapImplArbitrarySimdClosure>(
                        t.p(),
                        (*self.subs).deref_mut().index(i_3.to_value_type::<2>().wrapping_add(*self.skip as usize)),
                    );
                t.live()
            },
            {
                get_copy_2::<3, _, _, _, _, FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>, 168>(self.domains)
                    .parse_corpus(
                        t_2.p(),
                        (*self.subs).deref_mut().index(i_4.to_value_type::<3>().wrapping_add(*self.skip as usize)),
                    );
                t_2.live()
            },
        );
    }
}

impl ParseWithDomainTupleClosure<TupleWasmOpcodeElementOfImplSimd128> {
    #[inline]
    pub unsafe fn call_with_12_args(
        &self,
        ret: Ptr<OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple>,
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
        rt::temp!(t, OptionalCopyableAnyTupleCopyableAnyCopyableAny);
        ParseWithDomainTupleClosureUsizeU8Array { _empty: 0 }.call(
            ret,
            get_copy_0_8(self.domains)
                .parse_corpus((*self.subs).deref_mut().index(i.to_value_type::<0>().wrapping_add(*self.skip as usize))),
            get_copy_1_8(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_2.to_value_type::<1>().wrapping_add(*self.skip as usize)),
            ),
            get_copy_3::<2, _, _, _, _, _, ElementOfImplWasmOpcode, 160>(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_3.to_value_type::<2>().wrapping_add(*self.skip as usize)),
            ),
            {
                get_copy_3::<3, _, _, _, _, _, AggregateOfImplSimd128DomainSimd128Domain, 240>(self.domains)
                    .parse_corpus(
                        t.p(),
                        (*self.subs).deref_mut().index(i_4.to_value_type::<3>().wrapping_add(*self.skip as usize)),
                    );
                t.live()
            },
            get_copy_3::<4, _, _, _, _, _, AggregateOfImplU8InRangeImplU8, 328>(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_5.to_value_type::<4>().wrapping_add(*self.skip as usize)),
            ),
            get_copy_3::<5, _, _, _, _, _, AggregateOfImplU8InRangeImplU8, 2560>(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_6.to_value_type::<5>().wrapping_add(*self.skip as usize)),
            ),
            get_copy_3::<6, _, _, _, _, _, AggregateOfImplU8InRangeImplU8, 4792>(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_7.to_value_type::<6>().wrapping_add(*self.skip as usize)),
            ),
            get_copy_3::<7, _, _, _, _, _, AggregateOfImplU8InRangeImplU8, 7024>(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_8.to_value_type::<7>().wrapping_add(*self.skip as usize)),
            ),
            get_copy_3::<8, _, _, _, _, _, AggregateOfImplU8InRangeImplU8, 9256>(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_9.to_value_type::<8>().wrapping_add(*self.skip as usize)),
            ),
            get_copy_3::<9, _, _, _, _, _, AggregateOfImplU8InRangeImplU8, 11488>(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_10.to_value_type::<9>().wrapping_add(*self.skip as usize)),
            ),
            get_copy_3::<10, _, _, _, _, _, InRangeImpl<i32>, 13720>(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_11.to_value_type::<10>().wrapping_add(*self.skip as usize)),
            ),
            get_copy_3::<11, _, _, _, _, _, ArbitraryImplBool, 13856>(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_12.to_value_type::<11>().wrapping_add(*self.skip as usize)),
            ),
        );
    }
}

impl ParseWithDomainTupleClosure<TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl> {
    #[inline]
    pub unsafe fn call_with_9_args(
        &self,
        ret: Ptr<OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType>,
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
        rt::temp!(t, OptionalCopyableAnyTupleCopyableAny);
        ParseWithDomainTupleClosureUsizeI32 { _empty: 0 }.call(
            ret,
            get_copy_0_9(self.domains)
                .parse_corpus((*self.subs).deref_mut().index(i.to_value_type::<0>().wrapping_add(*self.skip as usize))),
            get_copy_1_9(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_2.to_value_type::<1>().wrapping_add(*self.skip as usize)),
            ),
            get_copy_4::<2, _, _, _, _, _, _, ElementOfImplWasmOpcode, 160>(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_3.to_value_type::<2>().wrapping_add(*self.skip as usize)),
            ),
            get_copy_4::<3, _, _, _, _, _, _, ElementOfImplWasmOpcode, 240>(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_4.to_value_type::<3>().wrapping_add(*self.skip as usize)),
            ),
            {
                get_copy_4::<4, _, _, _, _, _, _, AggregateOfImplSimd128, 320>(self.domains)
                    .parse_corpus::<(), (), ()>(
                        t.p(),
                        (*self.subs).deref_mut().index(i_5.to_value_type::<4>().wrapping_add(*self.skip as usize)),
                    );
                t.live()
            },
            get_copy_4::<5, _, _, _, _, _, _, OneOfImplI32, 392>(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_6.to_value_type::<5>().wrapping_add(*self.skip as usize)),
            ),
            get_copy_4::<6, _, _, _, _, _, _, InRangeImpl<u8>, 640>(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_7.to_value_type::<6>().wrapping_add(*self.skip as usize)),
            ),
            get_copy_4::<7, _, _, _, _, _, _, InRangeImpl<i32>, 776>(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_8.to_value_type::<7>().wrapping_add(*self.skip as usize)),
            ),
            get_copy_4::<8, _, _, _, _, _, _, ArbitraryImplBool, 912>(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_9.to_value_type::<8>().wrapping_add(*self.skip as usize)),
            ),
        );
    }
}

impl ParseWithDomainTupleClosureWasmOpcodeWasmOpcode {
    #[inline]
    pub unsafe fn call_with_13_args(
        &self,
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
        ParseWithDomainTupleClosureUsizeU8InRangeImpl { _empty: 0 }.call(
            get_copy_0_7(self.domains)
                .parse_corpus((*self.subs).deref_mut().index(i.to_value_type::<0>().wrapping_add(*self.skip as usize))),
            get_copy_1_6(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_2.to_value_type::<1>().wrapping_add(*self.skip as usize)),
            ),
            get_copy::<2, _, _, _, InRangeImpl<u8>, 160>(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_3.to_value_type::<2>().wrapping_add(*self.skip as usize)),
            ),
            get_copy::<3, _, _, _, InRangeImpl<u8>, 296>(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_4.to_value_type::<3>().wrapping_add(*self.skip as usize)),
            ),
            get_copy::<4, _, _, _, ElementOfImplWasmOpcode, 432>(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_5.to_value_type::<4>().wrapping_add(*self.skip as usize)),
            ),
            get_copy::<5, _, _, _, ElementOfImplWasmOpcode, 512>(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_6.to_value_type::<5>().wrapping_add(*self.skip as usize)),
            ),
            get_copy::<6, _, _, _, InRangeImpl<u8>, 592>(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_7.to_value_type::<6>().wrapping_add(*self.skip as usize)),
            ),
            get_copy::<7, _, _, _, InRangeImpl<u8>, 728>(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_8.to_value_type::<7>().wrapping_add(*self.skip as usize)),
            ),
            get_copy::<8, _, _, _, ElementOfImplWasmOpcode, 864>(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_9.to_value_type::<8>().wrapping_add(*self.skip as usize)),
            ),
            get_copy::<9, _, _, _, InRangeImpl<u8>, 944>(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_10.to_value_type::<9>().wrapping_add(*self.skip as usize)),
            ),
            get_copy::<10, _, _, _, ArbitraryImplBool, 1080>(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_11.to_value_type::<10>().wrapping_add(*self.skip as usize)),
            ),
            get_copy::<11, _, _, _, ElementOfImplWasmOpcode, 1136>(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_12.to_value_type::<11>().wrapping_add(*self.skip as usize)),
            ),
            get_copy::<12, _, _, _, ArbitraryImplBool, 1216>(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_13.to_value_type::<12>().wrapping_add(*self.skip as usize)),
            ),
        )
    }
}

impl ParseWithDomainTupleClosure<TupleI32InRangeImpl> {
    #[inline]
    pub unsafe fn call_with_3_args(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) -> OptionalI32TupleI32 {
        ParseWithDomainTupleClosureArbitraryBinopStructureClosure { _empty: 0, _of: PhantomData }.call_i32(
            get_copy_0_tuple_2(self.domains)
                .parse_corpus((*self.subs).deref_mut().index(i.to_value_type::<0>().wrapping_add(*self.skip as usize))),
            get_copy_1_tuple_2(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_2.to_value_type::<1>().wrapping_add(*self.skip as usize)),
            ),
            get_copy_2_3::<_, _, _, 272>(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_3.to_value_type::<2>().wrapping_add(*self.skip as usize)),
            ),
        )
    }
}

impl ParseWithDomainTupleClosure<TupleFnMapImpl> {
    #[inline]
    pub unsafe fn call_with_arg_fn(
        &self,
        ret: Ptr<optional<TupleTuple<TupleCopyableAny>, OptionalMoveBaseCopyableAnyTupleTuple>>,
        i: integral_constant<usize>,
    ) {
        let a = ParseWithDomainTupleClosureUsize::<MapImplValue> { _empty: 0, _of: PhantomData };
        rt::object!(
            OptionalCopyableAnyTuple,
            t = get_copy_fn_map_impl(self.domains).parse_corpus_2::<(), (), ()>(
                (*self.subs).deref_mut().index(i.to_value_type::<0>().wrapping_add(*self.skip as usize))
            )
        );
        a.call(ret, t);
    }
}

impl ParseWithDomainTupleClosure<TupleOneOfImpl<OneOfImplFlag>> {
    #[inline]
    pub unsafe fn call_with_arg_flag(&self, i: integral_constant<usize>) -> OptionalFlagTuple {
        ParseWithDomainTupleClosureUsize::<OneOfImplFlag> { _empty: 0, _of: PhantomData }.call_flag(
            get_copy_one_of_impl(self.domains)
                .parse_corpus((*self.subs).deref_mut().index(i.to_value_type::<0>().wrapping_add(*self.skip as usize))),
        )
    }
}

impl ParseWithDomainTupleClosure<TupleOneOfImpl<OneOfImplI8>> {
    #[inline]
    pub unsafe fn call_with_arg_i8(&self, i: integral_constant<usize>) -> OptionalI8Tuple_2 {
        ParseWithDomainTupleClosureUsize::<OneOfImplI8> { _empty: 0, _of: PhantomData }
            .call_optional_3::<_, TupleI8Variant>(
                get_copy_one_of_impl(self.domains).parse_corpus(
                    (*self.subs).deref_mut().index(i.to_value_type::<0>().wrapping_add(*self.skip as usize)),
                ),
            )
    }
}

impl ParseWithDomainTupleClosure<TupleConstructorOfClosureOneOfImpl> {
    #[inline]
    pub unsafe fn call_with_2_args_constructor_of_closure(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) -> OptionalElementOfImplCorpusTypeVariant_4 {
        ParseWithDomainTupleClosure0::<OneOfImplConstructorOfClosure, ArbitraryImplBool> { _empty: 0, _of: PhantomData }
            .call(
                get_copy_bool_arbitrary_impl_0(self.domains).parse_corpus(
                    (*self.subs).deref_mut().index(i.to_value_type::<0>().wrapping_add(*self.skip as usize)),
                ),
                get_copy_bool_arbitrary_impl_1(self.domains).parse_corpus(
                    (*self.subs).deref_mut().index(i_2.to_value_type::<1>().wrapping_add(*self.skip as usize)),
                ),
            )
    }
}

impl ParseWithDomainTupleClosure<TupleEdgeSpecSequenceContainerOfImpl> {
    #[inline]
    pub unsafe fn call_with_5_args(
        &self,
        ret: Ptr<OptionalU8TupleList_2>,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
        i_5: integral_constant<usize>,
    ) {
        let a = ParseWithDomainTupleClosureEdgeSpec { _empty: 0 };
        rt::object!(OptionalU8List, t => ContainerOfImplBaseEdgeSpec::parse_corpus(&*get_copy_0_6(self.domains), t, (*self.subs).deref_mut().index(i.to_value_type::<0>().wrapping_add(*self.skip as usize))));
        rt::temp!(t_2, OptionalElementOfImplCorpusTypeListElementOfImplCorpusType);
        a.call(
            ret,
            t,
            get_copy_1_7(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_2.to_value_type::<1>().wrapping_add(*self.skip as usize)),
            ),
            get_copy_tuple::<2, _, _, _, _, _, InRangeImpl<u8>, 464>(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_3.to_value_type::<2>().wrapping_add(*self.skip as usize)),
            ),
            get_copy_tuple::<3, _, _, _, _, _, AggregateOfImplU8ArbitraryImpl, 600>(self.domains)
                .parse_corpus_then_export_spec(
                    (*self.subs).deref_mut().index(i_4.to_value_type::<3>().wrapping_add(*self.skip as usize)),
                ),
            {
                ContainerOfImplBaseOpKind::parse_corpus_stmt_spec(
                    &*get_copy_tuple::<4, _, _, _, _, _, SequenceContainerOfImplStmtSpec, 928>(self.domains),
                    t_2.p(),
                    (*self.subs).deref_mut().index(i_5.to_value_type::<4>().wrapping_add(*self.skip as usize)),
                );
                t_2.live()
            },
        );
    }
}

impl
    ParseWithDomainTupleClosure<
        tuple::tuple<
            SequenceContainerOfImplSourceModuleSpec,
            SequenceContainerOfImplSyntheticModuleKind,
            SequenceContainerOfImplDriverActionSpec,
        >,
    >
{
    #[inline]
    pub unsafe fn call_with_3_args(
        &self,
        ret: Ptr<OptionalU8TupleList>,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        let a = ParseWithDomainTupleClosure_2::<
            SequenceContainerOfImplSourceModuleSpec,
            SequenceContainerOfImplSyntheticModuleKind,
            SequenceContainerOfImplDriverActionSpec,
        > {
            _empty: 0,
            _of: PhantomData,
        };
        rt::object!(OptionalU8ListTuple, t => ContainerOfImplBaseU8InRangeImpl::parse_corpus_source_module_spec(&*get_copy_0_tuple_2(self.domains), t, (*self.subs).deref_mut().index(i.to_value_type::<0>().wrapping_add(*self.skip as usize))));
        rt::object!(OptionalElementOfImplCorpusTypeList, t_2 => ContainerOfImplBaseSyntheticModuleKind::parse_corpus_synthetic_module_kind(&*get_copy_1_tuple_2(self.domains), t_2, (*self.subs).deref_mut().index(i_2.to_value_type::<1>().wrapping_add(*self.skip as usize))));
        rt::object!(OptionalElementOfImplCorpusTypeListU8, t_3 => ContainerOfImplBaseDriverActionSpec::parse_corpus(&*get_copy_2_3::<_, _, _, 1880>(self.domains), t_3, (*self.subs).deref_mut().index(i_3.to_value_type::<2>().wrapping_add(*self.skip as usize))));
        a.call(ret, t, t_2, t_3);
    }
}

impl ParseWithDomainTupleClosure<TupleSubTypeSequenceContainerOfImpl> {
    #[inline]
    pub unsafe fn call_with_2_args_sub_type(
        &self,
        ret: Ptr<OptionalTupleList>,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) {
        let a = ParseWithDomainTupleClosure0::<
            SequenceContainerOfImplConstructorOfClosureSubType,
            ElementOfImpl<bool, VectorBool>,
        > {
            _empty: 0,
            _of: PhantomData,
        };
        rt::object!(OptionalVariantTuple, t => ContainerOfImplBaseSubType::parse_corpus_sub_type(&*get_copy_bool_element_of_impl_0(self.domains), t, (*self.subs).deref_mut().index(i.to_value_type::<0>().wrapping_add(*self.skip as usize))));
        a.call(
            ret,
            t,
            get_copy_bool_element_of_impl_1(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_2.to_value_type::<1>().wrapping_add(*self.skip as usize)),
            ),
        );
    }
}

impl ParseWithDomainTupleClosure<TupleGenericKind> {
    #[inline]
    pub unsafe fn call_with_3_args(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) -> OptionalElementOfImplCorpusTypeTuple_2 {
        ParseWithDomainTupleClosureNullability { _empty: 0, _of: PhantomData }.call_generic_kind(
            get_copy_0_tuple_2(self.domains)
                .parse_corpus((*self.subs).deref_mut().index(i.to_value_type::<0>().wrapping_add(*self.skip as usize))),
            get_copy_1_tuple_2(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_2.to_value_type::<1>().wrapping_add(*self.skip as usize)),
            ),
            get_copy_2_3::<_, _, _, 352>(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_3.to_value_type::<2>().wrapping_add(*self.skip as usize)),
            ),
        )
    }
}

impl ParseWithDomainTupleClosure<tuple::tuple<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>> {
    #[inline]
    pub unsafe fn call_with_3_args(
        &self,
        ret: Ptr<OptionalTupleVariantList_2>,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        let a = ParseWithDomainTupleClosure_2::<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32> {
            _empty: 0,
            _of: PhantomData,
        };
        rt::object!(
            OptionalElementOfImplCorpusTypeVariantVariant,
            t = get_copy_0_tuple_2(self.domains)
                .parse_corpus((*self.subs).deref_mut().index(i.to_value_type::<0>().wrapping_add(*self.skip as usize)))
        );
        a.call_function_type(
            ret,
            t,
            get_copy_1_tuple_2(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_2.to_value_type::<1>().wrapping_add(*self.skip as usize)),
            ),
            get_copy_2_3::<_, _, _, 4592>(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_3.to_value_type::<2>().wrapping_add(*self.skip as usize)),
            ),
        );
    }
}

impl ParseWithDomainTupleClosure<TupleNumTypeVariant> {
    #[inline]
    pub unsafe fn call_with_arg_num_type_variant(
        &self,
        i: integral_constant<usize>,
    ) -> OptionalElementOfImplCorpusTypeVariant_3 {
        ParseWithDomainTupleClosureUsize::<VariantOfImplNumType> { _empty: 0, _of: PhantomData }
            .call_optional_4::<_, TupleElementOfImplCorpusTypeVariant>(
            get_copy_num_type(self.domains)
                .parse_corpus((*self.subs).deref_mut().index(i.to_value_type::<0>().wrapping_add(*self.skip as usize))),
        )
    }
}

impl<T: Copy>
    ParseWithDomainTupleClosure<
        tuple::tuple<InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<T, allocator<T>>>>,
    >
{
    #[inline]
    pub unsafe fn call_with_3_args(
        &self,
        ret: Ptr<OptionalASTNodeTuple>,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        let a = ParseWithDomainTupleClosure_2::<
            InGrammarImpl,
            Domain<Flags<i32, i32, i32>>,
            Domain<vector<T, allocator<T>>>,
        > {
            _empty: 0,
            _of: PhantomData,
        };
        rt::object!(
            OptionalASTNode,
            t = get_copy_0_tuple_2(self.domains)
                .parse_corpus((*self.subs).deref_mut().index(i.to_value_type::<0>().wrapping_add(*self.skip as usize)))
        );
        rt::object!(
            OptionalCopyableAny,
            t_2 = get_copy_1_tuple_2(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_2.to_value_type::<1>().wrapping_add(*self.skip as usize))
            )
        );
        rt::object!(
            OptionalCopyableAny,
            t_3 = get_copy_2_3::<_, _, _, 64>(self.domains).parse_corpus(
                (*self.subs).deref_mut().index(i_3.to_value_type::<2>().wrapping_add(*self.skip as usize))
            )
        );
        a.call(ret, t, t_2, t_3);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTupleClosure_2<Domain0, Domain1, Domain2> {
    pub _empty: u8,
    pub _of: PhantomData<(Domain0, Domain1, Domain2)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTupleClosure0<Domain0, Domain1> {
    pub _empty: u8,
    pub _of: PhantomData<(Domain0, Domain1)>,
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
    pub _of: PhantomData<(Domain0, Domain1, Domain2, Domain3)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTupleClosureUsize<Domain0> {
    pub _empty: u8,
    pub _of: PhantomData<Domain0>,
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
        &self,
        ret: Ptr<optional<T, __optional_move_base<T, __optional_destruct_base<T>>>>,
        opts: Ptr<optional<U, __optional_move_base<U, __optional_destruct_base<U>>>>,
    ) where
        T: rt::Destroy + NewWithDynamicImportData<Ptr<U>, U, ()>,
        optional<T, __optional_move_base<T, __optional_destruct_base<T>>>: New<T>,
    {
        *ret.m() = {
            if !opts.to_bool() {
                optional::<T, __optional_move_base<T, __optional_destruct_base<T>>>::from_nullopt_t(NULLOPT)
            } else {
                <optional<T, __optional_move_base<T, __optional_destruct_base<T>>> as New<T>>::new(Ptr::to(
                    &mut rt::scoped(<T as NewWithDynamicImportData<Ptr<U>, U, ()>>::new((*opts).deref_move())).0,
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn call_optional_3<T: Copy, U: Copy>(
        &self,
        opts: optional_3<T>,
    ) -> optional<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>
    where
        U: NewWithValueI8<T>,
    {
        if !opts.to_bool_2() {
            optional::<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>::from_nullopt_t(NULLOPT)
        } else {
            optional::<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>::from_value(<U as NewWithValueI8<T>>::new(
                *opts.deref_move(),
            ))
        }
    }

    #[inline]
    pub unsafe fn call_optional<T: Copy, U: Copy>(
        &self,
        ret: Ptr<optional<T, __optional_move_base<T, __optional_destruct_base<T>>>>,
        opts: Ptr<optional<U, __optional_move_base<U, __optional_destruct_base<U>>>>,
    ) where
        T: rt::Destroy + Construct<U>,
        optional<U, __optional_move_base<U, __optional_destruct_base<U>>>: ToBool + Deref_2<U>,
        __optional_destruct_base<T>: crate::lib::optional::Construct<T, T>,
    {
        if !<optional<U, __optional_move_base<U, __optional_destruct_base<U>>> as ToBool>::to_bool(&opts) {
            *ret.m() = optional::from_nullopt_t(NULLOPT);
        } else {
            rt::object!(
                T,
                t = <T as Construct<U>>::construct(
                    <optional<U, __optional_move_base<U, __optional_destruct_base<U>>> as Deref_2<U>>::deref(&(*opts))
                )
            );
            ret.construct_from_value(t);
        }
    }

    #[inline]
    pub unsafe fn call_optional_4<T: Copy, U: Copy>(
        &self,
        opts: optional<T, OptionalMoveBaseTrue<T, __optional_copy_base<T>>>,
    ) -> optional<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>
    where
        optional<T, OptionalMoveBaseTrue<T, __optional_copy_base<T>>>: ToBool + Deref<T>,
        U: NewWithValue<T>,
    {
        if !<optional<T, OptionalMoveBaseTrue<T, __optional_copy_base<T>>> as ToBool>::to_bool(&opts) {
            optional::<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>::from_nullopt_t(NULLOPT)
        } else {
            optional::<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>::from_value_2(Ptr::to(
                &mut <U as NewWithValue<T>>::new(
                    <optional<T, OptionalMoveBaseTrue<T, __optional_copy_base<T>>> as Deref<T>>::deref(&opts),
                ),
            ))
        }
    }

    #[inline]
    pub unsafe fn call_optional_2<T: Copy, U: Copy>(
        &self,
        opts: optional_2<T>,
    ) -> optional<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>
    where
        U: NewWithScopesClosure<T, T>,
    {
        if !opts.to_bool() {
            optional::<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>::from_nullopt_t(NULLOPT)
        } else {
            optional::<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>::from_value(<U as NewWithScopesClosure<
                T,
                T,
            >>::new(
                *opts.deref_move()
            ))
        }
    }
}

impl ParseWithDomainTupleClosureSimd128DomainUsize {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<OptionalCopyableAnyTupleCopyableAnyCopyableAny>,
        opts: Ptr<OptionalCopyableAny>,
        opts_2: Ptr<OptionalCopyableAny>,
        opts_3: Ptr<OptionalCopyableAny>,
        opts_4: Ptr<OptionalCopyableAny>,
    ) {
        *ret.m() = {
            if !opts.to_bool() || (!opts_2.to_bool() || (!opts_3.to_bool() || !opts_4.to_bool())) {
                OptionalCopyableAnyTupleCopyableAnyCopyableAny::from_nullopt_t(NULLOPT)
            } else {
                OptionalCopyableAnyTupleCopyableAnyCopyableAny::from_value_tuple(Ptr::to(
                    &mut rt::scoped(
                        tuple_4::<CopyableAny, CopyableAny, CopyableAny, CopyableAny>::with_4_values_0_copyable_any(
                            (*opts).deref_move(),
                            (*opts_2).deref_move(),
                            (*opts_3).deref_move(),
                            (*opts_4).deref_move(),
                        ),
                    )
                    .0,
                ))
            }
        };
    }
}

impl ParseWithDomainTupleClosureSimd128DomainSimd128 {
    #[inline]
    pub unsafe fn call_simd128(
        &self,
        ret: Ptr<OptionalCopyableAnyTupleCopyableAnyCopyableAny_2>,
        opts: Ptr<OptionalCopyableAny>,
        opts_2: Ptr<OptionalCopyableAny>,
        opts_3: Ptr<OptionalCopyableAny>,
    ) {
        *ret.m() = {
            if !opts.to_bool() || (!opts_2.to_bool() || !opts_3.to_bool()) {
                OptionalCopyableAnyTupleCopyableAnyCopyableAny_2::from_nullopt_t(NULLOPT)
            } else {
                OptionalCopyableAnyTupleCopyableAnyCopyableAny_2::from_value(Ptr::to(
                    &mut rt::scoped(tuple::tuple::with_3_values_0_move(
                        (*opts).deref_move(),
                        (*opts_2).deref_move(),
                        (*opts_3).deref_move(),
                    ))
                    .0,
                ))
            }
        };
    }
}

impl<Domain0: Copy, T: Copy> ParseWithDomainTupleClosure0<Domain0, Domain<T>> {
    #[inline]
    pub unsafe fn call<U: Copy, V: Copy>(
        &self,
        ret: Ptr<optional<U, __optional_move_base<U, __optional_destruct_base<U>>>>,
        opts: Ptr<optional<V, __optional_move_base<V, __optional_destruct_base<V>>>>,
        opts_2: Ptr<OptionalCopyableAny>,
    ) where
        U: rt::Destroy + NewWith2ValuesCopyableAny<V>,
        optional<U, __optional_move_base<U, __optional_destruct_base<U>>>: NewWithCopyableAny<U>,
    {
        *ret.m() = {
            if !opts.to_bool() || !opts_2.to_bool() {
                optional::<U, __optional_move_base<U, __optional_destruct_base<U>>>::from_nullopt_t(NULLOPT)
            } else {
                <optional<U, __optional_move_base<U, __optional_destruct_base<U>>> as NewWithCopyableAny<U>>::new(
                    Ptr::to(
                        &mut rt::scoped(<U as NewWith2ValuesCopyableAny<V>>::new(
                            (*opts).deref_move(),
                            (*opts_2).deref_move(),
                        ))
                        .0,
                    ),
                )
            }
        };
    }
}

impl ParseWithDomainTupleClosureFuzzExtMulPairwiseTree {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<OptionalCopyableAnyTupleTuple>,
        opts: Ptr<OptionalCopyableAnyTupleCopyableAnyCopyableAny>,
        opts_2: Ptr<OptionalCopyableAny>,
        opts_3: optional_2<i32>,
        opts_4: optional_2<bool>,
    ) {
        *ret.m() = {
            if !opts.to_bool_2() || (!opts_2.to_bool() || (!opts_3.to_bool() || !opts_4.to_bool())) {
                OptionalCopyableAnyTupleTuple::from_nullopt_t(NULLOPT)
            } else {
                OptionalCopyableAnyTupleTuple::from_value_tuple(Ptr::to(
                    &mut rt::scoped(TupleCopyableAnyTupleCopyableAny::with_4_values_0_copyable_any(
                        (*opts).deref_move_2(),
                        (*opts_2).deref_move(),
                        opts_3.deref_move(),
                        opts_4.deref_move(),
                    ))
                    .0,
                ))
            }
        };
    }
}

impl ParseWithDomainTupleClosureUsize<AggregateOfImpl_2> {
    #[inline]
    pub unsafe fn call_element_of_impl_corpus_type(
        &self,
        opts: OptionalElementOfImplCorpusTypeTuple,
    ) -> optional<TupleTuple<tuple_1_3>, OptionalMoveBaseElementOfImplCorpusTypeTuple> {
        if !opts.to_bool_2() {
            optional::<TupleTuple<tuple_1_3>, OptionalMoveBaseElementOfImplCorpusTypeTuple>::from_nullopt_t(NULLOPT)
        } else {
            optional::<TupleTuple<tuple_1_3>, OptionalMoveBaseElementOfImplCorpusTypeTuple>::from_value(TupleTuple::<
                tuple_1_3,
            >::new(
                *opts.deref_move_2(),
            ))
        }
    }
}

impl<Domain0: Copy, Domain1: Copy> ParseWithDomainTupleClosure0<Domain0, Domain1> {
    #[inline]
    pub unsafe fn call_optional<T: Copy, U: Copy, V: Copy>(
        &self,
        opts: optional_2<T>,
        opts_2: optional_2<U>,
    ) -> optional<V, OptionalMoveBaseTrue<V, __optional_copy_base<V>>>
    where
        V: NewWith2Values<T, U>,
    {
        if !opts.to_bool() || !opts_2.to_bool() {
            optional::<V, OptionalMoveBaseTrue<V, __optional_copy_base<V>>>::from_nullopt_t(NULLOPT)
        } else {
            optional::<V, OptionalMoveBaseTrue<V, __optional_copy_base<V>>>::from_value(
                <V as NewWith2Values<T, U>>::new(*opts.deref_move(), *opts_2.deref_move()),
            )
        }
    }
}

impl<Domain0: Copy> ParseWithDomainTupleClosure0<Domain0, Domain0> {
    #[inline]
    pub unsafe fn call_list<T: Copy>(
        &self,
        ret: Ptr<
            optional<
                TupleListList<list<T, allocator<T>>>,
                __optional_move_base<
                    TupleListList<list<T, allocator<T>>>,
                    __optional_destruct_base<TupleListList<list<T, allocator<T>>>>,
                >,
            >,
        >,
        opts: Ptr<
            optional<
                list<T, allocator<T>>,
                __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
            >,
        >,
        opts_2: Ptr<
            optional<
                list<T, allocator<T>>,
                __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
            >,
        >,
    ) where
        TupleListList<list<T, allocator<T>>>: rt::Destroy,
    {
        if !opts.to_bool() || !opts_2.to_bool() {
            *ret.m() = optional::from_nullopt_t(NULLOPT);
        } else {
            rt::object!(
                t = TupleListList::<list<T, allocator<T>>>::construct((*opts).deref_move(), (*opts_2).deref_move())
            );
            ret.construct_from_value(t);
        }
    }
}

impl ParseWithDomainTupleClosureU8ArbitraryImpl {
    #[inline]
    pub unsafe fn call_then_settle_kind(
        &self,
        opts: optional_2<usize>,
        opts_2: optional_2<usize>,
        opts_3: optional_2<u8>,
    ) -> OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2 {
        if !opts.to_bool() || (!opts_2.to_bool() || !opts_3.to_bool()) {
            OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2::from_nullopt_t(NULLOPT)
        } else {
            OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2::from_value_2(Ptr::to(
                &mut tuple::tuple::with_3_values_0(*opts.deref_move(), *opts_2.deref_move(), *opts_3.deref_move()),
            ))
        }
    }
}

impl ParseWithDomainTupleClosureOpKind {
    #[inline]
    pub unsafe fn call(
        &self,
        opts: optional_2<usize>,
        opts_2: optional_2<usize>,
        opts_3: optional_2<usize>,
        opts_4: optional_2<u8>,
    ) -> OptionalElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType {
        if !opts.to_bool() || (!opts_2.to_bool() || (!opts_3.to_bool() || !opts_4.to_bool())) {
            OptionalElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType::from_nullopt_t(NULLOPT)
        } else {
            OptionalElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType::from_value_2(Ptr::to(
                &mut tuple_4::with_4_values_0(
                    *opts.deref_move(),
                    *opts_2.deref_move(),
                    *opts_3.deref_move(),
                    *opts_4.deref_move(),
                ),
            ))
        }
    }
}

impl ParseWithDomainTupleClosureFloat32 {
    #[inline]
    pub unsafe fn call_wasm_opcode(
        &self,
        ret: Ptr<OptionalElementOfImplCorpusTypeTupleCopyableAny>,
        opts: optional_2<usize>,
        opts_2: Ptr<OptionalCopyableAny>,
        opts_3: Ptr<OptionalCopyableAny>,
    ) {
        *ret.m() = {
            if !opts.to_bool() || (!opts_2.to_bool() || !opts_3.to_bool()) {
                OptionalElementOfImplCorpusTypeTupleCopyableAny::from_nullopt_t(NULLOPT)
            } else {
                OptionalElementOfImplCorpusTypeTupleCopyableAny::from_value(Ptr::to(
                    &mut rt::scoped(
                        tuple::tuple::<ElementOfImplCorpusType, CopyableAny, CopyableAny>::with_3_values_0_copyable_any(
                            *opts.deref_move(),
                            (*opts_2).deref_move(),
                            (*opts_3).deref_move(),
                        ),
                    )
                    .0,
                ))
            }
        };
    }
}

impl ParseWithDomainTupleClosure0<ElementOfImplWasmOpcode, Domain<Float32>> {
    #[inline]
    pub unsafe fn call_usize(
        &self,
        ret: Ptr<OptionalElementOfImplCorpusTypeTupleCopyableAny_2>,
        opts: optional_2<usize>,
        opts_2: Ptr<OptionalCopyableAny>,
    ) {
        *ret.m() = {
            if !opts.to_bool() || !opts_2.to_bool() {
                OptionalElementOfImplCorpusTypeTupleCopyableAny_2::from_nullopt_t(NULLOPT)
            } else {
                OptionalElementOfImplCorpusTypeTupleCopyableAny_2::from_value_element_of_impl_corpus_type(Ptr::to(
                    &mut rt::scoped(TupleElementOfImplCorpusTypeCopyableAny::new(
                        *opts.deref_move(),
                        (*opts_2).deref_move(),
                    ))
                    .0,
                ))
            }
        };
    }
}

impl ParseWithDomainTupleClosureSimd128Array {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<OptionalElementOfImplCorpusTypeTupleBool>,
        opts: optional_2<usize>,
        opts_2: Ptr<OptionalCopyableAnyTupleCopyableAnyCopyableAny_2>,
        opts_3: optional_2<i32>,
        opts_4: optional_2<bool>,
    ) {
        *ret.m() = {
            if !opts.to_bool() || (!opts_2.to_bool() || (!opts_3.to_bool() || !opts_4.to_bool())) {
                OptionalElementOfImplCorpusTypeTupleBool::from_nullopt_t(NULLOPT)
            } else {
                OptionalElementOfImplCorpusTypeTupleBool::from_value_tuple(Ptr::to(
                    &mut rt::scoped(
                        TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny::with_4_values_0_copyable_any_tuple(
                            *opts.deref_move(),
                            (*opts_2).deref_move(),
                            opts_3.deref_move(),
                            opts_4.deref_move(),
                        ),
                    )
                    .0,
                ))
            }
        };
    }
}

impl ParseWithDomainTupleClosureWasmOpcodeUsize {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<OptionalElementOfImplCorpusTypeTupleCopyableAny_3>,
        opts: optional_2<usize>,
        opts_2: optional_2<usize>,
        opts_3: Ptr<OptionalCopyableAny>,
        opts_4: Ptr<OptionalCopyableAny>,
    ) {
        *ret.m() = {
            if !opts.to_bool() || (!opts_2.to_bool() || (!opts_3.to_bool() || !opts_4.to_bool())) {
                OptionalElementOfImplCorpusTypeTupleCopyableAny_3::from_nullopt_t(NULLOPT)
            } else {
                OptionalElementOfImplCorpusTypeTupleCopyableAny_3::from_value_tuple(Ptr::to(
                    &mut rt::scoped(tuple_4::<
                        ElementOfImplCorpusType,
                        ElementOfImplCorpusType,
                        CopyableAny,
                        CopyableAny,
                    >::with_4_values_0_element_of_impl_corpus_type(
                        *opts.deref_move(),
                        *opts_2.deref_move(),
                        (*opts_3).deref_move(),
                        (*opts_4).deref_move(),
                    ))
                    .0,
                ))
            }
        };
    }
}

impl ParseWithDomainTupleClosureUsizeU8Array {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple>,
        opts: optional_2<usize>,
        opts_2: optional_2<usize>,
        opts_3: optional_2<usize>,
        opts_4: Ptr<OptionalCopyableAnyTupleCopyableAnyCopyableAny>,
        opts_5: optional_3<array<u8, 16>>,
        opts_6: optional_3<array<u8, 16>>,
        opts_7: optional_3<array<u8, 16>>,
        opts_8: optional_3<array<u8, 16>>,
        opts_9: optional_3<array<u8, 16>>,
        opts_10: optional_3<array<u8, 16>>,
        opts_11: optional_2<i32>,
        opts_12: optional_2<bool>,
    ) {
        if !opts.to_bool()
            || (!opts_2.to_bool()
                || (!opts_3.to_bool()
                    || (!opts_4.to_bool_2()
                        || (!opts_5.to_bool_2()
                            || (!opts_6.to_bool_2()
                                || (!opts_7.to_bool_2()
                                    || (!opts_8.to_bool_2()
                                        || (!opts_9.to_bool_2()
                                            || (!opts_10.to_bool_2()
                                                || (!opts_11.to_bool() || !opts_12.to_bool()))))))))))
        {
            ret.construct_from_nullopt_t(NULLOPT);
        } else {
            rt::object!(
                TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
                t = TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2::construct_with_12_values::<
                    ElementOfImplCorpusType,
                    Ptr<array<u8, 16>>,
                    Ptr<i32>,
                    Ptr<bool>,
                >(
                    *opts.deref_move(),
                    *opts_2.deref_move(),
                    *opts_3.deref_move(),
                    (*opts_4).deref_move_2(),
                    opts_5.deref_move(),
                    opts_6.deref_move(),
                    opts_7.deref_move(),
                    opts_8.deref_move(),
                    opts_9.deref_move(),
                    opts_10.deref_move(),
                    opts_11.deref_move(),
                    opts_12.deref_move()
                )
            );
            ret.construct_from_value(t);
        }
    }
}

impl ParseWithDomainTupleClosureUsizeI32 {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType>,
        opts: optional_2<usize>,
        opts_2: optional_2<usize>,
        opts_3: optional_2<usize>,
        opts_4: optional_2<usize>,
        opts_5: Ptr<OptionalCopyableAnyTupleCopyableAny>,
        opts_6: OptionalElementOfImplCorpusTypeVariantI32,
        opts_7: optional_2<u8>,
        opts_8: optional_2<i32>,
        opts_9: optional_2<bool>,
    ) {
        *ret.m() = {
            if !opts.to_bool()
                || (!opts_2.to_bool()
                    || (!opts_3.to_bool()
                        || (!opts_4.to_bool()
                            || (!opts_5.to_bool()
                                || (!opts_6.to_bool_2()
                                    || (!opts_7.to_bool() || (!opts_8.to_bool() || !opts_9.to_bool())))))))
            {
                OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType::from_nullopt_t(NULLOPT)
            } else {
                OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType::from_value_element_of_impl_corpus_type(Ptr::to(&mut rt::scoped(TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny::new_element_of_impl_corpus_type(*opts.deref_move(), *opts_2.deref_move(), *opts_3.deref_move(), *opts_4.deref_move(), (*opts_5).deref_move(), opts_6.deref_move(), opts_7.deref_move(), opts_8.deref_move(), opts_9.deref_move())).0))
            }
        };
    }
}

impl ParseWithDomainTupleClosureUsizeU8InRangeImpl {
    #[inline]
    pub unsafe fn call(
        &self,
        opts: optional_2<usize>,
        opts_2: optional_2<usize>,
        opts_3: optional_2<u8>,
        opts_4: optional_2<u8>,
        opts_5: optional_2<usize>,
        opts_6: optional_2<usize>,
        opts_7: optional_2<u8>,
        opts_8: optional_2<u8>,
        opts_9: optional_2<usize>,
        opts_10: optional_2<u8>,
        opts_11: optional_2<bool>,
        opts_12: optional_2<usize>,
        opts_13: optional_2<bool>,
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
            OptionalElementOfImplCorpusTypeTupleU8U8::from_value_2(Ptr::to(&mut tuple_13::<
                ElementOfImplCorpusType,
                u8,
                bool,
            >::new(
                *opts.deref_move(),
                *opts_2.deref_move(),
                *opts_3.deref_move(),
                *opts_4.deref_move(),
                *opts_5.deref_move(),
                *opts_6.deref_move(),
                *opts_7.deref_move(),
                *opts_8.deref_move(),
                *opts_9.deref_move(),
                *opts_10.deref_move(),
                *opts_11.deref_move(),
                *opts_12.deref_move(),
                *opts_13.deref_move(),
            )))
        }
    }
}

impl ParseWithDomainTupleClosureArbitraryBinopStructureClosure {
    #[inline]
    pub unsafe fn call_i32(
        &self,
        opts: optional_2<i32>,
        opts_2: optional_2<i32>,
        opts_3: OptionalI32Tuple,
    ) -> OptionalI32TupleI32 {
        if !opts.to_bool() || (!opts_2.to_bool() || !opts_3.to_bool_2()) {
            OptionalI32TupleI32::from_nullopt_t(NULLOPT)
        } else {
            OptionalI32TupleI32::from_value(tuple::tuple::with_3_values_0(
                *opts.deref_move(),
                *opts_2.deref_move(),
                *opts_3.deref_move_2(),
            ))
        }
    }
}

impl ParseWithDomainTupleClosureUsize<OneOfImplFlag> {
    #[inline]
    pub unsafe fn call_flag(&self, opts: OptionalFlag) -> OptionalFlagTuple {
        if !opts.to_bool() {
            OptionalFlagTuple::from_nullopt_t(NULLOPT)
        } else {
            OptionalFlagTuple::from_value(TupleFlagVariant::new(*opts.deref_move_2()))
        }
    }
}

impl ParseWithDomainTupleClosure0<OneOfImplConstructorOfClosure, ArbitraryImplBool> {
    #[inline]
    pub unsafe fn call(
        &self,
        opts: optional<
            variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
            OptionalMoveBaseElementOfImplCorpusTypeVariantVariant,
        >,
        opts_2: optional_2<bool>,
    ) -> OptionalElementOfImplCorpusTypeVariant_4 {
        if !opts.to_bool_3() || !opts_2.to_bool() {
            OptionalElementOfImplCorpusTypeVariant_4::from_nullopt_t(NULLOPT)
        } else {
            OptionalElementOfImplCorpusTypeVariant_4::from_value_2(Ptr::to(
                &mut TupleElementOfImplCorpusTypeVariantVariant::new(opts.deref_move_3(), *opts_2.deref_move()),
            ))
        }
    }
}

impl ParseWithDomainTupleClosureEdgeSpec {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<OptionalU8TupleList_2>,
        opts: Ptr<OptionalU8List>,
        opts_2: optional_2<usize>,
        opts_3: optional_2<u8>,
        opts_4: OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2,
        opts_5: Ptr<OptionalElementOfImplCorpusTypeListElementOfImplCorpusType>,
    ) {
        if !opts.to_bool() || (!opts_2.to_bool() || (!opts_3.to_bool() || (!opts_4.to_bool() || !opts_5.to_bool()))) {
            *ret.m() = OptionalU8TupleList_2::from_nullopt_t(NULLOPT);
        } else {
            rt::object!(
                t = TupleU8ListU8::construct(
                    (*opts).deref_move(),
                    opts_2.deref_move(),
                    opts_3.deref_move(),
                    opts_4.deref_move(),
                    (*opts_5).deref_move()
                )
            );
            ret.construct_from_value(t);
        }
    }
}

impl<Domain0: Copy, Domain1: Copy, Domain2: Copy> ParseWithDomainTupleClosure_2<Domain0, Domain1, Domain2> {
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, V: Copy>(
        &self,
        ret: Ptr<
            optional<
                tuple::tuple<T, U, V>,
                __optional_move_base<tuple::tuple<T, U, V>, __optional_destruct_base<tuple::tuple<T, U, V>>>,
            >,
        >,
        opts: Ptr<optional<T, __optional_move_base<T, __optional_destruct_base<T>>>>,
        opts_2: Ptr<optional<U, __optional_move_base<U, __optional_destruct_base<U>>>>,
        opts_3: Ptr<optional<V, __optional_move_base<V, __optional_destruct_base<V>>>>,
    ) where
        tuple::tuple<T, U, V>: rt::Destroy,
        __tuple_impl_3<T, U, V>: ConstructForwardArgs<Ptr<T>, Ptr<U>, V, T> + ConstructMoveUsize,
    {
        if !opts.to_bool() || (!opts_2.to_bool() || !opts_3.to_bool()) {
            *ret.m() = optional::from_nullopt_t(NULLOPT);
        } else {
            rt::object!(tuple::tuple<T, U, V>, t = tuple::tuple::<T, U, V>::construct_with_3_values::<T, Ptr<T>, Ptr<U>>((*opts).deref_move(), (*opts_2).deref_move(), (*opts_3).deref_move()));
            ret.construct_from_value(t);
        }
    }
}

impl ParseWithDomainTupleClosure0<SequenceContainerOfImplConstructorOfClosureSubType, ElementOfImpl<bool, VectorBool>> {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<OptionalTupleList>, opts: Ptr<OptionalVariantTuple>, opts_2: optional_2<usize>) {
        if !opts.to_bool() || !opts_2.to_bool() {
            *ret.m() = OptionalTupleList::from_nullopt_t(NULLOPT);
        } else {
            rt::object!(t = TupleVariant::construct((*opts).deref_move(), opts_2.deref_move()));
            ret.construct_from_value(t);
        }
    }
}

impl ParseWithDomainTupleClosureNullability {
    #[inline]
    pub unsafe fn call_generic_kind(
        &self,
        opts: OptionalElementOfImplCorpusTypeVariantU32,
        opts_2: optional_2<usize>,
        opts_3: optional_2<usize>,
    ) -> OptionalElementOfImplCorpusTypeTuple_2 {
        if !opts.to_bool_2() || (!opts_2.to_bool() || !opts_3.to_bool()) {
            OptionalElementOfImplCorpusTypeTuple_2::from_nullopt_t(NULLOPT)
        } else {
            OptionalElementOfImplCorpusTypeTuple_2::from_value_2(Ptr::to(
                &mut tuple::TupleElementOfImplCorpusTypeVariant::with_3_values_0(
                    *opts.deref_move(),
                    *opts_2.deref_move(),
                    *opts_3.deref_move(),
                ),
            ))
        }
    }
}

impl ParseWithDomainTupleClosure_2<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32> {
    #[inline]
    pub unsafe fn call_function_type(
        &self,
        ret: Ptr<OptionalTupleVariantList_2>,
        opts: Ptr<OptionalElementOfImplCorpusTypeVariantVariant>,
        opts_2: optional_2<bool>,
        opts_3: OptionalElementOfImplCorpusTypeVariantU32,
    ) {
        if !opts.to_bool_2() || (!opts_2.to_bool() || !opts_3.to_bool_2()) {
            *ret.m() = OptionalTupleVariantList_2::from_nullopt_t(NULLOPT);
        } else {
            rt::object!(
                TupleElementOfImplCorpusTypeVariantList,
                t = TupleElementOfImplCorpusTypeVariantList::construct_with_3_values::<
                    VariantElementOfImplCorpusType,
                    Ptr<VariantElementOfImplCorpusType>,
                    Ptr<bool>,
                >((*opts).deref_move_2(), opts_2.deref_move(), opts_3.deref_move())
            );
            ret.construct_from_value(t);
        }
    }
}

pub trait ParseCorpus_2<T>: Sized {
    unsafe fn parse_corpus(
        &self,
        ret: Ptr<optional<T, __optional_move_base<T, __optional_destruct_base<T>>>>,
        obj: Ptr<IRObject>,
    );
}

pub trait ParseCorpus_3<T>: Sized {
    unsafe fn parse_corpus(
        &self,
        ret: Ptr<
            optional<
                list<T, allocator<T>>,
                __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
            >,
        >,
        obj: Ptr<IRObject>,
    );
}

pub type ParseWithDomainTupleClosureDriverActionKind =
    ParseWithDomainTupleClosure<TupleElementOfImplArbitraryImpl<ElementOfImpl<DriverActionKind>, ArbitraryImpl<u8>>>;

pub type ParseWithDomainTupleClosureWasmOpcodeWasmOpcode =
    ParseWithDomainTupleClosure<tuple_13<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>>;

pub trait Call<T, U, opts_auto0>: Sized {
    unsafe fn call(
        &self,
        ret: Ptr<optional<T, __optional_move_base<T, __optional_destruct_base<T>>>>,
        opts: Ptr<opts_auto0>,
    );
}

rt::forward!(ParseWithDomainTupleClosure<TupleValueDomain> as Call_10<TupleCopyableAny, (), (), ()>: call(&self, ret: Ptr<OptionalCopyableAnyTuple>, i: integral_constant<usize>) = Self::call_with_arg_value);
rt::forward!(ParseWithDomainTupleClosure<TupleSimd128DomainDomainDomain> as CallWith3Values_8<CopyableAny, CopyableAny, CopyableAny, CopyableAny>: call(&self, ret: Ptr<OptionalCopyableAnyTupleCopyableAnyCopyableAny>, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = Self::call_with_4_args);
rt::forward!(ParseWithDomainTupleClosure<TupleSimd128DomainDomain> as CallWith2Values_10<CopyableAny, CopyableAny, CopyableAny>: call(&self, ret: Ptr<OptionalCopyableAnyTupleCopyableAnyCopyableAny_2>, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) = Self::call_with_3_args);
rt::forward!(ParseWithDomainTupleClosure<TupleSimd128Domain> as CallWithUsize_9<TupleCopyableAnyCopyableAny, (), (), ()>: call(&self, ret: Ptr<OptionalCopyableAnyTupleCopyableAny>, i: integral_constant<usize>, i_2: integral_constant<usize>) = Self::call_with_2_args_simd128);
rt::forward!(ParseWithDomainTupleClosure<TupleAggregateOfImpl<AggregateOfImplI32ArbitraryImpl>> as Call_2<TupleArray<array<i32, 4>>>: call(&self, i: integral_constant<usize>) -> OptionalI32Array = Self::call_with_arg_i32);
rt::forward!(ParseWithDomainTupleClosure<TupleSimd128AggregateOfImpl> as CallWith3Values_8<tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>, CopyableAny, i32, bool>: call(&self, ret: Ptr<OptionalCopyableAnyTupleTuple>, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = Self::call_with_4_args);
rt::forward!(ParseWithDomainTupleClosure<TupleAggregateOfImpl<AggregateOfImplDriverActionSpec>> as Call_10<TupleU8Tuple, (), (), ()>: call(&self, ret: Ptr<OptionalU8TupleTuple>, i: integral_constant<usize>) = Self::call_with_arg_module_graph_spec);
rt::forward!(ParseWithDomainTupleClosure<TupleAggregateOfImpl<AggregateOfImplConstructorOfClosure>> as Call_2<TupleElementOfImplCorpusTypeTuple>: call(&self, i: integral_constant<usize>) -> OptionalElementOfImplCorpusTypeVariantTuple = Self::call_with_arg_field_type);
rt::forward!(ParseWithDomainTupleClosure<TupleAggregateOfImpl<AggregateOfImpl_2>> as Call_2<TupleTuple<tuple_1_3>>: call(&self, i: integral_constant<usize>) -> optional<TupleTuple<tuple_1_3>, OptionalMoveBaseElementOfImplCorpusTypeTuple> = Self::call_with_arg_num_type_aggregate_of_impl);
rt::forward!(ParseWithDomainTupleClosure<TupleBoolArbitraryImpl> as Call_2<TupleBool>: call(&self, i: integral_constant<usize>) -> OptionalBool = Self::call_with_arg::<ArbitraryImplBool, TupleBool, bool, VectorBool>);
rt::forward!(ParseWithDomainTupleClosure<TupleF64ArbitraryImpl> as Call_2<TupleF64>: call(&self, i: integral_constant<usize>) -> OptionalF64Tuple = Self::call_with_arg::<ArbitraryImplF64, TupleF64, f64, vector<f64, allocator<f64>>>);
rt::forward!(ParseWithDomainTupleClosure<TupleU32ArbitraryImpl> as Call_2<tuple_1_4>: call(&self, i: integral_constant<usize>) -> OptionalU32Tuple = Self::call_with_arg::<ArbitraryImpl<u32>, tuple_1_4, u32, vector<u32, allocator<u32>>>);

impl<T: Copy, U: Copy> Call_2<T> for ParseWithDomainTupleClosure<TupleInRangeImpl<InRangeImpl<U>>>
where
    T: NewWithScopesClosure<U, U>,
    IRObject: domain_base::ToCorpus<U>,
{
    #[inline(always)]
    unsafe fn call(
        &self,
        i: integral_constant<usize>,
    ) -> optional<T, OptionalMoveBaseTrue<T, __optional_copy_base<T>>> {
        ParseWithDomainTupleClosure::<TupleInRangeImpl<InRangeImpl<U>>>::call_with_arg::<
            InRangeImpl<U>,
            T,
            U,
            vector<U, allocator<U>>,
        >(self, i)
    }
}

rt::forward!(ParseWithDomainTupleClosure<TupleStringArbitraryImplValue> as CallWithUsize_9<TupleStringBasicStringCopyableAny, (), (), ()>: call(&self, ret: Ptr<OptionalStringTupleCopyableAny>, i: integral_constant<usize>, i_2: integral_constant<usize>) = Self::call_with_2_args_string);
rt::forward!(ParseWithDomainTupleClosure<TupleStringArbitraryImplString> as Call_10<TupleStringBasicStringI8, (), (), ()>: call(&self, ret: Ptr<OptionalStringTupleI8>, i: integral_constant<usize>) = Self::call_with_arg_usize::<ArbitraryImplString, TupleStringBasicStringI8, string, SequenceContainerOfImplI8ArbitraryImpl, string, ArbitraryImpl<i8>, ContainerDictionary<string>, optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>>);

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> Call_10<TupleList<list<T, allocator<T>>>, V, W, X>
    for ParseWithDomainTupleClosure<U>
where
    optional<
        list<T, allocator<T>>,
        __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
    >: rt::Destroy,
    TupleList<list<T, allocator<T>>>: rt::Destroy,
    Ptr<U>: GetI32<V>,
    ContainerOfImplBase<V, W, X, list<T, allocator<T>>>: ParseCorpus_2<list<T, allocator<T>>>,
{
    #[inline(always)]
    unsafe fn call(
        &self,
        ret: Ptr<
            optional<
                TupleList<list<T, allocator<T>>>,
                __optional_move_base<
                    TupleList<list<T, allocator<T>>>,
                    __optional_destruct_base<TupleList<list<T, allocator<T>>>>,
                >,
            >,
        >,
        i: integral_constant<usize>,
    ) {
        ParseWithDomainTupleClosure::<U>::call_with_arg_usize::<
            V,
            TupleList<list<T, allocator<T>>>,
            list<T, allocator<T>>,
            V,
            W,
            X,
            bool,
            optional_2<bool>,
        >(self, ret, i)
    }
}

rt::forward!(ParseWithDomainTupleClosure<TupleU8ArbitraryImpl> as CallWithUsize_8<TupleU8ElementOfImplCorpusType>: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) -> OptionalU8Tuple = Self::call_with_2_args_u8);

impl<U: Copy, T: Copy, Domain0: Copy, V: Copy, W: Copy>
    CallWithUsize_9<TupleListList<list<U, allocator<U>>>, Domain0, V, W> for ParseWithDomainTupleClosure<T>
where
    TupleListList<list<U, allocator<U>>>: rt::Destroy,
    optional<
        list<U, allocator<U>>,
        __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
    >: rt::Destroy,
    Ptr<T>: GetString<Domain0, 0, Domain0, Domain0> + GetString<Domain0, 1, Domain0, Domain0>,
    ContainerOfImplBase<Domain0, V, W, list<U, allocator<U>>>: ParseCorpus_3<U>,
{
    #[inline(always)]
    unsafe fn call(
        &self,
        ret: Ptr<
            optional<
                TupleListList<list<U, allocator<U>>>,
                __optional_move_base<
                    TupleListList<list<U, allocator<U>>>,
                    __optional_destruct_base<TupleListList<list<U, allocator<U>>>>,
                >,
            >,
        >,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) {
        ParseWithDomainTupleClosure::<T>::call_with_2_args::<Domain0, U, V, W>(self, ret, i, i_2)
    }
}

rt::forward!(ParseWithDomainTupleClosureDriverActionKind as CallWithUsize_8<TupleElementOfImplCorpusTypeU8>: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) -> OptionalElementOfImplCorpusTypeTupleU8 = Self::call_with_2_args_driver_action_kind);
rt::forward!(ParseWithDomainTupleClosure<TupleThenSettleKind> as CallWith2Values_16<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) -> OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2 = Self::call_with_3_args);
rt::forward!(ParseWithDomainTupleClosure<TupleValueTypeElementOfImpl> as Call_2<tuple_1_3>: call(&self, i: integral_constant<usize>) -> OptionalElementOfImplCorpusTypeTuple = Self::call_with_arg_value_type);
rt::forward!(ParseWithDomainTupleClosure<TupleWasmOpcodeElementOfImplWasmOpcode> as CallWith2Values_10<ElementOfImplCorpusType, CopyableAny, CopyableAny>: call(&self, ret: Ptr<OptionalElementOfImplCorpusTypeTupleCopyableAny>, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) = Self::call_with_3_args);
rt::forward!(ParseWithDomainTupleClosure<TupleWasmOpcodeElementOfImplFloat32> as CallWithUsize_9<TupleElementOfImplCorpusTypeCopyableAny, (), (), ()>: call(&self, ret: Ptr<OptionalElementOfImplCorpusTypeTupleCopyableAny_2>, i: integral_constant<usize>, i_2: integral_constant<usize>) = Self::call_with_2_args_wasm_opcode);
rt::forward!(ParseWithDomainTupleClosure<TupleWasmOpcodeElementOfImplBool> as CallWith3Values_8<ElementOfImplCorpusType, tuple::tuple<CopyableAny, CopyableAny, CopyableAny>, i32, bool>: call(&self, ret: Ptr<OptionalElementOfImplCorpusTypeTupleBool>, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = Self::call_with_4_args);
rt::forward!(ParseWithDomainTupleClosure<TupleWasmOpcodeElementOfImplFuzzBinopOp> as CallWith3Values_8<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>: call(&self, ret: Ptr<OptionalElementOfImplCorpusTypeTupleCopyableAny_3>, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = Self::call_with_4_args);
rt::forward!(ParseWithDomainTupleClosure<TupleI32InRangeImpl> as CallWith2Values_16<i32, i32, tuple_1_2>: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) -> OptionalI32TupleI32 = Self::call_with_3_args);
rt::forward!(ParseWithDomainTupleClosure<TupleFnMapImpl> as Call_10<TupleTuple<TupleCopyableAny>, (), (), ()>: call(&self, ret: Ptr<optional<TupleTuple<TupleCopyableAny>, OptionalMoveBaseCopyableAnyTupleTuple>>, i: integral_constant<usize>) = Self::call_with_arg_fn);
rt::forward!(ParseWithDomainTupleClosure<TupleOneOfImpl<OneOfImplFlag>> as Call_2<TupleFlagVariant>: call(&self, i: integral_constant<usize>) -> OptionalFlagTuple = Self::call_with_arg_flag);
rt::forward!(ParseWithDomainTupleClosure<TupleOneOfImpl<OneOfImplI8>> as Call_2<TupleI8Variant>: call(&self, i: integral_constant<usize>) -> OptionalI8Tuple_2 = Self::call_with_arg_i8);
rt::forward!(ParseWithDomainTupleClosure<TupleConstructorOfClosureOneOfImpl> as CallWithUsize_8<TupleElementOfImplCorpusTypeVariantVariant>: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) -> OptionalElementOfImplCorpusTypeVariant_4 = Self::call_with_2_args_constructor_of_closure);
rt::forward!(ParseWithDomainTupleClosure<tuple::tuple<SequenceContainerOfImplSourceModuleSpec, SequenceContainerOfImplSyntheticModuleKind, SequenceContainerOfImplDriverActionSpec>> as CallWith2Values_10<list<TupleU8ListU8, allocator<TupleU8ListU8>>, list<ElementOfImplCorpusType, allocator<usize>>, list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>>: call(&self, ret: Ptr<OptionalU8TupleList>, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) = Self::call_with_3_args);
rt::forward!(ParseWithDomainTupleClosure<TupleSubTypeSequenceContainerOfImpl> as CallWithUsize_9<TupleVariant, (), (), ()>: call(&self, ret: Ptr<OptionalTupleList>, i: integral_constant<usize>, i_2: integral_constant<usize>) = Self::call_with_2_args_sub_type);
rt::forward!(ParseWithDomainTupleClosure<TupleGenericKind> as CallWith2Values_16<variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>, ElementOfImplCorpusType, ElementOfImplCorpusType>: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) -> OptionalElementOfImplCorpusTypeTuple_2 = Self::call_with_3_args);
rt::forward!(ParseWithDomainTupleClosure<tuple::tuple<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>> as CallWith2Values_10<VariantElementOfImplCorpusType, bool, variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>: call(&self, ret: Ptr<OptionalTupleVariantList_2>, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) = Self::call_with_3_args);
rt::forward!(ParseWithDomainTupleClosure<TupleNumTypeVariant> as Call_2<TupleElementOfImplCorpusTypeVariant>: call(&self, i: integral_constant<usize>) -> OptionalElementOfImplCorpusTypeVariant_3 = Self::call_with_arg_num_type_variant);

impl<T: Copy> CallWith2Values_10<ASTNode, CopyableAny, CopyableAny>
    for ParseWithDomainTupleClosure<
        tuple::tuple<InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<T, allocator<T>>>>,
    >
{
    #[inline(always)]
    unsafe fn call(
        &self,
        ret: Ptr<OptionalASTNodeTuple>,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        ParseWithDomainTupleClosure::<
            tuple::tuple<InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<T, allocator<T>>>>,
        >::call_with_3_args(self, ret, i, i_2, i_3)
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
    AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32>,
    AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32>,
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

pub trait New<_Tp>: Sized {
    unsafe fn new(__v: Ptr<_Tp>) -> Self;
}

pub trait NewWithValueI8<_Tp0>: Sized {
    unsafe fn new(__u: _Tp0) -> Self;
}

pub trait NewWithValue<_Tp0>: Sized {
    unsafe fn new(__u: Ptr<_Tp0>) -> Self;
}

rt::forward!(ParseWithDomainTupleClosureUsize<Domain<Value>> as Call<TupleCopyableAny, CopyableAny, OptionalCopyableAny>: call(&self, ret: Ptr<OptionalCopyableAnyTuple>, opts: Ptr<OptionalCopyableAny>) = Self::call::<TupleCopyableAny, CopyableAny>);
rt::forward!(ParseWithDomainTupleClosureUsize<ArbitraryImplString> as Call<TupleStringBasicStringI8, string, OptionalStringBasicString>: call(&self, ret: Ptr<OptionalStringTupleI8>, opts: Ptr<OptionalStringBasicString>) = Self::call::<TupleStringBasicStringI8, string>);
rt::forward!(ParseWithDomainTupleClosureUsize<MapImplValue> as Call<TupleTuple<TupleCopyableAny>, TupleCopyableAny, OptionalCopyableAnyTuple>: call(&self, ret: Ptr<optional<TupleTuple<TupleCopyableAny>, OptionalMoveBaseCopyableAnyTupleTuple>>, opts: Ptr<OptionalCopyableAnyTuple>) = Self::call::<TupleTuple<TupleCopyableAny>, TupleCopyableAny>);
rt::forward!(ParseWithDomainTupleClosureUsize<AggregateOfImplDriverActionSpec> as Call<TupleU8Tuple, TupleU8ListTupleU8, OptionalU8TupleList>: call(&self, ret: Ptr<OptionalU8TupleTuple>, opts: Ptr<OptionalU8TupleList>) = Self::call_optional::<TupleU8Tuple, TupleU8ListTupleU8>);

impl<T: Copy, U: Copy>
    Call<
        TupleList<list<T, allocator<T>>>,
        list<T, allocator<T>>,
        optional<
            list<T, allocator<T>>,
            __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
        >,
    > for ParseWithDomainTupleClosureUsize<U>
where
    TupleList<list<T, allocator<T>>>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn call(
        &self,
        ret: Ptr<
            optional<
                TupleList<list<T, allocator<T>>>,
                __optional_move_base<
                    TupleList<list<T, allocator<T>>>,
                    __optional_destruct_base<TupleList<list<T, allocator<T>>>>,
                >,
            >,
        >,
        opts: Ptr<
            optional<
                list<T, allocator<T>>,
                __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
            >,
        >,
    ) {
        ParseWithDomainTupleClosureUsize::<U>::call_optional::<TupleList<list<T, allocator<T>>>, list<T, allocator<T>>>(
            self, ret, opts,
        )
    }
}
