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
use crate::lib::tuple;
use crate::lib::initializer_list::initializer_list;
use crate::lib::list::list;
use crate::lib::memory::{
    __construct_at_in_place_index_t, __construct_at_union, __construct_at_with_2_args, __construct_at_with_2_args_3,
    __construct_at_with_arg_2, allocator,
};
use crate::lib::string::string;
use crate::lib::tuple::{TupleI8Variant, TupleList, TupleListList, TupleTuple, tuple_13, tuple_1_3};
use crate::lib::type_traits::{
    __invoke_binary_output_visitor, __invoke_node_count_closure, __invoke_output_visitor,
    __invoke_ref_type_kind_closure, __invoke_value_type_closure,
};
use crate::lib::utility::{IN_PLACE, in_place_index_t, in_place_t};
use crate::lib::variant::{
    AccessBase, AccessUnion, AltASTNode, AltCopyableAny, AltElementOfImplCorpusType, AltElementOfImplCorpusTypeVariant,
    AltI8Tuple, AltI8Variant, AltIRObject, AltRegexpDFAEdge, AltString, AltTuple, AltU16, AltU8, AssignmentCopyableAny,
    AssignmentElementOfImplCorpusTypeTuple, AssignmentElementOfImplCorpusTypeVariant, AssignmentStructType,
    AssignmentTuple, CopyAssignmentArrayType, CopyAssignmentElementOfImplCorpusType,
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
    MoveAssignmentArrayType, MoveAssignmentElementOfImplCorpusType, MoveAssignmentElementOfImplCorpusTypeTuple,
    MoveConstructorASTNode, MoveConstructorArrayType, MoveConstructorCopyableAny, MoveConstructorStringTuple,
    TraitsASTNode, TraitsElementOfImplCorpusType, TraitsElementOfImplCorpusTypeVariant, TraitsI8U16, TraitsI8U8,
    TraitsString, UnionAvailable, UnionAvailable_3, UnionCopyableAny2, UnionCopyableAnyList,
    UnionElementOfImplCorpusTypeList, UnionElementOfImplCorpusTypeTuple2, UnionGenericKind, UnionI8VariantU16,
    UnionI8VariantU8, UnionNumType, UnionRegexpDFAEdge, UnionStringBasicString, UnionStructType,
    UnionTriviallyAvailable_2, UnionTriviallyAvailable_3, UnionTupleList, UnionTupleVariant, VariantCopyableAny,
    VariantElementOfImplCorpusType, VariantNumType, VariantVariant, VisitationBase, __alt, __assignment, __base,
    __base_dispatcher, __base_dispatcher_2, __copy_assignment, __copy_constructor, __ctor, __dtor, __farray,
    __farray_2_4, __farray_3_10, __farray_3_11, __farray_3_12, __farray_3_2, __farray_3_3, __farray_3_4, __farray_3_5,
    __farray_3_6, __farray_3_7, __farray_3_8, __farray_3_9, __farray_4, __farray_4_2, __farray_4_3, __farray_4_4,
    __farray_4_5, __farray_4_6, __farray_5, __generic_get_if_1, __impl, __move_assignment, __move_constructor,
    __throw_bad_variant_access, __traits, __traits_2, __traits_3, __union_0, __union_1, __valueless_t, __variant,
    monostate, variant, variant_2, variant_3,
};
use crate::lib::vector::vector;
use crate::src::copies::lib::utility::{IN_PLACE_INDEX_0, IN_PLACE_INDEX_1, IN_PLACE_INDEX_2, IN_PLACE_INDEX_3};
use crate::src::wasm::value_type::{GenericKind, RefTypeKind, ValueType};
use crate::test_::unittests::copies::lib::type_traits;
use crate::test_::unittests::copies::lib::memory::{
    __construct_at_union_copyable_any, __construct_at_union_copyable_any_move,
    __construct_at_union_element_of_impl_corpus_type,
};
use crate::test_::unittests::copies::lib::tuple::{
    TupleElementOfImplCorpusTypeTuple, TupleElementOfImplCorpusTypeVariant, TupleElementOfImplCorpusTypeVariantVariant,
    TupleI8, TupleStringBasicStringCopyableAny, TupleVariant,
};
use crate::test_::unittests::copies::lib::type_traits::{
    __invoke_generic_construct_closure, __invoke_generic_construct_closure_move,
    __invoke_group_element_by_ast_type_closure,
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
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraitsF64 {
    pub _empty: u8,
}

impl AccessBase {
    #[inline]
    pub unsafe fn __get_alt_element_of_impl_corpus_type_0(
        __v: Ptr<__assignment<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>>,
    ) -> Ptr<__alt<0, ElementOfImplCorpusType>> {
        AccessUnion::__get_alt_8(__v.__data.p(), IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_element_of_impl_corpus_type_1(
        __v: Ptr<__assignment<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>>,
    ) -> Ptr<__alt<1, usize>> {
        AccessUnion::__get_alt_1_2(__v.__data.p(), IN_PLACE_INDEX_1)
    }

    #[inline]
    pub unsafe fn __get_alt_element_of_impl_corpus_type_2(
        __v: Ptr<__assignment<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>>,
    ) -> Ptr<AltElementOfImplCorpusType> {
        AccessUnion::__get_alt_2_2::<_, _, _, tuple_13<ElementOfImplCorpusType, u8, bool>>(
            __v.__data.p(),
            IN_PLACE_INDEX_2,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_monostate(
        __v: Ptr<__assignment<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>>,
    ) -> Ptr<AltIRObject> {
        AccessUnion::__get_alt_4_2::<Ptr<UnionStringBasicString>>(__v.__data.p(), IN_PLACE_INDEX)
    }
}

impl __base_dispatcher_2<0> {
    pub unsafe fn __dispatch_plain_generic_assign_closure_0(
        p0: *mut GenericAssignClosureMonostateCopyAssignment,
        p1: *mut __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
        p2: *const __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
    ) {
        Self::__dispatch::<
            monostate,
            vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>,
            vector<ASTNode, allocator<ASTNode>>,
            Ptr<__copy_assignment<TraitsASTNode, CopyConstructorASTNode>>,
            UnionAvailable<UnionRegexpDFAEdge, 0, monostate>,
            monostate,
            Ptr<monostate>,
            (),
            Ptr<__base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>>,
            Ptr<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
            (),
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    pub unsafe fn __dispatch_plain_generic_assign_closure_0_move(
        p0: *mut GenericAssignClosureMonostateMoveAssignment,
        p1: *mut __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
        p2: *mut __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
    ) {
        Self::__dispatch::<
            monostate,
            vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>,
            vector<ASTNode, allocator<ASTNode>>,
            __move_assignment<TraitsASTNode, CopyConstructorASTNode>,
            UnionAvailable<UnionRegexpDFAEdge, 0, monostate>,
            monostate,
            monostate,
            (),
            __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
            UnionAvailable<UnionRegexpDFAEdge, 0, monostate>,
            (),
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    pub unsafe fn __dispatch_plain_generic_assign_closure_0_move_2(
        p0: *mut GenericAssignClosureFunctionType,
        p1: *mut __base<UnionFunctionType>,
        p2: *mut __base<UnionFunctionType>,
    ) {
        Self::__dispatch::<
            FunctionType,
            StructType,
            ArrayType,
            MoveAssignmentArrayType,
            UnionFunctionType,
            FunctionType,
            FunctionType,
            (),
            __base<UnionFunctionType>,
            UnionFunctionType,
            (),
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }
}

impl __base_dispatcher<0> {
    pub unsafe fn __dispatch_plain_0_ref(p0: *mut DestroyClosureCopyableAny, p1: *mut __base<UnionCopyableAny0>) {
        Self::__dispatch::<
            DestroyClosureCopyableAny,
            UnionCopyableAny0,
            CopyableAny,
            Ptr<__alt<0, CopyableAny>>,
            (),
            Ptr<__base<UnionCopyableAny0>>,
            Ptr<UnionCopyableAny0>,
            (),
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_0_ref_2(
        p0: *mut DestroyClosure<TraitsString>,
        p1: *mut __base<UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>,
    ) {
        Self::__dispatch::<
            DestroyClosure<TraitsString>,
            UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>,
            CopyableAny,
            Ptr<__alt<0, CopyableAny>>,
            (),
            Ptr<__base<UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>>,
            Ptr<UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>,
            (),
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_0_ref_3(
        p0: *mut DestroyClosure<TraitsI8U8>,
        p1: *mut __base<UnionAvailable<UnionI8VariantU8, 0>>,
    ) {
        Self::__dispatch_base_ref::<TraitsI8U8, UnionAvailable<UnionI8VariantU8, 0>>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_0_ref_4(
        p0: *mut DestroyClosure<TraitsI8U16>,
        p1: *mut __base<UnionAvailable<UnionI8VariantU16, 0>>,
    ) {
        Self::__dispatch_base_ref::<TraitsI8U16, UnionAvailable<UnionI8VariantU16, 0>>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_0_ref_6(
        p0: *mut DestroyClosure<TraitsASTNode>,
        p1: *mut __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
    ) {
        Self::__dispatch_base_ref::<TraitsASTNode, UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn __dispatch_plain_0_ref_7(
        p0: *mut DestroyClosure<TraitsF64>,
        p1: *mut __base<UnionMonostateAvailable>,
    ) {
        Self::__dispatch_base_ref::<TraitsF64, UnionMonostateAvailable>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_0_ref_8(
        p0: *mut DestroyClosure<TraitsElementOfImplCorpusTypeVariant>,
        p1: *mut __base<UnionElementOfImplCorpusTypeList>,
    ) {
        Self::__dispatch::<
            DestroyClosure<TraitsElementOfImplCorpusTypeVariant>,
            UnionElementOfImplCorpusTypeList,
            TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
            Ptr<AltElementOfImplCorpusTypeVariant>,
            (),
            Ptr<__base<UnionElementOfImplCorpusTypeList>>,
            Ptr<UnionElementOfImplCorpusTypeList>,
            (),
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_0_ref_9(
        p0: *mut DestroyClosure<__traits_2<TupleVariant, TupleVariant>>,
        p1: *mut __base<UnionTupleList>,
    ) {
        Self::__dispatch::<
            DestroyClosure<__traits_2<TupleVariant, TupleVariant>>,
            UnionTupleList,
            TupleVariant,
            Ptr<__alt<0, TupleVariant>>,
            (),
            Ptr<__base<UnionTupleList>>,
            Ptr<UnionTupleList>,
            (),
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_0_ref_24(
        p0: *mut DestroyClosure<__traits_3<FunctionType, StructType, ArrayType>>,
        p1: *mut __base<UnionFunctionType>,
    ) {
        Self::__dispatch::<
            DestroyClosure<__traits_3<FunctionType, StructType, ArrayType>>,
            UnionFunctionType,
            FunctionType,
            Ptr<__alt<0, FunctionType>>,
            (),
            Ptr<__base<UnionFunctionType>>,
            Ptr<UnionFunctionType>,
            (),
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_0(
        p0: *mut GenericConstructClosureCopyableAnyCopyConstructor,
        p1: *const __base<UnionCopyableAny0>,
    ) {
        Self::__dispatch::<
            GenericConstructClosureCopyableAnyCopyConstructor,
            UnionCopyableAny0,
            CopyableAny,
            Ptr<__alt<0, CopyableAny>>,
            Ptr<CopyableAny>,
            Ptr<__base<UnionCopyableAny0>>,
            Ptr<UnionCopyableAny0>,
            (),
        >(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn __dispatch_base(
        __f: Ptr<GenericConstructClosureCopyableAnyList>,
        __vs: Ptr<__base<UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>>,
    ) {
        __invoke_generic_construct_closure(
            __f,
            AccessBase::__get_alt_0::<_, _, Ptr<UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>>(__vs),
        );
    }

    pub unsafe fn __dispatch_plain_0_2(
        p0: *mut GenericConstructClosureCopyableAnyList,
        p1: *const __base<UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>,
    ) {
        Self::__dispatch_base(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_0_3(
        p0: *mut GenericConstructClosureU8,
        p1: *const __base<UnionAvailable<UnionI8VariantU8, 0>>,
    ) {
        Self::__dispatch_generic_construct_closure::<
            TraitsI8U8,
            Ptr<__copy_constructor<TraitsI8U8, UnionAvailable<UnionI8VariantU8, 0>>>,
            UnionAvailable<UnionI8VariantU8, 0>,
            ElementOfImplCorpusType,
            Ptr<__alt<0, ElementOfImplCorpusType>>,
            Ptr<ElementOfImplCorpusType>,
            Ptr<__base<UnionAvailable<UnionI8VariantU8, 0>>>,
            Ptr<UnionAvailable<UnionI8VariantU8, 0>>,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_0_4(
        p0: *mut GenericConstructClosureU16,
        p1: *const __base<UnionAvailable<UnionI8VariantU16, 0>>,
    ) {
        Self::__dispatch_generic_construct_closure::<
            TraitsI8U16,
            Ptr<__copy_constructor<TraitsI8U16, UnionAvailable<UnionI8VariantU16, 0>>>,
            UnionAvailable<UnionI8VariantU16, 0>,
            ElementOfImplCorpusType,
            Ptr<__alt<0, ElementOfImplCorpusType>>,
            Ptr<ElementOfImplCorpusType>,
            Ptr<__base<UnionAvailable<UnionI8VariantU16, 0>>>,
            Ptr<UnionAvailable<UnionI8VariantU16, 0>>,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_0_5(
        p0: *mut GenericConstructClosureRegexpDFAEdge,
        p1: *const __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
    ) {
        Self::__dispatch_generic_construct_closure::<
            TraitsASTNode,
            Ptr<CopyConstructorASTNode>,
            UnionAvailable<UnionRegexpDFAEdge, 0, monostate>,
            monostate,
            Ptr<__alt<0, monostate>>,
            Ptr<monostate>,
            Ptr<__base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>>,
            Ptr<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_0_6(
        p0: *mut GenericConstructClosureString,
        p1: *const __base<UnionMonostateAvailable>,
    ) {
        Self::__dispatch_generic_construct_closure::<
            TraitsF64,
            Ptr<__copy_constructor<TraitsF64, UnionMonostateAvailable>>,
            UnionMonostateAvailable,
            monostate,
            Ptr<__alt<0, monostate>>,
            Ptr<monostate>,
            Ptr<__base<UnionMonostateAvailable>>,
            Ptr<UnionMonostateAvailable>,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_0_7(
        p0: *mut GenericConstructClosureElementOfImplCorpusTypeTuple,
        p1: *const __base<UnionElementOfImplCorpusTypeList>,
    ) {
        Self::__dispatch_generic_construct_closure_2::<
            TraitsElementOfImplCorpusTypeVariant,
            Ptr<__copy_constructor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>>,
            UnionElementOfImplCorpusTypeList,
            _,
            Ptr<
                TupleListList<
                    list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
                >,
            >,
            Ptr<UnionElementOfImplCorpusTypeList>,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_0_8(
        p0: *mut GenericConstructClosureElementOfImplCorpusType,
        p1: *const __base<UnionTupleList>,
    ) {
        Self::__dispatch_generic_construct_closure_2::<
            __traits_2<TupleVariant, TupleVariant>,
            Ptr<__copy_constructor<__traits_2<TupleVariant, TupleVariant>, UnionTupleList>>,
            UnionTupleList,
            _,
            Ptr<TupleVariant>,
            Ptr<UnionTupleList>,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_0_9(
        p0: *mut GenericConstructClosureFunctionType,
        p1: *const __base<UnionFunctionType>,
    ) {
        Self::__dispatch::<
            GenericConstructClosureFunctionType,
            UnionFunctionType,
            FunctionType,
            Ptr<__alt<0, FunctionType>>,
            Ptr<FunctionType>,
            Ptr<__base<UnionFunctionType>>,
            Ptr<UnionFunctionType>,
            (),
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_0_move(
        p0: *mut GenericConstructClosureCopyableAnyMoveConstructor,
        p1: *mut __base<UnionCopyableAny0>,
    ) {
        Self::__dispatch::<
            GenericConstructClosureCopyableAnyMoveConstructor,
            UnionCopyableAny0,
            CopyableAny,
            __alt<0, CopyableAny>,
            CopyableAny,
            __base<UnionCopyableAny0>,
            UnionCopyableAny0,
            (),
        >(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn __dispatch_base_move(
        __f: Ptr<GenericConstructClosureCopyableAnyTuple>,
        __vs: Ptr<__base<UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>>,
    ) {
        __invoke_generic_construct_closure_move(
            __f,
            AccessBase::__get_alt_0::<_, _, UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>(__vs),
        );
    }

    pub unsafe fn __dispatch_plain_0_move_2(
        p0: *mut GenericConstructClosureCopyableAnyTuple,
        p1: *mut __base<UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>,
    ) {
        Self::__dispatch_base_move(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_0_move_3(
        p0: *mut GenericConstructClosureI8U8,
        p1: *mut __base<UnionAvailable<UnionI8VariantU8, 0>>,
    ) {
        Self::__dispatch_generic_construct_closure::<
            TraitsI8U8,
            __move_constructor<TraitsI8U8, UnionAvailable<UnionI8VariantU8, 0>>,
            UnionAvailable<UnionI8VariantU8, 0>,
            ElementOfImplCorpusType,
            __alt<0, ElementOfImplCorpusType>,
            ElementOfImplCorpusType,
            __base<UnionAvailable<UnionI8VariantU8, 0>>,
            UnionAvailable<UnionI8VariantU8, 0>,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_0_move_4(
        p0: *mut GenericConstructClosureI8U16,
        p1: *mut __base<UnionAvailable<UnionI8VariantU16, 0>>,
    ) {
        Self::__dispatch_generic_construct_closure::<
            TraitsI8U16,
            __move_constructor<TraitsI8U16, UnionAvailable<UnionI8VariantU16, 0>>,
            UnionAvailable<UnionI8VariantU16, 0>,
            ElementOfImplCorpusType,
            __alt<0, ElementOfImplCorpusType>,
            ElementOfImplCorpusType,
            __base<UnionAvailable<UnionI8VariantU16, 0>>,
            UnionAvailable<UnionI8VariantU16, 0>,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_0_move_5(
        p0: *mut GenericConstructClosureRegexpDFAEdgeVector,
        p1: *mut __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
    ) {
        Self::__dispatch_generic_construct_closure::<
            TraitsASTNode,
            MoveConstructorASTNode,
            UnionAvailable<UnionRegexpDFAEdge, 0, monostate>,
            monostate,
            __alt<0, monostate>,
            monostate,
            __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
            UnionAvailable<UnionRegexpDFAEdge, 0, monostate>,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_0_move_6(
        p0: *mut GenericConstructClosureUsize,
        p1: *mut __base<UnionMonostateAvailable>,
    ) {
        Self::__dispatch_generic_construct_closure::<
            TraitsF64,
            __move_constructor<TraitsF64, UnionMonostateAvailable>,
            UnionMonostateAvailable,
            monostate,
            __alt<0, monostate>,
            monostate,
            __base<UnionMonostateAvailable>,
            UnionMonostateAvailable,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_0_move_7(
        p0: *mut GenericConstructClosureTupleVariant,
        p1: *mut __base<UnionElementOfImplCorpusTypeList>,
    ) {
        Self::__dispatch_generic_construct_closure_2::<
            TraitsElementOfImplCorpusTypeVariant,
            __move_constructor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>,
            UnionElementOfImplCorpusTypeList,
            _,
            TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
            UnionElementOfImplCorpusTypeList,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_0_move_8(
        p0: *mut GenericConstructClosureTupleList,
        p1: *mut __base<UnionTupleList>,
    ) {
        Self::__dispatch_generic_construct_closure_2::<
            __traits_2<TupleVariant, TupleVariant>,
            __move_constructor<__traits_2<TupleVariant, TupleVariant>, UnionTupleList>,
            UnionTupleList,
            _,
            TupleVariant,
            UnionTupleList,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_0_move_9(
        p0: *mut GenericConstructClosureStructType,
        p1: *mut __base<UnionFunctionType>,
    ) {
        Self::__dispatch::<
            GenericConstructClosureStructType,
            UnionFunctionType,
            FunctionType,
            __alt<0, FunctionType>,
            FunctionType,
            __base<UnionFunctionType>,
            UnionFunctionType,
            (),
        >(Ptr::new(p0), Ptr::new(p1))
    }
}

impl __base_dispatcher_2<1> {
    pub unsafe fn __dispatch_plain_generic_assign_closure_1(
        p0: *mut GenericAssignClosureMonostateCopyAssignment,
        p1: *mut __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
        p2: *const __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
    ) {
        Self::__dispatch::<
            monostate,
            vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>,
            vector<ASTNode, allocator<ASTNode>>,
            Ptr<__copy_assignment<TraitsASTNode, CopyConstructorASTNode>>,
            UnionAvailable<UnionRegexpDFAEdge, 0, monostate>,
            vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>,
            Ptr<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>,
            Ptr<UnionRegexpDFAEdge>,
            Ptr<__base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>>,
            Ptr<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
            Ptr<UnionRegexpDFAEdge>,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    pub unsafe fn __dispatch_plain_generic_assign_closure_1_move(
        p0: *mut GenericAssignClosureMonostateMoveAssignment,
        p1: *mut __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
        p2: *mut __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
    ) {
        Self::__dispatch::<
            monostate,
            vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>,
            vector<ASTNode, allocator<ASTNode>>,
            __move_assignment<TraitsASTNode, CopyConstructorASTNode>,
            UnionAvailable<UnionRegexpDFAEdge, 0, monostate>,
            vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>,
            vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>,
            Ptr<UnionRegexpDFAEdge>,
            __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
            UnionAvailable<UnionRegexpDFAEdge, 0, monostate>,
            UnionRegexpDFAEdge,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    pub unsafe fn __dispatch_plain_generic_assign_closure_1_move_2(
        p0: *mut GenericAssignClosureFunctionType,
        p1: *mut __base<UnionFunctionType>,
        p2: *mut __base<UnionFunctionType>,
    ) {
        Self::__dispatch::<
            FunctionType,
            StructType,
            ArrayType,
            MoveAssignmentArrayType,
            UnionFunctionType,
            StructType,
            StructType,
            (),
            __base<UnionFunctionType>,
            UnionFunctionType,
            (),
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }
}

impl __base_dispatcher<1> {
    pub unsafe fn __dispatch_plain_1_ref(p0: *mut DestroyClosureCopyableAny, p1: *mut __base<UnionCopyableAny0>) {
        Self::__dispatch::<
            DestroyClosureCopyableAny,
            UnionCopyableAny0,
            CopyableAny,
            Ptr<__alt<1, CopyableAny>>,
            (),
            Ptr<__base<UnionCopyableAny0>>,
            Ptr<UnionCopyableAny0>,
            (),
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_1_ref_2(
        p0: *mut DestroyClosure<TraitsString>,
        p1: *mut __base<UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>,
    ) {
        Self::__dispatch::<
            DestroyClosure<TraitsString>,
            UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>,
            TupleList<list<CopyableAny, allocator<CopyableAny>>>,
            Ptr<AltCopyableAny>,
            (),
            Ptr<__base<UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>>,
            Ptr<UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>,
            Ptr<UnionCopyableAnyList>,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_1_ref_3(
        p0: *mut DestroyClosure<TraitsI8U8>,
        p1: *mut __base<UnionAvailable<UnionI8VariantU8, 0>>,
    ) {
        Self::__dispatch::<
            DestroyClosure<TraitsI8U8>,
            UnionAvailable<UnionI8VariantU8, 0>,
            list<TupleI8Variant, allocator<TupleI8Variant>>,
            Ptr<AltI8Variant>,
            (),
            Ptr<__base<UnionAvailable<UnionI8VariantU8, 0>>>,
            Ptr<UnionAvailable<UnionI8VariantU8, 0>>,
            Ptr<UnionI8VariantU8>,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_1_ref_4(
        p0: *mut DestroyClosure<TraitsI8U16>,
        p1: *mut __base<UnionAvailable<UnionI8VariantU16, 0>>,
    ) {
        Self::__dispatch::<
            DestroyClosure<TraitsI8U16>,
            UnionAvailable<UnionI8VariantU16, 0>,
            list<TupleI8Variant, allocator<TupleI8Variant>>,
            Ptr<AltI8Variant>,
            (),
            Ptr<__base<UnionAvailable<UnionI8VariantU16, 0>>>,
            Ptr<UnionAvailable<UnionI8VariantU16, 0>>,
            Ptr<UnionI8VariantU16>,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_1_ref_6(
        p0: *mut DestroyClosure<TraitsASTNode>,
        p1: *mut __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
    ) {
        Self::__dispatch::<
            DestroyClosure<TraitsASTNode>,
            UnionAvailable<UnionRegexpDFAEdge, 0, monostate>,
            vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>,
            Ptr<AltRegexpDFAEdge>,
            (),
            Ptr<__base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>>,
            Ptr<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
            Ptr<UnionRegexpDFAEdge>,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_1_ref_7(
        p0: *mut DestroyClosure<TraitsF64>,
        p1: *mut __base<UnionMonostateAvailable>,
    ) {
        Self::__dispatch_base_ref::<TraitsF64, UnionMonostateAvailable>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_1_ref_8(
        p0: *mut DestroyClosure<TraitsElementOfImplCorpusTypeVariant>,
        p1: *mut __base<UnionElementOfImplCorpusTypeList>,
    ) {
        Self::__dispatch::<
            DestroyClosure<TraitsElementOfImplCorpusTypeVariant>,
            UnionElementOfImplCorpusTypeList,
            TupleList<
                list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
            >,
            Ptr<AltTuple>,
            (),
            Ptr<__base<UnionElementOfImplCorpusTypeList>>,
            Ptr<UnionElementOfImplCorpusTypeList>,
            Ptr<UnionTupleVariant>,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_1_ref_9(
        p0: *mut DestroyClosure<__traits_2<TupleVariant, TupleVariant>>,
        p1: *mut __base<UnionTupleList>,
    ) {
        Self::__dispatch::<
            DestroyClosure<__traits_2<TupleVariant, TupleVariant>>,
            UnionTupleList,
            TupleVariant,
            Ptr<__alt<1, TupleVariant>>,
            (),
            Ptr<__base<UnionTupleList>>,
            Ptr<UnionTupleList>,
            (),
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_1_ref_24(
        p0: *mut DestroyClosure<__traits_3<FunctionType, StructType, ArrayType>>,
        p1: *mut __base<UnionFunctionType>,
    ) {
        Self::__dispatch::<
            DestroyClosure<__traits_3<FunctionType, StructType, ArrayType>>,
            UnionFunctionType,
            StructType,
            Ptr<__alt<1, StructType>>,
            (),
            Ptr<__base<UnionFunctionType>>,
            Ptr<UnionFunctionType>,
            (),
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_1(
        p0: *mut GenericConstructClosureCopyableAnyCopyConstructor,
        p1: *const __base<UnionCopyableAny0>,
    ) {
        Self::__dispatch_generic_construct_closure_2::<
            __traits<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
            Ptr<CopyConstructorCopyableAny>,
            UnionCopyableAny0,
            _,
            Ptr<CopyableAny>,
            Ptr<UnionCopyableAny0>,
            _,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_1_2(
        p0: *mut GenericConstructClosureCopyableAnyList,
        p1: *const __base<UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>,
    ) {
        Self::__dispatch::<
            GenericConstructClosureCopyableAnyList,
            UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>,
            TupleList<list<CopyableAny, allocator<CopyableAny>>>,
            Ptr<AltCopyableAny>,
            Ptr<TupleList<list<CopyableAny, allocator<CopyableAny>>>>,
            Ptr<__base<UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>>,
            Ptr<UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>,
            Ptr<UnionCopyableAnyList>,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_1_3(
        p0: *mut GenericConstructClosureU8,
        p1: *const __base<UnionAvailable<UnionI8VariantU8, 0>>,
    ) {
        Self::__dispatch::<
            GenericConstructClosureU8,
            UnionAvailable<UnionI8VariantU8, 0>,
            list<TupleI8Variant, allocator<TupleI8Variant>>,
            Ptr<AltI8Variant>,
            Ptr<list<TupleI8Variant, allocator<TupleI8Variant>>>,
            Ptr<__base<UnionAvailable<UnionI8VariantU8, 0>>>,
            Ptr<UnionAvailable<UnionI8VariantU8, 0>>,
            Ptr<UnionI8VariantU8>,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_1_4(
        p0: *mut GenericConstructClosureU16,
        p1: *const __base<UnionAvailable<UnionI8VariantU16, 0>>,
    ) {
        Self::__dispatch::<
            GenericConstructClosureU16,
            UnionAvailable<UnionI8VariantU16, 0>,
            list<TupleI8Variant, allocator<TupleI8Variant>>,
            Ptr<AltI8Variant>,
            Ptr<list<TupleI8Variant, allocator<TupleI8Variant>>>,
            Ptr<__base<UnionAvailable<UnionI8VariantU16, 0>>>,
            Ptr<UnionAvailable<UnionI8VariantU16, 0>>,
            Ptr<UnionI8VariantU16>,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_1_5(
        p0: *mut GenericConstructClosureRegexpDFAEdge,
        p1: *const __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
    ) {
        Self::__dispatch_generic_construct_closure_2::<
            TraitsASTNode,
            Ptr<CopyConstructorASTNode>,
            UnionAvailable<UnionRegexpDFAEdge, 0, monostate>,
            vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>,
            Ptr<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>,
            Ptr<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
            Ptr<UnionRegexpDFAEdge>,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_1_6(
        p0: *mut GenericConstructClosureString,
        p1: *const __base<UnionMonostateAvailable>,
    ) {
        Self::__dispatch_generic_construct_closure::<
            TraitsF64,
            Ptr<__copy_constructor<TraitsF64, UnionMonostateAvailable>>,
            UnionMonostateAvailable,
            usize,
            Ptr<__alt<1, usize>>,
            Ptr<usize>,
            Ptr<__base<UnionMonostateAvailable>>,
            Ptr<UnionMonostateAvailable>,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_1_7(
        p0: *mut GenericConstructClosureElementOfImplCorpusTypeTuple,
        p1: *const __base<UnionElementOfImplCorpusTypeList>,
    ) {
        Self::__dispatch::<
            GenericConstructClosureElementOfImplCorpusTypeTuple,
            UnionElementOfImplCorpusTypeList,
            TupleList<
                list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
            >,
            Ptr<AltTuple>,
            Ptr<
                TupleList<
                    list<
                        TupleElementOfImplCorpusTypeVariantVariant,
                        allocator<TupleElementOfImplCorpusTypeVariantVariant>,
                    >,
                >,
            >,
            Ptr<__base<UnionElementOfImplCorpusTypeList>>,
            Ptr<UnionElementOfImplCorpusTypeList>,
            Ptr<UnionTupleVariant>,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_1_8(
        p0: *mut GenericConstructClosureElementOfImplCorpusType,
        p1: *const __base<UnionTupleList>,
    ) {
        Self::__dispatch::<
            GenericConstructClosureElementOfImplCorpusType,
            UnionTupleList,
            TupleVariant,
            Ptr<__alt<1, TupleVariant>>,
            Ptr<TupleVariant>,
            Ptr<__base<UnionTupleList>>,
            Ptr<UnionTupleList>,
            (),
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_1_9(
        p0: *mut GenericConstructClosureFunctionType,
        p1: *const __base<UnionFunctionType>,
    ) {
        Self::__dispatch_generic_construct_closure_2::<
            __traits_3<FunctionType, StructType, ArrayType>,
            Ptr<CopyConstructorArrayType>,
            UnionFunctionType,
            _,
            Ptr<StructType>,
            Ptr<UnionFunctionType>,
            _,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_1_move(
        p0: *mut GenericConstructClosureCopyableAnyMoveConstructor,
        p1: *mut __base<UnionCopyableAny0>,
    ) {
        Self::__dispatch_generic_construct_closure_2::<
            __traits<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
            MoveConstructorCopyableAny,
            UnionCopyableAny0,
            _,
            CopyableAny,
            UnionCopyableAny0,
            _,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_1_move_2(
        p0: *mut GenericConstructClosureCopyableAnyTuple,
        p1: *mut __base<UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>,
    ) {
        Self::__dispatch::<
            GenericConstructClosureCopyableAnyTuple,
            UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>,
            TupleList<list<CopyableAny, allocator<CopyableAny>>>,
            AltCopyableAny,
            TupleList<list<CopyableAny, allocator<CopyableAny>>>,
            __base<UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>,
            UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>,
            UnionCopyableAnyList,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_1_move_3(
        p0: *mut GenericConstructClosureI8U8,
        p1: *mut __base<UnionAvailable<UnionI8VariantU8, 0>>,
    ) {
        Self::__dispatch::<
            GenericConstructClosureI8U8,
            UnionAvailable<UnionI8VariantU8, 0>,
            list<TupleI8Variant, allocator<TupleI8Variant>>,
            AltI8Variant,
            list<TupleI8Variant, allocator<TupleI8Variant>>,
            __base<UnionAvailable<UnionI8VariantU8, 0>>,
            UnionAvailable<UnionI8VariantU8, 0>,
            UnionI8VariantU8,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_1_move_4(
        p0: *mut GenericConstructClosureI8U16,
        p1: *mut __base<UnionAvailable<UnionI8VariantU16, 0>>,
    ) {
        Self::__dispatch::<
            GenericConstructClosureI8U16,
            UnionAvailable<UnionI8VariantU16, 0>,
            list<TupleI8Variant, allocator<TupleI8Variant>>,
            AltI8Variant,
            list<TupleI8Variant, allocator<TupleI8Variant>>,
            __base<UnionAvailable<UnionI8VariantU16, 0>>,
            UnionAvailable<UnionI8VariantU16, 0>,
            UnionI8VariantU16,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_1_move_5(
        p0: *mut GenericConstructClosureRegexpDFAEdgeVector,
        p1: *mut __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
    ) {
        Self::__dispatch_generic_construct_closure_2::<
            TraitsASTNode,
            MoveConstructorASTNode,
            UnionAvailable<UnionRegexpDFAEdge, 0, monostate>,
            vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>,
            vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>,
            UnionAvailable<UnionRegexpDFAEdge, 0, monostate>,
            UnionRegexpDFAEdge,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_1_move_6(
        p0: *mut GenericConstructClosureUsize,
        p1: *mut __base<UnionMonostateAvailable>,
    ) {
        Self::__dispatch_generic_construct_closure::<
            TraitsF64,
            __move_constructor<TraitsF64, UnionMonostateAvailable>,
            UnionMonostateAvailable,
            usize,
            __alt<1, usize>,
            usize,
            __base<UnionMonostateAvailable>,
            UnionMonostateAvailable,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_1_move_7(
        p0: *mut GenericConstructClosureTupleVariant,
        p1: *mut __base<UnionElementOfImplCorpusTypeList>,
    ) {
        Self::__dispatch::<
            GenericConstructClosureTupleVariant,
            UnionElementOfImplCorpusTypeList,
            TupleList<
                list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
            >,
            AltTuple,
            TupleList<
                list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
            >,
            __base<UnionElementOfImplCorpusTypeList>,
            UnionElementOfImplCorpusTypeList,
            UnionTupleVariant,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_1_move_8(
        p0: *mut GenericConstructClosureTupleList,
        p1: *mut __base<UnionTupleList>,
    ) {
        Self::__dispatch::<
            GenericConstructClosureTupleList,
            UnionTupleList,
            TupleVariant,
            __alt<1, TupleVariant>,
            TupleVariant,
            __base<UnionTupleList>,
            UnionTupleList,
            (),
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_1_move_9(
        p0: *mut GenericConstructClosureStructType,
        p1: *mut __base<UnionFunctionType>,
    ) {
        Self::__dispatch_generic_construct_closure_2::<
            __traits_3<FunctionType, StructType, ArrayType>,
            MoveConstructorArrayType,
            UnionFunctionType,
            _,
            StructType,
            UnionFunctionType,
            _,
        >(Ptr::new(p0), Ptr::new(p1))
    }
}

impl __base_dispatcher_2<2> {
    pub unsafe fn __dispatch_plain_generic_assign_closure_2(
        p0: *mut GenericAssignClosureMonostateCopyAssignment,
        p1: *mut __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
        p2: *const __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
    ) {
        Self::__dispatch::<
            monostate,
            vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>,
            vector<ASTNode, allocator<ASTNode>>,
            Ptr<__copy_assignment<TraitsASTNode, CopyConstructorASTNode>>,
            UnionAvailable<UnionRegexpDFAEdge, 0, monostate>,
            vector<ASTNode, allocator<ASTNode>>,
            Ptr<vector<ASTNode, allocator<ASTNode>>>,
            Ptr<UnionRegexpDFAEdge>,
            Ptr<__base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>>,
            Ptr<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
            Ptr<UnionRegexpDFAEdge>,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    pub unsafe fn __dispatch_plain_generic_assign_closure_2_move(
        p0: *mut GenericAssignClosureMonostateMoveAssignment,
        p1: *mut __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
        p2: *mut __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
    ) {
        Self::__dispatch::<
            monostate,
            vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>,
            vector<ASTNode, allocator<ASTNode>>,
            __move_assignment<TraitsASTNode, CopyConstructorASTNode>,
            UnionAvailable<UnionRegexpDFAEdge, 0, monostate>,
            vector<ASTNode, allocator<ASTNode>>,
            vector<ASTNode, allocator<ASTNode>>,
            Ptr<UnionRegexpDFAEdge>,
            __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
            UnionAvailable<UnionRegexpDFAEdge, 0, monostate>,
            UnionRegexpDFAEdge,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    pub unsafe fn __dispatch_plain_generic_assign_closure_2_move_2(
        p0: *mut GenericAssignClosureFunctionType,
        p1: *mut __base<UnionFunctionType>,
        p2: *mut __base<UnionFunctionType>,
    ) {
        Self::__dispatch::<
            FunctionType,
            StructType,
            ArrayType,
            MoveAssignmentArrayType,
            UnionFunctionType,
            ArrayType,
            ArrayType,
            Ptr<UnionAvailable_3<2, ArrayType, 3>>,
            __base<UnionFunctionType>,
            UnionFunctionType,
            UnionAvailable_3<2, ArrayType, 3>,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }
}

impl __base_dispatcher<2> {
    pub unsafe fn __dispatch_plain_2_ref(p0: *mut DestroyClosureCopyableAny, p1: *mut __base<UnionCopyableAny0>) {
        Self::__dispatch::<
            DestroyClosureCopyableAny,
            UnionCopyableAny0,
            CopyableAny,
            Ptr<__alt<2, CopyableAny>>,
            (),
            Ptr<__base<UnionCopyableAny0>>,
            Ptr<UnionCopyableAny0>,
            (),
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_2_ref_2(
        p0: *mut DestroyClosure<TraitsString>,
        p1: *mut __base<UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>,
    ) {
        Self::__dispatch::<
            DestroyClosure<TraitsString>,
            UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>,
            TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
            Ptr<AltString>,
            (),
            Ptr<__base<UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>>,
            Ptr<UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>,
            Ptr<UnionCopyableAnyList>,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_2_ref_3(
        p0: *mut DestroyClosure<TraitsI8U8>,
        p1: *mut __base<UnionAvailable<UnionI8VariantU8, 0>>,
    ) {
        Self::__dispatch::<
            DestroyClosure<TraitsI8U8>,
            UnionAvailable<UnionI8VariantU8, 0>,
            list<TupleI8, allocator<TupleI8>>,
            Ptr<AltI8Tuple>,
            (),
            Ptr<__base<UnionAvailable<UnionI8VariantU8, 0>>>,
            Ptr<UnionAvailable<UnionI8VariantU8, 0>>,
            Ptr<UnionI8VariantU8>,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_2_ref_4(
        p0: *mut DestroyClosure<TraitsI8U16>,
        p1: *mut __base<UnionAvailable<UnionI8VariantU16, 0>>,
    ) {
        Self::__dispatch::<
            DestroyClosure<TraitsI8U16>,
            UnionAvailable<UnionI8VariantU16, 0>,
            list<TupleI8, allocator<TupleI8>>,
            Ptr<AltI8Tuple>,
            (),
            Ptr<__base<UnionAvailable<UnionI8VariantU16, 0>>>,
            Ptr<UnionAvailable<UnionI8VariantU16, 0>>,
            Ptr<UnionI8VariantU16>,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_2_ref_5(
        p0: *mut DestroyClosure<TraitsASTNode>,
        p1: *mut __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
    ) {
        Self::__dispatch::<
            DestroyClosure<TraitsASTNode>,
            UnionAvailable<UnionRegexpDFAEdge, 0, monostate>,
            vector<ASTNode, allocator<ASTNode>>,
            Ptr<AltASTNode>,
            (),
            Ptr<__base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>>,
            Ptr<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
            Ptr<UnionRegexpDFAEdge>,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_2_ref_6(
        p0: *mut DestroyClosure<TraitsF64>,
        p1: *mut __base<UnionMonostateAvailable>,
    ) {
        Self::__dispatch_base_ref::<TraitsF64, UnionMonostateAvailable>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_2_ref_7(
        p0: *mut DestroyClosure<TraitsElementOfImplCorpusTypeVariant>,
        p1: *mut __base<UnionElementOfImplCorpusTypeList>,
    ) {
        Self::__dispatch_base_ref::<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn __dispatch_plain_2_ref_8(
        p0: *mut DestroyClosure<__traits_3<FunctionType, StructType, ArrayType>>,
        p1: *mut __base<UnionFunctionType>,
    ) {
        Self::__dispatch_base_ref::<__traits_3<FunctionType, StructType, ArrayType>, UnionFunctionType>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn __dispatch_plain_2(
        p0: *mut GenericConstructClosureCopyableAnyCopyConstructor,
        p1: *const __base<UnionCopyableAny0>,
    ) {
        Self::__dispatch::<
            GenericConstructClosureCopyableAnyCopyConstructor,
            UnionCopyableAny0,
            CopyableAny,
            Ptr<__alt<2, CopyableAny>>,
            Ptr<CopyableAny>,
            Ptr<__base<UnionCopyableAny0>>,
            Ptr<UnionCopyableAny0>,
            (),
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_2_2(
        p0: *mut GenericConstructClosureCopyableAnyList,
        p1: *const __base<UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>,
    ) {
        Self::__dispatch_generic_construct_closure_2::<
            TraitsString,
            Ptr<CopyConstructorStringTuple>,
            UnionCopyableAnyList,
            CopyableAny,
            _,
            Ptr<TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>>,
            Ptr<UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>,
            Ptr<UnionCopyableAnyList>,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_2_3(
        p0: *mut GenericConstructClosureU8,
        p1: *const __base<UnionAvailable<UnionI8VariantU8, 0>>,
    ) {
        Self::__dispatch_generic_construct_closure_2::<
            TraitsI8U8,
            Ptr<__copy_constructor<TraitsI8U8, UnionAvailable<UnionI8VariantU8, 0>>>,
            UnionI8VariantU8,
            ElementOfImplCorpusType,
            _,
            Ptr<list<TupleI8, allocator<TupleI8>>>,
            Ptr<UnionAvailable<UnionI8VariantU8, 0>>,
            Ptr<UnionI8VariantU8>,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_2_4(
        p0: *mut GenericConstructClosureU16,
        p1: *const __base<UnionAvailable<UnionI8VariantU16, 0>>,
    ) {
        Self::__dispatch_generic_construct_closure_2::<
            TraitsI8U16,
            Ptr<__copy_constructor<TraitsI8U16, UnionAvailable<UnionI8VariantU16, 0>>>,
            UnionI8VariantU16,
            ElementOfImplCorpusType,
            _,
            Ptr<list<TupleI8, allocator<TupleI8>>>,
            Ptr<UnionAvailable<UnionI8VariantU16, 0>>,
            Ptr<UnionI8VariantU16>,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_2_5(
        p0: *mut GenericConstructClosureRegexpDFAEdge,
        p1: *const __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
    ) {
        Self::__dispatch::<
            GenericConstructClosureRegexpDFAEdge,
            UnionAvailable<UnionRegexpDFAEdge, 0, monostate>,
            vector<ASTNode, allocator<ASTNode>>,
            Ptr<AltASTNode>,
            Ptr<vector<ASTNode, allocator<ASTNode>>>,
            Ptr<__base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>>,
            Ptr<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
            Ptr<UnionRegexpDFAEdge>,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_2_6(
        p0: *mut GenericConstructClosureString,
        p1: *const __base<UnionMonostateAvailable>,
    ) {
        Self::__dispatch_generic_construct_closure::<
            TraitsF64,
            Ptr<__copy_constructor<TraitsF64, UnionMonostateAvailable>>,
            UnionMonostateAvailable,
            f64,
            Ptr<__alt<2, f64>>,
            Ptr<f64>,
            Ptr<__base<UnionMonostateAvailable>>,
            Ptr<UnionMonostateAvailable>,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_2_7(
        p0: *mut GenericConstructClosureElementOfImplCorpusTypeTuple,
        p1: *const __base<UnionElementOfImplCorpusTypeList>,
    ) {
        Self::__dispatch::<
            GenericConstructClosureElementOfImplCorpusTypeTuple,
            UnionElementOfImplCorpusTypeList,
            TupleElementOfImplCorpusTypeTuple,
            Ptr<__alt<2, TupleElementOfImplCorpusTypeTuple>>,
            Ptr<TupleElementOfImplCorpusTypeTuple>,
            Ptr<__base<UnionElementOfImplCorpusTypeList>>,
            Ptr<UnionElementOfImplCorpusTypeList>,
            Ptr<UnionAvailable_3<2, TupleElementOfImplCorpusTypeTuple, 3>>,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_2_8(
        p0: *mut GenericConstructClosureFunctionType,
        p1: *const __base<UnionFunctionType>,
    ) {
        Self::__dispatch::<
            GenericConstructClosureFunctionType,
            UnionFunctionType,
            ArrayType,
            Ptr<__alt<2, ArrayType>>,
            Ptr<ArrayType>,
            Ptr<__base<UnionFunctionType>>,
            Ptr<UnionFunctionType>,
            Ptr<UnionAvailable_3<2, ArrayType, 3>>,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_2_move(
        p0: *mut GenericConstructClosureCopyableAnyMoveConstructor,
        p1: *mut __base<UnionCopyableAny0>,
    ) {
        Self::__dispatch::<
            GenericConstructClosureCopyableAnyMoveConstructor,
            UnionCopyableAny0,
            CopyableAny,
            __alt<2, CopyableAny>,
            CopyableAny,
            __base<UnionCopyableAny0>,
            UnionCopyableAny0,
            (),
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_2_move_2(
        p0: *mut GenericConstructClosureCopyableAnyTuple,
        p1: *mut __base<UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>,
    ) {
        Self::__dispatch_generic_construct_closure_2::<
            TraitsString,
            MoveConstructorStringTuple,
            UnionCopyableAnyList,
            CopyableAny,
            _,
            TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
            UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>,
            UnionCopyableAnyList,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_2_move_3(
        p0: *mut GenericConstructClosureI8U8,
        p1: *mut __base<UnionAvailable<UnionI8VariantU8, 0>>,
    ) {
        Self::__dispatch_generic_construct_closure_2::<
            TraitsI8U8,
            __move_constructor<TraitsI8U8, UnionAvailable<UnionI8VariantU8, 0>>,
            UnionI8VariantU8,
            ElementOfImplCorpusType,
            _,
            list<TupleI8, allocator<TupleI8>>,
            UnionAvailable<UnionI8VariantU8, 0>,
            UnionI8VariantU8,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_2_move_4(
        p0: *mut GenericConstructClosureI8U16,
        p1: *mut __base<UnionAvailable<UnionI8VariantU16, 0>>,
    ) {
        Self::__dispatch_generic_construct_closure_2::<
            TraitsI8U16,
            __move_constructor<TraitsI8U16, UnionAvailable<UnionI8VariantU16, 0>>,
            UnionI8VariantU16,
            ElementOfImplCorpusType,
            _,
            list<TupleI8, allocator<TupleI8>>,
            UnionAvailable<UnionI8VariantU16, 0>,
            UnionI8VariantU16,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_2_move_5(
        p0: *mut GenericConstructClosureRegexpDFAEdgeVector,
        p1: *mut __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
    ) {
        Self::__dispatch::<
            GenericConstructClosureRegexpDFAEdgeVector,
            UnionAvailable<UnionRegexpDFAEdge, 0, monostate>,
            vector<ASTNode, allocator<ASTNode>>,
            AltASTNode,
            vector<ASTNode, allocator<ASTNode>>,
            __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
            UnionAvailable<UnionRegexpDFAEdge, 0, monostate>,
            UnionRegexpDFAEdge,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_2_move_6(
        p0: *mut GenericConstructClosureUsize,
        p1: *mut __base<UnionMonostateAvailable>,
    ) {
        Self::__dispatch_generic_construct_closure::<
            TraitsF64,
            __move_constructor<TraitsF64, UnionMonostateAvailable>,
            UnionMonostateAvailable,
            f64,
            __alt<2, f64>,
            f64,
            __base<UnionMonostateAvailable>,
            UnionMonostateAvailable,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_2_move_7(
        p0: *mut GenericConstructClosureTupleVariant,
        p1: *mut __base<UnionElementOfImplCorpusTypeList>,
    ) {
        Self::__dispatch::<
            GenericConstructClosureTupleVariant,
            UnionElementOfImplCorpusTypeList,
            TupleElementOfImplCorpusTypeTuple,
            __alt<2, TupleElementOfImplCorpusTypeTuple>,
            TupleElementOfImplCorpusTypeTuple,
            __base<UnionElementOfImplCorpusTypeList>,
            UnionElementOfImplCorpusTypeList,
            UnionAvailable_3<2, TupleElementOfImplCorpusTypeTuple, 3>,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_2_move_8(
        p0: *mut GenericConstructClosureStructType,
        p1: *mut __base<UnionFunctionType>,
    ) {
        Self::__dispatch::<
            GenericConstructClosureStructType,
            UnionFunctionType,
            ArrayType,
            __alt<2, ArrayType>,
            ArrayType,
            __base<UnionFunctionType>,
            UnionFunctionType,
            UnionAvailable_3<2, ArrayType, 3>,
        >(Ptr::new(p0), Ptr::new(p1))
    }
}

impl __base_dispatcher<3> {
    pub unsafe fn __dispatch_plain_3_ref(p0: *mut DestroyClosureCopyableAny, p1: *mut __base<UnionCopyableAny0>) {
        Self::__dispatch::<
            DestroyClosureCopyableAny,
            UnionCopyableAny0,
            CopyableAny,
            Ptr<__alt<3, CopyableAny>>,
            (),
            Ptr<__base<UnionCopyableAny0>>,
            Ptr<UnionCopyableAny0>,
            (),
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_3_ref_2(
        p0: *mut DestroyClosure<TraitsI8U8>,
        p1: *mut __base<UnionAvailable<UnionI8VariantU8, 0>>,
    ) {
        Self::__dispatch::<
            DestroyClosure<TraitsI8U8>,
            UnionAvailable<UnionI8VariantU8, 0>,
            vector<u8, allocator<u8>>,
            Ptr<AltU8>,
            (),
            Ptr<__base<UnionAvailable<UnionI8VariantU8, 0>>>,
            Ptr<UnionAvailable<UnionI8VariantU8, 0>>,
            (),
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_3_ref_3(
        p0: *mut DestroyClosure<TraitsI8U16>,
        p1: *mut __base<UnionAvailable<UnionI8VariantU16, 0>>,
    ) {
        Self::__dispatch::<
            DestroyClosure<TraitsI8U16>,
            UnionAvailable<UnionI8VariantU16, 0>,
            vector<u16, allocator<u16>>,
            Ptr<AltU16>,
            (),
            Ptr<__base<UnionAvailable<UnionI8VariantU16, 0>>>,
            Ptr<UnionAvailable<UnionI8VariantU16, 0>>,
            (),
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_3_ref_4(
        p0: *mut DestroyClosure<TraitsF64>,
        p1: *mut __base<UnionMonostateAvailable>,
    ) {
        Self::__dispatch::<
            DestroyClosure<TraitsF64>,
            UnionMonostateAvailable,
            string,
            Ptr<__alt<3, string>>,
            (),
            Ptr<__base<UnionMonostateAvailable>>,
            Ptr<UnionMonostateAvailable>,
            Ptr<UnionStringBasicString>,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_3(
        p0: *mut GenericConstructClosureCopyableAnyCopyConstructor,
        p1: *const __base<UnionCopyableAny0>,
    ) {
        Self::__dispatch::<
            GenericConstructClosureCopyableAnyCopyConstructor,
            UnionCopyableAny0,
            CopyableAny,
            Ptr<__alt<3, CopyableAny>>,
            Ptr<CopyableAny>,
            Ptr<__base<UnionCopyableAny0>>,
            Ptr<UnionCopyableAny0>,
            (),
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_3_2(
        p0: *mut GenericConstructClosureU8,
        p1: *const __base<UnionAvailable<UnionI8VariantU8, 0>>,
    ) {
        Self::__dispatch::<
            GenericConstructClosureU8,
            UnionAvailable<UnionI8VariantU8, 0>,
            vector<u8, allocator<u8>>,
            Ptr<AltU8>,
            Ptr<vector<u8, allocator<u8>>>,
            Ptr<__base<UnionAvailable<UnionI8VariantU8, 0>>>,
            Ptr<UnionAvailable<UnionI8VariantU8, 0>>,
            (),
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_3_3(
        p0: *mut GenericConstructClosureU16,
        p1: *const __base<UnionAvailable<UnionI8VariantU16, 0>>,
    ) {
        Self::__dispatch::<
            GenericConstructClosureU16,
            UnionAvailable<UnionI8VariantU16, 0>,
            vector<u16, allocator<u16>>,
            Ptr<AltU16>,
            Ptr<vector<u16, allocator<u16>>>,
            Ptr<__base<UnionAvailable<UnionI8VariantU16, 0>>>,
            Ptr<UnionAvailable<UnionI8VariantU16, 0>>,
            (),
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_3_4(
        p0: *mut GenericConstructClosureString,
        p1: *const __base<UnionMonostateAvailable>,
    ) {
        Self::__dispatch::<
            GenericConstructClosureString,
            UnionMonostateAvailable,
            string,
            Ptr<__alt<3, string>>,
            Ptr<string>,
            Ptr<__base<UnionMonostateAvailable>>,
            Ptr<UnionMonostateAvailable>,
            Ptr<UnionStringBasicString>,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_3_move(
        p0: *mut GenericConstructClosureCopyableAnyMoveConstructor,
        p1: *mut __base<UnionCopyableAny0>,
    ) {
        Self::__dispatch::<
            GenericConstructClosureCopyableAnyMoveConstructor,
            UnionCopyableAny0,
            CopyableAny,
            __alt<3, CopyableAny>,
            CopyableAny,
            __base<UnionCopyableAny0>,
            UnionCopyableAny0,
            (),
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_3_move_2(
        p0: *mut GenericConstructClosureI8U8,
        p1: *mut __base<UnionAvailable<UnionI8VariantU8, 0>>,
    ) {
        Self::__dispatch::<
            GenericConstructClosureI8U8,
            UnionAvailable<UnionI8VariantU8, 0>,
            vector<u8, allocator<u8>>,
            AltU8,
            vector<u8, allocator<u8>>,
            __base<UnionAvailable<UnionI8VariantU8, 0>>,
            UnionAvailable<UnionI8VariantU8, 0>,
            (),
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_3_move_3(
        p0: *mut GenericConstructClosureI8U16,
        p1: *mut __base<UnionAvailable<UnionI8VariantU16, 0>>,
    ) {
        Self::__dispatch::<
            GenericConstructClosureI8U16,
            UnionAvailable<UnionI8VariantU16, 0>,
            vector<u16, allocator<u16>>,
            AltU16,
            vector<u16, allocator<u16>>,
            __base<UnionAvailable<UnionI8VariantU16, 0>>,
            UnionAvailable<UnionI8VariantU16, 0>,
            (),
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_3_move_4(
        p0: *mut GenericConstructClosureUsize,
        p1: *mut __base<UnionMonostateAvailable>,
    ) {
        Self::__dispatch::<
            GenericConstructClosureUsize,
            UnionMonostateAvailable,
            string,
            __alt<3, string>,
            string,
            __base<UnionMonostateAvailable>,
            UnionMonostateAvailable,
            UnionStringBasicString,
        >(Ptr::new(p0), Ptr::new(p1))
    }
}

impl __base_dispatcher<4> {
    pub unsafe fn __dispatch_plain_4_ref(p0: *mut DestroyClosure<TraitsF64>, p1: *mut __base<UnionMonostateAvailable>) {
        Self::__dispatch::<
            DestroyClosure<TraitsF64>,
            UnionMonostateAvailable,
            vector<IRObject, allocator<IRObject>>,
            Ptr<AltIRObject>,
            (),
            Ptr<__base<UnionMonostateAvailable>>,
            Ptr<UnionStringBasicString>,
            (),
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_4(
        p0: *mut GenericConstructClosureString,
        p1: *const __base<UnionMonostateAvailable>,
    ) {
        Self::__dispatch::<
            GenericConstructClosureString,
            UnionMonostateAvailable,
            vector<IRObject, allocator<IRObject>>,
            Ptr<AltIRObject>,
            Ptr<vector<IRObject, allocator<IRObject>>>,
            Ptr<__base<UnionMonostateAvailable>>,
            Ptr<UnionStringBasicString>,
            (),
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_4_move(
        p0: *mut GenericConstructClosureUsize,
        p1: *mut __base<UnionMonostateAvailable>,
    ) {
        Self::__dispatch::<
            GenericConstructClosureUsize,
            UnionMonostateAvailable,
            vector<IRObject, allocator<IRObject>>,
            AltIRObject,
            vector<IRObject, allocator<IRObject>>,
            __base<UnionMonostateAvailable>,
            UnionStringBasicString,
            (),
        >(Ptr::new(p0), Ptr::new(p1))
    }
}

impl VisitationBase {
    #[inline]
    pub unsafe fn __visit_alt_at_copyable_any_copy_constructor(
        __index: usize,
        __visitor: Ptr<GenericConstructClosureCopyableAnyCopyConstructor>,
        __vs: Ptr<CopyConstructorCopyableAny>,
    ) {
        rt::known(*VISIT_ALT_AT_FDIAGONAL_COPYABLE_ANY_COPY_CONSTRUCTOR.p().index(__index))(
            __visitor.raw(),
            __base::<UnionCopyableAny0>::__as_base(&*__vs).raw(),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_copyable_any_copy_constructor_2(
        __index: usize,
        __visitor: Ptr<GenericConstructClosureCopyableAnyList>,
        __vs: Ptr<CopyConstructorStringTuple>,
    ) {
        rt::known(*VISIT_ALT_AT_FDIAGONAL_COPYABLE_ANY_COPY_CONSTRUCTOR_2.p().index(__index))(
            __visitor.raw(),
            __base::<UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>::__as_base(&*__vs).raw(),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_element_of_impl_corpus_type_copy_constructor(
        __index: usize,
        __visitor: Ptr<GenericConstructClosureU8>,
        __vs: Ptr<__copy_constructor<TraitsI8U8, UnionAvailable<UnionI8VariantU8, 0>>>,
    ) {
        rt::known(*VISIT_ALT_AT_FDIAGONAL_ELEMENT_OF_IMPL_CORPUS_TYPE_COPY_CONSTRUCTOR.p().index(__index))(
            __visitor.raw(),
            __base::<UnionAvailable<UnionI8VariantU8, 0>>::__as_base(&*__vs).raw(),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_element_of_impl_corpus_type_copy_constructor_2(
        __index: usize,
        __visitor: Ptr<GenericConstructClosureU16>,
        __vs: Ptr<__copy_constructor<TraitsI8U16, UnionAvailable<UnionI8VariantU16, 0>>>,
    ) {
        rt::known(*VISIT_ALT_AT_FDIAGONAL_ELEMENT_OF_IMPL_CORPUS_TYPE_COPY_CONSTRUCTOR_2.p().index(__index))(
            __visitor.raw(),
            __base::<UnionAvailable<UnionI8VariantU16, 0>>::__as_base(&*__vs).raw(),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_monostate_copy_constructor(
        __index: usize,
        __visitor: Ptr<GenericConstructClosureRegexpDFAEdge>,
        __vs: Ptr<CopyConstructorASTNode>,
    ) {
        rt::known(*VISIT_ALT_AT_FDIAGONAL_MONOSTATE_COPY_CONSTRUCTOR.p().index(__index))(
            __visitor.raw(),
            __base::<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>::__as_base(&*__vs).raw(),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_monostate_copy_constructor_2(
        __index: usize,
        __visitor: Ptr<GenericConstructClosureString>,
        __vs: Ptr<__copy_constructor<TraitsF64, UnionMonostateAvailable>>,
    ) {
        rt::known(*VISIT_ALT_AT_FDIAGONAL_MONOSTATE_COPY_CONSTRUCTOR_2.p().index(__index))(
            __visitor.raw(),
            __vs.__as_base().raw(),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_variant(
        __index: usize,
        __visitor: Ptr<GenericConstructClosureElementOfImplCorpusTypeTuple>,
        __vs: Ptr<__copy_constructor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>>,
    ) {
        rt::known(*VISIT_ALT_AT_FDIAGONAL_VARIANT.p().index(__index))(__visitor.raw(), __vs.__as_base().raw());
    }

    #[inline]
    pub unsafe fn __visit_alt_at_variant_2(
        __index: usize,
        __visitor: Ptr<GenericConstructClosureElementOfImplCorpusType>,
        __vs: Ptr<__copy_constructor<__traits_2<TupleVariant, TupleVariant>, UnionTupleList>>,
    ) {
        rt::known(*VISIT_ALT_AT_FDIAGONAL_VARIANT_2.p().index(__index))(
            __visitor.raw(),
            __base::<UnionTupleList>::__as_base(&*__vs).raw(),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_function_type_copy_constructor(
        __index: usize,
        __visitor: Ptr<GenericConstructClosureFunctionType>,
        __vs: Ptr<CopyConstructorArrayType>,
    ) {
        rt::known(*VISIT_ALT_AT_FDIAGONAL_FUNCTION_TYPE_COPY_CONSTRUCTOR.p().index(__index))(
            __visitor.raw(),
            __base::<UnionFunctionType>::__as_base(&*__vs).raw(),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_copyable_any_move_constructor(
        __index: usize,
        __visitor: Ptr<GenericConstructClosureCopyableAnyMoveConstructor>,
        __vs: Ptr<MoveConstructorCopyableAny>,
    ) {
        rt::known(*VISIT_ALT_AT_FDIAGONAL_COPYABLE_ANY_MOVE_CONSTRUCTOR.p().index(__index))(
            __visitor.raw(),
            __base::<UnionCopyableAny0>::__as_base_move(&*__vs).raw(),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_copyable_any_move_constructor_2(
        __index: usize,
        __visitor: Ptr<GenericConstructClosureCopyableAnyTuple>,
        __vs: Ptr<MoveConstructorStringTuple>,
    ) {
        rt::known(*VISIT_ALT_AT_FDIAGONAL_COPYABLE_ANY_MOVE_CONSTRUCTOR_2.p().index(__index))(
            __visitor.raw(),
            __base::<UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>::__as_base_move(&*__vs).raw(),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_element_of_impl_corpus_type_move_constructor(
        __index: usize,
        __visitor: Ptr<GenericConstructClosureI8U8>,
        __vs: Ptr<__move_constructor<TraitsI8U8, UnionAvailable<UnionI8VariantU8, 0>>>,
    ) {
        rt::known(*VISIT_ALT_AT_FDIAGONAL_ELEMENT_OF_IMPL_CORPUS_TYPE_MOVE_CONSTRUCTOR.p().index(__index))(
            __visitor.raw(),
            __base::<UnionAvailable<UnionI8VariantU8, 0>>::__as_base_move(&*__vs).raw(),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_element_of_impl_corpus_type_move_constructor_2(
        __index: usize,
        __visitor: Ptr<GenericConstructClosureI8U16>,
        __vs: Ptr<__move_constructor<TraitsI8U16, UnionAvailable<UnionI8VariantU16, 0>>>,
    ) {
        rt::known(*VISIT_ALT_AT_FDIAGONAL_ELEMENT_OF_IMPL_CORPUS_TYPE_MOVE_CONSTRUCTOR_2.p().index(__index))(
            __visitor.raw(),
            __base::<UnionAvailable<UnionI8VariantU16, 0>>::__as_base_move(&*__vs).raw(),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_monostate_move_constructor(
        __index: usize,
        __visitor: Ptr<GenericConstructClosureRegexpDFAEdgeVector>,
        __vs: Ptr<MoveConstructorASTNode>,
    ) {
        rt::known(*VISIT_ALT_AT_FDIAGONAL_MONOSTATE_MOVE_CONSTRUCTOR.p().index(__index))(
            __visitor.raw(),
            __base::<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>::__as_base_move(&*__vs).raw(),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_monostate_move_constructor_2(
        __index: usize,
        __visitor: Ptr<GenericConstructClosureUsize>,
        __vs: Ptr<__move_constructor<TraitsF64, UnionMonostateAvailable>>,
    ) {
        rt::known(*VISIT_ALT_AT_FDIAGONAL_MONOSTATE_MOVE_CONSTRUCTOR_2.p().index(__index))(
            __visitor.raw(),
            __vs.__as_base_move().raw(),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_tuple(
        __index: usize,
        __visitor: Ptr<GenericConstructClosureTupleVariant>,
        __vs: Ptr<__move_constructor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>>,
    ) {
        rt::known(*VISIT_ALT_AT_FDIAGONAL_TUPLE.p().index(__index))(__visitor.raw(), __vs.__as_base_move().raw());
    }

    #[inline]
    pub unsafe fn __visit_alt_at_tuple_2(
        __index: usize,
        __visitor: Ptr<GenericConstructClosureTupleList>,
        __vs: Ptr<__move_constructor<__traits_2<TupleVariant, TupleVariant>, UnionTupleList>>,
    ) {
        rt::known(*VISIT_ALT_AT_FDIAGONAL_TUPLE_2.p().index(__index))(
            __visitor.raw(),
            __base::<UnionTupleList>::__as_base_move(&*__vs).raw(),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_function_type_move_constructor(
        __index: usize,
        __visitor: Ptr<GenericConstructClosureStructType>,
        __vs: Ptr<MoveConstructorArrayType>,
    ) {
        rt::known(*VISIT_ALT_AT_FDIAGONAL_FUNCTION_TYPE_MOVE_CONSTRUCTOR.p().index(__index))(
            __visitor.raw(),
            __base::<UnionFunctionType>::__as_base_move(&*__vs).raw(),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_monostate_assignment_copy_assignment(
        __index: usize,
        __visitor: Ptr<GenericAssignClosureMonostateCopyAssignment>,
        __vs: Ptr<__assignment<TraitsASTNode, CopyConstructorASTNode>>,
        __vs_2: Ptr<__copy_assignment<TraitsASTNode, CopyConstructorASTNode>>,
    ) {
        rt::known(*VISIT_ALT_AT_FDIAGONAL_MONOSTATE_ASSIGNMENT_COPY_ASSIGNMENT.p().index(__index))(
            __visitor.raw(),
            __base::<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>::__as_base_mut(&*__vs).raw(),
            __base::<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>::__as_base(&*__vs_2).raw(),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_monostate_assignment_move_assignment(
        __index: usize,
        __visitor: Ptr<GenericAssignClosureMonostateMoveAssignment>,
        __vs: Ptr<__assignment<TraitsASTNode, CopyConstructorASTNode>>,
        __vs_2: Ptr<__move_assignment<TraitsASTNode, CopyConstructorASTNode>>,
    ) {
        rt::known(*VISIT_ALT_AT_FDIAGONAL_MONOSTATE_ASSIGNMENT_MOVE_ASSIGNMENT.p().index(__index))(
            __visitor.raw(),
            __base::<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>::__as_base_mut(&*__vs).raw(),
            __base::<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>::__as_base_move(&*__vs_2).raw(),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_function_type_assignment(
        __index: usize,
        __visitor: Ptr<GenericAssignClosureFunctionType>,
        __vs: Ptr<AssignmentStructType>,
        __vs_2: Ptr<MoveAssignmentArrayType>,
    ) {
        rt::known(*VISIT_ALT_AT_FDIAGONAL_FUNCTION_TYPE_ASSIGNMENT.p().index(__index))(
            __visitor.raw(),
            __base::<UnionFunctionType>::__as_base_mut(&*__vs).raw(),
            __base::<UnionFunctionType>::__as_base_move(&*__vs_2).raw(),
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
        Some(__base_dispatcher::<0>::__dispatch_plain_0_move),
        Some(__base_dispatcher::<1>::__dispatch_plain_1_move),
        Some(__base_dispatcher::<2>::__dispatch_plain_2_move),
        Some(__base_dispatcher::<3>::__dispatch_plain_3_move),
    ],
});

pub static VISIT_ALT_AT_FDIAGONAL_FUNCTION_TYPE_MOVE_CONSTRUCTOR: rt::Const<
    __farray<Option<unsafe fn(*mut GenericConstructClosureStructType, *mut __base<UnionFunctionType>)>, 3>,
> = rt::Const::new(__farray::<
    Option<unsafe fn(*mut GenericConstructClosureStructType, *mut __base<UnionFunctionType>)>,
    3,
> {
    __buf: [
        Some(__base_dispatcher::<0>::__dispatch_plain_0_move_9),
        Some(__base_dispatcher::<1>::__dispatch_plain_1_move_9),
        Some(__base_dispatcher::<2>::__dispatch_plain_2_move_8),
    ],
});

pub static VISIT_ALT_AT_FDIAGONAL_COPYABLE_ANY_COPY_CONSTRUCTOR_2: rt::Const<__farray_3_6> =
    rt::Const::new(__farray_3_6 {
        __buf: [
            Some(__base_dispatcher::<0>::__dispatch_plain_0_2),
            Some(__base_dispatcher::<1>::__dispatch_plain_1_2),
            Some(__base_dispatcher::<2>::__dispatch_plain_2_2),
        ],
    });

pub static VISIT_ALT_AT_FDIAGONAL_ELEMENT_OF_IMPL_CORPUS_TYPE_MOVE_CONSTRUCTOR_2: rt::Const<__farray_4_6> =
    rt::Const::new(__farray_4_6 {
        __buf: [
            Some(__base_dispatcher::<0>::__dispatch_plain_0_move_4),
            Some(__base_dispatcher::<1>::__dispatch_plain_1_move_4),
            Some(__base_dispatcher::<2>::__dispatch_plain_2_move_4),
            Some(__base_dispatcher::<3>::__dispatch_plain_3_move_3),
        ],
    });

pub static VISIT_ALT_AT_FDIAGONAL_ELEMENT_OF_IMPL_CORPUS_TYPE_COPY_CONSTRUCTOR: rt::Const<__farray_4_3> =
    rt::Const::new(__farray_4_3 {
        __buf: [
            Some(__base_dispatcher::<0>::__dispatch_plain_0_3),
            Some(__base_dispatcher::<1>::__dispatch_plain_1_3),
            Some(__base_dispatcher::<2>::__dispatch_plain_2_3),
            Some(__base_dispatcher::<3>::__dispatch_plain_3_2),
        ],
    });

pub static VISIT_ALT_AT_FDIAGONAL_ELEMENT_OF_IMPL_CORPUS_TYPE_MOVE_CONSTRUCTOR: rt::Const<__farray_4_5> =
    rt::Const::new(__farray_4_5 {
        __buf: [
            Some(__base_dispatcher::<0>::__dispatch_plain_0_move_3),
            Some(__base_dispatcher::<1>::__dispatch_plain_1_move_3),
            Some(__base_dispatcher::<2>::__dispatch_plain_2_move_3),
            Some(__base_dispatcher::<3>::__dispatch_plain_3_move_2),
        ],
    });

pub static VISIT_ALT_AT_FDIAGONAL_VARIANT_2: rt::Const<
    __farray<Option<unsafe fn(*mut GenericConstructClosureElementOfImplCorpusType, *const __base<UnionTupleList>)>, 2>,
> = rt::Const::new(__farray::<
    Option<unsafe fn(*mut GenericConstructClosureElementOfImplCorpusType, *const __base<UnionTupleList>)>,
    2,
> {
    __buf: [Some(__base_dispatcher::<0>::__dispatch_plain_0_8), Some(__base_dispatcher::<1>::__dispatch_plain_1_8)],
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
        Some(__base_dispatcher::<0>::__dispatch_plain_0_move_7),
        Some(__base_dispatcher::<1>::__dispatch_plain_1_move_7),
        Some(__base_dispatcher::<2>::__dispatch_plain_2_move_7),
    ],
});

pub static VISIT_ALT_AT_FDIAGONAL_ELEMENT_OF_IMPL_CORPUS_TYPE_COPY_CONSTRUCTOR_2: rt::Const<__farray_4_4> =
    rt::Const::new(__farray_4_4 {
        __buf: [
            Some(__base_dispatcher::<0>::__dispatch_plain_0_4),
            Some(__base_dispatcher::<1>::__dispatch_plain_1_4),
            Some(__base_dispatcher::<2>::__dispatch_plain_2_4),
            Some(__base_dispatcher::<3>::__dispatch_plain_3_3),
        ],
    });

pub static VISIT_ALT_AT_FDIAGONAL_MONOSTATE_COPY_CONSTRUCTOR_2: rt::Const<
    __farray<Option<unsafe fn(*mut GenericConstructClosureString, *const __base<UnionMonostateAvailable>)>, 5>,
> = rt::Const::new(__farray::<
    Option<unsafe fn(*mut GenericConstructClosureString, *const __base<UnionMonostateAvailable>)>,
    5,
> {
    __buf: [
        Some(__base_dispatcher::<0>::__dispatch_plain_0_6),
        Some(__base_dispatcher::<1>::__dispatch_plain_1_6),
        Some(__base_dispatcher::<2>::__dispatch_plain_2_6),
        Some(__base_dispatcher::<3>::__dispatch_plain_3_4),
        Some(__base_dispatcher::<4>::__dispatch_plain_4),
    ],
});

pub static VISIT_ALT_AT_FDIAGONAL_MONOSTATE_ASSIGNMENT_COPY_ASSIGNMENT: rt::Const<__farray_3_10> =
    rt::Const::new(__farray_3_10 {
        __buf: [
            Some(__base_dispatcher_2::<0>::__dispatch_plain_generic_assign_closure_0),
            Some(__base_dispatcher_2::<1>::__dispatch_plain_generic_assign_closure_1),
            Some(__base_dispatcher_2::<2>::__dispatch_plain_generic_assign_closure_2),
        ],
    });

pub static VISIT_ALT_AT_FDIAGONAL_FUNCTION_TYPE_COPY_CONSTRUCTOR: rt::Const<
    __farray<Option<unsafe fn(*mut GenericConstructClosureFunctionType, *const __base<UnionFunctionType>)>, 3>,
> = rt::Const::new(__farray::<
    Option<unsafe fn(*mut GenericConstructClosureFunctionType, *const __base<UnionFunctionType>)>,
    3,
> {
    __buf: [
        Some(__base_dispatcher::<0>::__dispatch_plain_0_9),
        Some(__base_dispatcher::<1>::__dispatch_plain_1_9),
        Some(__base_dispatcher::<2>::__dispatch_plain_2_8),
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
        Some(__base_dispatcher::<0>::__dispatch_plain_0),
        Some(__base_dispatcher::<1>::__dispatch_plain_1),
        Some(__base_dispatcher::<2>::__dispatch_plain_2),
        Some(__base_dispatcher::<3>::__dispatch_plain_3),
    ],
});

pub static VISIT_ALT_AT_FDIAGONAL_FUNCTION_TYPE_ASSIGNMENT: rt::Const<__farray_3_12> = rt::Const::new(__farray_3_12 {
    __buf: [
        Some(__base_dispatcher_2::<0>::__dispatch_plain_generic_assign_closure_0_move_2),
        Some(__base_dispatcher_2::<1>::__dispatch_plain_generic_assign_closure_1_move_2),
        Some(__base_dispatcher_2::<2>::__dispatch_plain_generic_assign_closure_2_move_2),
    ],
});

pub static VISIT_ALT_AT_FDIAGONAL_MONOSTATE_MOVE_CONSTRUCTOR_2: rt::Const<
    __farray<Option<unsafe fn(*mut GenericConstructClosureUsize, *mut __base<UnionMonostateAvailable>)>, 5>,
> = rt::Const::new(__farray::<
    Option<unsafe fn(*mut GenericConstructClosureUsize, *mut __base<UnionMonostateAvailable>)>,
    5,
> {
    __buf: [
        Some(__base_dispatcher::<0>::__dispatch_plain_0_move_6),
        Some(__base_dispatcher::<1>::__dispatch_plain_1_move_6),
        Some(__base_dispatcher::<2>::__dispatch_plain_2_move_6),
        Some(__base_dispatcher::<3>::__dispatch_plain_3_move_4),
        Some(__base_dispatcher::<4>::__dispatch_plain_4_move),
    ],
});

pub static VISIT_ALT_AT_FDIAGONAL_COPYABLE_ANY_MOVE_CONSTRUCTOR_2: rt::Const<__farray_3_8> =
    rt::Const::new(__farray_3_8 {
        __buf: [
            Some(__base_dispatcher::<0>::__dispatch_plain_0_move_2),
            Some(__base_dispatcher::<1>::__dispatch_plain_1_move_2),
            Some(__base_dispatcher::<2>::__dispatch_plain_2_move_2),
        ],
    });

pub static VISIT_ALT_AT_FDIAGONAL_MONOSTATE_MOVE_CONSTRUCTOR: rt::Const<__farray_3_9> = rt::Const::new(__farray_3_9 {
    __buf: [
        Some(__base_dispatcher::<0>::__dispatch_plain_0_move_5),
        Some(__base_dispatcher::<1>::__dispatch_plain_1_move_5),
        Some(__base_dispatcher::<2>::__dispatch_plain_2_move_5),
    ],
});

pub static VISIT_ALT_AT_FDIAGONAL_MONOSTATE_ASSIGNMENT_MOVE_ASSIGNMENT: rt::Const<__farray_3_11> =
    rt::Const::new(__farray_3_11 {
        __buf: [
            Some(__base_dispatcher_2::<0>::__dispatch_plain_generic_assign_closure_0_move),
            Some(__base_dispatcher_2::<1>::__dispatch_plain_generic_assign_closure_1_move),
            Some(__base_dispatcher_2::<2>::__dispatch_plain_generic_assign_closure_2_move),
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
        Some(__base_dispatcher::<0>::__dispatch_plain_0_7),
        Some(__base_dispatcher::<1>::__dispatch_plain_1_7),
        Some(__base_dispatcher::<2>::__dispatch_plain_2_7),
    ],
});

pub static VISIT_ALT_AT_FDIAGONAL_TUPLE_2: rt::Const<
    __farray<Option<unsafe fn(*mut GenericConstructClosureTupleList, *mut __base<UnionTupleList>)>, 2>,
> = rt::Const::new(__farray::<
    Option<unsafe fn(*mut GenericConstructClosureTupleList, *mut __base<UnionTupleList>)>,
    2,
> {
    __buf: [
        Some(__base_dispatcher::<0>::__dispatch_plain_0_move_8),
        Some(__base_dispatcher::<1>::__dispatch_plain_1_move_8),
    ],
});

pub static VISIT_ALT_AT_FDIAGONAL_MONOSTATE_COPY_CONSTRUCTOR: rt::Const<__farray_3_7> = rt::Const::new(__farray_3_7 {
    __buf: [
        Some(__base_dispatcher::<0>::__dispatch_plain_0_5),
        Some(__base_dispatcher::<1>::__dispatch_plain_1_5),
        Some(__base_dispatcher::<2>::__dispatch_plain_2_5),
    ],
});

impl VisitationBase {
    #[inline]
    pub unsafe fn __visit_alt_copyable_any(__visitor: Ptr<DestroyClosureCopyableAny>, __vs: Ptr<DtorCopyableAny>) {
        rt::known(*Self::__at::<4, __traits<CopyableAny, CopyableAny, CopyableAny, CopyableAny>, UnionCopyableAny0>(
            VISIT_ALT_FMATRIX_COPYABLE_ANY.p(),
            __base::<UnionCopyableAny0>::index(&*__vs),
        ))(__visitor.raw(), __base::<UnionCopyableAny0>::__as_base_mut(&*__vs).raw());
    }

    #[inline]
    pub unsafe fn __visit_alt_copyable_any_2(__visitor: Ptr<DestroyClosure<TraitsString>>, __vs: Ptr<DtorStringTuple>) {
        rt::known(*Self::__at::<3, TraitsString, UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>(
            VISIT_ALT_FMATRIX_COPYABLE_ANY_2.p(),
            __base::<UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>::index(&*__vs),
        ))(
            __visitor.raw(),
            __base::<UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>::__as_base_mut(&*__vs).raw(),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_element_of_impl_corpus_type(
        __visitor: Ptr<DestroyClosure<TraitsI8U8>>,
        __vs: Ptr<__dtor<TraitsI8U8, UnionAvailable<UnionI8VariantU8, 0>>>,
    ) {
        rt::known(*Self::__at::<4, TraitsI8U8, UnionAvailable<UnionI8VariantU8, 0>>(
            VISIT_ALT_FMATRIX_ELEMENT_OF_IMPL_CORPUS_TYPE.p(),
            __vs.index(),
        ))(__visitor.raw(), __vs.__as_base_mut().raw());
    }

    #[inline]
    pub unsafe fn __visit_alt_element_of_impl_corpus_type_2(
        __visitor: Ptr<DestroyClosure<TraitsI8U16>>,
        __vs: Ptr<__dtor<TraitsI8U16, UnionAvailable<UnionI8VariantU16, 0>>>,
    ) {
        rt::known(*Self::__at::<4, TraitsI8U16, UnionAvailable<UnionI8VariantU16, 0>>(
            VISIT_ALT_FMATRIX_ELEMENT_OF_IMPL_CORPUS_TYPE_2.p(),
            __vs.index(),
        ))(__visitor.raw(), __vs.__as_base_mut().raw());
    }

    #[inline]
    pub unsafe fn __visit_alt_monostate(__visitor: Ptr<DestroyClosure<TraitsASTNode>>, __vs: Ptr<DtorASTNode>) {
        rt::known(*Self::__at::<3, TraitsASTNode, UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>(
            VISIT_ALT_FMATRIX_MONOSTATE.p(),
            __base::<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>::index(&*__vs),
        ))(
            __visitor.raw(), __base::<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>::__as_base_mut(&*__vs).raw()
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_monostate_2(
        __visitor: Ptr<DestroyClosure<TraitsF64>>,
        __vs: Ptr<__dtor<TraitsF64, UnionMonostateAvailable>>,
    ) {
        rt::known(*Self::__at::<5, TraitsF64, UnionMonostateAvailable>(
            VISIT_ALT_FMATRIX_MONOSTATE_2.p(),
            __vs.index(),
        ))(__visitor.raw(), __vs.__as_base_mut().raw());
    }

    #[inline]
    pub unsafe fn __visit_alt_variant(
        __visitor: Ptr<DestroyClosure<TraitsElementOfImplCorpusTypeVariant>>,
        __vs: Ptr<__dtor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>>,
    ) {
        rt::known(*Self::__at::<3, TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>(
            VISIT_ALT_FMATRIX_VARIANT.p(),
            __vs.index(),
        ))(__visitor.raw(), __vs.__as_base_mut().raw());
    }

    #[inline]
    pub unsafe fn __visit_alt_variant_2(
        __visitor: Ptr<DestroyClosure<__traits_2<TupleVariant, TupleVariant>>>,
        __vs: Ptr<__dtor<__traits_2<TupleVariant, TupleVariant>, UnionTupleList>>,
    ) {
        rt::known(*Self::__at::<2, __traits_2<TupleVariant, TupleVariant>, UnionTupleList>(
            VISIT_ALT_FMATRIX_VARIANT_2.p(),
            __vs.index(),
        ))(__visitor.raw(), __vs.__as_base_mut().raw());
    }

    #[inline]
    pub unsafe fn __visit_alt_function_type(
        __visitor: Ptr<DestroyClosure<__traits_3<FunctionType, StructType, ArrayType>>>,
        __vs: Ptr<DtorArrayType>,
    ) {
        rt::known(*Self::__at::<3, __traits_3<FunctionType, StructType, ArrayType>, UnionFunctionType>(
            VISIT_ALT_FMATRIX_FUNCTION_TYPE.p(),
            __base::<UnionFunctionType>::index(&*__vs),
        ))(__visitor.raw(), __base::<UnionFunctionType>::__as_base_mut(&*__vs).raw());
    }
}

pub static VISIT_ALT_FMATRIX_ELEMENT_OF_IMPL_CORPUS_TYPE: rt::Const<__farray_4> = rt::Const::new(__farray_4 {
    __buf: [
        Some(__base_dispatcher::<0>::__dispatch_plain_0_ref_3),
        Some(__base_dispatcher::<1>::__dispatch_plain_1_ref_3),
        Some(__base_dispatcher::<2>::__dispatch_plain_2_ref_3),
        Some(__base_dispatcher::<3>::__dispatch_plain_3_ref_2),
    ],
});

pub static VISIT_ALT_FMATRIX_ELEMENT_OF_IMPL_CORPUS_TYPE_2: rt::Const<__farray_4_2> = rt::Const::new(__farray_4_2 {
    __buf: [
        Some(__base_dispatcher::<0>::__dispatch_plain_0_ref_4),
        Some(__base_dispatcher::<1>::__dispatch_plain_1_ref_4),
        Some(__base_dispatcher::<2>::__dispatch_plain_2_ref_4),
        Some(__base_dispatcher::<3>::__dispatch_plain_3_ref_3),
    ],
});

pub static VISIT_ALT_FMATRIX_MONOSTATE: rt::Const<__farray_3_3> = rt::Const::new(__farray_3_3 {
    __buf: [
        Some(__base_dispatcher::<0>::__dispatch_plain_0_ref_6),
        Some(__base_dispatcher::<1>::__dispatch_plain_1_ref_6),
        Some(__base_dispatcher::<2>::__dispatch_plain_2_ref_5),
    ],
});

pub static VISIT_ALT_FMATRIX_VARIANT: rt::Const<__farray_3_4> = rt::Const::new(__farray_3_4 {
    __buf: [
        Some(__base_dispatcher::<0>::__dispatch_plain_0_ref_8),
        Some(__base_dispatcher::<1>::__dispatch_plain_1_ref_8),
        Some(__base_dispatcher::<2>::__dispatch_plain_2_ref_7),
    ],
});

pub static VISIT_ALT_FMATRIX_MONOSTATE_2: rt::Const<__farray_5> = rt::Const::new(__farray_5 {
    __buf: [
        Some(__base_dispatcher::<0>::__dispatch_plain_0_ref_7),
        Some(__base_dispatcher::<1>::__dispatch_plain_1_ref_7),
        Some(__base_dispatcher::<2>::__dispatch_plain_2_ref_6),
        Some(__base_dispatcher::<3>::__dispatch_plain_3_ref_4),
        Some(__base_dispatcher::<4>::__dispatch_plain_4_ref),
    ],
});

pub static VISIT_ALT_FMATRIX_FUNCTION_TYPE: rt::Const<__farray_3_5> = rt::Const::new(__farray_3_5 {
    __buf: [
        Some(__base_dispatcher::<0>::__dispatch_plain_0_ref_24),
        Some(__base_dispatcher::<1>::__dispatch_plain_1_ref_24),
        Some(__base_dispatcher::<2>::__dispatch_plain_2_ref_8),
    ],
});

pub static VISIT_ALT_FMATRIX_VARIANT_2: rt::Const<__farray_2_4> = rt::Const::new(__farray_2_4 {
    __buf: [
        Some(__base_dispatcher::<0>::__dispatch_plain_0_ref_9),
        Some(__base_dispatcher::<1>::__dispatch_plain_1_ref_9),
    ],
});

pub static VISIT_ALT_FMATRIX_COPYABLE_ANY_2: rt::Const<__farray_3_2> = rt::Const::new(__farray_3_2 {
    __buf: [
        Some(__base_dispatcher::<0>::__dispatch_plain_0_ref_2),
        Some(__base_dispatcher::<1>::__dispatch_plain_1_ref_2),
        Some(__base_dispatcher::<2>::__dispatch_plain_2_ref_2),
    ],
});

pub static VISIT_ALT_FMATRIX_COPYABLE_ANY: rt::Const<
    __farray<Option<unsafe fn(*mut DestroyClosureCopyableAny, *mut __base<UnionCopyableAny0>)>, 4>,
> = rt::Const::new(__farray::<Option<unsafe fn(*mut DestroyClosureCopyableAny, *mut __base<UnionCopyableAny0>)>, 4> {
    __buf: [
        Some(__base_dispatcher::<0>::__dispatch_plain_0_ref),
        Some(__base_dispatcher::<1>::__dispatch_plain_1_ref),
        Some(__base_dispatcher::<2>::__dispatch_plain_2_ref),
        Some(__base_dispatcher::<3>::__dispatch_plain_3_ref),
    ],
});

impl AltElementOfImplCorpusTypeVariant {
    #[inline]
    pub unsafe fn destroy(&self) { self.__value.destroy(); }

    #[inline]
    pub unsafe fn construct(
        &self,
        p1: in_place_t,
        __args: Ptr<
            TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
        >,
    ) {
        self.__value.construct_copy(__args);
    }

    #[inline]
    pub unsafe fn construct_element_of_impl_corpus_type(
        &self,
        p1: in_place_t,
        __args: Ptr<
            TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
        >,
    ) {
        self.__value.construct_move(__args);
    }
}

impl __alt<0, FunctionType> {
    #[inline]
    pub unsafe fn destroy(&self) { self.__value.destroy(); }

    #[inline]
    pub unsafe fn new_function_type(p1: in_place_t, __args: Ptr<FunctionType>) -> Self {
        Self { __value: FunctionType::new_move(__args) }
    }
}

impl __alt<1, StructType> {
    #[inline]
    pub unsafe fn destroy(&self) { self.__value.destroy(); }

    #[inline]
    pub unsafe fn new_struct_type(p1: in_place_t, __args: Ptr<StructType>) -> Self {
        Self { __value: StructType::new_move(__args) }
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

impl __alt<3, string> {
    #[inline]
    pub unsafe fn new_string(p1: in_place_t, __args: Ptr<string>) -> Self { Self { __value: string::new_copy(__args) } }
}

impl __union_0<UnionElementOfImplCorpusTypeTuple2, ElementOfImplCorpusType, ElementOfImplCorpusType> {
    #[inline]
    pub unsafe fn new_copy_element_of_impl_corpus_type(
        p1: in_place_index_t<2>,
        __args: Ptr<tuple_13<ElementOfImplCorpusType, u8, bool>>,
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
    pub unsafe fn __dummy(&self) -> Ptr<i8> { Ptr::new(&raw const self.__head as *mut i8) }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> Ptr<__union_1<CopyableAny, CopyableAny, CopyableAny>> {
        Ptr::new(&raw const self.__head as *mut __union_1<CopyableAny, CopyableAny, CopyableAny>)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionMonostateAvailable {
    pub __tail: UnionUsize,
}

impl UnionMonostateAvailable {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> Ptr<i8> { Ptr::new(&raw const self.__tail as *mut i8) }

    #[inline(always)]
    pub unsafe fn __head(&self) -> Ptr<__alt<0, monostate>> {
        Ptr::new(&raw const self.__tail as *mut __alt<0, monostate>)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionFunctionType {
    pub __head: __alt<0, FunctionType>,
}

impl UnionFunctionType {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> Ptr<i8> { Ptr::new(&raw const self.__head as *mut i8) }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> Ptr<UnionStructType> { Ptr::new(&raw const self.__head as *mut UnionStructType) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionUsize {
    pub __tail: UnionAvailable<UnionStringBasicString, 2, f64>,
}

impl UnionUsize {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> Ptr<i8> { Ptr::new(&raw const self.__tail as *mut i8) }

    #[inline(always)]
    pub unsafe fn __head(&self) -> Ptr<__alt<1, usize>> { Ptr::new(&raw const self.__tail as *mut __alt<1, usize>) }
}

impl UnionCopyableAny0 {
    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self {
        let this = Self { __head: rt::room!(__alt<0, CopyableAny>) };
        *this.__dummy().m() = 0;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_copyable_any(p1: in_place_index_t<0>, __args: Ptr<CopyableAny>) -> Self {
        Self { __head: __alt::new_copyable_any(IN_PLACE, __args) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_copyable_any_move(p1: in_place_index_t<0>, __args: Ptr<CopyableAny>) -> Self {
        Self { __head: __alt::new_2(IN_PLACE, __args) }
    }

    #[inline]
    pub unsafe fn destroy(&self) {}
}

impl UnionAvailable<UnionCopyableAnyList, 0, CopyableAny> {
    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t<0>, __args: Ptr<CopyableAny>) -> Self {
        let this = Self { __tail: rt::room!(UnionCopyableAnyList), _of: PhantomData };
        *this.__head().m() = __alt::new_copyable_any(IN_PLACE, __args);
        this
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_move(p1: in_place_index_t<0>, __args: Ptr<CopyableAny>) -> Self {
        let this = Self { __tail: rt::room!(UnionCopyableAnyList), _of: PhantomData };
        *this.__head().m() = __alt::new_2(IN_PLACE, __args);
        this
    }
}

impl UnionMonostateAvailable {
    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self {
        let this = Self { __tail: rt::room!(UnionUsize) };
        *this.__dummy().m() = 0;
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
        let this = Self { __tail: rt::room!(UnionUsize) };
        *this.__head().m() = __alt::<0, monostate>::from_0(IN_PLACE);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {}
}

impl UnionElementOfImplCorpusTypeList {
    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self {
        let this = Self { bytes: [0; 9], _of: PhantomData };
        *this.__dummy().m() = 0;
        this
    }
}

impl UnionTupleList {
    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self {
        let this = Self { __head: rt::room!(__alt<0, TupleVariant>), _of: PhantomData };
        *this.__dummy().m() = 0;
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {}
}

impl UnionFunctionType {
    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self {
        let this = Self { __head: rt::room!(__alt<0, FunctionType>) };
        *this.__dummy().m() = 0;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t<1>, __args: Ptr<StructType>) -> Self {
        let this = Self { __head: rt::room!(__alt<0, FunctionType>) };
        *this.__tail().m() = UnionStructType::new_in_place_index_t_2(IN_PLACE_INDEX_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_move(p1: in_place_index_t<1>, __args: Ptr<StructType>) -> Self {
        let this = Self { __head: rt::room!(__alt<0, FunctionType>) };
        *this.__tail().m() = UnionStructType::new_in_place_index_t_struct_type(IN_PLACE_INDEX_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_function_type(p1: in_place_index_t<0>, __args: Ptr<FunctionType>) -> Self {
        Self { __head: __alt::new_2(IN_PLACE, __args) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_function_type_move(p1: in_place_index_t<0>, __args: Ptr<FunctionType>) -> Self {
        Self { __head: __alt::<0, FunctionType>::new_function_type(IN_PLACE, __args) }
    }

    #[inline]
    pub unsafe fn destroy(&self) {}
}

impl __union_1<CopyableAny, CopyableAny, CopyableAny> {
    #[inline]
    pub unsafe fn new_copyable_any(p1: in_place_index_t<0>, __args: Ptr<CopyableAny>) -> Self {
        Self { __head: __alt::new_copyable_any(IN_PLACE, __args), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn new_copyable_any_move(p1: in_place_index_t<0>, __args: Ptr<CopyableAny>) -> Self {
        Self { __head: __alt::new_2(IN_PLACE, __args), _of: PhantomData }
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
    pub unsafe fn from_as_3(p1: in_place_index_t<3>) -> Self {
        Self { __tail: UnionAvailable::from_in_place_index_t_as(IN_PLACE_INDEX_2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t<0>) -> Self {
        let this = Self { __tail: rt::room!(UnionAvailable<UnionStringBasicString, 2, f64>) };
        *this.__head().m() = __alt::<1, usize>::from_1(IN_PLACE);
        this
    }
}

impl UnionStructType {
    #[inline]
    pub unsafe fn new_in_place_index_t_struct_type(p1: in_place_index_t<0>, __args: Ptr<StructType>) -> Self {
        let this = Self { bytes: [0; 4], _of: PhantomData };
        *this.__head().m() = __alt::<1, StructType>::new_struct_type(IN_PLACE, __args);
        this
    }
}

impl UnionAvailable<UnionStringBasicString, 2, f64> {
    #[inline]
    pub unsafe fn from_in_place_index_t_as_1(p1: in_place_index_t<1>) -> Self {
        Self { __tail: UnionStringBasicString::from_in_place_index_t(IN_PLACE_INDEX_0), _of: PhantomData }
    }
}

impl UnionCopyableAny2 {
    #[inline]
    pub unsafe fn new_in_place_index_t_2_2(p1: in_place_index_t<0>, __args: Ptr<CopyableAny>) -> Self {
        Self { __head: __alt::new_copyable_any(IN_PLACE, __args), _of: PhantomData }
    }
}

impl UnionAvailable_3<3, CopyableAny, 4> {
    #[inline]
    pub unsafe fn with_args_copyable_any(p1: in_place_index_t<0>, __args: Ptr<CopyableAny>) -> Self {
        Self { __head: __alt::new_copyable_any(IN_PLACE, __args) }
    }
}

impl UnionStringBasicString {
    #[inline]
    pub unsafe fn from_in_place_index_t(p1: in_place_index_t<0>) -> Self {
        Self { __head: __alt::from_in_place_t(IN_PLACE), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_3(p1: in_place_index_t<0>, __args: Ptr<string>) -> Self {
        Self { __head: __alt::<3, string>::new_string(IN_PLACE, __args), _of: PhantomData }
    }
}

impl __base<UnionCopyableAny0> {
    #[inline]
    pub unsafe fn destroy(&self) { self.__data.destroy(); }
}

impl __base<UnionMonostateAvailable> {
    #[inline]
    pub unsafe fn destroy(&self) { self.__data.destroy(); }
}

impl __base<UnionTupleList> {
    #[inline]
    pub unsafe fn destroy(&self) { self.__data.destroy(); }

    #[inline]
    pub unsafe fn construct(&self, p1: in_place_index_t<0>, __args: Ptr<TupleVariant>) {
        self.__data.construct_2::<TupleVariant>(IN_PLACE_INDEX_0, __args);
        self.m().__index = 0;
    }

    #[inline]
    pub unsafe fn construct_tuple_list(&self, p1: in_place_index_t<1>, __args: Ptr<TupleVariant>) {
        self.__data.construct::<TupleVariant>(IN_PLACE_INDEX_1, __args);
        self.m().__index = 1;
    }
}

impl __base<UnionFunctionType> {
    #[inline]
    pub unsafe fn destroy(&self) { self.__data.destroy(); }
}

impl __base<UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>> {
    #[inline]
    pub unsafe fn from_in_place_index_t_copyable_any(p1: in_place_index_t<0>, __args: Ptr<CopyableAny>) -> Self {
        Self {
            __data: UnionAvailable::<UnionCopyableAnyList, 0, CopyableAny>::new_in_place_index_t_move(
                IN_PLACE_INDEX_0,
                __args,
            ),
            __index: 0,
        }
    }
}

impl __base<UnionElementOfImplCorpusTypeList> {
    #[inline]
    pub unsafe fn construct(
        &self,
        p1: in_place_index_t<0>,
        __args: Ptr<
            TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
        >,
    ) {
        self.__data.construct_element_of_impl_corpus_type::<TupleListList<
            list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
        >>(IN_PLACE_INDEX_0, __args);
        self.m().__index = 0;
    }

    #[inline]
    pub unsafe fn construct_tuple_variant(
        &self,
        p1: in_place_index_t<1>,
        __args: Ptr<
            TupleList<
                list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
            >,
        >,
    ) {
        self.__data.construct::<TupleList<
            list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
        >>(IN_PLACE_INDEX_1, __args);
        self.m().__index = 1;
    }
}

impl DtorStringTuple {
    #[inline]
    pub unsafe fn new_in_place_index_t_copyable_any(p1: in_place_index_t<0>, p2: Ptr<CopyableAny>) -> Self {
        Self {
            base: __base::<UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>::from_in_place_index_t_copyable_any(
                p1, p2,
            ),
            _of: PhantomData,
        }
    }
}

impl __ctor<TraitsString, DtorStringTuple> {
    #[inline]
    pub unsafe fn new_in_place_index_t_copyable_any(p1: in_place_index_t<0>, p2: Ptr<CopyableAny>) -> Self {
        Self { base: DtorStringTuple::new_in_place_index_t_copyable_any(p1, p2), _of: PhantomData }
    }
}

impl GenericConstructClosureCopyableAnyList {
    #[inline]
    pub unsafe fn call_copyable_any_copy_constructor(&self, __rhs_alt: Ptr<__alt<0, CopyableAny>>) {
        __construct_at_union_copyable_any(self.__lhs.__data.p(), IN_PLACE_INDEX_0, __rhs_alt.__value.p());
    }
}

impl GenericConstructClosureCopyableAnyTuple {
    #[inline]
    pub unsafe fn call_copyable_any_move_constructor(&self, __rhs_alt: Ptr<__alt<0, CopyableAny>>) {
        __construct_at_union_copyable_any_move(self.__lhs.__data.p(), IN_PLACE_INDEX_0, __rhs_alt.__value.p());
    }
}

impl MoveConstructorStringTuple {
    #[inline]
    pub unsafe fn new_in_place_index_t_copyable_any(p1: in_place_index_t<0>, p2: Ptr<CopyableAny>) -> Self {
        Self {
            base: __ctor::<TraitsString, DtorStringTuple>::new_in_place_index_t_copyable_any(p1, p2),
            _of: PhantomData,
        }
    }
}

impl CopyConstructorStringTuple {
    #[inline]
    pub unsafe fn new_in_place_index_t_copyable_any(p1: in_place_index_t<0>, p2: Ptr<CopyableAny>) -> Self {
        Self { base: MoveConstructorStringTuple::new_in_place_index_t_copyable_any(p1, p2), _of: PhantomData }
    }
}

impl __copy_constructor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList> {
    #[inline]
    pub unsafe fn construct_copy_element_of_impl_corpus_type(&self, __that: Ptr<Self>) {
        let made = Self::new(__valueless_t { _empty: 0 });
        rt::copy_bytes(
            self.p().cast::<u8>(),
            made.p().cast::<u8>(),
            offset_of!(Self, base.base.base.base.__index) + size_of::<u8>(),
        );
        __ctor::<
            TraitsElementOfImplCorpusTypeVariant,
            __dtor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>,
        >::__generic_construct::<
            Ptr<__copy_constructor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>>,
            _,
        >(self.p().cast(), __that);
    }
}

impl __assignment<TraitsString, CopyConstructorStringTuple> {
    #[inline]
    pub unsafe fn with_copyable_any(p1: in_place_index_t<0>, p2: Ptr<CopyableAny>) -> Self {
        Self { base: CopyConstructorStringTuple::new_in_place_index_t_copyable_any(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn __emplace_copyable_any(&self, __args: Ptr<CopyableAny>) -> Ptr<CopyableAny> {
        DtorStringTuple::__destroy(self);
        __construct_at_union_copyable_any_move(self.__data.p(), IN_PLACE_INDEX_0, __args);
        self.m().__index = 0;
        AccessBase::__get_alt(self.p()).__value.p()
    }
}

impl
    __assignment<
        TraitsElementOfImplCorpusTypeVariant,
        __copy_constructor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>,
    >
{
    #[inline]
    pub unsafe fn construct_copy_element_of_impl_corpus_type(&self, other: Ptr<Self>) {
        __copy_constructor::<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>::construct_copy_element_of_impl_corpus_type(self, other.cast());
    }
}

impl __assignment<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType> {
    #[inline]
    pub unsafe fn __emplace(&self, __args: Ptr<ElementOfImplCorpusType>) -> Ptr<ElementOfImplCorpusType> {
        DtorElementOfImplCorpusType::__destroy(self);
        __construct_at_with_2_args_3(self.__data.p(), IN_PLACE_INDEX_0, *__args);
        self.m().__index = 0;
        AccessBase::__get_alt_element_of_impl_corpus_type_0(self.p()).__value.p()
    }

    #[inline]
    pub unsafe fn __emplace_element_of_impl_corpus_type(
        &self,
        __args: Ptr<ElementOfImplCorpusType>,
    ) -> Ptr<ElementOfImplCorpusType> {
        DtorElementOfImplCorpusType::__destroy(self);
        __construct_at_union::<_, ElementOfImplCorpusType, _, _>(self.__data.p(), IN_PLACE_INDEX_1, *__args);
        self.m().__index = 1;
        AccessBase::__get_alt_element_of_impl_corpus_type_1(self.p()).__value.p()
    }

    #[inline]
    pub unsafe fn __emplace_element_of_impl_corpus_type_tuple(
        &self,
        __args: Ptr<tuple_13<ElementOfImplCorpusType, u8, bool>>,
    ) -> Ptr<tuple_13<ElementOfImplCorpusType, u8, bool>> {
        DtorElementOfImplCorpusType::__destroy(self);
        __construct_at_union(self.__data.p(), IN_PLACE_INDEX_2, __args);
        self.m().__index = 2;
        AccessBase::__get_alt_element_of_impl_corpus_type_2(self.p()).__value.p()
    }
}

impl __assignment<TraitsASTNode, CopyConstructorASTNode> {
    #[inline]
    pub unsafe fn __emplace_monostate_0(&self) -> Ptr<monostate> {
        DtorASTNode::__destroy(self);
        __construct_at_with_arg_2(self.__data.p(), IN_PLACE_INDEX_0);
        self.m().__index = 0;
        AccessBase::__get_alt(self.p()).__value.p()
    }

    #[inline]
    pub unsafe fn __emplace_ast_node(
        &self,
        __args: Ptr<initializer_list<ASTNode>>,
    ) -> Ptr<vector<ASTNode, allocator<ASTNode>>> {
        DtorASTNode::__destroy(self);
        __construct_at_union::<_, Ptr<initializer_list<ASTNode>>, _, _>(self.__data.p(), IN_PLACE_INDEX_2, *__args);
        self.m().__index = 2;
        AccessBase::__get_alt_traits_2::<_, _, vector<ASTNode, allocator<ASTNode>>, Ptr<UnionRegexpDFAEdge>>(self.p())
            .__value
            .p()
    }

    #[inline]
    pub unsafe fn __assign_alt_regexp_dfa_edge(
        &self,
        __a: Ptr<AltRegexpDFAEdge>,
        __arg: Ptr<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>,
    ) {
        if __base::<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>::index(self) == 1 {
            __a.__value.assign_value(__arg);
        } else {
            self.__emplace::<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>, _, Ptr<UnionRegexpDFAEdge>>(Ptr::to(
                &mut rt::scoped(vector::new_copy(__arg)).0,
            ));
        }
    }

    #[inline]
    pub unsafe fn __assign_alt_regexp_dfa_edge_move(
        &self,
        __a: Ptr<AltRegexpDFAEdge>,
        __arg: Ptr<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>,
    ) {
        if __base::<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>::index(self) == 1 {
            __a.__value.assign_move(__arg);
        } else {
            self.__emplace::<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>, _, Ptr<UnionRegexpDFAEdge>>(__arg);
        }
    }

    #[inline]
    pub unsafe fn __assign_alt_ast_node(&self, __a: Ptr<AltASTNode>, __arg: Ptr<vector<ASTNode, allocator<ASTNode>>>) {
        if __base::<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>::index(self) == 2 {
            __a.__value.assign_value_vector(__arg);
        } else {
            self.__emplace_2_2::<_, Ptr<UnionRegexpDFAEdge>>(Ptr::to(
                &mut rt::scoped(vector::new_copy_vector(__arg)).0,
            ));
        }
    }

    #[inline]
    pub unsafe fn __assign_alt_ast_node_move(
        &self,
        __a: Ptr<AltASTNode>,
        __arg: Ptr<vector<ASTNode, allocator<ASTNode>>>,
    ) {
        if __base::<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>::index(self) == 2 {
            __a.__value.assign_move_move(__arg);
        } else {
            self.__emplace_2_2::<_, Ptr<UnionRegexpDFAEdge>>(__arg);
        }
    }

    #[inline]
    pub unsafe fn __generic_assign_monostate(
        &self,
        __that: Ptr<__copy_assignment<TraitsASTNode, CopyConstructorASTNode>>,
    ) {
        if __base::<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>::valueless_by_exception(self)
            && __base::<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>::valueless_by_exception(&*__that)
        {
            // do nothing.
        } else if __base::<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>::valueless_by_exception(&*__that) {
            DtorASTNode::__destroy(self);
        } else {
            VisitationBase::__visit_alt_at_monostate_assignment_copy_assignment(
                __base::<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>::index(&*__that),
                Ptr::to(&mut GenericAssignClosureMonostateCopyAssignment { this_: self.p(), _of: PhantomData }),
                self.p(),
                __that,
            );
        }
    }
}

impl __assignment<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>> {
    #[inline]
    pub unsafe fn __emplace_monostate_1(&self) -> Ptr<usize> {
        self.__destroy();
        __construct_at_in_place_index_t(self.__data.p(), IN_PLACE_INDEX_1);
        self.m().__index = 1;
        AccessBase::__get_alt_traits_1(self.p()).__value.p()
    }

    #[inline]
    pub unsafe fn __emplace_monostate_3(&self) -> Ptr<string> {
        self.__destroy();
        __construct_at_in_place_index_t(self.__data.p(), IN_PLACE_INDEX_3);
        self.m().__index = 3;
        AccessBase::__get_alt_traits_3::<_, _, string, Ptr<UnionStringBasicString>>(self.p()).__value.p()
    }

    #[inline]
    pub unsafe fn __emplace_monostate_4(&self) -> Ptr<vector<IRObject, allocator<IRObject>>> {
        self.__destroy();
        __construct_at_in_place_index_t(self.__data.p(), IN_PLACE_INDEX);
        self.m().__index = 4;
        AccessBase::__get_alt_monostate(self.p()).__value.p()
    }
}

impl AssignmentTuple {
    #[inline]
    pub unsafe fn __emplace_tuple(&self, __args: Ptr<TupleVariant>) -> Ptr<TupleVariant> {
        __dtor::<__traits_2<TupleVariant, TupleVariant>, UnionTupleList>::__destroy(self);
        __construct_at_with_2_args::<_, _, _, TupleVariant, _>(self.__data.p(), IN_PLACE_INDEX_0, __args);
        self.m().__index = 0;
        AccessBase::__get_alt(self.p()).__value.p()
    }
}

impl AssignmentElementOfImplCorpusTypeTuple {
    #[inline]
    pub unsafe fn __emplace_element_of_impl_corpus_type_tuple_variant(
        &self,
        __args: Ptr<TupleElementOfImplCorpusTypeVariant>,
    ) -> Ptr<TupleElementOfImplCorpusTypeVariant> {
        DtorElementOfImplCorpusTypeVariant::__destroy(self);
        __construct_at_union_element_of_impl_corpus_type(self.__data.p(), IN_PLACE_INDEX_0, __args);
        self.m().__index = 0;
        AccessBase::__get_alt_traits_0(self.p()).__value.p()
    }
}

impl AssignmentStructType {
    #[inline]
    pub unsafe fn __assign_alt_function_type(&self, __a: Ptr<__alt<0, FunctionType>>, __arg: Ptr<FunctionType>) {
        if __base::<UnionFunctionType>::index(self) == 0 {
            __a.__value.assign_move(__arg);
        } else {
            self.__emplace_0_move(__arg);
        }
    }

    #[inline]
    pub unsafe fn __assign_alt_struct_type(&self, __a: Ptr<__alt<1, StructType>>, __arg: Ptr<StructType>) {
        if __base::<UnionFunctionType>::index(self) == 1 {
            __a.__value.assign_move(__arg);
        } else {
            self.__emplace::<StructType, _, ()>(__arg);
        }
    }
}

impl __move_assignment<TraitsString, CopyConstructorStringTuple> {
    #[inline]
    pub unsafe fn with_copyable_any(p1: in_place_index_t<0>, p2: Ptr<CopyableAny>) -> Self {
        Self {
            base: __assignment::<TraitsString, CopyConstructorStringTuple>::with_copyable_any(p1, p2),
            _of: PhantomData,
        }
    }
}

impl MoveAssignmentElementOfImplCorpusType {
    #[inline]
    pub unsafe fn with_element_of_impl_corpus_type_traits(
        p1: in_place_index_t<1>,
        p2: Ptr<tuple::TupleElementOfImplCorpusTypeVariant>,
    ) -> Self {
        Self { base: AssignmentElementOfImplCorpusTypeVariant::with__move(p1, p2), _of: PhantomData }
    }
}

impl MoveAssignmentElementOfImplCorpusTypeTuple {
    #[inline]
    pub unsafe fn with_element_of_impl_corpus_type_variant(
        p1: in_place_index_t<0>,
        p2: Ptr<TupleElementOfImplCorpusTypeVariant>,
    ) -> Self {
        Self { base: AssignmentElementOfImplCorpusTypeTuple::with__2(p1, p2), _of: PhantomData }
    }
}

impl
    __move_assignment<
        TraitsElementOfImplCorpusTypeVariant,
        __copy_constructor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>,
    >
{
    #[inline]
    pub unsafe fn construct_copy_element_of_impl_corpus_type(&self, other: Ptr<Self>) {
        __assignment::<
            TraitsElementOfImplCorpusTypeVariant,
            __copy_constructor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>,
        >::construct_copy_element_of_impl_corpus_type(self, other.cast());
    }
}

impl __copy_assignment<TraitsString, CopyConstructorStringTuple> {
    #[inline]
    pub unsafe fn with_copyable_any(p1: in_place_index_t<0>, p2: Ptr<CopyableAny>) -> Self {
        Self {
            base: __move_assignment::<TraitsString, CopyConstructorStringTuple>::with_copyable_any(p1, p2),
            _of: PhantomData,
        }
    }
}

impl CopyAssignmentElementOfImplCorpusType {
    #[inline]
    pub unsafe fn with_element_of_impl_corpus_type_traits(
        p1: in_place_index_t<1>,
        p2: Ptr<tuple::TupleElementOfImplCorpusTypeVariant>,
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
        p2: Ptr<TupleElementOfImplCorpusTypeVariant>,
    ) -> Self {
        Self {
            base: MoveAssignmentElementOfImplCorpusTypeTuple::with_element_of_impl_corpus_type_variant(p1, p2),
            _of: PhantomData,
        }
    }
}

impl __copy_assignment<TraitsASTNode, CopyConstructorASTNode> {
    #[inline]
    pub unsafe fn assign(&self, __that: Ptr<Self>) -> Ptr<Self> {
        self.__generic_assign_monostate(__that);
        self.p()
    }
}

impl
    __copy_assignment<
        TraitsElementOfImplCorpusTypeVariant,
        __copy_constructor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>,
    >
{
    #[inline]
    pub unsafe fn construct_copy_element_of_impl_corpus_type(&self, other: Ptr<Self>) {
        __move_assignment::<
            TraitsElementOfImplCorpusTypeVariant,
            __copy_constructor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>,
        >::construct_copy_element_of_impl_corpus_type(self, other.cast());
    }
}

impl __impl<__copy_assignment<TraitsString, CopyConstructorStringTuple>> {
    #[inline]
    pub unsafe fn with_copyable_any(p1: in_place_index_t<0>, p2: Ptr<CopyableAny>) -> Self {
        Self { base: __copy_assignment::<TraitsString, CopyConstructorStringTuple>::with_copyable_any(p1, p2) }
    }
}

impl __impl<CopyAssignmentElementOfImplCorpusType> {
    #[inline]
    pub unsafe fn with_element_of_impl_corpus_type_variant(
        p1: in_place_index_t<1>,
        p2: Ptr<tuple::TupleElementOfImplCorpusTypeVariant>,
    ) -> Self {
        Self { base: CopyAssignmentElementOfImplCorpusType::with_element_of_impl_corpus_type_traits(p1, p2) }
    }
}

impl __impl<CopyAssignmentElementOfImplCorpusTypeTuple> {
    #[inline]
    pub unsafe fn with_element_of_impl_corpus_type_tuple(
        p1: in_place_index_t<0>,
        p2: Ptr<TupleElementOfImplCorpusTypeVariant>,
    ) -> Self {
        Self { base: CopyAssignmentElementOfImplCorpusTypeTuple::with_element_of_impl_corpus_type_variant(p1, p2) }
    }
}

impl ImplTuple {
    #[inline]
    pub unsafe fn construct_copy_element_of_impl_corpus_type(&self, other: Ptr<Self>) {
        __copy_assignment::<
            TraitsElementOfImplCorpusTypeVariant,
            __copy_constructor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>,
        >::construct_copy_element_of_impl_corpus_type(self, other.cast());
    }
}

impl __impl<__copy_assignment<TraitsASTNode, CopyConstructorASTNode>> {
    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        __copy_assignment::<TraitsASTNode, CopyConstructorASTNode>::assign(self, other.cast());
        self.p()
    }
}

impl VariantElementOfImplCorpusType {
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        self.__impl.construct_copy_element_of_impl_corpus_type(other.__impl.p());
    }

    #[inline]
    pub unsafe fn construct_0(
        &self,
        p1: in_place_index_t<0>,
        __args: Ptr<
            TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
        >,
    ) {
        self.__impl.construct(IN_PLACE_INDEX_0, __args);
    }

    #[inline]
    pub unsafe fn construct_1(
        &self,
        p1: in_place_index_t<1>,
        __args: Ptr<
            TupleList<
                list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
            >,
        >,
    ) {
        self.__impl.construct(IN_PLACE_INDEX_1, __args);
    }
}

impl variant_2<8, CopyAssignmentArrayType> {
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) { self.__impl.construct_copy(other.__impl.p()); }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.__impl.assign_move(other.__impl.p());
        self.p()
    }
}

impl VariantNumType {
    #[inline]
    pub unsafe fn new(__arg: NumType) -> Self {
        Self { _empty: [0; 4], __impl: ImplRefType::with_::<_, _, NumType>(IN_PLACE_INDEX_0, __arg) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_ref_type(p1: in_place_index_t<1>, __args: Ptr<RefType>) -> Self {
        Self { _empty: [0; 4], __impl: ImplRefType::with__move(IN_PLACE_INDEX_1, __args) }
    }

    #[inline]
    pub unsafe fn valueless_by_exception(&self) -> bool { __base::<UnionNumType>::valueless_by_exception(&self.__impl) }

    #[inline]
    pub unsafe fn index(&self) -> usize { __base::<UnionNumType>::index(&self.__impl) }
}

impl variant<TraitsString, CopyConstructorStringTuple> {
    #[inline]
    pub unsafe fn with_in_place_index_t_0(p1: in_place_index_t<0>, __args: Ptr<CopyableAny>) -> Self {
        Self {
            __impl: __impl::<__copy_assignment<TraitsString, CopyConstructorStringTuple>>::with_copyable_any(
                IN_PLACE_INDEX_0,
                __args,
            ),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn emplace_with_args_0(&self, __args: Ptr<CopyableAny>) -> Ptr<CopyableAny> {
        self.__impl.__emplace_copyable_any(__args)
    }
}

impl variant_2<8, CopyAssignmentElementOfImplCorpusType> {
    #[inline]
    pub unsafe fn new_in_place_index_t_element_of_impl_corpus_type_variant(
        p1: in_place_index_t<1>,
        __args: Ptr<tuple::TupleElementOfImplCorpusTypeVariant>,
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
    pub unsafe fn construct_0(&self, p1: in_place_index_t<0>, __args: Ptr<TupleVariant>) {
        self.__impl.construct(IN_PLACE_INDEX_0, __args);
    }
}

impl variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple> {
    #[inline]
    pub unsafe fn new_in_place_index_t_element_of_impl_corpus_type_tuple(
        p1: in_place_index_t<0>,
        __args: Ptr<TupleElementOfImplCorpusTypeVariant>,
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
        &self,
        __args: Ptr<TupleElementOfImplCorpusTypeVariant>,
    ) -> Ptr<TupleElementOfImplCorpusTypeVariant> {
        AssignmentElementOfImplCorpusTypeTuple::__emplace_element_of_impl_corpus_type_tuple_variant(
            &self.__impl,
            __args,
        )
    }

    #[inline]
    pub unsafe fn emplace_1(&self, __args: Ptr<TupleTuple<tuple_1_3>>) -> Ptr<TupleTuple<tuple_1_3>> {
        AssignmentElementOfImplCorpusTypeTuple::__emplace::<()>(&self.__impl, __args)
    }
}

impl variant<TraitsASTNode, CopyConstructorASTNode> {
    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.__impl.assign(other.__impl.p());
        self.p()
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.__impl.assign_move(other.__impl.p());
        self.p()
    }

    #[inline]
    pub unsafe fn emplace_monostate(&self) -> Ptr<monostate> { self.__impl.__emplace_monostate_0() }

    #[inline]
    pub unsafe fn emplace_regexp_dfa_edge(
        &self,
        __args: Ptr<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>,
    ) -> Ptr<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>> {
        self.__impl.__emplace::<Ptr<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>, vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>, Ptr<UnionRegexpDFAEdge>>(__args)
    }

    #[inline]
    pub unsafe fn emplace_ast_node(&self) -> Ptr<vector<ASTNode, allocator<ASTNode>>> {
        self.__impl.__emplace_2::<vector<ASTNode, allocator<ASTNode>>, Ptr<UnionRegexpDFAEdge>>()
    }

    #[inline]
    pub unsafe fn emplace_with_il(
        &self,
        mut __il: initializer_list<ASTNode>,
    ) -> Ptr<vector<ASTNode, allocator<ASTNode>>> {
        self.__impl.__emplace_ast_node(__il.p())
    }
}

impl VariantCopyableAny {
    #[inline]
    pub unsafe fn emplace_with_args_0(&self, __args: Ptr<CopyableAny>) -> Ptr<CopyableAny> {
        AssignmentCopyableAny::__emplace_0_move::<CopyableAny>(&self.__impl, __args)
    }
}

impl variant<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>> {
    #[inline]
    pub unsafe fn emplace_f64(&self) -> Ptr<f64> {
        __assignment::<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>::__emplace_2::<f64, ()>(
            &self.__impl,
        )
    }

    #[inline]
    pub unsafe fn emplace_string(&self) -> Ptr<string> {
        __assignment::<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>::__emplace_monostate_3(
            &self.__impl,
        )
    }

    #[inline]
    pub unsafe fn emplace_ir_object(&self) -> Ptr<vector<IRObject, allocator<IRObject>>> {
        __assignment::<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>::__emplace_monostate_4(
            &self.__impl,
        )
    }

    #[inline]
    pub unsafe fn emplace_usize(&self) -> Ptr<usize> {
        __assignment::<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>::__emplace_monostate_1(
            &self.__impl,
        )
    }
}

impl variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType> {
    #[inline]
    pub unsafe fn valueless_by_exception(&self) -> bool {
        __base::<__union_0<UnionElementOfImplCorpusTypeTuple2, ElementOfImplCorpusType, ElementOfImplCorpusType>>::valueless_by_exception(&self.__impl)
    }

    #[inline]
    pub unsafe fn index(&self) -> usize {
        __base::<__union_0<UnionElementOfImplCorpusTypeTuple2, ElementOfImplCorpusType, ElementOfImplCorpusType>>::index(
            &self.__impl,
        )
    }
}

#[inline]
pub unsafe fn get_if_mut(__v: Ptr<variant_3<__traits_2<GenericKind, u32>, UnionGenericKind>>) -> Ptr<u32> {
    __generic_get_if_1(__v)
}

#[inline]
pub unsafe fn get_if(__v: Ptr<variant_3<__traits_2<GenericKind, u32>, UnionGenericKind>>) -> Ptr<u32> {
    __generic_get_if_1(__v)
}

#[inline]
pub unsafe fn get_if_mut_u32(__v: Ptr<variant_3<__traits_2<GenericKind, u32>, UnionGenericKind>>) -> Ptr<u32> {
    get_if_mut(__v)
}

#[inline]
pub unsafe fn get_if_u32(__v: Ptr<variant_3<__traits_2<GenericKind, u32>, UnionGenericKind>>) -> Ptr<u32> {
    get_if(__v)
}

#[inline]
pub unsafe fn visit_value_type_closure(__visitor: Ptr<ValueTypeClosure>, __vs: Ptr<ValType>) -> ValueType {
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on = __vs.index();
    match on {
        0 => {
            // New line required
            __invoke_value_type_closure(__visitor, __variant::__get_alt_val_type::<0, NumType, ()>(__vs).__value)
        }
        1 => {
            // New line required
            __invoke_value_type_closure(
                __visitor,
                __variant::__get_alt_val_type::<1, RefType, Ptr<UnionTriviallyAvailable_3<1, RefType, 2>>>(__vs)
                    .__value
                    .p(),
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
            __throw_bad_variant_access(c"std::visit: variant is valueless".p())
        }
    }
}

#[inline]
pub unsafe fn visit_ref_type_kind_closure(
    __visitor: Ptr<RefTypeKindClosure>,
    __vs: Ptr<variant_2<8, CopyAssignmentArrayType>>,
) -> RefTypeKind {
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on = __vs.index();
    match on {
        0 => {
            // New line required
            __invoke_ref_type_kind_closure(
                __visitor,
                __variant::__get_alt_2::<0, _, _, FunctionType, _>(__vs).__value.p(),
            )
        }
        1 => {
            // New line required
            __invoke_ref_type_kind_closure(
                __visitor,
                __variant::__get_alt_2::<1, _, _, StructType, ()>(__vs).__value.p(),
            )
        }
        2 => {
            // New line required
            __invoke_ref_type_kind_closure(
                __visitor,
                __variant::__get_alt_2::<2, _, _, ArrayType, Ptr<UnionAvailable_3<2, ArrayType, 3>>>(__vs).__value.p(),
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
            __throw_bad_variant_access(c"std::visit: variant is valueless".p())
        }
    }
}

#[inline]
pub unsafe fn visit_group_element_by_ast_type_closure(
    __visitor: Ptr<GroupElementByASTTypeClosure>,
    __vs: Ptr<variant<TraitsASTNode, CopyConstructorASTNode>>,
) {
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on = __vs.index();
    match on {
        0 => {
            // New line required
        }
        1 => {
            // New line required
        }
        2 => {
            // New line required
            __invoke_group_element_by_ast_type_closure(
                __visitor,
                __variant::__get_alt::<2, _, _, vector<ASTNode, allocator<ASTNode>>, Ptr<UnionRegexpDFAEdge>>(__vs)
                    .__value
                    .p(),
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
            __throw_bad_variant_access(c"std::visit: variant is valueless".p());
        }
    }
}

#[inline]
pub unsafe fn visit_node_count_closure(
    __visitor: Ptr<NodeCountClosure>,
    __vs: Ptr<variant<TraitsASTNode, CopyConstructorASTNode>>,
) -> usize {
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on = __vs.index();
    match on {
        0 => {
            // New line required
            __invoke_node_count_closure(__visitor, __variant::__get_alt::<0, _, _, monostate, _>(__vs).__value)
        }
        1 => {
            // New line required
            __invoke_node_count_closure(__visitor, __variant::__get_alt::<1, _, _, vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>, Ptr<UnionRegexpDFAEdge>>(__vs).__value.p())
        }
        2 => {
            // New line required
            type_traits::__invoke_node_count_closure(
                __visitor,
                __variant::__get_alt::<2, _, _, vector<ASTNode, allocator<ASTNode>>, Ptr<UnionRegexpDFAEdge>>(__vs)
                    .__value
                    .p(),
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
            __throw_bad_variant_access(c"std::visit: variant is valueless".p())
        }
    }
}

#[inline]
pub unsafe fn visit_binary_output_visitor(
    __visitor: Ptr<BinaryOutputVisitor>,
    __vs: Ptr<variant<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>>,
) {
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on = __vs.index();
    match on {
        0 => {
            // New line required
            __invoke_binary_output_visitor(__visitor, __variant::__get_alt::<0, _, _, monostate, _>(__vs).__value);
        }
        1 => {
            // New line required
            __invoke_binary_output_visitor(__visitor, __variant::__get_alt::<1, _, _, usize, ()>(__vs).__value);
        }
        2 => {
            // New line required
            __invoke_binary_output_visitor(__visitor, __variant::__get_alt::<2, _, _, f64, ()>(__vs).__value);
        }
        3 => {
            // New line required
            __invoke_binary_output_visitor(
                __visitor,
                __variant::__get_alt::<3, _, _, string, Ptr<UnionStringBasicString>>(__vs).__value.p(),
            );
        }
        4 => {
            // New line required
            __invoke_binary_output_visitor::<Ptr<vector<IRObject, allocator<IRObject>>>>(
                __visitor,
                __variant::__get_alt::<4, _, _, _, _>(__vs).__value.p(),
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
            __throw_bad_variant_access(c"std::visit: variant is valueless".p());
        }
    }
}

#[inline]
pub unsafe fn visit_output_visitor(
    __visitor: Ptr<OutputVisitor>,
    __vs: Ptr<variant<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>>,
) {
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on = __vs.index();
    match on {
        0 => {
            // New line required
        }
        1 => {
            // New line required
            __invoke_output_visitor(__visitor, __variant::__get_alt::<1, _, _, usize, ()>(__vs).__value);
        }
        2 => {
            // New line required
            __invoke_output_visitor(__visitor, __variant::__get_alt::<2, _, _, f64, ()>(__vs).__value);
        }
        3 => {
            // New line required
            __invoke_output_visitor(
                __visitor,
                __variant::__get_alt::<3, _, _, string, Ptr<UnionStringBasicString>>(__vs).__value.p(),
            );
        }
        4 => {
            // New line required
            __invoke_output_visitor::<Ptr<vector<IRObject, allocator<IRObject>>>>(
                __visitor,
                __variant::__get_alt::<4, _, _, _, _>(__vs).__value.p(),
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
            __throw_bad_variant_access(c"std::visit: variant is valueless".p());
        }
    }
}
