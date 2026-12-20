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

use std::marker::PhantomData;
use std::ptr;
use crate::lib::tuple;
use crate::lib::initializer_list::initializer_list;
use crate::lib::list::list;
use crate::lib::memory::{
    __construct_at_in_place_index_t_union, __construct_at_in_place_index_t_union_3, __construct_at_with_2_args_3,
    __construct_at_with_arg_4, allocator,
};
use crate::lib::string::string;
use crate::lib::tuple::{TupleI8Variant, TupleList, TupleListList, TupleTuple, tuple_13, tuple_1_4};
use crate::lib::type_traits::{
    __invoke_destroy_closure, __invoke_destroy_closure_3, __invoke_generic_construct_closure_2,
    __invoke_generic_construct_closure_move, __invoke_generic_construct_closure_move_2, __invoke_move_4,
    __invoke_with_2_args, __invoke_with_2_args_2, __invoke_with_2_args_3,
};
use crate::lib::utility::{IN_PLACE, in_place_index_t, in_place_t};
use crate::lib::variant::{
    AccessBase, AccessUnion, AltASTNode, AltElementOfImplCorpusType, AltElementOfImplCorpusTypeVariant, AltIRObject,
    AltRegexpDFAEdge, AltTuple, AssignmentElementOfImplCorpusTypeTuple, AssignmentElementOfImplCorpusTypeVariant,
    AssignmentStructType, CopyAssignmentArrayType, CopyAssignmentElementOfImplCorpusType,
    CopyAssignmentElementOfImplCorpusTypeTuple, CopyConstructorASTNode, CopyConstructorArrayType,
    CopyConstructorCopyableAny, CopyConstructorElementOfImplCorpusType, CopyConstructorStringTuple, DestroyClosure,
    DestroyClosureCopyableAny, DtorASTNode, DtorArrayType, DtorCopyableAny, DtorElementOfImplCorpusType,
    DtorElementOfImplCorpusTypeVariant, DtorStringTuple, GenericAssignClosureFunctionType,
    GenericAssignClosureMonostateCopyAssignment, GenericAssignClosureMonostateMoveAssignment,
    GenericConstructClosureCopyableAnyCopyConstructor, GenericConstructClosureCopyableAnyList,
    GenericConstructClosureCopyableAnyMoveConstructor, GenericConstructClosureCopyableAnyTuple,
    GenericConstructClosureElementOfImplCorpusType, GenericConstructClosureElementOfImplCorpusTypeTuple,
    GenericConstructClosureFunctionType, GenericConstructClosureI8U16, GenericConstructClosureI8U8,
    GenericConstructClosureRegexpDFAEdge, GenericConstructClosureRegexpDFAEdgeVector, GenericConstructClosureString,
    GenericConstructClosureStructType, GenericConstructClosureTupleList, GenericConstructClosureTupleVariant,
    GenericConstructClosureU16, GenericConstructClosureU8, GenericConstructClosureUsize, ImplRefType, ImplTuple,
    ImplUsize, MoveAssignmentArrayType, MoveAssignmentElementOfImplCorpusType,
    MoveAssignmentElementOfImplCorpusTypeTuple, MoveConstructorASTNode, MoveConstructorArrayType,
    MoveConstructorCopyableAny, MoveConstructorStringTuple, TraitsASTNode, TraitsElementOfImplCorpusType,
    TraitsElementOfImplCorpusTypeVariant, TraitsI8U16, TraitsI8U8, TraitsString, UnionASTNode, UnionAvailable,
    UnionAvailable_3, UnionCopyableAnyList, UnionElementOfImplCorpusTypeList, UnionElementOfImplCorpusTypeTuple2,
    UnionGenericKind, UnionI8VariantU16, UnionI8VariantU8, UnionRegexpDFAEdge, UnionStringBasicString, UnionStructType,
    UnionTriviallyAvailable_2, UnionTriviallyAvailable_3, UnionTupleList, UnionTupleVariant,
    VariantElementOfImplCorpusType, VariantNumType, VariantVariant, VisitationBase, __alt, __assignment, __base,
    __base_dispatcher, __base_dispatcher_2, __copy_assignment, __copy_constructor, __ctor, __dtor, __farray,
    __farray_2_4, __farray_3_10, __farray_3_11, __farray_3_12, __farray_3_2, __farray_3_3, __farray_3_4, __farray_3_5,
    __farray_3_6, __farray_3_7, __farray_3_8, __farray_3_9, __farray_4, __farray_4_2, __farray_4_3, __farray_4_4,
    __farray_4_5, __farray_4_6, __farray_5, __holds_alternative, __holds_alternative_2, __impl, __move_assignment,
    __move_constructor, __throw_bad_variant_access, __traits, __traits_3, __traits_4, __union_0, __union_1,
    __valueless_t, __variant, monostate, variant, variant_2, variant_3,
};
use crate::lib::vector::vector;
use crate::src::copies::lib::utility::{IN_PLACE_INDEX_0, IN_PLACE_INDEX_1, IN_PLACE_INDEX_2, IN_PLACE_INDEX_3};
use crate::src::wasm::value_type::{GenericKind, RefTypeKind, ValueType};
use crate::test_::unittests::copies::lib::type_traits;
use crate::test_::unittests::copies::lib::memory::{
    __construct_at_union_ast_node, __construct_at_union_element_of_impl_corpus_type,
    __construct_at_union_regexp_dfa_edge, __construct_at_union_regexp_dfa_edge_ref,
};
use crate::test_::unittests::copies::lib::tuple::{
    TupleElementOfImplCorpusTypeTuple, TupleElementOfImplCorpusTypeVariant, TupleElementOfImplCorpusTypeVariantVariant,
    TupleI8, TupleStringBasicStringCopyableAny, TupleVariant,
};
use crate::test_::unittests::copies::lib::type_traits::{
    __invoke_alt, __invoke_alt_2, __invoke_alt_3, __invoke_generic_construct_closure, __invoke_node_count_closure,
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
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::RegexpDFAEdge;
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::{BinaryOutputVisitor, IRObject, OutputVisitor};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraitsF64 {
    pub _empty: u8,
}

impl AccessUnion {
    #[inline]
    pub unsafe fn __get_alt_union_9(
        __v: *const UnionCopyableAny0,
        p2: in_place_index_t<0>,
    ) -> *const __alt<0, CopyableAny> {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_union_10(
        __v: *const UnionMonostateAvailable,
        p2: in_place_index_t<0>,
    ) -> *const __alt<0, monostate> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_union_11(
        __v: *const UnionFunctionType,
        p2: in_place_index_t<0>,
    ) -> *const __alt<0, FunctionType> {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_union_12(__v: *const UnionUsize, p2: in_place_index_t<0>) -> *const __alt<1, usize> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_union_13(
        __v: *const __union_0<UnionElementOfImplCorpusTypeTuple2, ElementOfImplCorpusType, ElementOfImplCorpusType>,
        p2: in_place_index_t<0>,
    ) -> *const __alt<0, ElementOfImplCorpusType> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_union_move_2(
        __v: *mut UnionMonostateAvailable,
        p2: in_place_index_t<0>,
    ) -> *mut __alt<0, monostate> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_union_ref_2(
        __v: *mut __union_0<UnionElementOfImplCorpusTypeTuple2, ElementOfImplCorpusType, ElementOfImplCorpusType>,
        p2: in_place_index_t<0>,
    ) -> *mut __alt<0, ElementOfImplCorpusType> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_1_union_7(
        __v: *const UnionCopyableAny0,
        p2: in_place_index_t<1>,
    ) -> *const __alt<1, CopyableAny> {
        Self::__get_alt_union_6::<CopyableAny, CopyableAny, CopyableAny>((*__v).__tail(), IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_2_union_3(
        __v: *const UnionCopyableAny0,
        p2: in_place_index_t<2>,
    ) -> *const __alt<2, CopyableAny> {
        Self::__get_alt_1_union_5::<CopyableAny, CopyableAny, CopyableAny>((*__v).__tail(), IN_PLACE_INDEX_1)
    }

    #[inline]
    pub unsafe fn __get_alt_3_union_2(
        __v: *const UnionCopyableAny0,
        p2: in_place_index_t<3>,
    ) -> *const __alt<3, CopyableAny> {
        Self::__get_alt_2_union_2::<CopyableAny, CopyableAny, CopyableAny>((*__v).__tail(), IN_PLACE_INDEX_2)
    }

    #[inline]
    pub unsafe fn __get_alt_1_union_8(
        __v: *const UnionMonostateAvailable,
        p2: in_place_index_t<1>,
    ) -> *const __alt<1, usize> {
        Self::__get_alt_union_12(&raw const (*__v).__tail, IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_2_union_4(
        __v: *const UnionMonostateAvailable,
        p2: in_place_index_t<2>,
    ) -> *const __alt<2, f64> {
        Self::__get_alt_1_union_10(&raw const (*__v).__tail, IN_PLACE_INDEX_1)
    }

    #[inline]
    pub unsafe fn __get_alt_3_union_3(
        __v: *const UnionMonostateAvailable,
        p2: in_place_index_t<3>,
    ) -> *const __alt<3, string> {
        Self::__get_alt_2_union_7(&raw const (*__v).__tail, IN_PLACE_INDEX_2)
    }

    #[inline]
    pub unsafe fn __get_alt_4_union(
        __v: *const UnionMonostateAvailable,
        p2: in_place_index_t<4>,
    ) -> *const AltIRObject {
        Self::__get_alt_3_union_4(&raw const (*__v).__tail, IN_PLACE_INDEX_3)
    }

    #[inline]
    pub unsafe fn __get_alt_2_union_5(
        __v: *const UnionElementOfImplCorpusTypeList,
        p2: in_place_index_t<2>,
    ) -> *const __alt<2, TupleElementOfImplCorpusTypeTuple> {
        Self::__get_alt_1_union::<
            UnionAvailable_3<2, TupleElementOfImplCorpusTypeTuple, 3>,
            1,
            TupleList<
                list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
            >,
            2,
            TupleElementOfImplCorpusTypeTuple,
        >((*__v).__tail(), IN_PLACE_INDEX_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_union_9(
        __v: *const UnionFunctionType,
        p2: in_place_index_t<1>,
    ) -> *const __alt<1, StructType> {
        Self::__get_alt_union_7::<4, 1, StructType, UnionAvailable_3<2, ArrayType, 3>>(
            (*__v).__tail(),
            IN_PLACE_INDEX_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_2_union_6(
        __v: *const UnionFunctionType,
        p2: in_place_index_t<2>,
    ) -> *const __alt<2, ArrayType> {
        Self::__get_alt_1_union_6::<4, 1, StructType, UnionAvailable_3<2, ArrayType, 3>, 2, ArrayType>(
            (*__v).__tail(),
            IN_PLACE_INDEX_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_1_union_10(__v: *const UnionUsize, p2: in_place_index_t<1>) -> *const __alt<2, f64> {
        Self::__get_alt_union_3(&raw const (*__v).__tail, IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_2_union_7(__v: *const UnionUsize, p2: in_place_index_t<2>) -> *const __alt<3, string> {
        Self::__get_alt_1_union::<_, _, _, 3, string>(&raw const (*__v).__tail, IN_PLACE_INDEX_1)
    }

    #[inline]
    pub unsafe fn __get_alt_3_union_4(__v: *const UnionUsize, p2: in_place_index_t<3>) -> *const AltIRObject {
        Self::__get_alt_2_union::<_, _, _, 4, vector<IRObject, allocator<IRObject>>>(
            &raw const (*__v).__tail,
            IN_PLACE_INDEX_2,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_1_union_11(
        __v: *const __union_0<UnionElementOfImplCorpusTypeTuple2, ElementOfImplCorpusType, ElementOfImplCorpusType>,
        p2: in_place_index_t<1>,
    ) -> *const __alt<1, usize> {
        Self::__get_alt_union_5(&raw const (*__v).__tail, IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_2_union_8(
        __v: *const __union_0<UnionElementOfImplCorpusTypeTuple2, ElementOfImplCorpusType, ElementOfImplCorpusType>,
        p2: in_place_index_t<2>,
    ) -> *const AltElementOfImplCorpusType {
        Self::__get_alt_1_union_4::<_, _, _, 2, tuple_13<ElementOfImplCorpusType, u8, bool>>(
            &raw const (*__v).__tail,
            IN_PLACE_INDEX_1,
        )
    }
}

impl AccessBase {
    #[inline]
    pub unsafe fn __get_alt_base_4(__v: *const __base<UnionMonostateAvailable>) -> *const AltIRObject {
        AccessUnion::__get_alt_4_union(&raw const (*__v).__data, IN_PLACE_INDEX)
    }

    #[inline]
    pub unsafe fn __get_alt_monostate(__v: *const ImplUsize) -> *const AltIRObject {
        AccessUnion::__get_alt_4_union(&raw const (*__v).base.base.base.base.base.base.base.base.__data, IN_PLACE_INDEX)
    }

    #[inline]
    pub unsafe fn __get_alt_monostate_assignment(
        __v: *mut __assignment<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>,
    ) -> *mut AltIRObject {
        AccessUnion::__get_alt_4_2::<*mut UnionStringBasicString>(
            &raw mut (*__v).base.base.base.base.base.__data,
            IN_PLACE_INDEX,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_monostate_ref(__v: *mut ImplUsize) -> *mut AltIRObject {
        AccessUnion::__get_alt_4_2::<*mut UnionStringBasicString>(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX,
        )
    }
}

impl __variant {
    #[inline]
    pub unsafe fn __get_alt_element_of_impl_corpus_type_0(
        __v: *const variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
    ) -> *const __alt<0, ElementOfImplCorpusType> {
        AccessBase::__get_alt_impl_0::<
            _,
            _,
            _,
            _,
            __union_0<UnionElementOfImplCorpusTypeTuple2, ElementOfImplCorpusType, ElementOfImplCorpusType>,
        >(&raw const (*__v).__impl)
    }

    #[inline]
    pub unsafe fn __get_alt_tuple_0_2(
        __v: *const VariantElementOfImplCorpusType,
    ) -> *const AltElementOfImplCorpusTypeVariant {
        AccessBase::__get_alt_impl_0::<_, _, _, _, UnionElementOfImplCorpusTypeList>(&raw const (*__v).__impl)
    }

    #[inline]
    pub unsafe fn __get_alt_function_type_0(
        __v: *mut variant_3<8, CopyAssignmentArrayType>,
    ) -> *mut __alt<0, FunctionType> {
        AccessBase::__get_alt_impl_ref_0_2(&raw mut (*__v).__impl)
    }

    #[inline]
    pub unsafe fn __get_alt_num_type_0(__v: *mut VariantNumType) -> *mut __alt<0, NumType> {
        AccessBase::__get_alt_impl_ref_0(&raw mut (*__v).__impl)
    }

    #[inline]
    pub unsafe fn __get_alt_element_of_impl_corpus_type_1(
        __v: *const variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
    ) -> *const __alt<1, usize> {
        AccessBase::__get_alt_impl_1::<
            _,
            _,
            _,
            _,
            __union_0<UnionElementOfImplCorpusTypeTuple2, ElementOfImplCorpusType, ElementOfImplCorpusType>,
        >(&raw const (*__v).__impl)
    }

    #[inline]
    pub unsafe fn __get_alt_tuple_1_2(__v: *const VariantElementOfImplCorpusType) -> *const AltTuple {
        AccessBase::__get_alt_impl_1::<_, _, _, _, UnionElementOfImplCorpusTypeList>(&raw const (*__v).__impl)
    }

    #[inline]
    pub unsafe fn __get_alt_function_type_1(
        __v: *mut variant_3<8, CopyAssignmentArrayType>,
    ) -> *mut __alt<1, StructType> {
        AccessBase::__get_alt_impl_ref_1_2(&raw mut (*__v).__impl)
    }

    #[inline]
    pub unsafe fn __get_alt_num_type_1(__v: *mut VariantNumType) -> *mut __alt<1, RefType> {
        AccessBase::__get_alt_impl_ref_1::<_, _, RefType, *mut UnionTriviallyAvailable_3<1, RefType, 2>>(
            &raw mut (*__v).__impl,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_element_of_impl_corpus_type_2(
        __v: *const variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
    ) -> *const AltElementOfImplCorpusType {
        AccessBase::__get_alt_impl_2::<
            _,
            _,
            _,
            _,
            __union_0<UnionElementOfImplCorpusTypeTuple2, ElementOfImplCorpusType, ElementOfImplCorpusType>,
        >(&raw const (*__v).__impl)
    }

    #[inline]
    pub unsafe fn __get_alt_tuple_2(
        __v: *const VariantElementOfImplCorpusType,
    ) -> *const __alt<2, TupleElementOfImplCorpusTypeTuple> {
        AccessBase::__get_alt_impl_2::<_, _, _, _, UnionElementOfImplCorpusTypeList>(&raw const (*__v).__impl)
    }

    #[inline]
    pub unsafe fn __get_alt_element_of_impl_corpus_type_ref(
        __v: *mut variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
    ) -> *mut AltElementOfImplCorpusType {
        AccessBase::__get_alt_ref::<
            _,
            tuple_13<ElementOfImplCorpusType, u8, bool>,
            __union_0<UnionElementOfImplCorpusTypeTuple2, ElementOfImplCorpusType, ElementOfImplCorpusType>,
            _,
        >(&raw mut (*__v).__impl)
    }

    #[inline]
    pub unsafe fn __get_alt_tuple_ref(
        __v: *mut VariantElementOfImplCorpusType,
    ) -> *mut __alt<2, TupleElementOfImplCorpusTypeTuple> {
        AccessBase::__get_alt_ref::<
            _,
            TupleElementOfImplCorpusTypeTuple,
            UnionElementOfImplCorpusTypeList,
            *mut UnionAvailable_3<2, TupleElementOfImplCorpusTypeTuple, 3>,
        >(&raw mut (*__v).__impl)
    }
}

impl __base_dispatcher_2<0> {
    #[inline]
    pub unsafe fn __dispatch_generic_assign_closure_0(
        __f: *mut GenericAssignClosureMonostateCopyAssignment,
        __vs: *mut __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
        __vs_2: *const __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
    ) {
        __invoke_move_4::<_, *mut __alt<0, monostate>, *const __alt<0, monostate>, _, _, _, _, _, _, _, _, _>(
            __f,
            AccessBase::__get_alt::<_, _, *mut UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>(__vs),
            AccessBase::__get_alt_base_0(__vs_2),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_generic_assign_closure_0_move(
        __f: *mut GenericAssignClosureMonostateMoveAssignment,
        __vs: *mut __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
        __vs_2: *mut __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
    ) {
        __invoke_alt(
            __f,
            AccessBase::__get_alt::<_, _, *mut UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>(__vs),
            AccessBase::__get_alt::<_, _, UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>(__vs_2),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_generic_assign_closure_0_move_2(
        __f: *mut GenericAssignClosureFunctionType,
        __vs: *mut __base<UnionFunctionType>,
        __vs_2: *mut __base<UnionFunctionType>,
    ) {
        __invoke_move_4::<_, *mut __alt<0, FunctionType>, *mut __alt<0, FunctionType>, _, _, _, _, _, _, _, _, ()>(
            __f,
            AccessBase::__get_alt::<_, _, *mut UnionFunctionType>(__vs),
            AccessBase::__get_alt::<_, _, UnionFunctionType>(__vs_2),
        );
    }
}

impl __base_dispatcher<0> {
    #[inline]
    pub unsafe fn __dispatch_0_ref(__f: *mut DestroyClosureCopyableAny, __vs: *mut __base<UnionCopyableAny0>) {
        __invoke_with_2_args::<_, *mut __alt<0, CopyableAny>, _, _, _, _, 0, _>(
            __f,
            AccessBase::__get_alt::<_, _, *mut UnionCopyableAny0>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_ref_2(
        __f: *mut DestroyClosure<TraitsString>,
        __vs: *mut __base<UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>,
    ) {
        __invoke_with_2_args::<_, *mut __alt<0, CopyableAny>, _, _, _, _, 0, _>(
            __f,
            AccessBase::__get_alt::<_, _, *mut UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_ref_3(
        __f: *mut DestroyClosure<TraitsI8U8>,
        __vs: *mut __base<UnionAvailable<UnionI8VariantU8, 0>>,
    ) {
    }

    #[inline]
    pub unsafe fn __dispatch_0_ref_4(
        __f: *mut DestroyClosure<TraitsI8U16>,
        __vs: *mut __base<UnionAvailable<UnionI8VariantU16, 0>>,
    ) {
    }

    #[inline]
    pub unsafe fn __dispatch_0_ref_6(
        __f: *mut DestroyClosure<TraitsASTNode>,
        __vs: *mut __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
    ) {
    }

    #[inline]
    pub unsafe fn __dispatch_0_ref_7(__f: *mut DestroyClosure<TraitsF64>, __vs: *mut __base<UnionMonostateAvailable>) {}

    #[inline]
    pub unsafe fn __dispatch_0_ref_8(
        __f: *mut DestroyClosure<TraitsElementOfImplCorpusTypeVariant>,
        __vs: *mut __base<UnionElementOfImplCorpusTypeList>,
    ) {
        __invoke_with_2_args::<_, *mut AltElementOfImplCorpusTypeVariant, _, _, _, _, 0, _>(
            __f,
            AccessBase::__get_alt::<_, _, *mut UnionElementOfImplCorpusTypeList>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_ref_9(
        __f: *mut DestroyClosure<__traits<TupleVariant, TupleVariant>>,
        __vs: *mut __base<UnionTupleList>,
    ) {
        __invoke_with_2_args::<_, *mut __alt<0, TupleVariant>, _, _, _, _, 0, _>(
            __f,
            AccessBase::__get_alt::<_, _, *mut UnionTupleList>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_ref_24(
        __f: *mut DestroyClosure<__traits_3<FunctionType, StructType, ArrayType>>,
        __vs: *mut __base<UnionFunctionType>,
    ) {
        __invoke_with_2_args::<_, *mut __alt<0, FunctionType>, _, _, _, _, 0, _>(
            __f,
            AccessBase::__get_alt::<_, _, *mut UnionFunctionType>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0(
        __f: *mut GenericConstructClosureCopyableAnyCopyConstructor,
        __vs: *const __base<UnionCopyableAny0>,
    ) {
        __invoke_with_2_args::<_, *const __alt<0, CopyableAny>, _, _, _, _, 0, _>(
            __f,
            AccessBase::__get_alt_base_0(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_2(
        __f: *mut GenericConstructClosureCopyableAnyList,
        __vs: *const __base<UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>,
    ) {
        __invoke_with_2_args::<_, *const __alt<0, CopyableAny>, _, _, _, _, 0, _>(
            __f,
            AccessBase::__get_alt_base_0(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_3(
        __f: *mut GenericConstructClosureU8,
        __vs: *const __base<UnionAvailable<UnionI8VariantU8, 0>>,
    ) {
        __invoke_with_2_args::<
            _,
            __alt<0, ElementOfImplCorpusType>,
            *const __alt<0, ElementOfImplCorpusType>,
            _,
            *const ElementOfImplCorpusType,
            _,
            0,
            _,
        >(__f, *AccessBase::__get_alt_base_0(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_0_4(
        __f: *mut GenericConstructClosureU16,
        __vs: *const __base<UnionAvailable<UnionI8VariantU16, 0>>,
    ) {
        __invoke_with_2_args::<
            _,
            __alt<0, ElementOfImplCorpusType>,
            *const __alt<0, ElementOfImplCorpusType>,
            _,
            *const ElementOfImplCorpusType,
            _,
            0,
            _,
        >(__f, *AccessBase::__get_alt_base_0(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_0_5(
        __f: *mut GenericConstructClosureRegexpDFAEdge,
        __vs: *const __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
    ) {
        __invoke_with_2_args::<_, __alt<0, monostate>, *const __alt<0, monostate>, _, *const monostate, _, 0, _>(
            __f,
            *AccessBase::__get_alt_base_0(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_6(
        __f: *mut GenericConstructClosureString,
        __vs: *const __base<UnionMonostateAvailable>,
    ) {
        __invoke_with_2_args::<_, __alt<0, monostate>, *const __alt<0, monostate>, _, *const monostate, _, 0, _>(
            __f,
            *AccessBase::__get_alt_base_0(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_7(
        __f: *mut GenericConstructClosureElementOfImplCorpusTypeTuple,
        __vs: *const __base<UnionElementOfImplCorpusTypeList>,
    ) {
        __invoke_with_2_args::<_, *const AltElementOfImplCorpusTypeVariant, _, _, _, _, 0, _>(
            __f,
            AccessBase::__get_alt_base_0(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_8(
        __f: *mut GenericConstructClosureElementOfImplCorpusType,
        __vs: *const __base<UnionTupleList>,
    ) {
        __invoke_with_2_args::<_, *const __alt<0, TupleVariant>, _, _, _, _, 0, _>(
            __f,
            AccessBase::__get_alt_base_0(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_9(
        __f: *mut GenericConstructClosureFunctionType,
        __vs: *const __base<UnionFunctionType>,
    ) {
        __invoke_with_2_args::<_, *const __alt<0, FunctionType>, _, _, _, _, 0, _>(
            __f,
            AccessBase::__get_alt_base_0(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_move(
        __f: *mut GenericConstructClosureCopyableAnyMoveConstructor,
        __vs: *mut __base<UnionCopyableAny0>,
    ) {
        __invoke_with_2_args::<_, *mut __alt<0, CopyableAny>, _, _, _, _, 0, _>(
            __f,
            AccessBase::__get_alt::<_, _, UnionCopyableAny0>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_move_2(
        __f: *mut GenericConstructClosureCopyableAnyTuple,
        __vs: *mut __base<UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>,
    ) {
        __invoke_with_2_args::<_, *mut __alt<0, CopyableAny>, _, _, _, _, 0, _>(
            __f,
            AccessBase::__get_alt::<_, _, UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_move_3(
        __f: *mut GenericConstructClosureI8U8,
        __vs: *mut __base<UnionAvailable<UnionI8VariantU8, 0>>,
    ) {
        __invoke_with_2_args::<
            _,
            __alt<0, ElementOfImplCorpusType>,
            __alt<0, ElementOfImplCorpusType>,
            _,
            ElementOfImplCorpusType,
            _,
            0,
            _,
        >(__f, *AccessBase::__get_alt::<_, _, UnionAvailable<UnionI8VariantU8, 0>>(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_0_move_4(
        __f: *mut GenericConstructClosureI8U16,
        __vs: *mut __base<UnionAvailable<UnionI8VariantU16, 0>>,
    ) {
        __invoke_with_2_args::<
            _,
            __alt<0, ElementOfImplCorpusType>,
            __alt<0, ElementOfImplCorpusType>,
            _,
            ElementOfImplCorpusType,
            _,
            0,
            _,
        >(__f, *AccessBase::__get_alt::<_, _, UnionAvailable<UnionI8VariantU16, 0>>(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_0_move_5(
        __f: *mut GenericConstructClosureRegexpDFAEdgeVector,
        __vs: *mut __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
    ) {
        __invoke_with_2_args::<_, __alt<0, monostate>, __alt<0, monostate>, _, monostate, _, 0, _>(
            __f,
            *AccessBase::__get_alt::<_, _, UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_move_6(
        __f: *mut GenericConstructClosureUsize,
        __vs: *mut __base<UnionMonostateAvailable>,
    ) {
        __invoke_with_2_args::<_, __alt<0, monostate>, __alt<0, monostate>, _, monostate, _, 0, _>(
            __f,
            *AccessBase::__get_alt(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_move_7(
        __f: *mut GenericConstructClosureTupleVariant,
        __vs: *mut __base<UnionElementOfImplCorpusTypeList>,
    ) {
        __invoke_with_2_args::<_, *mut AltElementOfImplCorpusTypeVariant, _, _, _, _, 0, _>(
            __f,
            AccessBase::__get_alt::<_, _, UnionElementOfImplCorpusTypeList>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_move_8(__f: *mut GenericConstructClosureTupleList, __vs: *mut __base<UnionTupleList>) {
        __invoke_with_2_args::<_, *mut __alt<0, TupleVariant>, _, _, _, _, 0, _>(
            __f,
            AccessBase::__get_alt::<_, _, UnionTupleList>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_move_9(
        __f: *mut GenericConstructClosureStructType,
        __vs: *mut __base<UnionFunctionType>,
    ) {
        __invoke_with_2_args::<_, *mut __alt<0, FunctionType>, _, _, _, _, 0, _>(
            __f,
            AccessBase::__get_alt::<_, _, UnionFunctionType>(__vs),
        );
    }
}

impl __base_dispatcher_2<1> {
    #[inline]
    pub unsafe fn __dispatch_generic_assign_closure_1(
        __f: *mut GenericAssignClosureMonostateCopyAssignment,
        __vs: *mut __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
        __vs_2: *const __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
    ) {
        __invoke_move_4(
            __f,
            AccessBase::__get_alt_1::<
                _,
                vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>,
                *mut UnionAvailable<UnionRegexpDFAEdge, 0, monostate>,
                *mut UnionRegexpDFAEdge,
            >(__vs),
            AccessBase::__get_alt_base_1::<_, vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>(__vs_2),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_generic_assign_closure_1_move(
        __f: *mut GenericAssignClosureMonostateMoveAssignment,
        __vs: *mut __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
        __vs_2: *mut __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
    ) {
        __invoke_move_4::<_, _, _, _, _, _, _, _, _, _, _, *mut UnionRegexpDFAEdge>(
            __f,
            AccessBase::__get_alt_1::<
                _,
                vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>,
                *mut UnionAvailable<UnionRegexpDFAEdge, 0, monostate>,
                *mut UnionRegexpDFAEdge,
            >(__vs),
            AccessBase::__get_alt_1::<
                _,
                vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>,
                UnionAvailable<UnionRegexpDFAEdge, 0, monostate>,
                UnionRegexpDFAEdge,
            >(__vs_2),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_generic_assign_closure_1_move_2(
        __f: *mut GenericAssignClosureFunctionType,
        __vs: *mut __base<UnionFunctionType>,
        __vs_2: *mut __base<UnionFunctionType>,
    ) {
        __invoke_move_4::<_, *mut __alt<1, StructType>, *mut __alt<1, StructType>, _, _, _, _, _, _, _, _, ()>(
            __f,
            AccessBase::__get_alt_1::<_, _, *mut UnionFunctionType, _>(__vs),
            AccessBase::__get_alt_1::<_, _, UnionFunctionType, _>(__vs_2),
        );
    }
}

impl __base_dispatcher<1> {
    #[inline]
    pub unsafe fn __dispatch_1_ref(__f: *mut DestroyClosureCopyableAny, __vs: *mut __base<UnionCopyableAny0>) {
        __invoke_with_2_args::<_, *mut __alt<1, CopyableAny>, _, _, _, _, 0, _>(
            __f,
            AccessBase::__get_alt_1::<_, _, *mut UnionCopyableAny0, _>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_1_ref_2(
        __f: *mut DestroyClosure<TraitsString>,
        __vs: *mut __base<UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>,
    ) {
        __invoke_with_2_args::<_, _, _, _, _, _, 0, _>(
            __f,
            AccessBase::__get_alt_1::<
                _,
                TupleList<list<CopyableAny, allocator<CopyableAny>>>,
                *mut UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>,
                *mut UnionCopyableAnyList,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_1_ref_3(
        __f: *mut DestroyClosure<TraitsI8U8>,
        __vs: *mut __base<UnionAvailable<UnionI8VariantU8, 0>>,
    ) {
        __invoke_destroy_closure(
            __f,
            AccessBase::__get_alt_1::<
                _,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                *mut UnionAvailable<UnionI8VariantU8, 0>,
                *mut UnionI8VariantU8,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_1_ref_4(
        __f: *mut DestroyClosure<TraitsI8U16>,
        __vs: *mut __base<UnionAvailable<UnionI8VariantU16, 0>>,
    ) {
        __invoke_destroy_closure(
            __f,
            AccessBase::__get_alt_1::<
                _,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                *mut UnionAvailable<UnionI8VariantU16, 0>,
                *mut UnionI8VariantU16,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_1_ref_6(
        __f: *mut DestroyClosure<TraitsASTNode>,
        __vs: *mut __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
    ) {
        __invoke_with_2_args::<_, _, _, _, _, _, 0, _>(
            __f,
            AccessBase::__get_alt_1::<
                _,
                vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>,
                *mut UnionAvailable<UnionRegexpDFAEdge, 0, monostate>,
                *mut UnionRegexpDFAEdge,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_1_ref_7(__f: *mut DestroyClosure<TraitsF64>, __vs: *mut __base<UnionMonostateAvailable>) {}

    #[inline]
    pub unsafe fn __dispatch_1_ref_8(
        __f: *mut DestroyClosure<TraitsElementOfImplCorpusTypeVariant>,
        __vs: *mut __base<UnionElementOfImplCorpusTypeList>,
    ) {
        type_traits::__invoke_destroy_closure(
            __f,
            AccessBase::__get_alt_1::<
                _,
                TupleList<
                    list<
                        TupleElementOfImplCorpusTypeVariantVariant,
                        allocator<TupleElementOfImplCorpusTypeVariantVariant>,
                    >,
                >,
                *mut UnionElementOfImplCorpusTypeList,
                *mut UnionTupleVariant,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_1_ref_9(
        __f: *mut DestroyClosure<__traits<TupleVariant, TupleVariant>>,
        __vs: *mut __base<UnionTupleList>,
    ) {
        __invoke_with_2_args::<_, *mut __alt<1, TupleVariant>, _, _, _, _, 0, _>(
            __f,
            AccessBase::__get_alt_1::<_, _, *mut UnionTupleList, _>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_1_ref_24(
        __f: *mut DestroyClosure<__traits_3<FunctionType, StructType, ArrayType>>,
        __vs: *mut __base<UnionFunctionType>,
    ) {
        __invoke_with_2_args::<_, *mut __alt<1, StructType>, _, _, _, _, 0, _>(
            __f,
            AccessBase::__get_alt_1::<_, _, *mut UnionFunctionType, _>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_1(
        __f: *mut GenericConstructClosureCopyableAnyCopyConstructor,
        __vs: *const __base<UnionCopyableAny0>,
    ) {
        __invoke_generic_construct_closure_2::<_, _, CopyableAny>(__f, AccessBase::__get_alt_base_1(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_1_2(
        __f: *mut GenericConstructClosureCopyableAnyList,
        __vs: *const __base<UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>,
    ) {
        __invoke_with_2_args::<_, _, _, _, _, _, 0, _>(
            __f,
            AccessBase::__get_alt_base_1::<_, TupleList<list<CopyableAny, allocator<CopyableAny>>>>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_1_3(
        __f: *mut GenericConstructClosureU8,
        __vs: *const __base<UnionAvailable<UnionI8VariantU8, 0>>,
    ) {
        __invoke_with_2_args::<_, _, _, _, _, _, 0, _>(
            __f,
            AccessBase::__get_alt_base_1::<_, list<TupleI8Variant, allocator<TupleI8Variant>>>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_1_4(
        __f: *mut GenericConstructClosureU16,
        __vs: *const __base<UnionAvailable<UnionI8VariantU16, 0>>,
    ) {
        __invoke_with_2_args::<_, _, _, _, _, _, 0, _>(
            __f,
            AccessBase::__get_alt_base_1::<_, list<TupleI8Variant, allocator<TupleI8Variant>>>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_1_5(
        __f: *mut GenericConstructClosureRegexpDFAEdge,
        __vs: *const __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
    ) {
        __invoke_generic_construct_closure(
            __f,
            AccessBase::__get_alt_base_1::<_, vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_1_6(
        __f: *mut GenericConstructClosureString,
        __vs: *const __base<UnionMonostateAvailable>,
    ) {
        __invoke_with_2_args::<_, __alt<1, usize>, *const __alt<1, usize>, _, *const usize, _, 0, _>(
            __f,
            *AccessBase::__get_alt_base_1(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_1_7(
        __f: *mut GenericConstructClosureElementOfImplCorpusTypeTuple,
        __vs: *const __base<UnionElementOfImplCorpusTypeList>,
    ) {
        __invoke_with_2_args::<_, _, _, _, _, _, 0, _>(
            __f,
            AccessBase::__get_alt_base_1::<
                _,
                TupleList<
                    list<
                        TupleElementOfImplCorpusTypeVariantVariant,
                        allocator<TupleElementOfImplCorpusTypeVariantVariant>,
                    >,
                >,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_1_8(
        __f: *mut GenericConstructClosureElementOfImplCorpusType,
        __vs: *const __base<UnionTupleList>,
    ) {
        __invoke_with_2_args::<_, *const __alt<1, TupleVariant>, _, _, _, _, 0, _>(
            __f,
            AccessBase::__get_alt_base_1(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_1_9(
        __f: *mut GenericConstructClosureFunctionType,
        __vs: *const __base<UnionFunctionType>,
    ) {
        __invoke_generic_construct_closure_2::<_, _, StructType>(__f, AccessBase::__get_alt_base_1(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_1_move(
        __f: *mut GenericConstructClosureCopyableAnyMoveConstructor,
        __vs: *mut __base<UnionCopyableAny0>,
    ) {
        __invoke_generic_construct_closure_move::<_, _, CopyableAny>(
            __f,
            AccessBase::__get_alt_1::<_, _, UnionCopyableAny0, _>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_1_move_2(
        __f: *mut GenericConstructClosureCopyableAnyTuple,
        __vs: *mut __base<UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>,
    ) {
        __invoke_with_2_args::<_, _, _, _, _, _, 0, _>(
            __f,
            AccessBase::__get_alt_1::<
                _,
                TupleList<list<CopyableAny, allocator<CopyableAny>>>,
                UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>,
                UnionCopyableAnyList,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_1_move_3(
        __f: *mut GenericConstructClosureI8U8,
        __vs: *mut __base<UnionAvailable<UnionI8VariantU8, 0>>,
    ) {
        __invoke_with_2_args::<_, _, _, _, _, _, 0, _>(
            __f,
            AccessBase::__get_alt_1::<
                _,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                UnionAvailable<UnionI8VariantU8, 0>,
                UnionI8VariantU8,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_1_move_4(
        __f: *mut GenericConstructClosureI8U16,
        __vs: *mut __base<UnionAvailable<UnionI8VariantU16, 0>>,
    ) {
        __invoke_with_2_args::<_, _, _, _, _, _, 0, _>(
            __f,
            AccessBase::__get_alt_1::<
                _,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                UnionAvailable<UnionI8VariantU16, 0>,
                UnionI8VariantU16,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_1_move_5(
        __f: *mut GenericConstructClosureRegexpDFAEdgeVector,
        __vs: *mut __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
    ) {
        __invoke_generic_construct_closure_move(
            __f,
            AccessBase::__get_alt_1::<
                _,
                vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>,
                UnionAvailable<UnionRegexpDFAEdge, 0, monostate>,
                UnionRegexpDFAEdge,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_1_move_6(
        __f: *mut GenericConstructClosureUsize,
        __vs: *mut __base<UnionMonostateAvailable>,
    ) {
        __invoke_with_2_args::<_, __alt<1, usize>, __alt<1, usize>, _, usize, _, 0, _>(
            __f,
            *AccessBase::__get_alt_1::<_, _, UnionMonostateAvailable, _>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_1_move_7(
        __f: *mut GenericConstructClosureTupleVariant,
        __vs: *mut __base<UnionElementOfImplCorpusTypeList>,
    ) {
        __invoke_with_2_args::<_, _, _, _, _, _, 0, _>(
            __f,
            AccessBase::__get_alt_1::<
                _,
                TupleList<
                    list<
                        TupleElementOfImplCorpusTypeVariantVariant,
                        allocator<TupleElementOfImplCorpusTypeVariantVariant>,
                    >,
                >,
                UnionElementOfImplCorpusTypeList,
                UnionTupleVariant,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_1_move_8(__f: *mut GenericConstructClosureTupleList, __vs: *mut __base<UnionTupleList>) {
        __invoke_with_2_args::<_, *mut __alt<1, TupleVariant>, _, _, _, _, 0, _>(
            __f,
            AccessBase::__get_alt_1::<_, _, UnionTupleList, _>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_1_move_9(
        __f: *mut GenericConstructClosureStructType,
        __vs: *mut __base<UnionFunctionType>,
    ) {
        __invoke_generic_construct_closure_move::<_, _, StructType>(
            __f,
            AccessBase::__get_alt_1::<_, _, UnionFunctionType, _>(__vs),
        );
    }
}

impl __base_dispatcher_2<2> {
    #[inline]
    pub unsafe fn __dispatch_generic_assign_closure_2(
        __f: *mut GenericAssignClosureMonostateCopyAssignment,
        __vs: *mut __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
        __vs_2: *const __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
    ) {
        __invoke_move_4(
            __f,
            AccessBase::__get_alt_2::<
                _,
                vector<ASTNode, allocator<ASTNode>>,
                *mut UnionAvailable<UnionRegexpDFAEdge, 0, monostate>,
                *mut UnionRegexpDFAEdge,
            >(__vs),
            AccessBase::__get_alt_base_2::<_, vector<ASTNode, allocator<ASTNode>>>(__vs_2),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_generic_assign_closure_2_move(
        __f: *mut GenericAssignClosureMonostateMoveAssignment,
        __vs: *mut __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
        __vs_2: *mut __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
    ) {
        __invoke_alt_2(
            __f,
            AccessBase::__get_alt_2::<
                _,
                vector<ASTNode, allocator<ASTNode>>,
                *mut UnionAvailable<UnionRegexpDFAEdge, 0, monostate>,
                *mut UnionRegexpDFAEdge,
            >(__vs),
            AccessBase::__get_alt_2::<
                _,
                vector<ASTNode, allocator<ASTNode>>,
                UnionAvailable<UnionRegexpDFAEdge, 0, monostate>,
                UnionRegexpDFAEdge,
            >(__vs_2),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_generic_assign_closure_2_move_2(
        __f: *mut GenericAssignClosureFunctionType,
        __vs: *mut __base<UnionFunctionType>,
        __vs_2: *mut __base<UnionFunctionType>,
    ) {
        __invoke_alt_3(
            __f,
            AccessBase::__get_alt_2::<_, _, *mut UnionFunctionType, *mut UnionAvailable_3<2, ArrayType, 3>>(__vs),
            AccessBase::__get_alt_2::<_, _, UnionFunctionType, UnionAvailable_3<2, ArrayType, 3>>(__vs_2),
        );
    }
}

impl __base_dispatcher<2> {
    #[inline]
    pub unsafe fn __dispatch_2_ref(__f: *mut DestroyClosureCopyableAny, __vs: *mut __base<UnionCopyableAny0>) {
        __invoke_with_2_args::<_, *mut __alt<2, CopyableAny>, _, _, _, _, 0, _>(
            __f,
            AccessBase::__get_alt_2::<_, _, *mut UnionCopyableAny0, _>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_2_ref_2(
        __f: *mut DestroyClosure<TraitsString>,
        __vs: *mut __base<UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>,
    ) {
        __invoke_with_2_args::<_, _, _, _, _, _, 0, _>(
            __f,
            AccessBase::__get_alt_2::<
                _,
                TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
                *mut UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>,
                *mut UnionCopyableAnyList,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_2_ref_3(
        __f: *mut DestroyClosure<TraitsI8U8>,
        __vs: *mut __base<UnionAvailable<UnionI8VariantU8, 0>>,
    ) {
        __invoke_destroy_closure(
            __f,
            AccessBase::__get_alt_2::<
                _,
                list<TupleI8, allocator<TupleI8>>,
                *mut UnionAvailable<UnionI8VariantU8, 0>,
                *mut UnionI8VariantU8,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_2_ref_4(
        __f: *mut DestroyClosure<TraitsI8U16>,
        __vs: *mut __base<UnionAvailable<UnionI8VariantU16, 0>>,
    ) {
        __invoke_destroy_closure(
            __f,
            AccessBase::__get_alt_2::<
                _,
                list<TupleI8, allocator<TupleI8>>,
                *mut UnionAvailable<UnionI8VariantU16, 0>,
                *mut UnionI8VariantU16,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_2_ref_5(
        __f: *mut DestroyClosure<TraitsASTNode>,
        __vs: *mut __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
    ) {
        __invoke_destroy_closure_3(
            __f,
            AccessBase::__get_alt_2::<
                _,
                vector<ASTNode, allocator<ASTNode>>,
                *mut UnionAvailable<UnionRegexpDFAEdge, 0, monostate>,
                *mut UnionRegexpDFAEdge,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_2_ref_6(__f: *mut DestroyClosure<TraitsF64>, __vs: *mut __base<UnionMonostateAvailable>) {}

    #[inline]
    pub unsafe fn __dispatch_2_ref_7(
        __f: *mut DestroyClosure<TraitsElementOfImplCorpusTypeVariant>,
        __vs: *mut __base<UnionElementOfImplCorpusTypeList>,
    ) {
    }

    #[inline]
    pub unsafe fn __dispatch_2_ref_8(
        __f: *mut DestroyClosure<__traits_3<FunctionType, StructType, ArrayType>>,
        __vs: *mut __base<UnionFunctionType>,
    ) {
    }

    #[inline]
    pub unsafe fn __dispatch_2(
        __f: *mut GenericConstructClosureCopyableAnyCopyConstructor,
        __vs: *const __base<UnionCopyableAny0>,
    ) {
        __invoke_with_2_args::<_, *const __alt<2, CopyableAny>, _, _, _, _, 0, _>(
            __f,
            AccessBase::__get_alt_base_2(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_2_2(
        __f: *mut GenericConstructClosureCopyableAnyList,
        __vs: *const __base<UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>,
    ) {
        crate::lib::type_traits::__invoke_generic_construct_closure(
            __f,
            AccessBase::__get_alt_base_2::<
                _,
                TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_2_3(
        __f: *mut GenericConstructClosureU8,
        __vs: *const __base<UnionAvailable<UnionI8VariantU8, 0>>,
    ) {
        crate::lib::type_traits::__invoke_generic_construct_closure(
            __f,
            AccessBase::__get_alt_base_2::<_, list<TupleI8, allocator<TupleI8>>>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_2_4(
        __f: *mut GenericConstructClosureU16,
        __vs: *const __base<UnionAvailable<UnionI8VariantU16, 0>>,
    ) {
        crate::lib::type_traits::__invoke_generic_construct_closure(
            __f,
            AccessBase::__get_alt_base_2::<_, list<TupleI8, allocator<TupleI8>>>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_2_5(
        __f: *mut GenericConstructClosureRegexpDFAEdge,
        __vs: *const __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
    ) {
        type_traits::__invoke_generic_construct_closure_2(
            __f,
            AccessBase::__get_alt_base_2::<_, vector<ASTNode, allocator<ASTNode>>>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_2_6(
        __f: *mut GenericConstructClosureString,
        __vs: *const __base<UnionMonostateAvailable>,
    ) {
        __invoke_with_2_args::<_, __alt<2, f64>, *const __alt<2, f64>, _, *const f64, _, 0, _>(
            __f,
            *AccessBase::__get_alt_base_2(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_2_7(
        __f: *mut GenericConstructClosureElementOfImplCorpusTypeTuple,
        __vs: *const __base<UnionElementOfImplCorpusTypeList>,
    ) {
        __invoke_with_2_args::<_, *const __alt<2, TupleElementOfImplCorpusTypeTuple>, _, _, _, _, 0, _>(
            __f,
            AccessBase::__get_alt_base_2(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_2_8(
        __f: *mut GenericConstructClosureFunctionType,
        __vs: *const __base<UnionFunctionType>,
    ) {
        __invoke_with_2_args::<_, *const __alt<2, ArrayType>, _, _, _, _, 0, _>(
            __f,
            AccessBase::__get_alt_base_2(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_2_move(
        __f: *mut GenericConstructClosureCopyableAnyMoveConstructor,
        __vs: *mut __base<UnionCopyableAny0>,
    ) {
        __invoke_with_2_args::<_, *mut __alt<2, CopyableAny>, _, _, _, _, 0, _>(
            __f,
            AccessBase::__get_alt_2::<_, _, UnionCopyableAny0, _>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_2_move_2(
        __f: *mut GenericConstructClosureCopyableAnyTuple,
        __vs: *mut __base<UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>,
    ) {
        __invoke_generic_construct_closure_move_2(
            __f,
            AccessBase::__get_alt_2::<
                _,
                TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
                UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>,
                UnionCopyableAnyList,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_2_move_3(
        __f: *mut GenericConstructClosureI8U8,
        __vs: *mut __base<UnionAvailable<UnionI8VariantU8, 0>>,
    ) {
        __invoke_generic_construct_closure_move_2(
            __f,
            AccessBase::__get_alt_2::<
                _,
                list<TupleI8, allocator<TupleI8>>,
                UnionAvailable<UnionI8VariantU8, 0>,
                UnionI8VariantU8,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_2_move_4(
        __f: *mut GenericConstructClosureI8U16,
        __vs: *mut __base<UnionAvailable<UnionI8VariantU16, 0>>,
    ) {
        __invoke_generic_construct_closure_move_2(
            __f,
            AccessBase::__get_alt_2::<
                _,
                list<TupleI8, allocator<TupleI8>>,
                UnionAvailable<UnionI8VariantU16, 0>,
                UnionI8VariantU16,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_2_move_5(
        __f: *mut GenericConstructClosureRegexpDFAEdgeVector,
        __vs: *mut __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
    ) {
        __invoke_with_2_args::<_, _, _, _, _, _, 0, _>(
            __f,
            AccessBase::__get_alt_2::<
                _,
                vector<ASTNode, allocator<ASTNode>>,
                UnionAvailable<UnionRegexpDFAEdge, 0, monostate>,
                UnionRegexpDFAEdge,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_2_move_6(
        __f: *mut GenericConstructClosureUsize,
        __vs: *mut __base<UnionMonostateAvailable>,
    ) {
        __invoke_with_2_args::<_, __alt<2, f64>, __alt<2, f64>, _, f64, _, 0, _>(
            __f,
            *AccessBase::__get_alt_2::<_, _, UnionMonostateAvailable, _>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_2_move_7(
        __f: *mut GenericConstructClosureTupleVariant,
        __vs: *mut __base<UnionElementOfImplCorpusTypeList>,
    ) {
        __invoke_with_2_args::<_, *mut __alt<2, TupleElementOfImplCorpusTypeTuple>, _, _, _, _, 0, _>(
            __f,
            AccessBase::__get_alt_2::<
                _,
                _,
                UnionElementOfImplCorpusTypeList,
                UnionAvailable_3<2, TupleElementOfImplCorpusTypeTuple, 3>,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_2_move_8(
        __f: *mut GenericConstructClosureStructType,
        __vs: *mut __base<UnionFunctionType>,
    ) {
        __invoke_with_2_args::<_, *mut __alt<2, ArrayType>, _, _, _, _, 0, _>(
            __f,
            AccessBase::__get_alt_2::<_, _, UnionFunctionType, UnionAvailable_3<2, ArrayType, 3>>(__vs),
        );
    }
}

impl __base_dispatcher<3> {
    #[inline]
    pub unsafe fn __dispatch_3_ref(__f: *mut DestroyClosureCopyableAny, __vs: *mut __base<UnionCopyableAny0>) {
        __invoke_with_2_args::<_, *mut __alt<3, CopyableAny>, _, _, _, _, 0, _>(
            __f,
            AccessBase::__get_alt_3::<_, _, *mut UnionCopyableAny0, _>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_3_ref_2(
        __f: *mut DestroyClosure<TraitsI8U8>,
        __vs: *mut __base<UnionAvailable<UnionI8VariantU8, 0>>,
    ) {
        __invoke_with_2_args::<_, _, _, _, _, _, 0, _>(
            __f,
            AccessBase::__get_alt_3::<_, vector<u8, allocator<u8>>, *mut UnionAvailable<UnionI8VariantU8, 0>, ()>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_3_ref_3(
        __f: *mut DestroyClosure<TraitsI8U16>,
        __vs: *mut __base<UnionAvailable<UnionI8VariantU16, 0>>,
    ) {
        __invoke_with_2_args::<_, _, _, _, _, _, 0, _>(
            __f,
            AccessBase::__get_alt_3::<_, vector<u16, allocator<u16>>, *mut UnionAvailable<UnionI8VariantU16, 0>, ()>(
                __vs,
            ),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_3_ref_4(__f: *mut DestroyClosure<TraitsF64>, __vs: *mut __base<UnionMonostateAvailable>) {
        __invoke_with_2_args::<_, _, _, _, _, _, 0, _>(
            __f,
            AccessBase::__get_alt_3::<_, string, *mut UnionMonostateAvailable, *mut UnionStringBasicString>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_3(
        __f: *mut GenericConstructClosureCopyableAnyCopyConstructor,
        __vs: *const __base<UnionCopyableAny0>,
    ) {
        __invoke_with_2_args::<_, *const __alt<3, CopyableAny>, _, _, _, _, 0, _>(
            __f,
            AccessBase::__get_alt_base_3(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_3_2(
        __f: *mut GenericConstructClosureU8,
        __vs: *const __base<UnionAvailable<UnionI8VariantU8, 0>>,
    ) {
        __invoke_with_2_args::<_, _, _, _, _, _, 0, _>(
            __f,
            AccessBase::__get_alt_base_3::<_, vector<u8, allocator<u8>>>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_3_3(
        __f: *mut GenericConstructClosureU16,
        __vs: *const __base<UnionAvailable<UnionI8VariantU16, 0>>,
    ) {
        __invoke_with_2_args::<_, _, _, _, _, _, 0, _>(
            __f,
            AccessBase::__get_alt_base_3::<_, vector<u16, allocator<u16>>>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_3_4(
        __f: *mut GenericConstructClosureString,
        __vs: *const __base<UnionMonostateAvailable>,
    ) {
        __invoke_with_2_args::<_, _, _, _, _, _, 0, _>(__f, AccessBase::__get_alt_base_3::<_, string>(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_3_move(
        __f: *mut GenericConstructClosureCopyableAnyMoveConstructor,
        __vs: *mut __base<UnionCopyableAny0>,
    ) {
        __invoke_with_2_args::<_, *mut __alt<3, CopyableAny>, _, _, _, _, 0, _>(
            __f,
            AccessBase::__get_alt_3::<_, _, UnionCopyableAny0, _>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_3_move_2(
        __f: *mut GenericConstructClosureI8U8,
        __vs: *mut __base<UnionAvailable<UnionI8VariantU8, 0>>,
    ) {
        __invoke_with_2_args::<_, _, _, _, _, _, 0, _>(
            __f,
            AccessBase::__get_alt_3::<_, vector<u8, allocator<u8>>, UnionAvailable<UnionI8VariantU8, 0>, ()>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_3_move_3(
        __f: *mut GenericConstructClosureI8U16,
        __vs: *mut __base<UnionAvailable<UnionI8VariantU16, 0>>,
    ) {
        __invoke_with_2_args::<_, _, _, _, _, _, 0, _>(
            __f,
            AccessBase::__get_alt_3::<_, vector<u16, allocator<u16>>, UnionAvailable<UnionI8VariantU16, 0>, ()>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_3_move_4(
        __f: *mut GenericConstructClosureUsize,
        __vs: *mut __base<UnionMonostateAvailable>,
    ) {
        __invoke_with_2_args::<_, _, _, _, _, _, 0, _>(
            __f,
            AccessBase::__get_alt_3::<_, string, UnionMonostateAvailable, UnionStringBasicString>(__vs),
        );
    }
}

impl __base_dispatcher<4> {
    #[inline]
    pub unsafe fn __dispatch_4_ref(__f: *mut DestroyClosure<TraitsF64>, __vs: *mut __base<UnionMonostateAvailable>) {
        __invoke_destroy_closure_3(__f, AccessBase::__get_alt_4::<*mut UnionStringBasicString>(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_4(__f: *mut GenericConstructClosureString, __vs: *const __base<UnionMonostateAvailable>) {
        __invoke_with_2_args::<_, _, _, _, _, _, 0, _>(__f, AccessBase::__get_alt_base_4(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_4_move(
        __f: *mut GenericConstructClosureUsize,
        __vs: *mut __base<UnionMonostateAvailable>,
    ) {
        __invoke_with_2_args::<_, _, _, _, _, _, 0, _>(__f, AccessBase::__get_alt_4::<UnionStringBasicString>(__vs));
    }
}

impl VisitationBase {
    #[inline]
    pub unsafe fn __visit_alt_at_copyable_any_copy_constructor(
        __index: usize,
        __visitor: *mut GenericConstructClosureCopyableAnyCopyConstructor,
        __vs: *const CopyConstructorCopyableAny,
    ) {
        rt::known(*__farray::<
            Option<unsafe fn(*mut GenericConstructClosureCopyableAnyCopyConstructor, *const __base<UnionCopyableAny0>)>,
            4,
        >::index(VISIT_ALT_AT_FDIAGONAL_COPYABLE_ANY_COPY_CONSTRUCTOR.p(), __index))(
            __visitor,
            __base::__as_base(&raw const (*__vs).base.base.base.base),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_copyable_any_copy_constructor_2(
        __index: usize,
        __visitor: *mut GenericConstructClosureCopyableAnyList,
        __vs: *const CopyConstructorStringTuple,
    ) {
        rt::known(*__farray_3_6::index(VISIT_ALT_AT_FDIAGONAL_COPYABLE_ANY_COPY_CONSTRUCTOR_2.p(), __index))(
            __visitor,
            __base::__as_base(&raw const (*__vs).base.base.base.base),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_element_of_impl_corpus_type_copy_constructor(
        __index: usize,
        __visitor: *mut GenericConstructClosureU8,
        __vs: *const __copy_constructor<TraitsI8U8, UnionAvailable<UnionI8VariantU8, 0>>,
    ) {
        rt::known(*__farray_4_3::index(
            VISIT_ALT_AT_FDIAGONAL_ELEMENT_OF_IMPL_CORPUS_TYPE_COPY_CONSTRUCTOR.p(),
            __index,
        ))(__visitor, __base::__as_base(&raw const (*__vs).base.base.base.base));
    }

    #[inline]
    pub unsafe fn __visit_alt_at_element_of_impl_corpus_type_copy_constructor_2(
        __index: usize,
        __visitor: *mut GenericConstructClosureU16,
        __vs: *const __copy_constructor<TraitsI8U16, UnionAvailable<UnionI8VariantU16, 0>>,
    ) {
        rt::known(*__farray_4_4::index(
            VISIT_ALT_AT_FDIAGONAL_ELEMENT_OF_IMPL_CORPUS_TYPE_COPY_CONSTRUCTOR_2.p(),
            __index,
        ))(__visitor, __base::__as_base(&raw const (*__vs).base.base.base.base));
    }

    #[inline]
    pub unsafe fn __visit_alt_at_monostate_copy_constructor(
        __index: usize,
        __visitor: *mut GenericConstructClosureRegexpDFAEdge,
        __vs: *const CopyConstructorASTNode,
    ) {
        rt::known(*__farray_3_7::index(VISIT_ALT_AT_FDIAGONAL_MONOSTATE_COPY_CONSTRUCTOR.p(), __index))(
            __visitor,
            __base::__as_base(&raw const (*__vs).base.base.base.base),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_monostate_copy_constructor_2(
        __index: usize,
        __visitor: *mut GenericConstructClosureString,
        __vs: *const __copy_constructor<TraitsF64, UnionMonostateAvailable>,
    ) {
        rt::known(*__farray::<
            Option<unsafe fn(*mut GenericConstructClosureString, *const __base<UnionMonostateAvailable>)>,
            5,
        >::index(VISIT_ALT_AT_FDIAGONAL_MONOSTATE_COPY_CONSTRUCTOR_2.p(), __index))(
            __visitor,
            __base::__as_base(&raw const (*__vs).base.base.base.base),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_variant(
        __index: usize,
        __visitor: *mut GenericConstructClosureElementOfImplCorpusTypeTuple,
        __vs: *const __copy_constructor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>,
    ) {
        rt::known(*__farray::<
            Option<
                unsafe fn(
                    *mut GenericConstructClosureElementOfImplCorpusTypeTuple,
                    *const __base<UnionElementOfImplCorpusTypeList>,
                ),
            >,
            3,
        >::index(VISIT_ALT_AT_FDIAGONAL_VARIANT.p(), __index))(
            __visitor,
            __base::__as_base(__vs as *const __base<UnionElementOfImplCorpusTypeList>),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_variant_2(
        __index: usize,
        __visitor: *mut GenericConstructClosureElementOfImplCorpusType,
        __vs: *const __copy_constructor<__traits<TupleVariant, TupleVariant>, UnionTupleList>,
    ) {
        rt::known(*__farray::<
            Option<unsafe fn(*mut GenericConstructClosureElementOfImplCorpusType, *const __base<UnionTupleList>)>,
            2,
        >::index(VISIT_ALT_AT_FDIAGONAL_VARIANT_2.p(), __index))(
            __visitor,
            __base::__as_base(&raw const (*__vs).base.base.base.base),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_function_type_copy_constructor(
        __index: usize,
        __visitor: *mut GenericConstructClosureFunctionType,
        __vs: *const CopyConstructorArrayType,
    ) {
        rt::known(*__farray::<
            Option<unsafe fn(*mut GenericConstructClosureFunctionType, *const __base<UnionFunctionType>)>,
            3,
        >::index(VISIT_ALT_AT_FDIAGONAL_FUNCTION_TYPE_COPY_CONSTRUCTOR.p(), __index))(
            __visitor,
            __base::__as_base(&raw const (*__vs).base.base.base.base),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_copyable_any_move_constructor(
        __index: usize,
        __visitor: *mut GenericConstructClosureCopyableAnyMoveConstructor,
        __vs: *mut MoveConstructorCopyableAny,
    ) {
        rt::known(*__farray::<
            Option<unsafe fn(*mut GenericConstructClosureCopyableAnyMoveConstructor, *mut __base<UnionCopyableAny0>)>,
            4,
        >::index(VISIT_ALT_AT_FDIAGONAL_COPYABLE_ANY_MOVE_CONSTRUCTOR.p(), __index))(
            __visitor,
            __base::__as_base_move(__vs as *mut __base<UnionCopyableAny0>),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_copyable_any_move_constructor_2(
        __index: usize,
        __visitor: *mut GenericConstructClosureCopyableAnyTuple,
        __vs: *mut MoveConstructorStringTuple,
    ) {
        rt::known(*__farray_3_8::index(VISIT_ALT_AT_FDIAGONAL_COPYABLE_ANY_MOVE_CONSTRUCTOR_2.p(), __index))(
            __visitor,
            __base::__as_base_move(__vs as *mut __base<UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_element_of_impl_corpus_type_move_constructor(
        __index: usize,
        __visitor: *mut GenericConstructClosureI8U8,
        __vs: *mut __move_constructor<TraitsI8U8, UnionAvailable<UnionI8VariantU8, 0>>,
    ) {
        rt::known(*__farray_4_5::index(
            VISIT_ALT_AT_FDIAGONAL_ELEMENT_OF_IMPL_CORPUS_TYPE_MOVE_CONSTRUCTOR.p(),
            __index,
        ))(__visitor, __base::__as_base_move(__vs as *mut __base<UnionAvailable<UnionI8VariantU8, 0>>));
    }

    #[inline]
    pub unsafe fn __visit_alt_at_element_of_impl_corpus_type_move_constructor_2(
        __index: usize,
        __visitor: *mut GenericConstructClosureI8U16,
        __vs: *mut __move_constructor<TraitsI8U16, UnionAvailable<UnionI8VariantU16, 0>>,
    ) {
        rt::known(*__farray_4_6::index(
            VISIT_ALT_AT_FDIAGONAL_ELEMENT_OF_IMPL_CORPUS_TYPE_MOVE_CONSTRUCTOR_2.p(),
            __index,
        ))(__visitor, __base::__as_base_move(__vs as *mut __base<UnionAvailable<UnionI8VariantU16, 0>>));
    }

    #[inline]
    pub unsafe fn __visit_alt_at_monostate_move_constructor(
        __index: usize,
        __visitor: *mut GenericConstructClosureRegexpDFAEdgeVector,
        __vs: *mut MoveConstructorASTNode,
    ) {
        rt::known(*__farray_3_9::index(VISIT_ALT_AT_FDIAGONAL_MONOSTATE_MOVE_CONSTRUCTOR.p(), __index))(
            __visitor,
            __base::__as_base_move(__vs as *mut __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_monostate_move_constructor_2(
        __index: usize,
        __visitor: *mut GenericConstructClosureUsize,
        __vs: *mut __move_constructor<TraitsF64, UnionMonostateAvailable>,
    ) {
        rt::known(*__farray::<
            Option<unsafe fn(*mut GenericConstructClosureUsize, *mut __base<UnionMonostateAvailable>)>,
            5,
        >::index(VISIT_ALT_AT_FDIAGONAL_MONOSTATE_MOVE_CONSTRUCTOR_2.p(), __index))(
            __visitor,
            __base::__as_base_move(__vs as *mut __base<UnionMonostateAvailable>),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_tuple(
        __index: usize,
        __visitor: *mut GenericConstructClosureTupleVariant,
        __vs: *mut __move_constructor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>,
    ) {
        rt::known(*__farray::<
            Option<unsafe fn(*mut GenericConstructClosureTupleVariant, *mut __base<UnionElementOfImplCorpusTypeList>)>,
            3,
        >::index(VISIT_ALT_AT_FDIAGONAL_TUPLE.p(), __index))(
            __visitor,
            __base::__as_base_move(__vs as *mut __base<UnionElementOfImplCorpusTypeList>),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_tuple_2(
        __index: usize,
        __visitor: *mut GenericConstructClosureTupleList,
        __vs: *mut __move_constructor<__traits<TupleVariant, TupleVariant>, UnionTupleList>,
    ) {
        rt::known(*__farray::<Option<unsafe fn(*mut GenericConstructClosureTupleList, *mut __base<UnionTupleList>)>, 2>::index(VISIT_ALT_AT_FDIAGONAL_TUPLE_2.p(), __index))(__visitor, __base::__as_base_move(__vs as *mut __base<UnionTupleList>));
    }

    #[inline]
    pub unsafe fn __visit_alt_at_function_type_move_constructor(
        __index: usize,
        __visitor: *mut GenericConstructClosureStructType,
        __vs: *mut MoveConstructorArrayType,
    ) {
        rt::known(*__farray::<
            Option<unsafe fn(*mut GenericConstructClosureStructType, *mut __base<UnionFunctionType>)>,
            3,
        >::index(VISIT_ALT_AT_FDIAGONAL_FUNCTION_TYPE_MOVE_CONSTRUCTOR.p(), __index))(
            __visitor,
            __base::__as_base_move(__vs as *mut __base<UnionFunctionType>),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_monostate_assignment_copy_assignment(
        __index: usize,
        __visitor: *mut GenericAssignClosureMonostateCopyAssignment,
        __vs: *mut __assignment<TraitsASTNode, CopyConstructorASTNode>,
        __vs_2: *const __copy_assignment<TraitsASTNode, CopyConstructorASTNode>,
    ) {
        rt::known(*__farray_3_10::index(VISIT_ALT_AT_FDIAGONAL_MONOSTATE_ASSIGNMENT_COPY_ASSIGNMENT.p(), __index))(
            __visitor,
            __base::__as_base_mut(&raw mut (*__vs).base.base.base.base.base),
            __base::__as_base(&raw const (*__vs_2).base.base.base.base.base.base.base),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_monostate_assignment_move_assignment(
        __index: usize,
        __visitor: *mut GenericAssignClosureMonostateMoveAssignment,
        __vs: *mut __assignment<TraitsASTNode, CopyConstructorASTNode>,
        __vs_2: *mut __move_assignment<TraitsASTNode, CopyConstructorASTNode>,
    ) {
        rt::known(*__farray_3_11::index(VISIT_ALT_AT_FDIAGONAL_MONOSTATE_ASSIGNMENT_MOVE_ASSIGNMENT.p(), __index))(
            __visitor,
            __base::__as_base_mut(&raw mut (*__vs).base.base.base.base.base),
            __base::__as_base_move(__vs_2 as *mut __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_function_type_assignment(
        __index: usize,
        __visitor: *mut GenericAssignClosureFunctionType,
        __vs: *mut AssignmentStructType,
        __vs_2: *mut MoveAssignmentArrayType,
    ) {
        rt::known(*__farray_3_12::index(VISIT_ALT_AT_FDIAGONAL_FUNCTION_TYPE_ASSIGNMENT.p(), __index))(
            __visitor,
            __base::__as_base_mut(&raw mut (*__vs).base.base.base.base.base),
            __base::__as_base_move(__vs_2 as *mut __base<UnionFunctionType>),
        );
    }
}

pub static VISIT_ALT_AT_FDIAGONAL_COPYABLE_ANY_MOVE_CONSTRUCTOR: rt::Const<
    __farray<
        Option<unsafe fn(*mut GenericConstructClosureCopyableAnyMoveConstructor, *mut __base<UnionCopyableAny0>)>,
        4,
    >,
> = rt::Const::new(__farray::<
    Option<unsafe fn(*mut GenericConstructClosureCopyableAnyMoveConstructor, *mut __base<UnionCopyableAny0>)>,
    4,
> {
    __buf: [
        Some(__base_dispatcher::<0>::__dispatch_0_move),
        Some(__base_dispatcher::<1>::__dispatch_1_move),
        Some(__base_dispatcher::<2>::__dispatch_2_move),
        Some(__base_dispatcher::<3>::__dispatch_3_move),
    ],
});

pub static VISIT_ALT_AT_FDIAGONAL_FUNCTION_TYPE_MOVE_CONSTRUCTOR: rt::Const<
    __farray<Option<unsafe fn(*mut GenericConstructClosureStructType, *mut __base<UnionFunctionType>)>, 3>,
> = rt::Const::new(__farray::<
    Option<unsafe fn(*mut GenericConstructClosureStructType, *mut __base<UnionFunctionType>)>,
    3,
> {
    __buf: [
        Some(__base_dispatcher::<0>::__dispatch_0_move_9),
        Some(__base_dispatcher::<1>::__dispatch_1_move_9),
        Some(__base_dispatcher::<2>::__dispatch_2_move_8),
    ],
});

pub static VISIT_ALT_AT_FDIAGONAL_COPYABLE_ANY_COPY_CONSTRUCTOR_2: rt::Const<__farray_3_6> =
    rt::Const::new(__farray_3_6 {
        __buf: [
            Some(__base_dispatcher::<0>::__dispatch_0_2),
            Some(__base_dispatcher::<1>::__dispatch_1_2),
            Some(__base_dispatcher::<2>::__dispatch_2_2),
        ],
    });

pub static VISIT_ALT_AT_FDIAGONAL_ELEMENT_OF_IMPL_CORPUS_TYPE_MOVE_CONSTRUCTOR_2: rt::Const<__farray_4_6> =
    rt::Const::new(__farray_4_6 {
        __buf: [
            Some(__base_dispatcher::<0>::__dispatch_0_move_4),
            Some(__base_dispatcher::<1>::__dispatch_1_move_4),
            Some(__base_dispatcher::<2>::__dispatch_2_move_4),
            Some(__base_dispatcher::<3>::__dispatch_3_move_3),
        ],
    });

pub static VISIT_ALT_AT_FDIAGONAL_ELEMENT_OF_IMPL_CORPUS_TYPE_COPY_CONSTRUCTOR: rt::Const<__farray_4_3> =
    rt::Const::new(__farray_4_3 {
        __buf: [
            Some(__base_dispatcher::<0>::__dispatch_0_3),
            Some(__base_dispatcher::<1>::__dispatch_1_3),
            Some(__base_dispatcher::<2>::__dispatch_2_3),
            Some(__base_dispatcher::<3>::__dispatch_3_2),
        ],
    });

pub static VISIT_ALT_AT_FDIAGONAL_ELEMENT_OF_IMPL_CORPUS_TYPE_MOVE_CONSTRUCTOR: rt::Const<__farray_4_5> =
    rt::Const::new(__farray_4_5 {
        __buf: [
            Some(__base_dispatcher::<0>::__dispatch_0_move_3),
            Some(__base_dispatcher::<1>::__dispatch_1_move_3),
            Some(__base_dispatcher::<2>::__dispatch_2_move_3),
            Some(__base_dispatcher::<3>::__dispatch_3_move_2),
        ],
    });

pub static VISIT_ALT_AT_FDIAGONAL_VARIANT_2: rt::Const<
    __farray<Option<unsafe fn(*mut GenericConstructClosureElementOfImplCorpusType, *const __base<UnionTupleList>)>, 2>,
> = rt::Const::new(__farray::<
    Option<unsafe fn(*mut GenericConstructClosureElementOfImplCorpusType, *const __base<UnionTupleList>)>,
    2,
> {
    __buf: [Some(__base_dispatcher::<0>::__dispatch_0_8), Some(__base_dispatcher::<1>::__dispatch_1_8)],
});

pub static VISIT_ALT_AT_FDIAGONAL_TUPLE: rt::Const<
    __farray<
        Option<unsafe fn(*mut GenericConstructClosureTupleVariant, *mut __base<UnionElementOfImplCorpusTypeList>)>,
        3,
    >,
> = rt::Const::new(__farray::<
    Option<unsafe fn(*mut GenericConstructClosureTupleVariant, *mut __base<UnionElementOfImplCorpusTypeList>)>,
    3,
> {
    __buf: [
        Some(__base_dispatcher::<0>::__dispatch_0_move_7),
        Some(__base_dispatcher::<1>::__dispatch_1_move_7),
        Some(__base_dispatcher::<2>::__dispatch_2_move_7),
    ],
});

pub static VISIT_ALT_AT_FDIAGONAL_ELEMENT_OF_IMPL_CORPUS_TYPE_COPY_CONSTRUCTOR_2: rt::Const<__farray_4_4> =
    rt::Const::new(__farray_4_4 {
        __buf: [
            Some(__base_dispatcher::<0>::__dispatch_0_4),
            Some(__base_dispatcher::<1>::__dispatch_1_4),
            Some(__base_dispatcher::<2>::__dispatch_2_4),
            Some(__base_dispatcher::<3>::__dispatch_3_3),
        ],
    });

pub static VISIT_ALT_AT_FDIAGONAL_MONOSTATE_COPY_CONSTRUCTOR_2: rt::Const<
    __farray<Option<unsafe fn(*mut GenericConstructClosureString, *const __base<UnionMonostateAvailable>)>, 5>,
> = rt::Const::new(__farray::<
    Option<unsafe fn(*mut GenericConstructClosureString, *const __base<UnionMonostateAvailable>)>,
    5,
> {
    __buf: [
        Some(__base_dispatcher::<0>::__dispatch_0_6),
        Some(__base_dispatcher::<1>::__dispatch_1_6),
        Some(__base_dispatcher::<2>::__dispatch_2_6),
        Some(__base_dispatcher::<3>::__dispatch_3_4),
        Some(__base_dispatcher::<4>::__dispatch_4),
    ],
});

pub static VISIT_ALT_AT_FDIAGONAL_MONOSTATE_ASSIGNMENT_COPY_ASSIGNMENT: rt::Const<__farray_3_10> =
    rt::Const::new(__farray_3_10 {
        __buf: [
            Some(__base_dispatcher_2::<0>::__dispatch_generic_assign_closure_0),
            Some(__base_dispatcher_2::<1>::__dispatch_generic_assign_closure_1),
            Some(__base_dispatcher_2::<2>::__dispatch_generic_assign_closure_2),
        ],
    });

pub static VISIT_ALT_AT_FDIAGONAL_FUNCTION_TYPE_COPY_CONSTRUCTOR: rt::Const<
    __farray<Option<unsafe fn(*mut GenericConstructClosureFunctionType, *const __base<UnionFunctionType>)>, 3>,
> = rt::Const::new(__farray::<
    Option<unsafe fn(*mut GenericConstructClosureFunctionType, *const __base<UnionFunctionType>)>,
    3,
> {
    __buf: [
        Some(__base_dispatcher::<0>::__dispatch_0_9),
        Some(__base_dispatcher::<1>::__dispatch_1_9),
        Some(__base_dispatcher::<2>::__dispatch_2_8),
    ],
});

pub static VISIT_ALT_AT_FDIAGONAL_COPYABLE_ANY_COPY_CONSTRUCTOR: rt::Const<
    __farray<
        Option<unsafe fn(*mut GenericConstructClosureCopyableAnyCopyConstructor, *const __base<UnionCopyableAny0>)>,
        4,
    >,
> = rt::Const::new(__farray::<
    Option<unsafe fn(*mut GenericConstructClosureCopyableAnyCopyConstructor, *const __base<UnionCopyableAny0>)>,
    4,
> {
    __buf: [
        Some(__base_dispatcher::<0>::__dispatch_0),
        Some(__base_dispatcher::<1>::__dispatch_1),
        Some(__base_dispatcher::<2>::__dispatch_2),
        Some(__base_dispatcher::<3>::__dispatch_3),
    ],
});

pub static VISIT_ALT_AT_FDIAGONAL_FUNCTION_TYPE_ASSIGNMENT: rt::Const<__farray_3_12> = rt::Const::new(__farray_3_12 {
    __buf: [
        Some(__base_dispatcher_2::<0>::__dispatch_generic_assign_closure_0_move_2),
        Some(__base_dispatcher_2::<1>::__dispatch_generic_assign_closure_1_move_2),
        Some(__base_dispatcher_2::<2>::__dispatch_generic_assign_closure_2_move_2),
    ],
});

pub static VISIT_ALT_AT_FDIAGONAL_MONOSTATE_MOVE_CONSTRUCTOR_2: rt::Const<
    __farray<Option<unsafe fn(*mut GenericConstructClosureUsize, *mut __base<UnionMonostateAvailable>)>, 5>,
> = rt::Const::new(__farray::<
    Option<unsafe fn(*mut GenericConstructClosureUsize, *mut __base<UnionMonostateAvailable>)>,
    5,
> {
    __buf: [
        Some(__base_dispatcher::<0>::__dispatch_0_move_6),
        Some(__base_dispatcher::<1>::__dispatch_1_move_6),
        Some(__base_dispatcher::<2>::__dispatch_2_move_6),
        Some(__base_dispatcher::<3>::__dispatch_3_move_4),
        Some(__base_dispatcher::<4>::__dispatch_4_move),
    ],
});

pub static VISIT_ALT_AT_FDIAGONAL_COPYABLE_ANY_MOVE_CONSTRUCTOR_2: rt::Const<__farray_3_8> =
    rt::Const::new(__farray_3_8 {
        __buf: [
            Some(__base_dispatcher::<0>::__dispatch_0_move_2),
            Some(__base_dispatcher::<1>::__dispatch_1_move_2),
            Some(__base_dispatcher::<2>::__dispatch_2_move_2),
        ],
    });

pub static VISIT_ALT_AT_FDIAGONAL_MONOSTATE_MOVE_CONSTRUCTOR: rt::Const<__farray_3_9> = rt::Const::new(__farray_3_9 {
    __buf: [
        Some(__base_dispatcher::<0>::__dispatch_0_move_5),
        Some(__base_dispatcher::<1>::__dispatch_1_move_5),
        Some(__base_dispatcher::<2>::__dispatch_2_move_5),
    ],
});

pub static VISIT_ALT_AT_FDIAGONAL_MONOSTATE_ASSIGNMENT_MOVE_ASSIGNMENT: rt::Const<__farray_3_11> =
    rt::Const::new(__farray_3_11 {
        __buf: [
            Some(__base_dispatcher_2::<0>::__dispatch_generic_assign_closure_0_move),
            Some(__base_dispatcher_2::<1>::__dispatch_generic_assign_closure_1_move),
            Some(__base_dispatcher_2::<2>::__dispatch_generic_assign_closure_2_move),
        ],
    });

pub static VISIT_ALT_AT_FDIAGONAL_VARIANT: rt::Const<
    __farray<
        Option<
            unsafe fn(
                *mut GenericConstructClosureElementOfImplCorpusTypeTuple,
                *const __base<UnionElementOfImplCorpusTypeList>,
            ),
        >,
        3,
    >,
> = rt::Const::new(__farray::<
    Option<
        unsafe fn(
            *mut GenericConstructClosureElementOfImplCorpusTypeTuple,
            *const __base<UnionElementOfImplCorpusTypeList>,
        ),
    >,
    3,
> {
    __buf: [
        Some(__base_dispatcher::<0>::__dispatch_0_7),
        Some(__base_dispatcher::<1>::__dispatch_1_7),
        Some(__base_dispatcher::<2>::__dispatch_2_7),
    ],
});

pub static VISIT_ALT_AT_FDIAGONAL_TUPLE_2: rt::Const<
    __farray<Option<unsafe fn(*mut GenericConstructClosureTupleList, *mut __base<UnionTupleList>)>, 2>,
> = rt::Const::new(__farray::<
    Option<unsafe fn(*mut GenericConstructClosureTupleList, *mut __base<UnionTupleList>)>,
    2,
> {
    __buf: [Some(__base_dispatcher::<0>::__dispatch_0_move_8), Some(__base_dispatcher::<1>::__dispatch_1_move_8)],
});

pub static VISIT_ALT_AT_FDIAGONAL_MONOSTATE_COPY_CONSTRUCTOR: rt::Const<__farray_3_7> = rt::Const::new(__farray_3_7 {
    __buf: [
        Some(__base_dispatcher::<0>::__dispatch_0_5),
        Some(__base_dispatcher::<1>::__dispatch_1_5),
        Some(__base_dispatcher::<2>::__dispatch_2_5),
    ],
});

impl VisitationBase {
    #[inline]
    pub unsafe fn __visit_alt_copyable_any(__visitor: *mut DestroyClosureCopyableAny, __vs: *mut DtorCopyableAny) {
        rt::known(*Self::__at::<4, __traits_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>, UnionCopyableAny0>(
            VISIT_ALT_FMATRIX_COPYABLE_ANY.p(),
            __base::index(__vs as *const __base<UnionCopyableAny0>),
        ))(__visitor, __base::__as_base_mut(__vs as *mut __base<UnionCopyableAny0>));
    }

    #[inline]
    pub unsafe fn __visit_alt_copyable_any_2(__visitor: *mut DestroyClosure<TraitsString>, __vs: *mut DtorStringTuple) {
        rt::known(*Self::__at::<3, TraitsString, UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>(
            VISIT_ALT_FMATRIX_COPYABLE_ANY_2.p(),
            __base::index(__vs as *const __base<UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>),
        ))(
            __visitor, __base::__as_base_mut(__vs as *mut __base<UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>)
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_element_of_impl_corpus_type(
        __visitor: *mut DestroyClosure<TraitsI8U8>,
        __vs: *mut __dtor<TraitsI8U8, UnionAvailable<UnionI8VariantU8, 0>>,
    ) {
        rt::known(*Self::__at::<4, TraitsI8U8, UnionAvailable<UnionI8VariantU8, 0>>(
            VISIT_ALT_FMATRIX_ELEMENT_OF_IMPL_CORPUS_TYPE.p(),
            __base::index(__vs as *const __base<UnionAvailable<UnionI8VariantU8, 0>>),
        ))(__visitor, __base::__as_base_mut(__vs as *mut __base<UnionAvailable<UnionI8VariantU8, 0>>));
    }

    #[inline]
    pub unsafe fn __visit_alt_element_of_impl_corpus_type_2(
        __visitor: *mut DestroyClosure<TraitsI8U16>,
        __vs: *mut __dtor<TraitsI8U16, UnionAvailable<UnionI8VariantU16, 0>>,
    ) {
        rt::known(*Self::__at::<4, TraitsI8U16, UnionAvailable<UnionI8VariantU16, 0>>(
            VISIT_ALT_FMATRIX_ELEMENT_OF_IMPL_CORPUS_TYPE_2.p(),
            __base::index(__vs as *const __base<UnionAvailable<UnionI8VariantU16, 0>>),
        ))(__visitor, __base::__as_base_mut(__vs as *mut __base<UnionAvailable<UnionI8VariantU16, 0>>));
    }

    #[inline]
    pub unsafe fn __visit_alt_monostate(__visitor: *mut DestroyClosure<TraitsASTNode>, __vs: *mut DtorASTNode) {
        rt::known(*Self::__at::<3, TraitsASTNode, UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>(
            VISIT_ALT_FMATRIX_MONOSTATE.p(),
            __base::index(__vs as *const __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>),
        ))(
            __visitor, __base::__as_base_mut(__vs as *mut __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>)
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_monostate_2(
        __visitor: *mut DestroyClosure<TraitsF64>,
        __vs: *mut __dtor<TraitsF64, UnionMonostateAvailable>,
    ) {
        rt::known(*Self::__at::<5, TraitsF64, UnionMonostateAvailable>(
            VISIT_ALT_FMATRIX_MONOSTATE_2.p(),
            __base::index(__vs as *const __base<UnionMonostateAvailable>),
        ))(__visitor, __base::__as_base_mut(__vs as *mut __base<UnionMonostateAvailable>));
    }

    #[inline]
    pub unsafe fn __visit_alt_variant(
        __visitor: *mut DestroyClosure<TraitsElementOfImplCorpusTypeVariant>,
        __vs: *mut __dtor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>,
    ) {
        rt::known(*Self::__at::<3, TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>(
            VISIT_ALT_FMATRIX_VARIANT.p(),
            __base::index(__vs as *const __base<UnionElementOfImplCorpusTypeList>),
        ))(__visitor, __base::__as_base_mut(__vs as *mut __base<UnionElementOfImplCorpusTypeList>));
    }

    #[inline]
    pub unsafe fn __visit_alt_variant_2(
        __visitor: *mut DestroyClosure<__traits<TupleVariant, TupleVariant>>,
        __vs: *mut __dtor<__traits<TupleVariant, TupleVariant>, UnionTupleList>,
    ) {
        rt::known(*Self::__at::<2, __traits<TupleVariant, TupleVariant>, UnionTupleList>(
            VISIT_ALT_FMATRIX_VARIANT_2.p(),
            __base::index(__vs as *const __base<UnionTupleList>),
        ))(__visitor, __base::__as_base_mut(__vs as *mut __base<UnionTupleList>));
    }

    #[inline]
    pub unsafe fn __visit_alt_function_type(
        __visitor: *mut DestroyClosure<__traits_3<FunctionType, StructType, ArrayType>>,
        __vs: *mut DtorArrayType,
    ) {
        rt::known(*Self::__at::<3, __traits_3<FunctionType, StructType, ArrayType>, UnionFunctionType>(
            VISIT_ALT_FMATRIX_FUNCTION_TYPE.p(),
            __base::index(__vs as *const __base<UnionFunctionType>),
        ))(__visitor, __base::__as_base_mut(__vs as *mut __base<UnionFunctionType>));
    }
}

pub static VISIT_ALT_FMATRIX_ELEMENT_OF_IMPL_CORPUS_TYPE: rt::Const<__farray_4> = rt::Const::new(__farray_4 {
    __buf: [
        Some(__base_dispatcher::<0>::__dispatch_0_ref_3),
        Some(__base_dispatcher::<1>::__dispatch_1_ref_3),
        Some(__base_dispatcher::<2>::__dispatch_2_ref_3),
        Some(__base_dispatcher::<3>::__dispatch_3_ref_2),
    ],
});

pub static VISIT_ALT_FMATRIX_ELEMENT_OF_IMPL_CORPUS_TYPE_2: rt::Const<__farray_4_2> = rt::Const::new(__farray_4_2 {
    __buf: [
        Some(__base_dispatcher::<0>::__dispatch_0_ref_4),
        Some(__base_dispatcher::<1>::__dispatch_1_ref_4),
        Some(__base_dispatcher::<2>::__dispatch_2_ref_4),
        Some(__base_dispatcher::<3>::__dispatch_3_ref_3),
    ],
});

pub static VISIT_ALT_FMATRIX_MONOSTATE: rt::Const<__farray_3_3> = rt::Const::new(__farray_3_3 {
    __buf: [
        Some(__base_dispatcher::<0>::__dispatch_0_ref_6),
        Some(__base_dispatcher::<1>::__dispatch_1_ref_6),
        Some(__base_dispatcher::<2>::__dispatch_2_ref_5),
    ],
});

pub static VISIT_ALT_FMATRIX_VARIANT: rt::Const<__farray_3_4> = rt::Const::new(__farray_3_4 {
    __buf: [
        Some(__base_dispatcher::<0>::__dispatch_0_ref_8),
        Some(__base_dispatcher::<1>::__dispatch_1_ref_8),
        Some(__base_dispatcher::<2>::__dispatch_2_ref_7),
    ],
});

pub static VISIT_ALT_FMATRIX_MONOSTATE_2: rt::Const<__farray_5> = rt::Const::new(__farray_5 {
    __buf: [
        Some(__base_dispatcher::<0>::__dispatch_0_ref_7),
        Some(__base_dispatcher::<1>::__dispatch_1_ref_7),
        Some(__base_dispatcher::<2>::__dispatch_2_ref_6),
        Some(__base_dispatcher::<3>::__dispatch_3_ref_4),
        Some(__base_dispatcher::<4>::__dispatch_4_ref),
    ],
});

pub static VISIT_ALT_FMATRIX_FUNCTION_TYPE: rt::Const<__farray_3_5> = rt::Const::new(__farray_3_5 {
    __buf: [
        Some(__base_dispatcher::<0>::__dispatch_0_ref_24),
        Some(__base_dispatcher::<1>::__dispatch_1_ref_24),
        Some(__base_dispatcher::<2>::__dispatch_2_ref_8),
    ],
});

pub static VISIT_ALT_FMATRIX_VARIANT_2: rt::Const<__farray_2_4> = rt::Const::new(__farray_2_4 {
    __buf: [Some(__base_dispatcher::<0>::__dispatch_0_ref_9), Some(__base_dispatcher::<1>::__dispatch_1_ref_9)],
});

pub static VISIT_ALT_FMATRIX_COPYABLE_ANY_2: rt::Const<__farray_3_2> = rt::Const::new(__farray_3_2 {
    __buf: [
        Some(__base_dispatcher::<0>::__dispatch_0_ref_2),
        Some(__base_dispatcher::<1>::__dispatch_1_ref_2),
        Some(__base_dispatcher::<2>::__dispatch_2_ref_2),
    ],
});

pub static VISIT_ALT_FMATRIX_COPYABLE_ANY: rt::Const<
    __farray<Option<unsafe fn(*mut DestroyClosureCopyableAny, *mut __base<UnionCopyableAny0>)>, 4>,
> = rt::Const::new(__farray::<Option<unsafe fn(*mut DestroyClosureCopyableAny, *mut __base<UnionCopyableAny0>)>, 4> {
    __buf: [
        Some(__base_dispatcher::<0>::__dispatch_0_ref),
        Some(__base_dispatcher::<1>::__dispatch_1_ref),
        Some(__base_dispatcher::<2>::__dispatch_2_ref),
        Some(__base_dispatcher::<3>::__dispatch_3_ref),
    ],
});

impl AltTuple {
    #[inline]
    pub unsafe fn destroy_1(this: *mut Self) {
        TupleList::<
            list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
        >::destroy_element_of_impl_corpus_type(&raw mut (*this).__value);
    }
}

impl __alt<0, monostate> {
    #[inline]
    pub unsafe fn from_0(p1: in_place_t) -> Self { Self { __value: rt::zeroed!(monostate) } }
}

impl AltRegexpDFAEdge {
    #[inline]
    pub unsafe fn new_regexp_dfa_edge(
        p1: in_place_t,
        __args: *mut vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>,
    ) -> Self {
        Self { __value: vector::new_copy(__args) }
    }
}

impl __alt<1, usize> {
    #[inline]
    pub unsafe fn from_1(p1: in_place_t) -> Self { Self { __value: 0 } }
}

impl __alt<2, f64> {
    #[inline]
    pub unsafe fn from_2(p1: in_place_t) -> Self { Self { __value: 0.0 } }
}

impl AltASTNode {
    #[inline]
    pub unsafe fn new_ast_node(p1: in_place_t, __args: *mut vector<ASTNode, allocator<ASTNode>>) -> Self {
        Self { __value: vector::new_copy_vector_4(__args) }
    }
}

impl __union_0<UnionElementOfImplCorpusTypeTuple2, ElementOfImplCorpusType, ElementOfImplCorpusType> {
    #[inline]
    pub unsafe fn new_copy_element_of_impl_corpus_type(
        p1: in_place_index_t<2>,
        __args: *mut tuple_13<ElementOfImplCorpusType, u8, bool>,
    ) -> Self {
        Self { __tail: UnionTriviallyAvailable_2::new_move(IN_PLACE_INDEX_1, __args), _of: PhantomData }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionCopyableAny0 {
    pub __head: __alt<0, CopyableAny>,
}

impl UnionCopyableAny0 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const self.__head as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_1<CopyableAny, CopyableAny, CopyableAny> {
        &raw const self.__head as *mut __union_1<CopyableAny, CopyableAny, CopyableAny>
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionMonostateAvailable {
    pub __tail: UnionUsize,
}

impl UnionMonostateAvailable {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const self.__tail as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt<0, monostate> { &raw const self.__tail as *mut __alt<0, monostate> }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionFunctionType {
    pub __head: __alt<0, FunctionType>,
}

impl UnionFunctionType {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const self.__head as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut UnionStructType { &raw const self.__head as *mut UnionStructType }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionUsize {
    pub __tail: UnionAvailable<UnionStringBasicString, 2, f64>,
}

impl UnionUsize {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const self.__tail as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt<1, usize> { &raw const self.__tail as *mut __alt<1, usize> }
}

impl UnionCopyableAny0 {
    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self {
        let mut this = Self { __head: rt::room!(__alt<0, CopyableAny>) };
        *this.__dummy() = 0;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

impl UnionAvailable<UnionRegexpDFAEdge, 0, monostate> {
    #[inline]
    pub unsafe fn new_in_place_index_t_regexp_dfa_edge(
        p1: in_place_index_t<1>,
        __args: *const vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>,
    ) -> Self {
        Self { __tail: UnionRegexpDFAEdge::new_in_place_index_t_3(IN_PLACE_INDEX_0, __args), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_regexp_dfa_edge_ref(
        p1: in_place_index_t<1>,
        __args: *mut vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>,
    ) -> Self {
        Self { __tail: UnionRegexpDFAEdge::new_in_place_index_t_ref(IN_PLACE_INDEX_0, __args), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_ast_node(
        p1: in_place_index_t<2>,
        __args: *mut vector<ASTNode, allocator<ASTNode>>,
    ) -> Self {
        Self { __tail: UnionRegexpDFAEdge::new_in_place_index_t_ast_node(IN_PLACE_INDEX_1, __args), _of: PhantomData }
    }
}

impl UnionMonostateAvailable {
    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self {
        let mut this = Self { __tail: rt::room!(UnionUsize) };
        *this.__dummy() = 0;
        this
    }

    #[inline]
    pub unsafe fn from_in_place_index_t_as_1(p1: in_place_index_t<1>) -> Self {
        Self { __tail: UnionUsize::new(IN_PLACE_INDEX_0) }
    }

    #[inline]
    pub unsafe fn from_in_place_index_t_as_2(p1: in_place_index_t<2>) -> Self {
        Self { __tail: UnionUsize::from_as_1(IN_PLACE_INDEX_1) }
    }

    #[inline]
    pub unsafe fn from_in_place_index_t_as_3(p1: in_place_index_t<3>) -> Self {
        Self { __tail: UnionUsize::from_as_2(IN_PLACE_INDEX_2) }
    }

    #[inline]
    pub unsafe fn from_in_place_index_t_as_4(p1: in_place_index_t<4>) -> Self {
        Self { __tail: UnionUsize::from_as_3(IN_PLACE_INDEX_3) }
    }

    #[inline]
    pub unsafe fn from_in_place_index_t(p1: in_place_index_t<0>) -> Self {
        let mut this = Self { __tail: rt::room!(UnionUsize) };
        *this.__head() = __alt::<0, monostate>::from_0(IN_PLACE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

impl UnionElementOfImplCorpusTypeList {
    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self {
        let mut this = Self { bytes: [0; 9], _of: PhantomData };
        *this.__dummy() = 0;
        this
    }
}

impl UnionTupleList {
    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self {
        let mut this = Self { __head: rt::room!(__alt<0, TupleVariant>), _of: PhantomData };
        *this.__dummy() = 0;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

impl UnionFunctionType {
    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self {
        let mut this = Self { __head: rt::room!(__alt<0, FunctionType>) };
        *this.__dummy() = 0;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

impl UnionTupleVariant {
    #[inline]
    pub unsafe fn new_in_place_index_t_tuple(
        p1: in_place_index_t<1>,
        __args: *const TupleElementOfImplCorpusTypeTuple,
    ) -> Self {
        Self { __tail: UnionAvailable_3::with_args_3(IN_PLACE_INDEX_0, __args), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_element_of_impl_corpus_type(
        p1: in_place_index_t<1>,
        __args: *mut TupleElementOfImplCorpusTypeTuple,
    ) -> Self {
        Self { __tail: UnionAvailable_3::with_args_move(IN_PLACE_INDEX_0, __args), _of: PhantomData }
    }
}

impl UnionRegexpDFAEdge {
    #[inline]
    pub unsafe fn new_in_place_index_t_ast_node(
        p1: in_place_index_t<1>,
        __args: *mut vector<ASTNode, allocator<ASTNode>>,
    ) -> Self {
        let mut this = Self { __head: rt::room!(AltRegexpDFAEdge), _of: PhantomData };
        *this.__tail() = UnionASTNode::with_args_2(IN_PLACE_INDEX_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_3(
        p1: in_place_index_t<0>,
        __args: *const vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>,
    ) -> Self {
        Self { __head: AltRegexpDFAEdge::new_vector(IN_PLACE, __args), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_ref(
        p1: in_place_index_t<0>,
        __args: *mut vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>,
    ) -> Self {
        Self { __head: AltRegexpDFAEdge::new_regexp_dfa_edge(IN_PLACE, __args), _of: PhantomData }
    }
}

impl UnionUsize {
    #[inline]
    pub unsafe fn from_as_1(p1: in_place_index_t<1>) -> Self {
        Self { __tail: UnionAvailable::from_in_place_index_t(IN_PLACE_INDEX_0) }
    }

    #[inline]
    pub unsafe fn from_as_2(p1: in_place_index_t<2>) -> Self {
        Self { __tail: UnionAvailable::<UnionStringBasicString, 2, f64>::from_in_place_index_t_as_1(IN_PLACE_INDEX_1) }
    }

    #[inline]
    pub unsafe fn with_args_3(p1: in_place_index_t<3>, __args: *const vector<IRObject, allocator<IRObject>>) -> Self {
        Self { __tail: UnionAvailable::new_in_place_index_t_vector_2(IN_PLACE_INDEX_2, __args) }
    }

    #[inline]
    pub unsafe fn with_args_3_move(
        p1: in_place_index_t<3>,
        __args: *mut vector<IRObject, allocator<IRObject>>,
    ) -> Self {
        Self {
            __tail: UnionAvailable::<UnionStringBasicString, 2, f64>::new_in_place_index_t_2_2::<
                *mut vector<IRObject, allocator<IRObject>>,
            >(IN_PLACE_INDEX_2, __args),
        }
    }

    #[inline]
    pub unsafe fn from_as_3(p1: in_place_index_t<3>) -> Self {
        Self { __tail: UnionAvailable::from_in_place_index_t_as(IN_PLACE_INDEX_2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t<0>) -> Self {
        let mut this = Self { __tail: rt::room!(UnionAvailable<UnionStringBasicString, 2, f64>) };
        *this.__head() = __alt::<1, usize>::from_1(IN_PLACE);
        this
    }
}

impl UnionStructType {
    #[inline]
    pub unsafe fn new_in_place_index_t_array_type(p1: in_place_index_t<1>, __args: *const ArrayType) -> Self {
        let mut this = Self { bytes: [0; 4], _of: PhantomData };
        *this.__tail() = UnionAvailable_3::with_args_3(IN_PLACE_INDEX_0, __args);
        this
    }
}

impl UnionAvailable<UnionStringBasicString, 2, f64> {
    #[inline]
    pub unsafe fn from_in_place_index_t_as_1(p1: in_place_index_t<1>) -> Self {
        Self { __tail: UnionStringBasicString::from_in_place_index_t(IN_PLACE_INDEX_0), _of: PhantomData }
    }
}

impl UnionASTNode {
    #[inline]
    pub unsafe fn with_args_2(p1: in_place_index_t<0>, __args: *mut vector<ASTNode, allocator<ASTNode>>) -> Self {
        Self { __head: AltASTNode::new_ast_node(IN_PLACE, __args) }
    }
}

impl UnionStringBasicString {
    #[inline]
    pub unsafe fn from_in_place_index_t(p1: in_place_index_t<0>) -> Self {
        Self { __head: __alt::from_in_place_t(IN_PLACE), _of: PhantomData }
    }
}

impl __base<UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>> {
    #[inline]
    pub unsafe fn from_in_place_index_t_copyable_any(p1: in_place_index_t<0>, __args: *mut CopyableAny) -> Self {
        Self {
            __data: UnionAvailable::<UnionCopyableAnyList, 0, CopyableAny>::new_in_place_index_t_copyable_any::<
                *mut CopyableAny,
            >(IN_PLACE_INDEX_0, __args),
            __index: 0,
        }
    }
}

impl __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>> {
    #[inline]
    pub unsafe fn from_in_place_index_t_monostate(
        p1: in_place_index_t<2>,
        __args: *mut vector<ASTNode, allocator<ASTNode>>,
    ) -> Self {
        Self {
            __data: UnionAvailable::<UnionRegexpDFAEdge, 0, monostate>::new_in_place_index_t_ast_node(
                IN_PLACE_INDEX_2,
                __args,
            ),
            __index: 2,
        }
    }
}

impl DtorStringTuple {
    #[inline]
    pub unsafe fn new_in_place_index_t_copyable_any(p1: in_place_index_t<0>, p2: *mut CopyableAny) -> Self {
        Self {
            base: __base::<UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>::from_in_place_index_t_copyable_any(
                p1, p2,
            ),
            _of: PhantomData,
        }
    }
}

impl DtorASTNode {
    #[inline]
    pub unsafe fn new_in_place_index_t_monostate(
        p1: in_place_index_t<2>,
        p2: *mut vector<ASTNode, allocator<ASTNode>>,
    ) -> Self {
        Self {
            base: __base::<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>::from_in_place_index_t_monostate(p1, p2),
            _of: PhantomData,
        }
    }
}

impl DestroyClosure<TraitsElementOfImplCorpusTypeVariant> {
    #[inline]
    pub unsafe fn call_element_of_impl_corpus_type(this: *const Self, __alt: *mut AltTuple) {
        AltTuple::destroy_1(__alt);
    }
}

impl __ctor<TraitsString, DtorStringTuple> {
    #[inline]
    pub unsafe fn new_in_place_index_t_copyable_any(p1: in_place_index_t<0>, p2: *mut CopyableAny) -> Self {
        Self { base: DtorStringTuple::new_in_place_index_t_copyable_any(p1, p2), _of: PhantomData }
    }
}

impl __ctor<TraitsASTNode, DtorASTNode> {
    #[inline]
    pub unsafe fn new_in_place_index_t_monostate(
        p1: in_place_index_t<2>,
        p2: *mut vector<ASTNode, allocator<ASTNode>>,
    ) -> Self {
        Self { base: DtorASTNode::new_in_place_index_t_monostate(p1, p2), _of: PhantomData }
    }
}

impl
    __ctor<
        TraitsElementOfImplCorpusTypeVariant,
        __dtor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>,
    >
{
    #[inline]
    pub unsafe fn __generic_construct_variant(
        __lhs: *mut Self,
        __rhs: *const __copy_constructor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>,
    ) {
        __dtor::__destroy(__lhs as *mut __dtor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>);
        if !__base::valueless_by_exception(__rhs as *const __base<UnionElementOfImplCorpusTypeList>) {
            let rhs_index = __base::index(__rhs as *const __base<UnionElementOfImplCorpusTypeList>);
            VisitationBase::__visit_alt_at_variant(
                rhs_index,
                &mut GenericConstructClosureElementOfImplCorpusTypeTuple { __lhs, _of: PhantomData },
                __rhs,
            );
            (*__lhs).base.base.__index = rhs_index as u8;
        }
    }
}

impl GenericConstructClosureRegexpDFAEdge {
    #[inline]
    pub unsafe fn call_monostate_copy_constructor_regexp_dfa_edge(
        this: *const Self,
        __rhs_alt: *const AltRegexpDFAEdge,
    ) {
        __construct_at_union_regexp_dfa_edge(
            &raw mut (*(*this).__lhs).base.base.__data,
            IN_PLACE_INDEX_1,
            &raw const (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call_monostate_copy_constructor_regexp_dfa_edge_2(this: *const Self, __rhs_alt: *const AltASTNode) {
        __construct_at_union_ast_node(
            &raw mut (*(*this).__lhs).base.base.__data,
            IN_PLACE_INDEX_2,
            &raw const (*__rhs_alt).__value,
        );
    }
}

impl GenericConstructClosureString {
    #[inline]
    pub unsafe fn call_monostate_copy_constructor_usize(this: *const Self, __rhs_alt: *const AltIRObject) {
        __construct_at_in_place_index_t_union::<_, *const vector<IRObject, allocator<IRObject>>, _, _>(
            &raw mut (*(*this).__lhs).base.base.__data,
            IN_PLACE_INDEX,
            &raw const (*__rhs_alt).__value,
        );
    }
}

impl GenericConstructClosureUsize {
    #[inline]
    pub unsafe fn call_monostate_move_constructor(this: *const Self, __rhs_alt: *mut AltIRObject) {
        __construct_at_in_place_index_t_union::<_, vector<IRObject, allocator<IRObject>>, _, _>(
            &raw mut (*(*this).__lhs).base.base.__data,
            IN_PLACE_INDEX,
            &raw mut (*__rhs_alt).__value,
        );
    }
}

impl MoveConstructorStringTuple {
    #[inline]
    pub unsafe fn new_in_place_index_t_copyable_any(p1: in_place_index_t<0>, p2: *mut CopyableAny) -> Self {
        Self {
            base: __ctor::<TraitsString, DtorStringTuple>::new_in_place_index_t_copyable_any(p1, p2),
            _of: PhantomData,
        }
    }
}

impl MoveConstructorASTNode {
    #[inline]
    pub unsafe fn new_in_place_index_t_monostate(
        p1: in_place_index_t<2>,
        p2: *mut vector<ASTNode, allocator<ASTNode>>,
    ) -> Self {
        Self { base: __ctor::<TraitsASTNode, DtorASTNode>::new_in_place_index_t_monostate(p1, p2), _of: PhantomData }
    }
}

impl CopyConstructorStringTuple {
    #[inline]
    pub unsafe fn new_in_place_index_t_copyable_any(p1: in_place_index_t<0>, p2: *mut CopyableAny) -> Self {
        Self { base: MoveConstructorStringTuple::new_in_place_index_t_copyable_any(p1, p2), _of: PhantomData }
    }
}

impl CopyConstructorASTNode {
    #[inline]
    pub unsafe fn new_in_place_index_t_monostate(
        p1: in_place_index_t<2>,
        p2: *mut vector<ASTNode, allocator<ASTNode>>,
    ) -> Self {
        Self { base: MoveConstructorASTNode::new_in_place_index_t_monostate(p1, p2), _of: PhantomData }
    }
}

impl __copy_constructor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList> {
    #[inline]
    pub unsafe fn construct_copy_element_of_impl_corpus_type(this: *mut Self, __that: *const Self) {
        let made = Self::new(__valueless_t { _empty: 0 });
        rt::copy_bytes(
            this as *mut u8,
            &raw const made as *const u8,
            offset_of!(Self, base.base.base.base.__index) + size_of::<u8>(),
        );
        __ctor::<
            TraitsElementOfImplCorpusTypeVariant,
            __dtor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>,
        >::__generic_construct_variant(
            this as *mut __ctor<
                TraitsElementOfImplCorpusTypeVariant,
                __dtor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>,
            >,
            __that,
        );
    }
}

impl __assignment<TraitsString, CopyConstructorStringTuple> {
    #[inline]
    pub unsafe fn with_copyable_any(p1: in_place_index_t<0>, p2: *mut CopyableAny) -> Self {
        Self { base: CopyConstructorStringTuple::new_in_place_index_t_copyable_any(p1, p2), _of: PhantomData }
    }
}

impl __assignment<TraitsASTNode, CopyConstructorASTNode> {
    #[inline]
    pub unsafe fn with__monostate(p1: in_place_index_t<2>, p2: *mut vector<ASTNode, allocator<ASTNode>>) -> Self {
        Self { base: CopyConstructorASTNode::new_in_place_index_t_monostate(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn __emplace_monostate(this: *mut Self, __args: *const monostate) -> *mut monostate {
        DtorASTNode::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_with_2_args_3::<_, _, _, *const monostate>(
            &raw mut (*this).base.base.base.base.base.__data,
            IN_PLACE_INDEX_0,
            *__args,
        );
        (*this).base.base.base.base.base.__index = 0;
        &raw mut (*AccessBase::__get_alt_traits_0(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_monostate_traits_0(this: *mut Self) -> *mut monostate {
        DtorASTNode::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_with_arg_4(&raw mut (*this).base.base.base.base.base.__data, IN_PLACE_INDEX_0);
        (*this).base.base.base.base.base.__index = 0;
        &raw mut (*AccessBase::__get_alt_traits_0(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_regexp_dfa_edge(
        this: *mut Self,
        __args: *mut vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>,
    ) -> *mut vector<RegexpDFAEdge, allocator<RegexpDFAEdge>> {
        DtorASTNode::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_union_regexp_dfa_edge_ref(
            &raw mut (*this).base.base.base.base.base.__data,
            IN_PLACE_INDEX_1,
            __args,
        );
        (*this).base.base.base.base.base.__index = 1;
        &raw mut (*AccessBase::__get_alt_traits_1::<
            _,
            _,
            vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>,
            *mut UnionRegexpDFAEdge,
        >(this))
        .__value
    }

    #[inline]
    pub unsafe fn __emplace_ast_node(
        this: *mut Self,
        __args: *mut initializer_list<ASTNode>,
    ) -> *mut vector<ASTNode, allocator<ASTNode>> {
        DtorASTNode::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_in_place_index_t_union::<_, *mut initializer_list<ASTNode>, _, _>(
            &raw mut (*this).base.base.base.base.base.__data,
            IN_PLACE_INDEX_2,
            *__args,
        );
        (*this).base.base.base.base.base.__index = 2;
        &raw mut (*AccessBase::__get_alt_traits_2::<_, _, vector<ASTNode, allocator<ASTNode>>, *mut UnionRegexpDFAEdge>(
            this,
        ))
        .__value
    }

    #[inline]
    pub unsafe fn __assign_alt_monostate(this: *mut Self, __a: *mut __alt<0, monostate>, __arg: *const monostate) {
        if __base::index(&raw const (*this).base.base.base.base.base) != 0 {
            Self::__emplace_monostate(this, __arg);
        }
    }

    #[inline]
    pub unsafe fn __assign_alt_monostate_move(this: *mut Self, __a: *mut __alt<0, monostate>, __arg: *mut monostate) {
        if __base::index(&raw const (*this).base.base.base.base.base) != 0 {
            Self::__emplace_0::<monostate>(this, __arg);
        }
    }

    #[inline]
    pub unsafe fn __assign_alt_regexp_dfa_edge(
        this: *mut Self,
        __a: *mut AltRegexpDFAEdge,
        __arg: *const vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>,
    ) {
        if __base::index(&raw const (*this).base.base.base.base.base) == 1 {
            vector::assign_value(&raw mut (*__a).__value, __arg);
        } else {
            Self::__emplace_1::<_, *mut UnionRegexpDFAEdge>(this, &mut rt::scoped(vector::new_copy(__arg)).0);
        }
    }

    #[inline]
    pub unsafe fn __assign_alt_ast_node(
        this: *mut Self,
        __a: *mut AltASTNode,
        __arg: *const vector<ASTNode, allocator<ASTNode>>,
    ) {
        if __base::index(&raw const (*this).base.base.base.base.base) == 2 {
            vector::<ASTNode, allocator<ASTNode>>::assign_value_ast_node(&raw mut (*__a).__value, __arg);
        } else {
            Self::__emplace::<_, *mut UnionRegexpDFAEdge>(this, &mut rt::scoped(vector::new_copy_vector_4(__arg)).0);
        }
    }

    #[inline]
    pub unsafe fn __assign_alt_ast_node_move(
        this: *mut Self,
        __a: *mut AltASTNode,
        __arg: *mut vector<ASTNode, allocator<ASTNode>>,
    ) {
        if __base::index(&raw const (*this).base.base.base.base.base) == 2 {
            vector::assign_move_move(&raw mut (*__a).__value, __arg);
        } else {
            Self::__emplace::<_, *mut UnionRegexpDFAEdge>(this, __arg);
        }
    }

    #[inline]
    pub unsafe fn __generic_assign_monostate(
        this: *mut Self,
        __that: *const __copy_assignment<TraitsASTNode, CopyConstructorASTNode>,
    ) {
        if __base::valueless_by_exception(&raw const (*this).base.base.base.base.base)
            && __base::valueless_by_exception(&raw const (*__that).base.base.base.base.base.base.base)
        {
            // do nothing.
        } else if __base::valueless_by_exception(&raw const (*__that).base.base.base.base.base.base.base) {
            DtorASTNode::__destroy(&raw mut (*this).base.base.base.base);
        } else {
            VisitationBase::__visit_alt_at_monostate_assignment_copy_assignment(
                __base::index(&raw const (*__that).base.base.base.base.base.base.base),
                &mut GenericAssignClosureMonostateCopyAssignment { this_: this, _of: PhantomData },
                this,
                __that,
            );
        }
    }
}

impl
    __assignment<
        TraitsElementOfImplCorpusTypeVariant,
        __copy_constructor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>,
    >
{
    #[inline]
    pub unsafe fn construct_copy_element_of_impl_corpus_type(this: *mut Self, other: *const Self) {
        __copy_constructor::<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>::construct_copy_element_of_impl_corpus_type(this as *mut __copy_constructor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>, other as *const __copy_constructor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>);
    }
}

impl __assignment<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType> {
    #[inline]
    pub unsafe fn __emplace(this: *mut Self, __args: *mut ElementOfImplCorpusType) -> *mut ElementOfImplCorpusType {
        DtorElementOfImplCorpusType::__destroy(this as *mut DtorElementOfImplCorpusType);
        __construct_at_with_2_args_3(
            &raw mut (*(this as *mut __base<
                __union_0<UnionElementOfImplCorpusTypeTuple2, ElementOfImplCorpusType, ElementOfImplCorpusType>,
            >))
                .__data,
            IN_PLACE_INDEX_0,
            *__args,
        );
        (*(this as *mut __base<
            __union_0<UnionElementOfImplCorpusTypeTuple2, ElementOfImplCorpusType, ElementOfImplCorpusType>,
        >))
            .__index = 0;
        &raw mut (*AccessBase::__get_alt_0::<
            _,
            ElementOfImplCorpusType,
            __union_0<UnionElementOfImplCorpusTypeTuple2, ElementOfImplCorpusType, ElementOfImplCorpusType>,
            _,
        >(this))
        .__value
    }

    #[inline]
    pub unsafe fn __emplace_element_of_impl_corpus_type(
        this: *mut Self,
        __args: *mut ElementOfImplCorpusType,
    ) -> *mut ElementOfImplCorpusType {
        DtorElementOfImplCorpusType::__destroy(this as *mut DtorElementOfImplCorpusType);
        __construct_at_in_place_index_t_union::<_, ElementOfImplCorpusType, _, _>(
            &raw mut (*(this as *mut __base<
                __union_0<UnionElementOfImplCorpusTypeTuple2, ElementOfImplCorpusType, ElementOfImplCorpusType>,
            >))
                .__data,
            IN_PLACE_INDEX_1,
            *__args,
        );
        (*(this as *mut __base<
            __union_0<UnionElementOfImplCorpusTypeTuple2, ElementOfImplCorpusType, ElementOfImplCorpusType>,
        >))
            .__index = 1;
        &raw mut (*AccessBase::__get_alt_1_2::<
            _,
            ElementOfImplCorpusType,
            __union_0<UnionElementOfImplCorpusTypeTuple2, ElementOfImplCorpusType, ElementOfImplCorpusType>,
            _,
            _,
        >(this))
        .__value
    }

    #[inline]
    pub unsafe fn __emplace_element_of_impl_corpus_type_tuple(
        this: *mut Self,
        __args: *mut tuple_13<ElementOfImplCorpusType, u8, bool>,
    ) -> *mut tuple_13<ElementOfImplCorpusType, u8, bool> {
        DtorElementOfImplCorpusType::__destroy(this as *mut DtorElementOfImplCorpusType);
        __construct_at_in_place_index_t_union::<_, tuple_13<ElementOfImplCorpusType, u8, bool>, _, _>(
            &raw mut (*(this as *mut __base<
                __union_0<UnionElementOfImplCorpusTypeTuple2, ElementOfImplCorpusType, ElementOfImplCorpusType>,
            >))
                .__data,
            IN_PLACE_INDEX_2,
            __args,
        );
        (*(this as *mut __base<
            __union_0<UnionElementOfImplCorpusTypeTuple2, ElementOfImplCorpusType, ElementOfImplCorpusType>,
        >))
            .__index = 2;
        &raw mut (*AccessBase::__get_alt_ref::<
            _,
            tuple_13<ElementOfImplCorpusType, u8, bool>,
            __union_0<UnionElementOfImplCorpusTypeTuple2, ElementOfImplCorpusType, ElementOfImplCorpusType>,
            _,
        >(this))
        .__value
    }
}

impl __assignment<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>> {
    #[inline]
    pub unsafe fn __emplace_monostate_traits_1(this: *mut Self) -> *mut usize {
        __dtor::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_in_place_index_t_union_3(&raw mut (*this).base.base.base.base.base.__data, IN_PLACE_INDEX_1);
        (*this).base.base.base.base.base.__index = 1;
        &raw mut (*AccessBase::__get_alt_traits_1(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_monostate_traits_3(this: *mut Self) -> *mut string {
        __dtor::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_in_place_index_t_union_3(&raw mut (*this).base.base.base.base.base.__data, IN_PLACE_INDEX_3);
        (*this).base.base.base.base.base.__index = 3;
        &raw mut (*AccessBase::__get_alt_traits_3::<_, _, string, *mut UnionStringBasicString>(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_monostate_traits_4(this: *mut Self) -> *mut vector<IRObject, allocator<IRObject>> {
        __dtor::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_in_place_index_t_union_3(&raw mut (*this).base.base.base.base.base.__data, IN_PLACE_INDEX);
        (*this).base.base.base.base.base.__index = 4;
        &raw mut (*AccessBase::__get_alt_monostate_assignment(this)).__value
    }
}

impl AssignmentElementOfImplCorpusTypeTuple {
    #[inline]
    pub unsafe fn __emplace_element_of_impl_corpus_type_tuple_variant(
        this: *mut Self,
        __args: *mut TupleElementOfImplCorpusTypeVariant,
    ) -> *mut TupleElementOfImplCorpusTypeVariant {
        DtorElementOfImplCorpusTypeVariant::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_union_element_of_impl_corpus_type(
            &raw mut (*this).base.base.base.base.base.__data,
            IN_PLACE_INDEX_0,
            __args,
        );
        (*this).base.base.base.base.base.__index = 0;
        &raw mut (*AccessBase::__get_alt_traits_0_2(this)).__value
    }
}

impl AssignmentStructType {
    #[inline]
    pub unsafe fn __assign_alt_array_type(this: *mut Self, __a: *mut __alt<2, ArrayType>, __arg: *mut ArrayType) {
        if __base::index(&raw const (*this).base.base.base.base.base) == 2 {
            (*__a).__value = *__arg;
        } else {
            Self::__emplace::<_, *mut UnionAvailable_3<2, ArrayType, 3>>(this, __arg);
        }
    }
}

impl GenericAssignClosureMonostateMoveAssignment {
    #[inline]
    pub unsafe fn call_monostate(
        this: *const Self,
        __this_alt: *mut __alt<0, monostate>,
        __that_alt: *mut __alt<0, monostate>,
    ) {
        __assignment::<TraitsASTNode, CopyConstructorASTNode>::__assign_alt_monostate_move(
            (*this).this_,
            __this_alt,
            &raw mut (*__that_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call_monostate_2(this: *const Self, __this_alt: *mut AltASTNode, __that_alt: *mut AltASTNode) {
        __assignment::<TraitsASTNode, CopyConstructorASTNode>::__assign_alt_ast_node_move(
            (*this).this_,
            __this_alt,
            &raw mut (*__that_alt).__value,
        );
    }
}

impl GenericAssignClosureFunctionType {
    #[inline]
    pub unsafe fn call_function_type(
        this: *const Self,
        __this_alt: *mut __alt<2, ArrayType>,
        __that_alt: *mut __alt<2, ArrayType>,
    ) {
        AssignmentStructType::__assign_alt_array_type((*this).this_, __this_alt, &raw mut (*__that_alt).__value);
    }
}

impl __move_assignment<TraitsString, CopyConstructorStringTuple> {
    #[inline]
    pub unsafe fn with_copyable_any(p1: in_place_index_t<0>, p2: *mut CopyableAny) -> Self {
        Self {
            base: __assignment::<TraitsString, CopyConstructorStringTuple>::with_copyable_any(p1, p2),
            _of: PhantomData,
        }
    }
}

impl __move_assignment<TraitsASTNode, CopyConstructorASTNode> {
    #[inline]
    pub unsafe fn with__monostate(p1: in_place_index_t<2>, p2: *mut vector<ASTNode, allocator<ASTNode>>) -> Self {
        Self { base: __assignment::<TraitsASTNode, CopyConstructorASTNode>::with__monostate(p1, p2), _of: PhantomData }
    }
}

impl MoveAssignmentElementOfImplCorpusType {
    #[inline]
    pub unsafe fn with_element_of_impl_corpus_type_traits(
        p1: in_place_index_t<1>,
        p2: *mut tuple::TupleElementOfImplCorpusTypeVariant,
    ) -> Self {
        Self { base: AssignmentElementOfImplCorpusTypeVariant::with__move(p1, p2), _of: PhantomData }
    }
}

impl MoveAssignmentElementOfImplCorpusTypeTuple {
    #[inline]
    pub unsafe fn with_element_of_impl_corpus_type_variant(
        p1: in_place_index_t<0>,
        p2: *mut TupleElementOfImplCorpusTypeVariant,
    ) -> Self {
        Self { base: AssignmentElementOfImplCorpusTypeTuple::with__move(p1, p2), _of: PhantomData }
    }
}

impl
    __move_assignment<
        TraitsElementOfImplCorpusTypeVariant,
        __copy_constructor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>,
    >
{
    #[inline]
    pub unsafe fn construct_copy_element_of_impl_corpus_type(this: *mut Self, other: *const Self) {
        __assignment::<
            TraitsElementOfImplCorpusTypeVariant,
            __copy_constructor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>,
        >::construct_copy_element_of_impl_corpus_type(
            this as *mut __assignment<
                TraitsElementOfImplCorpusTypeVariant,
                __copy_constructor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>,
            >,
            other
                as *const __assignment<
                    TraitsElementOfImplCorpusTypeVariant,
                    __copy_constructor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>,
                >,
        );
    }
}

impl __copy_assignment<TraitsString, CopyConstructorStringTuple> {
    #[inline]
    pub unsafe fn with_copyable_any(p1: in_place_index_t<0>, p2: *mut CopyableAny) -> Self {
        Self {
            base: __move_assignment::<TraitsString, CopyConstructorStringTuple>::with_copyable_any(p1, p2),
            _of: PhantomData,
        }
    }
}

impl __copy_assignment<TraitsASTNode, CopyConstructorASTNode> {
    #[inline]
    pub unsafe fn with__monostate(p1: in_place_index_t<2>, p2: *mut vector<ASTNode, allocator<ASTNode>>) -> Self {
        Self {
            base: __move_assignment::<TraitsASTNode, CopyConstructorASTNode>::with__monostate(p1, p2),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, __that: *const Self) -> *mut Self {
        __assignment::<TraitsASTNode, CopyConstructorASTNode>::__generic_assign_monostate(
            &raw mut (*this).base.base,
            __that,
        );
        this
    }
}

impl CopyAssignmentElementOfImplCorpusType {
    #[inline]
    pub unsafe fn with_element_of_impl_corpus_type_traits(
        p1: in_place_index_t<1>,
        p2: *mut tuple::TupleElementOfImplCorpusTypeVariant,
    ) -> Self {
        Self {
            base: MoveAssignmentElementOfImplCorpusType::with_element_of_impl_corpus_type_traits(p1, p2),
            _of: PhantomData,
        }
    }
}

impl CopyAssignmentElementOfImplCorpusTypeTuple {
    #[inline]
    pub unsafe fn with_element_of_impl_corpus_type_variant(
        p1: in_place_index_t<0>,
        p2: *mut TupleElementOfImplCorpusTypeVariant,
    ) -> Self {
        Self {
            base: MoveAssignmentElementOfImplCorpusTypeTuple::with_element_of_impl_corpus_type_variant(p1, p2),
            _of: PhantomData,
        }
    }
}

impl
    __copy_assignment<
        TraitsElementOfImplCorpusTypeVariant,
        __copy_constructor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>,
    >
{
    #[inline]
    pub unsafe fn construct_copy_element_of_impl_corpus_type(this: *mut Self, other: *const Self) {
        __move_assignment::<
            TraitsElementOfImplCorpusTypeVariant,
            __copy_constructor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>,
        >::construct_copy_element_of_impl_corpus_type(
            this as *mut __move_assignment<
                TraitsElementOfImplCorpusTypeVariant,
                __copy_constructor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>,
            >,
            other
                as *const __move_assignment<
                    TraitsElementOfImplCorpusTypeVariant,
                    __copy_constructor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>,
                >,
        );
    }
}

impl __impl<__copy_assignment<TraitsString, CopyConstructorStringTuple>> {
    #[inline]
    pub unsafe fn with_copyable_any(p1: in_place_index_t<0>, p2: *mut CopyableAny) -> Self {
        Self { base: __copy_assignment::<TraitsString, CopyConstructorStringTuple>::with_copyable_any(p1, p2) }
    }
}

impl __impl<__copy_assignment<TraitsASTNode, CopyConstructorASTNode>> {
    #[inline]
    pub unsafe fn with_regexp_dfa_edge(p1: in_place_index_t<2>, p2: *mut vector<ASTNode, allocator<ASTNode>>) -> Self {
        Self { base: __copy_assignment::<TraitsASTNode, CopyConstructorASTNode>::with__monostate(p1, p2) }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        __copy_assignment::<TraitsASTNode, CopyConstructorASTNode>::assign(
            this as *mut __copy_assignment<TraitsASTNode, CopyConstructorASTNode>,
            other as *const __copy_assignment<TraitsASTNode, CopyConstructorASTNode>,
        );
        this
    }
}

impl __impl<CopyAssignmentElementOfImplCorpusType> {
    #[inline]
    pub unsafe fn with_element_of_impl_corpus_type_variant(
        p1: in_place_index_t<1>,
        p2: *mut tuple::TupleElementOfImplCorpusTypeVariant,
    ) -> Self {
        Self { base: CopyAssignmentElementOfImplCorpusType::with_element_of_impl_corpus_type_traits(p1, p2) }
    }
}

impl __impl<CopyAssignmentElementOfImplCorpusTypeTuple> {
    #[inline]
    pub unsafe fn with_element_of_impl_corpus_type_tuple(
        p1: in_place_index_t<0>,
        p2: *mut TupleElementOfImplCorpusTypeVariant,
    ) -> Self {
        Self { base: CopyAssignmentElementOfImplCorpusTypeTuple::with_element_of_impl_corpus_type_variant(p1, p2) }
    }
}

impl ImplTuple {
    #[inline]
    pub unsafe fn construct_copy_element_of_impl_corpus_type(this: *mut Self, other: *const Self) {
        __copy_assignment::<
            TraitsElementOfImplCorpusTypeVariant,
            __copy_constructor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>,
        >::construct_copy_element_of_impl_corpus_type(
            this as *mut __copy_assignment<
                TraitsElementOfImplCorpusTypeVariant,
                __copy_constructor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>,
            >,
            other
                as *const __copy_assignment<
                    TraitsElementOfImplCorpusTypeVariant,
                    __copy_constructor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>,
                >,
        );
    }
}

impl VariantElementOfImplCorpusType {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        ImplTuple::construct_copy_element_of_impl_corpus_type(&raw mut (*this).__impl, &raw const (*other).__impl);
    }

    #[inline]
    pub unsafe fn construct_0(
        this: *mut Self,
        p1: in_place_index_t<0>,
        __args: *mut TupleListList<
            list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
        >,
    ) {
        ImplTuple::construct(&raw mut (*this).__impl, IN_PLACE_INDEX_0, __args);
    }

    #[inline]
    pub unsafe fn construct_1(
        this: *mut Self,
        p1: in_place_index_t<1>,
        __args: *mut TupleList<
            list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
        >,
    ) {
        ImplTuple::construct(&raw mut (*this).__impl, IN_PLACE_INDEX_1, __args);
    }
}

impl variant_3<8, CopyAssignmentArrayType> {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        __impl::construct_copy(&raw mut (*this).__impl, &raw const (*other).__impl);
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        __impl::assign_move(&raw mut (*this).__impl, &raw mut (*other).__impl);
        this
    }
}

impl variant<TraitsASTNode, CopyConstructorASTNode> {
    #[inline]
    pub unsafe fn from_arg_ast_node_ref(__arg: *mut vector<ASTNode, allocator<ASTNode>>) -> Self {
        Self {
            __impl: __impl::<__copy_assignment<TraitsASTNode, CopyConstructorASTNode>>::with_regexp_dfa_edge(
                IN_PLACE_INDEX_2,
                __arg,
            ),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn from_arg_ast_node(__arg: *mut vector<ASTNode, allocator<ASTNode>>) -> Self {
        Self {
            __impl: __impl::with_::<_, _, vector<ASTNode, allocator<ASTNode>>>(IN_PLACE_INDEX_2, __arg),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        __impl::<__copy_assignment<TraitsASTNode, CopyConstructorASTNode>>::assign(
            &raw mut (*this).__impl,
            &raw const (*other).__impl,
        );
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        __impl::assign_move(&raw mut (*this).__impl, &raw mut (*other).__impl);
        this
    }

    #[inline]
    pub unsafe fn emplace_monostate(this: *mut Self) -> *mut monostate {
        __assignment::<TraitsASTNode, CopyConstructorASTNode>::__emplace_monostate_traits_0(
            &raw mut (*this).__impl.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn emplace_regexp_dfa_edge(
        this: *mut Self,
        __args: *mut vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>,
    ) -> *mut vector<RegexpDFAEdge, allocator<RegexpDFAEdge>> {
        __assignment::<TraitsASTNode, CopyConstructorASTNode>::__emplace_regexp_dfa_edge(
            &raw mut (*this).__impl.base.base.base,
            __args,
        )
    }

    #[inline]
    pub unsafe fn emplace_ast_node(this: *mut Self) -> *mut vector<ASTNode, allocator<ASTNode>> {
        __assignment::__emplace_2::<vector<ASTNode, allocator<ASTNode>>, *mut UnionRegexpDFAEdge>(
            &raw mut (*this).__impl.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn emplace_with_il(
        this: *mut Self,
        mut __il: initializer_list<ASTNode>,
    ) -> *mut vector<ASTNode, allocator<ASTNode>> {
        __assignment::<TraitsASTNode, CopyConstructorASTNode>::__emplace_ast_node(
            &raw mut (*this).__impl.base.base.base,
            &raw mut __il,
        )
    }
}

impl variant<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>> {
    #[inline]
    pub unsafe fn from_arg_f64(__arg: f64) -> Self {
        Self { __impl: ImplUsize::with_::<_, _, f64>(IN_PLACE_INDEX_2, __arg), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn emplace_f64(this: *mut Self) -> *mut f64 {
        __assignment::__emplace_2::<f64, ()>(&raw mut (*this).__impl.base.base.base)
    }

    #[inline]
    pub unsafe fn emplace_string(this: *mut Self) -> *mut string {
        __assignment::<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>::__emplace_monostate_traits_3(
            &raw mut (*this).__impl.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn emplace_ir_object(this: *mut Self) -> *mut vector<IRObject, allocator<IRObject>> {
        __assignment::<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>::__emplace_monostate_traits_4(
            &raw mut (*this).__impl.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn emplace_usize(this: *mut Self) -> *mut usize {
        __assignment::<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>::__emplace_monostate_traits_1(
            &raw mut (*this).__impl.base.base.base,
        )
    }
}

impl VariantNumType {
    #[inline]
    pub unsafe fn new(__arg: NumType) -> Self {
        Self { _empty: [0; 4], __impl: ImplRefType::with_::<_, _, NumType>(IN_PLACE_INDEX_0, __arg) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_ref_type(p1: in_place_index_t<1>, __args: *mut RefType) -> Self {
        Self { _empty: [0; 4], __impl: ImplRefType::with__move(IN_PLACE_INDEX_1, __args) }
    }

    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __base::valueless_by_exception(&raw const (*this).__impl.base.base.base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __base::index(&raw const (*this).__impl.base.base.base.base.base.base.base.base)
    }
}

impl variant<TraitsString, CopyConstructorStringTuple> {
    #[inline]
    pub unsafe fn with_in_place_index_t_0(p1: in_place_index_t<0>, __args: *mut CopyableAny) -> Self {
        Self {
            __impl: __impl::<__copy_assignment<TraitsString, CopyConstructorStringTuple>>::with_copyable_any(
                IN_PLACE_INDEX_0,
                __args,
            ),
            _of: PhantomData,
        }
    }
}

impl variant_3<8, CopyAssignmentElementOfImplCorpusType> {
    #[inline]
    pub unsafe fn new_in_place_index_t_element_of_impl_corpus_type_variant(
        p1: in_place_index_t<1>,
        __args: *mut tuple::TupleElementOfImplCorpusTypeVariant,
    ) -> Self {
        Self {
            _empty: [0; 8],
            __impl: __impl::<CopyAssignmentElementOfImplCorpusType>::with_element_of_impl_corpus_type_variant(
                IN_PLACE_INDEX_1,
                __args,
            ),
        }
    }
}

impl VariantVariant {
    #[inline]
    pub unsafe fn construct_0(this: *mut Self, p1: in_place_index_t<0>, __args: *mut TupleVariant) {
        __impl::construct(&raw mut (*this).__impl, IN_PLACE_INDEX_0, __args);
    }
}

impl variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple> {
    #[inline]
    pub unsafe fn new_in_place_index_t_element_of_impl_corpus_type_tuple(
        p1: in_place_index_t<0>,
        __args: *mut TupleElementOfImplCorpusTypeVariant,
    ) -> Self {
        Self {
            _empty: [0; 8],
            __impl: __impl::<CopyAssignmentElementOfImplCorpusTypeTuple>::with_element_of_impl_corpus_type_tuple(
                IN_PLACE_INDEX_0,
                __args,
            ),
        }
    }

    #[inline]
    pub unsafe fn emplace_0(
        this: *mut Self,
        __args: *mut TupleElementOfImplCorpusTypeVariant,
    ) -> *mut TupleElementOfImplCorpusTypeVariant {
        AssignmentElementOfImplCorpusTypeTuple::__emplace_element_of_impl_corpus_type_tuple_variant(
            &raw mut (*this).__impl.base.base.base,
            __args,
        )
    }

    #[inline]
    pub unsafe fn emplace_1(this: *mut Self, __args: *mut TupleTuple<tuple_1_4>) -> *mut TupleTuple<tuple_1_4> {
        AssignmentElementOfImplCorpusTypeTuple::__emplace::<()>(&raw mut (*this).__impl.base.base.base, __args)
    }
}

impl variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType> {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __base::valueless_by_exception(&raw const (*this).__impl.base.base.base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __base::index(&raw const (*this).__impl.base.base.base.base.base.base.base.base)
    }
}

#[inline]
pub unsafe fn __generic_get_element_of_impl_corpus_type(
    __v: *mut variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
) -> *mut tuple_13<ElementOfImplCorpusType, u8, bool> {
    if !__holds_alternative::<2, _>(__v) {
        if variant::<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>::valueless_by_exception(__v)
        {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__variant::__get_alt_element_of_impl_corpus_type_ref(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_tuple(__v: *mut VariantElementOfImplCorpusType) -> *mut TupleElementOfImplCorpusTypeTuple {
    if !__holds_alternative::<2, _>(__v) {
        if VariantElementOfImplCorpusType::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__variant::__get_alt_tuple_ref(__v)).__value
}

#[inline]
pub unsafe fn get(
    __v: *mut variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
) -> *mut tuple_13<ElementOfImplCorpusType, u8, bool> {
    __generic_get_element_of_impl_corpus_type(__v)
}

#[inline]
pub unsafe fn get_tuple(__v: *mut VariantElementOfImplCorpusType) -> *mut TupleElementOfImplCorpusTypeTuple {
    __generic_get_tuple(__v)
}

#[inline]
pub unsafe fn __generic_get_if_generic_kind_const(
    __v: *const variant_2<__traits<GenericKind, u32>, UnionGenericKind>,
) -> *const u32 {
    if !__v.is_null() && __holds_alternative_2::<1, _>(*__v) {
        &raw const (*__variant::__get_alt_variant_2::<1, _, _, u32>(__v)).__value
    } else {
        ptr::null()
    }
}

#[inline]
pub unsafe fn __generic_get_if_generic_kind(
    __v: *mut variant_2<__traits<GenericKind, u32>, UnionGenericKind>,
) -> *mut u32 {
    if !__v.is_null() && __holds_alternative_2::<1, _>(*__v) {
        &raw mut (*__variant::__get_alt_variant_ref_1(__v)).__value
    } else {
        ptr::null_mut()
    }
}

#[inline]
pub unsafe fn __generic_get_if_num_type(__v: *mut VariantNumType) -> *mut RefType {
    if !__v.is_null() && __holds_alternative::<1, _>(__v) {
        &raw mut (*__variant::__get_alt_num_type_1(__v)).__value
    } else {
        ptr::null_mut()
    }
}

#[inline]
pub unsafe fn get_if(__v: *mut VariantNumType) -> *mut RefType { __generic_get_if_num_type(__v) }

#[inline]
pub unsafe fn get_if_generic_kind(__v: *const variant_2<__traits<GenericKind, u32>, UnionGenericKind>) -> *const u32 {
    __generic_get_if_generic_kind_const(__v)
}

#[inline]
pub unsafe fn get_if_ref_type(__v: *mut VariantNumType) -> *mut RefType { get_if(__v) }

#[inline]
pub unsafe fn get_if_generic_kind_u32(
    __v: *const variant_2<__traits<GenericKind, u32>, UnionGenericKind>,
) -> *const u32 {
    get_if_generic_kind(__v)
}

#[inline]
pub unsafe fn visit_value_type_closure(__visitor: *mut ValueTypeClosure, __vs: *const ValType) -> ValueType {
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on = VariantNumType::index(&raw const (*__vs).base);
    match on {
        0 => {
            // New line required
            __invoke_with_2_args_2(__visitor, (*__variant::__get_alt_val_type::<0, NumType>(__vs)).__value)
        }
        1 => {
            // New line required
            __invoke_with_2_args_2(__visitor, &raw const (*__variant::__get_alt_val_type::<1, RefType>(__vs)).__value)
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
    __vs: *const variant_3<8, CopyAssignmentArrayType>,
) -> RefTypeKind {
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on = variant_3::<8, CopyAssignmentArrayType>::index(__vs);
    match on {
        0 => {
            // New line required
            __invoke_with_2_args_2(
                __visitor,
                &raw const (*__variant::__get_alt_variant_3::<0, _, _, FunctionType>(__vs)).__value,
            )
        }
        1 => {
            // New line required
            __invoke_with_2_args_2(
                __visitor,
                &raw const (*__variant::__get_alt_variant_3::<1, _, _, StructType>(__vs)).__value,
            )
        }
        2 => {
            // New line required
            __invoke_with_2_args_2(
                __visitor,
                &raw const (*__variant::__get_alt_variant_3::<2, _, _, ArrayType>(__vs)).__value,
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
    __vs: *mut variant<TraitsASTNode, CopyConstructorASTNode>,
) {
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on = variant::<TraitsASTNode, CopyConstructorASTNode>::index(__vs);
    match on {
        0 => {
            // New line required
        }
        1 => {
            // New line required
        }
        2 => {
            // New line required
            __invoke_with_2_args::<_, _, _, _, _, _, 0, _>(
                __visitor,
                &raw mut (*__variant::__get_alt_2::<
                    2,
                    _,
                    _,
                    vector<ASTNode, allocator<ASTNode>>,
                    _,
                    *mut UnionRegexpDFAEdge,
                    _,
                    _,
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
pub unsafe fn visit_node_count_closure(
    __visitor: *mut NodeCountClosure,
    __vs: *const variant<TraitsASTNode, CopyConstructorASTNode>,
) -> usize {
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on = variant::<TraitsASTNode, CopyConstructorASTNode>::index(__vs);
    match on {
        0 => {
            // New line required
            __invoke_with_2_args_2::<_, _, _, *const monostate, _, _, _, _>(
                __visitor,
                (*__variant::__get_alt_variant::<0, _, _, monostate>(__vs)).__value,
            )
        }
        1 => {
            // New line required
            __invoke_with_2_args_2::<_, _, _, *const vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>, _, _, _, _>(
                __visitor,
                &raw const (*__variant::__get_alt_variant::<1, _, _, vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>(
                    __vs,
                ))
                .__value,
            )
        }
        2 => {
            // New line required
            __invoke_node_count_closure(
                __visitor,
                &raw const (*__variant::__get_alt_variant::<2, _, _, vector<ASTNode, allocator<ASTNode>>>(__vs))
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
pub unsafe fn visit_binary_output_visitor(
    __visitor: *mut BinaryOutputVisitor,
    __vs: *const variant<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>,
) {
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on = variant::<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>::index(__vs);
    match on {
        0 => {
            // New line required
            __invoke_with_2_args_3(__visitor, (*__variant::__get_alt_variant::<0, _, _, monostate>(__vs)).__value);
        }
        1 => {
            // New line required
            __invoke_with_2_args_3(__visitor, (*__variant::__get_alt_variant::<1, _, _, usize>(__vs)).__value);
        }
        2 => {
            // New line required
            __invoke_with_2_args_3(__visitor, (*__variant::__get_alt_variant::<2, _, _, f64>(__vs)).__value);
        }
        3 => {
            // New line required
            __invoke_with_2_args_3::<_, _, ()>(
                __visitor,
                &raw const (*__variant::__get_alt_variant::<3, _, _, string>(__vs)).__value,
            );
        }
        4 => {
            // New line required
            __invoke_with_2_args_3::<_, *const vector<IRObject, allocator<IRObject>>, _>(
                __visitor,
                &raw const (*__variant::__get_alt_variant::<4, _, _, _>(__vs)).__value,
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
pub unsafe fn visit_output_visitor(
    __visitor: *mut OutputVisitor,
    __vs: *const variant<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>,
) {
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on = variant::<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>::index(__vs);
    match on {
        0 => {
            // New line required
        }
        1 => {
            // New line required
            __invoke_with_2_args_3(__visitor, (*__variant::__get_alt_variant::<1, _, _, usize>(__vs)).__value);
        }
        2 => {
            // New line required
            __invoke_with_2_args_3(__visitor, (*__variant::__get_alt_variant::<2, _, _, f64>(__vs)).__value);
        }
        3 => {
            // New line required
            __invoke_with_2_args_3::<_, _, ()>(
                __visitor,
                &raw const (*__variant::__get_alt_variant::<3, _, _, string>(__vs)).__value,
            );
        }
        4 => {
            // New line required
            __invoke_with_2_args_3::<_, *const vector<IRObject, allocator<IRObject>>, _>(
                __visitor,
                &raw const (*__variant::__get_alt_variant::<4, _, _, _>(__vs)).__value,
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
