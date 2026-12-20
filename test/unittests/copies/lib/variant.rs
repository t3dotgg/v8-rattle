// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/variant

use crate::lib::fwd::VARIANT_NPOS;
use crate::lib::initializer_list::initializer_list;
use crate::lib::list::{
    ListCopyableAny, ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator, ListI8TupleAllocator,
    ListI8VariantTupleAllocator, ListString, ListVariant,
};
use crate::lib::memory::{
    __construct_at_in_place_index_t_in_place_index_t, __construct_at_in_place_index_t_union,
    __construct_at_in_place_index_t_union_2, __construct_at_in_place_index_t_union_3, __construct_at_ptr_3,
    __construct_at_ptr_ptr_3,
};
use crate::lib::string::basic_string;
use crate::lib::tuple::{
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant,
    TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType, TupleElementOfImplCorpusTypeU8U8,
    tuple, tuple_2,
};
use crate::lib::type_traits::{
    __invoke, __invoke_17, __invoke_18, __invoke_destroy_closure, __invoke_destroy_closure_3,
    __invoke_destroy_closure_4, __invoke_generic_construct_closure_alt, __invoke_generic_construct_closure_alt_move,
    __invoke_move_5,
};
use crate::lib::utility::{IN_PLACE, in_place_index_t, in_place_t};
use crate::lib::variant::{
    AccessBase, AccessUnion, AltCopyableAny, AltElementOfImplCorpusTypeTupleVariantTupleListTuple,
    AltStringBasicString3, AltStringTupleListTuple, AltTupleListTupleVariantTupleListTuple0,
    AltTupleListTupleVariantTupleListTuple1, AltTupleVariantTupleVariantTupleListTuple,
    AssignmentCopyableAnyCopyableAny, AssignmentCopyableAnyCopyableAnyListTuple,
    AssignmentElementOfImplCorpusTypeTraitsElementOfImplCorpusType,
    AssignmentElementOfImplCorpusTypeTupleVariantTupleListTupleTraits,
    AssignmentElementOfImplCorpusTypeTupleVariantTupleTraits, AssignmentFunctionType,
    AssignmentGenericAssignClosureFunctionType, AssignmentGenericAssignClosureMonostateTraitsCopyAssignment,
    AssignmentGenericAssignClosureMonostateTraitsMoveAssignment, AssignmentI8Traits, AssignmentList,
    AssignmentMonostateRegexpDFAEdge, AssignmentMonostateUsize, BaseCopyableAnyCopyableAny,
    BaseCopyableAnyCopyableAnyListTuple, BaseElementOfImplCorpusTypeElementOfImplCorpusType,
    BaseElementOfImplCorpusTypeI8U16, BaseElementOfImplCorpusTypeI8U8, BaseElementOfImplCorpusTypeTuple,
    BaseElementOfImplCorpusTypeTupleVariantTuple, BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
    BaseFunctionType, BaseI8, BaseMonostateRegexpDFAEdge, BaseNumType, BaseTuple,
    CopyAssignmentElementOfImplCorpusTypeI8, CopyAssignmentElementOfImplCorpusTypeTupleTuple,
    CopyAssignmentRegexpDFAEdge, CopyAssignmentTupleListTupleVariantTupleListTuple,
    CopyAssignmentTupleVariantTupleVariantTupleListTuple, CopyAssignmentUsize, CopyConstructorElementOfImplCorpusType,
    CopyConstructorTriviallyAvailable, CtorElementOfImplCorpusTypeTupleVariantTupleListTupleTraits,
    CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsCopyConstructor,
    CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsMoveConstructor, CtorGenericConstructClosureCopyableAnyList,
    CtorGenericConstructClosureCopyableAnyListTuple,
    CtorGenericConstructClosureElementOfImplCorpusTypeTupleVariantTupleList, CtorGenericConstructClosureFunctionType,
    CtorGenericConstructClosureI8U16, CtorGenericConstructClosureI8U8, CtorGenericConstructClosureRegexpDFAEdge,
    CtorGenericConstructClosureRegexpDFAEdgeVector, CtorGenericConstructClosureString,
    CtorGenericConstructClosureStructType, CtorGenericConstructClosureTupleVariantTupleVariantTupleListTuple,
    CtorGenericConstructClosureU16, CtorGenericConstructClosureU8, CtorGenericConstructClosureUsize, CtorI8Traits,
    CtorList, CtorMonostateUsize, DestroyClosure, DtorElementOfImplCorpusType, DtorTriviallyAvailable, Farray2_19,
    Farray2_20, Farray2_4, Farray3_10, Farray3_11, Farray3_12, Farray3_13, Farray3_14, Farray3_15, Farray3_16,
    Farray3_2, Farray3_3, Farray3_4, Farray3_5, Farray3_6, Farray3_7, Farray3_8, Farray3_9, Farray4, Farray4_2,
    Farray4_3, Farray4_4, Farray4_5, Farray4_6, Farray4_7, Farray4_8, Farray4_9, Farray5, Farray5_2, Farray5_3,
    ImplCopyableAnyCopyableAny, ImplCopyableAnyCopyableAnyListTuple,
    ImplElementOfImplCorpusTypeElementOfImplCorpusType, ImplElementOfImplCorpusTypeTuple,
    ImplElementOfImplCorpusTypeTupleVariantTuple, ImplElementOfImplCorpusTypeTupleVariantTupleListTuple,
    ImplFunctionType, ImplI8, ImplMonostateRegexpDFAEdge, ImplNumType, ImplTuple,
    MoveAssignmentElementOfImplCorpusTypeTupleVariantTupleListTupleTraits,
    MoveAssignmentElementOfImplCorpusTypeTupleVariantTupleTraits, MoveAssignmentFunctionType, MoveAssignmentI8,
    MoveAssignmentMonostateRegexpDFAEdge, MoveConstructorElementOfImplCorpusType, TraitsCopyableAnyCopyableAny,
    TraitsCopyableAnyCopyableAnyListTuple, TraitsElementOfImplCorpusType,
    TraitsElementOfImplCorpusTypeTupleVariantTuple, TraitsElementOfImplCorpusTypeTupleVariantTupleListTuple,
    TraitsElementOfImplCorpusTypeU16, TraitsElementOfImplCorpusTypeU8, TraitsFunctionType,
    TraitsMonostateRegexpDFAEdge, TraitsTuple, UnionASTNode, UnionCopyableAny0CopyableAnyListTuple, UnionCopyableAny1,
    UnionCopyableAny2, UnionElementOfImplCorpusTypeElementOfImplCorpusType, UnionElementOfImplCorpusTypeI8U16,
    UnionElementOfImplCorpusTypeI8U8, UnionElementOfImplCorpusTypeTupleVariantTuple, UnionF64, UnionFunctionType,
    UnionGenericKind, UnionI8, UnionI8TupleListU16, UnionI8TupleListU8, UnionI8VariantTupleListU16,
    UnionI8VariantTupleListU8, UnionMonostateRegexpDFAEdge, UnionRegexpDFAEdge, UnionStringBasicString3,
    UnionStructType, UnionTupleListTupleVariantTupleListTuple0, UnionTupleVariantTupleVariantTupleListTuple,
    UnionUsizeAvailable, VariantCopyableAny, VariantCopyableAnyListTuple,
    VariantElementOfImplCorpusTypeElementOfImplCorpusType, VariantElementOfImplCorpusTypeI8, VariantRegexpDFAEdge,
    VariantStructType, VariantTupleListTupleVariantTupleListTuple, VariantTupleVariantTupleVariantTupleListTuple,
    VariantU32GenericKind, VisitationBase, __alt, __base_dispatcher, __base_dispatcher_2, __copy_constructor, __dtor,
    __holds_alternative_variant, __move_constructor, __throw_bad_variant_access, __valueless_t, __variant, get_v_2,
    monostate,
};
use crate::lib::vector::{
    VectorASTNodeAllocator, VectorIRObject, VectorRegexpDFAEdgeAllocator, VectorU16Allocator, VectorWasmType,
};
use crate::src::copies::lib::utility::{IN_PLACE_INDEX_0, IN_PLACE_INDEX_1, IN_PLACE_INDEX_2, IN_PLACE_INDEX_3};
use crate::src::wasm::value_type::{GenericKind, RefTypeKind, ValueType};
use crate::test_::unittests::copies::lib::memory::{
    __construct_at_in_place_index_t, __construct_at_union_element_of_impl_corpus_type,
    __construct_at_union_element_of_impl_corpus_type_tuple_variant_tuple, __construct_at_union_regexp_dfa_edge,
};
use crate::test_::unittests::copies::lib::type_traits::{
    __invoke_alt_alt, __invoke_alt_alt_move, __invoke_alt_alt_move_2, __invoke_alt_ref, __invoke_alt_ref_2,
    __invoke_ast_node,
};
use crate::test_::unittests::copies::lib::utility::IN_PLACE_INDEX;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{
    ArrayType, FunctionType, NumType, RefType, RefTypeKindClosure, StructType, ValType, ValueTypeClosure,
};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::{
    ASTNode, GroupElementByASTTypeClosure, NodeCountClosure,
};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::{BinaryOutputVisitor, IRObject, OutputVisitor};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraitsMonostateUsize {
    pub _empty: u8,
}

impl AccessUnion {
    #[inline]
    pub unsafe fn __get_alt_union(
        __v: *const UnionCopyableAny0CopyableAny,
        p2: in_place_index_t<0>,
    ) -> *const __alt<0, CopyableAny> {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_union_5(
        __v: *const UnionMonostateUsize,
        p2: in_place_index_t<0>,
    ) -> *const __alt<0, monostate> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_union_6(
        __v: *const UnionElementOfImplCorpusTypeTupleVariantTupleListTuple,
        p2: in_place_index_t<0>,
    ) -> *const AltElementOfImplCorpusTypeTupleVariantTupleListTuple {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_union_10(
        __v: *const UnionStructType,
        p2: in_place_index_t<0>,
    ) -> *const __alt<1, StructType> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_union_move(
        __v: *mut UnionMonostateUsize,
        p2: in_place_index_t<0>,
    ) -> *mut __alt<0, monostate> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_1_union(
        __v: *const UnionCopyableAny0CopyableAny,
        p2: in_place_index_t<1>,
    ) -> *const __alt<1, CopyableAny> {
        Self::__get_alt_union_8::<1, CopyableAny, CopyableAny, CopyableAny, UnionCopyableAny2>(
            (*__v).__tail(),
            IN_PLACE_INDEX_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_2_union(
        __v: *const UnionCopyableAny0CopyableAny,
        p2: in_place_index_t<2>,
    ) -> *const __alt<2, CopyableAny> {
        Self::__get_alt_1_union_8::<1, CopyableAny, CopyableAny, CopyableAny, UnionCopyableAny2, 2>(
            (*__v).__tail(),
            IN_PLACE_INDEX_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_3_union(
        __v: *const UnionCopyableAny0CopyableAny,
        p2: in_place_index_t<3>,
    ) -> *const __alt<3, CopyableAny> {
        Self::__get_alt_2_union_6::<1, CopyableAny, CopyableAny, CopyableAny, UnionCopyableAny2, 3>(
            (*__v).__tail(),
            IN_PLACE_INDEX_2,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_1_union_5(
        __v: *const UnionMonostateUsize,
        p2: in_place_index_t<1>,
    ) -> *const __alt<1, usize> {
        Self::__get_alt_union_3::<1, f64, basic_string<i8>, IRObject, UnionF64>(
            &raw const (*__v).__tail,
            IN_PLACE_INDEX_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_2_union_4(
        __v: *const UnionMonostateUsize,
        p2: in_place_index_t<2>,
    ) -> *const __alt<2, f64> {
        Self::__get_alt_1_union_3::<1, f64, basic_string<i8>, IRObject, UnionF64, 2>(
            &raw const (*__v).__tail,
            IN_PLACE_INDEX_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_3_union_3(
        __v: *const UnionMonostateUsize,
        p2: in_place_index_t<3>,
    ) -> *const AltStringBasicString3 {
        Self::__get_alt_2_union_3::<1, f64, basic_string<i8>, IRObject, UnionF64, 3>(
            &raw const (*__v).__tail,
            IN_PLACE_INDEX_2,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_4_union(
        __v: *const UnionMonostateUsize,
        p2: in_place_index_t<4>,
    ) -> *const __alt<4, VectorIRObject> {
        Self::__get_alt_3_union_2::<1, f64, basic_string<i8>, IRObject, UnionF64, 4>(
            &raw const (*__v).__tail,
            IN_PLACE_INDEX_3,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_1_union_6(
        __v: *const UnionElementOfImplCorpusTypeTupleVariantTupleListTuple,
        p2: in_place_index_t<1>,
    ) -> *const AltTupleVariantTupleVariantTupleListTuple {
        Self::__get_alt_union_4::<
            1,
            tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
            TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
            2,
            3,
        >((*__v).__tail(), IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_2_union_5(
        __v: *const UnionElementOfImplCorpusTypeTupleVariantTupleListTuple,
        p2: in_place_index_t<2>,
    ) -> *const __alt<2, TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType> {
        Self::__get_alt_1_union_4::<
            1,
            tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
            TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
            2,
            3,
        >((*__v).__tail(), IN_PLACE_INDEX_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_union_9(
        __v: *const UnionStructType,
        p2: in_place_index_t<1>,
    ) -> *const __alt<2, ArrayType> {
        Self::__get_alt_union_9::<2, ArrayType, 3>((*__v).__tail(), IN_PLACE_INDEX_0)
    }
}

impl AccessBase {
    #[inline]
    pub unsafe fn __get_alt_base_0_4(__v: *const BaseMonostateUsize) -> *const __alt<0, monostate> {
        AccessUnion::__get_alt_union_5(&raw const (*__v).__data, IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_monostate___impl_0(__v: *const ImplMonostateUsize) -> *const __alt<0, monostate> {
        AccessUnion::__get_alt_union_5(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_base_move_0(__v: *mut BaseMonostateUsize) -> *mut __alt<0, monostate> {
        AccessUnion::__get_alt_union_move(&raw mut (*__v).__data, IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_base_1_4(__v: *const BaseMonostateUsize) -> *const __alt<1, usize> {
        AccessUnion::__get_alt_1_union_5(&raw const (*__v).__data, IN_PLACE_INDEX_1)
    }

    #[inline]
    pub unsafe fn __get_alt_monostate___impl_1(__v: *const ImplMonostateUsize) -> *const __alt<1, usize> {
        AccessUnion::__get_alt_1_union_5(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_monostate___traits___assignment_ref_1(
        __v: *mut AssignmentMonostateUsize,
    ) -> *mut __alt<1, usize> {
        AccessUnion::__get_alt_1_5(&raw mut (*__v).base.base.base.base.base.__data, IN_PLACE_INDEX_1)
    }

    #[inline]
    pub unsafe fn __get_alt_base_move_1(__v: *mut BaseMonostateUsize) -> *mut __alt<1, usize> {
        AccessUnion::__get_alt_1_5(&raw mut (*__v).__data, IN_PLACE_INDEX_1)
    }

    #[inline]
    pub unsafe fn __get_alt_monostate___impl_ref_1(__v: *mut ImplMonostateUsize) -> *mut __alt<1, usize> {
        AccessUnion::__get_alt_1_5(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, IN_PLACE_INDEX_1)
    }

    #[inline]
    pub unsafe fn __get_alt_base_2_3(__v: *const BaseMonostateUsize) -> *const __alt<2, f64> {
        AccessUnion::__get_alt_2_union_4(&raw const (*__v).__data, IN_PLACE_INDEX_2)
    }

    #[inline]
    pub unsafe fn __get_alt_monostate___impl_2(__v: *const ImplMonostateUsize) -> *const __alt<2, f64> {
        AccessUnion::__get_alt_2_union_4(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_2,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_monostate___traits___assignment_ref_2(
        __v: *mut AssignmentMonostateUsize,
    ) -> *mut __alt<2, f64> {
        AccessUnion::__get_alt_2_5::<*mut UnionF64>(&raw mut (*__v).base.base.base.base.base.__data, IN_PLACE_INDEX_2)
    }

    #[inline]
    pub unsafe fn __get_alt_base_move_2(__v: *mut BaseMonostateUsize) -> *mut __alt<2, f64> {
        AccessUnion::__get_alt_2_5::<UnionF64>(&raw mut (*__v).__data, IN_PLACE_INDEX_2)
    }

    #[inline]
    pub unsafe fn __get_alt_monostate___impl_ref_2(__v: *mut ImplMonostateUsize) -> *mut __alt<2, f64> {
        AccessUnion::__get_alt_2_5::<*mut UnionF64>(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_2,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_base_3_2(__v: *const BaseMonostateUsize) -> *const AltStringBasicString3 {
        AccessUnion::__get_alt_3_union_3(&raw const (*__v).__data, IN_PLACE_INDEX_3)
    }

    #[inline]
    pub unsafe fn __get_alt_monostate___impl_3(__v: *const ImplMonostateUsize) -> *const AltStringBasicString3 {
        AccessUnion::__get_alt_3_union_3(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_3,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_monostate___traits___assignment_ref_3(
        __v: *mut AssignmentMonostateUsize,
    ) -> *mut AltStringBasicString3 {
        AccessUnion::__get_alt_3_4::<*mut UnionF64>(&raw mut (*__v).base.base.base.base.base.__data, IN_PLACE_INDEX_3)
    }

    #[inline]
    pub unsafe fn __get_alt_monostate___impl_ref_3(__v: *mut ImplMonostateUsize) -> *mut AltStringBasicString3 {
        AccessUnion::__get_alt_3_4::<*mut UnionF64>(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_3,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_base_4(__v: *const BaseMonostateUsize) -> *const __alt<4, VectorIRObject> {
        AccessUnion::__get_alt_4_union(&raw const (*__v).__data, IN_PLACE_INDEX)
    }

    #[inline]
    pub unsafe fn __get_alt_monostate___impl_4(__v: *const ImplMonostateUsize) -> *const __alt<4, VectorIRObject> {
        AccessUnion::__get_alt_4_union(&raw const (*__v).base.base.base.base.base.base.base.base.__data, IN_PLACE_INDEX)
    }

    #[inline]
    pub unsafe fn __get_alt_monostate___traits___assignment_ref_4(
        __v: *mut AssignmentMonostateUsize,
    ) -> *mut __alt<4, VectorIRObject> {
        AccessUnion::__get_alt_4_2::<*mut UnionF64>(&raw mut (*__v).base.base.base.base.base.__data, IN_PLACE_INDEX)
    }

    #[inline]
    pub unsafe fn __get_alt_monostate___impl_ref_4(__v: *mut ImplMonostateUsize) -> *mut __alt<4, VectorIRObject> {
        AccessUnion::__get_alt_4_2::<*mut UnionF64>(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX,
        )
    }
}

impl __variant {
    #[inline]
    pub unsafe fn __get_alt_element_of_impl_corpus_type_variant_0(
        __v: *const VariantElementOfImplCorpusTypeElementOfImplCorpusType,
    ) -> *const __alt<0, ElementOfImplCorpusType> {
        AccessBase::__get_alt_impl_0_4::<
            ElementOfImplCorpusType,
            ElementOfImplCorpusType,
            TupleElementOfImplCorpusTypeU8U8,
            CopyConstructorTriviallyAvailable<
                TraitsElementOfImplCorpusType,
                BaseElementOfImplCorpusTypeElementOfImplCorpusType,
            >,
            UnionElementOfImplCorpusTypeElementOfImplCorpusType,
            0,
        >(&raw const (*__v).__impl)
    }

    #[inline]
    pub unsafe fn __get_alt_tuple_variant_tuple_list_tuple_variant_0(
        __v: *const VariantTupleVariantTupleVariantTupleListTuple,
    ) -> *const AltElementOfImplCorpusTypeTupleVariantTupleListTuple {
        AccessBase::__get_alt_impl_0_4::<
            tuple_2<
                ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
                ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
            >,
            tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
            TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
            __copy_constructor<
                TraitsElementOfImplCorpusTypeTupleVariantTupleListTuple,
                BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
            >,
            UnionElementOfImplCorpusTypeTupleVariantTupleListTuple,
            1,
        >(&raw const (*__v).__impl)
    }

    #[inline]
    pub unsafe fn __get_alt_copyable_any(__v: *mut VariantCopyableAnyListTuple) -> *mut __alt<0, CopyableAny> {
        AccessBase::__get_alt_impl_ref_0_3::<
            CopyableAny,
            tuple<ListCopyableAny>,
            tuple<ListString>,
            UnionCopyableAny0CopyableAnyListTuple,
        >(&raw mut (*__v).__impl)
    }

    #[inline]
    pub unsafe fn __get_alt_function_type_variant_ref(__v: *mut VariantStructType) -> *mut __alt<0, FunctionType> {
        AccessBase::__get_alt_impl_ref_0_3::<FunctionType, StructType, ArrayType, UnionFunctionType>(
            &raw mut (*__v).__impl,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_element_of_impl_corpus_type_variant_1(
        __v: *const VariantElementOfImplCorpusTypeElementOfImplCorpusType,
    ) -> *const __alt<1, usize> {
        AccessBase::__get_alt_impl_1_4::<
            ElementOfImplCorpusType,
            ElementOfImplCorpusType,
            TupleElementOfImplCorpusTypeU8U8,
            CopyConstructorTriviallyAvailable<
                TraitsElementOfImplCorpusType,
                BaseElementOfImplCorpusTypeElementOfImplCorpusType,
            >,
            UnionElementOfImplCorpusTypeElementOfImplCorpusType,
            0,
        >(&raw const (*__v).__impl)
    }

    #[inline]
    pub unsafe fn __get_alt_tuple_variant_tuple_list_tuple_variant_1(
        __v: *const VariantTupleVariantTupleVariantTupleListTuple,
    ) -> *const AltTupleVariantTupleVariantTupleListTuple {
        AccessBase::__get_alt_impl_1_4::<
            tuple_2<
                ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
                ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
            >,
            tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
            TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
            __copy_constructor<
                TraitsElementOfImplCorpusTypeTupleVariantTupleListTuple,
                BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
            >,
            UnionElementOfImplCorpusTypeTupleVariantTupleListTuple,
            1,
        >(&raw const (*__v).__impl)
    }

    #[inline]
    pub unsafe fn __get_alt_element_of_impl_corpus_type_variant_ref_1(
        __v: *mut VariantElementOfImplCorpusTypeElementOfImplCorpusType,
    ) -> *mut __alt<1, usize> {
        AccessBase::__get_alt_ref_1::<
            ImplElementOfImplCorpusTypeElementOfImplCorpusType,
            ElementOfImplCorpusType,
            UnionElementOfImplCorpusTypeElementOfImplCorpusType,
            0,
            ElementOfImplCorpusType,
            TupleElementOfImplCorpusTypeU8U8,
        >(&raw mut (*__v).__impl)
    }

    #[inline]
    pub unsafe fn __get_alt_tuple_variant_tuple_list_tuple_variant_ref_1(
        __v: *mut VariantTupleVariantTupleVariantTupleListTuple,
    ) -> *mut AltTupleVariantTupleVariantTupleListTuple {
        AccessBase::__get_alt_ref_1::<
            ImplElementOfImplCorpusTypeTupleVariantTupleListTuple,
            tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
            UnionElementOfImplCorpusTypeTupleVariantTupleListTuple,
            1,
            tuple_2<
                ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
                ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
            >,
            TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
        >(&raw mut (*__v).__impl)
    }

    #[inline]
    pub unsafe fn __get_alt_element_of_impl_corpus_type_variant_2(
        __v: *const VariantElementOfImplCorpusTypeElementOfImplCorpusType,
    ) -> *const __alt<2, TupleElementOfImplCorpusTypeU8U8> {
        AccessBase::__get_alt_impl_2_3::<
            ElementOfImplCorpusType,
            ElementOfImplCorpusType,
            TupleElementOfImplCorpusTypeU8U8,
            CopyConstructorTriviallyAvailable<
                TraitsElementOfImplCorpusType,
                BaseElementOfImplCorpusTypeElementOfImplCorpusType,
            >,
            UnionElementOfImplCorpusTypeElementOfImplCorpusType,
            0,
        >(&raw const (*__v).__impl)
    }

    #[inline]
    pub unsafe fn __get_alt_tuple_variant_tuple_list_tuple_variant_2(
        __v: *const VariantTupleVariantTupleVariantTupleListTuple,
    ) -> *const __alt<2, TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType> {
        AccessBase::__get_alt_impl_2_3::<
            tuple_2<
                ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
                ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
            >,
            tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
            TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
            __copy_constructor<
                TraitsElementOfImplCorpusTypeTupleVariantTupleListTuple,
                BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
            >,
            UnionElementOfImplCorpusTypeTupleVariantTupleListTuple,
            1,
        >(&raw const (*__v).__impl)
    }

    #[inline]
    pub unsafe fn __get_alt_element_of_impl_corpus_type_variant_ref_2(
        __v: *mut VariantElementOfImplCorpusTypeElementOfImplCorpusType,
    ) -> *mut __alt<2, TupleElementOfImplCorpusTypeU8U8> {
        AccessBase::__get_alt_ref_2::<
            ImplElementOfImplCorpusTypeElementOfImplCorpusType,
            TupleElementOfImplCorpusTypeU8U8,
            UnionElementOfImplCorpusTypeElementOfImplCorpusType,
            0,
            ElementOfImplCorpusType,
            ElementOfImplCorpusType,
        >(&raw mut (*__v).__impl)
    }

    #[inline]
    pub unsafe fn __get_alt_tuple_variant_tuple_list_tuple_variant_ref_2(
        __v: *mut VariantTupleVariantTupleVariantTupleListTuple,
    ) -> *mut __alt<2, TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType> {
        AccessBase::__get_alt_ref_2::<
            ImplElementOfImplCorpusTypeTupleVariantTupleListTuple,
            TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
            UnionElementOfImplCorpusTypeTupleVariantTupleListTuple,
            1,
            tuple_2<
                ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
                ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
            >,
            tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
        >(&raw mut (*__v).__impl)
    }
}

impl __base_dispatcher<0> {
    #[inline]
    pub unsafe fn __dispatch_generic_assign_closure_0_base(
        __f: *mut AssignmentGenericAssignClosureMonostateTraitsCopyAssignment,
        __vs: *mut BaseMonostateRegexpDFAEdge,
        __vs_3: *const BaseMonostateRegexpDFAEdge,
    ) {
        __invoke_move_5::<
            AssignmentGenericAssignClosureMonostateTraitsCopyAssignment,
            *mut __alt<0, monostate>,
            *const __alt<0, monostate>,
            __alt<0, monostate>,
            *const __alt<0, monostate>,
            0,
            0,
            0,
            0,
        >(
            __f,
            AccessBase::__get_alt_0_2::<
                monostate,
                VectorRegexpDFAEdgeAllocator,
                VectorASTNodeAllocator,
                UnionMonostateRegexpDFAEdge,
                *mut UnionMonostateRegexpDFAEdge,
            >(__vs),
            AccessBase::__get_alt_base_0_2::<
                1,
                monostate,
                VectorRegexpDFAEdgeAllocator,
                VectorASTNodeAllocator,
                UnionMonostateRegexpDFAEdge,
            >(__vs_3),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_generic_assign_closure_0_base_move(
        __f: *mut AssignmentGenericAssignClosureMonostateTraitsMoveAssignment,
        __vs: *mut BaseMonostateRegexpDFAEdge,
        __vs_3: *mut BaseMonostateRegexpDFAEdge,
    ) {
        __invoke_move_5::<
            AssignmentGenericAssignClosureMonostateTraitsMoveAssignment,
            *mut __alt<0, monostate>,
            *mut __alt<0, monostate>,
            __alt<0, monostate>,
            __alt<0, monostate>,
            0,
            0,
            0,
            0,
        >(
            __f,
            AccessBase::__get_alt_0_2::<
                monostate,
                VectorRegexpDFAEdgeAllocator,
                VectorASTNodeAllocator,
                UnionMonostateRegexpDFAEdge,
                *mut UnionMonostateRegexpDFAEdge,
            >(__vs),
            AccessBase::__get_alt_0_2::<
                monostate,
                VectorRegexpDFAEdgeAllocator,
                VectorASTNodeAllocator,
                UnionMonostateRegexpDFAEdge,
                UnionMonostateRegexpDFAEdge,
            >(__vs_3),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_generic_assign_closure_0_base_move_2(
        __f: *mut AssignmentGenericAssignClosureFunctionType,
        __vs: *mut BaseFunctionType,
        __vs_3: *mut BaseFunctionType,
    ) {
        __invoke_move_5::<
            AssignmentGenericAssignClosureFunctionType,
            *mut __alt<0, FunctionType>,
            *mut __alt<0, FunctionType>,
            __alt<0, FunctionType>,
            __alt<0, FunctionType>,
            0,
            0,
            0,
            0,
        >(
            __f,
            AccessBase::__get_alt_0_2::<FunctionType, StructType, ArrayType, UnionFunctionType, *mut UnionFunctionType>(
                __vs,
            ),
            AccessBase::__get_alt_0_2::<FunctionType, StructType, ArrayType, UnionFunctionType, UnionFunctionType>(
                __vs_3,
            ),
        );
    }
}

impl __base_dispatcher_2<0> {
    #[inline]
    pub unsafe fn __dispatch_0_base_ref(
        __f: *mut DestroyClosure<TraitsCopyableAnyCopyableAny>,
        __vs: *mut BaseCopyableAnyCopyableAny,
    ) {
        __invoke::<
            DestroyClosure<TraitsCopyableAnyCopyableAny>,
            *mut __alt<0, CopyableAny>,
            __alt<0, CopyableAny>,
            0,
            0,
            (),
        >(
            __f,
            AccessBase::__get_alt_0::<
                CopyableAny,
                CopyableAny,
                CopyableAny,
                CopyableAny,
                UnionCopyableAny0CopyableAny,
                *mut UnionCopyableAny0CopyableAny,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_base_ref_2(
        __f: *mut DestroyClosure<TraitsCopyableAnyCopyableAnyListTuple>,
        __vs: *mut BaseCopyableAnyCopyableAnyListTuple,
    ) {
        __invoke::<
            DestroyClosure<TraitsCopyableAnyCopyableAnyListTuple>,
            *mut __alt<0, CopyableAny>,
            __alt<0, CopyableAny>,
            0,
            0,
            (),
        >(
            __f,
            AccessBase::__get_alt_0_2::<
                CopyableAny,
                tuple<ListCopyableAny>,
                tuple<ListString>,
                UnionCopyableAny0CopyableAnyListTuple,
                *mut UnionCopyableAny0CopyableAnyListTuple,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_base_ref_3(
        __f: *mut DestroyClosure<TraitsElementOfImplCorpusTypeU8>,
        __vs: *mut BaseElementOfImplCorpusTypeI8U8,
    ) {
    }

    #[inline]
    pub unsafe fn __dispatch_0_base_ref_4(
        __f: *mut DestroyClosure<TraitsElementOfImplCorpusTypeU16>,
        __vs: *mut BaseElementOfImplCorpusTypeI8U16,
    ) {
    }

    #[inline]
    pub unsafe fn __dispatch_0_base_ref_6(
        __f: *mut DestroyClosure<TraitsMonostateRegexpDFAEdge>,
        __vs: *mut BaseMonostateRegexpDFAEdge,
    ) {
    }

    #[inline]
    pub unsafe fn __dispatch_0_base_ref_7(
        __f: *mut DestroyClosure<TraitsMonostateUsize>,
        __vs: *mut BaseMonostateUsize,
    ) {
    }

    #[inline]
    pub unsafe fn __dispatch_0_base_ref_8(
        __f: *mut DestroyClosure<TraitsElementOfImplCorpusTypeTupleVariantTupleListTuple>,
        __vs: *mut BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
    ) {
        __invoke_alt_ref(
            __f,
            AccessBase::__get_alt_0_2::<
                tuple_2<
                    ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
                    ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
                >,
                tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
                TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
                UnionElementOfImplCorpusTypeTupleVariantTupleListTuple,
                *mut UnionElementOfImplCorpusTypeTupleVariantTupleListTuple,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_base_ref_9(__f: *mut DestroyClosure<TraitsTuple>, __vs: *mut BaseTuple) {
        __invoke_destroy_closure::<0>(
            __f,
            AccessBase::__get_alt::<
                tuple_2<ListVariant, ElementOfImplCorpusType>,
                tuple_2<ListVariant, ElementOfImplCorpusType>,
                UnionTupleListTupleVariantTupleListTuple0,
                *mut UnionTupleListTupleVariantTupleListTuple0,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_base_ref_24(__f: *mut DestroyClosure<TraitsFunctionType>, __vs: *mut BaseFunctionType) {
        __invoke::<DestroyClosure<TraitsFunctionType>, *mut __alt<0, FunctionType>, __alt<0, FunctionType>, 0, 0, ()>(
            __f,
            AccessBase::__get_alt_0_2::<FunctionType, StructType, ArrayType, UnionFunctionType, *mut UnionFunctionType>(
                __vs,
            ),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_base(
        __f: *mut CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsCopyConstructor,
        __vs: *const BaseCopyableAnyCopyableAny,
    ) {
        __invoke::<
            CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsCopyConstructor,
            *const __alt<0, CopyableAny>,
            *const __alt<0, CopyableAny>,
            0,
            0,
            (),
        >(
            __f,
            AccessBase::__get_alt_base_0::<
                CopyableAny,
                CopyableAny,
                CopyableAny,
                CopyableAny,
                UnionCopyableAny0CopyableAny,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_base_2(
        __f: *mut CtorGenericConstructClosureCopyableAnyList,
        __vs: *const BaseCopyableAnyCopyableAnyListTuple,
    ) {
        __invoke_alt_alt(
            __f,
            AccessBase::__get_alt_base_0_2::<
                1,
                CopyableAny,
                tuple<ListCopyableAny>,
                tuple<ListString>,
                UnionCopyableAny0CopyableAnyListTuple,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_base_3(
        __f: *mut CtorGenericConstructClosureU8,
        __vs: *const BaseElementOfImplCorpusTypeI8U8,
    ) {
        __invoke::<
            CtorGenericConstructClosureU8,
            __alt<0, ElementOfImplCorpusType>,
            *const __alt<0, ElementOfImplCorpusType>,
            0,
            0,
            *const ElementOfImplCorpusType,
        >(
            __f,
            *AccessBase::__get_alt_base_0::<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                VectorWasmType,
                UnionElementOfImplCorpusTypeI8U8,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_base_4(
        __f: *mut CtorGenericConstructClosureU16,
        __vs: *const BaseElementOfImplCorpusTypeI8U16,
    ) {
        __invoke::<
            CtorGenericConstructClosureU16,
            __alt<0, ElementOfImplCorpusType>,
            *const __alt<0, ElementOfImplCorpusType>,
            0,
            0,
            *const ElementOfImplCorpusType,
        >(
            __f,
            *AccessBase::__get_alt_base_0::<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                VectorU16Allocator,
                UnionElementOfImplCorpusTypeI8U16,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_base_5(
        __f: *mut CtorGenericConstructClosureRegexpDFAEdge,
        __vs: *const BaseMonostateRegexpDFAEdge,
    ) {
        __invoke::<
            CtorGenericConstructClosureRegexpDFAEdge,
            __alt<0, monostate>,
            *const __alt<0, monostate>,
            0,
            0,
            *const monostate,
        >(
            __f,
            *AccessBase::__get_alt_base_0_2::<
                1,
                monostate,
                VectorRegexpDFAEdgeAllocator,
                VectorASTNodeAllocator,
                UnionMonostateRegexpDFAEdge,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_base_6(__f: *mut CtorGenericConstructClosureString, __vs: *const BaseMonostateUsize) {
        __invoke::<
            CtorGenericConstructClosureString,
            __alt<0, monostate>,
            *const __alt<0, monostate>,
            0,
            0,
            *const monostate,
        >(__f, *AccessBase::__get_alt_base_0_4(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_0_base_7(
        __f: *mut CtorGenericConstructClosureElementOfImplCorpusTypeTupleVariantTupleList,
        __vs: *const BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
    ) {
        __invoke::<
            CtorGenericConstructClosureElementOfImplCorpusTypeTupleVariantTupleList,
            *const AltElementOfImplCorpusTypeTupleVariantTupleListTuple,
            *const AltElementOfImplCorpusTypeTupleVariantTupleListTuple,
            0,
            0,
            (),
        >(
            __f,
            AccessBase::__get_alt_base_0_2::<
                1,
                tuple_2<
                    ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
                    ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
                >,
                tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
                TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
                UnionElementOfImplCorpusTypeTupleVariantTupleListTuple,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_base_8(
        __f: *mut CtorGenericConstructClosureElementOfImplCorpusType,
        __vs: *const BaseTuple,
    ) {
        __invoke::<
            CtorGenericConstructClosureElementOfImplCorpusType,
            *const AltTupleListTupleVariantTupleListTuple0,
            *const AltTupleListTupleVariantTupleListTuple0,
            0,
            0,
            (),
        >(
            __f,
            AccessBase::__get_alt_base_0_3::<
                tuple_2<ListVariant, ElementOfImplCorpusType>,
                tuple_2<ListVariant, ElementOfImplCorpusType>,
                UnionTupleListTupleVariantTupleListTuple0,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_base_9(
        __f: *mut CtorGenericConstructClosureFunctionType,
        __vs: *const BaseFunctionType,
    ) {
        __invoke::<
            CtorGenericConstructClosureFunctionType,
            *const __alt<0, FunctionType>,
            *const __alt<0, FunctionType>,
            0,
            0,
            (),
        >(
            __f, AccessBase::__get_alt_base_0_2::<1, FunctionType, StructType, ArrayType, UnionFunctionType>(__vs)
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_base_move(
        __f: *mut CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsMoveConstructor,
        __vs: *mut BaseCopyableAnyCopyableAny,
    ) {
        __invoke::<
            CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsMoveConstructor,
            *mut __alt<0, CopyableAny>,
            __alt<0, CopyableAny>,
            0,
            0,
            (),
        >(
            __f,
            AccessBase::__get_alt_0::<
                CopyableAny,
                CopyableAny,
                CopyableAny,
                CopyableAny,
                UnionCopyableAny0CopyableAny,
                UnionCopyableAny0CopyableAny,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_base_move_2(
        __f: *mut CtorGenericConstructClosureCopyableAnyListTuple,
        __vs: *mut BaseCopyableAnyCopyableAnyListTuple,
    ) {
        __invoke::<
            CtorGenericConstructClosureCopyableAnyListTuple,
            *mut __alt<0, CopyableAny>,
            __alt<0, CopyableAny>,
            0,
            0,
            (),
        >(
            __f,
            AccessBase::__get_alt_0_2::<
                CopyableAny,
                tuple<ListCopyableAny>,
                tuple<ListString>,
                UnionCopyableAny0CopyableAnyListTuple,
                UnionCopyableAny0CopyableAnyListTuple,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_base_move_3(
        __f: *mut CtorGenericConstructClosureI8U8,
        __vs: *mut BaseElementOfImplCorpusTypeI8U8,
    ) {
        __invoke::<
            CtorGenericConstructClosureI8U8,
            __alt<0, ElementOfImplCorpusType>,
            __alt<0, ElementOfImplCorpusType>,
            0,
            0,
            ElementOfImplCorpusType,
        >(
            __f,
            *AccessBase::__get_alt_0::<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                VectorWasmType,
                UnionElementOfImplCorpusTypeI8U8,
                UnionElementOfImplCorpusTypeI8U8,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_base_move_4(
        __f: *mut CtorGenericConstructClosureI8U16,
        __vs: *mut BaseElementOfImplCorpusTypeI8U16,
    ) {
        __invoke::<
            CtorGenericConstructClosureI8U16,
            __alt<0, ElementOfImplCorpusType>,
            __alt<0, ElementOfImplCorpusType>,
            0,
            0,
            ElementOfImplCorpusType,
        >(
            __f,
            *AccessBase::__get_alt_0::<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                VectorU16Allocator,
                UnionElementOfImplCorpusTypeI8U16,
                UnionElementOfImplCorpusTypeI8U16,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_base_move_5(
        __f: *mut CtorGenericConstructClosureRegexpDFAEdgeVector,
        __vs: *mut BaseMonostateRegexpDFAEdge,
    ) {
        __invoke::<
            CtorGenericConstructClosureRegexpDFAEdgeVector,
            __alt<0, monostate>,
            __alt<0, monostate>,
            0,
            0,
            monostate,
        >(
            __f,
            *AccessBase::__get_alt_0_2::<
                monostate,
                VectorRegexpDFAEdgeAllocator,
                VectorASTNodeAllocator,
                UnionMonostateRegexpDFAEdge,
                UnionMonostateRegexpDFAEdge,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_base_move_6(__f: *mut CtorGenericConstructClosureUsize, __vs: *mut BaseMonostateUsize) {
        __invoke::<CtorGenericConstructClosureUsize, __alt<0, monostate>, __alt<0, monostate>, 0, 0, monostate>(
            __f,
            *AccessBase::__get_alt_base_move_0(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_base_move_7(
        __f: *mut CtorGenericConstructClosureTupleVariantTupleVariantTupleListTuple,
        __vs: *mut BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
    ) {
        __invoke_alt_alt_move(
            __f,
            AccessBase::__get_alt_0_2::<
                tuple_2<
                    ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
                    ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
                >,
                tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
                TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
                UnionElementOfImplCorpusTypeTupleVariantTupleListTuple,
                UnionElementOfImplCorpusTypeTupleVariantTupleListTuple,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_base_move_8(
        __f: *mut CtorGenericConstructClosureTupleListTupleVariantTupleListTuple,
        __vs: *mut BaseTuple,
    ) {
        __invoke::<
            CtorGenericConstructClosureTupleListTupleVariantTupleListTuple,
            *mut AltTupleListTupleVariantTupleListTuple0,
            AltTupleListTupleVariantTupleListTuple0,
            0,
            0,
            (),
        >(
            __f,
            AccessBase::__get_alt::<
                tuple_2<ListVariant, ElementOfImplCorpusType>,
                tuple_2<ListVariant, ElementOfImplCorpusType>,
                UnionTupleListTupleVariantTupleListTuple0,
                UnionTupleListTupleVariantTupleListTuple0,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_base_move_9(
        __f: *mut CtorGenericConstructClosureStructType,
        __vs: *mut BaseFunctionType,
    ) {
        __invoke::<CtorGenericConstructClosureStructType, *mut __alt<0, FunctionType>, __alt<0, FunctionType>, 0, 0, ()>(
            __f,
            AccessBase::__get_alt_0_2::<FunctionType, StructType, ArrayType, UnionFunctionType, UnionFunctionType>(
                __vs,
            ),
        );
    }
}

impl __base_dispatcher<1> {
    #[inline]
    pub unsafe fn __dispatch_generic_assign_closure_1_base(
        __f: *mut AssignmentGenericAssignClosureMonostateTraitsCopyAssignment,
        __vs: *mut BaseMonostateRegexpDFAEdge,
        __vs_3: *const BaseMonostateRegexpDFAEdge,
    ) {
        __invoke_move_5::<
            AssignmentGenericAssignClosureMonostateTraitsCopyAssignment,
            *mut __alt<1, VectorRegexpDFAEdgeAllocator>,
            *const __alt<1, VectorRegexpDFAEdgeAllocator>,
            __alt<1, VectorRegexpDFAEdgeAllocator>,
            *const __alt<1, VectorRegexpDFAEdgeAllocator>,
            0,
            0,
            0,
            0,
        >(
            __f,
            AccessBase::__get_alt_1_2::<
                monostate,
                VectorRegexpDFAEdgeAllocator,
                VectorASTNodeAllocator,
                UnionMonostateRegexpDFAEdge,
                *mut UnionMonostateRegexpDFAEdge,
                (),
            >(__vs),
            AccessBase::__get_alt_base_1_2::<
                1,
                monostate,
                VectorRegexpDFAEdgeAllocator,
                VectorASTNodeAllocator,
                UnionMonostateRegexpDFAEdge,
            >(__vs_3),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_generic_assign_closure_1_base_move(
        __f: *mut AssignmentGenericAssignClosureMonostateTraitsMoveAssignment,
        __vs: *mut BaseMonostateRegexpDFAEdge,
        __vs_3: *mut BaseMonostateRegexpDFAEdge,
    ) {
        __invoke_move_5::<
            AssignmentGenericAssignClosureMonostateTraitsMoveAssignment,
            *mut __alt<1, VectorRegexpDFAEdgeAllocator>,
            *mut __alt<1, VectorRegexpDFAEdgeAllocator>,
            __alt<1, VectorRegexpDFAEdgeAllocator>,
            __alt<1, VectorRegexpDFAEdgeAllocator>,
            0,
            0,
            0,
            0,
        >(
            __f,
            AccessBase::__get_alt_1_2::<
                monostate,
                VectorRegexpDFAEdgeAllocator,
                VectorASTNodeAllocator,
                UnionMonostateRegexpDFAEdge,
                *mut UnionMonostateRegexpDFAEdge,
                (),
            >(__vs),
            AccessBase::__get_alt_1_2::<
                monostate,
                VectorRegexpDFAEdgeAllocator,
                VectorASTNodeAllocator,
                UnionMonostateRegexpDFAEdge,
                UnionMonostateRegexpDFAEdge,
                (),
            >(__vs_3),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_generic_assign_closure_1_base_move_2(
        __f: *mut AssignmentGenericAssignClosureFunctionType,
        __vs: *mut BaseFunctionType,
        __vs_3: *mut BaseFunctionType,
    ) {
        __invoke_move_5::<
            AssignmentGenericAssignClosureFunctionType,
            *mut __alt<1, StructType>,
            *mut __alt<1, StructType>,
            __alt<1, StructType>,
            __alt<1, StructType>,
            0,
            0,
            0,
            0,
        >(
            __f,
            AccessBase::__get_alt_1_2::<
                FunctionType,
                StructType,
                ArrayType,
                UnionFunctionType,
                *mut UnionFunctionType,
                *mut UnionStructType,
            >(__vs),
            AccessBase::__get_alt_1_2::<
                FunctionType,
                StructType,
                ArrayType,
                UnionFunctionType,
                UnionFunctionType,
                UnionStructType,
            >(__vs_3),
        );
    }
}

impl __base_dispatcher_2<1> {
    #[inline]
    pub unsafe fn __dispatch_1_base_ref(
        __f: *mut DestroyClosure<TraitsCopyableAnyCopyableAny>,
        __vs: *mut BaseCopyableAnyCopyableAny,
    ) {
        __invoke::<
            DestroyClosure<TraitsCopyableAnyCopyableAny>,
            *mut __alt<1, CopyableAny>,
            __alt<1, CopyableAny>,
            0,
            0,
            (),
        >(
            __f,
            AccessBase::__get_alt_1::<
                CopyableAny,
                CopyableAny,
                CopyableAny,
                CopyableAny,
                UnionCopyableAny0CopyableAny,
                *mut UnionCopyableAny0CopyableAny,
                (),
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_1_base_ref_2(
        __f: *mut DestroyClosure<TraitsCopyableAnyCopyableAnyListTuple>,
        __vs: *mut BaseCopyableAnyCopyableAnyListTuple,
    ) {
        __invoke::<DestroyClosure<TraitsCopyableAnyCopyableAnyListTuple>, *mut AltCopyableAny, AltCopyableAny, 0, 0, ()>(
            __f,
            AccessBase::__get_alt_1_2::<
                CopyableAny,
                tuple<ListCopyableAny>,
                tuple<ListString>,
                UnionCopyableAny0CopyableAnyListTuple,
                *mut UnionCopyableAny0CopyableAnyListTuple,
                (),
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_1_base_ref_3(
        __f: *mut DestroyClosure<TraitsElementOfImplCorpusTypeU8>,
        __vs: *mut BaseElementOfImplCorpusTypeI8U8,
    ) {
        __invoke_destroy_closure_3::<u8, 1, VariantElementOfImplCorpusTypeI8>(
            __f,
            AccessBase::__get_alt_1::<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                VectorWasmType,
                UnionElementOfImplCorpusTypeI8U8,
                *mut UnionElementOfImplCorpusTypeI8U8,
                *mut UnionI8VariantTupleListU8,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_1_base_ref_4(
        __f: *mut DestroyClosure<TraitsElementOfImplCorpusTypeU16>,
        __vs: *mut BaseElementOfImplCorpusTypeI8U16,
    ) {
        __invoke_destroy_closure_3::<u16, 1, VariantElementOfImplCorpusTypeI8>(
            __f,
            AccessBase::__get_alt_1::<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                VectorU16Allocator,
                UnionElementOfImplCorpusTypeI8U16,
                *mut UnionElementOfImplCorpusTypeI8U16,
                *mut UnionI8VariantTupleListU16,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_1_base_ref_6(
        __f: *mut DestroyClosure<TraitsMonostateRegexpDFAEdge>,
        __vs: *mut BaseMonostateRegexpDFAEdge,
    ) {
        __invoke::<
            DestroyClosure<TraitsMonostateRegexpDFAEdge>,
            *mut __alt<1, VectorRegexpDFAEdgeAllocator>,
            __alt<1, VectorRegexpDFAEdgeAllocator>,
            0,
            0,
            (),
        >(
            __f,
            AccessBase::__get_alt_1_2::<
                monostate,
                VectorRegexpDFAEdgeAllocator,
                VectorASTNodeAllocator,
                UnionMonostateRegexpDFAEdge,
                *mut UnionMonostateRegexpDFAEdge,
                (),
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_1_base_ref_7(
        __f: *mut DestroyClosure<TraitsMonostateUsize>,
        __vs: *mut BaseMonostateUsize,
    ) {
    }

    #[inline]
    pub unsafe fn __dispatch_1_base_ref_8(
        __f: *mut DestroyClosure<TraitsElementOfImplCorpusTypeTupleVariantTupleListTuple>,
        __vs: *mut BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
    ) {
        __invoke_alt_ref_2(
            __f,
            AccessBase::__get_alt_1_2::<
                tuple_2<
                    ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
                    ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
                >,
                tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
                TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
                UnionElementOfImplCorpusTypeTupleVariantTupleListTuple,
                *mut UnionElementOfImplCorpusTypeTupleVariantTupleListTuple,
                (),
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_1_base_ref_9(__f: *mut DestroyClosure<TraitsTuple>, __vs: *mut BaseTuple) {
        __invoke_destroy_closure::<1>(
            __f,
            AccessBase::__get_alt_1_3::<
                tuple_2<ListVariant, ElementOfImplCorpusType>,
                tuple_2<ListVariant, ElementOfImplCorpusType>,
                UnionTupleListTupleVariantTupleListTuple0,
                *mut UnionTupleListTupleVariantTupleListTuple0,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_1_base_ref_24(__f: *mut DestroyClosure<TraitsFunctionType>, __vs: *mut BaseFunctionType) {
        __invoke::<DestroyClosure<TraitsFunctionType>, *mut __alt<1, StructType>, __alt<1, StructType>, 0, 0, ()>(
            __f,
            AccessBase::__get_alt_1_2::<
                FunctionType,
                StructType,
                ArrayType,
                UnionFunctionType,
                *mut UnionFunctionType,
                *mut UnionStructType,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_1_base(
        __f: *mut CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsCopyConstructor,
        __vs: *const BaseCopyableAnyCopyableAny,
    ) {
        __invoke::<
            CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsCopyConstructor,
            *const __alt<1, CopyableAny>,
            *const __alt<1, CopyableAny>,
            0,
            0,
            (),
        >(
            __f,
            AccessBase::__get_alt_base_1::<
                CopyableAny,
                CopyableAny,
                CopyableAny,
                CopyableAny,
                UnionCopyableAny0CopyableAny,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_1_base_2(
        __f: *mut CtorGenericConstructClosureCopyableAnyList,
        __vs: *const BaseCopyableAnyCopyableAnyListTuple,
    ) {
        __invoke::<CtorGenericConstructClosureCopyableAnyList, *const AltCopyableAny, *const AltCopyableAny, 0, 0, ()>(
            __f,
            AccessBase::__get_alt_base_1_2::<
                1,
                CopyableAny,
                tuple<ListCopyableAny>,
                tuple<ListString>,
                UnionCopyableAny0CopyableAnyListTuple,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_1_base_3(
        __f: *mut CtorGenericConstructClosureU8,
        __vs: *const BaseElementOfImplCorpusTypeI8U8,
    ) {
        __invoke::<
            CtorGenericConstructClosureU8,
            *const __alt<1, ListI8VariantTupleAllocator>,
            *const __alt<1, ListI8VariantTupleAllocator>,
            0,
            0,
            (),
        >(
            __f,
            AccessBase::__get_alt_base_1::<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                VectorWasmType,
                UnionElementOfImplCorpusTypeI8U8,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_1_base_4(
        __f: *mut CtorGenericConstructClosureU16,
        __vs: *const BaseElementOfImplCorpusTypeI8U16,
    ) {
        __invoke::<
            CtorGenericConstructClosureU16,
            *const __alt<1, ListI8VariantTupleAllocator>,
            *const __alt<1, ListI8VariantTupleAllocator>,
            0,
            0,
            (),
        >(
            __f,
            AccessBase::__get_alt_base_1::<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                VectorU16Allocator,
                UnionElementOfImplCorpusTypeI8U16,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_1_base_5(
        __f: *mut CtorGenericConstructClosureRegexpDFAEdge,
        __vs: *const BaseMonostateRegexpDFAEdge,
    ) {
        __invoke::<
            CtorGenericConstructClosureRegexpDFAEdge,
            *const __alt<1, VectorRegexpDFAEdgeAllocator>,
            *const __alt<1, VectorRegexpDFAEdgeAllocator>,
            0,
            0,
            (),
        >(
            __f,
            AccessBase::__get_alt_base_1_2::<
                1,
                monostate,
                VectorRegexpDFAEdgeAllocator,
                VectorASTNodeAllocator,
                UnionMonostateRegexpDFAEdge,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_1_base_6(__f: *mut CtorGenericConstructClosureString, __vs: *const BaseMonostateUsize) {
        __invoke::<CtorGenericConstructClosureString, __alt<1, usize>, *const __alt<1, usize>, 0, 0, *const usize>(
            __f,
            *AccessBase::__get_alt_base_1_4(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_1_base_7(
        __f: *mut CtorGenericConstructClosureElementOfImplCorpusTypeTupleVariantTupleList,
        __vs: *const BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
    ) {
        __invoke::<
            CtorGenericConstructClosureElementOfImplCorpusTypeTupleVariantTupleList,
            *const AltTupleVariantTupleVariantTupleListTuple,
            *const AltTupleVariantTupleVariantTupleListTuple,
            0,
            0,
            (),
        >(
            __f,
            AccessBase::__get_alt_base_1_2::<
                1,
                tuple_2<
                    ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
                    ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
                >,
                tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
                TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
                UnionElementOfImplCorpusTypeTupleVariantTupleListTuple,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_1_base_8(
        __f: *mut CtorGenericConstructClosureElementOfImplCorpusType,
        __vs: *const BaseTuple,
    ) {
        __invoke::<
            CtorGenericConstructClosureElementOfImplCorpusType,
            *const AltTupleListTupleVariantTupleListTuple1,
            *const AltTupleListTupleVariantTupleListTuple1,
            0,
            0,
            (),
        >(
            __f,
            AccessBase::__get_alt_base_1_3::<
                tuple_2<ListVariant, ElementOfImplCorpusType>,
                tuple_2<ListVariant, ElementOfImplCorpusType>,
                UnionTupleListTupleVariantTupleListTuple0,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_1_base_9(
        __f: *mut CtorGenericConstructClosureFunctionType,
        __vs: *const BaseFunctionType,
    ) {
        __invoke::<
            CtorGenericConstructClosureFunctionType,
            *const __alt<1, StructType>,
            *const __alt<1, StructType>,
            0,
            0,
            (),
        >(
            __f, AccessBase::__get_alt_base_1_2::<1, FunctionType, StructType, ArrayType, UnionFunctionType>(__vs)
        );
    }

    #[inline]
    pub unsafe fn __dispatch_1_base_move(
        __f: *mut CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsMoveConstructor,
        __vs: *mut BaseCopyableAnyCopyableAny,
    ) {
        __invoke::<
            CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsMoveConstructor,
            *mut __alt<1, CopyableAny>,
            __alt<1, CopyableAny>,
            0,
            0,
            (),
        >(
            __f,
            AccessBase::__get_alt_1::<
                CopyableAny,
                CopyableAny,
                CopyableAny,
                CopyableAny,
                UnionCopyableAny0CopyableAny,
                UnionCopyableAny0CopyableAny,
                (),
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_1_base_move_2(
        __f: *mut CtorGenericConstructClosureCopyableAnyListTuple,
        __vs: *mut BaseCopyableAnyCopyableAnyListTuple,
    ) {
        __invoke::<CtorGenericConstructClosureCopyableAnyListTuple, *mut AltCopyableAny, AltCopyableAny, 0, 0, ()>(
            __f,
            AccessBase::__get_alt_1_2::<
                CopyableAny,
                tuple<ListCopyableAny>,
                tuple<ListString>,
                UnionCopyableAny0CopyableAnyListTuple,
                UnionCopyableAny0CopyableAnyListTuple,
                (),
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_1_base_move_3(
        __f: *mut CtorGenericConstructClosureI8U8,
        __vs: *mut BaseElementOfImplCorpusTypeI8U8,
    ) {
        __invoke::<
            CtorGenericConstructClosureI8U8,
            *mut __alt<1, ListI8VariantTupleAllocator>,
            __alt<1, ListI8VariantTupleAllocator>,
            0,
            0,
            (),
        >(
            __f,
            AccessBase::__get_alt_1::<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                VectorWasmType,
                UnionElementOfImplCorpusTypeI8U8,
                UnionElementOfImplCorpusTypeI8U8,
                UnionI8VariantTupleListU8,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_1_base_move_4(
        __f: *mut CtorGenericConstructClosureI8U16,
        __vs: *mut BaseElementOfImplCorpusTypeI8U16,
    ) {
        __invoke::<
            CtorGenericConstructClosureI8U16,
            *mut __alt<1, ListI8VariantTupleAllocator>,
            __alt<1, ListI8VariantTupleAllocator>,
            0,
            0,
            (),
        >(
            __f,
            AccessBase::__get_alt_1::<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                VectorU16Allocator,
                UnionElementOfImplCorpusTypeI8U16,
                UnionElementOfImplCorpusTypeI8U16,
                UnionI8VariantTupleListU16,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_1_base_move_5(
        __f: *mut CtorGenericConstructClosureRegexpDFAEdgeVector,
        __vs: *mut BaseMonostateRegexpDFAEdge,
    ) {
        __invoke_generic_construct_closure_alt_move::<
            monostate,
            VectorRegexpDFAEdgeAllocator,
            VectorASTNodeAllocator,
            UnionMonostateRegexpDFAEdge,
        >(
            __f,
            AccessBase::__get_alt_1_2::<
                monostate,
                VectorRegexpDFAEdgeAllocator,
                VectorASTNodeAllocator,
                UnionMonostateRegexpDFAEdge,
                UnionMonostateRegexpDFAEdge,
                (),
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_1_base_move_6(__f: *mut CtorGenericConstructClosureUsize, __vs: *mut BaseMonostateUsize) {
        __invoke::<CtorGenericConstructClosureUsize, __alt<1, usize>, __alt<1, usize>, 0, 0, usize>(
            __f,
            *AccessBase::__get_alt_base_move_1(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_1_base_move_7(
        __f: *mut CtorGenericConstructClosureTupleVariantTupleVariantTupleListTuple,
        __vs: *mut BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
    ) {
        __invoke::<
            CtorGenericConstructClosureTupleVariantTupleVariantTupleListTuple,
            *mut AltTupleVariantTupleVariantTupleListTuple,
            AltTupleVariantTupleVariantTupleListTuple,
            0,
            0,
            (),
        >(
            __f,
            AccessBase::__get_alt_1_2::<
                tuple_2<
                    ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
                    ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
                >,
                tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
                TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
                UnionElementOfImplCorpusTypeTupleVariantTupleListTuple,
                UnionElementOfImplCorpusTypeTupleVariantTupleListTuple,
                (),
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_1_base_move_8(
        __f: *mut CtorGenericConstructClosureTupleListTupleVariantTupleListTuple,
        __vs: *mut BaseTuple,
    ) {
        __invoke::<
            CtorGenericConstructClosureTupleListTupleVariantTupleListTuple,
            *mut AltTupleListTupleVariantTupleListTuple1,
            AltTupleListTupleVariantTupleListTuple1,
            0,
            0,
            (),
        >(
            __f,
            AccessBase::__get_alt_1_3::<
                tuple_2<ListVariant, ElementOfImplCorpusType>,
                tuple_2<ListVariant, ElementOfImplCorpusType>,
                UnionTupleListTupleVariantTupleListTuple0,
                UnionTupleListTupleVariantTupleListTuple0,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_1_base_move_9(
        __f: *mut CtorGenericConstructClosureStructType,
        __vs: *mut BaseFunctionType,
    ) {
        __invoke_generic_construct_closure_alt_move::<FunctionType, StructType, ArrayType, UnionFunctionType>(
            __f,
            AccessBase::__get_alt_1_2::<
                FunctionType,
                StructType,
                ArrayType,
                UnionFunctionType,
                UnionFunctionType,
                UnionStructType,
            >(__vs),
        );
    }
}

impl __base_dispatcher<2> {
    #[inline]
    pub unsafe fn __dispatch_generic_assign_closure_2_base(
        __f: *mut AssignmentGenericAssignClosureMonostateTraitsCopyAssignment,
        __vs: *mut BaseMonostateRegexpDFAEdge,
        __vs_3: *const BaseMonostateRegexpDFAEdge,
    ) {
        __invoke_move_5::<
            AssignmentGenericAssignClosureMonostateTraitsCopyAssignment,
            *mut __alt<2, VectorASTNodeAllocator>,
            *const __alt<2, VectorASTNodeAllocator>,
            __alt<2, VectorASTNodeAllocator>,
            *const __alt<2, VectorASTNodeAllocator>,
            0,
            0,
            0,
            0,
        >(
            __f,
            AccessBase::__get_alt_2_2::<
                monostate,
                VectorRegexpDFAEdgeAllocator,
                VectorASTNodeAllocator,
                UnionMonostateRegexpDFAEdge,
                *mut UnionMonostateRegexpDFAEdge,
                (),
            >(__vs),
            AccessBase::__get_alt_base_2_2::<
                1,
                monostate,
                VectorRegexpDFAEdgeAllocator,
                VectorASTNodeAllocator,
                UnionMonostateRegexpDFAEdge,
            >(__vs_3),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_generic_assign_closure_2_base_move(
        __f: *mut AssignmentGenericAssignClosureMonostateTraitsMoveAssignment,
        __vs: *mut BaseMonostateRegexpDFAEdge,
        __vs_3: *mut BaseMonostateRegexpDFAEdge,
    ) {
        __invoke_move_5::<
            AssignmentGenericAssignClosureMonostateTraitsMoveAssignment,
            *mut __alt<2, VectorASTNodeAllocator>,
            *mut __alt<2, VectorASTNodeAllocator>,
            __alt<2, VectorASTNodeAllocator>,
            __alt<2, VectorASTNodeAllocator>,
            0,
            0,
            0,
            0,
        >(
            __f,
            AccessBase::__get_alt_2_2::<
                monostate,
                VectorRegexpDFAEdgeAllocator,
                VectorASTNodeAllocator,
                UnionMonostateRegexpDFAEdge,
                *mut UnionMonostateRegexpDFAEdge,
                (),
            >(__vs),
            AccessBase::__get_alt_2_2::<
                monostate,
                VectorRegexpDFAEdgeAllocator,
                VectorASTNodeAllocator,
                UnionMonostateRegexpDFAEdge,
                UnionMonostateRegexpDFAEdge,
                (),
            >(__vs_3),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_generic_assign_closure_2_base_move_2(
        __f: *mut AssignmentGenericAssignClosureFunctionType,
        __vs: *mut BaseFunctionType,
        __vs_3: *mut BaseFunctionType,
    ) {
        __invoke_move_5::<
            AssignmentGenericAssignClosureFunctionType,
            *mut __alt<2, ArrayType>,
            *mut __alt<2, ArrayType>,
            __alt<2, ArrayType>,
            __alt<2, ArrayType>,
            0,
            0,
            0,
            0,
        >(
            __f,
            AccessBase::__get_alt_2_2::<
                FunctionType,
                StructType,
                ArrayType,
                UnionFunctionType,
                *mut UnionFunctionType,
                *mut UnionStructType,
            >(__vs),
            AccessBase::__get_alt_2_2::<
                FunctionType,
                StructType,
                ArrayType,
                UnionFunctionType,
                UnionFunctionType,
                UnionStructType,
            >(__vs_3),
        );
    }
}

impl __base_dispatcher_2<2> {
    #[inline]
    pub unsafe fn __dispatch_2_base_ref(
        __f: *mut DestroyClosure<TraitsCopyableAnyCopyableAny>,
        __vs: *mut BaseCopyableAnyCopyableAny,
    ) {
        __invoke::<
            DestroyClosure<TraitsCopyableAnyCopyableAny>,
            *mut __alt<2, CopyableAny>,
            __alt<2, CopyableAny>,
            0,
            0,
            (),
        >(
            __f,
            AccessBase::__get_alt_2::<
                CopyableAny,
                CopyableAny,
                CopyableAny,
                CopyableAny,
                UnionCopyableAny0CopyableAny,
                *mut UnionCopyableAny0CopyableAny,
                *mut UnionCopyableAny2,
                (),
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_2_base_ref_2(
        __f: *mut DestroyClosure<TraitsCopyableAnyCopyableAnyListTuple>,
        __vs: *mut BaseCopyableAnyCopyableAnyListTuple,
    ) {
        __invoke::<
            DestroyClosure<TraitsCopyableAnyCopyableAnyListTuple>,
            *mut AltStringTupleListTuple,
            AltStringTupleListTuple,
            0,
            0,
            (),
        >(
            __f,
            AccessBase::__get_alt_2_2::<
                CopyableAny,
                tuple<ListCopyableAny>,
                tuple<ListString>,
                UnionCopyableAny0CopyableAnyListTuple,
                *mut UnionCopyableAny0CopyableAnyListTuple,
                (),
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_2_base_ref_3(
        __f: *mut DestroyClosure<TraitsElementOfImplCorpusTypeU8>,
        __vs: *mut BaseElementOfImplCorpusTypeI8U8,
    ) {
        __invoke_destroy_closure_3::<u8, 2, i8>(
            __f,
            AccessBase::__get_alt_2::<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                VectorWasmType,
                UnionElementOfImplCorpusTypeI8U8,
                *mut UnionElementOfImplCorpusTypeI8U8,
                *mut UnionI8VariantTupleListU8,
                *mut UnionI8TupleListU8,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_2_base_ref_4(
        __f: *mut DestroyClosure<TraitsElementOfImplCorpusTypeU16>,
        __vs: *mut BaseElementOfImplCorpusTypeI8U16,
    ) {
        __invoke_destroy_closure_3::<u16, 2, i8>(
            __f,
            AccessBase::__get_alt_2::<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                VectorU16Allocator,
                UnionElementOfImplCorpusTypeI8U16,
                *mut UnionElementOfImplCorpusTypeI8U16,
                *mut UnionI8VariantTupleListU16,
                *mut UnionI8TupleListU16,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_2_base_ref_5(
        __f: *mut DestroyClosure<TraitsMonostateRegexpDFAEdge>,
        __vs: *mut BaseMonostateRegexpDFAEdge,
    ) {
        __invoke_destroy_closure_4::<TraitsMonostateRegexpDFAEdge, 2, ASTNode>(
            __f,
            AccessBase::__get_alt_2_2::<
                monostate,
                VectorRegexpDFAEdgeAllocator,
                VectorASTNodeAllocator,
                UnionMonostateRegexpDFAEdge,
                *mut UnionMonostateRegexpDFAEdge,
                (),
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_2_base_ref_6(
        __f: *mut DestroyClosure<TraitsMonostateUsize>,
        __vs: *mut BaseMonostateUsize,
    ) {
    }

    #[inline]
    pub unsafe fn __dispatch_2_base_ref_7(
        __f: *mut DestroyClosure<TraitsElementOfImplCorpusTypeTupleVariantTupleListTuple>,
        __vs: *mut BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
    ) {
    }

    #[inline]
    pub unsafe fn __dispatch_2_base_ref_8(__f: *mut DestroyClosure<TraitsFunctionType>, __vs: *mut BaseFunctionType) {}

    #[inline]
    pub unsafe fn __dispatch_2_base(
        __f: *mut CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsCopyConstructor,
        __vs: *const BaseCopyableAnyCopyableAny,
    ) {
        __invoke::<
            CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsCopyConstructor,
            *const __alt<2, CopyableAny>,
            *const __alt<2, CopyableAny>,
            0,
            0,
            (),
        >(
            __f,
            AccessBase::__get_alt_base_2::<
                CopyableAny,
                CopyableAny,
                CopyableAny,
                CopyableAny,
                UnionCopyableAny0CopyableAny,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_2_base_2(
        __f: *mut CtorGenericConstructClosureCopyableAnyList,
        __vs: *const BaseCopyableAnyCopyableAnyListTuple,
    ) {
        __invoke::<
            CtorGenericConstructClosureCopyableAnyList,
            *const AltStringTupleListTuple,
            *const AltStringTupleListTuple,
            0,
            0,
            (),
        >(
            __f,
            AccessBase::__get_alt_base_2_2::<
                1,
                CopyableAny,
                tuple<ListCopyableAny>,
                tuple<ListString>,
                UnionCopyableAny0CopyableAnyListTuple,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_2_base_3(
        __f: *mut CtorGenericConstructClosureU8,
        __vs: *const BaseElementOfImplCorpusTypeI8U8,
    ) {
        __invoke::<
            CtorGenericConstructClosureU8,
            *const __alt<2, ListI8TupleAllocator>,
            *const __alt<2, ListI8TupleAllocator>,
            0,
            0,
            (),
        >(
            __f,
            AccessBase::__get_alt_base_2::<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                VectorWasmType,
                UnionElementOfImplCorpusTypeI8U8,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_2_base_4(
        __f: *mut CtorGenericConstructClosureU16,
        __vs: *const BaseElementOfImplCorpusTypeI8U16,
    ) {
        __invoke::<
            CtorGenericConstructClosureU16,
            *const __alt<2, ListI8TupleAllocator>,
            *const __alt<2, ListI8TupleAllocator>,
            0,
            0,
            (),
        >(
            __f,
            AccessBase::__get_alt_base_2::<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                VectorU16Allocator,
                UnionElementOfImplCorpusTypeI8U16,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_2_base_5(
        __f: *mut CtorGenericConstructClosureRegexpDFAEdge,
        __vs: *const BaseMonostateRegexpDFAEdge,
    ) {
        __invoke::<
            CtorGenericConstructClosureRegexpDFAEdge,
            *const __alt<2, VectorASTNodeAllocator>,
            *const __alt<2, VectorASTNodeAllocator>,
            0,
            0,
            (),
        >(
            __f,
            AccessBase::__get_alt_base_2_2::<
                1,
                monostate,
                VectorRegexpDFAEdgeAllocator,
                VectorASTNodeAllocator,
                UnionMonostateRegexpDFAEdge,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_2_base_6(__f: *mut CtorGenericConstructClosureString, __vs: *const BaseMonostateUsize) {
        __invoke::<CtorGenericConstructClosureString, __alt<2, f64>, *const __alt<2, f64>, 0, 0, *const f64>(
            __f,
            *AccessBase::__get_alt_base_2_3(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_2_base_7(
        __f: *mut CtorGenericConstructClosureElementOfImplCorpusTypeTupleVariantTupleList,
        __vs: *const BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
    ) {
        __invoke_generic_construct_closure_alt::<
            tuple_2<
                ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
                ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
            >,
            tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
            TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
            UnionElementOfImplCorpusTypeTupleVariantTupleListTuple,
        >(
            __f,
            AccessBase::__get_alt_base_2_2::<
                1,
                tuple_2<
                    ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
                    ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
                >,
                tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
                TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
                UnionElementOfImplCorpusTypeTupleVariantTupleListTuple,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_2_base_8(
        __f: *mut CtorGenericConstructClosureFunctionType,
        __vs: *const BaseFunctionType,
    ) {
        __invoke_generic_construct_closure_alt::<FunctionType, StructType, ArrayType, UnionFunctionType>(
            __f,
            AccessBase::__get_alt_base_2_2::<1, FunctionType, StructType, ArrayType, UnionFunctionType>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_2_base_move(
        __f: *mut CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsMoveConstructor,
        __vs: *mut BaseCopyableAnyCopyableAny,
    ) {
        __invoke::<
            CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsMoveConstructor,
            *mut __alt<2, CopyableAny>,
            __alt<2, CopyableAny>,
            0,
            0,
            (),
        >(
            __f,
            AccessBase::__get_alt_2::<
                CopyableAny,
                CopyableAny,
                CopyableAny,
                CopyableAny,
                UnionCopyableAny0CopyableAny,
                UnionCopyableAny0CopyableAny,
                UnionCopyableAny2,
                (),
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_2_base_move_2(
        __f: *mut CtorGenericConstructClosureCopyableAnyListTuple,
        __vs: *mut BaseCopyableAnyCopyableAnyListTuple,
    ) {
        __invoke_alt_alt_move_2(
            __f,
            AccessBase::__get_alt_2_2::<
                CopyableAny,
                tuple<ListCopyableAny>,
                tuple<ListString>,
                UnionCopyableAny0CopyableAnyListTuple,
                UnionCopyableAny0CopyableAnyListTuple,
                (),
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_2_base_move_3(
        __f: *mut CtorGenericConstructClosureI8U8,
        __vs: *mut BaseElementOfImplCorpusTypeI8U8,
    ) {
        __invoke::<
            CtorGenericConstructClosureI8U8,
            *mut __alt<2, ListI8TupleAllocator>,
            __alt<2, ListI8TupleAllocator>,
            0,
            0,
            (),
        >(
            __f,
            AccessBase::__get_alt_2::<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                VectorWasmType,
                UnionElementOfImplCorpusTypeI8U8,
                UnionElementOfImplCorpusTypeI8U8,
                UnionI8VariantTupleListU8,
                UnionI8TupleListU8,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_2_base_move_4(
        __f: *mut CtorGenericConstructClosureI8U16,
        __vs: *mut BaseElementOfImplCorpusTypeI8U16,
    ) {
        __invoke::<
            CtorGenericConstructClosureI8U16,
            *mut __alt<2, ListI8TupleAllocator>,
            __alt<2, ListI8TupleAllocator>,
            0,
            0,
            (),
        >(
            __f,
            AccessBase::__get_alt_2::<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                VectorU16Allocator,
                UnionElementOfImplCorpusTypeI8U16,
                UnionElementOfImplCorpusTypeI8U16,
                UnionI8VariantTupleListU16,
                UnionI8TupleListU16,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_2_base_move_5(
        __f: *mut CtorGenericConstructClosureRegexpDFAEdgeVector,
        __vs: *mut BaseMonostateRegexpDFAEdge,
    ) {
        __invoke::<
            CtorGenericConstructClosureRegexpDFAEdgeVector,
            *mut __alt<2, VectorASTNodeAllocator>,
            __alt<2, VectorASTNodeAllocator>,
            0,
            0,
            (),
        >(
            __f,
            AccessBase::__get_alt_2_2::<
                monostate,
                VectorRegexpDFAEdgeAllocator,
                VectorASTNodeAllocator,
                UnionMonostateRegexpDFAEdge,
                UnionMonostateRegexpDFAEdge,
                (),
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_2_base_move_6(__f: *mut CtorGenericConstructClosureUsize, __vs: *mut BaseMonostateUsize) {
        __invoke::<CtorGenericConstructClosureUsize, __alt<2, f64>, __alt<2, f64>, 0, 0, f64>(
            __f,
            *AccessBase::__get_alt_base_move_2(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_2_base_move_7(
        __f: *mut CtorGenericConstructClosureTupleVariantTupleVariantTupleListTuple,
        __vs: *mut BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
    ) {
        __invoke::<
            CtorGenericConstructClosureTupleVariantTupleVariantTupleListTuple,
            *mut __alt<2, TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType>,
            __alt<2, TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType>,
            0,
            0,
            (),
        >(
            __f,
            AccessBase::__get_alt_2_2::<
                tuple_2<
                    ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
                    ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
                >,
                tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
                TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
                UnionElementOfImplCorpusTypeTupleVariantTupleListTuple,
                UnionElementOfImplCorpusTypeTupleVariantTupleListTuple,
                (),
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_2_base_move_8(
        __f: *mut CtorGenericConstructClosureStructType,
        __vs: *mut BaseFunctionType,
    ) {
        __invoke::<CtorGenericConstructClosureStructType, *mut __alt<2, ArrayType>, __alt<2, ArrayType>, 0, 0, ()>(
            __f,
            AccessBase::__get_alt_2_2::<
                FunctionType,
                StructType,
                ArrayType,
                UnionFunctionType,
                UnionFunctionType,
                UnionStructType,
            >(__vs),
        );
    }
}

impl __base_dispatcher_2<3> {
    #[inline]
    pub unsafe fn __dispatch_3_base_ref(
        __f: *mut DestroyClosure<TraitsCopyableAnyCopyableAny>,
        __vs: *mut BaseCopyableAnyCopyableAny,
    ) {
        __invoke::<
            DestroyClosure<TraitsCopyableAnyCopyableAny>,
            *mut __alt<3, CopyableAny>,
            __alt<3, CopyableAny>,
            0,
            0,
            (),
        >(
            __f,
            AccessBase::__get_alt_3::<
                CopyableAny,
                CopyableAny,
                CopyableAny,
                CopyableAny,
                UnionCopyableAny0CopyableAny,
                *mut UnionCopyableAny0CopyableAny,
                *mut UnionCopyableAny2,
                (),
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_3_base_ref_2(
        __f: *mut DestroyClosure<TraitsElementOfImplCorpusTypeU8>,
        __vs: *mut BaseElementOfImplCorpusTypeI8U8,
    ) {
        __invoke::<
            DestroyClosure<TraitsElementOfImplCorpusTypeU8>,
            *mut __alt<3, VectorWasmType>,
            __alt<3, VectorWasmType>,
            0,
            0,
            (),
        >(
            __f,
            AccessBase::__get_alt_3::<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                VectorWasmType,
                UnionElementOfImplCorpusTypeI8U8,
                *mut UnionElementOfImplCorpusTypeI8U8,
                *mut UnionI8VariantTupleListU8,
                *mut UnionI8TupleListU8,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_3_base_ref_3(
        __f: *mut DestroyClosure<TraitsElementOfImplCorpusTypeU16>,
        __vs: *mut BaseElementOfImplCorpusTypeI8U16,
    ) {
        __invoke::<
            DestroyClosure<TraitsElementOfImplCorpusTypeU16>,
            *mut __alt<3, VectorU16Allocator>,
            __alt<3, VectorU16Allocator>,
            0,
            0,
            (),
        >(
            __f,
            AccessBase::__get_alt_3::<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                VectorU16Allocator,
                UnionElementOfImplCorpusTypeI8U16,
                *mut UnionElementOfImplCorpusTypeI8U16,
                *mut UnionI8VariantTupleListU16,
                *mut UnionI8TupleListU16,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_3_base_ref_4(
        __f: *mut DestroyClosure<TraitsMonostateUsize>,
        __vs: *mut BaseMonostateUsize,
    ) {
        __invoke::<DestroyClosure<TraitsMonostateUsize>, *mut AltStringBasicString3, AltStringBasicString3, 0, 0, ()>(
            __f,
            AccessBase::__get_alt_3_2::<*mut UnionF64>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_3_base(
        __f: *mut CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsCopyConstructor,
        __vs: *const BaseCopyableAnyCopyableAny,
    ) {
        __invoke::<
            CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsCopyConstructor,
            *const __alt<3, CopyableAny>,
            *const __alt<3, CopyableAny>,
            0,
            0,
            (),
        >(
            __f,
            AccessBase::__get_alt_base_3::<
                CopyableAny,
                CopyableAny,
                CopyableAny,
                CopyableAny,
                UnionCopyableAny0CopyableAny,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_3_base_2(
        __f: *mut CtorGenericConstructClosureU8,
        __vs: *const BaseElementOfImplCorpusTypeI8U8,
    ) {
        __invoke::<
            CtorGenericConstructClosureU8,
            *const __alt<3, VectorWasmType>,
            *const __alt<3, VectorWasmType>,
            0,
            0,
            (),
        >(
            __f,
            AccessBase::__get_alt_base_3::<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                VectorWasmType,
                UnionElementOfImplCorpusTypeI8U8,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_3_base_3(
        __f: *mut CtorGenericConstructClosureU16,
        __vs: *const BaseElementOfImplCorpusTypeI8U16,
    ) {
        __invoke::<
            CtorGenericConstructClosureU16,
            *const __alt<3, VectorU16Allocator>,
            *const __alt<3, VectorU16Allocator>,
            0,
            0,
            (),
        >(
            __f,
            AccessBase::__get_alt_base_3::<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                VectorU16Allocator,
                UnionElementOfImplCorpusTypeI8U16,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_3_base_4(__f: *mut CtorGenericConstructClosureString, __vs: *const BaseMonostateUsize) {
        __invoke::<
            CtorGenericConstructClosureString,
            *const AltStringBasicString3,
            *const AltStringBasicString3,
            0,
            0,
            (),
        >(__f, AccessBase::__get_alt_base_3_2(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_3_base_move(
        __f: *mut CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsMoveConstructor,
        __vs: *mut BaseCopyableAnyCopyableAny,
    ) {
        __invoke::<
            CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsMoveConstructor,
            *mut __alt<3, CopyableAny>,
            __alt<3, CopyableAny>,
            0,
            0,
            (),
        >(
            __f,
            AccessBase::__get_alt_3::<
                CopyableAny,
                CopyableAny,
                CopyableAny,
                CopyableAny,
                UnionCopyableAny0CopyableAny,
                UnionCopyableAny0CopyableAny,
                UnionCopyableAny2,
                (),
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_3_base_move_2(
        __f: *mut CtorGenericConstructClosureI8U8,
        __vs: *mut BaseElementOfImplCorpusTypeI8U8,
    ) {
        __invoke::<CtorGenericConstructClosureI8U8, *mut __alt<3, VectorWasmType>, __alt<3, VectorWasmType>, 0, 0, ()>(
            __f,
            AccessBase::__get_alt_3::<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                VectorWasmType,
                UnionElementOfImplCorpusTypeI8U8,
                UnionElementOfImplCorpusTypeI8U8,
                UnionI8VariantTupleListU8,
                UnionI8TupleListU8,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_3_base_move_3(
        __f: *mut CtorGenericConstructClosureI8U16,
        __vs: *mut BaseElementOfImplCorpusTypeI8U16,
    ) {
        __invoke::<
            CtorGenericConstructClosureI8U16,
            *mut __alt<3, VectorU16Allocator>,
            __alt<3, VectorU16Allocator>,
            0,
            0,
            (),
        >(
            __f,
            AccessBase::__get_alt_3::<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                VectorU16Allocator,
                UnionElementOfImplCorpusTypeI8U16,
                UnionElementOfImplCorpusTypeI8U16,
                UnionI8VariantTupleListU16,
                UnionI8TupleListU16,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_3_base_move_4(__f: *mut CtorGenericConstructClosureUsize, __vs: *mut BaseMonostateUsize) {
        __invoke::<CtorGenericConstructClosureUsize, *mut AltStringBasicString3, AltStringBasicString3, 0, 0, ()>(
            __f,
            AccessBase::__get_alt_3_2::<UnionF64>(__vs),
        );
    }
}

impl __base_dispatcher_2<4> {
    #[inline]
    pub unsafe fn __dispatch_4_base_ref(__f: *mut DestroyClosure<TraitsMonostateUsize>, __vs: *mut BaseMonostateUsize) {
        __invoke_destroy_closure_4::<TraitsMonostateUsize, 4, IRObject>(
            __f,
            AccessBase::__get_alt_4::<*mut UnionF64>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_4_base(__f: *mut CtorGenericConstructClosureString, __vs: *const BaseMonostateUsize) {
        __invoke::<
            CtorGenericConstructClosureString,
            *const __alt<4, VectorIRObject>,
            *const __alt<4, VectorIRObject>,
            0,
            0,
            (),
        >(__f, AccessBase::__get_alt_base_4(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_4_base_move(__f: *mut CtorGenericConstructClosureUsize, __vs: *mut BaseMonostateUsize) {
        __invoke::<CtorGenericConstructClosureUsize, *mut __alt<4, VectorIRObject>, __alt<4, VectorIRObject>, 0, 0, ()>(
            __f,
            AccessBase::__get_alt_4::<UnionF64>(__vs),
        );
    }
}

impl VisitationBase {
    #[inline]
    pub unsafe fn __visit_alt_at_copyable_any_traits_copy_constructor(
        __index: usize,
        __visitor: *mut CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsCopyConstructor,
        __vs: *const __copy_constructor<TraitsCopyableAnyCopyableAny, BaseCopyableAnyCopyableAny>,
    ) {
        rt::known(*Farray4_4::index(VISIT_ALT_AT_FDIAGONAL_COPYABLE_ANY_TRAITS_COPY_CONSTRUCTOR.p(), __index))(
            __visitor,
            BaseCopyableAnyCopyableAny::__as_base_const(&raw const (*__vs).base.base.base.base),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_copyable_any_traits_copy_constructor_2(
        __index: usize,
        __visitor: *mut CtorGenericConstructClosureCopyableAnyList,
        __vs: *const __copy_constructor<TraitsCopyableAnyCopyableAnyListTuple, BaseCopyableAnyCopyableAnyListTuple>,
    ) {
        rt::known(*Farray3_6::index(VISIT_ALT_AT_FDIAGONAL_COPYABLE_ANY_TRAITS_COPY_CONSTRUCTOR_2.p(), __index))(
            __visitor,
            BaseCopyableAnyCopyableAnyListTuple::__as_base_const(&raw const (*__vs).base.base.base.base),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_element_of_impl_corpus_type_traits_copy_constructor(
        __index: usize,
        __visitor: *mut CtorGenericConstructClosureU8,
        __vs: *const __copy_constructor<TraitsElementOfImplCorpusTypeU8, BaseElementOfImplCorpusTypeI8U8>,
    ) {
        rt::known(*Farray4_5::index(
            VISIT_ALT_AT_FDIAGONAL_ELEMENT_OF_IMPL_CORPUS_TYPE_TRAITS_COPY_CONSTRUCTOR.p(),
            __index,
        ))(__visitor, BaseElementOfImplCorpusTypeI8U8::__as_base_const(&raw const (*__vs).base.base.base.base));
    }

    #[inline]
    pub unsafe fn __visit_alt_at_element_of_impl_corpus_type_traits_copy_constructor_2(
        __index: usize,
        __visitor: *mut CtorGenericConstructClosureU16,
        __vs: *const __copy_constructor<TraitsElementOfImplCorpusTypeU16, BaseElementOfImplCorpusTypeI8U16>,
    ) {
        rt::known(*Farray4_6::index(
            VISIT_ALT_AT_FDIAGONAL_ELEMENT_OF_IMPL_CORPUS_TYPE_TRAITS_COPY_CONSTRUCTOR_2.p(),
            __index,
        ))(__visitor, BaseElementOfImplCorpusTypeI8U16::__as_base_const(&raw const (*__vs).base.base.base.base));
    }

    #[inline]
    pub unsafe fn __visit_alt_at_monostate___traits___copy_constructor(
        __index: usize,
        __visitor: *mut CtorGenericConstructClosureRegexpDFAEdge,
        __vs: *const __copy_constructor<TraitsMonostateRegexpDFAEdge, BaseMonostateRegexpDFAEdge>,
    ) {
        rt::known(*Farray3_7::index(VISIT_ALT_AT_FDIAGONAL_MONOSTATE_TRAITS_COPY_CONSTRUCTOR.p(), __index))(
            __visitor,
            BaseMonostateRegexpDFAEdge::__as_base_const(&raw const (*__vs).base.base.base.base),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_monostate___traits___copy_constructor_2(
        __index: usize,
        __visitor: *mut CtorGenericConstructClosureString,
        __vs: *const __copy_constructor<TraitsMonostateUsize, BaseMonostateUsize>,
    ) {
        rt::known(*Farray5_2::index(VISIT_ALT_AT_FDIAGONAL_MONOSTATE_TRAITS_COPY_CONSTRUCTOR_2.p(), __index))(
            __visitor,
            BaseMonostateUsize::__as_base_const(&raw const (*__vs).base.base.base.base),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_variant(
        __index: usize,
        __visitor: *mut CtorGenericConstructClosureElementOfImplCorpusTypeTupleVariantTupleList,
        __vs: *const __copy_constructor<
            TraitsElementOfImplCorpusTypeTupleVariantTupleListTuple,
            BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
        >,
    ) {
        rt::known(*Farray3_8::index(VISIT_ALT_AT_FDIAGONAL_VARIANT.p(), __index))(
            __visitor,
            BaseElementOfImplCorpusTypeTupleVariantTupleListTuple::__as_base_const(
                __vs as *const BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
            ),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_variant_2(
        __index: usize,
        __visitor: *mut CtorGenericConstructClosureElementOfImplCorpusType,
        __vs: *const __copy_constructor<TraitsTuple, BaseTuple>,
    ) {
        rt::known(*Farray2_19::index(VISIT_ALT_AT_FDIAGONAL_VARIANT_2.p(), __index))(
            __visitor,
            BaseTuple::__as_base_const(&raw const (*__vs).base.base.base.base),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_function_type_traits_copy_constructor(
        __index: usize,
        __visitor: *mut CtorGenericConstructClosureFunctionType,
        __vs: *const __copy_constructor<TraitsFunctionType, BaseFunctionType>,
    ) {
        rt::known(*Farray3_9::index(VISIT_ALT_AT_FDIAGONAL_FUNCTION_TYPE_TRAITS_COPY_CONSTRUCTOR.p(), __index))(
            __visitor,
            BaseFunctionType::__as_base_const(&raw const (*__vs).base.base.base.base),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_copyable_any_traits_move_constructor(
        __index: usize,
        __visitor: *mut CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsMoveConstructor,
        __vs: *mut __move_constructor<TraitsCopyableAnyCopyableAny, BaseCopyableAnyCopyableAny>,
    ) {
        rt::known(*Farray4_7::index(VISIT_ALT_AT_FDIAGONAL_COPYABLE_ANY_TRAITS_MOVE_CONSTRUCTOR.p(), __index))(
            __visitor,
            BaseCopyableAnyCopyableAny::__as_base_2(__vs as *mut BaseCopyableAnyCopyableAny),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_copyable_any_traits_move_constructor_2(
        __index: usize,
        __visitor: *mut CtorGenericConstructClosureCopyableAnyListTuple,
        __vs: *mut __move_constructor<TraitsCopyableAnyCopyableAnyListTuple, BaseCopyableAnyCopyableAnyListTuple>,
    ) {
        rt::known(*Farray3_10::index(VISIT_ALT_AT_FDIAGONAL_COPYABLE_ANY_TRAITS_MOVE_CONSTRUCTOR_2.p(), __index))(
            __visitor,
            BaseCopyableAnyCopyableAnyListTuple::__as_base_2(__vs as *mut BaseCopyableAnyCopyableAnyListTuple),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_element_of_impl_corpus_type_traits_move_constructor(
        __index: usize,
        __visitor: *mut CtorGenericConstructClosureI8U8,
        __vs: *mut __move_constructor<TraitsElementOfImplCorpusTypeU8, BaseElementOfImplCorpusTypeI8U8>,
    ) {
        rt::known(*Farray4_8::index(
            VISIT_ALT_AT_FDIAGONAL_ELEMENT_OF_IMPL_CORPUS_TYPE_TRAITS_MOVE_CONSTRUCTOR.p(),
            __index,
        ))(
            __visitor, BaseElementOfImplCorpusTypeI8U8::__as_base_2(__vs as *mut BaseElementOfImplCorpusTypeI8U8)
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_element_of_impl_corpus_type_traits_move_constructor_2(
        __index: usize,
        __visitor: *mut CtorGenericConstructClosureI8U16,
        __vs: *mut __move_constructor<TraitsElementOfImplCorpusTypeU16, BaseElementOfImplCorpusTypeI8U16>,
    ) {
        rt::known(*Farray4_9::index(
            VISIT_ALT_AT_FDIAGONAL_ELEMENT_OF_IMPL_CORPUS_TYPE_TRAITS_MOVE_CONSTRUCTOR_2.p(),
            __index,
        ))(
            __visitor, BaseElementOfImplCorpusTypeI8U16::__as_base_2(__vs as *mut BaseElementOfImplCorpusTypeI8U16)
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_monostate___traits___move_constructor(
        __index: usize,
        __visitor: *mut CtorGenericConstructClosureRegexpDFAEdgeVector,
        __vs: *mut __move_constructor<TraitsMonostateRegexpDFAEdge, BaseMonostateRegexpDFAEdge>,
    ) {
        rt::known(*Farray3_11::index(VISIT_ALT_AT_FDIAGONAL_MONOSTATE_TRAITS_MOVE_CONSTRUCTOR.p(), __index))(
            __visitor,
            BaseMonostateRegexpDFAEdge::__as_base_2(__vs as *mut BaseMonostateRegexpDFAEdge),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_monostate___traits___move_constructor_2(
        __index: usize,
        __visitor: *mut CtorGenericConstructClosureUsize,
        __vs: *mut __move_constructor<TraitsMonostateUsize, BaseMonostateUsize>,
    ) {
        rt::known(*Farray5_3::index(VISIT_ALT_AT_FDIAGONAL_MONOSTATE_TRAITS_MOVE_CONSTRUCTOR_2.p(), __index))(
            __visitor,
            BaseMonostateUsize::__as_base_2(__vs as *mut BaseMonostateUsize),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_tuple(
        __index: usize,
        __visitor: *mut CtorGenericConstructClosureTupleVariantTupleVariantTupleListTuple,
        __vs: *mut __move_constructor<
            TraitsElementOfImplCorpusTypeTupleVariantTupleListTuple,
            BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
        >,
    ) {
        rt::known(*Farray3_12::index(VISIT_ALT_AT_FDIAGONAL_TUPLE.p(), __index))(
            __visitor,
            BaseElementOfImplCorpusTypeTupleVariantTupleListTuple::__as_base_2(
                __vs as *mut BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
            ),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_tuple_2(
        __index: usize,
        __visitor: *mut CtorGenericConstructClosureTupleListTupleVariantTupleListTuple,
        __vs: *mut __move_constructor<TraitsTuple, BaseTuple>,
    ) {
        rt::known(*Farray2_20::index(VISIT_ALT_AT_FDIAGONAL_TUPLE_2.p(), __index))(
            __visitor,
            BaseTuple::__as_base_2(__vs as *mut BaseTuple),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_function_type_traits_move_constructor(
        __index: usize,
        __visitor: *mut CtorGenericConstructClosureStructType,
        __vs: *mut __move_constructor<TraitsFunctionType, BaseFunctionType>,
    ) {
        rt::known(*Farray3_13::index(VISIT_ALT_AT_FDIAGONAL_FUNCTION_TYPE_TRAITS_MOVE_CONSTRUCTOR.p(), __index))(
            __visitor,
            BaseFunctionType::__as_base_2(__vs as *mut BaseFunctionType),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_monostate___traits___assignment_ref_monostate___traits___copy_assignment(
        __index: usize,
        __visitor: *mut AssignmentGenericAssignClosureMonostateTraitsCopyAssignment,
        __vs: *mut AssignmentMonostateRegexpDFAEdge,
        __vs_4: *const CopyAssignmentRegexpDFAEdge,
    ) {
        rt::known(*Farray3_14::index(
            VISIT_ALT_AT_FDIAGONAL_MONOSTATE_TRAITS_ASSIGNMENT_REF_MONOSTATE_TRAITS_COPY_ASSIGNMENT.p(),
            __index,
        ))(
            __visitor,
            BaseMonostateRegexpDFAEdge::__as_base(&raw mut (*__vs).base.base.base.base.base),
            BaseMonostateRegexpDFAEdge::__as_base_const(&raw const (*__vs_4).base.base.base.base.base.base.base),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_monostate___traits___assignment_ref_monostate___traits___move_assignment(
        __index: usize,
        __visitor: *mut AssignmentGenericAssignClosureMonostateTraitsMoveAssignment,
        __vs: *mut AssignmentMonostateRegexpDFAEdge,
        __vs_4: *mut MoveAssignmentMonostateRegexpDFAEdge,
    ) {
        rt::known(*Farray3_15::index(
            VISIT_ALT_AT_FDIAGONAL_MONOSTATE_TRAITS_ASSIGNMENT_REF_MONOSTATE_TRAITS_MOVE_ASSIGNMENT.p(),
            __index,
        ))(
            __visitor,
            BaseMonostateRegexpDFAEdge::__as_base(&raw mut (*__vs).base.base.base.base.base),
            BaseMonostateRegexpDFAEdge::__as_base_2(__vs_4 as *mut BaseMonostateRegexpDFAEdge),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_function_type_traits_assignment_ref(
        __index: usize,
        __visitor: *mut AssignmentGenericAssignClosureFunctionType,
        __vs: *mut AssignmentFunctionType,
        __vs_4: *mut MoveAssignmentFunctionType,
    ) {
        rt::known(*Farray3_16::index(VISIT_ALT_AT_FDIAGONAL_FUNCTION_TYPE_TRAITS_ASSIGNMENT_REF.p(), __index))(
            __visitor,
            BaseFunctionType::__as_base(&raw mut (*__vs).base.base.base.base.base),
            BaseFunctionType::__as_base_2(__vs_4 as *mut BaseFunctionType),
        );
    }
}

pub static VISIT_ALT_AT_FDIAGONAL_COPYABLE_ANY_TRAITS_MOVE_CONSTRUCTOR: rt::Const<Farray4_7> =
    rt::Const::new(Farray4_7 {
        __buf: [
            Some(
                __base_dispatcher_2::<0>::__dispatch_0_base_move
                    as unsafe fn(
                        *mut CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsMoveConstructor,
                        *mut BaseCopyableAnyCopyableAny,
                    ),
            ),
            Some(
                __base_dispatcher_2::<1>::__dispatch_1_base_move
                    as unsafe fn(
                        *mut CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsMoveConstructor,
                        *mut BaseCopyableAnyCopyableAny,
                    ),
            ),
            Some(
                __base_dispatcher_2::<2>::__dispatch_2_base_move
                    as unsafe fn(
                        *mut CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsMoveConstructor,
                        *mut BaseCopyableAnyCopyableAny,
                    ),
            ),
            Some(
                __base_dispatcher_2::<3>::__dispatch_3_base_move
                    as unsafe fn(
                        *mut CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsMoveConstructor,
                        *mut BaseCopyableAnyCopyableAny,
                    ),
            ),
        ],
    });

pub static VISIT_ALT_AT_FDIAGONAL_FUNCTION_TYPE_TRAITS_MOVE_CONSTRUCTOR: rt::Const<Farray3_13> =
    rt::Const::new(Farray3_13 {
        __buf: [
            Some(
                __base_dispatcher_2::<0>::__dispatch_0_base_move_9
                    as unsafe fn(*mut CtorGenericConstructClosureStructType, *mut BaseFunctionType),
            ),
            Some(
                __base_dispatcher_2::<1>::__dispatch_1_base_move_9
                    as unsafe fn(*mut CtorGenericConstructClosureStructType, *mut BaseFunctionType),
            ),
            Some(
                __base_dispatcher_2::<2>::__dispatch_2_base_move_8
                    as unsafe fn(*mut CtorGenericConstructClosureStructType, *mut BaseFunctionType),
            ),
        ],
    });

pub static VISIT_ALT_AT_FDIAGONAL_COPYABLE_ANY_TRAITS_COPY_CONSTRUCTOR_2: rt::Const<Farray3_6> =
    rt::Const::new(Farray3_6 {
        __buf: [
            Some(
                __base_dispatcher_2::<0>::__dispatch_0_base_2
                    as unsafe fn(
                        *mut CtorGenericConstructClosureCopyableAnyList,
                        *const BaseCopyableAnyCopyableAnyListTuple,
                    ),
            ),
            Some(
                __base_dispatcher_2::<1>::__dispatch_1_base_2
                    as unsafe fn(
                        *mut CtorGenericConstructClosureCopyableAnyList,
                        *const BaseCopyableAnyCopyableAnyListTuple,
                    ),
            ),
            Some(
                __base_dispatcher_2::<2>::__dispatch_2_base_2
                    as unsafe fn(
                        *mut CtorGenericConstructClosureCopyableAnyList,
                        *const BaseCopyableAnyCopyableAnyListTuple,
                    ),
            ),
        ],
    });

pub static VISIT_ALT_AT_FDIAGONAL_ELEMENT_OF_IMPL_CORPUS_TYPE_TRAITS_MOVE_CONSTRUCTOR_2: rt::Const<Farray4_9> =
    rt::Const::new(Farray4_9 {
        __buf: [
            Some(
                __base_dispatcher_2::<0>::__dispatch_0_base_move_4
                    as unsafe fn(*mut CtorGenericConstructClosureI8U16, *mut BaseElementOfImplCorpusTypeI8U16),
            ),
            Some(
                __base_dispatcher_2::<1>::__dispatch_1_base_move_4
                    as unsafe fn(*mut CtorGenericConstructClosureI8U16, *mut BaseElementOfImplCorpusTypeI8U16),
            ),
            Some(
                __base_dispatcher_2::<2>::__dispatch_2_base_move_4
                    as unsafe fn(*mut CtorGenericConstructClosureI8U16, *mut BaseElementOfImplCorpusTypeI8U16),
            ),
            Some(
                __base_dispatcher_2::<3>::__dispatch_3_base_move_3
                    as unsafe fn(*mut CtorGenericConstructClosureI8U16, *mut BaseElementOfImplCorpusTypeI8U16),
            ),
        ],
    });

pub static VISIT_ALT_AT_FDIAGONAL_ELEMENT_OF_IMPL_CORPUS_TYPE_TRAITS_COPY_CONSTRUCTOR: rt::Const<Farray4_5> =
    rt::Const::new(Farray4_5 {
        __buf: [
            Some(
                __base_dispatcher_2::<0>::__dispatch_0_base_3
                    as unsafe fn(*mut CtorGenericConstructClosureU8, *const BaseElementOfImplCorpusTypeI8U8),
            ),
            Some(
                __base_dispatcher_2::<1>::__dispatch_1_base_3
                    as unsafe fn(*mut CtorGenericConstructClosureU8, *const BaseElementOfImplCorpusTypeI8U8),
            ),
            Some(
                __base_dispatcher_2::<2>::__dispatch_2_base_3
                    as unsafe fn(*mut CtorGenericConstructClosureU8, *const BaseElementOfImplCorpusTypeI8U8),
            ),
            Some(
                __base_dispatcher_2::<3>::__dispatch_3_base_2
                    as unsafe fn(*mut CtorGenericConstructClosureU8, *const BaseElementOfImplCorpusTypeI8U8),
            ),
        ],
    });

pub static VISIT_ALT_AT_FDIAGONAL_ELEMENT_OF_IMPL_CORPUS_TYPE_TRAITS_MOVE_CONSTRUCTOR: rt::Const<Farray4_8> =
    rt::Const::new(Farray4_8 {
        __buf: [
            Some(
                __base_dispatcher_2::<0>::__dispatch_0_base_move_3
                    as unsafe fn(*mut CtorGenericConstructClosureI8U8, *mut BaseElementOfImplCorpusTypeI8U8),
            ),
            Some(
                __base_dispatcher_2::<1>::__dispatch_1_base_move_3
                    as unsafe fn(*mut CtorGenericConstructClosureI8U8, *mut BaseElementOfImplCorpusTypeI8U8),
            ),
            Some(
                __base_dispatcher_2::<2>::__dispatch_2_base_move_3
                    as unsafe fn(*mut CtorGenericConstructClosureI8U8, *mut BaseElementOfImplCorpusTypeI8U8),
            ),
            Some(
                __base_dispatcher_2::<3>::__dispatch_3_base_move_2
                    as unsafe fn(*mut CtorGenericConstructClosureI8U8, *mut BaseElementOfImplCorpusTypeI8U8),
            ),
        ],
    });

pub static VISIT_ALT_AT_FDIAGONAL_VARIANT_2: rt::Const<Farray2_19> = rt::Const::new(Farray2_19 {
    __buf: [
        Some(
            __base_dispatcher_2::<0>::__dispatch_0_base_8
                as unsafe fn(*mut CtorGenericConstructClosureElementOfImplCorpusType, *const BaseTuple),
        ),
        Some(
            __base_dispatcher_2::<1>::__dispatch_1_base_8
                as unsafe fn(*mut CtorGenericConstructClosureElementOfImplCorpusType, *const BaseTuple),
        ),
    ],
});

pub static VISIT_ALT_AT_FDIAGONAL_TUPLE: rt::Const<Farray3_12> = rt::Const::new(Farray3_12 {
    __buf: [
        Some(
            __base_dispatcher_2::<0>::__dispatch_0_base_move_7
                as unsafe fn(
                    *mut CtorGenericConstructClosureTupleVariantTupleVariantTupleListTuple,
                    *mut BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
                ),
        ),
        Some(
            __base_dispatcher_2::<1>::__dispatch_1_base_move_7
                as unsafe fn(
                    *mut CtorGenericConstructClosureTupleVariantTupleVariantTupleListTuple,
                    *mut BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
                ),
        ),
        Some(
            __base_dispatcher_2::<2>::__dispatch_2_base_move_7
                as unsafe fn(
                    *mut CtorGenericConstructClosureTupleVariantTupleVariantTupleListTuple,
                    *mut BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
                ),
        ),
    ],
});

pub static VISIT_ALT_AT_FDIAGONAL_ELEMENT_OF_IMPL_CORPUS_TYPE_TRAITS_COPY_CONSTRUCTOR_2: rt::Const<Farray4_6> =
    rt::Const::new(Farray4_6 {
        __buf: [
            Some(
                __base_dispatcher_2::<0>::__dispatch_0_base_4
                    as unsafe fn(*mut CtorGenericConstructClosureU16, *const BaseElementOfImplCorpusTypeI8U16),
            ),
            Some(
                __base_dispatcher_2::<1>::__dispatch_1_base_4
                    as unsafe fn(*mut CtorGenericConstructClosureU16, *const BaseElementOfImplCorpusTypeI8U16),
            ),
            Some(
                __base_dispatcher_2::<2>::__dispatch_2_base_4
                    as unsafe fn(*mut CtorGenericConstructClosureU16, *const BaseElementOfImplCorpusTypeI8U16),
            ),
            Some(
                __base_dispatcher_2::<3>::__dispatch_3_base_3
                    as unsafe fn(*mut CtorGenericConstructClosureU16, *const BaseElementOfImplCorpusTypeI8U16),
            ),
        ],
    });

pub static VISIT_ALT_AT_FDIAGONAL_MONOSTATE_TRAITS_COPY_CONSTRUCTOR_2: rt::Const<Farray5_2> =
    rt::Const::new(Farray5_2 {
        __buf: [
            Some(
                __base_dispatcher_2::<0>::__dispatch_0_base_6
                    as unsafe fn(*mut CtorGenericConstructClosureString, *const BaseMonostateUsize),
            ),
            Some(
                __base_dispatcher_2::<1>::__dispatch_1_base_6
                    as unsafe fn(*mut CtorGenericConstructClosureString, *const BaseMonostateUsize),
            ),
            Some(
                __base_dispatcher_2::<2>::__dispatch_2_base_6
                    as unsafe fn(*mut CtorGenericConstructClosureString, *const BaseMonostateUsize),
            ),
            Some(
                __base_dispatcher_2::<3>::__dispatch_3_base_4
                    as unsafe fn(*mut CtorGenericConstructClosureString, *const BaseMonostateUsize),
            ),
            Some(
                __base_dispatcher_2::<4>::__dispatch_4_base
                    as unsafe fn(*mut CtorGenericConstructClosureString, *const BaseMonostateUsize),
            ),
        ],
    });

pub static VISIT_ALT_AT_FDIAGONAL_MONOSTATE_TRAITS_ASSIGNMENT_REF_MONOSTATE_TRAITS_COPY_ASSIGNMENT: rt::Const<
    Farray3_14,
> = rt::Const::new(Farray3_14 {
    __buf: [
        Some(
            __base_dispatcher::<0>::__dispatch_generic_assign_closure_0_base
                as unsafe fn(
                    *mut AssignmentGenericAssignClosureMonostateTraitsCopyAssignment,
                    *mut BaseMonostateRegexpDFAEdge,
                    *const BaseMonostateRegexpDFAEdge,
                ),
        ),
        Some(
            __base_dispatcher::<1>::__dispatch_generic_assign_closure_1_base
                as unsafe fn(
                    *mut AssignmentGenericAssignClosureMonostateTraitsCopyAssignment,
                    *mut BaseMonostateRegexpDFAEdge,
                    *const BaseMonostateRegexpDFAEdge,
                ),
        ),
        Some(
            __base_dispatcher::<2>::__dispatch_generic_assign_closure_2_base
                as unsafe fn(
                    *mut AssignmentGenericAssignClosureMonostateTraitsCopyAssignment,
                    *mut BaseMonostateRegexpDFAEdge,
                    *const BaseMonostateRegexpDFAEdge,
                ),
        ),
    ],
});

pub static VISIT_ALT_AT_FDIAGONAL_FUNCTION_TYPE_TRAITS_COPY_CONSTRUCTOR: rt::Const<Farray3_9> =
    rt::Const::new(Farray3_9 {
        __buf: [
            Some(
                __base_dispatcher_2::<0>::__dispatch_0_base_9
                    as unsafe fn(*mut CtorGenericConstructClosureFunctionType, *const BaseFunctionType),
            ),
            Some(
                __base_dispatcher_2::<1>::__dispatch_1_base_9
                    as unsafe fn(*mut CtorGenericConstructClosureFunctionType, *const BaseFunctionType),
            ),
            Some(
                __base_dispatcher_2::<2>::__dispatch_2_base_8
                    as unsafe fn(*mut CtorGenericConstructClosureFunctionType, *const BaseFunctionType),
            ),
        ],
    });

pub static VISIT_ALT_AT_FDIAGONAL_COPYABLE_ANY_TRAITS_COPY_CONSTRUCTOR: rt::Const<Farray4_4> =
    rt::Const::new(Farray4_4 {
        __buf: [
            Some(
                __base_dispatcher_2::<0>::__dispatch_0_base
                    as unsafe fn(
                        *mut CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsCopyConstructor,
                        *const BaseCopyableAnyCopyableAny,
                    ),
            ),
            Some(
                __base_dispatcher_2::<1>::__dispatch_1_base
                    as unsafe fn(
                        *mut CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsCopyConstructor,
                        *const BaseCopyableAnyCopyableAny,
                    ),
            ),
            Some(
                __base_dispatcher_2::<2>::__dispatch_2_base
                    as unsafe fn(
                        *mut CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsCopyConstructor,
                        *const BaseCopyableAnyCopyableAny,
                    ),
            ),
            Some(
                __base_dispatcher_2::<3>::__dispatch_3_base
                    as unsafe fn(
                        *mut CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsCopyConstructor,
                        *const BaseCopyableAnyCopyableAny,
                    ),
            ),
        ],
    });

pub static VISIT_ALT_AT_FDIAGONAL_FUNCTION_TYPE_TRAITS_ASSIGNMENT_REF: rt::Const<Farray3_16> =
    rt::Const::new(Farray3_16 {
        __buf: [
            Some(
                __base_dispatcher::<0>::__dispatch_generic_assign_closure_0_base_move_2
                    as unsafe fn(
                        *mut AssignmentGenericAssignClosureFunctionType,
                        *mut BaseFunctionType,
                        *mut BaseFunctionType,
                    ),
            ),
            Some(
                __base_dispatcher::<1>::__dispatch_generic_assign_closure_1_base_move_2
                    as unsafe fn(
                        *mut AssignmentGenericAssignClosureFunctionType,
                        *mut BaseFunctionType,
                        *mut BaseFunctionType,
                    ),
            ),
            Some(
                __base_dispatcher::<2>::__dispatch_generic_assign_closure_2_base_move_2
                    as unsafe fn(
                        *mut AssignmentGenericAssignClosureFunctionType,
                        *mut BaseFunctionType,
                        *mut BaseFunctionType,
                    ),
            ),
        ],
    });

pub static VISIT_ALT_AT_FDIAGONAL_MONOSTATE_TRAITS_MOVE_CONSTRUCTOR_2: rt::Const<Farray5_3> =
    rt::Const::new(Farray5_3 {
        __buf: [
            Some(
                __base_dispatcher_2::<0>::__dispatch_0_base_move_6
                    as unsafe fn(*mut CtorGenericConstructClosureUsize, *mut BaseMonostateUsize),
            ),
            Some(
                __base_dispatcher_2::<1>::__dispatch_1_base_move_6
                    as unsafe fn(*mut CtorGenericConstructClosureUsize, *mut BaseMonostateUsize),
            ),
            Some(
                __base_dispatcher_2::<2>::__dispatch_2_base_move_6
                    as unsafe fn(*mut CtorGenericConstructClosureUsize, *mut BaseMonostateUsize),
            ),
            Some(
                __base_dispatcher_2::<3>::__dispatch_3_base_move_4
                    as unsafe fn(*mut CtorGenericConstructClosureUsize, *mut BaseMonostateUsize),
            ),
            Some(
                __base_dispatcher_2::<4>::__dispatch_4_base_move
                    as unsafe fn(*mut CtorGenericConstructClosureUsize, *mut BaseMonostateUsize),
            ),
        ],
    });

pub static VISIT_ALT_AT_FDIAGONAL_COPYABLE_ANY_TRAITS_MOVE_CONSTRUCTOR_2: rt::Const<Farray3_10> =
    rt::Const::new(Farray3_10 {
        __buf: [
            Some(
                __base_dispatcher_2::<0>::__dispatch_0_base_move_2
                    as unsafe fn(
                        *mut CtorGenericConstructClosureCopyableAnyListTuple,
                        *mut BaseCopyableAnyCopyableAnyListTuple,
                    ),
            ),
            Some(
                __base_dispatcher_2::<1>::__dispatch_1_base_move_2
                    as unsafe fn(
                        *mut CtorGenericConstructClosureCopyableAnyListTuple,
                        *mut BaseCopyableAnyCopyableAnyListTuple,
                    ),
            ),
            Some(
                __base_dispatcher_2::<2>::__dispatch_2_base_move_2
                    as unsafe fn(
                        *mut CtorGenericConstructClosureCopyableAnyListTuple,
                        *mut BaseCopyableAnyCopyableAnyListTuple,
                    ),
            ),
        ],
    });

pub static VISIT_ALT_AT_FDIAGONAL_MONOSTATE_TRAITS_MOVE_CONSTRUCTOR: rt::Const<Farray3_11> =
    rt::Const::new(Farray3_11 {
        __buf: [
            Some(
                __base_dispatcher_2::<0>::__dispatch_0_base_move_5
                    as unsafe fn(*mut CtorGenericConstructClosureRegexpDFAEdgeVector, *mut BaseMonostateRegexpDFAEdge),
            ),
            Some(
                __base_dispatcher_2::<1>::__dispatch_1_base_move_5
                    as unsafe fn(*mut CtorGenericConstructClosureRegexpDFAEdgeVector, *mut BaseMonostateRegexpDFAEdge),
            ),
            Some(
                __base_dispatcher_2::<2>::__dispatch_2_base_move_5
                    as unsafe fn(*mut CtorGenericConstructClosureRegexpDFAEdgeVector, *mut BaseMonostateRegexpDFAEdge),
            ),
        ],
    });

pub static VISIT_ALT_AT_FDIAGONAL_MONOSTATE_TRAITS_ASSIGNMENT_REF_MONOSTATE_TRAITS_MOVE_ASSIGNMENT: rt::Const<
    Farray3_15,
> = rt::Const::new(Farray3_15 {
    __buf: [
        Some(
            __base_dispatcher::<0>::__dispatch_generic_assign_closure_0_base_move
                as unsafe fn(
                    *mut AssignmentGenericAssignClosureMonostateTraitsMoveAssignment,
                    *mut BaseMonostateRegexpDFAEdge,
                    *mut BaseMonostateRegexpDFAEdge,
                ),
        ),
        Some(
            __base_dispatcher::<1>::__dispatch_generic_assign_closure_1_base_move
                as unsafe fn(
                    *mut AssignmentGenericAssignClosureMonostateTraitsMoveAssignment,
                    *mut BaseMonostateRegexpDFAEdge,
                    *mut BaseMonostateRegexpDFAEdge,
                ),
        ),
        Some(
            __base_dispatcher::<2>::__dispatch_generic_assign_closure_2_base_move
                as unsafe fn(
                    *mut AssignmentGenericAssignClosureMonostateTraitsMoveAssignment,
                    *mut BaseMonostateRegexpDFAEdge,
                    *mut BaseMonostateRegexpDFAEdge,
                ),
        ),
    ],
});

pub static VISIT_ALT_AT_FDIAGONAL_VARIANT: rt::Const<Farray3_8> = rt::Const::new(Farray3_8 {
    __buf: [
        Some(
            __base_dispatcher_2::<0>::__dispatch_0_base_7
                as unsafe fn(
                    *mut CtorGenericConstructClosureElementOfImplCorpusTypeTupleVariantTupleList,
                    *const BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
                ),
        ),
        Some(
            __base_dispatcher_2::<1>::__dispatch_1_base_7
                as unsafe fn(
                    *mut CtorGenericConstructClosureElementOfImplCorpusTypeTupleVariantTupleList,
                    *const BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
                ),
        ),
        Some(
            __base_dispatcher_2::<2>::__dispatch_2_base_7
                as unsafe fn(
                    *mut CtorGenericConstructClosureElementOfImplCorpusTypeTupleVariantTupleList,
                    *const BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
                ),
        ),
    ],
});

pub static VISIT_ALT_AT_FDIAGONAL_TUPLE_2: rt::Const<Farray2_20> = rt::Const::new(Farray2_20 {
    __buf: [
        Some(
            __base_dispatcher_2::<0>::__dispatch_0_base_move_8
                as unsafe fn(*mut CtorGenericConstructClosureTupleListTupleVariantTupleListTuple, *mut BaseTuple),
        ),
        Some(
            __base_dispatcher_2::<1>::__dispatch_1_base_move_8
                as unsafe fn(*mut CtorGenericConstructClosureTupleListTupleVariantTupleListTuple, *mut BaseTuple),
        ),
    ],
});

pub static VISIT_ALT_AT_FDIAGONAL_MONOSTATE_TRAITS_COPY_CONSTRUCTOR: rt::Const<Farray3_7> = rt::Const::new(Farray3_7 {
    __buf: [
        Some(
            __base_dispatcher_2::<0>::__dispatch_0_base_5
                as unsafe fn(*mut CtorGenericConstructClosureRegexpDFAEdge, *const BaseMonostateRegexpDFAEdge),
        ),
        Some(
            __base_dispatcher_2::<1>::__dispatch_1_base_5
                as unsafe fn(*mut CtorGenericConstructClosureRegexpDFAEdge, *const BaseMonostateRegexpDFAEdge),
        ),
        Some(
            __base_dispatcher_2::<2>::__dispatch_2_base_5
                as unsafe fn(*mut CtorGenericConstructClosureRegexpDFAEdge, *const BaseMonostateRegexpDFAEdge),
        ),
    ],
});

impl VisitationBase {
    #[inline]
    pub unsafe fn __visit_alt_copyable_any(
        __visitor: *mut DestroyClosure<TraitsCopyableAnyCopyableAny>,
        __vs: *mut __dtor<TraitsCopyableAnyCopyableAny, BaseCopyableAnyCopyableAny>,
    ) {
        rt::known(*Self::__at::<TraitsCopyableAnyCopyableAny, BaseCopyableAnyCopyableAny, 4>(
            VISIT_ALT_FMATRIX_COPYABLE_ANY.p(),
            BaseCopyableAnyCopyableAny::index(__vs as *const BaseCopyableAnyCopyableAny),
        ))(__visitor, BaseCopyableAnyCopyableAny::__as_base(__vs as *mut BaseCopyableAnyCopyableAny));
    }

    #[inline]
    pub unsafe fn __visit_alt_copyable_any_2(
        __visitor: *mut DestroyClosure<TraitsCopyableAnyCopyableAnyListTuple>,
        __vs: *mut __dtor<TraitsCopyableAnyCopyableAnyListTuple, BaseCopyableAnyCopyableAnyListTuple>,
    ) {
        rt::known(*Self::__at::<TraitsCopyableAnyCopyableAnyListTuple, BaseCopyableAnyCopyableAnyListTuple, 3>(
            VISIT_ALT_FMATRIX_COPYABLE_ANY_2.p(),
            BaseCopyableAnyCopyableAnyListTuple::index(__vs as *const BaseCopyableAnyCopyableAnyListTuple),
        ))(
            __visitor, BaseCopyableAnyCopyableAnyListTuple::__as_base(__vs as *mut BaseCopyableAnyCopyableAnyListTuple)
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_element_of_impl_corpus_type(
        __visitor: *mut DestroyClosure<TraitsElementOfImplCorpusTypeU8>,
        __vs: *mut __dtor<TraitsElementOfImplCorpusTypeU8, BaseElementOfImplCorpusTypeI8U8>,
    ) {
        rt::known(*Self::__at::<TraitsElementOfImplCorpusTypeU8, BaseElementOfImplCorpusTypeI8U8, 4>(
            VISIT_ALT_FMATRIX_ELEMENT_OF_IMPL_CORPUS_TYPE.p(),
            BaseElementOfImplCorpusTypeI8U8::index(__vs as *const BaseElementOfImplCorpusTypeI8U8),
        ))(__visitor, BaseElementOfImplCorpusTypeI8U8::__as_base(__vs as *mut BaseElementOfImplCorpusTypeI8U8));
    }

    #[inline]
    pub unsafe fn __visit_alt_element_of_impl_corpus_type_2(
        __visitor: *mut DestroyClosure<TraitsElementOfImplCorpusTypeU16>,
        __vs: *mut __dtor<TraitsElementOfImplCorpusTypeU16, BaseElementOfImplCorpusTypeI8U16>,
    ) {
        rt::known(*Self::__at::<TraitsElementOfImplCorpusTypeU16, BaseElementOfImplCorpusTypeI8U16, 4>(
            VISIT_ALT_FMATRIX_ELEMENT_OF_IMPL_CORPUS_TYPE_2.p(),
            BaseElementOfImplCorpusTypeI8U16::index(__vs as *const BaseElementOfImplCorpusTypeI8U16),
        ))(
            __visitor, BaseElementOfImplCorpusTypeI8U16::__as_base(__vs as *mut BaseElementOfImplCorpusTypeI8U16)
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_monostate(
        __visitor: *mut DestroyClosure<TraitsMonostateRegexpDFAEdge>,
        __vs: *mut __dtor<TraitsMonostateRegexpDFAEdge, BaseMonostateRegexpDFAEdge>,
    ) {
        rt::known(*Self::__at::<TraitsMonostateRegexpDFAEdge, BaseMonostateRegexpDFAEdge, 3>(
            VISIT_ALT_FMATRIX_MONOSTATE.p(),
            BaseMonostateRegexpDFAEdge::index(__vs as *const BaseMonostateRegexpDFAEdge),
        ))(__visitor, BaseMonostateRegexpDFAEdge::__as_base(__vs as *mut BaseMonostateRegexpDFAEdge));
    }

    #[inline]
    pub unsafe fn __visit_alt_monostate_2(
        __visitor: *mut DestroyClosure<TraitsMonostateUsize>,
        __vs: *mut __dtor<TraitsMonostateUsize, BaseMonostateUsize>,
    ) {
        rt::known(*Self::__at::<TraitsMonostateUsize, BaseMonostateUsize, 5>(
            VISIT_ALT_FMATRIX_MONOSTATE_2.p(),
            BaseMonostateUsize::index(__vs as *const BaseMonostateUsize),
        ))(__visitor, BaseMonostateUsize::__as_base(__vs as *mut BaseMonostateUsize));
    }

    #[inline]
    pub unsafe fn __visit_alt_variant(
        __visitor: *mut DestroyClosure<TraitsElementOfImplCorpusTypeTupleVariantTupleListTuple>,
        __vs: *mut __dtor<
            TraitsElementOfImplCorpusTypeTupleVariantTupleListTuple,
            BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
        >,
    ) {
        rt::known(*Self::__at::<
            TraitsElementOfImplCorpusTypeTupleVariantTupleListTuple,
            BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
            3,
        >(
            VISIT_ALT_FMATRIX_VARIANT.p(),
            BaseElementOfImplCorpusTypeTupleVariantTupleListTuple::index(
                __vs as *const BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
            ),
        ))(
            __visitor,
            BaseElementOfImplCorpusTypeTupleVariantTupleListTuple::__as_base(
                __vs as *mut BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
            ),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_variant_2(
        __visitor: *mut DestroyClosure<TraitsTuple>,
        __vs: *mut __dtor<TraitsTuple, BaseTuple>,
    ) {
        rt::known(*Self::__at::<TraitsTuple, BaseTuple, 2>(
            VISIT_ALT_FMATRIX_VARIANT_2.p(),
            BaseTuple::index(__vs as *const BaseTuple),
        ))(__visitor, BaseTuple::__as_base(__vs as *mut BaseTuple));
    }

    #[inline]
    pub unsafe fn __visit_alt_function_type(
        __visitor: *mut DestroyClosure<TraitsFunctionType>,
        __vs: *mut __dtor<TraitsFunctionType, BaseFunctionType>,
    ) {
        rt::known(*Self::__at::<TraitsFunctionType, BaseFunctionType, 3>(
            VISIT_ALT_FMATRIX_FUNCTION_TYPE.p(),
            BaseFunctionType::index(__vs as *const BaseFunctionType),
        ))(__visitor, BaseFunctionType::__as_base(__vs as *mut BaseFunctionType));
    }
}

pub static VISIT_ALT_FMATRIX_ELEMENT_OF_IMPL_CORPUS_TYPE: rt::Const<Farray4_2> = rt::Const::new(Farray4_2 {
    __buf: [
        Some(
            __base_dispatcher_2::<0>::__dispatch_0_base_ref_3
                as unsafe fn(
                    *mut DestroyClosure<TraitsElementOfImplCorpusTypeU8>,
                    *mut BaseElementOfImplCorpusTypeI8U8,
                ),
        ),
        Some(
            __base_dispatcher_2::<1>::__dispatch_1_base_ref_3
                as unsafe fn(
                    *mut DestroyClosure<TraitsElementOfImplCorpusTypeU8>,
                    *mut BaseElementOfImplCorpusTypeI8U8,
                ),
        ),
        Some(
            __base_dispatcher_2::<2>::__dispatch_2_base_ref_3
                as unsafe fn(
                    *mut DestroyClosure<TraitsElementOfImplCorpusTypeU8>,
                    *mut BaseElementOfImplCorpusTypeI8U8,
                ),
        ),
        Some(
            __base_dispatcher_2::<3>::__dispatch_3_base_ref_2
                as unsafe fn(
                    *mut DestroyClosure<TraitsElementOfImplCorpusTypeU8>,
                    *mut BaseElementOfImplCorpusTypeI8U8,
                ),
        ),
    ],
});

pub static VISIT_ALT_FMATRIX_ELEMENT_OF_IMPL_CORPUS_TYPE_2: rt::Const<Farray4_3> = rt::Const::new(Farray4_3 {
    __buf: [
        Some(
            __base_dispatcher_2::<0>::__dispatch_0_base_ref_4
                as unsafe fn(
                    *mut DestroyClosure<TraitsElementOfImplCorpusTypeU16>,
                    *mut BaseElementOfImplCorpusTypeI8U16,
                ),
        ),
        Some(
            __base_dispatcher_2::<1>::__dispatch_1_base_ref_4
                as unsafe fn(
                    *mut DestroyClosure<TraitsElementOfImplCorpusTypeU16>,
                    *mut BaseElementOfImplCorpusTypeI8U16,
                ),
        ),
        Some(
            __base_dispatcher_2::<2>::__dispatch_2_base_ref_4
                as unsafe fn(
                    *mut DestroyClosure<TraitsElementOfImplCorpusTypeU16>,
                    *mut BaseElementOfImplCorpusTypeI8U16,
                ),
        ),
        Some(
            __base_dispatcher_2::<3>::__dispatch_3_base_ref_3
                as unsafe fn(
                    *mut DestroyClosure<TraitsElementOfImplCorpusTypeU16>,
                    *mut BaseElementOfImplCorpusTypeI8U16,
                ),
        ),
    ],
});

pub static VISIT_ALT_FMATRIX_MONOSTATE: rt::Const<Farray3_3> = rt::Const::new(Farray3_3 {
    __buf: [
        Some(
            __base_dispatcher_2::<0>::__dispatch_0_base_ref_6
                as unsafe fn(*mut DestroyClosure<TraitsMonostateRegexpDFAEdge>, *mut BaseMonostateRegexpDFAEdge),
        ),
        Some(
            __base_dispatcher_2::<1>::__dispatch_1_base_ref_6
                as unsafe fn(*mut DestroyClosure<TraitsMonostateRegexpDFAEdge>, *mut BaseMonostateRegexpDFAEdge),
        ),
        Some(
            __base_dispatcher_2::<2>::__dispatch_2_base_ref_5
                as unsafe fn(*mut DestroyClosure<TraitsMonostateRegexpDFAEdge>, *mut BaseMonostateRegexpDFAEdge),
        ),
    ],
});

pub static VISIT_ALT_FMATRIX_VARIANT: rt::Const<Farray3_4> = rt::Const::new(Farray3_4 {
    __buf: [
        Some(
            __base_dispatcher_2::<0>::__dispatch_0_base_ref_8
                as unsafe fn(
                    *mut DestroyClosure<TraitsElementOfImplCorpusTypeTupleVariantTupleListTuple>,
                    *mut BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
                ),
        ),
        Some(
            __base_dispatcher_2::<1>::__dispatch_1_base_ref_8
                as unsafe fn(
                    *mut DestroyClosure<TraitsElementOfImplCorpusTypeTupleVariantTupleListTuple>,
                    *mut BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
                ),
        ),
        Some(
            __base_dispatcher_2::<2>::__dispatch_2_base_ref_7
                as unsafe fn(
                    *mut DestroyClosure<TraitsElementOfImplCorpusTypeTupleVariantTupleListTuple>,
                    *mut BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
                ),
        ),
    ],
});

pub static VISIT_ALT_FMATRIX_MONOSTATE_2: rt::Const<Farray5> = rt::Const::new(Farray5 {
    __buf: [
        Some(
            __base_dispatcher_2::<0>::__dispatch_0_base_ref_7
                as unsafe fn(*mut DestroyClosure<TraitsMonostateUsize>, *mut BaseMonostateUsize),
        ),
        Some(
            __base_dispatcher_2::<1>::__dispatch_1_base_ref_7
                as unsafe fn(*mut DestroyClosure<TraitsMonostateUsize>, *mut BaseMonostateUsize),
        ),
        Some(
            __base_dispatcher_2::<2>::__dispatch_2_base_ref_6
                as unsafe fn(*mut DestroyClosure<TraitsMonostateUsize>, *mut BaseMonostateUsize),
        ),
        Some(
            __base_dispatcher_2::<3>::__dispatch_3_base_ref_4
                as unsafe fn(*mut DestroyClosure<TraitsMonostateUsize>, *mut BaseMonostateUsize),
        ),
        Some(
            __base_dispatcher_2::<4>::__dispatch_4_base_ref
                as unsafe fn(*mut DestroyClosure<TraitsMonostateUsize>, *mut BaseMonostateUsize),
        ),
    ],
});

pub static VISIT_ALT_FMATRIX_FUNCTION_TYPE: rt::Const<Farray3_5> = rt::Const::new(Farray3_5 {
    __buf: [
        Some(
            __base_dispatcher_2::<0>::__dispatch_0_base_ref_24
                as unsafe fn(*mut DestroyClosure<TraitsFunctionType>, *mut BaseFunctionType),
        ),
        Some(
            __base_dispatcher_2::<1>::__dispatch_1_base_ref_24
                as unsafe fn(*mut DestroyClosure<TraitsFunctionType>, *mut BaseFunctionType),
        ),
        Some(
            __base_dispatcher_2::<2>::__dispatch_2_base_ref_8
                as unsafe fn(*mut DestroyClosure<TraitsFunctionType>, *mut BaseFunctionType),
        ),
    ],
});

pub static VISIT_ALT_FMATRIX_VARIANT_2: rt::Const<Farray2_4> = rt::Const::new(Farray2_4 {
    __buf: [
        Some(
            __base_dispatcher_2::<0>::__dispatch_0_base_ref_9
                as unsafe fn(*mut DestroyClosure<TraitsTuple>, *mut BaseTuple),
        ),
        Some(
            __base_dispatcher_2::<1>::__dispatch_1_base_ref_9
                as unsafe fn(*mut DestroyClosure<TraitsTuple>, *mut BaseTuple),
        ),
    ],
});

pub static VISIT_ALT_FMATRIX_COPYABLE_ANY_2: rt::Const<Farray3_2> = rt::Const::new(Farray3_2 {
    __buf: [
        Some(
            __base_dispatcher_2::<0>::__dispatch_0_base_ref_2
                as unsafe fn(
                    *mut DestroyClosure<TraitsCopyableAnyCopyableAnyListTuple>,
                    *mut BaseCopyableAnyCopyableAnyListTuple,
                ),
        ),
        Some(
            __base_dispatcher_2::<1>::__dispatch_1_base_ref_2
                as unsafe fn(
                    *mut DestroyClosure<TraitsCopyableAnyCopyableAnyListTuple>,
                    *mut BaseCopyableAnyCopyableAnyListTuple,
                ),
        ),
        Some(
            __base_dispatcher_2::<2>::__dispatch_2_base_ref_2
                as unsafe fn(
                    *mut DestroyClosure<TraitsCopyableAnyCopyableAnyListTuple>,
                    *mut BaseCopyableAnyCopyableAnyListTuple,
                ),
        ),
    ],
});

pub static VISIT_ALT_FMATRIX_COPYABLE_ANY: rt::Const<Farray4> = rt::Const::new(Farray4 {
    __buf: [
        Some(
            __base_dispatcher_2::<0>::__dispatch_0_base_ref
                as unsafe fn(*mut DestroyClosure<TraitsCopyableAnyCopyableAny>, *mut BaseCopyableAnyCopyableAny),
        ),
        Some(
            __base_dispatcher_2::<1>::__dispatch_1_base_ref
                as unsafe fn(*mut DestroyClosure<TraitsCopyableAnyCopyableAny>, *mut BaseCopyableAnyCopyableAny),
        ),
        Some(
            __base_dispatcher_2::<2>::__dispatch_2_base_ref
                as unsafe fn(*mut DestroyClosure<TraitsCopyableAnyCopyableAny>, *mut BaseCopyableAnyCopyableAny),
        ),
        Some(
            __base_dispatcher_2::<3>::__dispatch_3_base_ref
                as unsafe fn(*mut DestroyClosure<TraitsCopyableAnyCopyableAny>, *mut BaseCopyableAnyCopyableAny),
        ),
    ],
});

impl AltElementOfImplCorpusTypeTupleVariantTupleListTuple {
    #[inline]
    pub unsafe fn destroy_0(this: *mut Self) {
        tuple_2::<
            ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
            ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        >::destroy_3(&raw mut (*this).__value);
    }
}

impl AltTupleVariantTupleVariantTupleListTuple {
    #[inline]
    pub unsafe fn destroy_1(this: *mut Self) {
        tuple::<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>::destroy_element_of_impl_corpus_type(
            &raw mut (*this).__value,
        );
    }
}

impl __alt<0, monostate> {
    #[inline]
    pub unsafe fn from_0(p1: in_place_t) -> Self { Self { __value: rt::zeroed!(monostate) } }
}

impl __alt<1, usize> {
    #[inline]
    pub unsafe fn from_1(p1: in_place_t) -> Self { Self { __value: 0 } }
}

impl __alt<2, f64> {
    #[inline]
    pub unsafe fn from_2(p1: in_place_t) -> Self { Self { __value: 0.0 } }
}

impl AltStringBasicString3 {
    #[inline]
    pub unsafe fn construct_from_3(this: *mut Self, p1: in_place_t) {
        <basic_string<i8>>::construct(&raw mut (*this).__value);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionCopyableAny0CopyableAny {
    pub __head: __alt<0, CopyableAny>,
}

impl UnionCopyableAny0CopyableAny {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const self.__head as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut UnionCopyableAny1 { &raw const self.__head as *mut UnionCopyableAny1 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionMonostateUsize {
    pub __tail: UnionUsizeAvailable,
}

impl UnionMonostateUsize {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const self.__tail as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt<0, monostate> { &raw const self.__tail as *mut __alt<0, monostate> }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionElementOfImplCorpusTypeTupleVariantTupleListTuple {
    pub bytes: [u64; 9],
}

impl UnionElementOfImplCorpusTypeTupleVariantTupleListTuple {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const self.bytes as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut AltElementOfImplCorpusTypeTupleVariantTupleListTuple {
        &raw const self.bytes as *mut AltElementOfImplCorpusTypeTupleVariantTupleListTuple
    }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut UnionTupleVariantTupleVariantTupleListTuple {
        &raw const self.bytes as *mut UnionTupleVariantTupleVariantTupleListTuple
    }
}

impl UnionCopyableAny0CopyableAny {
    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self {
        let mut this = Self { __head: rt::room!(__alt<0, CopyableAny>) };
        *this.__dummy() = 0;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

impl UnionMonostateRegexpDFAEdge {
    #[inline]
    pub unsafe fn construct_with_args_regexp_dfa_edge(
        this: *mut Self,
        p1: in_place_index_t<1>,
        __args: *mut VectorRegexpDFAEdgeAllocator,
    ) {
        UnionRegexpDFAEdge::construct_with_args_regexp_dfa_edge(&raw mut (*this).__tail, IN_PLACE_INDEX_0, __args);
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_vector_1(
        p1: in_place_index_t<1>,
        __args: *mut VectorRegexpDFAEdgeAllocator,
    ) -> Self {
        Self {
            __tail: UnionRegexpDFAEdge::new_in_place_index_t_2::<*mut VectorRegexpDFAEdgeAllocator>(
                IN_PLACE_INDEX_0,
                __args,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn construct_with_args_ast_node(
        this: *mut Self,
        p1: in_place_index_t<2>,
        __args: *mut VectorASTNodeAllocator,
    ) {
        UnionRegexpDFAEdge::construct_with_args_ast_node(&raw mut (*this).__tail, IN_PLACE_INDEX_1, __args);
    }
}

impl UnionMonostateUsize {
    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self {
        let mut this = Self { __tail: rt::room!(UnionUsizeAvailable) };
        *this.__dummy() = 0;
        this
    }

    #[inline]
    pub unsafe fn from_in_place_index_t_1(p1: in_place_index_t<1>) -> Self {
        Self { __tail: UnionUsizeAvailable::from_in_place_index_t(IN_PLACE_INDEX_0) }
    }

    #[inline]
    pub unsafe fn from_in_place_index_t_2(p1: in_place_index_t<2>) -> Self {
        Self { __tail: UnionUsizeAvailable::from_in_place_index_t_1(IN_PLACE_INDEX_1) }
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, p1: in_place_index_t<3>) {
        UnionUsizeAvailable::construct(&raw mut (*this).__tail, IN_PLACE_INDEX_2);
    }

    #[inline]
    pub unsafe fn construct_with_args_4(this: *mut Self, p1: in_place_index_t<4>, __args: *const VectorIRObject) {
        UnionUsizeAvailable::construct_with_args_3(&raw mut (*this).__tail, IN_PLACE_INDEX_3, __args);
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_4(p1: in_place_index_t<4>, __args: *mut VectorIRObject) -> Self {
        Self { __tail: UnionUsizeAvailable::new_in_place_index_t(IN_PLACE_INDEX_3, __args) }
    }

    #[inline]
    pub unsafe fn from_in_place_index_t_4(p1: in_place_index_t<4>) -> Self {
        Self { __tail: UnionUsizeAvailable::from_in_place_index_t_3(IN_PLACE_INDEX_3) }
    }

    #[inline]
    pub unsafe fn from_in_place_index_t(p1: in_place_index_t<0>) -> Self {
        let mut this = Self { __tail: rt::room!(UnionUsizeAvailable) };
        *this.__head() = __alt::<0, monostate>::from_0(IN_PLACE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

impl UnionElementOfImplCorpusTypeTupleVariantTupleListTuple {
    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self {
        let mut this = Self { bytes: [0; 9] };
        *this.__dummy() = 0;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

impl UnionTupleListTupleVariantTupleListTuple0 {
    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self {
        let mut this =
            Self { __head: rt::room!(AltTupleListTupleVariantTupleListTuple0), _of: std::marker::PhantomData };
        *this.__dummy() = 0;
        this
    }
}

impl UnionFunctionType {
    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self {
        let mut this = Self { __head: rt::room!(__alt<0, FunctionType>), _of: std::marker::PhantomData };
        *this.__dummy() = 0;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

impl UnionRegexpDFAEdge {
    #[inline]
    pub unsafe fn construct_with_args_ast_node(
        this: *mut Self,
        p1: in_place_index_t<1>,
        __args: *mut VectorASTNodeAllocator,
    ) {
        UnionASTNode::construct_ast_node((*this).__tail(), IN_PLACE_INDEX_0, __args);
    }

    #[inline]
    pub unsafe fn construct_with_args_regexp_dfa_edge(
        this: *mut Self,
        p1: in_place_index_t<0>,
        __args: *mut VectorRegexpDFAEdgeAllocator,
    ) {
        __alt::<1, VectorRegexpDFAEdgeAllocator>::construct_vector_ref(&raw mut (*this).__head, IN_PLACE, __args);
    }
}

impl UnionUsizeAvailable {
    #[inline]
    pub unsafe fn from_in_place_index_t_1(p1: in_place_index_t<1>) -> Self {
        Self { __tail: UnionF64::from_in_place_index_t_2(IN_PLACE_INDEX_0), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, p1: in_place_index_t<2>) {
        UnionF64::construct(&raw mut (*this).__tail, IN_PLACE_INDEX_1);
    }

    #[inline]
    pub unsafe fn from_in_place_index_t_3(p1: in_place_index_t<3>) -> Self {
        Self { __tail: UnionF64::from_in_place_index_t(IN_PLACE_INDEX_2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_in_place_index_t(p1: in_place_index_t<0>) -> Self {
        let mut this = Self { __tail: rt::room!(UnionF64), _of: std::marker::PhantomData };
        *this.__head() = __alt::<1, usize>::from_1(IN_PLACE);
        this
    }
}

impl UnionF64 {
    #[inline]
    pub unsafe fn construct(this: *mut Self, p1: in_place_index_t<1>) {
        UnionStringBasicString3::construct(&raw mut (*this).__tail, IN_PLACE_INDEX_0);
    }
}

impl UnionASTNode {
    #[inline]
    pub unsafe fn construct_ast_node(this: *mut Self, p1: in_place_index_t<0>, __args: *mut VectorASTNodeAllocator) {
        __alt::<2, VectorASTNodeAllocator>::construct_vector_ref(&raw mut (*this).__head, IN_PLACE, __args);
    }
}

impl UnionStringBasicString3 {
    #[inline]
    pub unsafe fn construct(this: *mut Self, p1: in_place_index_t<0>) {
        AltStringBasicString3::construct_from_3(&raw mut (*this).__head, IN_PLACE);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseMonostateUsize {
    pub __data: UnionMonostateUsize,
    pub __index: u8,
}

impl BaseMonostateUsize {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UnionMonostateUsize::destroy(&raw mut (*this).__data); }

    #[inline]
    pub unsafe fn new(__tag: __valueless_t) -> Self { Self { __data: UnionMonostateUsize::new(__tag), __index: 255 } }

    #[inline]
    pub unsafe fn from_in_place_index_t_0(p1: in_place_index_t<0>) -> Self {
        Self { __data: UnionMonostateUsize::from_in_place_index_t(IN_PLACE_INDEX_0), __index: 0 }
    }

    #[inline]
    pub unsafe fn from_in_place_index_t_1(p1: in_place_index_t<1>, __args: usize) -> Self {
        Self { __data: UnionMonostateUsize::new_in_place_index_t(IN_PLACE_INDEX_1, __args), __index: 1 }
    }

    #[inline]
    pub unsafe fn from_in_place_index_t_2(p1: in_place_index_t<2>, __args: f64) -> Self {
        Self { __data: UnionMonostateUsize::new_in_place_index_t_2(IN_PLACE_INDEX_2, __args), __index: 2 }
    }

    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool { Self::index(this) == VARIANT_NPOS }

    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        if (*this).__index == 255 { VARIANT_NPOS } else { (*this).__index as usize }
    }

    #[inline]
    pub unsafe fn __as_base(this: *mut Self) -> *mut Self { this }

    #[inline]
    pub unsafe fn __as_base_2(this: *mut Self) -> *mut Self { this }

    #[inline]
    pub unsafe fn __as_base_const(this: *const Self) -> *const Self { this }
}

impl BaseTuple {
    #[inline]
    pub unsafe fn new(__tag: __valueless_t) -> Self {
        Self {
            __data: UnionTupleListTupleVariantTupleListTuple0::new(__tag),
            __index: 255,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __as_base_2(this: *mut Self) -> *mut Self { this }
}

impl BaseCopyableAnyCopyableAny {
    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t<1>, __args: *mut CopyableAny) -> Self {
        Self {
            __data: UnionCopyableAny0CopyableAny::new_in_place_index_t::<*mut CopyableAny>(IN_PLACE_INDEX_1, __args),
            __index: 1,
            _of: std::marker::PhantomData,
        }
    }
}

impl BaseCopyableAnyCopyableAnyListTuple {
    #[inline]
    pub unsafe fn construct_string(this: *mut Self, p1: in_place_index_t<2>, __args: *mut tuple<ListString>) {
        UnionCopyableAny0CopyableAnyListTuple::construct_with_args::<*mut tuple<ListString>>(
            &raw mut (*this).__data,
            IN_PLACE_INDEX_2,
            __args,
        );
        (*this).__index = 2;
    }
}

impl BaseMonostateRegexpDFAEdge {
    #[inline]
    pub unsafe fn from_in_place_index_t_available(p1: in_place_index_t<0>) -> Self {
        Self {
            __data: UnionMonostateRegexpDFAEdge::from_in_place_index_t_2(IN_PLACE_INDEX_0),
            __index: 0,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn construct_ast_node(this: *mut Self, p1: in_place_index_t<2>, __args: *mut VectorASTNodeAllocator) {
        UnionMonostateRegexpDFAEdge::construct_with_args_ast_node(&raw mut (*this).__data, IN_PLACE_INDEX_2, __args);
        (*this).__index = 2;
    }
}

impl BaseElementOfImplCorpusTypeTupleVariantTupleListTuple {
    #[inline]
    pub unsafe fn construct_element_of_impl_corpus_type(
        this: *mut Self,
        p1: in_place_index_t<0>,
        __args: *mut tuple_2<
            ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
            ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        >,
    ) {
        UnionElementOfImplCorpusTypeTupleVariantTupleListTuple::construct_element_of_impl_corpus_type::<
            *mut tuple_2<
                ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
                ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
            >,
        >(&raw mut (*this).__data, IN_PLACE_INDEX_0, __args);
        (*this).__index = 0;
    }
}

impl BaseI8 {
    #[inline]
    pub unsafe fn from_in_place_index_t_i8(p1: in_place_index_t<1>, __args: ElementOfImplCorpusType) -> Self {
        Self { __data: UnionI8::new(IN_PLACE_INDEX_1, __args), __index: 1, _of: std::marker::PhantomData }
    }
}

impl DtorElementOfImplCorpusType {
    #[inline]
    pub unsafe fn new_i8(p1: in_place_index_t<1>, p2: ElementOfImplCorpusType) -> Self {
        Self { base: BaseI8::from_in_place_index_t_i8(p1, p2), _of: std::marker::PhantomData }
    }
}

impl DtorTriviallyAvailable<TraitsElementOfImplCorpusType, BaseElementOfImplCorpusTypeElementOfImplCorpusType> {
    #[inline]
    pub unsafe fn __destroy_element_of_impl_corpus_type(this: *mut Self) { (*this).base.__index = 255; }
}

impl __dtor<TraitsMonostateUsize, BaseMonostateUsize> {
    #[inline]
    pub unsafe fn __destroy_monostate(this: *mut Self) {
        if !BaseMonostateUsize::valueless_by_exception(this as *const BaseMonostateUsize) {
            VisitationBase::__visit_alt_monostate_2(
                &mut DestroyClosure::<TraitsMonostateUsize> { _empty: 0, _of: std::marker::PhantomData },
                this,
            );
        }
        (*this).base.__index = 255;
    }
}

impl DestroyClosure<TraitsElementOfImplCorpusTypeTupleVariantTupleListTuple> {
    #[inline]
    pub unsafe fn call_element_of_impl_corpus_type(
        this: *const Self,
        __alt: *mut AltElementOfImplCorpusTypeTupleVariantTupleListTuple,
    ) {
        AltElementOfImplCorpusTypeTupleVariantTupleListTuple::destroy_0(__alt);
    }

    #[inline]
    pub unsafe fn call_element_of_impl_corpus_type_2(
        this: *const Self,
        __alt: *mut AltTupleVariantTupleVariantTupleListTuple,
    ) {
        AltTupleVariantTupleVariantTupleListTuple::destroy_1(__alt);
    }
}

impl CtorI8Traits {
    #[inline]
    pub unsafe fn new_in_place_index_t_i8(p1: in_place_index_t<1>, p2: ElementOfImplCorpusType) -> Self {
        Self { base: DtorElementOfImplCorpusType::new_i8(p1, p2), _of: std::marker::PhantomData }
    }
}

impl CtorMonostateUsize {
    #[inline]
    pub unsafe fn __generic_construct_monostate___traits___copy_constructor(
        __lhs: *mut Self,
        __rhs: *const __copy_constructor<TraitsMonostateUsize, BaseMonostateUsize>,
    ) {
        __dtor::<TraitsMonostateUsize, BaseMonostateUsize>::__destroy_monostate(
            __lhs as *mut __dtor<TraitsMonostateUsize, BaseMonostateUsize>,
        );
        if !BaseMonostateUsize::valueless_by_exception(&raw const (*__rhs).base.base.base.base) {
            let rhs_index = BaseMonostateUsize::index(&raw const (*__rhs).base.base.base.base);
            VisitationBase::__visit_alt_at_monostate___traits___copy_constructor_2(
                rhs_index,
                &mut CtorGenericConstructClosureString { __lhs, _of: std::marker::PhantomData },
                __rhs,
            );
            (*__lhs).base.base.__index = rhs_index as u8;
        }
    }

    #[inline]
    pub unsafe fn __generic_construct_monostate___traits___move_constructor(
        __lhs: *mut Self,
        __rhs: *mut __move_constructor<TraitsMonostateUsize, BaseMonostateUsize>,
    ) {
        __dtor::<TraitsMonostateUsize, BaseMonostateUsize>::__destroy_monostate(
            __lhs as *mut __dtor<TraitsMonostateUsize, BaseMonostateUsize>,
        );
        if !BaseMonostateUsize::valueless_by_exception(__rhs as *const BaseMonostateUsize) {
            let rhs_index = BaseMonostateUsize::index(__rhs as *const BaseMonostateUsize);
            VisitationBase::__visit_alt_at_monostate___traits___move_constructor_2(
                rhs_index,
                &mut CtorGenericConstructClosureUsize { __lhs, _of: std::marker::PhantomData },
                __rhs,
            );
            (*__lhs).base.base.__index = rhs_index as u8;
        }
    }
}

impl CtorElementOfImplCorpusTypeTupleVariantTupleListTupleTraits {
    #[inline]
    pub unsafe fn __generic_construct_variant(
        __lhs: *mut Self,
        __rhs: *const __copy_constructor<
            TraitsElementOfImplCorpusTypeTupleVariantTupleListTuple,
            BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
        >,
    ) {
        __dtor::<
            TraitsElementOfImplCorpusTypeTupleVariantTupleListTuple,
            BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
        >::__destroy(
            __lhs
                as *mut __dtor<
                    TraitsElementOfImplCorpusTypeTupleVariantTupleListTuple,
                    BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
                >,
        );
        if !BaseElementOfImplCorpusTypeTupleVariantTupleListTuple::valueless_by_exception(
            __rhs as *const BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
        ) {
            let rhs_index = BaseElementOfImplCorpusTypeTupleVariantTupleListTuple::index(
                __rhs as *const BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
            );
            VisitationBase::__visit_alt_at_variant(
                rhs_index,
                &mut CtorGenericConstructClosureElementOfImplCorpusTypeTupleVariantTupleList {
                    __lhs,
                    _of: std::marker::PhantomData,
                },
                __rhs,
            );
            (*__lhs).base.base.__index = rhs_index as u8;
        }
    }
}

impl CtorList {
    #[inline]
    pub unsafe fn __generic_construct_variant(
        __lhs: *mut Self,
        __rhs: *const __copy_constructor<TraitsTuple, BaseTuple>,
    ) {
        __dtor::<TraitsTuple, BaseTuple>::__destroy_3(__lhs as *mut __dtor<TraitsTuple, BaseTuple>);
        if !BaseTuple::valueless_by_exception(&raw const (*__rhs).base.base.base.base) {
            let rhs_index = BaseTuple::index(&raw const (*__rhs).base.base.base.base);
            VisitationBase::__visit_alt_at_variant_2(
                rhs_index,
                &mut CtorGenericConstructClosureElementOfImplCorpusType { __lhs },
                __rhs,
            );
            (*__lhs).base.base.__index = rhs_index as u8;
        }
    }

    #[inline]
    pub unsafe fn __generic_construct_tuple(__lhs: *mut Self, __rhs: *mut __move_constructor<TraitsTuple, BaseTuple>) {
        __dtor::<TraitsTuple, BaseTuple>::__destroy_3(__lhs as *mut __dtor<TraitsTuple, BaseTuple>);
        if !BaseTuple::valueless_by_exception(__rhs as *const BaseTuple) {
            let rhs_index = BaseTuple::index(__rhs as *const BaseTuple);
            VisitationBase::__visit_alt_at_tuple_2(
                rhs_index,
                &mut CtorGenericConstructClosureTupleListTupleVariantTupleListTuple { __lhs },
                __rhs,
            );
            (*__lhs).base.base.__index = rhs_index as u8;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CtorGenericConstructClosureElementOfImplCorpusType {
    pub __lhs: *mut CtorList,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CtorGenericConstructClosureTupleListTupleVariantTupleListTuple {
    pub __lhs: *mut CtorList,
}

impl CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsCopyConstructor {
    #[inline]
    pub unsafe fn call_copyable_any_traits_copy_constructor_copyable_any(
        this: *const Self,
        __rhs_alt: *const __alt<0, CopyableAny>,
    ) {
        __construct_at_ptr_ptr_3::<
            UnionCopyableAny0CopyableAny,
            in_place_index_t<0>,
            *const CopyableAny,
            *const CopyableAny,
        >(&raw mut (*(*this).__lhs).base.base.__data, IN_PLACE_INDEX_0, &raw const (*__rhs_alt).__value);
    }

    #[inline]
    pub unsafe fn call_copyable_any_traits_copy_constructor_copyable_any_2(
        this: *const Self,
        __rhs_alt: *const __alt<1, CopyableAny>,
    ) {
        __construct_at_in_place_index_t_union::<UnionCopyableAny0CopyableAny, 1, *const CopyableAny, *const CopyableAny>(
            &raw mut (*(*this).__lhs).base.base.__data,
            IN_PLACE_INDEX_1,
            &raw const (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call_copyable_any_traits_copy_constructor_copyable_any_3(
        this: *const Self,
        __rhs_alt: *const __alt<2, CopyableAny>,
    ) {
        __construct_at_in_place_index_t_union::<UnionCopyableAny0CopyableAny, 2, *const CopyableAny, *const CopyableAny>(
            &raw mut (*(*this).__lhs).base.base.__data,
            IN_PLACE_INDEX_2,
            &raw const (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call_copyable_any_traits_copy_constructor_copyable_any_4(
        this: *const Self,
        __rhs_alt: *const __alt<3, CopyableAny>,
    ) {
        __construct_at_in_place_index_t_union::<UnionCopyableAny0CopyableAny, 3, *const CopyableAny, *const CopyableAny>(
            &raw mut (*(*this).__lhs).base.base.__data,
            IN_PLACE_INDEX_3,
            &raw const (*__rhs_alt).__value,
        );
    }
}

impl CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsMoveConstructor {
    #[inline]
    pub unsafe fn call_copyable_any_traits_move_constructor_copyable_any(
        this: *const Self,
        __rhs_alt: *mut __alt<0, CopyableAny>,
    ) {
        __construct_at_ptr_ptr_3::<UnionCopyableAny0CopyableAny, in_place_index_t<0>, *mut CopyableAny, CopyableAny>(
            &raw mut (*(*this).__lhs).base.base.__data,
            IN_PLACE_INDEX_0,
            &raw mut (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call_copyable_any_traits_move_constructor_copyable_any_2(
        this: *const Self,
        __rhs_alt: *mut __alt<1, CopyableAny>,
    ) {
        __construct_at_in_place_index_t_union::<UnionCopyableAny0CopyableAny, 1, *mut CopyableAny, CopyableAny>(
            &raw mut (*(*this).__lhs).base.base.__data,
            IN_PLACE_INDEX_1,
            &raw mut (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call_copyable_any_traits_move_constructor_copyable_any_3(
        this: *const Self,
        __rhs_alt: *mut __alt<2, CopyableAny>,
    ) {
        __construct_at_in_place_index_t_union::<UnionCopyableAny0CopyableAny, 2, *mut CopyableAny, CopyableAny>(
            &raw mut (*(*this).__lhs).base.base.__data,
            IN_PLACE_INDEX_2,
            &raw mut (*__rhs_alt).__value,
        );
    }
}

impl CtorGenericConstructClosureCopyableAnyList {
    #[inline]
    pub unsafe fn call_copyable_any_traits_copy_constructor_copyable_any_list_tuple(
        this: *const Self,
        __rhs_alt: *const __alt<0, CopyableAny>,
    ) {
        __construct_at_ptr_ptr_3::<
            UnionCopyableAny0CopyableAnyListTuple,
            in_place_index_t<0>,
            *const CopyableAny,
            *const CopyableAny,
        >(&raw mut (*(*this).__lhs).base.base.__data, IN_PLACE_INDEX_0, &raw const (*__rhs_alt).__value);
    }
}

impl CtorGenericConstructClosureCopyableAnyListTuple {
    #[inline]
    pub unsafe fn call_copyable_any_traits_move_constructor_copyable_any_list_tuple(
        this: *const Self,
        __rhs_alt: *mut AltStringTupleListTuple,
    ) {
        __construct_at_in_place_index_t_union_2::<
            UnionCopyableAny0CopyableAnyListTuple,
            2,
            *mut tuple<ListString>,
            tuple<ListString>,
        >(&raw mut (*(*this).__lhs).base.base.__data, IN_PLACE_INDEX_2, &raw mut (*__rhs_alt).__value);
    }
}

impl CtorGenericConstructClosureString {
    #[inline]
    pub unsafe fn call_monostate___traits___copy_constructor(
        this: *const Self,
        __rhs_alt: *const AltStringBasicString3,
    ) {
        __construct_at_in_place_index_t_union_2::<
            UnionMonostateUsize,
            3,
            *const basic_string<i8>,
            *const basic_string<i8>,
        >(&raw mut (*(*this).__lhs).base.base.__data, IN_PLACE_INDEX_3, &raw const (*__rhs_alt).__value);
    }

    #[inline]
    pub unsafe fn call_monostate___traits___copy_constructor_2(
        this: *const Self,
        __rhs_alt: *const __alt<4, VectorIRObject>,
    ) {
        __construct_at_in_place_index_t_union_2::<UnionMonostateUsize, 4, *const VectorIRObject, *const VectorIRObject>(
            &raw mut (*(*this).__lhs).base.base.__data,
            IN_PLACE_INDEX,
            &raw const (*__rhs_alt).__value,
        );
    }
}

impl CtorGenericConstructClosureUsize {
    #[inline]
    pub unsafe fn call_monostate___traits___move_constructor(this: *const Self, __rhs_alt: *mut AltStringBasicString3) {
        __construct_at_in_place_index_t_union_2::<UnionMonostateUsize, 3, *mut basic_string<i8>, basic_string<i8>>(
            &raw mut (*(*this).__lhs).base.base.__data,
            IN_PLACE_INDEX_3,
            &raw mut (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call_monostate___traits___move_constructor_2(
        this: *const Self,
        __rhs_alt: *mut __alt<4, VectorIRObject>,
    ) {
        __construct_at_in_place_index_t_union::<UnionMonostateUsize, 4, *mut VectorIRObject, VectorIRObject>(
            &raw mut (*(*this).__lhs).base.base.__data,
            IN_PLACE_INDEX,
            &raw mut (*__rhs_alt).__value,
        );
    }
}

impl CtorGenericConstructClosureTupleVariantTupleVariantTupleListTuple {
    #[inline]
    pub unsafe fn call_tuple(this: *const Self, __rhs_alt: *mut AltElementOfImplCorpusTypeTupleVariantTupleListTuple) {
        __construct_at_in_place_index_t_union_3::<
            UnionElementOfImplCorpusTypeTupleVariantTupleListTuple,
            *mut tuple_2<
                ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
                ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
            >,
            tuple_2<
                ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
                ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
            >,
        >(&raw mut (*(*this).__lhs).base.base.__data, IN_PLACE_INDEX_0, &raw mut (*__rhs_alt).__value);
    }
}

impl CtorGenericConstructClosureElementOfImplCorpusType {
    #[inline]
    pub unsafe fn call(this: *const Self, __rhs_alt: *const AltTupleListTupleVariantTupleListTuple0) {
        __construct_at_in_place_index_t_union_3::<
            UnionTupleListTupleVariantTupleListTuple0,
            *const tuple_2<ListVariant, ElementOfImplCorpusType>,
            *const tuple_2<ListVariant, ElementOfImplCorpusType>,
        >(&raw mut (*(*this).__lhs).base.base.__data, IN_PLACE_INDEX_0, &raw const (*__rhs_alt).__value);
    }

    #[inline]
    pub unsafe fn call_2(this: *const Self, __rhs_alt: *const AltTupleListTupleVariantTupleListTuple1) {
        __construct_at_in_place_index_t_union_2::<
            UnionTupleListTupleVariantTupleListTuple0,
            1,
            *const tuple_2<ListVariant, ElementOfImplCorpusType>,
            *const tuple_2<ListVariant, ElementOfImplCorpusType>,
        >(&raw mut (*(*this).__lhs).base.base.__data, IN_PLACE_INDEX_1, &raw const (*__rhs_alt).__value);
    }
}

impl CtorGenericConstructClosureTupleListTupleVariantTupleListTuple {
    #[inline]
    pub unsafe fn call(this: *const Self, __rhs_alt: *mut AltTupleListTupleVariantTupleListTuple0) {
        __construct_at_in_place_index_t_union_3::<
            UnionTupleListTupleVariantTupleListTuple0,
            *mut tuple_2<ListVariant, ElementOfImplCorpusType>,
            tuple_2<ListVariant, ElementOfImplCorpusType>,
        >(&raw mut (*(*this).__lhs).base.base.__data, IN_PLACE_INDEX_0, &raw mut (*__rhs_alt).__value);
    }

    #[inline]
    pub unsafe fn call_2(this: *const Self, __rhs_alt: *mut AltTupleListTupleVariantTupleListTuple1) {
        __construct_at_in_place_index_t_union_2::<
            UnionTupleListTupleVariantTupleListTuple0,
            1,
            *mut tuple_2<ListVariant, ElementOfImplCorpusType>,
            tuple_2<ListVariant, ElementOfImplCorpusType>,
        >(&raw mut (*(*this).__lhs).base.base.__data, IN_PLACE_INDEX_1, &raw mut (*__rhs_alt).__value);
    }
}

impl MoveConstructorElementOfImplCorpusType {
    #[inline]
    pub unsafe fn new_i8(p1: in_place_index_t<1>, p2: ElementOfImplCorpusType) -> Self {
        Self { base: CtorI8Traits::new_in_place_index_t_i8(p1, p2), _of: std::marker::PhantomData }
    }
}

impl __move_constructor<TraitsMonostateUsize, BaseMonostateUsize> {
    #[inline]
    pub unsafe fn construct_move_monostate(this: *mut Self, __that: *mut Self) {
        let made = Self::new::<__valueless_t>(__valueless_t { _empty: 0 });
        rt::copy_bytes(
            this as *mut u8,
            &raw const made as *const u8,
            offset_of!(Self, base.base.base.__index) + size_of::<u8>(),
        );
        CtorMonostateUsize::__generic_construct_monostate___traits___move_constructor(
            this as *mut CtorMonostateUsize,
            __that,
        );
    }
}

impl __move_constructor<TraitsTuple, BaseTuple> {
    #[inline]
    pub unsafe fn construct_move_list(this: *mut Self, __that: *mut Self) {
        let made = Self::new::<__valueless_t>(__valueless_t { _empty: 0 });
        rt::copy_bytes(
            this as *mut u8,
            &raw const made as *const u8,
            offset_of!(Self, base.base.base.__index) + size_of::<u8>(),
        );
        CtorList::__generic_construct_tuple(this as *mut CtorList, __that);
    }
}

impl CopyConstructorElementOfImplCorpusType {
    #[inline]
    pub unsafe fn new_i8(p1: in_place_index_t<1>, p2: ElementOfImplCorpusType) -> Self {
        Self { base: MoveConstructorElementOfImplCorpusType::new_i8(p1, p2), _of: std::marker::PhantomData }
    }
}

impl __copy_constructor<TraitsMonostateUsize, BaseMonostateUsize> {
    #[inline]
    pub unsafe fn construct_copy_monostate(this: *mut Self, __that: *const Self) {
        let made = Self::new::<__valueless_t>(__valueless_t { _empty: 0 });
        rt::copy_bytes(
            this as *mut u8,
            &raw const made as *const u8,
            offset_of!(Self, base.base.base.base.__index) + size_of::<u8>(),
        );
        CtorMonostateUsize::__generic_construct_monostate___traits___copy_constructor(
            &raw mut (*this).base.base,
            __that,
        );
    }
}

impl
    __copy_constructor<
        TraitsElementOfImplCorpusTypeTupleVariantTupleListTuple,
        BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
    >
{
    #[inline]
    pub unsafe fn construct_copy_element_of_impl_corpus_type(this: *mut Self, __that: *const Self) {
        let made = Self::new::<__valueless_t>(__valueless_t { _empty: 0 });
        rt::copy_bytes(
            this as *mut u8,
            &raw const made as *const u8,
            offset_of!(Self, base.base.base.base.__index) + size_of::<u8>(),
        );
        CtorElementOfImplCorpusTypeTupleVariantTupleListTupleTraits::__generic_construct_variant(
            this as *mut CtorElementOfImplCorpusTypeTupleVariantTupleListTupleTraits,
            __that,
        );
    }
}

impl __copy_constructor<TraitsTuple, BaseTuple> {
    #[inline]
    pub unsafe fn construct_copy_list(this: *mut Self, __that: *const Self) {
        let made = Self::new::<__valueless_t>(__valueless_t { _empty: 0 });
        rt::copy_bytes(
            this as *mut u8,
            &raw const made as *const u8,
            offset_of!(Self, base.base.base.base.__index) + size_of::<u8>(),
        );
        CtorList::__generic_construct_variant(&raw mut (*this).base.base, __that);
    }
}

impl AssignmentI8Traits {
    #[inline]
    pub unsafe fn with__i8(p1: in_place_index_t<1>, p2: ElementOfImplCorpusType) -> Self {
        Self { base: CopyConstructorElementOfImplCorpusType::new_i8(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __emplace_element_of_impl_corpus_type_i8(
        this: *mut Self,
        __args: *mut ElementOfImplCorpusType,
    ) -> *mut ElementOfImplCorpusType {
        DtorElementOfImplCorpusType::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_union_element_of_impl_corpus_type(
            &raw mut (*this).base.base.base.base.base.__data,
            IN_PLACE_INDEX_1,
            *__args,
        );
        (*this).base.base.base.base.base.__index = 1;
        &raw mut (*AccessBase::__get_alt_traits___assignment_ref_1::<i8, ElementOfImplCorpusType, UnionI8>(this))
            .__value
    }
}

impl AssignmentElementOfImplCorpusTypeTupleVariantTupleListTupleTraits {
    #[inline]
    pub unsafe fn construct_copy_element_of_impl_corpus_type(this: *mut Self, p1: *const Self) {
        __copy_constructor::<
            TraitsElementOfImplCorpusTypeTupleVariantTupleListTuple,
            BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
        >::construct_copy_element_of_impl_corpus_type(
            this as *mut __copy_constructor<
                TraitsElementOfImplCorpusTypeTupleVariantTupleListTuple,
                BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
            >,
            p1 as *const __copy_constructor<
                TraitsElementOfImplCorpusTypeTupleVariantTupleListTuple,
                BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
            >,
        );
    }
}

impl AssignmentCopyableAnyCopyableAny {
    #[inline]
    pub unsafe fn __emplace_copyable_any_0(this: *mut Self, __args: *mut CopyableAny) -> *mut CopyableAny {
        __dtor::<TraitsCopyableAnyCopyableAny, BaseCopyableAnyCopyableAny>::__destroy_2(
            &raw mut (*this).base.base.base.base,
        );
        __construct_at_ptr_ptr_3::<UnionCopyableAny0CopyableAny, in_place_index_t<0>, *mut CopyableAny, CopyableAny>(
            &raw mut (*this).base.base.base.base.base.__data,
            IN_PLACE_INDEX_0,
            __args,
        );
        (*this).base.base.base.base.base.__index = 0;
        &raw mut (*AccessBase::__get_alt_traits___assignment_ref_0_2::<
            CopyableAny,
            CopyableAny,
            CopyableAny,
            CopyableAny,
            UnionCopyableAny0CopyableAny,
        >(this))
        .__value
    }

    #[inline]
    pub unsafe fn __emplace_copyable_any_1(this: *mut Self, __args: *mut CopyableAny) -> *mut CopyableAny {
        __dtor::<TraitsCopyableAnyCopyableAny, BaseCopyableAnyCopyableAny>::__destroy_2(
            &raw mut (*this).base.base.base.base,
        );
        __construct_at_in_place_index_t_union::<UnionCopyableAny0CopyableAny, 1, *mut CopyableAny, CopyableAny>(
            &raw mut (*this).base.base.base.base.base.__data,
            IN_PLACE_INDEX_1,
            __args,
        );
        (*this).base.base.base.base.base.__index = 1;
        &raw mut (*AccessBase::__get_alt_traits___assignment_ref_1_2::<
            CopyableAny,
            CopyableAny,
            CopyableAny,
            CopyableAny,
            UnionCopyableAny0CopyableAny,
            (),
        >(this))
        .__value
    }

    #[inline]
    pub unsafe fn __emplace_copyable_any_2(this: *mut Self, __args: *mut CopyableAny) -> *mut CopyableAny {
        __dtor::<TraitsCopyableAnyCopyableAny, BaseCopyableAnyCopyableAny>::__destroy_2(
            &raw mut (*this).base.base.base.base,
        );
        __construct_at_in_place_index_t_union::<UnionCopyableAny0CopyableAny, 2, *mut CopyableAny, CopyableAny>(
            &raw mut (*this).base.base.base.base.base.__data,
            IN_PLACE_INDEX_2,
            __args,
        );
        (*this).base.base.base.base.base.__index = 2;
        &raw mut (*AccessBase::__get_alt_traits___assignment_ref_2::<
            CopyableAny,
            CopyableAny,
            CopyableAny,
            CopyableAny,
            UnionCopyableAny0CopyableAny,
            UnionCopyableAny2,
            (),
        >(this))
        .__value
    }
}

impl AssignmentCopyableAnyCopyableAnyListTuple {
    #[inline]
    pub unsafe fn __emplace_copyable_any_list_tuple(
        this: *mut Self,
        __args: *mut tuple<ListCopyableAny>,
    ) -> *mut tuple<ListCopyableAny> {
        __dtor::<TraitsCopyableAnyCopyableAnyListTuple, BaseCopyableAnyCopyableAnyListTuple>::__destroy(
            &raw mut (*this).base.base.base.base,
        );
        __construct_at_in_place_index_t_union_2::<
            UnionCopyableAny0CopyableAnyListTuple,
            1,
            *mut tuple<ListCopyableAny>,
            tuple<ListCopyableAny>,
        >(&raw mut (*this).base.base.base.base.base.__data, IN_PLACE_INDEX_1, __args);
        (*this).base.base.base.base.base.__index = 1;
        &raw mut (*AccessBase::__get_alt_traits___assignment_ref_1_3::<
            CopyableAny,
            tuple<ListCopyableAny>,
            tuple<ListString>,
            UnionCopyableAny0CopyableAnyListTuple,
            (),
        >(this))
        .__value
    }

    #[inline]
    pub unsafe fn __emplace_string(this: *mut Self, __args: *mut tuple<ListString>) -> *mut tuple<ListString> {
        __dtor::<TraitsCopyableAnyCopyableAnyListTuple, BaseCopyableAnyCopyableAnyListTuple>::__destroy(
            &raw mut (*this).base.base.base.base,
        );
        __construct_at_in_place_index_t_union_2::<
            UnionCopyableAny0CopyableAnyListTuple,
            2,
            *mut tuple<ListString>,
            tuple<ListString>,
        >(&raw mut (*this).base.base.base.base.base.__data, IN_PLACE_INDEX_2, __args);
        (*this).base.base.base.base.base.__index = 2;
        &raw mut (*AccessBase::__get_alt_traits___assignment_ref_2_2::<
            CopyableAny,
            tuple<ListCopyableAny>,
            tuple<ListString>,
            UnionCopyableAny0CopyableAnyListTuple,
            (),
        >(this))
        .__value
    }
}

impl AssignmentElementOfImplCorpusTypeTraitsElementOfImplCorpusType {
    #[inline]
    pub unsafe fn __emplace_element_of_impl_corpus_type_element_of_impl_corpus_type_traits_0(
        this: *mut Self,
        __args: *mut ElementOfImplCorpusType,
    ) -> *mut ElementOfImplCorpusType {
        DtorTriviallyAvailable::<TraitsElementOfImplCorpusType, BaseElementOfImplCorpusTypeElementOfImplCorpusType>::__destroy_element_of_impl_corpus_type(this as *mut DtorTriviallyAvailable<TraitsElementOfImplCorpusType, BaseElementOfImplCorpusTypeElementOfImplCorpusType>);
        __construct_at_ptr_ptr_3::<
            UnionElementOfImplCorpusTypeElementOfImplCorpusType,
            in_place_index_t<0>,
            ElementOfImplCorpusType,
            ElementOfImplCorpusType,
        >(
            &raw mut (*(this as *mut BaseElementOfImplCorpusTypeElementOfImplCorpusType)).__data,
            IN_PLACE_INDEX_0,
            *__args,
        );
        (*(this as *mut BaseElementOfImplCorpusTypeElementOfImplCorpusType)).__index = 0;
        &raw mut (*AccessBase::__get_alt_ref_0::<
            Self,
            ElementOfImplCorpusType,
            UnionElementOfImplCorpusTypeElementOfImplCorpusType,
            0,
            ElementOfImplCorpusType,
            TupleElementOfImplCorpusTypeU8U8,
        >(this))
        .__value
    }

    #[inline]
    pub unsafe fn __emplace_element_of_impl_corpus_type_element_of_impl_corpus_type_traits_1(
        this: *mut Self,
        __args: *mut ElementOfImplCorpusType,
    ) -> *mut ElementOfImplCorpusType {
        DtorTriviallyAvailable::<TraitsElementOfImplCorpusType, BaseElementOfImplCorpusTypeElementOfImplCorpusType>::__destroy_element_of_impl_corpus_type(this as *mut DtorTriviallyAvailable<TraitsElementOfImplCorpusType, BaseElementOfImplCorpusTypeElementOfImplCorpusType>);
        __construct_at_in_place_index_t_union::<
            UnionElementOfImplCorpusTypeElementOfImplCorpusType,
            1,
            ElementOfImplCorpusType,
            ElementOfImplCorpusType,
        >(
            &raw mut (*(this as *mut BaseElementOfImplCorpusTypeElementOfImplCorpusType)).__data,
            IN_PLACE_INDEX_1,
            *__args,
        );
        (*(this as *mut BaseElementOfImplCorpusTypeElementOfImplCorpusType)).__index = 1;
        &raw mut (*AccessBase::__get_alt_ref_1::<
            Self,
            ElementOfImplCorpusType,
            UnionElementOfImplCorpusTypeElementOfImplCorpusType,
            0,
            ElementOfImplCorpusType,
            TupleElementOfImplCorpusTypeU8U8,
        >(this))
        .__value
    }

    #[inline]
    pub unsafe fn __emplace_element_of_impl_corpus_type_tuple(
        this: *mut Self,
        __args: *mut TupleElementOfImplCorpusTypeU8U8,
    ) -> *mut TupleElementOfImplCorpusTypeU8U8 {
        DtorTriviallyAvailable::<TraitsElementOfImplCorpusType, BaseElementOfImplCorpusTypeElementOfImplCorpusType>::__destroy_element_of_impl_corpus_type(this as *mut DtorTriviallyAvailable<TraitsElementOfImplCorpusType, BaseElementOfImplCorpusTypeElementOfImplCorpusType>);
        __construct_at_in_place_index_t_union::<
            UnionElementOfImplCorpusTypeElementOfImplCorpusType,
            2,
            *mut TupleElementOfImplCorpusTypeU8U8,
            TupleElementOfImplCorpusTypeU8U8,
        >(
            &raw mut (*(this as *mut BaseElementOfImplCorpusTypeElementOfImplCorpusType)).__data,
            IN_PLACE_INDEX_2,
            __args,
        );
        (*(this as *mut BaseElementOfImplCorpusTypeElementOfImplCorpusType)).__index = 2;
        &raw mut (*AccessBase::__get_alt_ref_2::<
            Self,
            TupleElementOfImplCorpusTypeU8U8,
            UnionElementOfImplCorpusTypeElementOfImplCorpusType,
            0,
            ElementOfImplCorpusType,
            ElementOfImplCorpusType,
        >(this))
        .__value
    }
}

impl AssignmentMonostateRegexpDFAEdge {
    #[inline]
    pub unsafe fn __emplace_monostate_monostate(this: *mut Self, __args: *const monostate) -> *mut monostate {
        __dtor::<TraitsMonostateRegexpDFAEdge, BaseMonostateRegexpDFAEdge>::__destroy(
            &raw mut (*this).base.base.base.base,
        );
        __construct_at_ptr_ptr_3::<UnionMonostateRegexpDFAEdge, in_place_index_t<0>, monostate, *const monostate>(
            &raw mut (*this).base.base.base.base.base.__data,
            IN_PLACE_INDEX_0,
            *__args,
        );
        (*this).base.base.base.base.base.__index = 0;
        &raw mut (*AccessBase::__get_alt_traits___assignment_ref_0_3::<
            monostate,
            VectorRegexpDFAEdgeAllocator,
            VectorASTNodeAllocator,
            UnionMonostateRegexpDFAEdge,
        >(this))
        .__value
    }

    #[inline]
    pub unsafe fn __emplace_monostate_monostate_move(this: *mut Self, __args: *mut monostate) -> *mut monostate {
        __dtor::<TraitsMonostateRegexpDFAEdge, BaseMonostateRegexpDFAEdge>::__destroy(
            &raw mut (*this).base.base.base.base,
        );
        __construct_at_ptr_ptr_3::<UnionMonostateRegexpDFAEdge, in_place_index_t<0>, monostate, monostate>(
            &raw mut (*this).base.base.base.base.base.__data,
            IN_PLACE_INDEX_0,
            *__args,
        );
        (*this).base.base.base.base.base.__index = 0;
        &raw mut (*AccessBase::__get_alt_traits___assignment_ref_0_3::<
            monostate,
            VectorRegexpDFAEdgeAllocator,
            VectorASTNodeAllocator,
            UnionMonostateRegexpDFAEdge,
        >(this))
        .__value
    }

    #[inline]
    pub unsafe fn __emplace_monostate___traits_0(this: *mut Self) -> *mut monostate {
        __dtor::<TraitsMonostateRegexpDFAEdge, BaseMonostateRegexpDFAEdge>::__destroy(
            &raw mut (*this).base.base.base.base,
        );
        __construct_at_ptr_3::<UnionMonostateRegexpDFAEdge, in_place_index_t<0>, false>(
            &raw mut (*this).base.base.base.base.base.__data,
            IN_PLACE_INDEX_0,
        );
        (*this).base.base.base.base.base.__index = 0;
        &raw mut (*AccessBase::__get_alt_traits___assignment_ref_0_3::<
            monostate,
            VectorRegexpDFAEdgeAllocator,
            VectorASTNodeAllocator,
            UnionMonostateRegexpDFAEdge,
        >(this))
        .__value
    }

    #[inline]
    pub unsafe fn __emplace_regexp_dfa_edge(
        this: *mut Self,
        __args: *mut VectorRegexpDFAEdgeAllocator,
    ) -> *mut VectorRegexpDFAEdgeAllocator {
        __dtor::<TraitsMonostateRegexpDFAEdge, BaseMonostateRegexpDFAEdge>::__destroy(
            &raw mut (*this).base.base.base.base,
        );
        __construct_at_union_regexp_dfa_edge(
            &raw mut (*this).base.base.base.base.base.__data,
            IN_PLACE_INDEX_1,
            __args,
        );
        (*this).base.base.base.base.base.__index = 1;
        &raw mut (*AccessBase::__get_alt_traits___assignment_ref_1_3::<
            monostate,
            VectorRegexpDFAEdgeAllocator,
            VectorASTNodeAllocator,
            UnionMonostateRegexpDFAEdge,
            (),
        >(this))
        .__value
    }

    #[inline]
    pub unsafe fn __emplace_ast_node(
        this: *mut Self,
        __args: *mut initializer_list<ASTNode>,
    ) -> *mut VectorASTNodeAllocator {
        __dtor::<TraitsMonostateRegexpDFAEdge, BaseMonostateRegexpDFAEdge>::__destroy(
            &raw mut (*this).base.base.base.base,
        );
        __construct_at_in_place_index_t_union_2::<
            UnionMonostateRegexpDFAEdge,
            2,
            initializer_list<ASTNode>,
            *mut initializer_list<ASTNode>,
        >(&raw mut (*this).base.base.base.base.base.__data, IN_PLACE_INDEX_2, *__args);
        (*this).base.base.base.base.base.__index = 2;
        &raw mut (*AccessBase::__get_alt_traits___assignment_ref_2_2::<
            monostate,
            VectorRegexpDFAEdgeAllocator,
            VectorASTNodeAllocator,
            UnionMonostateRegexpDFAEdge,
            (),
        >(this))
        .__value
    }

    #[inline]
    pub unsafe fn __emplace_monostate___traits_2(this: *mut Self) -> *mut VectorASTNodeAllocator {
        __dtor::<TraitsMonostateRegexpDFAEdge, BaseMonostateRegexpDFAEdge>::__destroy(
            &raw mut (*this).base.base.base.base,
        );
        __construct_at_in_place_index_t_in_place_index_t::<UnionMonostateRegexpDFAEdge, 2>(
            &raw mut (*this).base.base.base.base.base.__data,
            IN_PLACE_INDEX_2,
        );
        (*this).base.base.base.base.base.__index = 2;
        &raw mut (*AccessBase::__get_alt_traits___assignment_ref_2_2::<
            monostate,
            VectorRegexpDFAEdgeAllocator,
            VectorASTNodeAllocator,
            UnionMonostateRegexpDFAEdge,
            (),
        >(this))
        .__value
    }

    #[inline]
    pub unsafe fn __assign_alt_regexp_dfa_edge(
        this: *mut Self,
        __a: *mut __alt<1, VectorRegexpDFAEdgeAllocator>,
        __arg: *const VectorRegexpDFAEdgeAllocator,
    ) {
        if BaseMonostateRegexpDFAEdge::index(&raw const (*this).base.base.base.base.base) == 1 {
            VectorRegexpDFAEdgeAllocator::assign_x(&raw mut (*__a).__value, __arg);
        } else {
            {
                rt::temp!(t, VectorRegexpDFAEdgeAllocator);
                VectorRegexpDFAEdgeAllocator::construct_copy(t.p(), __arg);
                Self::__emplace_1_3::<()>(this, t.live());
            }
        }
    }

    #[inline]
    pub unsafe fn __assign_alt_ast_node_ast_node_vector(
        this: *mut Self,
        __a: *mut __alt<2, VectorASTNodeAllocator>,
        __arg: *const VectorASTNodeAllocator,
    ) {
        if BaseMonostateRegexpDFAEdge::index(&raw const (*this).base.base.base.base.base) == 2 {
            VectorASTNodeAllocator::assign_x_vector_2(&raw mut (*__a).__value, __arg);
        } else {
            {
                rt::temp!(t, VectorASTNodeAllocator);
                VectorASTNodeAllocator::construct_copy_vector_3(t.p(), __arg);
                Self::__emplace::<()>(this, t.live());
            }
        }
    }

    #[inline]
    pub unsafe fn __assign_alt_ast_node_ast_node_vector_move(
        this: *mut Self,
        __a: *mut __alt<2, VectorASTNodeAllocator>,
        __arg: *mut VectorASTNodeAllocator,
    ) {
        if BaseMonostateRegexpDFAEdge::index(&raw const (*this).base.base.base.base.base) == 2 {
            VectorASTNodeAllocator::assign_move_move(&raw mut (*__a).__value, __arg);
        } else {
            Self::__emplace::<()>(this, __arg);
        }
    }

    #[inline]
    pub unsafe fn __generic_assign_monostate(this: *mut Self, __that: *const CopyAssignmentRegexpDFAEdge) {
        if BaseMonostateRegexpDFAEdge::valueless_by_exception(&raw const (*this).base.base.base.base.base)
            && BaseMonostateRegexpDFAEdge::valueless_by_exception(
                &raw const (*__that).base.base.base.base.base.base.base,
            )
        {
            // do nothing.
        } else if BaseMonostateRegexpDFAEdge::valueless_by_exception(
            &raw const (*__that).base.base.base.base.base.base.base,
        ) {
            __dtor::<TraitsMonostateRegexpDFAEdge, BaseMonostateRegexpDFAEdge>::__destroy(
                &raw mut (*this).base.base.base.base,
            );
        } else {
            VisitationBase::__visit_alt_at_monostate___traits___assignment_ref_monostate___traits___copy_assignment(
                BaseMonostateRegexpDFAEdge::index(&raw const (*__that).base.base.base.base.base.base.base),
                &mut AssignmentGenericAssignClosureMonostateTraitsCopyAssignment {
                    this_: this,
                    _of: std::marker::PhantomData,
                },
                this,
                __that,
            );
        }
    }
}

impl AssignmentMonostateUsize {
    #[inline]
    pub unsafe fn __emplace_monostate___traits_1(this: *mut Self) -> *mut usize {
        __dtor::<TraitsMonostateUsize, BaseMonostateUsize>::__destroy_monostate(&raw mut (*this).base.base.base.base);
        __construct_at_in_place_index_t_in_place_index_t::<UnionMonostateUsize, 1>(
            &raw mut (*this).base.base.base.base.base.__data,
            IN_PLACE_INDEX_1,
        );
        (*this).base.base.base.base.base.__index = 1;
        &raw mut (*AccessBase::__get_alt_monostate___traits___assignment_ref_1(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_monostate___traits_2(this: *mut Self) -> *mut f64 {
        __dtor::<TraitsMonostateUsize, BaseMonostateUsize>::__destroy_monostate(&raw mut (*this).base.base.base.base);
        __construct_at_in_place_index_t_in_place_index_t::<UnionMonostateUsize, 2>(
            &raw mut (*this).base.base.base.base.base.__data,
            IN_PLACE_INDEX_2,
        );
        (*this).base.base.base.base.base.__index = 2;
        &raw mut (*AccessBase::__get_alt_monostate___traits___assignment_ref_2(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_monostate___traits_3(this: *mut Self) -> *mut basic_string<i8> {
        __dtor::<TraitsMonostateUsize, BaseMonostateUsize>::__destroy_monostate(&raw mut (*this).base.base.base.base);
        __construct_at_in_place_index_t(&raw mut (*this).base.base.base.base.base.__data, IN_PLACE_INDEX_3);
        (*this).base.base.base.base.base.__index = 3;
        &raw mut (*AccessBase::__get_alt_monostate___traits___assignment_ref_3(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_monostate___traits_4(this: *mut Self) -> *mut VectorIRObject {
        __dtor::<TraitsMonostateUsize, BaseMonostateUsize>::__destroy_monostate(&raw mut (*this).base.base.base.base);
        __construct_at_in_place_index_t_in_place_index_t::<UnionMonostateUsize, 4>(
            &raw mut (*this).base.base.base.base.base.__data,
            IN_PLACE_INDEX,
        );
        (*this).base.base.base.base.base.__index = 4;
        &raw mut (*AccessBase::__get_alt_monostate___traits___assignment_ref_4(this)).__value
    }
}

impl AssignmentList {
    #[inline]
    pub unsafe fn __emplace_tuple(
        this: *mut Self,
        __args: *mut tuple_2<ListVariant, ElementOfImplCorpusType>,
    ) -> *mut tuple_2<ListVariant, ElementOfImplCorpusType> {
        __dtor::<TraitsTuple, BaseTuple>::__destroy_3(&raw mut (*this).base.base.base.base);
        __construct_at_in_place_index_t_union_3::<
            UnionTupleListTupleVariantTupleListTuple0,
            *mut tuple_2<ListVariant, ElementOfImplCorpusType>,
            tuple_2<ListVariant, ElementOfImplCorpusType>,
        >(&raw mut (*this).base.base.base.base.base.__data, IN_PLACE_INDEX_0, __args);
        (*this).base.base.base.base.base.__index = 0;
        &raw mut (*AccessBase::__get_alt_traits___assignment_ref_0_4::<
            tuple_2<ListVariant, ElementOfImplCorpusType>,
            tuple_2<ListVariant, ElementOfImplCorpusType>,
            UnionTupleListTupleVariantTupleListTuple0,
        >(this))
        .__value
    }
}

impl AssignmentElementOfImplCorpusTypeTupleVariantTupleTraits {
    #[inline]
    pub unsafe fn __emplace_element_of_impl_corpus_type_tuple_variant_tuple(
        this: *mut Self,
        __args: *mut tuple<VariantElementOfImplCorpusTypeVariantTuple>,
    ) -> *mut tuple<VariantElementOfImplCorpusTypeVariantTuple> {
        DtorTriviallyAvailable::<
            TraitsElementOfImplCorpusTypeTupleVariantTuple,
            BaseElementOfImplCorpusTypeTupleVariantTuple,
        >::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_union_element_of_impl_corpus_type_tuple_variant_tuple(
            &raw mut (*this).base.base.base.base.base.__data,
            IN_PLACE_INDEX_0,
            __args,
        );
        (*this).base.base.base.base.base.__index = 0;
        &raw mut (*AccessBase::__get_alt_traits___assignment_ref_0::<
            tuple<VariantElementOfImplCorpusTypeVariantTuple>,
            tuple<tuple<usize>>,
            UnionElementOfImplCorpusTypeTupleVariantTuple,
        >(this))
        .__value
    }
}

impl MoveAssignmentI8 {
    #[inline]
    pub unsafe fn new_i8(p1: in_place_index_t<1>, p2: ElementOfImplCorpusType) -> Self {
        Self { base: AssignmentI8Traits::with__i8(p1, p2), _of: std::marker::PhantomData }
    }
}

impl MoveAssignmentElementOfImplCorpusTypeTupleVariantTupleTraits {
    #[inline]
    pub unsafe fn with_element_of_impl_corpus_type(
        p1: in_place_index_t<0>,
        p2: *mut tuple<VariantElementOfImplCorpusTypeVariantTuple>,
    ) -> Self {
        Self {
            base: AssignmentElementOfImplCorpusTypeTupleVariantTupleTraits::with__in_place_index_t_move(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl MoveAssignmentElementOfImplCorpusTypeTupleVariantTupleListTupleTraits {
    #[inline]
    pub unsafe fn construct_copy_element_of_impl_corpus_type(this: *mut Self, p1: *const Self) {
        AssignmentElementOfImplCorpusTypeTupleVariantTupleListTupleTraits::construct_copy_element_of_impl_corpus_type(
            this as *mut AssignmentElementOfImplCorpusTypeTupleVariantTupleListTupleTraits,
            p1 as *const AssignmentElementOfImplCorpusTypeTupleVariantTupleListTupleTraits,
        );
    }
}

impl CopyAssignmentElementOfImplCorpusTypeI8 {
    #[inline]
    pub unsafe fn new_i8(p1: in_place_index_t<1>, p2: ElementOfImplCorpusType) -> Self {
        Self { base: MoveAssignmentI8::new_i8(p1, p2), _of: std::marker::PhantomData }
    }
}

impl CopyAssignmentElementOfImplCorpusTypeTupleTuple {
    #[inline]
    pub unsafe fn with_element_of_impl_corpus_type(
        p1: in_place_index_t<0>,
        p2: *mut tuple<VariantElementOfImplCorpusTypeVariantTuple>,
    ) -> Self {
        Self {
            base: MoveAssignmentElementOfImplCorpusTypeTupleVariantTupleTraits::with_element_of_impl_corpus_type(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

impl CopyAssignmentRegexpDFAEdge {
    #[inline]
    pub unsafe fn assign(this: *mut Self, __that: *const Self) -> *mut Self {
        AssignmentMonostateRegexpDFAEdge::__generic_assign_monostate(&raw mut (*this).base.base, __that);
        this
    }
}

impl CopyAssignmentTupleVariantTupleVariantTupleListTuple {
    #[inline]
    pub unsafe fn construct_copy_element_of_impl_corpus_type(this: *mut Self, p1: *const Self) {
        MoveAssignmentElementOfImplCorpusTypeTupleVariantTupleListTupleTraits::construct_copy_element_of_impl_corpus_type(this as *mut MoveAssignmentElementOfImplCorpusTypeTupleVariantTupleListTupleTraits, p1 as *const MoveAssignmentElementOfImplCorpusTypeTupleVariantTupleListTupleTraits);
    }
}

impl ImplI8 {
    #[inline]
    pub unsafe fn with_element_of_impl_corpus_type(p1: in_place_index_t<1>, p2: ElementOfImplCorpusType) -> Self {
        Self { base: CopyAssignmentElementOfImplCorpusTypeI8::new_i8(p1, p2), _of: std::marker::PhantomData }
    }
}

impl ImplMonostateRegexpDFAEdge {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t<0>) -> Self {
        Self { base: CopyAssignmentRegexpDFAEdge::new(p1), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        CopyAssignmentRegexpDFAEdge::assign(
            this as *mut CopyAssignmentRegexpDFAEdge,
            p1 as *const CopyAssignmentRegexpDFAEdge,
        );
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplMonostateUsize {
    pub base: CopyAssignmentUsize,
}

impl ImplMonostateUsize {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t<0>) -> Self { Self { base: CopyAssignmentUsize::new(p1) } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CopyAssignmentUsize::destroy(this as *mut CopyAssignmentUsize); }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        CopyAssignmentUsize::construct_copy(this as *mut CopyAssignmentUsize, p1 as *const CopyAssignmentUsize);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        CopyAssignmentUsize::construct_move(this as *mut CopyAssignmentUsize, p1 as *mut CopyAssignmentUsize);
    }
}

impl ImplElementOfImplCorpusTypeTupleVariantTuple {
    #[inline]
    pub unsafe fn with_element_of_impl_corpus_type_tuple_tuple(
        p1: in_place_index_t<0>,
        p2: *mut tuple<VariantElementOfImplCorpusTypeVariantTuple>,
    ) -> Self {
        Self {
            base: CopyAssignmentElementOfImplCorpusTypeTupleTuple::with_element_of_impl_corpus_type(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl ImplElementOfImplCorpusTypeTupleVariantTupleListTuple {
    #[inline]
    pub unsafe fn construct_copy_element_of_impl_corpus_type(this: *mut Self, p1: *const Self) {
        CopyAssignmentTupleVariantTupleVariantTupleListTuple::construct_copy_element_of_impl_corpus_type(
            this as *mut CopyAssignmentTupleVariantTupleVariantTupleListTuple,
            p1 as *const CopyAssignmentTupleVariantTupleVariantTupleListTuple,
        );
    }
}

impl ImplTuple {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        CopyAssignmentTupleListTupleVariantTupleListTuple::construct_copy(
            this as *mut CopyAssignmentTupleListTupleVariantTupleListTuple,
            p1 as *const CopyAssignmentTupleListTupleVariantTupleListTuple,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        CopyAssignmentTupleListTupleVariantTupleListTuple::construct_move(
            this as *mut CopyAssignmentTupleListTupleVariantTupleListTuple,
            p1 as *mut CopyAssignmentTupleListTupleVariantTupleListTuple,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantUsize {
    pub __impl: ImplMonostateUsize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantElementOfImplCorpusTypeVariantTuple {
    pub _empty: [u8; 8],
    pub __impl: ImplElementOfImplCorpusTypeTuple,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantElementOfImplCorpusTypeTupleTuple {
    pub _empty: [u8; 8],
    pub __impl: ImplElementOfImplCorpusTypeTupleVariantTuple,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantRefType {
    pub _empty: [u8; 4],
    pub __impl: ImplNumType,
}

impl VariantRegexpDFAEdge {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __impl: ImplMonostateRegexpDFAEdge::new(IN_PLACE_INDEX_0), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, __arg: *mut VectorASTNodeAllocator) {
        ImplMonostateRegexpDFAEdge::construct::<2, VectorASTNodeAllocator, *mut VectorASTNodeAllocator>(
            &raw mut (*this).__impl,
            IN_PLACE_INDEX_2,
            __arg,
        );
    }

    #[inline]
    pub unsafe fn from_arg_ast_node(__arg: *mut VectorASTNodeAllocator) -> Self {
        Self {
            __impl: ImplMonostateRegexpDFAEdge::with_::<2, *mut VectorASTNodeAllocator, VectorASTNodeAllocator>(
                IN_PLACE_INDEX_2,
                __arg,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        ImplMonostateRegexpDFAEdge::assign(&raw mut (*this).__impl, &raw const (*p1).__impl);
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        ImplMonostateRegexpDFAEdge::assign_move(&raw mut (*this).__impl, &raw mut (*p1).__impl);
        this
    }

    #[inline]
    pub unsafe fn emplace_regexp_dfa_edge(
        this: *mut Self,
        __args: *mut VectorRegexpDFAEdgeAllocator,
    ) -> *mut VectorRegexpDFAEdgeAllocator {
        AssignmentMonostateRegexpDFAEdge::__emplace_regexp_dfa_edge(&raw mut (*this).__impl.base.base.base, __args)
    }

    #[inline]
    pub unsafe fn emplace_with_il(this: *mut Self, mut __il: initializer_list<ASTNode>) -> *mut VectorASTNodeAllocator {
        AssignmentMonostateRegexpDFAEdge::__emplace_ast_node(&raw mut (*this).__impl.base.base.base, &raw mut __il)
    }
}

impl VariantUsize {
    #[inline]
    pub unsafe fn new() -> Self { Self { __impl: ImplMonostateUsize::new(IN_PLACE_INDEX_0) } }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        ImplMonostateUsize::construct_copy(&raw mut (*this).__impl, &raw const (*p1).__impl);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        ImplMonostateUsize::construct_move(&raw mut (*this).__impl, &raw mut (*p1).__impl);
    }

    #[inline]
    pub unsafe fn from_move_f64(__arg: f64) -> Self {
        Self { __impl: ImplMonostateUsize::with_move::<2, f64>(IN_PLACE_INDEX_2, __arg) }
    }

    #[inline]
    pub unsafe fn from_move_usize(__arg: usize) -> Self {
        Self { __impl: ImplMonostateUsize::with_move::<1, usize>(IN_PLACE_INDEX_1, __arg) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ImplMonostateUsize::destroy(&raw mut (*this).__impl); }

    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        BaseMonostateUsize::valueless_by_exception(&raw const (*this).__impl.base.base.base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        BaseMonostateUsize::index(&raw const (*this).__impl.base.base.base.base.base.base.base.base)
    }
}

impl VariantTupleVariantTupleVariantTupleListTuple {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        ImplElementOfImplCorpusTypeTupleVariantTupleListTuple::construct_copy_element_of_impl_corpus_type(
            &raw mut (*this).__impl,
            &raw const (*p1).__impl,
        );
    }

    #[inline]
    pub unsafe fn construct_0(
        this: *mut Self,
        p1: in_place_index_t<0>,
        __args: *mut tuple_2<
            ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
            ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        >,
    ) {
        ImplElementOfImplCorpusTypeTupleVariantTupleListTuple::construct::<
            0,
            tuple_2<
                ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
                ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
            >,
            tuple_2<
                ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
                ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
            >,
        >(&raw mut (*this).__impl, IN_PLACE_INDEX_0, __args);
    }

    #[inline]
    pub unsafe fn construct_1(
        this: *mut Self,
        p1: in_place_index_t<1>,
        __args: *mut tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
    ) {
        ImplElementOfImplCorpusTypeTupleVariantTupleListTuple::construct::<
            1,
            tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
            tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
        >(&raw mut (*this).__impl, IN_PLACE_INDEX_1, __args);
    }
}

impl VariantTupleListTupleVariantTupleListTuple {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        ImplTuple::construct_copy(&raw mut (*this).__impl, &raw const (*p1).__impl);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        ImplTuple::construct_move(&raw mut (*this).__impl, &raw mut (*p1).__impl);
    }

    #[inline]
    pub unsafe fn construct_in_place_index_t_0(
        this: *mut Self,
        p1: in_place_index_t<0>,
        __args: *mut tuple_2<ListVariant, ElementOfImplCorpusType>,
    ) {
        ImplTuple::construct::<
            0,
            *mut tuple_2<ListVariant, ElementOfImplCorpusType>,
            tuple_2<ListVariant, ElementOfImplCorpusType>,
        >(&raw mut (*this).__impl, IN_PLACE_INDEX_0, __args);
    }

    #[inline]
    pub unsafe fn construct_in_place_index_t_1(
        this: *mut Self,
        p1: in_place_index_t<1>,
        __args: *mut tuple_2<ListVariant, ElementOfImplCorpusType>,
    ) {
        ImplTuple::construct::<
            1,
            *mut tuple_2<ListVariant, ElementOfImplCorpusType>,
            tuple_2<ListVariant, ElementOfImplCorpusType>,
        >(&raw mut (*this).__impl, IN_PLACE_INDEX_1, __args);
    }
}

impl VariantStructType {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        ImplFunctionType::construct_copy(&raw mut (*this).__impl, &raw const (*p1).__impl);
    }

    #[inline]
    pub unsafe fn new_0(p1: in_place_index_t<0>, __args: *mut FunctionType) -> Self {
        Self {
            _empty: [0; 8],
            __impl: ImplFunctionType::with_::<0, *mut FunctionType, FunctionType>(IN_PLACE_INDEX_0, __args),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_1(p1: in_place_index_t<1>, __args: *mut StructType) -> Self {
        Self {
            _empty: [0; 8],
            __impl: ImplFunctionType::with_::<1, *mut StructType, StructType>(IN_PLACE_INDEX_1, __args),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        ImplFunctionType::assign_move(&raw mut (*this).__impl, &raw mut (*p1).__impl);
        this
    }
}

impl VariantRefType {
    #[inline]
    pub unsafe fn new(__arg: NumType) -> Self {
        Self { _empty: [0; 4], __impl: ImplNumType::with_::<0, NumType, NumType>(IN_PLACE_INDEX_0, __arg) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t<0>, __args: NumType) -> Self {
        Self { _empty: [0; 4], __impl: ImplNumType::with_::<0, NumType, NumType>(IN_PLACE_INDEX_0, __args) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t<1>, __args: *mut RefType) -> Self {
        Self { _empty: [0; 4], __impl: ImplNumType::with_::<1, *mut RefType, RefType>(IN_PLACE_INDEX_1, __args) }
    }

    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        BaseNumType::valueless_by_exception(&raw const (*this).__impl.base.base.base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        BaseNumType::index(&raw const (*this).__impl.base.base.base.base.base.base.base.base)
    }
}

impl VariantElementOfImplCorpusTypeI8 {
    #[inline]
    pub unsafe fn new_in_place_index_t_1_element_of_impl_corpus_type(
        p1: in_place_index_t<1>,
        __args: ElementOfImplCorpusType,
    ) -> Self {
        Self {
            __impl: ImplI8::with_element_of_impl_corpus_type(IN_PLACE_INDEX_1, __args),
            _of: std::marker::PhantomData,
        }
    }
}

impl VariantCopyableAny {
    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t<1>, __args: *mut CopyableAny) -> Self {
        Self {
            __impl: ImplCopyableAnyCopyableAny::new::<1, *mut CopyableAny, CopyableAny>(IN_PLACE_INDEX_1, __args),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t<2>, __args: *mut CopyableAny) -> Self {
        Self {
            __impl: ImplCopyableAnyCopyableAny::new::<2, *mut CopyableAny, CopyableAny>(IN_PLACE_INDEX_2, __args),
            _of: std::marker::PhantomData,
        }
    }
}

impl VariantCopyableAnyListTuple {
    #[inline]
    pub unsafe fn construct_in_place_index_t_1(
        this: *mut Self,
        p1: in_place_index_t<1>,
        __args: *mut tuple<ListCopyableAny>,
    ) {
        ImplCopyableAnyCopyableAnyListTuple::construct::<1, tuple<ListCopyableAny>, tuple<ListCopyableAny>>(
            &raw mut (*this).__impl,
            IN_PLACE_INDEX_1,
            __args,
        );
    }

    #[inline]
    pub unsafe fn construct_in_place_index_t_2(
        this: *mut Self,
        p1: in_place_index_t<2>,
        __args: *mut tuple<ListString>,
    ) {
        ImplCopyableAnyCopyableAnyListTuple::construct::<2, tuple<ListString>, tuple<ListString>>(
            &raw mut (*this).__impl,
            IN_PLACE_INDEX_2,
            __args,
        );
    }

    #[inline]
    pub unsafe fn emplace_with_args_1(
        this: *mut Self,
        __args: *mut tuple<ListCopyableAny>,
    ) -> *mut tuple<ListCopyableAny> {
        AssignmentCopyableAnyCopyableAnyListTuple::__emplace_copyable_any_list_tuple(
            &raw mut (*this).__impl.base.base.base,
            __args,
        )
    }

    #[inline]
    pub unsafe fn emplace_with_args_2(this: *mut Self, __args: *mut tuple<ListString>) -> *mut tuple<ListString> {
        AssignmentCopyableAnyCopyableAnyListTuple::__emplace_string(&raw mut (*this).__impl.base.base.base, __args)
    }
}

impl VariantElementOfImplCorpusTypeElementOfImplCorpusType {
    #[inline]
    pub unsafe fn with_in_place_index_t_1(p1: in_place_index_t<1>, __args: ElementOfImplCorpusType) -> Self {
        Self {
            __impl: ImplElementOfImplCorpusTypeElementOfImplCorpusType::with_::<
                1,
                ElementOfImplCorpusType,
                ElementOfImplCorpusType,
            >(IN_PLACE_INDEX_1, __args),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with_in_place_index_t_2(
        p1: in_place_index_t<2>,
        __args: *mut TupleElementOfImplCorpusTypeU8U8,
    ) -> Self {
        Self {
            __impl: ImplElementOfImplCorpusTypeElementOfImplCorpusType::with_::<
                2,
                *mut TupleElementOfImplCorpusTypeU8U8,
                TupleElementOfImplCorpusTypeU8U8,
            >(IN_PLACE_INDEX_2, __args),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn valueless_by_exception_element_of_impl_corpus_type(this: *const Self) -> bool {
        BaseElementOfImplCorpusTypeElementOfImplCorpusType::valueless_by_exception(
            &raw const (*this).__impl.base.base.base.base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn index_element_of_impl_corpus_type(this: *const Self) -> usize {
        BaseElementOfImplCorpusTypeElementOfImplCorpusType::index(
            &raw const (*this).__impl.base.base.base.base.base.base.base.base,
        )
    }
}

impl VariantElementOfImplCorpusTypeVariantTuple {
    #[inline]
    pub unsafe fn new_0(p1: in_place_index_t<0>, __args: tuple<usize>) -> Self {
        Self {
            _empty: [0; 8],
            __impl: ImplElementOfImplCorpusTypeTuple::with_::<0, tuple<usize>, tuple<usize>>(IN_PLACE_INDEX_0, __args),
        }
    }

    #[inline]
    pub unsafe fn new_1(
        p1: in_place_index_t<1>,
        __args: *mut TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant,
    ) -> Self {
        Self {
            _empty: [0; 8],
            __impl: ImplElementOfImplCorpusTypeTuple::with_::<
                1,
                *mut TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant,
                TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant,
            >(IN_PLACE_INDEX_1, __args),
        }
    }

    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        BaseElementOfImplCorpusTypeTuple::valueless_by_exception(
            &raw const (*this).__impl.base.base.base.base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        BaseElementOfImplCorpusTypeTuple::index(&raw const (*this).__impl.base.base.base.base.base.base.base.base)
    }
}

impl VariantElementOfImplCorpusTypeTupleTuple {
    #[inline]
    pub unsafe fn new_0(
        p1: in_place_index_t<0>,
        __args: *mut tuple<VariantElementOfImplCorpusTypeVariantTuple>,
    ) -> Self {
        Self {
            _empty: [0; 8],
            __impl: ImplElementOfImplCorpusTypeTupleVariantTuple::with_element_of_impl_corpus_type_tuple_tuple(
                IN_PLACE_INDEX_0,
                __args,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_1(p1: in_place_index_t<1>, __args: tuple<tuple<usize>>) -> Self {
        Self {
            _empty: [0; 8],
            __impl: ImplElementOfImplCorpusTypeTupleVariantTuple::with_::<1, tuple<tuple<usize>>, tuple<tuple<usize>>>(
                IN_PLACE_INDEX_1,
                __args,
            ),
        }
    }

    #[inline]
    pub unsafe fn emplace_0(
        this: *mut Self,
        __args: *mut tuple<VariantElementOfImplCorpusTypeVariantTuple>,
    ) -> *mut tuple<VariantElementOfImplCorpusTypeVariantTuple> {
        AssignmentElementOfImplCorpusTypeTupleVariantTupleTraits::__emplace_element_of_impl_corpus_type_tuple_variant_tuple(&raw mut (*this).__impl.base.base.base, __args)
    }

    #[inline]
    pub unsafe fn emplace_1(this: *mut Self, __args: *mut tuple<tuple<usize>>) -> *mut tuple<tuple<usize>> {
        AssignmentElementOfImplCorpusTypeTupleVariantTupleTraits::__emplace_1(
            &raw mut (*this).__impl.base.base.base,
            __args,
        )
    }

    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        BaseElementOfImplCorpusTypeTupleVariantTuple::valueless_by_exception(
            &raw const (*this).__impl.base.base.base.base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        BaseElementOfImplCorpusTypeTupleVariantTuple::index(
            &raw const (*this).__impl.base.base.base.base.base.base.base.base,
        )
    }
}

impl rt::Destroy for VariantCopyableAnyListTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VariantCopyableAnyListTuple) { VariantCopyableAnyListTuple::destroy(this) }
}

impl rt::Destroy for VariantUsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut VariantUsize) { VariantUsize::destroy(this) }
}

#[inline]
pub unsafe fn get(__v: *const VariantU32GenericKind) -> *const GenericKind {
    get_v_2::<GenericKind, u32, UnionGenericKind, GenericKind, 0>(__v)
}

#[inline]
pub unsafe fn __generic_get_if(__v: *const VariantU32GenericKind) -> *const u32 {
    if !__v.is_null() && __holds_alternative_variant::<GenericKind, u32, UnionGenericKind, 1>(*__v) {
        &raw const (*__variant::__get_alt_variant::<GenericKind, u32, UnionGenericKind, 1, u32>(__v)).__value
    } else {
        std::ptr::null::<u32>()
    }
}

#[inline]
pub unsafe fn get_if(__v: *const VariantU32GenericKind) -> *const u32 { __generic_get_if(__v) }

#[inline]
pub unsafe fn get_if_u32(__v: *const VariantU32GenericKind) -> *const u32 { get_if(__v) }

#[inline]
pub unsafe fn visit_value_type_closure(__visitor: *mut ValueTypeClosure, __vs: *const ValType) -> ValueType {
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on = VariantRefType::index(&raw const (*__vs).base);
    match on {
        0 => {
            // New line required
            __invoke_17::<ValueTypeClosure, NumType, ValueType, NumType, 0, 0, 0>(
                __visitor,
                (*__variant::__get_alt_val_type::<0, NumType>(__vs)).__value,
            )
        }
        1 => {
            // New line required
            __invoke_17::<ValueTypeClosure, *const RefType, ValueType, RefType, 0, 0, 0>(
                __visitor,
                &raw const (*__variant::__get_alt_val_type::<1, RefType>(__vs)).__value,
            )
        }
        _ => {
            match on {
                2 => {}
                3 => {}
                4 => {}
                5 => {}
                6 => {}
                7 => {}
                8 => {}
                9 => {}
                10 => {}
                _ => {}
            }
            __throw_bad_variant_access(c"std::visit: variant is valueless".as_ptr())
        }
    }
}

#[inline]
pub unsafe fn visit_ref_type_kind_closure(
    __visitor: *mut RefTypeKindClosure,
    __vs: *const VariantStructType,
) -> RefTypeKind {
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on = VariantStructType::index(__vs);
    match on {
        0 => {
            // New line required
            __invoke_17::<RefTypeKindClosure, *const FunctionType, RefTypeKind, FunctionType, 0, 0, 0>(
                __visitor,
                &raw const (*__variant::__get_alt_function_type_variant::<0, FunctionType>(__vs)).__value,
            )
        }
        1 => {
            // New line required
            __invoke_17::<RefTypeKindClosure, *const StructType, RefTypeKind, StructType, 0, 0, 0>(
                __visitor,
                &raw const (*__variant::__get_alt_function_type_variant::<1, StructType>(__vs)).__value,
            )
        }
        2 => {
            // New line required
            __invoke_17::<RefTypeKindClosure, *const ArrayType, RefTypeKind, ArrayType, 0, 0, 0>(
                __visitor,
                &raw const (*__variant::__get_alt_function_type_variant::<2, ArrayType>(__vs)).__value,
            )
        }
        _ => {
            match on {
                3 => {}
                4 => {}
                5 => {}
                6 => {}
                7 => {}
                8 => {}
                9 => {}
                10 => {}
                _ => {}
            }
            __throw_bad_variant_access(c"std::visit: variant is valueless".as_ptr())
        }
    }
}

#[inline]
pub unsafe fn visit_group_element_by_ast_type_closure(
    __visitor: *mut GroupElementByASTTypeClosure,
    __vs: *mut VariantRegexpDFAEdge,
) {
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on = VariantRegexpDFAEdge::index_2(__vs);
    match on {
        0 => {
            // New line required
        }
        1 => {
            // New line required
        }
        2 => {
            // New line required
            __invoke::<GroupElementByASTTypeClosure, *mut VectorASTNodeAllocator, *mut VectorASTNodeAllocator, 0, 0, ()>(
                __visitor,
                &raw mut (*__variant::__get_alt_variant_ref_2::<
                    monostate,
                    VectorRegexpDFAEdgeAllocator,
                    VectorASTNodeAllocator,
                    CopyAssignmentRegexpDFAEdge,
                    2,
                    VectorASTNodeAllocator,
                    (),
                    (),
                    (),
                >(__vs))
                .__value,
            );
        }
        _ => {
            match on {
                3 => {}
                4 => {}
                5 => {}
                6 => {}
                7 => {}
                8 => {}
                9 => {}
                10 => {}
                _ => {}
            }
            __throw_bad_variant_access(c"std::visit: variant is valueless".as_ptr());
        }
    }
}

#[inline]
pub unsafe fn visit_node_count_closure(__visitor: *mut NodeCountClosure, __vs: *const VariantRegexpDFAEdge) -> usize {
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on = VariantRegexpDFAEdge::index_2(__vs);
    match on {
        0 => {
            // New line required
            __invoke_17::<NodeCountClosure, monostate, usize, *const monostate, 0, 0, 0>(
                __visitor,
                (*__variant::__get_alt_variant_3::<
                    monostate,
                    VectorRegexpDFAEdgeAllocator,
                    VectorASTNodeAllocator,
                    CopyAssignmentRegexpDFAEdge,
                    0,
                    monostate,
                >(__vs))
                .__value,
            )
        }
        1 => {
            // New line required
            __invoke_17::<
                NodeCountClosure,
                *const VectorRegexpDFAEdgeAllocator,
                usize,
                *const VectorRegexpDFAEdgeAllocator,
                0,
                0,
                0,
            >(
                __visitor,
                &raw const (*__variant::__get_alt_variant_3::<
                    monostate,
                    VectorRegexpDFAEdgeAllocator,
                    VectorASTNodeAllocator,
                    CopyAssignmentRegexpDFAEdge,
                    1,
                    VectorRegexpDFAEdgeAllocator,
                >(__vs))
                .__value,
            )
        }
        2 => {
            // New line required
            __invoke_ast_node(
                __visitor,
                &raw const (*__variant::__get_alt_variant_3::<
                    monostate,
                    VectorRegexpDFAEdgeAllocator,
                    VectorASTNodeAllocator,
                    CopyAssignmentRegexpDFAEdge,
                    2,
                    VectorASTNodeAllocator,
                >(__vs))
                .__value,
            )
        }
        _ => {
            match on {
                3 => {}
                4 => {}
                5 => {}
                6 => {}
                7 => {}
                8 => {}
                9 => {}
                10 => {}
                _ => {}
            }
            __throw_bad_variant_access(c"std::visit: variant is valueless".as_ptr())
        }
    }
}

#[inline]
pub unsafe fn visit_binary_output_visitor(__visitor: *mut BinaryOutputVisitor, __vs: *const VariantUsize) {
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on = VariantUsize::index(__vs);
    match on {
        0 => {
            // New line required
            __invoke_18::<BinaryOutputVisitor, monostate, ()>(
                __visitor,
                (*__variant::__get_alt_monostate_variant::<0, monostate>(__vs)).__value,
            );
        }
        1 => {
            // New line required
            __invoke_18::<BinaryOutputVisitor, usize, ()>(
                __visitor,
                (*__variant::__get_alt_monostate_variant::<1, usize>(__vs)).__value,
            );
        }
        2 => {
            // New line required
            __invoke_18::<BinaryOutputVisitor, f64, ()>(
                __visitor,
                (*__variant::__get_alt_monostate_variant::<2, f64>(__vs)).__value,
            );
        }
        3 => {
            // New line required
            __invoke_18::<BinaryOutputVisitor, *const basic_string<i8>, ()>(
                __visitor,
                &raw const (*__variant::__get_alt_monostate_variant::<3, basic_string<i8>>(__vs)).__value,
            );
        }
        4 => {
            // New line required
            __invoke_18::<BinaryOutputVisitor, *const VectorIRObject, ()>(
                __visitor,
                &raw const (*__variant::__get_alt_monostate_variant::<4, VectorIRObject>(__vs)).__value,
            );
        }
        _ => {
            match on {
                5 => {}
                6 => {}
                7 => {}
                8 => {}
                9 => {}
                10 => {}
                _ => {}
            }
            __throw_bad_variant_access(c"std::visit: variant is valueless".as_ptr());
        }
    }
}

#[inline]
pub unsafe fn visit_output_visitor(__visitor: *mut OutputVisitor, __vs: *const VariantUsize) {
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on = VariantUsize::index(__vs);
    match on {
        0 => {
            // New line required
        }
        1 => {
            // New line required
            __invoke_18::<OutputVisitor, usize, ()>(
                __visitor,
                (*__variant::__get_alt_monostate_variant::<1, usize>(__vs)).__value,
            );
        }
        2 => {
            // New line required
            __invoke_18::<OutputVisitor, f64, ()>(
                __visitor,
                (*__variant::__get_alt_monostate_variant::<2, f64>(__vs)).__value,
            );
        }
        3 => {
            // New line required
            __invoke_18::<OutputVisitor, *const basic_string<i8>, ()>(
                __visitor,
                &raw const (*__variant::__get_alt_monostate_variant::<3, basic_string<i8>>(__vs)).__value,
            );
        }
        4 => {
            // New line required
            __invoke_18::<OutputVisitor, *const VectorIRObject, ()>(
                __visitor,
                &raw const (*__variant::__get_alt_monostate_variant::<4, VectorIRObject>(__vs)).__value,
            );
        }
        _ => {
            match on {
                5 => {}
                6 => {}
                7 => {}
                8 => {}
                9 => {}
                10 => {}
                _ => {}
            }
            __throw_bad_variant_access(c"std::visit: variant is valueless".as_ptr());
        }
    }
}
