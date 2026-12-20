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

use crate::lib::__fwd::variant::variant_npos;
use crate::lib::__memory::construct_at::{
    __Cr___construct_at_T_in_place_index_t_0_ref_ElementOfImplCorpusTyp_92a97,
    __Cr___construct_at_T_in_place_index_t_1_ref_list_ff33_ref_43_ed6f3,
    __Cr___construct_at_T_in_place_index_t_2_ref_list_tuple_i8_ref_43_80c23,
    __Cr___construct_at_T_in_place_index_t_3_ref_T_43_97085, __construct_at___union_1_0_monostate_959e_ptr,
};
use crate::lib::__type_traits::invoke::{
    __Cr___invoke_Lambda_ref_T_88_19dff, __Cr___invoke_Lambda_ref_T_88_500c7, __Cr___invoke_Lambda_ref_T_88_b054f,
    __Cr___invoke_Lambda_ref_T_88_b0a05, __Cr___invoke_Lambda_ref_T_88_ebe9f, __Cr___invoke_Lambda_ref_T_88_f43e9,
    __Cr___invoke_Lambda_ref_T_88_fd9f5, __Cr___invoke_Lambda_ref___alt_0_monostate_ref_88_c21c5,
    __Cr___invoke_Lambda_ref___alt_0_monostate_ref_88_c8fb7, __Cr___invoke_Lambda_ref___alt_1_82e1_ref_88_11227,
    __Cr___invoke_Lambda_ref___alt_1_82e1_ref_88_6d07b, __Cr___invoke_Lambda_ref___alt_2_list_tuple_i8_ref_88_9992b,
    __Cr___invoke_Lambda_ref___alt_2_list_tuple_i8_ref_88_b85b9,
    __invoke_Lambda_ref___alt_0_ElementOfImplCorpusType_ref_, __invoke_Lambda_ref___alt_1_usize_ref_88,
    __invoke_Lambda_ref___alt_2_f64_ref_88,
};
use crate::lib::__utility::in_place::{in_place, in_place_index_t, in_place_t};
use crate::lib::__variant::monostate::monostate;
use crate::lib::__vector::vector::{__Cr_vector_Edge_d92ad, vector_ASTNode, vector_IRObject, vector_JsType, vector_u16};
use crate::lib::initializer_list::initializer_list;
use crate::lib::list::{list_CopyableAny, list_c801, list_ff33, list_tuple_i8, list_tuple_string_CopyableAny};
use crate::lib::string::basic_string;
use crate::lib::tuple::{__Cr_tuple_39ed7, tuple_4b37, tuple_7018, tuple_7caf, tuple_cefd, tuple_f893};
use crate::lib::variant::{
    __Cr___farray_fn_2_929a3, __Cr___farray_fn_2_b0dc8, __Cr___farray_fn_2_b1117, __Cr___farray_fn_3_2d0cd,
    __Cr___farray_fn_3_309c6, __Cr___farray_fn_3_41682, __Cr___farray_fn_3_4dbe2, __Cr___farray_fn_3_a33bd,
    __Cr___farray_fn_3_a5579, __Cr___farray_fn_3_a8f36, __Cr___farray_fn_3_b1583, __Cr___farray_fn_3_b4c5c,
    __Cr___farray_fn_3_c67c0, __Cr___farray_fn_3_d6db3, __Cr___farray_fn_3_df8d5, __Cr___farray_fn_3_e223c,
    __Cr___farray_fn_3_f07a3, __Cr___farray_fn_3_ff923, __Cr___farray_fn_4_24f1f, __Cr___farray_fn_4_4c57a,
    __Cr___farray_fn_4_5c892, __Cr___farray_fn_4_7be99, __Cr___farray_fn_4_a2481, __Cr___farray_fn_4_bb9ee,
    __Cr___farray_fn_4_be02c, __Cr___farray_fn_4_de1dc, __Cr___farray_fn_4_e2eea, __Cr___farray_fn_5_2eacb,
    __Cr___farray_fn_5_3b970, __Cr___farray_fn_5_d1dfe, __Cr___holds_alternative_T_1340_34c41,
    __Cr___holds_alternative_T_1340_39689, __Cr___holds_alternative_T_1340_a5585,
    __Cr___holds_alternative_T_1340_d75c1, __Cr_get_T_1362_0bc79, __Cr_get_T_1362_c6f39, __Cr_get_T_1378_1c6b7,
    __Cr_get_T_1378_52a39, __Cr_get_T_1378_a4a37, __access___base, __access___union, __access___variant, __alt,
    __alt_0_3cbf, __alt_0_tuple_ElementOfImplCorpusType, __alt_1_3b78, __alt_1_67f6, __alt_1_tuple_list_CopyableAny,
    __alt_2_56a9, __alt_2_81b2, __alt_3_string, __assignment_0557, __assignment_09bf, __assignment_4429,
    __assignment_4ba6, __assignment_5254, __assignment_5254___generic_assign_dbd6_Lambda, __assignment_60f8,
    __assignment_7871, __assignment_7f76, __assignment_8063, __assignment_93cb, __assignment_a117,
    __assignment_a117___generic_assign_5ec1_Lambda, __assignment_a117___generic_assign_d70a_Lambda, __assignment_fcfa,
    __base_0_668b, __base_0_NumType_RefType, __base_0_af66, __base_0_f023, __base_0_i8_ElementOfImplCorpusType,
    __base_1_2ded, __base_1_49a7, __base_1_9e50, __base_1_9fc3, __base_1_CopyableAny_5146, __base_1_CopyableAny_c312,
    __base_1_FunctionType_a40a, __base_1_monostate_dce1, __copy_assignment_0dc8, __copy_assignment_1449,
    __copy_assignment_1663, __copy_assignment_20e7, __copy_assignment_6f27, __copy_assignment_8804,
    __copy_assignment_920f, __copy_assignment_9e38, __copy_assignment_9ed2, __copy_assignment_aea7,
    __copy_assignment_de91, __copy_assignment_e846, __copy_assignment_f28d, __copy_constructor_2dd0,
    __copy_constructor_822d, __ctor_3463, __ctor_5be1, __ctor_5be1___generic_construct_2e81_Lambda,
    __ctor_5be1___generic_construct_7c08_Lambda, __ctor_659e, __ctor_659e___generic_construct_db0e_Lambda,
    __ctor_659e___generic_construct_e9f4_Lambda, __ctor_7157, __ctor_7157___generic_construct_05c6_Lambda,
    __ctor_7157___generic_construct_bcd9_Lambda, __ctor_97bb, __ctor_9966, __ctor_9966___generic_construct_15e9_Lambda,
    __ctor_9966___generic_construct_f2bf_Lambda, __ctor_9bd8, __ctor_aca6, __ctor_aca6___generic_construct_1a17_Lambda,
    __ctor_aca6___generic_construct_9479_Lambda, __ctor_c3ab, __ctor_c3ab___generic_construct_7013_Lambda,
    __ctor_c3ab___generic_construct_f304_Lambda, __ctor_d71c, __ctor_d71c___generic_construct_c408_Lambda,
    __ctor_d71c___generic_construct_ea7e_Lambda, __ctor_fefc, __ctor_fefc___generic_construct_30a9_Lambda,
    __ctor_fefc___generic_construct_9641_Lambda, __dtor_7f1e, __dtor_7f1e___destroy_Lambda, __dtor___destroy_Lambda,
    __dtor_fdc2, __holds_alternative_variant_09ab_ref, __holds_alternative_variant_1f78_ref,
    __holds_alternative_variant_37e9_ref, __holds_alternative_variant_NumType_RefType_ref,
    __holds_alternative_variant_ede0_ref, __holds_alternative_variant_monostate_usize_0d8c_ref, __impl_49a2,
    __impl_5027, __impl_5eb5, __impl_CopyableAny_3f19, __impl_CopyableAny_94ea, __impl_FunctionType_e8f2,
    __impl_NumType_RefType, __impl_a508, __impl_bc6e, __impl_e2d6, __impl_i8_ElementOfImplCorpusType,
    __impl_monostate_2404, __move_assignment_1325, __move_assignment_134b, __move_assignment_17a5,
    __move_assignment_59b4, __move_assignment_601e, __move_assignment_6aa1, __move_assignment_7272,
    __move_assignment_81cc, __move_assignment_a907, __move_assignment_bfff, __move_assignment_f1d8,
    __move_assignment_fa7f, __move_assignment_fd60, __move_constructor_1163, __move_constructor_b07c,
    __throw_bad_variant_access, __traits_296e, __traits_4550, __traits_4b88, __traits_7b04, __traits_CopyableAny_2370,
    __traits_CopyableAny_afc7, __traits_FunctionType_17e1, __traits_e027, __traits_monostate_25bd, __union_0_0_47b5,
    __union_0_0_GenericKind_u32, __union_0_0_i8_ElementOfImplCorpusType, __union_0_1_4488, __union_1_0_19a5,
    __union_1_0_48b1, __union_1_0_CopyableAny_6f70, __union_1_0_FunctionType_3b3d, __union_1_0_a1c4,
    __union_1_0_monostate_959e, __union_1_1_1539, __union_1_1_176d, __union_1_1_CopyableAny_8b23,
    __union_1_1_StructType_ArrayType, __union_1_1_a35c, __union_1_1_a5a8, __union_1_1_deed, __union_1_1_usize_f64_07af,
    __union_1_1_vector_Edge_vector_ASTNode, __union_1_2_0fdc, __union_1_2_ArrayType,
    __union_1_2_CopyableAny_CopyableAny, __union_1_2_f64_string_vector_IRObject, __union_1_2_fcb4,
    __union_1_2_list_tuple_i8_vector_u16, __union_1_2_list_tuple_i8_vector_u8, __union_1_2_vector_ASTNode,
    __union_1_3_CopyableAny, __union_1_3_string_vector_IRObject, __union_1_3_vector_u16, __union_1_3_vector_u8,
    __union_1_4_vector_IRObject, __valueless_t, __variant_detail___assignment_9978_c9978,
    __variant_detail___copy_constructor_de01d, __variant_detail___copy_constructor_f4995,
    __variant_detail___dtor_c42bd, __variant_detail___dtor_ec50d, __variant_detail___move_constructor_0d429,
    __variant_detail___move_constructor_6a859, __variant_detail___traits_1b87b, __visitation___base,
    __visitation___base___dispatcher_0b739, __visitation___base___dispatcher_281e9, variant_00fe, variant_37e9,
    variant_CopyableAny_dc04, variant_CopyableAny_f486, variant_FunctionType_a37b, variant_GenericKind_u32,
    variant_d3fa, variant_e1d0, variant_ede0, variant_i8_ElementOfImplCorpusType, variant_monostate_0335,
};
use crate::src::copies::lib::__utility::in_place::{in_place_index_0, in_place_index_1, in_place_index_2, in_place_index_3};
use crate::src::wasm::value_type::{GenericKind, RefTypeKind, ValueType};
use crate::test_::unittests::copies::lib::__memory::construct_at::{
    __construct_at_0144, __construct_at_04e7, __construct_at_093f, __construct_at_0b0d, __construct_at_0fc9,
    __construct_at_1094, __construct_at_10cd, __construct_at_1663, __construct_at_18f0, __construct_at_28c0,
    __construct_at_2a87, __construct_at_2ec4, __construct_at_2ef6, __construct_at_3281, __construct_at_3b8e,
    __construct_at_3d2c, __construct_at_45ef, __construct_at_4eba, __construct_at_50f2, __construct_at_5139,
    __construct_at_612d, __construct_at_625f, __construct_at_649d, __construct_at_6616, __construct_at_6de9,
    __construct_at_8122, __construct_at_84aa, __construct_at_8653, __construct_at_885e, __construct_at_89ca,
    __construct_at_8b71, __construct_at_8d40, __construct_at_92b6, __construct_at_93bf, __construct_at_9b85,
    __construct_at_9e41, __construct_at_a033, __construct_at_a0df, __construct_at_a24e, __construct_at_a4af,
    __construct_at_a9ef, __construct_at_afce, __construct_at_b1aa, __construct_at_b8f0, __construct_at_c01d,
    __construct_at_c10f, __construct_at_cc91, __construct_at_d27d, __construct_at_d56f, __construct_at_de23,
    __construct_at_e0c2, __construct_at_f08a, __construct_at_f65e, __construct_at_fe4f,
};
use crate::test_::unittests::copies::lib::__type_traits::invoke::{
    __Cr___invoke_Lambda_ArrayType_ref_Lambda_ref_ArrayType_ref_88_08118,
    __Cr___invoke_Lambda_ArrayType_ref_Lambda_ref_ArrayType_ref_88_0ff03,
    __Cr___invoke_Lambda_ArrayType_ref_Lambda_ref_ArrayType_ref_88_38ec8,
    __Cr___invoke_Lambda_ArrayType_ref_Lambda_ref_ArrayType_ref_88_48e27,
    __Cr___invoke_Lambda_ArrayType_ref_Lambda_ref_ArrayType_ref_88_744ff,
    __Cr___invoke_Lambda_ArrayType_ref_Lambda_ref_ArrayType_ref_88_cfa33,
    __Cr___invoke_Lambda_FunctionType_ref_Lambda_ref_FunctionType_ref_88_4da3d,
    __Cr___invoke_Lambda_FunctionType_ref_Lambda_ref_FunctionType_ref_88_79bf2,
    __Cr___invoke_Lambda_FunctionType_ref_Lambda_ref_FunctionType_ref_88_83f8b,
    __Cr___invoke_Lambda_FunctionType_ref_Lambda_ref_FunctionType_ref_88_b0ccb,
    __Cr___invoke_Lambda_FunctionType_ref_Lambda_ref_FunctionType_ref_88_cbc63,
    __Cr___invoke_Lambda_FunctionType_ref_Lambda_ref_FunctionType_ref_88_d37a2,
    __Cr___invoke_Lambda_NumType_ref_Lambda_ref_NumType_ref_88_1764f,
    __Cr___invoke_Lambda_NumType_ref_Lambda_ref_NumType_ref_88_3b3ff,
    __Cr___invoke_Lambda_NumType_ref_Lambda_ref_NumType_ref_88_ef753,
    __Cr___invoke_Lambda_RefType_ref_Lambda_ref_RefType_ref_88_8763d,
    __Cr___invoke_Lambda_RefType_ref_Lambda_ref_RefType_ref_88_ea2cd,
    __Cr___invoke_Lambda_RefType_ref_Lambda_ref_RefType_ref_88_f4c86,
    __Cr___invoke_Lambda_StructType_ref_Lambda_ref_StructType_ref_88_0aa1e,
    __Cr___invoke_Lambda_StructType_ref_Lambda_ref_StructType_ref_88_2f34c,
    __Cr___invoke_Lambda_StructType_ref_Lambda_ref_StructType_ref_88_37692,
    __Cr___invoke_Lambda_StructType_ref_Lambda_ref_StructType_ref_88_47def,
    __Cr___invoke_Lambda_StructType_ref_Lambda_ref_StructType_ref_88_8b86b,
    __Cr___invoke_Lambda_StructType_ref_Lambda_ref_StructType_ref_88_a0a41,
    __Cr___invoke_Lambda___alt_0_CopyableAny_Lambda_ref___alt_0_CopyableAny_ref_88_a679d,
    __Cr___invoke_Lambda___alt_0_CopyableAny_Lambda_ref___alt_0_CopyableAny_ref_88_f7927,
    __Cr___invoke_Lambda___alt_0_CopyableAny_ref_Lambda_ref___alt_0_CopyableAny_ref_88_8ec8e,
    __Cr___invoke_Lambda___alt_0_CopyableAny_ref_Lambda_ref___alt_0_CopyableAny_ref_88_e4cd6,
    __Cr___invoke_Lambda___alt_0_FunctionType_ref_Lambda_ref___alt_0_FunctionType_ref_88_0761d,
    __Cr___invoke_Lambda___alt_0_FunctionType_ref_Lambda_ref___alt_0_FunctionType_ref_88_5e97a,
    __Cr___invoke_Lambda___alt_1_StructType_ref_Lambda_ref___alt_1_StructType_ref_88_b48b8,
    __Cr___invoke_Lambda___alt_1_StructType_ref_Lambda_ref___alt_1_StructType_ref_88_d1cb8,
    __Cr___invoke_Lambda_vector_ASTNode_ref_Lambda_ref_vector_ASTNode_ref_88_1d0d4,
    __Cr___invoke_Lambda_vector_ASTNode_ref_Lambda_ref_vector_ASTNode_ref_88_7e0f3,
    __invoke_BinaryOutputVisitor_f64_ref, __invoke_BinaryOutputVisitor_string_ref,
    __invoke_BinaryOutputVisitor_usize_ref, __invoke_Lambda_0ab0, __invoke_Lambda_125d, __invoke_Lambda_138a,
    __invoke_Lambda_1526, __invoke_Lambda_2149, __invoke_Lambda_23b7, __invoke_Lambda_28a3, __invoke_Lambda_2e77,
    __invoke_Lambda_34fd, __invoke_Lambda_3bdb, __invoke_Lambda_714c, __invoke_Lambda_74b2, __invoke_Lambda_75ce,
    __invoke_Lambda_785e, __invoke_Lambda_924b, __invoke_Lambda_92dc, __invoke_Lambda___alt_0_FunctionType,
    __invoke_Lambda___alt_1_CopyableAny, __invoke_Lambda___alt_1_CopyableAny_ref, __invoke_Lambda___alt_1_StructType,
    __invoke_Lambda___alt_1_vector_Edge, __invoke_Lambda___alt_1_vector_Edge_ref, __invoke_Lambda___alt_2_ArrayType,
    __invoke_Lambda___alt_2_ArrayType_ref, __invoke_Lambda___alt_2_CopyableAny,
    __invoke_Lambda___alt_2_CopyableAny_ref, __invoke_Lambda___alt_2_vector_ASTNode,
    __invoke_Lambda___alt_3_CopyableAny, __invoke_Lambda___alt_3_CopyableAny_ref, __invoke_Lambda___alt_3_string,
    __invoke_Lambda___alt_3_string_ref, __invoke_Lambda___alt_3_vector_u16_ref, __invoke_Lambda___alt_3_vector_u8_ref,
    __invoke_Lambda___alt_4_vector_IRObject, __invoke_Lambda_a086, __invoke_Lambda_b2ce, __invoke_Lambda_c0e8,
    __invoke_Lambda_c6b0, __invoke_Lambda_d597, __invoke_Lambda_e16a, __invoke_Lambda_e3be, __invoke_Lambda_e4ff,
    __invoke_Lambda_ef1c, __invoke_Lambda_efe4, __invoke_Lambda_f1b4, __invoke_Lambda_f22a, __invoke_Lambda_f9aa,
    __invoke_Lambda_fcdf, __invoke_Lambda_feac, __invoke_OutputVisitor_3d38, __invoke_OutputVisitor_f64_ref,
    __invoke_OutputVisitor_string_ref, __invoke_OutputVisitor_usize_ref, __invoke_d655, __invoke_fddd,
};
use crate::test_::unittests::copies::lib::__utility::in_place::in_place_index_4;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{
    ArrayType, FieldType_Print_Lambda, FunctionType, NumType, RefType, StructType, SubType_BuildType_Lambda,
    SubType_CanonicalizeIndexes_Lambda, SubType_Fixup_Lambda_447, SubType_Fixup_Lambda_456,
    SubType_ref_type_kind_Lambda, ValType, ValType_Print_Lambda, ValType_value_type_Lambda, op_shl_Lambda,
};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::{
    ASTNode, ASTNode_NodeCount_Lambda, GroupElementByASTType_Lambda,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::RegexpDFA_Edge;
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::{BinaryOutputVisitor, IRObject, OutputVisitor};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __traits_monostate_usize_26d2 {
    pub _empty: u8,
}

impl __access___union {
    #[inline]
    pub unsafe fn __get_alt_35db(
        __v: *const __union_1_0_CopyableAny_8e33,
        p2: in_place_index_t<0>,
    ) -> *const __alt<0, CopyableAny> {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_0448(
        __v: *const __union_1_0_monostate_3ca4,
        p2: in_place_index_t<0>,
    ) -> *const __alt<0, monostate> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_df75(__v: *const __union_1_0_88a5, p2: in_place_index_t<0>) -> *const __alt<0, tuple_4b37> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_f44b(
        __v: *const __union_1_1_StructType_ArrayType,
        p2: in_place_index_t<0>,
    ) -> *const __alt<1, StructType> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_dfb9(
        __v: *mut __union_1_0_monostate_3ca4,
        p2: in_place_index_t<0>,
    ) -> *mut __alt<0, monostate> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_41fa(
        __v: *const __union_1_0_CopyableAny_8e33,
        p2: in_place_index_t<1>,
    ) -> *const __alt<1, CopyableAny> {
        Self::__access___get_alt_T_in_place_index_t_0_476_e9de9::<
            1,
            CopyableAny,
            CopyableAny,
            CopyableAny,
            __union_1_2_CopyableAny_CopyableAny,
        >((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_1f73(
        __v: *const __union_1_0_CopyableAny_8e33,
        p2: in_place_index_t<2>,
    ) -> *const __alt<2, CopyableAny> {
        Self::__access___get_alt_T_in_place_index_t_1_481_1bcf9::<CopyableAny, CopyableAny, CopyableAny>(
            (*__v).__tail(),
            in_place_index_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_bc81(
        __v: *const __union_1_0_CopyableAny_8e33,
        p2: in_place_index_t<3>,
    ) -> *const __alt<3, CopyableAny> {
        Self::__access___get_alt_T_in_place_index_t_2_481_b1e6f::<CopyableAny, CopyableAny, CopyableAny>(
            (*__v).__tail(),
            in_place_index_2,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_a9cd(
        __v: *const __union_1_0_monostate_3ca4,
        p2: in_place_index_t<1>,
    ) -> *const __alt<1, usize> {
        Self::__access___get_alt_T_in_place_index_t_0_476_8b569::<
            1,
            f64,
            basic_string<i8>,
            IRObject,
            __union_1_2_f64_string_vector_IRObject,
        >(&raw const (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_1dd4(
        __v: *const __union_1_0_monostate_3ca4,
        p2: in_place_index_t<2>,
    ) -> *const __alt<2, f64> {
        Self::__get_alt_6eeb(&raw const (*__v).__tail, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_4044(
        __v: *const __union_1_0_monostate_3ca4,
        p2: in_place_index_t<3>,
    ) -> *const __alt_3_string {
        Self::__get_alt_4d92(&raw const (*__v).__tail, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_923c(
        __v: *const __union_1_0_monostate_3ca4,
        p2: in_place_index_t<4>,
    ) -> *const __alt<4, vector_IRObject> {
        Self::__get_alt_a56f(&raw const (*__v).__tail, in_place_index_3)
    }

    #[inline]
    pub unsafe fn __get_alt_d7a4(__v: *const __union_1_0_88a5, p2: in_place_index_t<1>) -> *const __alt_1_67f6 {
        Self::__access___get_alt_T_in_place_index_t_0_476_8b5db::<
            1,
            __Cr_tuple_39ed7<list_c801>,
            __Cr_tuple_39ed7<tuple_f893>,
            2,
            3,
        >((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_da79(__v: *const __union_1_0_88a5, p2: in_place_index_t<2>) -> *const __alt_2_56a9 {
        Self::__access___get_alt_T_in_place_index_t_1_481_f9879::<
            1,
            __Cr_tuple_39ed7<list_c801>,
            __Cr_tuple_39ed7<tuple_f893>,
            2,
            3,
        >((*__v).__tail(), in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_d853(
        __v: *const __union_1_0_FunctionType_3b3d,
        p2: in_place_index_t<1>,
    ) -> *const __alt<1, StructType> {
        Self::__get_alt_f44b((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_600f(
        __v: *const __union_1_0_FunctionType_3b3d,
        p2: in_place_index_t<2>,
    ) -> *const __alt<2, ArrayType> {
        Self::__get_alt_fcdc((*__v).__tail(), in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_6eeb(
        __v: *const __union_1_1_usize_f64_07af,
        p2: in_place_index_t<1>,
    ) -> *const __alt<2, f64> {
        Self::__access___get_alt_T_in_place_index_t_0_476_7310b::<2, f64, basic_string<i8>, vector_IRObject, 3, 4, 5>(
            &raw const (*__v).__tail,
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_4d92(
        __v: *const __union_1_1_usize_f64_07af,
        p2: in_place_index_t<2>,
    ) -> *const __alt_3_string {
        Self::__access___get_alt_T_in_place_index_t_1_481_2013f::<2, f64, basic_string<i8>, vector_IRObject, 3, 4, 5>(
            &raw const (*__v).__tail,
            in_place_index_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_a56f(
        __v: *const __union_1_1_usize_f64_07af,
        p2: in_place_index_t<3>,
    ) -> *const __alt<4, vector_IRObject> {
        Self::__access___get_alt_T_in_place_index_t_2_481_b5e09::<2, f64, basic_string<i8>, vector_IRObject, 3, 4, 5>(
            &raw const (*__v).__tail,
            in_place_index_2,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_fcdc(
        __v: *const __union_1_1_StructType_ArrayType,
        p2: in_place_index_t<1>,
    ) -> *const __alt<2, ArrayType> {
        Self::__access___get_alt_T_in_place_index_t_0_476_99719::<2, ArrayType, 3>((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_10b0(__v: *const __union_0_0_47b5, p2: in_place_index_t<1>) -> *const __alt<1, usize> {
        Self::__access___get_alt_T_in_place_index_t_0_476_72c05::<1, ElementOfImplCorpusType, tuple_cefd, 2, 3>(
            &raw const (*__v).__tail,
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_f7ea(__v: *const __union_0_0_47b5, p2: in_place_index_t<2>) -> *const __alt<2, tuple_cefd> {
        Self::__access___get_alt_T_in_place_index_t_1_481_89ea9::<1, ElementOfImplCorpusType, tuple_cefd, 2, 3>(
            &raw const (*__v).__tail,
            in_place_index_1,
        )
    }
}

impl __access___base {
    #[inline]
    pub unsafe fn __get_alt_0_46a7(__v: *const __base_1_CopyableAny_c312) -> *const __alt<0, CopyableAny> {
        __access___union::__get_alt_35db(&raw const (*__v).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_3463(__v: *const __base_1_monostate_a896) -> *const __alt<0, monostate> {
        __access___union::__get_alt_0448(&raw const (*__v).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_1782(__v: *const __base_1_2ded) -> *const __alt<0, tuple_4b37> {
        __access___union::__get_alt_df75(&raw const (*__v).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_139a(__v: *const __base_1_9fc3) -> *const __alt<0, tuple_7018> {
        __access___union::__access___get_alt_T_in_place_index_t_0_476_0563b::<0, tuple_7018, tuple_7018, 1, 2>(
            &raw const (*__v).__data,
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_0_6578(__v: *const __base_1_FunctionType_a40a) -> *const __alt<0, FunctionType> {
        __access___union::__access___get_alt_T_in_place_index_t_0_476_e9de9::<
            0,
            FunctionType,
            StructType,
            ArrayType,
            __union_1_1_StructType_ArrayType,
        >(&raw const (*__v).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_ddff(__v: *const __impl_CopyableAny_94ea) -> *const __alt<0, CopyableAny> {
        __access___union::__get_alt_35db(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_0_8883(__v: *const __impl_a508) -> *const __alt<0, ElementOfImplCorpusType> {
        __access___union::__access___get_alt_T_in_place_index_t_0_476_cfadd::<
            ElementOfImplCorpusType,
            ElementOfImplCorpusType,
            tuple_cefd,
            __union_0_1_4488,
        >(&raw const (*(__v as *const __base_0_af66)).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_1d54(__v: *const __impl_monostate_usize_382a) -> *const __alt<0, monostate> {
        __access___union::__get_alt_0448(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_0_b591(__v: *const __impl_5eb5) -> *const __alt_0_tuple_ElementOfImplCorpusType {
        __access___union::__access___get_alt_T_in_place_index_t_0_476_72c05::<
            0,
            __Cr_tuple_39ed7<usize>,
            tuple_7caf,
            1,
            2,
        >(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_858b(__v: *const __impl_e2d6) -> *const __alt<0, tuple_4b37> {
        __access___union::__get_alt_df75(&raw const (*(__v as *const __base_1_2ded)).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_c96b(__v: *const __impl_5f4a) -> *const __alt<0, tuple_7018> {
        __access___union::__access___get_alt_T_in_place_index_t_0_476_0563b::<0, tuple_7018, tuple_7018, 1, 2>(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_0_a1ff(__v: *const __impl_bc6e) -> *const __alt_0_3cbf {
        __access___union::__access___get_alt_T_in_place_index_t_0_476_366a5::<
            0,
            __Cr_tuple_39ed7<variant_09ab>,
            __Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>,
            1,
            2,
        >(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_9159(__v: *const __impl_FunctionType_e8f2) -> *const __alt<0, FunctionType> {
        __access___union::__access___get_alt_T_in_place_index_t_0_476_e9de9::<
            0,
            FunctionType,
            StructType,
            ArrayType,
            __union_1_1_StructType_ArrayType,
        >(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_9b6d(__v: *mut __assignment_7f76) -> *mut __alt<0, i8> {
        __access___union::__access___get_alt_T_in_place_index_t_0_476_75f71::<0, i8, ElementOfImplCorpusType, 1, 2>(
            &raw mut (*__v).base.base.base.base.base.__data,
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_0_c26a(__v: *mut __assignment_4429) -> *mut __alt<0, CopyableAny> {
        __access___union::__access___get_alt___union_1_0_CopyableAny_8e33_ref_in_place_index_b6b75(
            &raw mut (*__v).base.base.base.base.base.__data,
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_0_5ff8(__v: *mut __assignment_60f8) -> *mut __alt<0, tuple_7018> {
        __access___union::__access___get_alt_T_in_place_index_t_0_476_0d447::<0, tuple_7018, tuple_7018, __union_1_1_1539>(
            &raw mut (*__v).base.base.base.base.base.__data,
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_0_7ef9(__v: *mut __assignment_5254) -> *mut __alt<0, FunctionType> {
        __access___union::__access___get_alt_T_in_place_index_t_0_476_e4355::<
            0,
            FunctionType,
            StructType,
            ArrayType,
            __union_1_1_StructType_ArrayType,
        >(&raw mut (*__v).base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_21db(__v: *mut __base_1_monostate_a896) -> *mut __alt<0, monostate> {
        __access___union::__get_alt_dfb9(&raw mut (*__v).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_cc62(__v: *mut __impl_CopyableAny_94ea) -> *mut __alt<0, CopyableAny> {
        __access___union::__access___get_alt___union_1_0_CopyableAny_8e33_ref_in_place_index_b6b75(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_0_e904(__v: *mut __impl_CopyableAny_3f19) -> *mut __alt<0, CopyableAny> {
        __access___union::__access___get_alt_T_in_place_index_t_0_476_968cf::<
            0,
            CopyableAny,
            __Cr_tuple_39ed7<list_CopyableAny>,
            __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
            1,
            2,
            3,
        >(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_f1b6(__v: *mut __impl_5eb5) -> *mut __alt_0_tuple_ElementOfImplCorpusType {
        __access___union::__access___get_alt_T_in_place_index_t_0_476_75f71::<
            0,
            __Cr_tuple_39ed7<usize>,
            tuple_7caf,
            1,
            2,
        >(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_3ba4(__v: *mut __impl_e2d6) -> *mut __alt<0, tuple_4b37> {
        __access___union::__get_alt___union_1_0_88a5_ref_in_place_index_t_0_476(
            &raw mut (*(__v as *mut __base_1_2ded)).__data,
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_0_aeb1(__v: *mut __impl_5f4a) -> *mut __alt<0, tuple_7018> {
        __access___union::__access___get_alt_T_in_place_index_t_0_476_0d447::<0, tuple_7018, tuple_7018, __union_1_1_1539>(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_0_6370(__v: *mut __impl_FunctionType_e8f2) -> *mut __alt<0, FunctionType> {
        __access___union::__access___get_alt_T_in_place_index_t_0_476_e4355::<
            0,
            FunctionType,
            StructType,
            ArrayType,
            __union_1_1_StructType_ArrayType,
        >(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_1_850e(__v: *const __base_1_CopyableAny_c312) -> *const __alt<1, CopyableAny> {
        __access___union::__get_alt_41fa(&raw const (*__v).__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_4910(__v: *const __base_1_monostate_a896) -> *const __alt<1, usize> {
        __access___union::__get_alt_a9cd(&raw const (*__v).__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_91ee(__v: *const __base_1_2ded) -> *const __alt_1_67f6 {
        __access___union::__get_alt_d7a4(&raw const (*__v).__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_ab28(__v: *const __base_1_9fc3) -> *const __alt<1, tuple_7018> {
        __access___union::__access___get_alt_T_in_place_index_t_1_481_7bd6f::<0, tuple_7018, tuple_7018, 1, 2>(
            &raw const (*__v).__data,
            in_place_index_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_1_6d48(__v: *const __base_1_FunctionType_a40a) -> *const __alt<1, StructType> {
        __access___union::__get_alt_d853(&raw const (*__v).__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_bd2e(__v: *const __impl_CopyableAny_94ea) -> *const __alt<1, CopyableAny> {
        __access___union::__get_alt_41fa(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_1_7cb2(__v: *const __impl_a508) -> *const __alt<1, usize> {
        __access___union::__get_alt_10b0(&raw const (*(__v as *const __base_0_af66)).__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_6cf6(__v: *const __impl_monostate_usize_382a) -> *const __alt<1, usize> {
        __access___union::__get_alt_a9cd(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_1_ef4e(__v: *const __impl_5eb5) -> *const __alt<1, tuple_7caf> {
        __access___union::__access___get_alt_T_in_place_index_t_1_481_89ea9::<
            0,
            __Cr_tuple_39ed7<usize>,
            tuple_7caf,
            1,
            2,
        >(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_3ba6(__v: *const __impl_e2d6) -> *const __alt_1_67f6 {
        __access___union::__get_alt_d7a4(&raw const (*(__v as *const __base_1_2ded)).__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_0770(__v: *const __impl_5f4a) -> *const __alt<1, tuple_7018> {
        __access___union::__access___get_alt_T_in_place_index_t_1_481_7bd6f::<0, tuple_7018, tuple_7018, 1, 2>(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_1_781b(__v: *const __impl_bc6e) -> *const __alt_1_3b78 {
        __access___union::__access___get_alt_T_in_place_index_t_1_481_a9233::<
            0,
            __Cr_tuple_39ed7<variant_09ab>,
            __Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>,
            1,
            2,
        >(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_09c2(__v: *const __impl_FunctionType_e8f2) -> *const __alt<1, StructType> {
        __access___union::__get_alt_d853(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_1_f375(__v: *mut __assignment_7f76) -> *mut __alt<1, usize> {
        __access___union::__access___get_alt_T_in_place_index_t_1_481_072cf::<0, i8, ElementOfImplCorpusType, 1, 2>(
            &raw mut (*__v).base.base.base.base.base.__data,
            in_place_index_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_1_dfa9(__v: *mut __assignment_4429) -> *mut __alt<1, CopyableAny> {
        __access___union::__access___get_alt___union_1_0_CopyableAny_8e33_ref_in_place_index_95995(
            &raw mut (*__v).base.base.base.base.base.__data,
            in_place_index_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_1_6ad5(__v: *mut __assignment_09bf) -> *mut __alt<1, usize> {
        __access___union::__access___get_alt___union_1_0_monostate_3ca4_ref_in_place_index_t_04833(
            &raw mut (*__v).base.base.base.base.base.__data,
            in_place_index_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_1_6717(__v: *mut __assignment_60f8) -> *mut __alt<1, tuple_7018> {
        __access___union::__access___get_alt_T_in_place_index_t_1_481_74113::<0, tuple_7018, tuple_7018, 1, 2>(
            &raw mut (*__v).base.base.base.base.base.__data,
            in_place_index_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_1_058f(__v: *mut __assignment_5254) -> *mut __alt<1, StructType> {
        __access___union::__access___get_alt___union_1_0_FunctionType_3b3d_ref_in_place_inde_91d57(
            &raw mut (*__v).base.base.base.base.base.__data,
            in_place_index_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_1_9386(__v: *mut __base_1_monostate_a896) -> *mut __alt<1, usize> {
        __access___union::__access___get_alt___union_1_0_monostate_3ca4_ref_in_place_index_t_04833(
            &raw mut (*__v).__data,
            in_place_index_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_1_4e60(__v: *mut __impl_CopyableAny_94ea) -> *mut __alt<1, CopyableAny> {
        __access___union::__access___get_alt___union_1_0_CopyableAny_8e33_ref_in_place_index_95995(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_1_111b(__v: *mut __impl_monostate_usize_382a) -> *mut __alt<1, usize> {
        __access___union::__access___get_alt___union_1_0_monostate_3ca4_ref_in_place_index_t_04833(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_1_00bd(__v: *mut __impl_5eb5) -> *mut __alt<1, tuple_7caf> {
        __access___union::__access___get_alt_T_in_place_index_t_1_481_072cf::<
            0,
            __Cr_tuple_39ed7<usize>,
            tuple_7caf,
            1,
            2,
        >(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_bbf7(__v: *mut __impl_e2d6) -> *mut __alt_1_67f6 {
        __access___union::__get_alt___union_1_0_88a5_ref_in_place_index_t_1_481(
            &raw mut (*(__v as *mut __base_1_2ded)).__data,
            in_place_index_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_1_49a8(__v: *mut __impl_5f4a) -> *mut __alt<1, tuple_7018> {
        __access___union::__access___get_alt_T_in_place_index_t_1_481_74113::<0, tuple_7018, tuple_7018, 1, 2>(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_1_69e4(__v: *mut __impl_FunctionType_e8f2) -> *mut __alt<1, StructType> {
        __access___union::__access___get_alt___union_1_0_FunctionType_3b3d_ref_in_place_inde_91d57(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_2_1395(__v: *const __base_1_CopyableAny_c312) -> *const __alt<2, CopyableAny> {
        __access___union::__get_alt_1f73(&raw const (*__v).__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_4839(__v: *const __base_1_monostate_a896) -> *const __alt<2, f64> {
        __access___union::__get_alt_1dd4(&raw const (*__v).__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_1e17(__v: *const __base_1_2ded) -> *const __alt_2_56a9 {
        __access___union::__get_alt_da79(&raw const (*__v).__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_e49e(__v: *const __base_1_FunctionType_a40a) -> *const __alt<2, ArrayType> {
        __access___union::__get_alt_600f(&raw const (*__v).__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_1c14(__v: *const __impl_CopyableAny_94ea) -> *const __alt<2, CopyableAny> {
        __access___union::__get_alt_1f73(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_2,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_2_55cd(__v: *const __impl_a508) -> *const __alt<2, tuple_cefd> {
        __access___union::__get_alt_f7ea(&raw const (*(__v as *const __base_0_af66)).__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_e6f8(__v: *const __impl_monostate_usize_382a) -> *const __alt<2, f64> {
        __access___union::__get_alt_1dd4(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_2,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_2_07cd(__v: *const __impl_e2d6) -> *const __alt_2_56a9 {
        __access___union::__get_alt_da79(&raw const (*(__v as *const __base_1_2ded)).__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_2d42(__v: *const __impl_FunctionType_e8f2) -> *const __alt<2, ArrayType> {
        __access___union::__get_alt_600f(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_2,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_2_e918(__v: *mut __assignment_4429) -> *mut __alt<2, CopyableAny> {
        __access___union::__access___get_alt___union_1_0_CopyableAny_8e33_ref_in_place_index_64fc3(
            &raw mut (*__v).base.base.base.base.base.__data,
            in_place_index_2,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_2_c2bf(__v: *mut __assignment_09bf) -> *mut __alt<2, f64> {
        __access___union::__access___get_alt___union_1_0_monostate_3ca4_ref_in_place_index_t_f6aaf(
            &raw mut (*__v).base.base.base.base.base.__data,
            in_place_index_2,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_2_e9bb(__v: *mut __assignment_5254) -> *mut __alt<2, ArrayType> {
        __access___union::__access___get_alt___union_1_0_FunctionType_3b3d_ref_in_place_inde_a8d51(
            &raw mut (*__v).base.base.base.base.base.__data,
            in_place_index_2,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_2_b846(__v: *mut __base_1_monostate_a896) -> *mut __alt<2, f64> {
        __access___union::__access___get_alt___union_1_0_monostate_3ca4_ref_in_place_index_t_f6aaf(
            &raw mut (*__v).__data,
            in_place_index_2,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_2_380d(__v: *mut __base_1_2ded) -> *mut __alt_2_56a9 {
        __access___union::__get_alt___union_1_0_88a5_ref_in_place_index_t_2_481(
            &raw mut (*__v).__data,
            in_place_index_2,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_2_7a81(__v: *mut __impl_CopyableAny_94ea) -> *mut __alt<2, CopyableAny> {
        __access___union::__access___get_alt___union_1_0_CopyableAny_8e33_ref_in_place_index_64fc3(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_2,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_2_ab48(__v: *mut __impl_monostate_usize_382a) -> *mut __alt<2, f64> {
        __access___union::__access___get_alt___union_1_0_monostate_3ca4_ref_in_place_index_t_f6aaf(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_2,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_2_40af(__v: *mut __impl_e2d6) -> *mut __alt_2_56a9 {
        __access___union::__get_alt___union_1_0_88a5_ref_in_place_index_t_2_481(
            &raw mut (*(__v as *mut __base_1_2ded)).__data,
            in_place_index_2,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_2_7919(__v: *mut __impl_FunctionType_e8f2) -> *mut __alt<2, ArrayType> {
        __access___union::__access___get_alt___union_1_0_FunctionType_3b3d_ref_in_place_inde_a8d51(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_2,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_3_b04f(__v: *const __base_1_CopyableAny_c312) -> *const __alt<3, CopyableAny> {
        __access___union::__get_alt_bc81(&raw const (*__v).__data, in_place_index_3)
    }

    #[inline]
    pub unsafe fn __get_alt_3_7252(__v: *const __base_1_monostate_a896) -> *const __alt_3_string {
        __access___union::__get_alt_4044(&raw const (*__v).__data, in_place_index_3)
    }

    #[inline]
    pub unsafe fn __get_alt_3_2cde(__v: *const __impl_CopyableAny_94ea) -> *const __alt<3, CopyableAny> {
        __access___union::__get_alt_bc81(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_3,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_3_8359(__v: *const __impl_monostate_usize_382a) -> *const __alt_3_string {
        __access___union::__get_alt_4044(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_3,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_3_3f3f(__v: *mut __assignment_4429) -> *mut __alt<3, CopyableAny> {
        __access___union::__access___get_alt___union_1_0_CopyableAny_8e33_ref_in_place_index_ad947(
            &raw mut (*__v).base.base.base.base.base.__data,
            in_place_index_3,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_3_a98f(__v: *mut __assignment_09bf) -> *mut __alt_3_string {
        __access___union::__access___get_alt___union_1_0_monostate_3ca4_ref_in_place_index_t_b956d(
            &raw mut (*__v).base.base.base.base.base.__data,
            in_place_index_3,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_3_0dd3(__v: *mut __impl_CopyableAny_94ea) -> *mut __alt<3, CopyableAny> {
        __access___union::__access___get_alt___union_1_0_CopyableAny_8e33_ref_in_place_index_ad947(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_3,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_3_274a(__v: *mut __impl_monostate_usize_382a) -> *mut __alt_3_string {
        __access___union::__access___get_alt___union_1_0_monostate_3ca4_ref_in_place_index_t_b956d(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_3,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_4_a7ed(__v: *const __base_1_monostate_a896) -> *const __alt<4, vector_IRObject> {
        __access___union::__get_alt_923c(&raw const (*__v).__data, in_place_index_4)
    }

    #[inline]
    pub unsafe fn __get_alt_4_a42e(__v: *const __impl_monostate_usize_382a) -> *const __alt<4, vector_IRObject> {
        __access___union::__get_alt_923c(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_4,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_4_5548(__v: *mut __assignment_09bf) -> *mut __alt<4, vector_IRObject> {
        __access___union::__access___get_alt___union_1_0_monostate_3ca4_ref_in_place_index_t_20b63(
            &raw mut (*__v).base.base.base.base.base.__data,
            in_place_index_4,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_4_566c(__v: *mut __impl_monostate_usize_382a) -> *mut __alt<4, vector_IRObject> {
        __access___union::__access___get_alt___union_1_0_monostate_3ca4_ref_in_place_index_t_20b63(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_4,
        )
    }
}

impl __access___variant {
    #[inline]
    pub unsafe fn __get_alt_0_0d72(__v: *const variant_i8_ElementOfImplCorpusType) -> *const __alt<0, i8> {
        __access___base::__access___get_alt_T_488_c79b9::<i8, ElementOfImplCorpusType>(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_8ec2(__v: *const variant_CopyableAny_dc04) -> *const __alt<0, CopyableAny> {
        __access___base::__get_alt_0_ddff(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_42c5(__v: *const variant_ede0) -> *const __alt<0, ElementOfImplCorpusType> {
        __access___base::__get_alt_0_8883(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_42ca(__v: *const variant_monostate_usize_0d8c) -> *const __alt<0, monostate> {
        __access___base::__get_alt_0_1d54(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_6ccd(__v: *const variant_09ab) -> *const __alt_0_tuple_ElementOfImplCorpusType {
        __access___base::__get_alt_0_b591(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_b654(__v: *const variant_00fe) -> *const __alt<0, tuple_4b37> {
        __access___base::__get_alt_0_858b(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_edd5(__v: *const variant_37e9) -> *const __alt<0, tuple_7018> {
        __access___base::__get_alt_0_c96b(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_a5e3(__v: *const variant_1f78) -> *const __alt_0_3cbf {
        __access___base::__get_alt_0_a1ff(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_adcc(__v: *const variant_FunctionType_a37b) -> *const __alt<0, FunctionType> {
        __access___base::__get_alt_0_9159(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __access___get_alt_0_variant_NumType_RefType_ref_variant_NumType_RefType_ref_495_daf5e(
        __v: *const variant_NumType_RefType,
    ) -> *const __alt<0, NumType> {
        __access___base::__access___get_alt_T_488_c79b9::<NumType, RefType>(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_ValType_ref(__v: *const ValType) -> *const __alt<0, NumType> {
        __access___base::__access___get_alt_T_488_c79b9::<NumType, RefType>(&raw const (*__v).base.__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_67ce(__v: *mut variant_CopyableAny_dc04) -> *mut __alt<0, CopyableAny> {
        __access___base::__get_alt_0_cc62(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_2c3d(__v: *mut variant_CopyableAny_f486) -> *mut __alt<0, CopyableAny> {
        __access___base::__get_alt_0_e904(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_e757(__v: *mut variant_ede0) -> *mut __alt<0, ElementOfImplCorpusType> {
        __access___base::__access___get_alt_T_488_b8367::<__impl_a508>(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_e77c(__v: *mut variant_09ab) -> *mut __alt_0_tuple_ElementOfImplCorpusType {
        __access___base::__get_alt_0_f1b6(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_4c0b(__v: *mut variant_00fe) -> *mut __alt<0, tuple_4b37> {
        __access___base::__get_alt_0_3ba4(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_e912(__v: *mut variant_37e9) -> *mut __alt<0, tuple_7018> {
        __access___base::__get_alt_0_aeb1(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_41f0(__v: *mut variant_1f78) -> *mut __alt_0_3cbf {
        __access___base::__access___get_alt_T_488_73b71::<
            __Cr_tuple_39ed7<variant_09ab>,
            __Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>,
        >(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_1783(__v: *mut variant_FunctionType_a37b) -> *mut __alt<0, FunctionType> {
        __access___base::__get_alt_0_6370(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __access___get_alt_0_variant_NumType_RefType_ref_variant_NumType_RefType_ref_495_10a2c(
        __v: *mut variant_NumType_RefType,
    ) -> *mut __alt<0, NumType> {
        __access___base::__access___get_alt_T_488_78109::<NumType, RefType>(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_74a7(__v: *const variant_i8_ElementOfImplCorpusType) -> *const __alt<1, usize> {
        __access___base::__access___get_alt_T_488_ed33f::<i8, ElementOfImplCorpusType>(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_ff85(__v: *const variant_CopyableAny_dc04) -> *const __alt<1, CopyableAny> {
        __access___base::__get_alt_1_bd2e(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_5f34(__v: *const variant_ede0) -> *const __alt<1, usize> {
        __access___base::__get_alt_1_7cb2(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_3c1d(__v: *const variant_monostate_usize_0d8c) -> *const __alt<1, usize> {
        __access___base::__get_alt_1_6cf6(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_9593(__v: *const variant_09ab) -> *const __alt<1, tuple_7caf> {
        __access___base::__get_alt_1_ef4e(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_85c0(__v: *const variant_00fe) -> *const __alt_1_67f6 {
        __access___base::__get_alt_1_3ba6(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_89aa(__v: *const variant_37e9) -> *const __alt<1, tuple_7018> {
        __access___base::__get_alt_1_0770(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_6d21(__v: *const variant_1f78) -> *const __alt_1_3b78 {
        __access___base::__get_alt_1_781b(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_6c4d(__v: *const variant_FunctionType_a37b) -> *const __alt<1, StructType> {
        __access___base::__get_alt_1_09c2(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __access___get_alt_1_variant_NumType_RefType_ref_variant_NumType_RefType_ref_495_d19fb(
        __v: *const variant_NumType_RefType,
    ) -> *const __alt<1, RefType> {
        __access___base::__access___get_alt_T_488_ed33f::<NumType, RefType>(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_ValType_ref(__v: *const ValType) -> *const __alt<1, RefType> {
        __access___base::__access___get_alt_T_488_ed33f::<NumType, RefType>(&raw const (*__v).base.__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_126e(__v: *mut variant_CopyableAny_dc04) -> *mut __alt<1, CopyableAny> {
        __access___base::__get_alt_1_4e60(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_9995(__v: *mut variant_ede0) -> *mut __alt<1, usize> {
        __access___base::__access___get_alt_T_488_3b933::<__impl_a508>(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_22a0(__v: *mut variant_monostate_usize_0d8c) -> *mut __alt<1, usize> {
        __access___base::__get_alt_1_111b(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_aaac(__v: *mut variant_09ab) -> *mut __alt<1, tuple_7caf> {
        __access___base::__get_alt_1_00bd(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_d296(__v: *mut variant_00fe) -> *mut __alt_1_67f6 {
        __access___base::__get_alt_1_bbf7(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_0189(__v: *mut variant_37e9) -> *mut __alt<1, tuple_7018> {
        __access___base::__get_alt_1_49a8(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_2633(__v: *mut variant_1f78) -> *mut __alt_1_3b78 {
        __access___base::__access___get_alt_T_488_b2fc1::<
            __Cr_tuple_39ed7<variant_09ab>,
            __Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>,
        >(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_b084(__v: *mut variant_FunctionType_a37b) -> *mut __alt<1, StructType> {
        __access___base::__get_alt_1_69e4(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __access___get_alt_1_variant_NumType_RefType_ref_variant_NumType_RefType_ref_495_ecc7d(
        __v: *mut variant_NumType_RefType,
    ) -> *mut __alt<1, RefType> {
        __access___base::__access___get_alt_T_488_d13c1::<NumType, RefType>(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_2_eee6(__v: *const variant_CopyableAny_dc04) -> *const __alt<2, CopyableAny> {
        __access___base::__get_alt_2_1c14(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_2_6ab3(__v: *const variant_ede0) -> *const __alt<2, tuple_cefd> {
        __access___base::__get_alt_2_55cd(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_2_6e90(__v: *const variant_monostate_usize_0d8c) -> *const __alt<2, f64> {
        __access___base::__get_alt_2_e6f8(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_2_8879(__v: *const variant_00fe) -> *const __alt_2_56a9 {
        __access___base::__get_alt_2_07cd(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_2_81bc(__v: *const variant_FunctionType_a37b) -> *const __alt<2, ArrayType> {
        __access___base::__get_alt_2_2d42(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_2_d5f1(__v: *mut variant_CopyableAny_dc04) -> *mut __alt<2, CopyableAny> {
        __access___base::__get_alt_2_7a81(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_2_a2a7(__v: *mut variant_ede0) -> *mut __alt<2, tuple_cefd> {
        __access___base::__access___get_alt_T_488_5faef::<__impl_a508>(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_2_cd78(__v: *mut variant_monostate_usize_0d8c) -> *mut __alt<2, f64> {
        __access___base::__get_alt_2_ab48(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_2_97e3(__v: *mut variant_00fe) -> *mut __alt_2_56a9 {
        __access___base::__get_alt_2_40af(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_2_1a86(__v: *mut variant_FunctionType_a37b) -> *mut __alt<2, ArrayType> {
        __access___base::__get_alt_2_7919(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_3_159a(__v: *const variant_CopyableAny_dc04) -> *const __alt<3, CopyableAny> {
        __access___base::__get_alt_3_2cde(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_3_34e9(__v: *const variant_monostate_usize_0d8c) -> *const __alt_3_string {
        __access___base::__get_alt_3_8359(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_3_b7a7(__v: *mut variant_CopyableAny_dc04) -> *mut __alt<3, CopyableAny> {
        __access___base::__get_alt_3_0dd3(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_3_07df(__v: *mut variant_monostate_usize_0d8c) -> *mut __alt_3_string {
        __access___base::__get_alt_3_274a(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_4_1140(__v: *const variant_monostate_usize_0d8c) -> *const __alt<4, vector_IRObject> {
        __access___base::__get_alt_4_a42e(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_4_b219(__v: *mut variant_monostate_usize_0d8c) -> *mut __alt<4, vector_IRObject> {
        __access___base::__get_alt_4_566c(&raw mut (*__v).__impl_)
    }
}

impl __visitation___base {
    #[inline]
    pub unsafe fn __visit_alt_at_Lambda_987e(
        __index: usize,
        __visitor: *mut __ctor_7157___generic_construct_05c6_Lambda,
        __vs: *const __variant_detail___copy_constructor_f4995<__traits_CopyableAny_2370, __base_1_CopyableAny_c312>,
    ) {
        rt::known(*__Cr___farray_fn_4_de1dc::op_index(__base___visit_alt_at_Lambda_987e___fdiagonal.p(), __index))(
            __visitor,
            __base_1_CopyableAny_c312::__as_base_const(&raw const (*__vs).base.base.base.base),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_Lambda_f703(
        __index: usize,
        __visitor: *mut __ctor_5be1___generic_construct_7c08_Lambda,
        __vs: *const __variant_detail___copy_constructor_f4995<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146>,
    ) {
        rt::known(*__Cr___farray_fn_3_a8f36::op_index(__base___visit_alt_at_Lambda_f703___fdiagonal.p(), __index))(
            __visitor,
            __base_1_CopyableAny_5146::__as_base_const(&raw const (*__vs).base.base.base.base),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_Lambda_1ebe(
        __index: usize,
        __visitor: *mut __ctor_d71c___generic_construct_c408_Lambda,
        __vs: *const __variant_detail___copy_constructor_f4995<__traits_4550, __base_1_49a7>,
    ) {
        rt::known(*__Cr___farray_fn_4_bb9ee::op_index(__base___visit_alt_at_Lambda_1ebe___fdiagonal.p(), __index))(
            __visitor,
            __base_1_49a7::__as_base_const(&raw const (*__vs).base.base.base.base),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_Lambda_c3dc(
        __index: usize,
        __visitor: *mut __ctor_9966___generic_construct_15e9_Lambda,
        __vs: *const __variant_detail___copy_constructor_f4995<__traits_7b04, __base_1_9e50>,
    ) {
        rt::known(*__Cr___farray_fn_4_7be99::op_index(__base___visit_alt_at_Lambda_c3dc___fdiagonal.p(), __index))(
            __visitor,
            __base_1_9e50::__as_base_const(&raw const (*__vs).base.base.base.base),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_Lambda_7c3d(
        __index: usize,
        __visitor: *mut __ctor_aca6___generic_construct_9479_Lambda,
        __vs: *const __variant_detail___copy_constructor_f4995<__traits_monostate_25bd, __base_1_monostate_dce1>,
    ) {
        rt::known(*__Cr___farray_fn_3_2d0cd::op_index(__base___visit_alt_at_Lambda_7c3d___fdiagonal.p(), __index))(
            __visitor,
            __base_1_monostate_dce1::__as_base_const(&raw const (*__vs).base.base.base.base),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_Lambda_6450(
        __index: usize,
        __visitor: *mut __ctor_fefc___generic_construct_9641_Lambda,
        __vs: *const __variant_detail___copy_constructor_f4995<__traits_monostate_usize_26d2, __base_1_monostate_a896>,
    ) {
        rt::known(*__Cr___farray_fn_5_2eacb::op_index(__base___visit_alt_at_Lambda_6450___fdiagonal.p(), __index))(
            __visitor,
            __base_1_monostate_a896::__as_base_const(&raw const (*__vs).base.base.base.base),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_Lambda_648c(
        __index: usize,
        __visitor: *mut __ctor_659e___generic_construct_db0e_Lambda,
        __vs: *const __variant_detail___copy_constructor_f4995<__traits_e027, __base_1_2ded>,
    ) {
        rt::known(*__Cr___farray_fn_3_d6db3::op_index(__base___visit_alt_at_Lambda_648c___fdiagonal.p(), __index))(
            __visitor,
            __base_1_2ded::__as_base_const(__vs as *const __base_1_2ded),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_Lambda_c0ae(
        __index: usize,
        __visitor: *mut __ctor_9bd8___generic_construct_38be_Lambda,
        __vs: *const __copy_constructor_822d,
    ) {
        rt::known(*__Cr___farray_fn_2_929a3::op_index(__base___visit_alt_at_Lambda_c0ae___fdiagonal.p(), __index))(
            __visitor,
            __base_1_9fc3::__as_base_const(&raw const (*__vs).base.base.base.base),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_Lambda_38c8(
        __index: usize,
        __visitor: *mut __ctor_c3ab___generic_construct_f304_Lambda,
        __vs: *const __variant_detail___copy_constructor_f4995<__traits_FunctionType_17e1, __base_1_FunctionType_a40a>,
    ) {
        rt::known(*__Cr___farray_fn_3_e223c::op_index(__base___visit_alt_at_Lambda_38c8___fdiagonal.p(), __index))(
            __visitor,
            __base_1_FunctionType_a40a::__as_base_const(&raw const (*__vs).base.base.base.base),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_Lambda_f326(
        __index: usize,
        __visitor: *mut __ctor_7157___generic_construct_bcd9_Lambda,
        __vs: *mut __variant_detail___move_constructor_0d429<__traits_CopyableAny_2370, __base_1_CopyableAny_c312>,
    ) {
        rt::known(*__Cr___farray_fn_4_24f1f::op_index(__base___visit_alt_at_Lambda_f326___fdiagonal.p(), __index))(
            __visitor,
            __base_1_CopyableAny_c312::__variant_detail___as_base_7059d(__vs as *mut __base_1_CopyableAny_c312),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_Lambda_3fc4(
        __index: usize,
        __visitor: *mut __ctor_5be1___generic_construct_2e81_Lambda,
        __vs: *mut __variant_detail___move_constructor_0d429<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146>,
    ) {
        rt::known(*__Cr___farray_fn_3_ff923::op_index(__base___visit_alt_at_Lambda_3fc4___fdiagonal.p(), __index))(
            __visitor,
            __base_1_CopyableAny_5146::__variant_detail___as_base_e335f(__vs as *mut __base_1_CopyableAny_5146),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_Lambda_f286(
        __index: usize,
        __visitor: *mut __ctor_d71c___generic_construct_ea7e_Lambda,
        __vs: *mut __variant_detail___move_constructor_0d429<__traits_4550, __base_1_49a7>,
    ) {
        rt::known(*__Cr___farray_fn_4_be02c::op_index(__base___visit_alt_at_Lambda_f286___fdiagonal.p(), __index))(
            __visitor,
            __base_1_49a7::__variant_detail___as_base_7059d(__vs as *mut __base_1_49a7),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_Lambda_2466(
        __index: usize,
        __visitor: *mut __ctor_9966___generic_construct_f2bf_Lambda,
        __vs: *mut __variant_detail___move_constructor_0d429<__traits_7b04, __base_1_9e50>,
    ) {
        rt::known(*__Cr___farray_fn_4_a2481::op_index(__base___visit_alt_at_Lambda_2466___fdiagonal.p(), __index))(
            __visitor,
            __base_1_9e50::__variant_detail___as_base_7059d(__vs as *mut __base_1_9e50),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_Lambda_fd33(
        __index: usize,
        __visitor: *mut __ctor_aca6___generic_construct_1a17_Lambda,
        __vs: *mut __variant_detail___move_constructor_0d429<__traits_monostate_25bd, __base_1_monostate_dce1>,
    ) {
        rt::known(*__Cr___farray_fn_3_a5579::op_index(__base___visit_alt_at_Lambda_fd33___fdiagonal.p(), __index))(
            __visitor,
            __base_1_monostate_dce1::__variant_detail___as_base_e335f(__vs as *mut __base_1_monostate_dce1),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_Lambda_0853(
        __index: usize,
        __visitor: *mut __ctor_fefc___generic_construct_30a9_Lambda,
        __vs: *mut __variant_detail___move_constructor_0d429<__traits_monostate_usize_26d2, __base_1_monostate_a896>,
    ) {
        rt::known(*__Cr___farray_fn_5_3b970::op_index(__base___visit_alt_at_Lambda_0853___fdiagonal.p(), __index))(
            __visitor,
            __base_1_monostate_a896::__variant_detail___as_base_f9397(__vs as *mut __base_1_monostate_a896),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_Lambda_2da6(
        __index: usize,
        __visitor: *mut __ctor_659e___generic_construct_e9f4_Lambda,
        __vs: *mut __variant_detail___move_constructor_0d429<__traits_e027, __base_1_2ded>,
    ) {
        rt::known(*__Cr___farray_fn_3_f07a3::op_index(__base___visit_alt_at_Lambda_2da6___fdiagonal.p(), __index))(
            __visitor,
            __base_1_2ded::__variant_detail___as_base_e335f(__vs as *mut __base_1_2ded),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_Lambda_c6e3(
        __index: usize,
        __visitor: *mut __ctor_9bd8___generic_construct_0fa4_Lambda,
        __vs: *mut __move_constructor_b07c,
    ) {
        rt::known(*__Cr___farray_fn_2_b1117::op_index(__base___visit_alt_at_Lambda_c6e3___fdiagonal.p(), __index))(
            __visitor,
            __base_1_9fc3::__variant_detail___as_base_7e756(__vs as *mut __base_1_9fc3),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_Lambda_02e2(
        __index: usize,
        __visitor: *mut __ctor_c3ab___generic_construct_7013_Lambda,
        __vs: *mut __variant_detail___move_constructor_0d429<__traits_FunctionType_17e1, __base_1_FunctionType_a40a>,
    ) {
        rt::known(*__Cr___farray_fn_3_41682::op_index(__base___visit_alt_at_Lambda_02e2___fdiagonal.p(), __index))(
            __visitor,
            __base_1_FunctionType_a40a::__variant_detail___as_base_e335f(__vs as *mut __base_1_FunctionType_a40a),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_Lambda_3b73(
        __index: usize,
        __visitor: *mut __assignment_a117___generic_assign_5ec1_Lambda,
        __vs: *mut __assignment_a117,
        __vs_4: *const __copy_assignment_aea7,
    ) {
        rt::known(*__Cr___farray_fn_3_a33bd::op_index(__base___visit_alt_at_Lambda_3b73___fdiagonal.p(), __index))(
            __visitor,
            __base_1_monostate_dce1::__variant_detail___as_base_bfaed(&raw mut (*__vs).base.base.base.base.base),
            __base_1_monostate_dce1::__as_base_const(&raw const (*__vs_4).base.base.base.base.base.base.base),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_Lambda_f8dd(
        __index: usize,
        __visitor: *mut __assignment_a117___generic_assign_d70a_Lambda,
        __vs: *mut __assignment_a117,
        __vs_4: *mut __move_assignment_134b,
    ) {
        rt::known(*__Cr___farray_fn_3_309c6::op_index(__base___visit_alt_at_Lambda_f8dd___fdiagonal.p(), __index))(
            __visitor,
            __base_1_monostate_dce1::__variant_detail___as_base_bfaed(&raw mut (*__vs).base.base.base.base.base),
            __base_1_monostate_dce1::__variant_detail___as_base_e335f(__vs_4 as *mut __base_1_monostate_dce1),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_Lambda_2ac7(
        __index: usize,
        __visitor: *mut __assignment_5254___generic_assign_dbd6_Lambda,
        __vs: *mut __assignment_5254,
        __vs_4: *mut __move_assignment_59b4,
    ) {
        rt::known(*__Cr___farray_fn_3_c67c0::op_index(__base___visit_alt_at_Lambda_2ac7___fdiagonal.p(), __index))(
            __visitor,
            __base_1_FunctionType_a40a::__variant_detail___as_base_bfaed(&raw mut (*__vs).base.base.base.base.base),
            __base_1_FunctionType_a40a::__variant_detail___as_base_e335f(__vs_4 as *mut __base_1_FunctionType_a40a),
        );
    }
}

pub static __base___visit_alt_at_Lambda_f326___fdiagonal: rt::Const<__Cr___farray_fn_4_24f1f> =
    rt::Const::new(__Cr___farray_fn_4_24f1f {
        __buf_: [
            Some(
                __visitation___base___dispatcher_0b739::<0>::__dispatch_Lambda_ref_bfe4
                    as unsafe fn(*mut __ctor_7157___generic_construct_bcd9_Lambda, *mut __base_1_CopyableAny_c312),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<1>::__dispatch_Lambda_ref_d71a
                    as unsafe fn(*mut __ctor_7157___generic_construct_bcd9_Lambda, *mut __base_1_CopyableAny_c312),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<2>::__dispatch_Lambda_ref_3584
                    as unsafe fn(*mut __ctor_7157___generic_construct_bcd9_Lambda, *mut __base_1_CopyableAny_c312),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<3>::__dispatch_Lambda_ref_6a9e
                    as unsafe fn(*mut __ctor_7157___generic_construct_bcd9_Lambda, *mut __base_1_CopyableAny_c312),
            ),
        ],
    });

pub static __base___visit_alt_at_Lambda_02e2___fdiagonal: rt::Const<__Cr___farray_fn_3_41682> =
    rt::Const::new(__Cr___farray_fn_3_41682 {
        __buf_: [
            Some(
                __visitation___base___dispatcher_0b739::<0>::__dispatch_Lambda_ref_36d6
                    as unsafe fn(*mut __ctor_c3ab___generic_construct_7013_Lambda, *mut __base_1_FunctionType_a40a),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<1>::__dispatch_Lambda_ref_1607
                    as unsafe fn(*mut __ctor_c3ab___generic_construct_7013_Lambda, *mut __base_1_FunctionType_a40a),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<2>::__dispatch_Lambda_ref_72ca
                    as unsafe fn(*mut __ctor_c3ab___generic_construct_7013_Lambda, *mut __base_1_FunctionType_a40a),
            ),
        ],
    });

pub static __base___visit_alt_at_Lambda_f703___fdiagonal: rt::Const<__Cr___farray_fn_3_a8f36> =
    rt::Const::new(__Cr___farray_fn_3_a8f36 {
        __buf_: [
            Some(
                __visitation___base___dispatcher_0b739::<0>::__dispatch_Lambda_ref_1e61
                    as unsafe fn(*mut __ctor_5be1___generic_construct_7c08_Lambda, *const __base_1_CopyableAny_5146),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<1>::__dispatch_Lambda_ref_ccdc
                    as unsafe fn(*mut __ctor_5be1___generic_construct_7c08_Lambda, *const __base_1_CopyableAny_5146),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<2>::__dispatch_Lambda_ref_cd4e
                    as unsafe fn(*mut __ctor_5be1___generic_construct_7c08_Lambda, *const __base_1_CopyableAny_5146),
            ),
        ],
    });

pub static __base___visit_alt_at_Lambda_2466___fdiagonal: rt::Const<__Cr___farray_fn_4_a2481> =
    rt::Const::new(__Cr___farray_fn_4_a2481 {
        __buf_: [
            Some(
                __visitation___base___dispatcher_0b739::<0>::__dispatch_Lambda_ref_ac9a
                    as unsafe fn(*mut __ctor_9966___generic_construct_f2bf_Lambda, *mut __base_1_9e50),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<1>::__dispatch_Lambda_ref_9d29
                    as unsafe fn(*mut __ctor_9966___generic_construct_f2bf_Lambda, *mut __base_1_9e50),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<2>::__dispatch_Lambda_ref_bba5
                    as unsafe fn(*mut __ctor_9966___generic_construct_f2bf_Lambda, *mut __base_1_9e50),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<3>::__dispatch_Lambda_ref_794b
                    as unsafe fn(*mut __ctor_9966___generic_construct_f2bf_Lambda, *mut __base_1_9e50),
            ),
        ],
    });

pub static __base___visit_alt_at_Lambda_1ebe___fdiagonal: rt::Const<__Cr___farray_fn_4_bb9ee> =
    rt::Const::new(__Cr___farray_fn_4_bb9ee {
        __buf_: [
            Some(
                __visitation___base___dispatcher_0b739::<0>::__dispatch_Lambda_ref_63ce
                    as unsafe fn(*mut __ctor_d71c___generic_construct_c408_Lambda, *const __base_1_49a7),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<1>::__dispatch_Lambda_ref_f515
                    as unsafe fn(*mut __ctor_d71c___generic_construct_c408_Lambda, *const __base_1_49a7),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<2>::__dispatch_Lambda_ref_1054
                    as unsafe fn(*mut __ctor_d71c___generic_construct_c408_Lambda, *const __base_1_49a7),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<3>::__dispatch_Lambda_ref_573f
                    as unsafe fn(*mut __ctor_d71c___generic_construct_c408_Lambda, *const __base_1_49a7),
            ),
        ],
    });

pub static __base___visit_alt_at_Lambda_f286___fdiagonal: rt::Const<__Cr___farray_fn_4_be02c> =
    rt::Const::new(__Cr___farray_fn_4_be02c {
        __buf_: [
            Some(
                __visitation___base___dispatcher_0b739::<0>::__dispatch_Lambda_ref_63e2
                    as unsafe fn(*mut __ctor_d71c___generic_construct_ea7e_Lambda, *mut __base_1_49a7),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<1>::__dispatch_Lambda_ref_1125
                    as unsafe fn(*mut __ctor_d71c___generic_construct_ea7e_Lambda, *mut __base_1_49a7),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<2>::__dispatch_Lambda_ref_d12a
                    as unsafe fn(*mut __ctor_d71c___generic_construct_ea7e_Lambda, *mut __base_1_49a7),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<3>::__dispatch_Lambda_ref_d766
                    as unsafe fn(*mut __ctor_d71c___generic_construct_ea7e_Lambda, *mut __base_1_49a7),
            ),
        ],
    });

pub static __base___visit_alt_at_Lambda_c0ae___fdiagonal: rt::Const<__Cr___farray_fn_2_929a3> =
    rt::Const::new(__Cr___farray_fn_2_929a3 {
        __buf_: [
            Some(
                __visitation___base___dispatcher_0b739::<0>::__dispatch_Lambda_ref_7eb0
                    as unsafe fn(*mut __ctor_9bd8___generic_construct_38be_Lambda, *const __base_1_9fc3),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<1>::__dispatch_Lambda_ref_30b4
                    as unsafe fn(*mut __ctor_9bd8___generic_construct_38be_Lambda, *const __base_1_9fc3),
            ),
        ],
    });

pub static __base___visit_alt_at_Lambda_2da6___fdiagonal: rt::Const<__Cr___farray_fn_3_f07a3> =
    rt::Const::new(__Cr___farray_fn_3_f07a3 {
        __buf_: [
            Some(
                __visitation___base___dispatcher_0b739::<0>::__dispatch_Lambda_ref_fc2a
                    as unsafe fn(*mut __ctor_659e___generic_construct_e9f4_Lambda, *mut __base_1_2ded),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<1>::__dispatch_Lambda_ref_ceec
                    as unsafe fn(*mut __ctor_659e___generic_construct_e9f4_Lambda, *mut __base_1_2ded),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<2>::__dispatch_Lambda_ref_8a32
                    as unsafe fn(*mut __ctor_659e___generic_construct_e9f4_Lambda, *mut __base_1_2ded),
            ),
        ],
    });

pub static __base___visit_alt_at_Lambda_c3dc___fdiagonal: rt::Const<__Cr___farray_fn_4_7be99> =
    rt::Const::new(__Cr___farray_fn_4_7be99 {
        __buf_: [
            Some(
                __visitation___base___dispatcher_0b739::<0>::__dispatch_Lambda_ref_c00e
                    as unsafe fn(*mut __ctor_9966___generic_construct_15e9_Lambda, *const __base_1_9e50),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<1>::__dispatch_Lambda_ref_1aa1
                    as unsafe fn(*mut __ctor_9966___generic_construct_15e9_Lambda, *const __base_1_9e50),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<2>::__dispatch_Lambda_ref_3e9d
                    as unsafe fn(*mut __ctor_9966___generic_construct_15e9_Lambda, *const __base_1_9e50),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<3>::__dispatch_Lambda_ref_ef05
                    as unsafe fn(*mut __ctor_9966___generic_construct_15e9_Lambda, *const __base_1_9e50),
            ),
        ],
    });

pub static __base___visit_alt_at_Lambda_6450___fdiagonal: rt::Const<__Cr___farray_fn_5_2eacb> =
    rt::Const::new(__Cr___farray_fn_5_2eacb {
        __buf_: [
            Some(
                __visitation___base___dispatcher_0b739::<0>::__dispatch_Lambda_ref_aeb0
                    as unsafe fn(*mut __ctor_fefc___generic_construct_9641_Lambda, *const __base_1_monostate_a896),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<1>::__dispatch_Lambda_ref_21e4
                    as unsafe fn(*mut __ctor_fefc___generic_construct_9641_Lambda, *const __base_1_monostate_a896),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<2>::__dispatch_Lambda_ref_e383
                    as unsafe fn(*mut __ctor_fefc___generic_construct_9641_Lambda, *const __base_1_monostate_a896),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<3>::__dispatch_Lambda_ref_151f
                    as unsafe fn(*mut __ctor_fefc___generic_construct_9641_Lambda, *const __base_1_monostate_a896),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<4>::__dispatch_Lambda_ref_2ea4
                    as unsafe fn(*mut __ctor_fefc___generic_construct_9641_Lambda, *const __base_1_monostate_a896),
            ),
        ],
    });

pub static __base___visit_alt_at_Lambda_3b73___fdiagonal: rt::Const<__Cr___farray_fn_3_a33bd> =
    rt::Const::new(__Cr___farray_fn_3_a33bd {
        __buf_: [
            Some(
                __visitation___base___dispatcher_281e9::<0>::__dispatch_Lambda_ref_2f22
                    as unsafe fn(
                        *mut __assignment_a117___generic_assign_5ec1_Lambda,
                        *mut __base_1_monostate_dce1,
                        *const __base_1_monostate_dce1,
                    ),
            ),
            Some(
                __visitation___base___dispatcher_281e9::<1>::__dispatch_Lambda_ref_3893
                    as unsafe fn(
                        *mut __assignment_a117___generic_assign_5ec1_Lambda,
                        *mut __base_1_monostate_dce1,
                        *const __base_1_monostate_dce1,
                    ),
            ),
            Some(
                __visitation___base___dispatcher_281e9::<2>::__dispatch_Lambda_ref_b753
                    as unsafe fn(
                        *mut __assignment_a117___generic_assign_5ec1_Lambda,
                        *mut __base_1_monostate_dce1,
                        *const __base_1_monostate_dce1,
                    ),
            ),
        ],
    });

pub static __base___visit_alt_at_Lambda_38c8___fdiagonal: rt::Const<__Cr___farray_fn_3_e223c> =
    rt::Const::new(__Cr___farray_fn_3_e223c {
        __buf_: [
            Some(
                __visitation___base___dispatcher_0b739::<0>::__dispatch_Lambda_ref_bdd8
                    as unsafe fn(*mut __ctor_c3ab___generic_construct_f304_Lambda, *const __base_1_FunctionType_a40a),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<1>::__dispatch_Lambda_ref_8014
                    as unsafe fn(*mut __ctor_c3ab___generic_construct_f304_Lambda, *const __base_1_FunctionType_a40a),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<2>::__dispatch_Lambda_ref_503d
                    as unsafe fn(*mut __ctor_c3ab___generic_construct_f304_Lambda, *const __base_1_FunctionType_a40a),
            ),
        ],
    });

pub static __base___visit_alt_at_Lambda_987e___fdiagonal: rt::Const<__Cr___farray_fn_4_de1dc> =
    rt::Const::new(__Cr___farray_fn_4_de1dc {
        __buf_: [
            Some(
                __visitation___base___dispatcher_0b739::<0>::__dispatch_Lambda_ref_5d36
                    as unsafe fn(*mut __ctor_7157___generic_construct_05c6_Lambda, *const __base_1_CopyableAny_c312),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<1>::__dispatch_Lambda_ref_fc50
                    as unsafe fn(*mut __ctor_7157___generic_construct_05c6_Lambda, *const __base_1_CopyableAny_c312),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<2>::__dispatch_Lambda_ref_5662
                    as unsafe fn(*mut __ctor_7157___generic_construct_05c6_Lambda, *const __base_1_CopyableAny_c312),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<3>::__dispatch_Lambda_ref_4222
                    as unsafe fn(*mut __ctor_7157___generic_construct_05c6_Lambda, *const __base_1_CopyableAny_c312),
            ),
        ],
    });

pub static __base___visit_alt_at_Lambda_2ac7___fdiagonal: rt::Const<__Cr___farray_fn_3_c67c0> =
    rt::Const::new(__Cr___farray_fn_3_c67c0 {
        __buf_: [
            Some(
                __visitation___base___dispatcher_281e9::<0>::__dispatch_Lambda_ref_904d
                    as unsafe fn(
                        *mut __assignment_5254___generic_assign_dbd6_Lambda,
                        *mut __base_1_FunctionType_a40a,
                        *mut __base_1_FunctionType_a40a,
                    ),
            ),
            Some(
                __visitation___base___dispatcher_281e9::<1>::__dispatch_Lambda_ref_fc31
                    as unsafe fn(
                        *mut __assignment_5254___generic_assign_dbd6_Lambda,
                        *mut __base_1_FunctionType_a40a,
                        *mut __base_1_FunctionType_a40a,
                    ),
            ),
            Some(
                __visitation___base___dispatcher_281e9::<2>::__dispatch_Lambda_ref_55cb
                    as unsafe fn(
                        *mut __assignment_5254___generic_assign_dbd6_Lambda,
                        *mut __base_1_FunctionType_a40a,
                        *mut __base_1_FunctionType_a40a,
                    ),
            ),
        ],
    });

pub static __base___visit_alt_at_Lambda_0853___fdiagonal: rt::Const<__Cr___farray_fn_5_3b970> =
    rt::Const::new(__Cr___farray_fn_5_3b970 {
        __buf_: [
            Some(
                __visitation___base___dispatcher_0b739::<0>::__dispatch_Lambda_ref_4c69
                    as unsafe fn(*mut __ctor_fefc___generic_construct_30a9_Lambda, *mut __base_1_monostate_a896),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<1>::__dispatch_Lambda_ref_bb28
                    as unsafe fn(*mut __ctor_fefc___generic_construct_30a9_Lambda, *mut __base_1_monostate_a896),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<2>::__dispatch_Lambda_ref_23f0
                    as unsafe fn(*mut __ctor_fefc___generic_construct_30a9_Lambda, *mut __base_1_monostate_a896),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<3>::__dispatch_Lambda_ref_6585
                    as unsafe fn(*mut __ctor_fefc___generic_construct_30a9_Lambda, *mut __base_1_monostate_a896),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<4>::__dispatch_Lambda_ref_0772
                    as unsafe fn(*mut __ctor_fefc___generic_construct_30a9_Lambda, *mut __base_1_monostate_a896),
            ),
        ],
    });

pub static __base___visit_alt_at_Lambda_3fc4___fdiagonal: rt::Const<__Cr___farray_fn_3_ff923> =
    rt::Const::new(__Cr___farray_fn_3_ff923 {
        __buf_: [
            Some(
                __visitation___base___dispatcher_0b739::<0>::__dispatch_Lambda_ref_7caa
                    as unsafe fn(*mut __ctor_5be1___generic_construct_2e81_Lambda, *mut __base_1_CopyableAny_5146),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<1>::__dispatch_Lambda_ref_9815
                    as unsafe fn(*mut __ctor_5be1___generic_construct_2e81_Lambda, *mut __base_1_CopyableAny_5146),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<2>::__dispatch_Lambda_ref_a61c
                    as unsafe fn(*mut __ctor_5be1___generic_construct_2e81_Lambda, *mut __base_1_CopyableAny_5146),
            ),
        ],
    });

pub static __base___visit_alt_at_Lambda_fd33___fdiagonal: rt::Const<__Cr___farray_fn_3_a5579> =
    rt::Const::new(__Cr___farray_fn_3_a5579 {
        __buf_: [
            Some(
                __visitation___base___dispatcher_0b739::<0>::__dispatch_Lambda_ref_2a98
                    as unsafe fn(*mut __ctor_aca6___generic_construct_1a17_Lambda, *mut __base_1_monostate_dce1),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<1>::__dispatch_Lambda_ref_5783
                    as unsafe fn(*mut __ctor_aca6___generic_construct_1a17_Lambda, *mut __base_1_monostate_dce1),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<2>::__dispatch_Lambda_ref_8679
                    as unsafe fn(*mut __ctor_aca6___generic_construct_1a17_Lambda, *mut __base_1_monostate_dce1),
            ),
        ],
    });

pub static __base___visit_alt_at_Lambda_f8dd___fdiagonal: rt::Const<__Cr___farray_fn_3_309c6> =
    rt::Const::new(__Cr___farray_fn_3_309c6 {
        __buf_: [
            Some(
                __visitation___base___dispatcher_281e9::<0>::__dispatch_Lambda_ref_8db2
                    as unsafe fn(
                        *mut __assignment_a117___generic_assign_d70a_Lambda,
                        *mut __base_1_monostate_dce1,
                        *mut __base_1_monostate_dce1,
                    ),
            ),
            Some(
                __visitation___base___dispatcher_281e9::<1>::__dispatch_Lambda_ref_791a
                    as unsafe fn(
                        *mut __assignment_a117___generic_assign_d70a_Lambda,
                        *mut __base_1_monostate_dce1,
                        *mut __base_1_monostate_dce1,
                    ),
            ),
            Some(
                __visitation___base___dispatcher_281e9::<2>::__dispatch_Lambda_ref_d8c1
                    as unsafe fn(
                        *mut __assignment_a117___generic_assign_d70a_Lambda,
                        *mut __base_1_monostate_dce1,
                        *mut __base_1_monostate_dce1,
                    ),
            ),
        ],
    });

pub static __base___visit_alt_at_Lambda_648c___fdiagonal: rt::Const<__Cr___farray_fn_3_d6db3> =
    rt::Const::new(__Cr___farray_fn_3_d6db3 {
        __buf_: [
            Some(
                __visitation___base___dispatcher_0b739::<0>::__dispatch_Lambda_ref_5b57
                    as unsafe fn(*mut __ctor_659e___generic_construct_db0e_Lambda, *const __base_1_2ded),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<1>::__dispatch_Lambda_ref_3ae6
                    as unsafe fn(*mut __ctor_659e___generic_construct_db0e_Lambda, *const __base_1_2ded),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<2>::__dispatch_Lambda_ref_bdce
                    as unsafe fn(*mut __ctor_659e___generic_construct_db0e_Lambda, *const __base_1_2ded),
            ),
        ],
    });

pub static __base___visit_alt_at_Lambda_c6e3___fdiagonal: rt::Const<__Cr___farray_fn_2_b1117> =
    rt::Const::new(__Cr___farray_fn_2_b1117 {
        __buf_: [
            Some(
                __visitation___base___dispatcher_0b739::<0>::__dispatch_Lambda_ref_5d9a
                    as unsafe fn(*mut __ctor_9bd8___generic_construct_0fa4_Lambda, *mut __base_1_9fc3),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<1>::__dispatch_Lambda_ref_1310
                    as unsafe fn(*mut __ctor_9bd8___generic_construct_0fa4_Lambda, *mut __base_1_9fc3),
            ),
        ],
    });

pub static __base___visit_alt_at_Lambda_7c3d___fdiagonal: rt::Const<__Cr___farray_fn_3_2d0cd> =
    rt::Const::new(__Cr___farray_fn_3_2d0cd {
        __buf_: [
            Some(
                __visitation___base___dispatcher_0b739::<0>::__dispatch_Lambda_ref_a6c4
                    as unsafe fn(*mut __ctor_aca6___generic_construct_9479_Lambda, *const __base_1_monostate_dce1),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<1>::__dispatch_Lambda_ref_04eb
                    as unsafe fn(*mut __ctor_aca6___generic_construct_9479_Lambda, *const __base_1_monostate_dce1),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<2>::__dispatch_Lambda_ref_5708
                    as unsafe fn(*mut __ctor_aca6___generic_construct_9479_Lambda, *const __base_1_monostate_dce1),
            ),
        ],
    });

impl __visitation___base {
    #[inline]
    pub unsafe fn __visit_alt_Lambda_5b3a(
        __visitor: *mut __dtor___destroy_Lambda<__traits_CopyableAny_2370>,
        __vs: *mut __variant_detail___dtor_ec50d<__traits_CopyableAny_2370, __base_1_CopyableAny_c312>,
    ) {
        rt::known(*Self::__at::<__traits_CopyableAny_2370, __base_1_CopyableAny_c312, 4>(
            __base___visit_alt_Lambda_5b3a___fmatrix.p(),
            __base_1_CopyableAny_c312::__variant_detail_index_const_f4dab(__vs as *const __base_1_CopyableAny_c312),
        ))(
            __visitor,
            __base_1_CopyableAny_c312::__variant_detail___as_base_25b45(__vs as *mut __base_1_CopyableAny_c312),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_Lambda_3bee(
        __visitor: *mut __dtor___destroy_Lambda<__traits_CopyableAny_afc7>,
        __vs: *mut __variant_detail___dtor_ec50d<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146>,
    ) {
        rt::known(*Self::__at::<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146, 3>(
            __base___visit_alt_Lambda_3bee___fmatrix.p(),
            __base_1_CopyableAny_5146::__variant_detail_index_const_c46d1(__vs as *const __base_1_CopyableAny_5146),
        ))(
            __visitor,
            __base_1_CopyableAny_5146::__variant_detail___as_base_bfaed(__vs as *mut __base_1_CopyableAny_5146),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_Lambda_c719(
        __visitor: *mut __dtor___destroy_Lambda<__traits_4550>,
        __vs: *mut __variant_detail___dtor_ec50d<__traits_4550, __base_1_49a7>,
    ) {
        rt::known(*Self::__at::<__traits_4550, __base_1_49a7, 4>(
            __base___visit_alt_Lambda_c719___fmatrix.p(),
            __base_1_49a7::__variant_detail_index_const_f4dab(__vs as *const __base_1_49a7),
        ))(__visitor, __base_1_49a7::__variant_detail___as_base_25b45(__vs as *mut __base_1_49a7));
    }

    #[inline]
    pub unsafe fn __visit_alt_Lambda_50fd(
        __visitor: *mut __dtor___destroy_Lambda<__traits_7b04>,
        __vs: *mut __variant_detail___dtor_ec50d<__traits_7b04, __base_1_9e50>,
    ) {
        rt::known(*Self::__at::<__traits_7b04, __base_1_9e50, 4>(
            __base___visit_alt_Lambda_50fd___fmatrix.p(),
            __base_1_9e50::__variant_detail_index_const_f4dab(__vs as *const __base_1_9e50),
        ))(__visitor, __base_1_9e50::__variant_detail___as_base_25b45(__vs as *mut __base_1_9e50));
    }

    #[inline]
    pub unsafe fn __visit_alt_Lambda_7037(
        __visitor: *mut __dtor___destroy_Lambda<__traits_monostate_25bd>,
        __vs: *mut __variant_detail___dtor_ec50d<__traits_monostate_25bd, __base_1_monostate_dce1>,
    ) {
        rt::known(*Self::__at::<__traits_monostate_25bd, __base_1_monostate_dce1, 3>(
            __base___visit_alt_Lambda_7037___fmatrix.p(),
            __base_1_monostate_dce1::__variant_detail_index_const_c46d1(__vs as *const __base_1_monostate_dce1),
        ))(
            __visitor, __base_1_monostate_dce1::__variant_detail___as_base_bfaed(__vs as *mut __base_1_monostate_dce1)
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_Lambda_fd95(
        __visitor: *mut __dtor___destroy_Lambda<__traits_monostate_usize_26d2>,
        __vs: *mut __variant_detail___dtor_ec50d<__traits_monostate_usize_26d2, __base_1_monostate_a896>,
    ) {
        rt::known(*Self::__at::<__traits_monostate_usize_26d2, __base_1_monostate_a896, 5>(
            __base___visit_alt_Lambda_fd95___fmatrix.p(),
            __base_1_monostate_a896::index(__vs as *const __base_1_monostate_a896),
        ))(
            __visitor, __base_1_monostate_a896::__variant_detail___as_base_0e889(__vs as *mut __base_1_monostate_a896)
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_Lambda_1c8c(
        __visitor: *mut __dtor___destroy_Lambda<__traits_e027>,
        __vs: *mut __variant_detail___dtor_ec50d<__traits_e027, __base_1_2ded>,
    ) {
        rt::known(*Self::__at::<__traits_e027, __base_1_2ded, 3>(
            __base___visit_alt_Lambda_1c8c___fmatrix.p(),
            __base_1_2ded::__variant_detail_index_const_c46d1(__vs as *const __base_1_2ded),
        ))(__visitor, __base_1_2ded::__variant_detail___as_base_bfaed(__vs as *mut __base_1_2ded));
    }

    #[inline]
    pub unsafe fn __visit_alt_Lambda_7d2b(__visitor: *mut __dtor_7f1e___destroy_Lambda, __vs: *mut __dtor_7f1e) {
        rt::known(*Self::__at::<__variant_detail___traits_1b87b<tuple_7018, tuple_7018>, __base_1_9fc3, 2>(
            __base___visit_alt_Lambda_7d2b___fmatrix.p(),
            __base_1_9fc3::__variant_detail_index_const_ed213(__vs as *const __base_1_9fc3),
        ))(__visitor, __base_1_9fc3::__variant_detail___as_base_a5827(__vs as *mut __base_1_9fc3));
    }

    #[inline]
    pub unsafe fn __visit_alt_Lambda_538b(
        __visitor: *mut __dtor___destroy_Lambda<__traits_FunctionType_17e1>,
        __vs: *mut __variant_detail___dtor_ec50d<__traits_FunctionType_17e1, __base_1_FunctionType_a40a>,
    ) {
        rt::known(*Self::__at::<__traits_FunctionType_17e1, __base_1_FunctionType_a40a, 3>(
            __base___visit_alt_Lambda_538b___fmatrix.p(),
            __base_1_FunctionType_a40a::__variant_detail_index_const_c46d1(__vs as *const __base_1_FunctionType_a40a),
        ))(
            __visitor,
            __base_1_FunctionType_a40a::__variant_detail___as_base_bfaed(__vs as *mut __base_1_FunctionType_a40a),
        );
    }
}

pub static __base___visit_alt_Lambda_c719___fmatrix: rt::Const<__Cr___farray_fn_4_4c57a> =
    rt::Const::new(__Cr___farray_fn_4_4c57a {
        __buf_: [
            Some(
                __visitation___base___dispatcher_0b739::<0>::__dispatch_Lambda_ref_e14e
                    as unsafe fn(*mut __dtor___destroy_Lambda<__traits_4550>, *mut __base_1_49a7),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<1>::__dispatch_Lambda_ref_f54f
                    as unsafe fn(*mut __dtor___destroy_Lambda<__traits_4550>, *mut __base_1_49a7),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<2>::__dispatch_Lambda_ref_1c78
                    as unsafe fn(*mut __dtor___destroy_Lambda<__traits_4550>, *mut __base_1_49a7),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<3>::__dispatch_Lambda_ref_d5ea
                    as unsafe fn(*mut __dtor___destroy_Lambda<__traits_4550>, *mut __base_1_49a7),
            ),
        ],
    });

pub static __base___visit_alt_Lambda_50fd___fmatrix: rt::Const<__Cr___farray_fn_4_5c892> =
    rt::Const::new(__Cr___farray_fn_4_5c892 {
        __buf_: [
            Some(
                __visitation___base___dispatcher_0b739::<0>::__dispatch_Lambda_ref_d902
                    as unsafe fn(*mut __dtor___destroy_Lambda<__traits_7b04>, *mut __base_1_9e50),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<1>::__dispatch_Lambda_ref_f2b5
                    as unsafe fn(*mut __dtor___destroy_Lambda<__traits_7b04>, *mut __base_1_9e50),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<2>::__dispatch_Lambda_ref_f2d8
                    as unsafe fn(*mut __dtor___destroy_Lambda<__traits_7b04>, *mut __base_1_9e50),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<3>::__dispatch_Lambda_ref_505d
                    as unsafe fn(*mut __dtor___destroy_Lambda<__traits_7b04>, *mut __base_1_9e50),
            ),
        ],
    });

pub static __base___visit_alt_Lambda_7037___fmatrix: rt::Const<__Cr___farray_fn_3_b1583> =
    rt::Const::new(__Cr___farray_fn_3_b1583 {
        __buf_: [
            Some(
                __visitation___base___dispatcher_0b739::<0>::__dispatch_Lambda_ref_80a4
                    as unsafe fn(*mut __dtor___destroy_Lambda<__traits_monostate_25bd>, *mut __base_1_monostate_dce1),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<1>::__dispatch_Lambda_ref_a8d5
                    as unsafe fn(*mut __dtor___destroy_Lambda<__traits_monostate_25bd>, *mut __base_1_monostate_dce1),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<2>::__dispatch_Lambda_ref_ccf8
                    as unsafe fn(*mut __dtor___destroy_Lambda<__traits_monostate_25bd>, *mut __base_1_monostate_dce1),
            ),
        ],
    });

pub static __base___visit_alt_Lambda_1c8c___fmatrix: rt::Const<__Cr___farray_fn_3_b4c5c> =
    rt::Const::new(__Cr___farray_fn_3_b4c5c {
        __buf_: [
            Some(
                __visitation___base___dispatcher_0b739::<0>::__dispatch_Lambda_ref_85a9
                    as unsafe fn(*mut __dtor___destroy_Lambda<__traits_e027>, *mut __base_1_2ded),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<1>::__dispatch_Lambda_ref_25dc
                    as unsafe fn(*mut __dtor___destroy_Lambda<__traits_e027>, *mut __base_1_2ded),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<2>::__dispatch_Lambda_ref_100c
                    as unsafe fn(*mut __dtor___destroy_Lambda<__traits_e027>, *mut __base_1_2ded),
            ),
        ],
    });

pub static __base___visit_alt_Lambda_fd95___fmatrix: rt::Const<__Cr___farray_fn_5_d1dfe> =
    rt::Const::new(__Cr___farray_fn_5_d1dfe {
        __buf_: [
            Some(
                __visitation___base___dispatcher_0b739::<0>::__dispatch_Lambda_ref_54a8
                    as unsafe fn(
                        *mut __dtor___destroy_Lambda<__traits_monostate_usize_26d2>,
                        *mut __base_1_monostate_a896,
                    ),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<1>::__dispatch_Lambda_ref_d9cc
                    as unsafe fn(
                        *mut __dtor___destroy_Lambda<__traits_monostate_usize_26d2>,
                        *mut __base_1_monostate_a896,
                    ),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<2>::__dispatch_Lambda_ref_c6cb
                    as unsafe fn(
                        *mut __dtor___destroy_Lambda<__traits_monostate_usize_26d2>,
                        *mut __base_1_monostate_a896,
                    ),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<3>::__dispatch_Lambda_ref_f2f1
                    as unsafe fn(
                        *mut __dtor___destroy_Lambda<__traits_monostate_usize_26d2>,
                        *mut __base_1_monostate_a896,
                    ),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<4>::__dispatch_Lambda_ref_eb3c
                    as unsafe fn(
                        *mut __dtor___destroy_Lambda<__traits_monostate_usize_26d2>,
                        *mut __base_1_monostate_a896,
                    ),
            ),
        ],
    });

pub static __base___visit_alt_Lambda_538b___fmatrix: rt::Const<__Cr___farray_fn_3_4dbe2> =
    rt::Const::new(__Cr___farray_fn_3_4dbe2 {
        __buf_: [
            Some(
                __visitation___base___dispatcher_0b739::<0>::__dispatch_Lambda_ref_a2a3
                    as unsafe fn(
                        *mut __dtor___destroy_Lambda<__traits_FunctionType_17e1>,
                        *mut __base_1_FunctionType_a40a,
                    ),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<1>::__dispatch_Lambda_ref_608d
                    as unsafe fn(
                        *mut __dtor___destroy_Lambda<__traits_FunctionType_17e1>,
                        *mut __base_1_FunctionType_a40a,
                    ),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<2>::__dispatch_Lambda_ref_fb1d
                    as unsafe fn(
                        *mut __dtor___destroy_Lambda<__traits_FunctionType_17e1>,
                        *mut __base_1_FunctionType_a40a,
                    ),
            ),
        ],
    });

pub static __base___visit_alt_Lambda_7d2b___fmatrix: rt::Const<__Cr___farray_fn_2_b0dc8> =
    rt::Const::new(__Cr___farray_fn_2_b0dc8 {
        __buf_: [
            Some(
                __visitation___base___dispatcher_0b739::<0>::__dispatch_Lambda_ref_2807
                    as unsafe fn(*mut __dtor_7f1e___destroy_Lambda, *mut __base_1_9fc3),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<1>::__dispatch_Lambda_ref_49f8
                    as unsafe fn(*mut __dtor_7f1e___destroy_Lambda, *mut __base_1_9fc3),
            ),
        ],
    });

pub static __base___visit_alt_Lambda_3bee___fmatrix: rt::Const<__Cr___farray_fn_3_df8d5> =
    rt::Const::new(__Cr___farray_fn_3_df8d5 {
        __buf_: [
            Some(
                __visitation___base___dispatcher_0b739::<0>::__dispatch_Lambda_ref_1bbf
                    as unsafe fn(
                        *mut __dtor___destroy_Lambda<__traits_CopyableAny_afc7>,
                        *mut __base_1_CopyableAny_5146,
                    ),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<1>::__dispatch_Lambda_ref_fad1
                    as unsafe fn(
                        *mut __dtor___destroy_Lambda<__traits_CopyableAny_afc7>,
                        *mut __base_1_CopyableAny_5146,
                    ),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<2>::__dispatch_Lambda_ref_1677
                    as unsafe fn(
                        *mut __dtor___destroy_Lambda<__traits_CopyableAny_afc7>,
                        *mut __base_1_CopyableAny_5146,
                    ),
            ),
        ],
    });

pub static __base___visit_alt_Lambda_5b3a___fmatrix: rt::Const<__Cr___farray_fn_4_e2eea> =
    rt::Const::new(__Cr___farray_fn_4_e2eea {
        __buf_: [
            Some(
                __visitation___base___dispatcher_0b739::<0>::__dispatch_Lambda_ref_e9b2
                    as unsafe fn(
                        *mut __dtor___destroy_Lambda<__traits_CopyableAny_2370>,
                        *mut __base_1_CopyableAny_c312,
                    ),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<1>::__dispatch_Lambda_ref_310f
                    as unsafe fn(
                        *mut __dtor___destroy_Lambda<__traits_CopyableAny_2370>,
                        *mut __base_1_CopyableAny_c312,
                    ),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<2>::__dispatch_Lambda_ref_db8f
                    as unsafe fn(
                        *mut __dtor___destroy_Lambda<__traits_CopyableAny_2370>,
                        *mut __base_1_CopyableAny_c312,
                    ),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<3>::__dispatch_Lambda_ref_5ae7
                    as unsafe fn(
                        *mut __dtor___destroy_Lambda<__traits_CopyableAny_2370>,
                        *mut __base_1_CopyableAny_c312,
                    ),
            ),
        ],
    });

impl __visitation___base___dispatcher_281e9<0> {
    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_2f22(
        __f: *mut __assignment_a117___generic_assign_5ec1_Lambda,
        __vs: *mut __base_1_monostate_dce1,
        __vs_3: *const __base_1_monostate_dce1,
    ) {
        __invoke_Lambda_3bdb(
            __f,
            __access___base::__access___get_alt_T_488_51aaf::<monostate, __Cr_vector_Edge_d92ad, vector_ASTNode>(__vs),
            __access___base::__access___get_alt_T_488_bca7b::<monostate, __Cr_vector_Edge_d92ad, vector_ASTNode>(
                __vs_3,
            ),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_8db2(
        __f: *mut __assignment_a117___generic_assign_d70a_Lambda,
        __vs: *mut __base_1_monostate_dce1,
        __vs_3: *mut __base_1_monostate_dce1,
    ) {
        __invoke_Lambda_c0e8(
            __f,
            __access___base::__access___get_alt_T_488_51aaf::<monostate, __Cr_vector_Edge_d92ad, vector_ASTNode>(__vs),
            __access___base::__access___get_alt_T_488_51aaf::<monostate, __Cr_vector_Edge_d92ad, vector_ASTNode>(
                __vs_3,
            ),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_904d(
        __f: *mut __assignment_5254___generic_assign_dbd6_Lambda,
        __vs: *mut __base_1_FunctionType_a40a,
        __vs_3: *mut __base_1_FunctionType_a40a,
    ) {
        __invoke_Lambda_f9aa(
            __f,
            __access___base::__access___get_alt___base_1_FunctionType_a40a_ref_488_33de7(__vs),
            __access___base::__access___get_alt___base_1_FunctionType_a40a_ref_488_33de7(__vs_3),
        );
    }
}

impl __visitation___base___dispatcher_0b739<0> {
    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_e9b2(
        __f: *mut __dtor___destroy_Lambda<__traits_CopyableAny_2370>,
        __vs: *mut __base_1_CopyableAny_c312,
    ) {
        __Cr___invoke_Lambda_ref_T_88_b0a05::<__traits_CopyableAny_2370, 0>(
            __f,
            __access___base::__access___get_alt___base_1_CopyableAny_c312_ref_488_7b34d(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_1bbf(
        __f: *mut __dtor___destroy_Lambda<__traits_CopyableAny_afc7>,
        __vs: *mut __base_1_CopyableAny_5146,
    ) {
        __Cr___invoke_Lambda_ref_T_88_b0a05::<__traits_CopyableAny_afc7, 0>(
            __f,
            __access___base::__access___get_alt_T_488_51aaf::<
                CopyableAny,
                __Cr_tuple_39ed7<list_CopyableAny>,
                __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_e14e(
        __f: *mut __dtor___destroy_Lambda<__traits_4550>,
        __vs: *mut __base_1_49a7,
    ) {
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_d902(
        __f: *mut __dtor___destroy_Lambda<__traits_7b04>,
        __vs: *mut __base_1_9e50,
    ) {
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_80a4(
        __f: *mut __dtor___destroy_Lambda<__traits_monostate_25bd>,
        __vs: *mut __base_1_monostate_dce1,
    ) {
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_54a8(
        __f: *mut __dtor___destroy_Lambda<__traits_monostate_usize_26d2>,
        __vs: *mut __base_1_monostate_a896,
    ) {
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_85a9(
        __f: *mut __dtor___destroy_Lambda<__traits_e027>,
        __vs: *mut __base_1_2ded,
    ) {
        __invoke_Lambda_125d(__f, __access___base::__access___get_alt___base_1_2ded_ref_488_e9a83(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_2807(__f: *mut __dtor_7f1e___destroy_Lambda, __vs: *mut __base_1_9fc3) {
        __Cr___invoke_Lambda_ref_T_88_b054f::<0>(
            __f,
            __access___base::__access___get_alt_T_488_4179b::<tuple_7018, tuple_7018, __union_1_1_1539>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_a2a3(
        __f: *mut __dtor___destroy_Lambda<__traits_FunctionType_17e1>,
        __vs: *mut __base_1_FunctionType_a40a,
    ) {
        __Cr___invoke_Lambda___alt_0_FunctionType_ref_Lambda_ref___alt_0_FunctionType_ref_88_0761d(
            __f,
            __access___base::__access___get_alt___base_1_FunctionType_a40a_ref_488_33de7(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_5d36(
        __f: *mut __ctor_7157___generic_construct_05c6_Lambda,
        __vs: *const __base_1_CopyableAny_c312,
    ) {
        __Cr___invoke_Lambda___alt_0_CopyableAny_ref_Lambda_ref___alt_0_CopyableAny_ref_88_e4cd6(
            __f,
            __access___base::__get_alt_0_46a7(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_1e61(
        __f: *mut __ctor_5be1___generic_construct_7c08_Lambda,
        __vs: *const __base_1_CopyableAny_5146,
    ) {
        __Cr___invoke_Lambda___alt_0_CopyableAny_ref_Lambda_ref___alt_0_CopyableAny_ref_88_8ec8e(
            __f,
            __access___base::__access___get_alt_T_488_bca7b::<
                CopyableAny,
                __Cr_tuple_39ed7<list_CopyableAny>,
                __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_63ce(
        __f: *mut __ctor_d71c___generic_construct_c408_Lambda,
        __vs: *const __base_1_49a7,
    ) {
        __invoke_Lambda_ref___alt_0_ElementOfImplCorpusType_ref_::<
            u8,
            *const __variant_detail___copy_constructor_f4995<__traits_4550, __base_1_49a7>,
        >(__f, *__access___base::__access___get_alt_T_488_7f28d::<u8>(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_c00e(
        __f: *mut __ctor_9966___generic_construct_15e9_Lambda,
        __vs: *const __base_1_9e50,
    ) {
        __invoke_Lambda_ref___alt_0_ElementOfImplCorpusType_ref_::<
            u16,
            *const __variant_detail___copy_constructor_f4995<__traits_7b04, __base_1_9e50>,
        >(__f, *__access___base::__access___get_alt_T_488_7f28d::<u16>(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_a6c4(
        __f: *mut __ctor_aca6___generic_construct_9479_Lambda,
        __vs: *const __base_1_monostate_dce1,
    ) {
        __Cr___invoke_Lambda_ref___alt_0_monostate_ref_88_c21c5::<
            *const __variant_detail___copy_constructor_f4995<__traits_monostate_25bd, __base_1_monostate_dce1>,
        >(
            __f,
            *__access___base::__access___get_alt_T_488_bca7b::<monostate, __Cr_vector_Edge_d92ad, vector_ASTNode>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_aeb0(
        __f: *mut __ctor_fefc___generic_construct_9641_Lambda,
        __vs: *const __base_1_monostate_a896,
    ) {
        __Cr___invoke_Lambda_ref___alt_0_monostate_ref_88_c8fb7::<
            *const __variant_detail___copy_constructor_f4995<__traits_monostate_usize_26d2, __base_1_monostate_a896>,
        >(__f, *__access___base::__get_alt_0_3463(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_5b57(
        __f: *mut __ctor_659e___generic_construct_db0e_Lambda,
        __vs: *const __base_1_2ded,
    ) {
        __invoke_Lambda_e16a(__f, __access___base::__get_alt_0_1782(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_7eb0(
        __f: *mut __ctor_9bd8___generic_construct_38be_Lambda,
        __vs: *const __base_1_9fc3,
    ) {
        __invoke_Lambda_75ce(__f, __access___base::__get_alt_0_139a(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_bdd8(
        __f: *mut __ctor_c3ab___generic_construct_f304_Lambda,
        __vs: *const __base_1_FunctionType_a40a,
    ) {
        __Cr___invoke_Lambda___alt_0_FunctionType_ref_Lambda_ref___alt_0_FunctionType_ref_88_5e97a(
            __f,
            __access___base::__get_alt_0_6578(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_bfe4(
        __f: *mut __ctor_7157___generic_construct_bcd9_Lambda,
        __vs: *mut __base_1_CopyableAny_c312,
    ) {
        __Cr___invoke_Lambda___alt_0_CopyableAny_Lambda_ref___alt_0_CopyableAny_ref_88_f7927(
            __f,
            __access___base::__access___get_alt___base_1_CopyableAny_c312_ref_488_7b34d(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_7caa(
        __f: *mut __ctor_5be1___generic_construct_2e81_Lambda,
        __vs: *mut __base_1_CopyableAny_5146,
    ) {
        __Cr___invoke_Lambda___alt_0_CopyableAny_Lambda_ref___alt_0_CopyableAny_ref_88_a679d(
            __f,
            __access___base::__access___get_alt_T_488_51aaf::<
                CopyableAny,
                __Cr_tuple_39ed7<list_CopyableAny>,
                __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_63e2(
        __f: *mut __ctor_d71c___generic_construct_ea7e_Lambda,
        __vs: *mut __base_1_49a7,
    ) {
        __invoke_Lambda_ref___alt_0_ElementOfImplCorpusType_ref_::<
            u8,
            __variant_detail___move_constructor_0d429<__traits_4550, __base_1_49a7>,
        >(__f, *__access___base::__access___get_alt_T_488_eca8d::<u8>(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_ac9a(
        __f: *mut __ctor_9966___generic_construct_f2bf_Lambda,
        __vs: *mut __base_1_9e50,
    ) {
        __invoke_Lambda_ref___alt_0_ElementOfImplCorpusType_ref_::<
            u16,
            __variant_detail___move_constructor_0d429<__traits_7b04, __base_1_9e50>,
        >(__f, *__access___base::__access___get_alt_T_488_eca8d::<u16>(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_2a98(
        __f: *mut __ctor_aca6___generic_construct_1a17_Lambda,
        __vs: *mut __base_1_monostate_dce1,
    ) {
        __Cr___invoke_Lambda_ref___alt_0_monostate_ref_88_c21c5::<
            __variant_detail___move_constructor_0d429<__traits_monostate_25bd, __base_1_monostate_dce1>,
        >(
            __f,
            *__access___base::__access___get_alt_T_488_51aaf::<monostate, __Cr_vector_Edge_d92ad, vector_ASTNode>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_4c69(
        __f: *mut __ctor_fefc___generic_construct_30a9_Lambda,
        __vs: *mut __base_1_monostate_a896,
    ) {
        __Cr___invoke_Lambda_ref___alt_0_monostate_ref_88_c8fb7::<
            __variant_detail___move_constructor_0d429<__traits_monostate_usize_26d2, __base_1_monostate_a896>,
        >(__f, *__access___base::__get_alt_0_21db(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_fc2a(
        __f: *mut __ctor_659e___generic_construct_e9f4_Lambda,
        __vs: *mut __base_1_2ded,
    ) {
        __invoke_Lambda_924b(__f, __access___base::__access___get_alt___base_1_2ded_ref_488_e9a83(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_5d9a(
        __f: *mut __ctor_9bd8___generic_construct_0fa4_Lambda,
        __vs: *mut __base_1_9fc3,
    ) {
        __invoke_Lambda_b2ce(
            __f,
            __access___base::__access___get_alt_T_488_4179b::<tuple_7018, tuple_7018, __union_1_1_1539>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_36d6(
        __f: *mut __ctor_c3ab___generic_construct_7013_Lambda,
        __vs: *mut __base_1_FunctionType_a40a,
    ) {
        __invoke_Lambda___alt_0_FunctionType(
            __f,
            __access___base::__access___get_alt___base_1_FunctionType_a40a_ref_488_33de7(__vs),
        );
    }
}

impl __visitation___base___dispatcher_281e9<1> {
    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_3893(
        __f: *mut __assignment_a117___generic_assign_5ec1_Lambda,
        __vs: *mut __base_1_monostate_dce1,
        __vs_3: *const __base_1_monostate_dce1,
    ) {
        __invoke_Lambda_f1b4(
            __f,
            __access___base::__access___get_alt_T_488_eecfb::<monostate, __Cr_vector_Edge_d92ad, vector_ASTNode>(__vs),
            __access___base::__access___get_alt_T_488_bfbfb::<monostate, __Cr_vector_Edge_d92ad, vector_ASTNode>(
                __vs_3,
            ),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_791a(
        __f: *mut __assignment_a117___generic_assign_d70a_Lambda,
        __vs: *mut __base_1_monostate_dce1,
        __vs_3: *mut __base_1_monostate_dce1,
    ) {
        __invoke_Lambda_0ab0(
            __f,
            __access___base::__access___get_alt_T_488_eecfb::<monostate, __Cr_vector_Edge_d92ad, vector_ASTNode>(__vs),
            __access___base::__access___get_alt_T_488_eecfb::<monostate, __Cr_vector_Edge_d92ad, vector_ASTNode>(
                __vs_3,
            ),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_fc31(
        __f: *mut __assignment_5254___generic_assign_dbd6_Lambda,
        __vs: *mut __base_1_FunctionType_a40a,
        __vs_3: *mut __base_1_FunctionType_a40a,
    ) {
        __invoke_Lambda_d597(
            __f,
            __access___base::__access___get_alt___base_1_FunctionType_a40a_ref_488_36b6b(__vs),
            __access___base::__access___get_alt___base_1_FunctionType_a40a_ref_488_36b6b(__vs_3),
        );
    }
}

impl __visitation___base___dispatcher_0b739<1> {
    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_310f(
        __f: *mut __dtor___destroy_Lambda<__traits_CopyableAny_2370>,
        __vs: *mut __base_1_CopyableAny_c312,
    ) {
        __Cr___invoke_Lambda_ref_T_88_b0a05::<__traits_CopyableAny_2370, 1>(
            __f,
            __access___base::__access___get_alt___base_1_CopyableAny_c312_ref_488_7eb6f(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_fad1(
        __f: *mut __dtor___destroy_Lambda<__traits_CopyableAny_afc7>,
        __vs: *mut __base_1_CopyableAny_5146,
    ) {
        __invoke_Lambda_74b2(
            __f,
            __access___base::__access___get_alt_T_488_eecfb::<
                CopyableAny,
                __Cr_tuple_39ed7<list_CopyableAny>,
                __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_f54f(
        __f: *mut __dtor___destroy_Lambda<__traits_4550>,
        __vs: *mut __base_1_49a7,
    ) {
        __Cr___invoke_Lambda_ref_T_88_ebe9f::<u8, 1, variant_i8_ElementOfImplCorpusType>(
            __f,
            __access___base::__access___get_alt_T_488_077dd::<u8>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_f2b5(
        __f: *mut __dtor___destroy_Lambda<__traits_7b04>,
        __vs: *mut __base_1_9e50,
    ) {
        __Cr___invoke_Lambda_ref_T_88_ebe9f::<u16, 1, variant_i8_ElementOfImplCorpusType>(
            __f,
            __access___base::__access___get_alt_T_488_077dd::<u16>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_a8d5(
        __f: *mut __dtor___destroy_Lambda<__traits_monostate_25bd>,
        __vs: *mut __base_1_monostate_dce1,
    ) {
        __Cr___invoke_Lambda_ref_T_88_fd9f5::<__traits_monostate_25bd, 1, RegexpDFA_Edge>(
            __f,
            __access___base::__access___get_alt_T_488_eecfb::<monostate, __Cr_vector_Edge_d92ad, vector_ASTNode>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_d9cc(
        __f: *mut __dtor___destroy_Lambda<__traits_monostate_usize_26d2>,
        __vs: *mut __base_1_monostate_a896,
    ) {
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_25dc(
        __f: *mut __dtor___destroy_Lambda<__traits_e027>,
        __vs: *mut __base_1_2ded,
    ) {
        __invoke_Lambda_2149(__f, __access___base::__access___get_alt___base_1_2ded_ref_488_c3811(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_49f8(__f: *mut __dtor_7f1e___destroy_Lambda, __vs: *mut __base_1_9fc3) {
        __Cr___invoke_Lambda_ref_T_88_b054f::<1>(__f, __access___base::__get_alt___base_1_9fc3_ref(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_608d(
        __f: *mut __dtor___destroy_Lambda<__traits_FunctionType_17e1>,
        __vs: *mut __base_1_FunctionType_a40a,
    ) {
        __Cr___invoke_Lambda___alt_1_StructType_ref_Lambda_ref___alt_1_StructType_ref_88_b48b8(
            __f,
            __access___base::__access___get_alt___base_1_FunctionType_a40a_ref_488_36b6b(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_fc50(
        __f: *mut __ctor_7157___generic_construct_05c6_Lambda,
        __vs: *const __base_1_CopyableAny_c312,
    ) {
        __invoke_Lambda___alt_1_CopyableAny_ref(__f, __access___base::__get_alt_1_850e(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_ccdc(
        __f: *mut __ctor_5be1___generic_construct_7c08_Lambda,
        __vs: *const __base_1_CopyableAny_5146,
    ) {
        __invoke_Lambda_23b7(
            __f,
            __access___base::__access___get_alt_T_488_bfbfb::<
                CopyableAny,
                __Cr_tuple_39ed7<list_CopyableAny>,
                __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_f515(
        __f: *mut __ctor_d71c___generic_construct_c408_Lambda,
        __vs: *const __base_1_49a7,
    ) {
        __Cr___invoke_Lambda_ref___alt_1_82e1_ref_88_6d07b::<u8>(
            __f,
            __access___base::__access___get_alt_T_488_895f3::<u8>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_1aa1(
        __f: *mut __ctor_9966___generic_construct_15e9_Lambda,
        __vs: *const __base_1_9e50,
    ) {
        __Cr___invoke_Lambda_ref___alt_1_82e1_ref_88_6d07b::<u16>(
            __f,
            __access___base::__access___get_alt_T_488_895f3::<u16>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_04eb(
        __f: *mut __ctor_aca6___generic_construct_9479_Lambda,
        __vs: *const __base_1_monostate_dce1,
    ) {
        __invoke_Lambda___alt_1_vector_Edge_ref(
            __f,
            __access___base::__access___get_alt_T_488_bfbfb::<monostate, __Cr_vector_Edge_d92ad, vector_ASTNode>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_21e4(
        __f: *mut __ctor_fefc___generic_construct_9641_Lambda,
        __vs: *const __base_1_monostate_a896,
    ) {
        __invoke_Lambda_ref___alt_1_usize_ref_88::<
            *const __variant_detail___copy_constructor_f4995<__traits_monostate_usize_26d2, __base_1_monostate_a896>,
        >(__f, *__access___base::__get_alt_1_4910(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_3ae6(
        __f: *mut __ctor_659e___generic_construct_db0e_Lambda,
        __vs: *const __base_1_2ded,
    ) {
        __invoke_Lambda_a086(__f, __access___base::__get_alt_1_91ee(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_30b4(
        __f: *mut __ctor_9bd8___generic_construct_38be_Lambda,
        __vs: *const __base_1_9fc3,
    ) {
        __invoke_Lambda_785e(__f, __access___base::__get_alt_1_ab28(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_8014(
        __f: *mut __ctor_c3ab___generic_construct_f304_Lambda,
        __vs: *const __base_1_FunctionType_a40a,
    ) {
        __Cr___invoke_Lambda___alt_1_StructType_ref_Lambda_ref___alt_1_StructType_ref_88_d1cb8(
            __f,
            __access___base::__get_alt_1_6d48(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_d71a(
        __f: *mut __ctor_7157___generic_construct_bcd9_Lambda,
        __vs: *mut __base_1_CopyableAny_c312,
    ) {
        __invoke_Lambda___alt_1_CopyableAny(
            __f,
            __access___base::__access___get_alt___base_1_CopyableAny_c312_ref_488_7eb6f(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_9815(
        __f: *mut __ctor_5be1___generic_construct_2e81_Lambda,
        __vs: *mut __base_1_CopyableAny_5146,
    ) {
        __invoke_Lambda_92dc(
            __f,
            __access___base::__access___get_alt_T_488_eecfb::<
                CopyableAny,
                __Cr_tuple_39ed7<list_CopyableAny>,
                __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_1125(
        __f: *mut __ctor_d71c___generic_construct_ea7e_Lambda,
        __vs: *mut __base_1_49a7,
    ) {
        __Cr___invoke_Lambda_ref___alt_1_82e1_ref_88_11227::<u8>(
            __f,
            __access___base::__access___get_alt_T_488_077dd::<u8>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_9d29(
        __f: *mut __ctor_9966___generic_construct_f2bf_Lambda,
        __vs: *mut __base_1_9e50,
    ) {
        __Cr___invoke_Lambda_ref___alt_1_82e1_ref_88_11227::<u16>(
            __f,
            __access___base::__access___get_alt_T_488_077dd::<u16>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_5783(
        __f: *mut __ctor_aca6___generic_construct_1a17_Lambda,
        __vs: *mut __base_1_monostate_dce1,
    ) {
        __invoke_Lambda___alt_1_vector_Edge(
            __f,
            __access___base::__access___get_alt_T_488_eecfb::<monostate, __Cr_vector_Edge_d92ad, vector_ASTNode>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_bb28(
        __f: *mut __ctor_fefc___generic_construct_30a9_Lambda,
        __vs: *mut __base_1_monostate_a896,
    ) {
        __invoke_Lambda_ref___alt_1_usize_ref_88::<
            __variant_detail___move_constructor_0d429<__traits_monostate_usize_26d2, __base_1_monostate_a896>,
        >(__f, *__access___base::__get_alt_1_9386(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_ceec(
        __f: *mut __ctor_659e___generic_construct_e9f4_Lambda,
        __vs: *mut __base_1_2ded,
    ) {
        __invoke_Lambda_2e77(__f, __access___base::__access___get_alt___base_1_2ded_ref_488_c3811(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_1310(
        __f: *mut __ctor_9bd8___generic_construct_0fa4_Lambda,
        __vs: *mut __base_1_9fc3,
    ) {
        __invoke_Lambda_e3be(__f, __access___base::__get_alt___base_1_9fc3_ref(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_1607(
        __f: *mut __ctor_c3ab___generic_construct_7013_Lambda,
        __vs: *mut __base_1_FunctionType_a40a,
    ) {
        __invoke_Lambda___alt_1_StructType(
            __f,
            __access___base::__access___get_alt___base_1_FunctionType_a40a_ref_488_36b6b(__vs),
        );
    }
}

impl __visitation___base___dispatcher_281e9<2> {
    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_b753(
        __f: *mut __assignment_a117___generic_assign_5ec1_Lambda,
        __vs: *mut __base_1_monostate_dce1,
        __vs_3: *const __base_1_monostate_dce1,
    ) {
        __invoke_Lambda_f22a(
            __f,
            __access___base::__access___get_alt_T_488_a0353::<monostate, __Cr_vector_Edge_d92ad, vector_ASTNode>(__vs),
            __access___base::__access___get_alt_T_488_6bbdf::<monostate, __Cr_vector_Edge_d92ad, vector_ASTNode>(
                __vs_3,
            ),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_d8c1(
        __f: *mut __assignment_a117___generic_assign_d70a_Lambda,
        __vs: *mut __base_1_monostate_dce1,
        __vs_3: *mut __base_1_monostate_dce1,
    ) {
        __invoke_Lambda_1526(
            __f,
            __access___base::__access___get_alt_T_488_a0353::<monostate, __Cr_vector_Edge_d92ad, vector_ASTNode>(__vs),
            __access___base::__access___get_alt_T_488_a0353::<monostate, __Cr_vector_Edge_d92ad, vector_ASTNode>(
                __vs_3,
            ),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_55cb(
        __f: *mut __assignment_5254___generic_assign_dbd6_Lambda,
        __vs: *mut __base_1_FunctionType_a40a,
        __vs_3: *mut __base_1_FunctionType_a40a,
    ) {
        __invoke_Lambda_feac(
            __f,
            __access___base::__access___get_alt___base_1_FunctionType_a40a_ref_488_6c141(__vs),
            __access___base::__access___get_alt___base_1_FunctionType_a40a_ref_488_6c141(__vs_3),
        );
    }
}

impl __visitation___base___dispatcher_0b739<2> {
    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_db8f(
        __f: *mut __dtor___destroy_Lambda<__traits_CopyableAny_2370>,
        __vs: *mut __base_1_CopyableAny_c312,
    ) {
        __Cr___invoke_Lambda_ref_T_88_b0a05::<__traits_CopyableAny_2370, 2>(
            __f,
            __access___base::__access___get_alt___base_1_CopyableAny_c312_ref_488_09371(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_1677(
        __f: *mut __dtor___destroy_Lambda<__traits_CopyableAny_afc7>,
        __vs: *mut __base_1_CopyableAny_5146,
    ) {
        __invoke_Lambda_28a3(
            __f,
            __access___base::__access___get_alt_T_488_a0353::<
                CopyableAny,
                __Cr_tuple_39ed7<list_CopyableAny>,
                __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_1c78(
        __f: *mut __dtor___destroy_Lambda<__traits_4550>,
        __vs: *mut __base_1_49a7,
    ) {
        __Cr___invoke_Lambda_ref_T_88_ebe9f::<u8, 2, i8>(
            __f,
            __access___base::__access___get_alt_T_488_85d87::<u8>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_f2d8(
        __f: *mut __dtor___destroy_Lambda<__traits_7b04>,
        __vs: *mut __base_1_9e50,
    ) {
        __Cr___invoke_Lambda_ref_T_88_ebe9f::<u16, 2, i8>(
            __f,
            __access___base::__access___get_alt_T_488_85d87::<u16>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_ccf8(
        __f: *mut __dtor___destroy_Lambda<__traits_monostate_25bd>,
        __vs: *mut __base_1_monostate_dce1,
    ) {
        __invoke_Lambda_34fd(
            __f,
            __access___base::__access___get_alt_T_488_a0353::<monostate, __Cr_vector_Edge_d92ad, vector_ASTNode>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_c6cb(
        __f: *mut __dtor___destroy_Lambda<__traits_monostate_usize_26d2>,
        __vs: *mut __base_1_monostate_a896,
    ) {
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_100c(
        __f: *mut __dtor___destroy_Lambda<__traits_e027>,
        __vs: *mut __base_1_2ded,
    ) {
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_fb1d(
        __f: *mut __dtor___destroy_Lambda<__traits_FunctionType_17e1>,
        __vs: *mut __base_1_FunctionType_a40a,
    ) {
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_5662(
        __f: *mut __ctor_7157___generic_construct_05c6_Lambda,
        __vs: *const __base_1_CopyableAny_c312,
    ) {
        __invoke_Lambda___alt_2_CopyableAny_ref(__f, __access___base::__get_alt_2_1395(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_cd4e(
        __f: *mut __ctor_5be1___generic_construct_7c08_Lambda,
        __vs: *const __base_1_CopyableAny_5146,
    ) {
        __invoke_Lambda_efe4(
            __f,
            __access___base::__access___get_alt_T_488_6bbdf::<
                CopyableAny,
                __Cr_tuple_39ed7<list_CopyableAny>,
                __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_1054(
        __f: *mut __ctor_d71c___generic_construct_c408_Lambda,
        __vs: *const __base_1_49a7,
    ) {
        __Cr___invoke_Lambda_ref___alt_2_list_tuple_i8_ref_88_b85b9::<u8>(
            __f,
            __access___base::__access___get_alt_T_488_3af7d::<u8>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_3e9d(
        __f: *mut __ctor_9966___generic_construct_15e9_Lambda,
        __vs: *const __base_1_9e50,
    ) {
        __Cr___invoke_Lambda_ref___alt_2_list_tuple_i8_ref_88_b85b9::<u16>(
            __f,
            __access___base::__access___get_alt_T_488_3af7d::<u16>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_5708(
        __f: *mut __ctor_aca6___generic_construct_9479_Lambda,
        __vs: *const __base_1_monostate_dce1,
    ) {
        __invoke_Lambda_fcdf(
            __f,
            __access___base::__access___get_alt_T_488_6bbdf::<monostate, __Cr_vector_Edge_d92ad, vector_ASTNode>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_e383(
        __f: *mut __ctor_fefc___generic_construct_9641_Lambda,
        __vs: *const __base_1_monostate_a896,
    ) {
        __invoke_Lambda_ref___alt_2_f64_ref_88::<
            *const __variant_detail___copy_constructor_f4995<__traits_monostate_usize_26d2, __base_1_monostate_a896>,
        >(__f, *__access___base::__get_alt_2_4839(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_bdce(
        __f: *mut __ctor_659e___generic_construct_db0e_Lambda,
        __vs: *const __base_1_2ded,
    ) {
        __invoke_Lambda_714c(__f, __access___base::__get_alt_2_1e17(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_503d(
        __f: *mut __ctor_c3ab___generic_construct_f304_Lambda,
        __vs: *const __base_1_FunctionType_a40a,
    ) {
        __invoke_Lambda___alt_2_ArrayType_ref(__f, __access___base::__get_alt_2_e49e(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_3584(
        __f: *mut __ctor_7157___generic_construct_bcd9_Lambda,
        __vs: *mut __base_1_CopyableAny_c312,
    ) {
        __invoke_Lambda___alt_2_CopyableAny(
            __f,
            __access___base::__access___get_alt___base_1_CopyableAny_c312_ref_488_09371(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_a61c(
        __f: *mut __ctor_5be1___generic_construct_2e81_Lambda,
        __vs: *mut __base_1_CopyableAny_5146,
    ) {
        __invoke_Lambda_e4ff(
            __f,
            __access___base::__access___get_alt_T_488_a0353::<
                CopyableAny,
                __Cr_tuple_39ed7<list_CopyableAny>,
                __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_d12a(
        __f: *mut __ctor_d71c___generic_construct_ea7e_Lambda,
        __vs: *mut __base_1_49a7,
    ) {
        __Cr___invoke_Lambda_ref___alt_2_list_tuple_i8_ref_88_9992b::<u8>(
            __f,
            __access___base::__access___get_alt_T_488_85d87::<u8>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_bba5(
        __f: *mut __ctor_9966___generic_construct_f2bf_Lambda,
        __vs: *mut __base_1_9e50,
    ) {
        __Cr___invoke_Lambda_ref___alt_2_list_tuple_i8_ref_88_9992b::<u16>(
            __f,
            __access___base::__access___get_alt_T_488_85d87::<u16>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_8679(
        __f: *mut __ctor_aca6___generic_construct_1a17_Lambda,
        __vs: *mut __base_1_monostate_dce1,
    ) {
        __invoke_Lambda___alt_2_vector_ASTNode(
            __f,
            __access___base::__access___get_alt_T_488_a0353::<monostate, __Cr_vector_Edge_d92ad, vector_ASTNode>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_23f0(
        __f: *mut __ctor_fefc___generic_construct_30a9_Lambda,
        __vs: *mut __base_1_monostate_a896,
    ) {
        __invoke_Lambda_ref___alt_2_f64_ref_88::<
            __variant_detail___move_constructor_0d429<__traits_monostate_usize_26d2, __base_1_monostate_a896>,
        >(__f, *__access___base::__get_alt_2_b846(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_8a32(
        __f: *mut __ctor_659e___generic_construct_e9f4_Lambda,
        __vs: *mut __base_1_2ded,
    ) {
        __invoke_Lambda_138a(__f, __access___base::__get_alt_2_380d(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_72ca(
        __f: *mut __ctor_c3ab___generic_construct_7013_Lambda,
        __vs: *mut __base_1_FunctionType_a40a,
    ) {
        __invoke_Lambda___alt_2_ArrayType(
            __f,
            __access___base::__access___get_alt___base_1_FunctionType_a40a_ref_488_6c141(__vs),
        );
    }
}

impl __visitation___base___dispatcher_0b739<3> {
    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_5ae7(
        __f: *mut __dtor___destroy_Lambda<__traits_CopyableAny_2370>,
        __vs: *mut __base_1_CopyableAny_c312,
    ) {
        __Cr___invoke_Lambda_ref_T_88_b0a05::<__traits_CopyableAny_2370, 3>(
            __f,
            __access___base::__access___get_alt___base_1_CopyableAny_c312_ref_488_ab259(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_d5ea(
        __f: *mut __dtor___destroy_Lambda<__traits_4550>,
        __vs: *mut __base_1_49a7,
    ) {
        __Cr___invoke_Lambda_ref_T_88_fd9f5::<__traits_4550, 3, u8>(
            __f,
            __access___base::__access___get_alt_T_488_8dd57::<u8>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_505d(
        __f: *mut __dtor___destroy_Lambda<__traits_7b04>,
        __vs: *mut __base_1_9e50,
    ) {
        __Cr___invoke_Lambda_ref_T_88_fd9f5::<__traits_7b04, 3, u16>(
            __f,
            __access___base::__access___get_alt_T_488_8dd57::<u16>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_f2f1(
        __f: *mut __dtor___destroy_Lambda<__traits_monostate_usize_26d2>,
        __vs: *mut __base_1_monostate_a896,
    ) {
        __Cr___invoke_Lambda_ref_T_88_500c7::<__traits_monostate_usize_26d2, 3>(
            __f,
            __access___base::__access___get_alt___base_1_monostate_a896_ref_488_b692d(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_4222(
        __f: *mut __ctor_7157___generic_construct_05c6_Lambda,
        __vs: *const __base_1_CopyableAny_c312,
    ) {
        __invoke_Lambda___alt_3_CopyableAny_ref(__f, __access___base::__get_alt_3_b04f(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_573f(
        __f: *mut __ctor_d71c___generic_construct_c408_Lambda,
        __vs: *const __base_1_49a7,
    ) {
        __invoke_Lambda___alt_3_vector_u8_ref(__f, __access___base::__access___get_alt_T_488_b76ef::<u8>(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_ef05(
        __f: *mut __ctor_9966___generic_construct_15e9_Lambda,
        __vs: *const __base_1_9e50,
    ) {
        __invoke_Lambda___alt_3_vector_u16_ref(__f, __access___base::__access___get_alt_T_488_b76ef::<u16>(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_151f(
        __f: *mut __ctor_fefc___generic_construct_9641_Lambda,
        __vs: *const __base_1_monostate_a896,
    ) {
        __invoke_Lambda___alt_3_string_ref(__f, __access___base::__get_alt_3_7252(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_6a9e(
        __f: *mut __ctor_7157___generic_construct_bcd9_Lambda,
        __vs: *mut __base_1_CopyableAny_c312,
    ) {
        __invoke_Lambda___alt_3_CopyableAny(
            __f,
            __access___base::__access___get_alt___base_1_CopyableAny_c312_ref_488_ab259(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_d766(
        __f: *mut __ctor_d71c___generic_construct_ea7e_Lambda,
        __vs: *mut __base_1_49a7,
    ) {
        __Cr___invoke_Lambda_ref_T_88_f43e9::<u8>(__f, __access___base::__access___get_alt_T_488_8dd57::<u8>(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_794b(
        __f: *mut __ctor_9966___generic_construct_f2bf_Lambda,
        __vs: *mut __base_1_9e50,
    ) {
        __Cr___invoke_Lambda_ref_T_88_f43e9::<u16>(__f, __access___base::__access___get_alt_T_488_8dd57::<u16>(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_6585(
        __f: *mut __ctor_fefc___generic_construct_30a9_Lambda,
        __vs: *mut __base_1_monostate_a896,
    ) {
        __invoke_Lambda___alt_3_string(
            __f,
            __access___base::__access___get_alt___base_1_monostate_a896_ref_488_b692d(__vs),
        );
    }
}

impl __visitation___base___dispatcher_0b739<4> {
    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_eb3c(
        __f: *mut __dtor___destroy_Lambda<__traits_monostate_usize_26d2>,
        __vs: *mut __base_1_monostate_a896,
    ) {
        __invoke_Lambda_c6b0(__f, __access___base::__access___get_alt___base_1_monostate_a896_ref_488_0a917(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_2ea4(
        __f: *mut __ctor_fefc___generic_construct_9641_Lambda,
        __vs: *const __base_1_monostate_a896,
    ) {
        __invoke_Lambda_ef1c(__f, __access___base::__get_alt_4_a7ed(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_0772(
        __f: *mut __ctor_fefc___generic_construct_30a9_Lambda,
        __vs: *mut __base_1_monostate_a896,
    ) {
        __invoke_Lambda___alt_4_vector_IRObject(
            __f,
            __access___base::__access___get_alt___base_1_monostate_a896_ref_488_0a917(__vs),
        );
    }
}

impl __alt<0, tuple_4b37> {
    #[inline]
    pub unsafe fn __variant_detail_dtor_77056(this: *mut Self) {
        tuple_4b37::__Cr_dtor_e0165(&raw mut (*this).__value);
    }

    #[inline]
    pub unsafe fn ctor_4ecc(this: *mut Self, p1: in_place_t, __args: *const tuple_4b37) {
        tuple_4b37::__Cr_ctor_tuple_4b37_ref_5ff42(&raw mut (*this).__value, __args);
    }

    #[inline]
    pub unsafe fn ctor_4c7c(this: *mut Self, p1: in_place_t, __args: *mut tuple_4b37) {
        tuple_4b37::__Cr_ctor_tuple_4b37_ref_9744f(&raw mut (*this).__value, __args);
    }
}

impl __alt<0, FunctionType> {
    #[inline]
    pub unsafe fn __variant_detail_dtor_5e654(this: *mut Self) { FunctionType::dtor(&raw mut (*this).__value); }

    #[inline]
    pub unsafe fn ctor_FunctionType_ref(this: *mut Self, p1: in_place_t, __args: *const FunctionType) {
        FunctionType::ctor(&raw mut (*this).__value, __args);
    }

    #[inline]
    pub unsafe fn new_FunctionType(p1: in_place_t, __args: *mut FunctionType) -> Self {
        Self { __value: FunctionType::new(__args) }
    }
}

impl __alt_1_tuple_list_CopyableAny {
    #[inline]
    pub unsafe fn __variant_detail_dtor_59adb(this: *mut Self) {
        __Cr_tuple_39ed7::<list_CopyableAny>::__Cr_dtor_987c6(&raw mut (*this).__value);
    }

    #[inline]
    pub unsafe fn ctor_tuple_list_CopyableAny_ref(
        this: *mut Self,
        p1: in_place_t,
        __args: *const __Cr_tuple_39ed7<list_CopyableAny>,
    ) {
        __Cr_tuple_39ed7::<list_CopyableAny>::ctor_tuple_list_CopyableAny_ref(&raw mut (*this).__value, __args);
    }
}

impl __alt_1_67f6 {
    #[inline]
    pub unsafe fn __variant_detail_dtor_ab331(this: *mut Self) {
        __Cr_tuple_39ed7::<list_c801>::__Cr_dtor_33bbd(&raw mut (*this).__value);
    }

    #[inline]
    pub unsafe fn ctor_9111(this: *mut Self, p1: in_place_t, __args: *const __Cr_tuple_39ed7<list_c801>) {
        __Cr_tuple_39ed7::<list_c801>::ctor_tuple_a178_ref(&raw mut (*this).__value, __args);
    }
}

impl __alt<1, StructType> {
    #[inline]
    pub unsafe fn __variant_detail_dtor_951e8(this: *mut Self) { StructType::dtor(&raw mut (*this).__value); }

    #[inline]
    pub unsafe fn ctor_StructType_ref(this: *mut Self, p1: in_place_t, __args: *const StructType) {
        StructType::ctor(&raw mut (*this).__value, __args);
    }

    #[inline]
    pub unsafe fn new_StructType(p1: in_place_t, __args: *mut StructType) -> Self {
        Self { __value: StructType::new(__args) }
    }
}

impl __alt_2_81b2 {
    #[inline]
    pub unsafe fn __variant_detail_dtor_c6cd4(this: *mut Self) {
        __Cr_tuple_39ed7::<list_tuple_string_CopyableAny>::__Cr_dtor_3876e(&raw mut (*this).__value);
    }

    #[inline]
    pub unsafe fn ctor_f15c(
        this: *mut Self,
        p1: in_place_t,
        __args: *const __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    ) {
        __Cr_tuple_39ed7::<list_tuple_string_CopyableAny>::ctor_tuple_list_tuple_string_CopyableAny_ref(
            &raw mut (*this).__value,
            __args,
        );
    }
}

impl __alt<2, vector_ASTNode> {
    #[inline]
    pub unsafe fn __variant_detail_dtor_6b286(this: *mut Self) {
        vector_ASTNode::__Cr_dtor_630ca(&raw mut (*this).__value);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_vector_ASTNode_ref_in_place_t_vector_ASTNode_ref_684_a2c5d(
        this: *mut Self,
        p1: in_place_t,
        __args: *const vector_ASTNode,
    ) {
        vector_ASTNode::ctor_vector_ASTNode_ref(&raw mut (*this).__value, __args);
    }

    #[inline]
    pub unsafe fn ctor_initializer_list_ASTNode_ref(
        this: *mut Self,
        p1: in_place_t,
        __args: initializer_list<ASTNode>,
    ) {
        vector_ASTNode::ctor_initializer_list_ASTNode(&raw mut (*this).__value, __args);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_vector_ASTNode_ref_in_place_t_vector_ASTNode_ref_684_d4eae(
        this: *mut Self,
        p1: in_place_t,
        __args: *mut vector_ASTNode,
    ) {
        vector_ASTNode::ctor_vector_ASTNode_ref(&raw mut (*this).__value, __args);
    }
}

impl __alt<4, vector_IRObject> {
    #[inline]
    pub unsafe fn __variant_detail_dtor_2aeba(this: *mut Self) {
        vector_IRObject::__Cr_dtor_d0921(&raw mut (*this).__value);
    }

    #[inline]
    pub unsafe fn ctor_vector_IRObject_ref(this: *mut Self, p1: in_place_t, __args: *const vector_IRObject) {
        vector_IRObject::ctor_vector_IRObject_ref(&raw mut (*this).__value, __args);
    }
}

impl __alt<0, monostate> {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_t_684_b63b4(p1: in_place_t) -> Self {
        Self { __value: rt::zeroed!(monostate) }
    }
}

impl __alt<1, __Cr_vector_Edge_d92ad> {
    #[inline]
    pub unsafe fn ctor_vector_Edge_ref(this: *mut Self, p1: in_place_t, __args: *mut __Cr_vector_Edge_d92ad) {
        __Cr_vector_Edge_d92ad::__Cr_ctor_T_b7b0f(&raw mut (*this).__value, __args);
    }
}

impl __alt<1, usize> {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_t_684_351a3(p1: in_place_t) -> Self { Self { __value: 0 } }
}

impl __alt<2, f64> {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_t_684_cce09(p1: in_place_t) -> Self { Self { __value: 0.0 } }
}

impl __alt_3_string {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_t) { <basic_string<i8>>::ctor(&raw mut (*this).__value); }

    #[inline]
    pub unsafe fn ctor_string_ref_in_place_t_string_ref_684(
        this: *mut Self,
        p1: in_place_t,
        __args: *const basic_string<i8>,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).__value, __args);
    }
}

impl __alt<3, vector_JsType> {
    #[inline]
    pub unsafe fn ctor_vector_u8_ref(this: *mut Self, p1: in_place_t, __args: *const vector_JsType) {
        vector_JsType::__Cr_ctor_T_02379(&raw mut (*this).__value, __args);
    }
}

impl __union_0_0_47b5 {
    #[inline]
    pub unsafe fn new_2_2194(p1: in_place_index_t<2>, __args: *mut tuple_cefd) -> Self {
        Self {
            __tail: __union_0_1_4488::__variant_detail_new_in_place_index_t_1_T_724_bd8ab(in_place_index_1, __args),
            _of: std::marker::PhantomData,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_0_CopyableAny_8e33 {
    pub __head: __alt<0, CopyableAny>,
}

impl __union_1_0_CopyableAny_8e33 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const self.__head as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_1_1_CopyableAny_8b23 {
        &raw const self.__head as *mut __union_1_1_CopyableAny_8b23
    }
}

impl __union_1_0_CopyableAny_8e33 {
    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self {
        let mut this = Self { __head: rt::room!(__alt<0, CopyableAny>) };
        *this.__dummy() = 0;
        this
    }

    #[inline]
    pub unsafe fn new_1_CopyableAny_ref(p1: in_place_index_t<1>, __args: *const CopyableAny) -> Self {
        let mut this = Self { __head: rt::room!(__alt<0, CopyableAny>) };
        *this.__tail() = __union_1_1_CopyableAny_8b23::new_CopyableAny_ref(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_1_CopyableAny(p1: in_place_index_t<1>, __args: *mut CopyableAny) -> Self {
        let mut this = Self { __head: rt::room!(__alt<0, CopyableAny>) };
        *this.__tail() = __union_1_1_CopyableAny_8b23::new_CopyableAny(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_2_CopyableAny_ref(p1: in_place_index_t<2>, __args: *const CopyableAny) -> Self {
        let mut this = Self { __head: rt::room!(__alt<0, CopyableAny>) };
        *this.__tail() = __union_1_1_CopyableAny_8b23::new_1_CopyableAny_ref(in_place_index_1, __args);
        this
    }

    #[inline]
    pub unsafe fn new_2_CopyableAny(p1: in_place_index_t<2>, __args: *mut CopyableAny) -> Self {
        let mut this = Self { __head: rt::room!(__alt<0, CopyableAny>) };
        *this.__tail() = __union_1_1_CopyableAny_8b23::new_1_CopyableAny(in_place_index_1, __args);
        this
    }

    #[inline]
    pub unsafe fn new_3_CopyableAny_ref(p1: in_place_index_t<3>, __args: *const CopyableAny) -> Self {
        let mut this = Self { __head: rt::room!(__alt<0, CopyableAny>) };
        *this.__tail() = __union_1_1_CopyableAny_8b23::new_2_CopyableAny_ref(in_place_index_2, __args);
        this
    }

    #[inline]
    pub unsafe fn new_3_CopyableAny(p1: in_place_index_t<3>, __args: *mut CopyableAny) -> Self {
        let mut this = Self { __head: rt::room!(__alt<0, CopyableAny>) };
        *this.__tail() = __union_1_1_CopyableAny_8b23::new_2_CopyableAny(in_place_index_2, __args);
        this
    }

    #[inline]
    pub unsafe fn new_CopyableAny_ref(p1: in_place_index_t<0>, __args: *const CopyableAny) -> Self {
        Self {
            __head: __alt::<0, CopyableAny>::__variant_detail_new_in_place_t_CopyableAny_ref_684_a495f(
                in_place, __args,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_CopyableAny(p1: in_place_index_t<0>, __args: *mut CopyableAny) -> Self {
        Self {
            __head: __alt::<0, CopyableAny>::__variant_detail_new_in_place_t_CopyableAny_ref_684_fcd77(
                in_place, __args,
            ),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl __union_1_0_CopyableAny_6f70 {
    #[inline]
    pub unsafe fn ctor_1_tuple_list_CopyableAny_ref(
        this: *mut Self,
        p1: in_place_index_t<1>,
        __args: *const __Cr_tuple_39ed7<list_CopyableAny>,
    ) {
        __union_1_1_a35c::ctor_tuple_list_CopyableAny_ref(&raw mut (*this).__tail, in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn ctor_1_tuple_list_CopyableAny(
        this: *mut Self,
        p1: in_place_index_t<1>,
        __args: *mut __Cr_tuple_39ed7<list_CopyableAny>,
    ) {
        __union_1_1_a35c::ctor_tuple_list_CopyableAny(&raw mut (*this).__tail, in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn ctor_2_ff77(
        this: *mut Self,
        p1: in_place_index_t<2>,
        __args: *const __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    ) {
        __union_1_1_a35c::ctor_1_94c6(&raw mut (*this).__tail, in_place_index_1, __args);
    }

    #[inline]
    pub unsafe fn ctor_2_4ed5(
        this: *mut Self,
        p1: in_place_index_t<2>,
        __args: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    ) {
        __union_1_1_a35c::ctor_1_95e4(&raw mut (*this).__tail, in_place_index_1, __args);
    }

    #[inline]
    pub unsafe fn new_CopyableAny_ref(p1: in_place_index_t<0>, __args: *const CopyableAny) -> Self {
        let mut this = Self { __tail: rt::room!(__union_1_1_a35c), _of: std::marker::PhantomData };
        *this.__head() =
            __alt::<0, CopyableAny>::__variant_detail_new_in_place_t_CopyableAny_ref_684_a495f(in_place, __args);
        this
    }

    #[inline]
    pub unsafe fn new_CopyableAny(p1: in_place_index_t<0>, __args: *mut CopyableAny) -> Self {
        let mut this = Self { __tail: rt::room!(__union_1_1_a35c), _of: std::marker::PhantomData };
        *this.__head() =
            __alt::<0, CopyableAny>::__variant_detail_new_in_place_t_CopyableAny_ref_684_fcd77(in_place, __args);
        this
    }
}

impl __union_1_0_a1c4 {
    #[inline]
    pub unsafe fn ctor_3_vector_u8_ref(this: *mut Self, p1: in_place_index_t<3>, __args: *const vector_JsType) {
        __union_1_1_a5a8::ctor_2_vector_u8_ref(&raw mut (*this).__tail, in_place_index_2, __args);
    }
}

impl __union_1_0_19a5 {
    #[inline]
    pub unsafe fn ctor_3_vector_u16_ref(this: *mut Self, p1: in_place_index_t<3>, __args: *const vector_u16) {
        __union_1_1_deed::ctor_2_vector_u16_ref(&raw mut (*this).__tail, in_place_index_2, __args);
    }
}

impl __union_1_0_monostate_959e {
    #[inline]
    pub unsafe fn __variant_detail_ctor_1_vector_Edge_ref_in_place_index_t_1_vector_Edge_ref_726_54808(
        this: *mut Self,
        p1: in_place_index_t<1>,
        __args: *const __Cr_vector_Edge_d92ad,
    ) {
        __union_1_1_vector_Edge_vector_ASTNode::__variant_detail_ctor_vector_Edge_ref_in_place_index_t_0_vector_Edge_ref_726_94584(&raw mut (*this).__tail, in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_1_vector_Edge_ref_in_place_index_t_1_vector_Edge_ref_726_b5cb7(
        this: *mut Self,
        p1: in_place_index_t<1>,
        __args: *mut __Cr_vector_Edge_d92ad,
    ) {
        __union_1_1_vector_Edge_vector_ASTNode::__variant_detail_ctor_vector_Edge_ref_in_place_index_t_0_vector_Edge_ref_726_f9a98(&raw mut (*this).__tail, in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn new_1_vector_Edge(p1: in_place_index_t<1>, __args: *mut __Cr_vector_Edge_d92ad) -> Self {
        Self {
            __tail: __union_1_1_vector_Edge_vector_ASTNode::new_vector_Edge(in_place_index_0, __args),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_2_vector_ASTNode_ref_in_place_index_t_2_vector_ASTNode_ref_726_eb0db(
        this: *mut Self,
        p1: in_place_index_t<2>,
        __args: *const vector_ASTNode,
    ) {
        __union_1_1_vector_Edge_vector_ASTNode::__variant_detail_ctor_1_vector_ASTNode_ref_in_place_index_t_1_vector_ASTNode_ref_726_42fcb(&raw mut (*this).__tail, in_place_index_1, __args);
    }

    #[inline]
    pub unsafe fn ctor_2_initializer_list_ASTNode_ref(
        this: *mut Self,
        p1: in_place_index_t<2>,
        __args: initializer_list<ASTNode>,
    ) {
        __union_1_1_vector_Edge_vector_ASTNode::ctor_1_initializer_list_ASTNode_ref(
            &raw mut (*this).__tail,
            in_place_index_1,
            __args,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_2_vector_ASTNode_ref_in_place_index_t_2_vector_ASTNode_ref_726_0c01c(
        this: *mut Self,
        p1: in_place_index_t<2>,
        __args: *mut vector_ASTNode,
    ) {
        __union_1_1_vector_Edge_vector_ASTNode::__variant_detail_ctor_1_vector_ASTNode_ref_in_place_index_t_1_vector_ASTNode_ref_726_fb9b6(&raw mut (*this).__tail, in_place_index_1, __args);
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_726_b43a6(p1: in_place_index_t<0>) -> Self {
        let mut this =
            Self { __tail: rt::room!(__union_1_1_vector_Edge_vector_ASTNode), _of: std::marker::PhantomData };
        *this.__head() = __alt::<0, monostate>::__variant_detail_new_in_place_t_684_b63b4(in_place);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_0_monostate_3ca4 {
    pub __tail: __union_1_1_usize_f64_07af,
}

impl __union_1_0_monostate_3ca4 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const self.__tail as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt<0, monostate> { &raw const self.__tail as *mut __alt<0, monostate> }
}

impl __union_1_0_monostate_3ca4 {
    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self {
        let mut this = Self { __tail: rt::room!(__union_1_1_usize_f64_07af) };
        *this.__dummy() = 0;
        this
    }

    #[inline]
    pub unsafe fn new_1(p1: in_place_index_t<1>) -> Self {
        Self { __tail: __union_1_1_usize_f64_07af::new_in_place_index_t_0_726(in_place_index_0) }
    }

    #[inline]
    pub unsafe fn new_2(p1: in_place_index_t<2>) -> Self {
        Self { __tail: __union_1_1_usize_f64_07af::new_1(in_place_index_1) }
    }

    #[inline]
    pub unsafe fn ctor_3_string_ref(this: *mut Self, p1: in_place_index_t<3>, __args: *const basic_string<i8>) {
        __union_1_1_usize_f64_07af::ctor_2_string_ref(&raw mut (*this).__tail, in_place_index_2, __args);
    }

    #[inline]
    pub unsafe fn ctor_3_string(this: *mut Self, p1: in_place_index_t<3>, __args: *mut basic_string<i8>) {
        __union_1_1_usize_f64_07af::ctor_2_string(&raw mut (*this).__tail, in_place_index_2, __args);
    }

    #[inline]
    pub unsafe fn ctor_3(this: *mut Self, p1: in_place_index_t<3>) {
        __union_1_1_usize_f64_07af::ctor_2(&raw mut (*this).__tail, in_place_index_2);
    }

    #[inline]
    pub unsafe fn ctor_4_vector_IRObject_ref(this: *mut Self, p1: in_place_index_t<4>, __args: *const vector_IRObject) {
        __union_1_1_usize_f64_07af::ctor_3_vector_IRObject_ref(&raw mut (*this).__tail, in_place_index_3, __args);
    }

    #[inline]
    pub unsafe fn new_4_vector_IRObject(p1: in_place_index_t<4>, __args: *mut vector_IRObject) -> Self {
        Self { __tail: __union_1_1_usize_f64_07af::new_3_vector_IRObject(in_place_index_3, __args) }
    }

    #[inline]
    pub unsafe fn new_4(p1: in_place_index_t<4>) -> Self {
        Self { __tail: __union_1_1_usize_f64_07af::new_3(in_place_index_3) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_0_726(p1: in_place_index_t<0>) -> Self {
        let mut this = Self { __tail: rt::room!(__union_1_1_usize_f64_07af) };
        *this.__head() = __alt::<0, monostate>::__variant_detail_new_in_place_t_684_b63b4(in_place);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_0_88a5 {
    pub bytes: [u64; 9],
}

impl __union_1_0_88a5 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const self.bytes as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt<0, tuple_4b37> { &raw const self.bytes as *mut __alt<0, tuple_4b37> }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_1_1_176d { &raw const self.bytes as *mut __union_1_1_176d }
}

impl __union_1_0_88a5 {
    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self {
        let mut this = Self { bytes: [0; 9] };
        *this.__dummy() = 0;
        this
    }

    #[inline]
    pub unsafe fn ctor_1_f544(this: *mut Self, p1: in_place_index_t<1>, __args: *const __Cr_tuple_39ed7<list_c801>) {
        __union_1_1_176d::ctor_fc89((*this).__tail(), in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn ctor_1_e211(this: *mut Self, p1: in_place_index_t<1>, __args: *mut __Cr_tuple_39ed7<list_c801>) {
        __union_1_1_176d::ctor_df2d((*this).__tail(), in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn new_2_3718(p1: in_place_index_t<2>, __args: *const __Cr_tuple_39ed7<tuple_f893>) -> Self {
        let mut this = Self { bytes: [0; 9] };
        *this.__tail() = __union_1_1_176d::new_1_cf32(in_place_index_1, __args);
        this
    }

    #[inline]
    pub unsafe fn new_2_75f6(p1: in_place_index_t<2>, __args: *mut __Cr_tuple_39ed7<tuple_f893>) -> Self {
        let mut this = Self { bytes: [0; 9] };
        *this.__tail() = __union_1_1_176d::new_1_771a(in_place_index_1, __args);
        this
    }

    #[inline]
    pub unsafe fn ctor_812e(this: *mut Self, p1: in_place_index_t<0>, __args: *const tuple_4b37) {
        __alt::<0, tuple_4b37>::ctor_4ecc((*this).__head(), in_place, __args);
    }

    #[inline]
    pub unsafe fn ctor_e577(this: *mut Self, p1: in_place_index_t<0>, __args: *mut tuple_4b37) {
        __alt::<0, tuple_4b37>::ctor_4c7c((*this).__head(), in_place, __args);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl __union_1_0_48b1 {
    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self {
        let mut this = Self { __head: rt::room!(__alt<0, tuple_7018>), _of: std::marker::PhantomData };
        *this.__dummy() = 0;
        this
    }

    #[inline]
    pub unsafe fn ctor_1_62e8(this: *mut Self, p1: in_place_index_t<1>, __args: *const tuple_7018) {
        __union_1_1_1539::ctor_5d32((*this).__tail(), in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn ctor_1_0878(this: *mut Self, p1: in_place_index_t<1>, __args: *mut tuple_7018) {
        __union_1_1_1539::ctor_74a7((*this).__tail(), in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn ctor_d5b5(this: *mut Self, p1: in_place_index_t<0>, __args: *const tuple_7018) {
        __alt::<0, tuple_7018>::__variant_detail_ctor_in_place_t_tuple_7018_ref_684_af98d(
            &raw mut (*this).__head,
            in_place,
            __args,
        );
    }

    #[inline]
    pub unsafe fn ctor_4a4f(this: *mut Self, p1: in_place_index_t<0>, __args: *mut tuple_7018) {
        __alt::<0, tuple_7018>::__variant_detail_ctor_in_place_t_tuple_7018_ref_684_9dc83(
            &raw mut (*this).__head,
            in_place,
            __args,
        );
    }
}

impl __union_1_0_FunctionType_3b3d {
    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self {
        let mut this = Self { __head: rt::room!(__alt<0, FunctionType>), _of: std::marker::PhantomData };
        *this.__dummy() = 0;
        this
    }

    #[inline]
    pub unsafe fn ctor_1_StructType_ref(this: *mut Self, p1: in_place_index_t<1>, __args: *const StructType) {
        __union_1_1_StructType_ArrayType::ctor_StructType_ref((*this).__tail(), in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn new_1_StructType(p1: in_place_index_t<1>, __args: *mut StructType) -> Self {
        let mut this = Self { __head: rt::room!(__alt<0, FunctionType>), _of: std::marker::PhantomData };
        *this.__tail() = __union_1_1_StructType_ArrayType::new_StructType(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_2_ArrayType_ref(p1: in_place_index_t<2>, __args: *const ArrayType) -> Self {
        let mut this = Self { __head: rt::room!(__alt<0, FunctionType>), _of: std::marker::PhantomData };
        *this.__tail() = __union_1_1_StructType_ArrayType::new_1_ArrayType_ref(in_place_index_1, __args);
        this
    }

    #[inline]
    pub unsafe fn new_2_ArrayType(p1: in_place_index_t<2>, __args: *mut ArrayType) -> Self {
        let mut this = Self { __head: rt::room!(__alt<0, FunctionType>), _of: std::marker::PhantomData };
        *this.__tail() = __union_1_1_StructType_ArrayType::new_in_place_index_t_1(in_place_index_1, __args);
        this
    }

    #[inline]
    pub unsafe fn ctor_FunctionType_ref(this: *mut Self, p1: in_place_index_t<0>, __args: *const FunctionType) {
        __alt::<0, FunctionType>::ctor_FunctionType_ref(&raw mut (*this).__head, in_place, __args);
    }

    #[inline]
    pub unsafe fn new_FunctionType(p1: in_place_index_t<0>, __args: *mut FunctionType) -> Self {
        Self { __head: __alt::<0, FunctionType>::new_FunctionType(in_place, __args), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl __union_1_1_CopyableAny_8b23 {
    #[inline]
    pub unsafe fn new_1_CopyableAny_ref(p1: in_place_index_t<1>, __args: *const CopyableAny) -> Self {
        let mut this = Self { __head: rt::room!(__alt<1, CopyableAny>), _of: std::marker::PhantomData };
        *this.__tail() = __union_1_2_CopyableAny_CopyableAny::new_CopyableAny_ref(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_1_CopyableAny(p1: in_place_index_t<1>, __args: *mut CopyableAny) -> Self {
        let mut this = Self { __head: rt::room!(__alt<1, CopyableAny>), _of: std::marker::PhantomData };
        *this.__tail() = __union_1_2_CopyableAny_CopyableAny::new_CopyableAny(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_2_CopyableAny_ref(p1: in_place_index_t<2>, __args: *const CopyableAny) -> Self {
        let mut this = Self { __head: rt::room!(__alt<1, CopyableAny>), _of: std::marker::PhantomData };
        *this.__tail() = __union_1_2_CopyableAny_CopyableAny::new_1_CopyableAny_ref(in_place_index_1, __args);
        this
    }

    #[inline]
    pub unsafe fn new_2_CopyableAny(p1: in_place_index_t<2>, __args: *mut CopyableAny) -> Self {
        let mut this = Self { __head: rt::room!(__alt<1, CopyableAny>), _of: std::marker::PhantomData };
        *this.__tail() = __union_1_2_CopyableAny_CopyableAny::new_1_CopyableAny(in_place_index_1, __args);
        this
    }

    #[inline]
    pub unsafe fn new_CopyableAny_ref(p1: in_place_index_t<0>, __args: *const CopyableAny) -> Self {
        Self {
            __head: __alt::<1, CopyableAny>::__variant_detail_new_in_place_t_CopyableAny_ref_684_a495f(
                in_place, __args,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_CopyableAny(p1: in_place_index_t<0>, __args: *mut CopyableAny) -> Self {
        Self {
            __head: __alt::<1, CopyableAny>::__variant_detail_new_in_place_t_CopyableAny_ref_684_fcd77(
                in_place, __args,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

impl __union_1_1_a5a8 {
    #[inline]
    pub unsafe fn ctor_2_vector_u8_ref(this: *mut Self, p1: in_place_index_t<2>, __args: *const vector_JsType) {
        __union_1_2_list_tuple_i8_vector_u8::ctor_1_vector_u8_ref((*this).__tail(), in_place_index_1, __args);
    }
}

impl __union_1_1_deed {
    #[inline]
    pub unsafe fn ctor_2_vector_u16_ref(this: *mut Self, p1: in_place_index_t<2>, __args: *const vector_u16) {
        __union_1_2_list_tuple_i8_vector_u16::ctor_1_vector_u16_ref((*this).__tail(), in_place_index_1, __args);
    }
}

impl __union_1_1_a35c {
    #[inline]
    pub unsafe fn ctor_1_94c6(
        this: *mut Self,
        p1: in_place_index_t<1>,
        __args: *const __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    ) {
        __union_1_2_0fdc::ctor_91be((*this).__tail(), in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn ctor_1_95e4(
        this: *mut Self,
        p1: in_place_index_t<1>,
        __args: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    ) {
        __union_1_2_0fdc::ctor_ffa7((*this).__tail(), in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn ctor_tuple_list_CopyableAny_ref(
        this: *mut Self,
        p1: in_place_index_t<0>,
        __args: *const __Cr_tuple_39ed7<list_CopyableAny>,
    ) {
        __alt_1_tuple_list_CopyableAny::ctor_tuple_list_CopyableAny_ref(&raw mut (*this).__head, in_place, __args);
    }

    #[inline]
    pub unsafe fn ctor_tuple_list_CopyableAny(
        this: *mut Self,
        p1: in_place_index_t<0>,
        __args: *mut __Cr_tuple_39ed7<list_CopyableAny>,
    ) {
        __alt_1_tuple_list_CopyableAny::__variant_detail_ctor_in_place_t_T_684_c35fd(
            &raw mut (*this).__head,
            in_place,
            __args,
        );
    }
}

impl __union_1_1_1539 {
    #[inline]
    pub unsafe fn ctor_5d32(this: *mut Self, p1: in_place_index_t<0>, __args: *const tuple_7018) {
        __alt::<1, tuple_7018>::__variant_detail_ctor_in_place_t_tuple_7018_ref_684_af98d(
            &raw mut (*this).__head,
            in_place,
            __args,
        );
    }

    #[inline]
    pub unsafe fn ctor_74a7(this: *mut Self, p1: in_place_index_t<0>, __args: *mut tuple_7018) {
        __alt::<1, tuple_7018>::__variant_detail_ctor_in_place_t_tuple_7018_ref_684_9dc83(
            &raw mut (*this).__head,
            in_place,
            __args,
        );
    }
}

impl __union_1_1_176d {
    #[inline]
    pub unsafe fn new_1_cf32(p1: in_place_index_t<1>, __args: *const __Cr_tuple_39ed7<tuple_f893>) -> Self {
        Self {
            __tail: __union_1_2_fcb4::__variant_detail_new_in_place_index_t_0_T_726_7a98d(in_place_index_0, __args),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_1_771a(p1: in_place_index_t<1>, __args: *mut __Cr_tuple_39ed7<tuple_f893>) -> Self {
        Self {
            __tail: __union_1_2_fcb4::__variant_detail_new_in_place_index_t_0_T_726_7965b(in_place_index_0, __args),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_fc89(this: *mut Self, p1: in_place_index_t<0>, __args: *const __Cr_tuple_39ed7<list_c801>) {
        __alt_1_67f6::ctor_9111((*this).__head(), in_place, __args);
    }

    #[inline]
    pub unsafe fn ctor_df2d(this: *mut Self, p1: in_place_index_t<0>, __args: *mut __Cr_tuple_39ed7<list_c801>) {
        __alt_1_67f6::__variant_detail_ctor_in_place_t_T_684_c35fd((*this).__head(), in_place, __args);
    }
}

impl __union_1_1_vector_Edge_vector_ASTNode {
    #[inline]
    pub unsafe fn __variant_detail_ctor_1_vector_ASTNode_ref_in_place_index_t_1_vector_ASTNode_ref_726_42fcb(
        this: *mut Self,
        p1: in_place_index_t<1>,
        __args: *const vector_ASTNode,
    ) {
        __union_1_2_vector_ASTNode::__variant_detail_ctor_vector_ASTNode_ref_in_place_index_t_0_vector_ASTNode_ref_726_f11ce((*this).__tail(), in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn ctor_1_initializer_list_ASTNode_ref(
        this: *mut Self,
        p1: in_place_index_t<1>,
        __args: initializer_list<ASTNode>,
    ) {
        __union_1_2_vector_ASTNode::ctor_initializer_list_ASTNode_ref((*this).__tail(), in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_1_vector_ASTNode_ref_in_place_index_t_1_vector_ASTNode_ref_726_fb9b6(
        this: *mut Self,
        p1: in_place_index_t<1>,
        __args: *mut vector_ASTNode,
    ) {
        __union_1_2_vector_ASTNode::__variant_detail_ctor_vector_ASTNode_ref_in_place_index_t_0_vector_ASTNode_ref_726_41b27((*this).__tail(), in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_vector_Edge_ref_in_place_index_t_0_vector_Edge_ref_726_94584(
        this: *mut Self,
        p1: in_place_index_t<0>,
        __args: *const __Cr_vector_Edge_d92ad,
    ) {
        __alt::<1, __Cr_vector_Edge_d92ad>::__variant_detail_ctor_in_place_t_T_684_ed2f1(
            &raw mut (*this).__head,
            in_place,
            __args,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_vector_Edge_ref_in_place_index_t_0_vector_Edge_ref_726_f9a98(
        this: *mut Self,
        p1: in_place_index_t<0>,
        __args: *mut __Cr_vector_Edge_d92ad,
    ) {
        __alt::<1, __Cr_vector_Edge_d92ad>::ctor_vector_Edge_ref(&raw mut (*this).__head, in_place, __args);
    }

    #[inline]
    pub unsafe fn new_vector_Edge(p1: in_place_index_t<0>, __args: *mut __Cr_vector_Edge_d92ad) -> Self {
        Self {
            __head: __alt::<1, __Cr_vector_Edge_d92ad>::__variant_detail_new_in_place_t_T_684_669e5(in_place, __args),
            _of: std::marker::PhantomData,
        }
    }
}

impl __union_1_1_usize_f64_07af {
    #[inline]
    pub unsafe fn new_1(p1: in_place_index_t<1>) -> Self {
        Self {
            __tail: __union_1_2_f64_string_vector_IRObject::__variant_detail_new_in_place_index_t_0_726_c0142(
                in_place_index_0,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_2_string_ref(this: *mut Self, p1: in_place_index_t<2>, __args: *const basic_string<i8>) {
        __union_1_2_f64_string_vector_IRObject::ctor_1_string_ref(&raw mut (*this).__tail, in_place_index_1, __args);
    }

    #[inline]
    pub unsafe fn ctor_2_string(this: *mut Self, p1: in_place_index_t<2>, __args: *mut basic_string<i8>) {
        __union_1_2_f64_string_vector_IRObject::ctor_1_string(&raw mut (*this).__tail, in_place_index_1, __args);
    }

    #[inline]
    pub unsafe fn ctor_2(this: *mut Self, p1: in_place_index_t<2>) {
        __union_1_2_f64_string_vector_IRObject::ctor_1(&raw mut (*this).__tail, in_place_index_1);
    }

    #[inline]
    pub unsafe fn ctor_3_vector_IRObject_ref(this: *mut Self, p1: in_place_index_t<3>, __args: *const vector_IRObject) {
        __union_1_2_f64_string_vector_IRObject::ctor_2_vector_IRObject_ref(
            &raw mut (*this).__tail,
            in_place_index_2,
            __args,
        );
    }

    #[inline]
    pub unsafe fn new_3_vector_IRObject(p1: in_place_index_t<3>, __args: *mut vector_IRObject) -> Self {
        Self {
            __tail: __union_1_2_f64_string_vector_IRObject::new_in_place_index_t_2_T_726(in_place_index_2, __args),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_3(p1: in_place_index_t<3>) -> Self {
        Self {
            __tail: __union_1_2_f64_string_vector_IRObject::new_in_place_index_t_2_726(in_place_index_2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_0_726(p1: in_place_index_t<0>) -> Self {
        let mut this =
            Self { __tail: rt::room!(__union_1_2_f64_string_vector_IRObject), _of: std::marker::PhantomData };
        *this.__head() = __alt::<1, usize>::__variant_detail_new_in_place_t_684_351a3(in_place);
        this
    }
}

impl __union_1_1_StructType_ArrayType {
    #[inline]
    pub unsafe fn new_1_ArrayType_ref(p1: in_place_index_t<1>, __args: *const ArrayType) -> Self {
        let mut this = Self { bytes: [0; 4], _of: std::marker::PhantomData };
        *this.__tail() =
            __union_1_2_ArrayType::__variant_detail_new_in_place_index_t_0_T_726_7a98d(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn ctor_StructType_ref(this: *mut Self, p1: in_place_index_t<0>, __args: *const StructType) {
        __alt::<1, StructType>::ctor_StructType_ref((*this).__head(), in_place, __args);
    }

    #[inline]
    pub unsafe fn new_StructType(p1: in_place_index_t<0>, __args: *mut StructType) -> Self {
        let mut this = Self { bytes: [0; 4], _of: std::marker::PhantomData };
        *this.__head() = __alt::<1, StructType>::new_StructType(in_place, __args);
        this
    }
}

impl __union_1_2_f64_string_vector_IRObject {
    #[inline]
    pub unsafe fn ctor_1_string_ref(this: *mut Self, p1: in_place_index_t<1>, __args: *const basic_string<i8>) {
        __union_1_3_string_vector_IRObject::ctor_string_ref(&raw mut (*this).__tail, in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn ctor_1_string(this: *mut Self, p1: in_place_index_t<1>, __args: *mut basic_string<i8>) {
        __union_1_3_string_vector_IRObject::ctor_string(&raw mut (*this).__tail, in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn ctor_1(this: *mut Self, p1: in_place_index_t<1>) {
        __union_1_3_string_vector_IRObject::ctor(&raw mut (*this).__tail, in_place_index_0);
    }

    #[inline]
    pub unsafe fn ctor_2_vector_IRObject_ref(this: *mut Self, p1: in_place_index_t<2>, __args: *const vector_IRObject) {
        __union_1_3_string_vector_IRObject::ctor_1_vector_IRObject_ref(
            &raw mut (*this).__tail,
            in_place_index_1,
            __args,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_726_c0142(p1: in_place_index_t<0>) -> Self {
        let mut this = Self { __tail: rt::room!(__union_1_3_string_vector_IRObject), _of: std::marker::PhantomData };
        *this.__head() = __alt::<2, f64>::__variant_detail_new_in_place_t_684_cce09(in_place);
        this
    }
}

impl __union_1_2_CopyableAny_CopyableAny {
    #[inline]
    pub unsafe fn new_1_CopyableAny_ref(p1: in_place_index_t<1>, __args: *const CopyableAny) -> Self {
        let mut this = Self { __head: rt::room!(__alt<2, CopyableAny>), _of: std::marker::PhantomData };
        *this.__tail() = __union_1_3_CopyableAny::new_CopyableAny_ref(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_1_CopyableAny(p1: in_place_index_t<1>, __args: *mut CopyableAny) -> Self {
        let mut this = Self { __head: rt::room!(__alt<2, CopyableAny>), _of: std::marker::PhantomData };
        *this.__tail() = __union_1_3_CopyableAny::new_CopyableAny(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_CopyableAny_ref(p1: in_place_index_t<0>, __args: *const CopyableAny) -> Self {
        Self {
            __head: __alt::<2, CopyableAny>::__variant_detail_new_in_place_t_CopyableAny_ref_684_a495f(
                in_place, __args,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_CopyableAny(p1: in_place_index_t<0>, __args: *mut CopyableAny) -> Self {
        Self {
            __head: __alt::<2, CopyableAny>::__variant_detail_new_in_place_t_CopyableAny_ref_684_fcd77(
                in_place, __args,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

impl __union_1_2_list_tuple_i8_vector_u8 {
    #[inline]
    pub unsafe fn ctor_1_vector_u8_ref(this: *mut Self, p1: in_place_index_t<1>, __args: *const vector_JsType) {
        __union_1_3_vector_u8::ctor_vector_u8_ref((*this).__tail(), in_place_index_0, __args);
    }
}

impl __union_1_2_list_tuple_i8_vector_u16 {
    #[inline]
    pub unsafe fn ctor_1_vector_u16_ref(this: *mut Self, p1: in_place_index_t<1>, __args: *const vector_u16) {
        __union_1_3_vector_u16::ctor_vector_u16_ref((*this).__tail(), in_place_index_0, __args);
    }
}

impl __union_1_2_0fdc {
    #[inline]
    pub unsafe fn ctor_91be(
        this: *mut Self,
        p1: in_place_index_t<0>,
        __args: *const __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    ) {
        __alt_2_81b2::ctor_f15c(&raw mut (*this).__head, in_place, __args);
    }

    #[inline]
    pub unsafe fn ctor_ffa7(
        this: *mut Self,
        p1: in_place_index_t<0>,
        __args: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    ) {
        __alt_2_81b2::__variant_detail_ctor_in_place_t_T_684_c35fd(&raw mut (*this).__head, in_place, __args);
    }
}

impl __union_1_2_vector_ASTNode {
    #[inline]
    pub unsafe fn __variant_detail_ctor_vector_ASTNode_ref_in_place_index_t_0_vector_ASTNode_ref_726_f11ce(
        this: *mut Self,
        p1: in_place_index_t<0>,
        __args: *const vector_ASTNode,
    ) {
        __alt::<2, vector_ASTNode>::__variant_detail_ctor_vector_ASTNode_ref_in_place_t_vector_ASTNode_ref_684_a2c5d(
            &raw mut (*this).__head,
            in_place,
            __args,
        );
    }

    #[inline]
    pub unsafe fn ctor_initializer_list_ASTNode_ref(
        this: *mut Self,
        p1: in_place_index_t<0>,
        __args: initializer_list<ASTNode>,
    ) {
        __alt::<2, vector_ASTNode>::ctor_initializer_list_ASTNode_ref(&raw mut (*this).__head, in_place, __args);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_vector_ASTNode_ref_in_place_index_t_0_vector_ASTNode_ref_726_41b27(
        this: *mut Self,
        p1: in_place_index_t<0>,
        __args: *mut vector_ASTNode,
    ) {
        __alt::<2, vector_ASTNode>::__variant_detail_ctor_vector_ASTNode_ref_in_place_t_vector_ASTNode_ref_684_d4eae(
            &raw mut (*this).__head,
            in_place,
            __args,
        );
    }
}

impl __union_1_3_CopyableAny {
    #[inline]
    pub unsafe fn new_CopyableAny_ref(p1: in_place_index_t<0>, __args: *const CopyableAny) -> Self {
        Self {
            __head: __alt::<3, CopyableAny>::__variant_detail_new_in_place_t_CopyableAny_ref_684_a495f(
                in_place, __args,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_CopyableAny(p1: in_place_index_t<0>, __args: *mut CopyableAny) -> Self {
        Self {
            __head: __alt::<3, CopyableAny>::__variant_detail_new_in_place_t_CopyableAny_ref_684_fcd77(
                in_place, __args,
            ),
        }
    }
}

impl __union_1_3_string_vector_IRObject {
    #[inline]
    pub unsafe fn ctor_1_vector_IRObject_ref(this: *mut Self, p1: in_place_index_t<1>, __args: *const vector_IRObject) {
        __union_1_4_vector_IRObject::ctor_vector_IRObject_ref((*this).__tail(), in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_index_t<0>) {
        __alt_3_string::ctor(&raw mut (*this).__head, in_place);
    }

    #[inline]
    pub unsafe fn ctor_string_ref(this: *mut Self, p1: in_place_index_t<0>, __args: *const basic_string<i8>) {
        __alt_3_string::ctor_string_ref_in_place_t_string_ref_684(&raw mut (*this).__head, in_place, __args);
    }

    #[inline]
    pub unsafe fn ctor_string(this: *mut Self, p1: in_place_index_t<0>, __args: *mut basic_string<i8>) {
        __alt_3_string::ctor_in_place_t_string_ref_684(&raw mut (*this).__head, in_place, __args);
    }
}

impl __union_1_3_vector_u8 {
    #[inline]
    pub unsafe fn ctor_vector_u8_ref(this: *mut Self, p1: in_place_index_t<0>, __args: *const vector_JsType) {
        __alt::<3, vector_JsType>::ctor_vector_u8_ref(&raw mut (*this).__head, in_place, __args);
    }
}

impl __union_1_3_vector_u16 {
    #[inline]
    pub unsafe fn ctor_vector_u16_ref(this: *mut Self, p1: in_place_index_t<0>, __args: *const vector_u16) {
        __alt::<3, vector_u16>::__variant_detail_ctor_in_place_t_T_684_ed2f1(&raw mut (*this).__head, in_place, __args);
    }
}

impl __union_1_4_vector_IRObject {
    #[inline]
    pub unsafe fn ctor_vector_IRObject_ref(this: *mut Self, p1: in_place_index_t<0>, __args: *const vector_IRObject) {
        __alt::<4, vector_IRObject>::ctor_vector_IRObject_ref(&raw mut (*this).__head, in_place, __args);
    }
}

impl __base_1_CopyableAny_c312 {
    #[inline]
    pub unsafe fn __variant_detail_dtor_45b16(this: *mut Self) {
        __union_1_0_CopyableAny_8e33::dtor(&raw mut (*this).__data);
    }

    #[inline]
    pub unsafe fn __variant_detail_new___valueless_t_1ac5b(__tag: __valueless_t) -> Self {
        Self { __data: __union_1_0_CopyableAny_8e33::new(__tag), __index: 255, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_0_CopyableAny(p1: in_place_index_t<0>, __args: *mut CopyableAny) -> Self {
        Self {
            __data: __union_1_0_CopyableAny_8e33::new_CopyableAny(in_place_index_0, __args),
            __index: 0,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_1_CopyableAny(p1: in_place_index_t<1>, __args: *mut CopyableAny) -> Self {
        Self {
            __data: __union_1_0_CopyableAny_8e33::new_1_CopyableAny(in_place_index_1, __args),
            __index: 1,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_2_CopyableAny(p1: in_place_index_t<2>, __args: *mut CopyableAny) -> Self {
        Self {
            __data: __union_1_0_CopyableAny_8e33::new_2_CopyableAny(in_place_index_2, __args),
            __index: 2,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_3_CopyableAny(p1: in_place_index_t<3>, __args: *mut CopyableAny) -> Self {
        Self {
            __data: __union_1_0_CopyableAny_8e33::new_3_CopyableAny(in_place_index_3, __args),
            __index: 3,
            _of: std::marker::PhantomData,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_1_monostate_a896 {
    pub __data: __union_1_0_monostate_3ca4,
    pub __index: u8,
}

impl __base_1_monostate_a896 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __union_1_0_monostate_3ca4::dtor(&raw mut (*this).__data); }

    #[inline]
    pub unsafe fn new(__tag: __valueless_t) -> Self {
        Self { __data: __union_1_0_monostate_3ca4::new(__tag), __index: 255 }
    }

    #[inline]
    pub unsafe fn new_0(p1: in_place_index_t<0>) -> Self {
        Self { __data: __union_1_0_monostate_3ca4::new_in_place_index_t_0_726(in_place_index_0), __index: 0 }
    }

    #[inline]
    pub unsafe fn new_1_usize(p1: in_place_index_t<1>, __args: usize) -> Self {
        Self { __data: __union_1_0_monostate_3ca4::new_in_place_index_t_1(in_place_index_1, __args), __index: 1 }
    }

    #[inline]
    pub unsafe fn new_2_f64(p1: in_place_index_t<2>, __args: f64) -> Self {
        Self { __data: __union_1_0_monostate_3ca4::new_in_place_index_t_2(in_place_index_2, __args), __index: 2 }
    }

    #[inline]
    pub unsafe fn ctor_3_string_ref(this: *mut Self, p1: in_place_index_t<3>, __args: *const basic_string<i8>) {
        __union_1_0_monostate_3ca4::ctor_3_string_ref(&raw mut (*this).__data, in_place_index_3, __args);
        (*this).__index = 3;
    }

    #[inline]
    pub unsafe fn ctor_3_string(this: *mut Self, p1: in_place_index_t<3>, __args: *mut basic_string<i8>) {
        __union_1_0_monostate_3ca4::ctor_3_string(&raw mut (*this).__data, in_place_index_3, __args);
        (*this).__index = 3;
    }

    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool { Self::index(this) == variant_npos }

    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        if (*this).__index == 255 { variant_npos } else { (*this).__index as usize }
    }

    #[inline]
    pub unsafe fn __variant_detail___as_base_0e889(this: *mut Self) -> *mut Self { this }

    #[inline]
    pub unsafe fn __variant_detail___as_base_f9397(this: *mut Self) -> *mut Self { this }

    #[inline]
    pub unsafe fn __as_base_const(this: *const Self) -> *const Self { this }
}

impl __base_1_2ded {
    #[inline]
    pub unsafe fn __variant_detail_dtor_47455(this: *mut Self) { __union_1_0_88a5::dtor(&raw mut (*this).__data); }

    #[inline]
    pub unsafe fn __variant_detail_new___valueless_t_cae53(__tag: __valueless_t) -> Self {
        Self { __data: __union_1_0_88a5::new(__tag), __index: 255, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn ctor_0_b3a4(this: *mut Self, p1: in_place_index_t<0>, __args: *mut tuple_4b37) {
        __union_1_0_88a5::ctor_e577(&raw mut (*this).__data, in_place_index_0, __args);
        (*this).__index = 0;
    }

    #[inline]
    pub unsafe fn ctor_1_c86f(this: *mut Self, p1: in_place_index_t<1>, __args: *mut __Cr_tuple_39ed7<list_c801>) {
        __union_1_0_88a5::ctor_1_e211(&raw mut (*this).__data, in_place_index_1, __args);
        (*this).__index = 1;
    }

    #[inline]
    pub unsafe fn new_2_8db8(p1: in_place_index_t<2>, __args: *mut __Cr_tuple_39ed7<tuple_f893>) -> Self {
        Self {
            __data: __union_1_0_88a5::new_2_75f6(in_place_index_2, __args),
            __index: 2,
            _of: std::marker::PhantomData,
        }
    }
}

impl __base_1_FunctionType_a40a {
    #[inline]
    pub unsafe fn __variant_detail_dtor_f7c49(this: *mut Self) {
        __union_1_0_FunctionType_3b3d::dtor(&raw mut (*this).__data);
    }

    #[inline]
    pub unsafe fn __variant_detail_new___valueless_t_9c005(__tag: __valueless_t) -> Self {
        Self { __data: __union_1_0_FunctionType_3b3d::new(__tag), __index: 255, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_0_FunctionType(p1: in_place_index_t<0>, __args: *mut FunctionType) -> Self {
        Self {
            __data: __union_1_0_FunctionType_3b3d::new_FunctionType(in_place_index_0, __args),
            __index: 0,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_1_StructType(p1: in_place_index_t<1>, __args: *mut StructType) -> Self {
        Self {
            __data: __union_1_0_FunctionType_3b3d::new_1_StructType(in_place_index_1, __args),
            __index: 1,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_2_ArrayType(p1: in_place_index_t<2>, __args: *mut ArrayType) -> Self {
        Self {
            __data: __union_1_0_FunctionType_3b3d::new_2_ArrayType(in_place_index_2, __args),
            __index: 2,
            _of: std::marker::PhantomData,
        }
    }
}

impl __base_1_9fc3 {
    #[inline]
    pub unsafe fn new(__tag: __valueless_t) -> Self {
        Self { __data: __union_1_0_48b1::new(__tag), __index: 255, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn ctor_0_02d1(this: *mut Self, p1: in_place_index_t<0>, __args: *mut tuple_7018) {
        __union_1_0_48b1::ctor_4a4f(&raw mut (*this).__data, in_place_index_0, __args);
        (*this).__index = 0;
    }

    #[inline]
    pub unsafe fn ctor_1_b3c4(this: *mut Self, p1: in_place_index_t<1>, __args: *mut tuple_7018) {
        __union_1_0_48b1::ctor_1_0878(&raw mut (*this).__data, in_place_index_1, __args);
        (*this).__index = 1;
    }

    #[inline]
    pub unsafe fn __variant_detail___as_base_7e756(this: *mut Self) -> *mut Self { this }
}

impl __base_1_CopyableAny_5146 {
    #[inline]
    pub unsafe fn new_0_CopyableAny(p1: in_place_index_t<0>, __args: *mut CopyableAny) -> Self {
        Self {
            __data: __union_1_0_CopyableAny_6f70::new_CopyableAny(in_place_index_0, __args),
            __index: 0,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_1_tuple_list_CopyableAny(
        this: *mut Self,
        p1: in_place_index_t<1>,
        __args: *mut __Cr_tuple_39ed7<list_CopyableAny>,
    ) {
        __union_1_0_CopyableAny_6f70::ctor_1_tuple_list_CopyableAny(&raw mut (*this).__data, in_place_index_1, __args);
        (*this).__index = 1;
    }

    #[inline]
    pub unsafe fn ctor_2_e78c(
        this: *mut Self,
        p1: in_place_index_t<2>,
        __args: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    ) {
        __union_1_0_CopyableAny_6f70::ctor_2_4ed5(&raw mut (*this).__data, in_place_index_2, __args);
        (*this).__index = 2;
    }
}

impl __base_1_monostate_dce1 {
    #[inline]
    pub unsafe fn __variant_detail_new_0_monostate_in_place_index_t_0_monostate_ref_741_7ee92(
        p1: in_place_index_t<0>,
        __args: monostate,
    ) -> Self {
        Self {
            __data: __union_1_0_monostate_959e::new_in_place_index_t_0_T_726(in_place_index_0, __args),
            __index: 0,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_0(p1: in_place_index_t<0>) -> Self {
        Self {
            __data: __union_1_0_monostate_959e::__variant_detail_new_in_place_index_t_0_726_b43a6(in_place_index_0),
            __index: 0,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_1_vector_Edge(p1: in_place_index_t<1>, __args: *mut __Cr_vector_Edge_d92ad) -> Self {
        Self {
            __data: __union_1_0_monostate_959e::new_1_vector_Edge(in_place_index_1, __args),
            __index: 1,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_2_vector_ASTNode_ref(this: *mut Self, p1: in_place_index_t<2>, __args: *mut vector_ASTNode) {
        __union_1_0_monostate_959e::__variant_detail_ctor_2_vector_ASTNode_ref_in_place_index_t_2_vector_ASTNode_ref_726_0c01c(&raw mut (*this).__data, in_place_index_2, __args);
        (*this).__index = 2;
    }

    #[inline]
    pub unsafe fn new_2_vector_ASTNode(p1: in_place_index_t<2>, __args: *mut vector_ASTNode) -> Self {
        Self {
            __data: __union_1_0_monostate_959e::new_in_place_index_t_2_T_726(in_place_index_2, __args),
            __index: 2,
            _of: std::marker::PhantomData,
        }
    }
}

impl __base_0_i8_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn new_1_ElementOfImplCorpusType(p1: in_place_index_t<1>, __args: ElementOfImplCorpusType) -> Self {
        Self {
            __data: __union_0_0_i8_ElementOfImplCorpusType::__variant_detail_new_in_place_index_t_1_T_724_6fb9b(
                in_place_index_1,
                __args,
            ),
            __index: 1,
            _of: std::marker::PhantomData,
        }
    }
}

impl __base_0_af66 {
    #[inline]
    pub unsafe fn new_2_cfff(p1: in_place_index_t<2>, __args: *mut tuple_cefd) -> Self {
        Self {
            __data: __union_0_0_47b5::new_2_2194(in_place_index_2, __args),
            __index: 2,
            _of: std::marker::PhantomData,
        }
    }
}

impl __dtor_fdc2 {
    #[inline]
    pub unsafe fn new_in_place_index_t_1_ElementOfImplCorpusType_ref(
        p1: in_place_index_t<1>,
        p2: ElementOfImplCorpusType,
    ) -> Self {
        Self {
            base: __base_0_i8_ElementOfImplCorpusType::new_1_ElementOfImplCorpusType(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __variant_detail___dtor_c42bd<__traits_296e, __base_0_af66> {
    #[inline]
    pub unsafe fn new_in_place_index_t_2_tuple_cefd_ref(p1: in_place_index_t<2>, p2: *mut tuple_cefd) -> Self {
        Self { base: __base_0_af66::new_2_cfff(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail___destroy_9a2ee(this: *mut Self) { (*this).base.__index = 255; }
}

impl __variant_detail___dtor_ec50d<__traits_CopyableAny_2370, __base_1_CopyableAny_c312> {
    #[inline]
    pub unsafe fn new_in_place_index_t_3_CopyableAny_ref(p1: in_place_index_t<3>, p2: *mut CopyableAny) -> Self {
        Self { base: __base_1_CopyableAny_c312::new_3_CopyableAny(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_CopyableAny_ref_830f2(
        p1: in_place_index_t<0>,
        p2: *mut CopyableAny,
    ) -> Self {
        Self { base: __base_1_CopyableAny_c312::new_0_CopyableAny(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_CopyableAny_ref(p1: in_place_index_t<2>, p2: *mut CopyableAny) -> Self {
        Self { base: __base_1_CopyableAny_c312::new_2_CopyableAny(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_CopyableAny_ref(p1: in_place_index_t<1>, p2: *mut CopyableAny) -> Self {
        Self { base: __base_1_CopyableAny_c312::new_1_CopyableAny(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail_new___valueless_t_fcac1(p1: __valueless_t) -> Self {
        Self {
            base: __base_1_CopyableAny_c312::__variant_detail_new___valueless_t_1ac5b(p1),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail___destroy_41217(this: *mut Self) {
        if !__base_1_CopyableAny_c312::__variant_detail_valueless_by_exception_const_83167(
            this as *const __base_1_CopyableAny_c312,
        ) {
            __visitation___base::__visit_alt_Lambda_5b3a(
                &mut __dtor___destroy_Lambda::<__traits_CopyableAny_2370> { _empty: 0, _of: std::marker::PhantomData },
                this,
            );
        }
        (*this).base.__index = 255;
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_99958(this: *mut Self) {
        Self::__variant_detail___destroy_41217(this);
        __base_1_CopyableAny_c312::__variant_detail_dtor_45b16(this as *mut __base_1_CopyableAny_c312);
    }
}

impl __variant_detail___dtor_ec50d<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146> {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_CopyableAny_ref_c41df(
        p1: in_place_index_t<0>,
        p2: *mut CopyableAny,
    ) -> Self {
        Self { base: __base_1_CopyableAny_5146::new_0_CopyableAny(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2_tuple_list_tuple_string_Copy(
        this: *mut Self,
        p1: in_place_index_t<2>,
        p2: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    ) {
        __base_1_CopyableAny_5146::ctor_2_e78c(this as *mut __base_1_CopyableAny_5146, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_tuple_list_CopyableAny_ref(
        this: *mut Self,
        p1: in_place_index_t<1>,
        p2: *mut __Cr_tuple_39ed7<list_CopyableAny>,
    ) {
        __base_1_CopyableAny_5146::ctor_1_tuple_list_CopyableAny(this as *mut __base_1_CopyableAny_5146, p1, p2);
    }

    #[inline]
    pub unsafe fn __variant_detail___destroy_8372d(this: *mut Self) {
        if !__base_1_CopyableAny_5146::__variant_detail_valueless_by_exception_const_c258d(
            this as *const __base_1_CopyableAny_5146,
        ) {
            __visitation___base::__visit_alt_Lambda_3bee(
                &mut __dtor___destroy_Lambda::<__traits_CopyableAny_afc7> { _empty: 0, _of: std::marker::PhantomData },
                this,
            );
        }
        (*this).base.__index = 255;
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_e00ab(this: *mut Self) {
        Self::__variant_detail___destroy_8372d(this);
        __base_1_CopyableAny_5146::__variant_detail_dtor_a8b0d(this as *mut __base_1_CopyableAny_5146);
    }
}

impl __dtor___destroy_Lambda<__traits_CopyableAny_afc7> {
    #[inline]
    pub unsafe fn call___alt_1_tuple_list_CopyableAny(this: *const Self, __alt: *mut __alt_1_tuple_list_CopyableAny) {
        __alt_1_tuple_list_CopyableAny::__variant_detail_dtor_59adb(__alt);
    }

    #[inline]
    pub unsafe fn call_c583(this: *const Self, __alt: *mut __alt_2_81b2) {
        __alt_2_81b2::__variant_detail_dtor_c6cd4(__alt);
    }
}

impl __variant_detail___dtor_ec50d<__traits_4550, __base_1_49a7> {
    #[inline]
    pub unsafe fn __variant_detail___destroy_42a3b(this: *mut Self) {
        if !__base_1_49a7::__variant_detail_valueless_by_exception_const_83167(this as *const __base_1_49a7) {
            __visitation___base::__visit_alt_Lambda_c719(
                &mut __dtor___destroy_Lambda::<__traits_4550> { _empty: 0, _of: std::marker::PhantomData },
                this,
            );
        }
        (*this).base.__index = 255;
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_7ca00(this: *mut Self) {
        Self::__variant_detail___destroy_42a3b(this);
        __base_1_49a7::__variant_detail_dtor_245fd(this as *mut __base_1_49a7);
    }
}

impl __variant_detail___dtor_ec50d<__traits_7b04, __base_1_9e50> {
    #[inline]
    pub unsafe fn __variant_detail___destroy_162fc(this: *mut Self) {
        if !__base_1_9e50::__variant_detail_valueless_by_exception_const_83167(this as *const __base_1_9e50) {
            __visitation___base::__visit_alt_Lambda_50fd(
                &mut __dtor___destroy_Lambda::<__traits_7b04> { _empty: 0, _of: std::marker::PhantomData },
                this,
            );
        }
        (*this).base.__index = 255;
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_edacf(this: *mut Self) {
        Self::__variant_detail___destroy_162fc(this);
        __base_1_9e50::__variant_detail_dtor_245fd(this as *mut __base_1_9e50);
    }
}

impl __variant_detail___dtor_ec50d<__traits_monostate_25bd, __base_1_monostate_dce1> {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_b0500(p1: in_place_index_t<0>) -> Self {
        Self { base: __base_1_monostate_dce1::new_0(p1), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_0_monostate_ref(p1: in_place_index_t<0>, p2: monostate) -> Self {
        Self {
            base: __base_1_monostate_dce1::__variant_detail_new_0_monostate_in_place_index_t_0_monostate_ref_741_7ee92(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_vector_ASTNode_ref(p1: in_place_index_t<2>, p2: *mut vector_ASTNode) -> Self {
        Self { base: __base_1_monostate_dce1::new_2_vector_ASTNode(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_vector_Edge_ref(
        p1: in_place_index_t<1>,
        p2: *mut __Cr_vector_Edge_d92ad,
    ) -> Self {
        Self { base: __base_1_monostate_dce1::new_1_vector_Edge(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2_vector_ASTNode_ref(
        this: *mut Self,
        p1: in_place_index_t<2>,
        p2: *mut vector_ASTNode,
    ) {
        __base_1_monostate_dce1::ctor_2_vector_ASTNode_ref(this as *mut __base_1_monostate_dce1, p1, p2);
    }

    #[inline]
    pub unsafe fn __variant_detail___destroy_63b58(this: *mut Self) {
        if !__base_1_monostate_dce1::__variant_detail_valueless_by_exception_const_c258d(
            this as *const __base_1_monostate_dce1,
        ) {
            __visitation___base::__visit_alt_Lambda_7037(
                &mut __dtor___destroy_Lambda::<__traits_monostate_25bd> { _empty: 0, _of: std::marker::PhantomData },
                this,
            );
        }
        (*this).base.__index = 255;
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_b80f5(this: *mut Self) {
        Self::__variant_detail___destroy_63b58(this);
        __base_1_monostate_dce1::__variant_detail_dtor_a8b0d(this as *mut __base_1_monostate_dce1);
    }
}

impl __dtor___destroy_Lambda<__traits_monostate_25bd> {
    #[inline]
    pub unsafe fn call___alt_2_vector_ASTNode(this: *const Self, __alt: *mut __alt<2, vector_ASTNode>) {
        __alt::<2, vector_ASTNode>::__variant_detail_dtor_6b286(__alt);
    }
}

impl __variant_detail___dtor_ec50d<__traits_monostate_usize_26d2, __base_1_monostate_a896> {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_a79c8(p1: in_place_index_t<0>) -> Self {
        Self { base: __base_1_monostate_a896::new_0(p1), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_f64_ref(p1: in_place_index_t<2>, p2: f64) -> Self {
        Self { base: __base_1_monostate_a896::new_2_f64(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_usize_ref(p1: in_place_index_t<1>, p2: usize) -> Self {
        Self { base: __base_1_monostate_a896::new_1_usize(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail_new___valueless_t_18e13(p1: __valueless_t) -> Self {
        Self { base: __base_1_monostate_a896::new(p1), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_in_place_index_t_3_string_ref_c7b58(
        this: *mut Self,
        p1: in_place_index_t<3>,
        p2: *const basic_string<i8>,
    ) {
        __base_1_monostate_a896::ctor_3_string_ref(this as *mut __base_1_monostate_a896, p1, p2);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_in_place_index_t_3_string_ref_10a80(
        this: *mut Self,
        p1: in_place_index_t<3>,
        p2: *mut basic_string<i8>,
    ) {
        __base_1_monostate_a896::ctor_3_string(this as *mut __base_1_monostate_a896, p1, p2);
    }

    #[inline]
    pub unsafe fn __variant_detail___destroy_32f72(this: *mut Self) {
        if !__base_1_monostate_a896::valueless_by_exception(this as *const __base_1_monostate_a896) {
            __visitation___base::__visit_alt_Lambda_fd95(
                &mut __dtor___destroy_Lambda::<__traits_monostate_usize_26d2> {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
                this,
            );
        }
        (*this).base.__index = 255;
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_90a71(this: *mut Self) {
        Self::__variant_detail___destroy_32f72(this);
        __base_1_monostate_a896::dtor(this as *mut __base_1_monostate_a896);
    }
}

impl __dtor___destroy_Lambda<__traits_monostate_usize_26d2> {
    #[inline]
    pub unsafe fn call___alt_4_vector_IRObject(this: *const Self, __alt: *mut __alt<4, vector_IRObject>) {
        __alt::<4, vector_IRObject>::__variant_detail_dtor_2aeba(__alt);
    }
}

impl __variant_detail___dtor_ec50d<__traits_e027, __base_1_2ded> {
    #[inline]
    pub unsafe fn new_in_place_index_t_2_tuple_07ea_ref(
        p1: in_place_index_t<2>,
        p2: *mut __Cr_tuple_39ed7<tuple_f893>,
    ) -> Self {
        Self { base: __base_1_2ded::new_2_8db8(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail_new___valueless_t_4287a(p1: __valueless_t) -> Self {
        Self { base: __base_1_2ded::__variant_detail_new___valueless_t_cae53(p1), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_0_tuple_4b37_ref(
        this: *mut Self,
        p1: in_place_index_t<0>,
        p2: *mut tuple_4b37,
    ) {
        __base_1_2ded::ctor_0_b3a4(this as *mut __base_1_2ded, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_tuple_a178_ref(this: *mut Self, p1: in_place_index_t<1>, p2: *mut __Cr_tuple_39ed7<list_c801>) {
        __base_1_2ded::ctor_1_c86f(this as *mut __base_1_2ded, p1, p2);
    }

    #[inline]
    pub unsafe fn __variant_detail___destroy_48f62(this: *mut Self) {
        if !__base_1_2ded::__variant_detail_valueless_by_exception_const_c258d(this as *const __base_1_2ded) {
            __visitation___base::__visit_alt_Lambda_1c8c(
                &mut __dtor___destroy_Lambda::<__traits_e027> { _empty: 0, _of: std::marker::PhantomData },
                this,
            );
        }
        (*this).base.__index = 255;
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_5f2ff(this: *mut Self) {
        Self::__variant_detail___destroy_48f62(this);
        __base_1_2ded::__variant_detail_dtor_47455(this as *mut __base_1_2ded);
    }
}

impl __dtor___destroy_Lambda<__traits_e027> {
    #[inline]
    pub unsafe fn call_5f17(this: *const Self, __alt: *mut __alt<0, tuple_4b37>) {
        __alt::<0, tuple_4b37>::__variant_detail_dtor_77056(__alt);
    }

    #[inline]
    pub unsafe fn call_f640(this: *const Self, __alt: *mut __alt_1_67f6) {
        __alt_1_67f6::__variant_detail_dtor_ab331(__alt);
    }
}

impl __dtor_7f1e {
    #[inline]
    pub unsafe fn __variant_detail_new___valueless_t_de4e4(p1: __valueless_t) -> Self {
        Self { base: __base_1_9fc3::new(p1), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_0_tuple_7018_ref(
        this: *mut Self,
        p1: in_place_index_t<0>,
        p2: *mut tuple_7018,
    ) {
        __base_1_9fc3::ctor_0_02d1(this as *mut __base_1_9fc3, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_tuple_7018_ref(this: *mut Self, p1: in_place_index_t<1>, p2: *mut tuple_7018) {
        __base_1_9fc3::ctor_1_b3c4(this as *mut __base_1_9fc3, p1, p2);
    }

    #[inline]
    pub unsafe fn __variant_detail___destroy_0a83a(this: *mut Self) {
        if !__base_1_9fc3::__variant_detail_valueless_by_exception_const_45167(this as *const __base_1_9fc3) {
            __visitation___base::__visit_alt_Lambda_7d2b(
                &mut __dtor_7f1e___destroy_Lambda { _empty: 0, _of: std::marker::PhantomData },
                this,
            );
        }
        (*this).base.__index = 255;
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_7ba5e(this: *mut Self) {
        Self::__variant_detail___destroy_0a83a(this);
        __base_1_9fc3::__variant_detail_dtor_2b7c9(this as *mut __base_1_9fc3);
    }
}

impl __variant_detail___dtor_ec50d<__traits_FunctionType_17e1, __base_1_FunctionType_a40a> {
    #[inline]
    pub unsafe fn new_in_place_index_t_0_FunctionType_ref(p1: in_place_index_t<0>, p2: *mut FunctionType) -> Self {
        Self { base: __base_1_FunctionType_a40a::new_0_FunctionType(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_ArrayType_ref(p1: in_place_index_t<2>, p2: *mut ArrayType) -> Self {
        Self { base: __base_1_FunctionType_a40a::new_2_ArrayType(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_StructType_ref(p1: in_place_index_t<1>, p2: *mut StructType) -> Self {
        Self { base: __base_1_FunctionType_a40a::new_1_StructType(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail_new___valueless_t_b23e1(p1: __valueless_t) -> Self {
        Self {
            base: __base_1_FunctionType_a40a::__variant_detail_new___valueless_t_9c005(p1),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail___destroy_9a957(this: *mut Self) {
        if !__base_1_FunctionType_a40a::__variant_detail_valueless_by_exception_const_c258d(
            this as *const __base_1_FunctionType_a40a,
        ) {
            __visitation___base::__visit_alt_Lambda_538b(
                &mut __dtor___destroy_Lambda::<__traits_FunctionType_17e1> { _empty: 0, _of: std::marker::PhantomData },
                this,
            );
        }
        (*this).base.__index = 255;
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_65219(this: *mut Self) {
        Self::__variant_detail___destroy_9a957(this);
        __base_1_FunctionType_a40a::__variant_detail_dtor_f7c49(this as *mut __base_1_FunctionType_a40a);
    }
}

impl __dtor___destroy_Lambda<__traits_FunctionType_17e1> {
    #[inline]
    pub unsafe fn call___alt_0_FunctionType(this: *const Self, __alt: *mut __alt<0, FunctionType>) {
        __alt::<0, FunctionType>::__variant_detail_dtor_5e654(__alt);
    }

    #[inline]
    pub unsafe fn call___alt_1_StructType(this: *const Self, __alt: *mut __alt<1, StructType>) {
        __alt::<1, StructType>::__variant_detail_dtor_951e8(__alt);
    }
}

impl __ctor_3463 {
    #[inline]
    pub unsafe fn new_in_place_index_t_1_ElementOfImplCorpusType_ref(
        p1: in_place_index_t<1>,
        p2: ElementOfImplCorpusType,
    ) -> Self {
        Self {
            base: __dtor_fdc2::new_in_place_index_t_1_ElementOfImplCorpusType_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __ctor_7157 {
    #[inline]
    pub unsafe fn new_in_place_index_t_3_CopyableAny_ref(p1: in_place_index_t<3>, p2: *mut CopyableAny) -> Self {
        Self { base: __variant_detail___dtor_ec50d::<__traits_CopyableAny_2370, __base_1_CopyableAny_c312>::new_in_place_index_t_3_CopyableAny_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_CopyableAny_ref_8f404(
        p1: in_place_index_t<0>,
        p2: *mut CopyableAny,
    ) -> Self {
        Self { base: __variant_detail___dtor_ec50d::<__traits_CopyableAny_2370, __base_1_CopyableAny_c312>::__variant_detail_new_in_place_index_t_0_CopyableAny_ref_830f2(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_CopyableAny_ref(p1: in_place_index_t<2>, p2: *mut CopyableAny) -> Self {
        Self { base: __variant_detail___dtor_ec50d::<__traits_CopyableAny_2370, __base_1_CopyableAny_c312>::new_in_place_index_t_2_CopyableAny_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_CopyableAny_ref(p1: in_place_index_t<1>, p2: *mut CopyableAny) -> Self {
        Self { base: __variant_detail___dtor_ec50d::<__traits_CopyableAny_2370, __base_1_CopyableAny_c312>::new_in_place_index_t_1_CopyableAny_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail_new___valueless_t_065db(p1: __valueless_t) -> Self {
        Self { base: __variant_detail___dtor_ec50d::<__traits_CopyableAny_2370, __base_1_CopyableAny_c312>::__variant_detail_new___valueless_t_fcac1(p1), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_de517(this: *mut Self) {
        __variant_detail___dtor_ec50d::<__traits_CopyableAny_2370, __base_1_CopyableAny_c312>::__variant_detail_dtor_99958(this as *mut __variant_detail___dtor_ec50d<__traits_CopyableAny_2370, __base_1_CopyableAny_c312>);
    }

    #[inline]
    pub unsafe fn __generic_construct_05c6(
        __lhs: *mut Self,
        __rhs: *const __variant_detail___copy_constructor_f4995<__traits_CopyableAny_2370, __base_1_CopyableAny_c312>,
    ) {
        __variant_detail___dtor_ec50d::<__traits_CopyableAny_2370, __base_1_CopyableAny_c312>::__variant_detail___destroy_41217(__lhs as *mut __variant_detail___dtor_ec50d<__traits_CopyableAny_2370, __base_1_CopyableAny_c312>);
        if !__base_1_CopyableAny_c312::__variant_detail_valueless_by_exception_const_83167(
            &raw const (*__rhs).base.base.base.base,
        ) {
            let rhs_index =
                __base_1_CopyableAny_c312::__variant_detail_index_const_f4dab(&raw const (*__rhs).base.base.base.base);
            __visitation___base::__visit_alt_at_Lambda_987e(
                rhs_index,
                &mut __ctor_7157___generic_construct_05c6_Lambda { __lhs, _of: std::marker::PhantomData },
                __rhs,
            );
            (*__lhs).base.base.__index = rhs_index as u8;
        }
    }

    #[inline]
    pub unsafe fn __generic_construct_bcd9(
        __lhs: *mut Self,
        __rhs: *mut __variant_detail___move_constructor_0d429<__traits_CopyableAny_2370, __base_1_CopyableAny_c312>,
    ) {
        __variant_detail___dtor_ec50d::<__traits_CopyableAny_2370, __base_1_CopyableAny_c312>::__variant_detail___destroy_41217(__lhs as *mut __variant_detail___dtor_ec50d<__traits_CopyableAny_2370, __base_1_CopyableAny_c312>);
        if !__base_1_CopyableAny_c312::__variant_detail_valueless_by_exception_const_83167(
            __rhs as *const __base_1_CopyableAny_c312,
        ) {
            let rhs_index = __base_1_CopyableAny_c312::__variant_detail_index_const_f4dab(
                __rhs as *const __base_1_CopyableAny_c312,
            );
            __visitation___base::__visit_alt_at_Lambda_f326(
                rhs_index,
                &mut __ctor_7157___generic_construct_bcd9_Lambda { __lhs, _of: std::marker::PhantomData },
                __rhs,
            );
            (*__lhs).base.base.__index = rhs_index as u8;
        }
    }
}

impl __ctor_5be1 {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_CopyableAny_ref_da56e(
        p1: in_place_index_t<0>,
        p2: *mut CopyableAny,
    ) -> Self {
        Self { base: __variant_detail___dtor_ec50d::<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146>::__variant_detail_new_in_place_index_t_0_CopyableAny_ref_c41df(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2_tuple_list_tuple_string_Copy(
        this: *mut Self,
        p1: in_place_index_t<2>,
        p2: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    ) {
        __variant_detail___dtor_ec50d::<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146>::ctor_in_place_index_t_2_tuple_list_tuple_string_Copy(this as *mut __variant_detail___dtor_ec50d<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146>, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_tuple_list_CopyableAny_ref(
        this: *mut Self,
        p1: in_place_index_t<1>,
        p2: *mut __Cr_tuple_39ed7<list_CopyableAny>,
    ) {
        __variant_detail___dtor_ec50d::<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146>::ctor_tuple_list_CopyableAny_ref(this as *mut __variant_detail___dtor_ec50d<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146>, p1, p2);
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_4484f(this: *mut Self) {
        __variant_detail___dtor_ec50d::<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146>::__variant_detail_dtor_e00ab(this as *mut __variant_detail___dtor_ec50d<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146>);
    }

    #[inline]
    pub unsafe fn __generic_construct_7c08(
        __lhs: *mut Self,
        __rhs: *const __variant_detail___copy_constructor_f4995<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146>,
    ) {
        __variant_detail___dtor_ec50d::<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146>::__variant_detail___destroy_8372d(__lhs as *mut __variant_detail___dtor_ec50d<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146>);
        if !__base_1_CopyableAny_5146::__variant_detail_valueless_by_exception_const_c258d(
            &raw const (*__rhs).base.base.base.base,
        ) {
            let rhs_index =
                __base_1_CopyableAny_5146::__variant_detail_index_const_c46d1(&raw const (*__rhs).base.base.base.base);
            __visitation___base::__visit_alt_at_Lambda_f703(
                rhs_index,
                &mut __ctor_5be1___generic_construct_7c08_Lambda { __lhs, _of: std::marker::PhantomData },
                __rhs,
            );
            (*__lhs).base.base.__index = rhs_index as u8;
        }
    }

    #[inline]
    pub unsafe fn __generic_construct_2e81(
        __lhs: *mut Self,
        __rhs: *mut __variant_detail___move_constructor_0d429<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146>,
    ) {
        __variant_detail___dtor_ec50d::<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146>::__variant_detail___destroy_8372d(__lhs as *mut __variant_detail___dtor_ec50d<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146>);
        if !__base_1_CopyableAny_5146::__variant_detail_valueless_by_exception_const_c258d(
            __rhs as *const __base_1_CopyableAny_5146,
        ) {
            let rhs_index = __base_1_CopyableAny_5146::__variant_detail_index_const_c46d1(
                __rhs as *const __base_1_CopyableAny_5146,
            );
            __visitation___base::__visit_alt_at_Lambda_3fc4(
                rhs_index,
                &mut __ctor_5be1___generic_construct_2e81_Lambda { __lhs, _of: std::marker::PhantomData },
                __rhs,
            );
            (*__lhs).base.base.__index = rhs_index as u8;
        }
    }
}

impl __ctor_97bb {
    #[inline]
    pub unsafe fn new_in_place_index_t_2_tuple_cefd_ref(p1: in_place_index_t<2>, p2: *mut tuple_cefd) -> Self {
        Self {
            base: __variant_detail___dtor_c42bd::<__traits_296e, __base_0_af66>::new_in_place_index_t_2_tuple_cefd_ref(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

impl __ctor_d71c {
    #[inline]
    pub unsafe fn __variant_detail_dtor_dbd80(this: *mut Self) {
        __variant_detail___dtor_ec50d::<__traits_4550, __base_1_49a7>::__variant_detail_dtor_7ca00(
            this as *mut __variant_detail___dtor_ec50d<__traits_4550, __base_1_49a7>,
        );
    }

    #[inline]
    pub unsafe fn __generic_construct_c408(
        __lhs: *mut Self,
        __rhs: *const __variant_detail___copy_constructor_f4995<__traits_4550, __base_1_49a7>,
    ) {
        __variant_detail___dtor_ec50d::<__traits_4550, __base_1_49a7>::__variant_detail___destroy_42a3b(
            __lhs as *mut __variant_detail___dtor_ec50d<__traits_4550, __base_1_49a7>,
        );
        if !__base_1_49a7::__variant_detail_valueless_by_exception_const_83167(&raw const (*__rhs).base.base.base.base)
        {
            let rhs_index = __base_1_49a7::__variant_detail_index_const_f4dab(&raw const (*__rhs).base.base.base.base);
            __visitation___base::__visit_alt_at_Lambda_1ebe(
                rhs_index,
                &mut __ctor_d71c___generic_construct_c408_Lambda { __lhs, _of: std::marker::PhantomData },
                __rhs,
            );
            (*__lhs).base.base.__index = rhs_index as u8;
        }
    }

    #[inline]
    pub unsafe fn __generic_construct_ea7e(
        __lhs: *mut Self,
        __rhs: *mut __variant_detail___move_constructor_0d429<__traits_4550, __base_1_49a7>,
    ) {
        __variant_detail___dtor_ec50d::<__traits_4550, __base_1_49a7>::__variant_detail___destroy_42a3b(
            __lhs as *mut __variant_detail___dtor_ec50d<__traits_4550, __base_1_49a7>,
        );
        if !__base_1_49a7::__variant_detail_valueless_by_exception_const_83167(__rhs as *const __base_1_49a7) {
            let rhs_index = __base_1_49a7::__variant_detail_index_const_f4dab(__rhs as *const __base_1_49a7);
            __visitation___base::__visit_alt_at_Lambda_f286(
                rhs_index,
                &mut __ctor_d71c___generic_construct_ea7e_Lambda { __lhs, _of: std::marker::PhantomData },
                __rhs,
            );
            (*__lhs).base.base.__index = rhs_index as u8;
        }
    }
}

impl __ctor_9966 {
    #[inline]
    pub unsafe fn __variant_detail_dtor_fa0d5(this: *mut Self) {
        __variant_detail___dtor_ec50d::<__traits_7b04, __base_1_9e50>::__variant_detail_dtor_edacf(
            this as *mut __variant_detail___dtor_ec50d<__traits_7b04, __base_1_9e50>,
        );
    }

    #[inline]
    pub unsafe fn __generic_construct_15e9(
        __lhs: *mut Self,
        __rhs: *const __variant_detail___copy_constructor_f4995<__traits_7b04, __base_1_9e50>,
    ) {
        __variant_detail___dtor_ec50d::<__traits_7b04, __base_1_9e50>::__variant_detail___destroy_162fc(
            __lhs as *mut __variant_detail___dtor_ec50d<__traits_7b04, __base_1_9e50>,
        );
        if !__base_1_9e50::__variant_detail_valueless_by_exception_const_83167(&raw const (*__rhs).base.base.base.base)
        {
            let rhs_index = __base_1_9e50::__variant_detail_index_const_f4dab(&raw const (*__rhs).base.base.base.base);
            __visitation___base::__visit_alt_at_Lambda_c3dc(
                rhs_index,
                &mut __ctor_9966___generic_construct_15e9_Lambda { __lhs, _of: std::marker::PhantomData },
                __rhs,
            );
            (*__lhs).base.base.__index = rhs_index as u8;
        }
    }

    #[inline]
    pub unsafe fn __generic_construct_f2bf(
        __lhs: *mut Self,
        __rhs: *mut __variant_detail___move_constructor_0d429<__traits_7b04, __base_1_9e50>,
    ) {
        __variant_detail___dtor_ec50d::<__traits_7b04, __base_1_9e50>::__variant_detail___destroy_162fc(
            __lhs as *mut __variant_detail___dtor_ec50d<__traits_7b04, __base_1_9e50>,
        );
        if !__base_1_9e50::__variant_detail_valueless_by_exception_const_83167(__rhs as *const __base_1_9e50) {
            let rhs_index = __base_1_9e50::__variant_detail_index_const_f4dab(__rhs as *const __base_1_9e50);
            __visitation___base::__visit_alt_at_Lambda_2466(
                rhs_index,
                &mut __ctor_9966___generic_construct_f2bf_Lambda { __lhs, _of: std::marker::PhantomData },
                __rhs,
            );
            (*__lhs).base.base.__index = rhs_index as u8;
        }
    }
}

impl __ctor_aca6 {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_16749(p1: in_place_index_t<0>) -> Self {
        Self { base: __variant_detail___dtor_ec50d::<__traits_monostate_25bd, __base_1_monostate_dce1>::__variant_detail_new_in_place_index_t_0_b0500(p1), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_monostate_ref_48cab(
        p1: in_place_index_t<0>,
        p2: monostate,
    ) -> Self {
        Self { base: __variant_detail___dtor_ec50d::<__traits_monostate_25bd, __base_1_monostate_dce1>::new_in_place_index_t_0_monostate_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_vector_ASTNode_ref(p1: in_place_index_t<2>, p2: *mut vector_ASTNode) -> Self {
        Self { base: __variant_detail___dtor_ec50d::<__traits_monostate_25bd, __base_1_monostate_dce1>::new_in_place_index_t_2_vector_ASTNode_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_vector_Edge_ref(
        p1: in_place_index_t<1>,
        p2: *mut __Cr_vector_Edge_d92ad,
    ) -> Self {
        Self { base: __variant_detail___dtor_ec50d::<__traits_monostate_25bd, __base_1_monostate_dce1>::new_in_place_index_t_1_vector_Edge_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2_vector_ASTNode_ref(
        this: *mut Self,
        p1: in_place_index_t<2>,
        p2: *mut vector_ASTNode,
    ) {
        __variant_detail___dtor_ec50d::<__traits_monostate_25bd, __base_1_monostate_dce1>::ctor_in_place_index_t_2_vector_ASTNode_ref(this as *mut __variant_detail___dtor_ec50d<__traits_monostate_25bd, __base_1_monostate_dce1>, p1, p2);
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_f764b(this: *mut Self) {
        __variant_detail___dtor_ec50d::<__traits_monostate_25bd, __base_1_monostate_dce1>::__variant_detail_dtor_b80f5(
            this as *mut __variant_detail___dtor_ec50d<__traits_monostate_25bd, __base_1_monostate_dce1>,
        );
    }

    #[inline]
    pub unsafe fn __generic_construct_9479(
        __lhs: *mut Self,
        __rhs: *const __variant_detail___copy_constructor_f4995<__traits_monostate_25bd, __base_1_monostate_dce1>,
    ) {
        __variant_detail___dtor_ec50d::<__traits_monostate_25bd, __base_1_monostate_dce1>::__variant_detail___destroy_63b58(__lhs as *mut __variant_detail___dtor_ec50d<__traits_monostate_25bd, __base_1_monostate_dce1>);
        if !__base_1_monostate_dce1::__variant_detail_valueless_by_exception_const_c258d(
            &raw const (*__rhs).base.base.base.base,
        ) {
            let rhs_index =
                __base_1_monostate_dce1::__variant_detail_index_const_c46d1(&raw const (*__rhs).base.base.base.base);
            __visitation___base::__visit_alt_at_Lambda_7c3d(
                rhs_index,
                &mut __ctor_aca6___generic_construct_9479_Lambda { __lhs, _of: std::marker::PhantomData },
                __rhs,
            );
            (*__lhs).base.base.__index = rhs_index as u8;
        }
    }

    #[inline]
    pub unsafe fn __generic_construct_1a17(
        __lhs: *mut Self,
        __rhs: *mut __variant_detail___move_constructor_0d429<__traits_monostate_25bd, __base_1_monostate_dce1>,
    ) {
        __variant_detail___dtor_ec50d::<__traits_monostate_25bd, __base_1_monostate_dce1>::__variant_detail___destroy_63b58(__lhs as *mut __variant_detail___dtor_ec50d<__traits_monostate_25bd, __base_1_monostate_dce1>);
        if !__base_1_monostate_dce1::__variant_detail_valueless_by_exception_const_c258d(
            __rhs as *const __base_1_monostate_dce1,
        ) {
            let rhs_index =
                __base_1_monostate_dce1::__variant_detail_index_const_c46d1(__rhs as *const __base_1_monostate_dce1);
            __visitation___base::__visit_alt_at_Lambda_fd33(
                rhs_index,
                &mut __ctor_aca6___generic_construct_1a17_Lambda { __lhs, _of: std::marker::PhantomData },
                __rhs,
            );
            (*__lhs).base.base.__index = rhs_index as u8;
        }
    }
}

impl __ctor_fefc {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_14394(p1: in_place_index_t<0>) -> Self {
        Self { base: __variant_detail___dtor_ec50d::<__traits_monostate_usize_26d2, __base_1_monostate_a896>::__variant_detail_new_in_place_index_t_0_a79c8(p1), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_f64_ref(p1: in_place_index_t<2>, p2: f64) -> Self {
        Self { base: __variant_detail___dtor_ec50d::<__traits_monostate_usize_26d2, __base_1_monostate_a896>::new_in_place_index_t_2_f64_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_usize_ref(p1: in_place_index_t<1>, p2: usize) -> Self {
        Self { base: __variant_detail___dtor_ec50d::<__traits_monostate_usize_26d2, __base_1_monostate_a896>::new_in_place_index_t_1_usize_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail_new___valueless_t_6c6ba(p1: __valueless_t) -> Self {
        Self { base: __variant_detail___dtor_ec50d::<__traits_monostate_usize_26d2, __base_1_monostate_a896>::__variant_detail_new___valueless_t_18e13(p1), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_in_place_index_t_3_string_ref_5df33(
        this: *mut Self,
        p1: in_place_index_t<3>,
        p2: *const basic_string<i8>,
    ) {
        __variant_detail___dtor_ec50d::<__traits_monostate_usize_26d2, __base_1_monostate_a896>::__variant_detail_ctor_in_place_index_t_3_string_ref_c7b58(this as *mut __variant_detail___dtor_ec50d<__traits_monostate_usize_26d2, __base_1_monostate_a896>, p1, p2);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_in_place_index_t_3_string_ref_982e9(
        this: *mut Self,
        p1: in_place_index_t<3>,
        p2: *mut basic_string<i8>,
    ) {
        __variant_detail___dtor_ec50d::<__traits_monostate_usize_26d2, __base_1_monostate_a896>::__variant_detail_ctor_in_place_index_t_3_string_ref_10a80(this as *mut __variant_detail___dtor_ec50d<__traits_monostate_usize_26d2, __base_1_monostate_a896>, p1, p2);
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_f30ec(this: *mut Self) {
        __variant_detail___dtor_ec50d::<__traits_monostate_usize_26d2, __base_1_monostate_a896>::__variant_detail_dtor_90a71(this as *mut __variant_detail___dtor_ec50d<__traits_monostate_usize_26d2, __base_1_monostate_a896>);
    }

    #[inline]
    pub unsafe fn __generic_construct_9641(
        __lhs: *mut Self,
        __rhs: *const __variant_detail___copy_constructor_f4995<__traits_monostate_usize_26d2, __base_1_monostate_a896>,
    ) {
        __variant_detail___dtor_ec50d::<__traits_monostate_usize_26d2, __base_1_monostate_a896>::__variant_detail___destroy_32f72(__lhs as *mut __variant_detail___dtor_ec50d<__traits_monostate_usize_26d2, __base_1_monostate_a896>);
        if !__base_1_monostate_a896::valueless_by_exception(&raw const (*__rhs).base.base.base.base) {
            let rhs_index = __base_1_monostate_a896::index(&raw const (*__rhs).base.base.base.base);
            __visitation___base::__visit_alt_at_Lambda_6450(
                rhs_index,
                &mut __ctor_fefc___generic_construct_9641_Lambda { __lhs, _of: std::marker::PhantomData },
                __rhs,
            );
            (*__lhs).base.base.__index = rhs_index as u8;
        }
    }

    #[inline]
    pub unsafe fn __generic_construct_30a9(
        __lhs: *mut Self,
        __rhs: *mut __variant_detail___move_constructor_0d429<__traits_monostate_usize_26d2, __base_1_monostate_a896>,
    ) {
        __variant_detail___dtor_ec50d::<__traits_monostate_usize_26d2, __base_1_monostate_a896>::__variant_detail___destroy_32f72(__lhs as *mut __variant_detail___dtor_ec50d<__traits_monostate_usize_26d2, __base_1_monostate_a896>);
        if !__base_1_monostate_a896::valueless_by_exception(__rhs as *const __base_1_monostate_a896) {
            let rhs_index = __base_1_monostate_a896::index(__rhs as *const __base_1_monostate_a896);
            __visitation___base::__visit_alt_at_Lambda_0853(
                rhs_index,
                &mut __ctor_fefc___generic_construct_30a9_Lambda { __lhs, _of: std::marker::PhantomData },
                __rhs,
            );
            (*__lhs).base.base.__index = rhs_index as u8;
        }
    }
}

impl __ctor_659e {
    #[inline]
    pub unsafe fn new_in_place_index_t_2_tuple_07ea_ref(
        p1: in_place_index_t<2>,
        p2: *mut __Cr_tuple_39ed7<tuple_f893>,
    ) -> Self {
        Self {
            base: __variant_detail___dtor_ec50d::<__traits_e027, __base_1_2ded>::new_in_place_index_t_2_tuple_07ea_ref(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_new___valueless_t_d73b9(p1: __valueless_t) -> Self {
        Self {
            base:
                __variant_detail___dtor_ec50d::<__traits_e027, __base_1_2ded>::__variant_detail_new___valueless_t_4287a(
                    p1,
                ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_0_tuple_4b37_ref(
        this: *mut Self,
        p1: in_place_index_t<0>,
        p2: *mut tuple_4b37,
    ) {
        __variant_detail___dtor_ec50d::<__traits_e027, __base_1_2ded>::ctor_in_place_index_t_0_tuple_4b37_ref(
            this as *mut __variant_detail___dtor_ec50d<__traits_e027, __base_1_2ded>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn ctor_tuple_a178_ref(this: *mut Self, p1: in_place_index_t<1>, p2: *mut __Cr_tuple_39ed7<list_c801>) {
        __variant_detail___dtor_ec50d::<__traits_e027, __base_1_2ded>::ctor_tuple_a178_ref(
            this as *mut __variant_detail___dtor_ec50d<__traits_e027, __base_1_2ded>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_5e9be(this: *mut Self) {
        __variant_detail___dtor_ec50d::<__traits_e027, __base_1_2ded>::__variant_detail_dtor_5f2ff(
            this as *mut __variant_detail___dtor_ec50d<__traits_e027, __base_1_2ded>,
        );
    }

    #[inline]
    pub unsafe fn __generic_construct_db0e(
        __lhs: *mut Self,
        __rhs: *const __variant_detail___copy_constructor_f4995<__traits_e027, __base_1_2ded>,
    ) {
        __variant_detail___dtor_ec50d::<__traits_e027, __base_1_2ded>::__variant_detail___destroy_48f62(
            __lhs as *mut __variant_detail___dtor_ec50d<__traits_e027, __base_1_2ded>,
        );
        if !__base_1_2ded::__variant_detail_valueless_by_exception_const_c258d(__rhs as *const __base_1_2ded) {
            let rhs_index = __base_1_2ded::__variant_detail_index_const_c46d1(__rhs as *const __base_1_2ded);
            __visitation___base::__visit_alt_at_Lambda_648c(
                rhs_index,
                &mut __ctor_659e___generic_construct_db0e_Lambda { __lhs, _of: std::marker::PhantomData },
                __rhs,
            );
            (*__lhs).base.base.__index = rhs_index as u8;
        }
    }

    #[inline]
    pub unsafe fn __generic_construct_e9f4(
        __lhs: *mut Self,
        __rhs: *mut __variant_detail___move_constructor_0d429<__traits_e027, __base_1_2ded>,
    ) {
        __variant_detail___dtor_ec50d::<__traits_e027, __base_1_2ded>::__variant_detail___destroy_48f62(
            __lhs as *mut __variant_detail___dtor_ec50d<__traits_e027, __base_1_2ded>,
        );
        if !__base_1_2ded::__variant_detail_valueless_by_exception_const_c258d(__rhs as *const __base_1_2ded) {
            let rhs_index = __base_1_2ded::__variant_detail_index_const_c46d1(__rhs as *const __base_1_2ded);
            __visitation___base::__visit_alt_at_Lambda_2da6(
                rhs_index,
                &mut __ctor_659e___generic_construct_e9f4_Lambda { __lhs, _of: std::marker::PhantomData },
                __rhs,
            );
            (*__lhs).base.base.__index = rhs_index as u8;
        }
    }
}

impl __ctor_9bd8 {
    #[inline]
    pub unsafe fn __variant_detail_new___valueless_t_5fb5d(p1: __valueless_t) -> Self {
        Self { base: __dtor_7f1e::__variant_detail_new___valueless_t_de4e4(p1), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_0_tuple_7018_ref(
        this: *mut Self,
        p1: in_place_index_t<0>,
        p2: *mut tuple_7018,
    ) {
        __dtor_7f1e::ctor_in_place_index_t_0_tuple_7018_ref(this as *mut __dtor_7f1e, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_tuple_7018_ref(this: *mut Self, p1: in_place_index_t<1>, p2: *mut tuple_7018) {
        __dtor_7f1e::ctor_tuple_7018_ref(this as *mut __dtor_7f1e, p1, p2);
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_e69a0(this: *mut Self) {
        __dtor_7f1e::__variant_detail_dtor_7ba5e(this as *mut __dtor_7f1e);
    }

    #[inline]
    pub unsafe fn __generic_construct_38be(__lhs: *mut Self, __rhs: *const __copy_constructor_822d) {
        __dtor_7f1e::__variant_detail___destroy_0a83a(__lhs as *mut __dtor_7f1e);
        if !__base_1_9fc3::__variant_detail_valueless_by_exception_const_45167(&raw const (*__rhs).base.base.base.base)
        {
            let rhs_index = __base_1_9fc3::__variant_detail_index_const_ed213(&raw const (*__rhs).base.base.base.base);
            __visitation___base::__visit_alt_at_Lambda_c0ae(
                rhs_index,
                &mut __ctor_9bd8___generic_construct_38be_Lambda { __lhs },
                __rhs,
            );
            (*__lhs).base.base.__index = rhs_index as u8;
        }
    }

    #[inline]
    pub unsafe fn __generic_construct_0fa4(__lhs: *mut Self, __rhs: *mut __move_constructor_b07c) {
        __dtor_7f1e::__variant_detail___destroy_0a83a(__lhs as *mut __dtor_7f1e);
        if !__base_1_9fc3::__variant_detail_valueless_by_exception_const_45167(__rhs as *const __base_1_9fc3) {
            let rhs_index = __base_1_9fc3::__variant_detail_index_const_ed213(__rhs as *const __base_1_9fc3);
            __visitation___base::__visit_alt_at_Lambda_c6e3(
                rhs_index,
                &mut __ctor_9bd8___generic_construct_0fa4_Lambda { __lhs },
                __rhs,
            );
            (*__lhs).base.base.__index = rhs_index as u8;
        }
    }
}

impl __ctor_c3ab {
    #[inline]
    pub unsafe fn new_in_place_index_t_0_FunctionType_ref(p1: in_place_index_t<0>, p2: *mut FunctionType) -> Self {
        Self { base: __variant_detail___dtor_ec50d::<__traits_FunctionType_17e1, __base_1_FunctionType_a40a>::new_in_place_index_t_0_FunctionType_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_ArrayType_ref(p1: in_place_index_t<2>, p2: *mut ArrayType) -> Self {
        Self { base: __variant_detail___dtor_ec50d::<__traits_FunctionType_17e1, __base_1_FunctionType_a40a>::new_in_place_index_t_2_ArrayType_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_StructType_ref(p1: in_place_index_t<1>, p2: *mut StructType) -> Self {
        Self { base: __variant_detail___dtor_ec50d::<__traits_FunctionType_17e1, __base_1_FunctionType_a40a>::new_in_place_index_t_1_StructType_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail_new___valueless_t_f458d(p1: __valueless_t) -> Self {
        Self { base: __variant_detail___dtor_ec50d::<__traits_FunctionType_17e1, __base_1_FunctionType_a40a>::__variant_detail_new___valueless_t_b23e1(p1), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_96aae(this: *mut Self) {
        __variant_detail___dtor_ec50d::<__traits_FunctionType_17e1, __base_1_FunctionType_a40a>::__variant_detail_dtor_65219(this as *mut __variant_detail___dtor_ec50d<__traits_FunctionType_17e1, __base_1_FunctionType_a40a>);
    }

    #[inline]
    pub unsafe fn __generic_construct_f304(
        __lhs: *mut Self,
        __rhs: *const __variant_detail___copy_constructor_f4995<__traits_FunctionType_17e1, __base_1_FunctionType_a40a>,
    ) {
        __variant_detail___dtor_ec50d::<__traits_FunctionType_17e1, __base_1_FunctionType_a40a>::__variant_detail___destroy_9a957(__lhs as *mut __variant_detail___dtor_ec50d<__traits_FunctionType_17e1, __base_1_FunctionType_a40a>);
        if !__base_1_FunctionType_a40a::__variant_detail_valueless_by_exception_const_c258d(
            &raw const (*__rhs).base.base.base.base,
        ) {
            let rhs_index =
                __base_1_FunctionType_a40a::__variant_detail_index_const_c46d1(&raw const (*__rhs).base.base.base.base);
            __visitation___base::__visit_alt_at_Lambda_38c8(
                rhs_index,
                &mut __ctor_c3ab___generic_construct_f304_Lambda { __lhs, _of: std::marker::PhantomData },
                __rhs,
            );
            (*__lhs).base.base.__index = rhs_index as u8;
        }
    }

    #[inline]
    pub unsafe fn __generic_construct_7013(
        __lhs: *mut Self,
        __rhs: *mut __variant_detail___move_constructor_0d429<__traits_FunctionType_17e1, __base_1_FunctionType_a40a>,
    ) {
        __variant_detail___dtor_ec50d::<__traits_FunctionType_17e1, __base_1_FunctionType_a40a>::__variant_detail___destroy_9a957(__lhs as *mut __variant_detail___dtor_ec50d<__traits_FunctionType_17e1, __base_1_FunctionType_a40a>);
        if !__base_1_FunctionType_a40a::__variant_detail_valueless_by_exception_const_c258d(
            __rhs as *const __base_1_FunctionType_a40a,
        ) {
            let rhs_index = __base_1_FunctionType_a40a::__variant_detail_index_const_c46d1(
                __rhs as *const __base_1_FunctionType_a40a,
            );
            __visitation___base::__visit_alt_at_Lambda_02e2(
                rhs_index,
                &mut __ctor_c3ab___generic_construct_7013_Lambda { __lhs, _of: std::marker::PhantomData },
                __rhs,
            );
            (*__lhs).base.base.__index = rhs_index as u8;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_9bd8___generic_construct_38be_Lambda {
    pub __lhs: *mut __ctor_9bd8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_9bd8___generic_construct_0fa4_Lambda {
    pub __lhs: *mut __ctor_9bd8,
}

impl __ctor_7157___generic_construct_05c6_Lambda {
    #[inline]
    pub unsafe fn __variant_detail_call___alt_0_CopyableAny_ref___alt_0_CopyableAny_ref_const_834_212ed(
        this: *const Self,
        __rhs_alt: *const __alt<0, CopyableAny>,
    ) {
        __construct_at_1663(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_0,
            &raw const (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call___alt_1_CopyableAny_ref(this: *const Self, __rhs_alt: *const __alt<1, CopyableAny>) {
        __construct_at_89ca(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_1,
            &raw const (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call___alt_2_CopyableAny_ref(this: *const Self, __rhs_alt: *const __alt<2, CopyableAny>) {
        __construct_at_8653(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_2,
            &raw const (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call___alt_3_CopyableAny_ref(this: *const Self, __rhs_alt: *const __alt<3, CopyableAny>) {
        __construct_at_a24e(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_3,
            &raw const (*__rhs_alt).__value,
        );
    }
}

impl __ctor_7157___generic_construct_bcd9_Lambda {
    #[inline]
    pub unsafe fn __variant_detail_call___alt_0_CopyableAny___alt_0_CopyableAny_ref_const_834_f3248(
        this: *const Self,
        __rhs_alt: *mut __alt<0, CopyableAny>,
    ) {
        __construct_at_cc91(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_0,
            &raw mut (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call___alt_1_CopyableAny(this: *const Self, __rhs_alt: *mut __alt<1, CopyableAny>) {
        __construct_at_885e(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_1,
            &raw mut (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call___alt_2_CopyableAny(this: *const Self, __rhs_alt: *mut __alt<2, CopyableAny>) {
        __construct_at_d27d(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_2,
            &raw mut (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call___alt_3_CopyableAny(this: *const Self, __rhs_alt: *mut __alt<3, CopyableAny>) {
        __construct_at_afce(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_3,
            &raw mut (*__rhs_alt).__value,
        );
    }
}

impl __ctor_5be1___generic_construct_7c08_Lambda {
    #[inline]
    pub unsafe fn __variant_detail_call___alt_0_CopyableAny_ref___alt_0_CopyableAny_ref_const_834_7385f(
        this: *const Self,
        __rhs_alt: *const __alt<0, CopyableAny>,
    ) {
        __construct_at_93bf(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_0,
            &raw const (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call_8785(this: *const Self, __rhs_alt: *const __alt_1_tuple_list_CopyableAny) {
        __construct_at_a0df(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_1,
            &raw const (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call_9f66(this: *const Self, __rhs_alt: *const __alt_2_81b2) {
        __construct_at_b1aa(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_2,
            &raw const (*__rhs_alt).__value,
        );
    }
}

impl __ctor_5be1___generic_construct_2e81_Lambda {
    #[inline]
    pub unsafe fn __variant_detail_call___alt_0_CopyableAny___alt_0_CopyableAny_ref_const_834_f8089(
        this: *const Self,
        __rhs_alt: *mut __alt<0, CopyableAny>,
    ) {
        __construct_at_2ec4(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_0,
            &raw mut (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call___alt_1_tuple_list_CopyableAny(
        this: *const Self,
        __rhs_alt: *mut __alt_1_tuple_list_CopyableAny,
    ) {
        __construct_at_5139(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_1,
            &raw mut (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call_6d1c(this: *const Self, __rhs_alt: *mut __alt_2_81b2) {
        __construct_at_8d40(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_2,
            &raw mut (*__rhs_alt).__value,
        );
    }
}

impl __ctor_d71c___generic_construct_c408_Lambda {
    #[inline]
    pub unsafe fn call___alt_3_vector_u8_ref(this: *const Self, __rhs_alt: *const __alt<3, vector_JsType>) {
        __construct_at_2ef6(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_3,
            &raw const (*__rhs_alt).__value,
        );
    }
}

impl __ctor_9966___generic_construct_15e9_Lambda {
    #[inline]
    pub unsafe fn call___alt_3_vector_u16_ref(this: *const Self, __rhs_alt: *const __alt<3, vector_u16>) {
        __construct_at_10cd(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_3,
            &raw const (*__rhs_alt).__value,
        );
    }
}

impl __ctor_aca6___generic_construct_9479_Lambda {
    #[inline]
    pub unsafe fn call___alt_1_vector_Edge_ref(this: *const Self, __rhs_alt: *const __alt<1, __Cr_vector_Edge_d92ad>) {
        __construct_at_a033(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_1,
            &raw const (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call___alt_2_vector_ASTNode_ref(this: *const Self, __rhs_alt: *const __alt<2, vector_ASTNode>) {
        __construct_at_093f(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_2,
            &raw const (*__rhs_alt).__value,
        );
    }
}

impl __ctor_aca6___generic_construct_1a17_Lambda {
    #[inline]
    pub unsafe fn call___alt_1_vector_Edge(this: *const Self, __rhs_alt: *mut __alt<1, __Cr_vector_Edge_d92ad>) {
        __construct_at_0fc9(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_1,
            &raw mut (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call___alt_2_vector_ASTNode(this: *const Self, __rhs_alt: *mut __alt<2, vector_ASTNode>) {
        __construct_at_a9ef(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_2,
            &raw mut (*__rhs_alt).__value,
        );
    }
}

impl __ctor_fefc___generic_construct_9641_Lambda {
    #[inline]
    pub unsafe fn call___alt_3_string_ref(this: *const Self, __rhs_alt: *const __alt_3_string) {
        __construct_at_3d2c(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_3,
            &raw const (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call___alt_4_vector_IRObject_ref(this: *const Self, __rhs_alt: *const __alt<4, vector_IRObject>) {
        __construct_at_9e41(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_4,
            &raw const (*__rhs_alt).__value,
        );
    }
}

impl __ctor_fefc___generic_construct_30a9_Lambda {
    #[inline]
    pub unsafe fn call___alt_3_string(this: *const Self, __rhs_alt: *mut __alt_3_string) {
        __construct_at_f65e(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_3,
            &raw mut (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call___alt_4_vector_IRObject(this: *const Self, __rhs_alt: *mut __alt<4, vector_IRObject>) {
        __construct_at_c10f(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_4,
            &raw mut (*__rhs_alt).__value,
        );
    }
}

impl __ctor_659e___generic_construct_db0e_Lambda {
    #[inline]
    pub unsafe fn call_f6ff(this: *const Self, __rhs_alt: *const __alt<0, tuple_4b37>) {
        __construct_at_4eba(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_0,
            &raw const (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call_61e1(this: *const Self, __rhs_alt: *const __alt_1_67f6) {
        __construct_at_3281(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_1,
            &raw const (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call_c52e(this: *const Self, __rhs_alt: *const __alt_2_56a9) {
        __construct_at_0b0d(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_2,
            &raw const (*__rhs_alt).__value,
        );
    }
}

impl __ctor_659e___generic_construct_e9f4_Lambda {
    #[inline]
    pub unsafe fn call_2b2a(this: *const Self, __rhs_alt: *mut __alt<0, tuple_4b37>) {
        __construct_at_50f2(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_0,
            &raw mut (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call_f9c0(this: *const Self, __rhs_alt: *mut __alt_1_67f6) {
        __construct_at_a4af(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_1,
            &raw mut (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call_5ee3(this: *const Self, __rhs_alt: *mut __alt_2_56a9) {
        __construct_at_28c0(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_2,
            &raw mut (*__rhs_alt).__value,
        );
    }
}

impl __ctor_9bd8___generic_construct_38be_Lambda {
    #[inline]
    pub unsafe fn call_3b62(this: *const Self, __rhs_alt: *const __alt<0, tuple_7018>) {
        __construct_at_6616(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_0,
            &raw const (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call_c125(this: *const Self, __rhs_alt: *const __alt<1, tuple_7018>) {
        __construct_at_625f(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_1,
            &raw const (*__rhs_alt).__value,
        );
    }
}

impl __ctor_9bd8___generic_construct_0fa4_Lambda {
    #[inline]
    pub unsafe fn call_3c2b(this: *const Self, __rhs_alt: *mut __alt<0, tuple_7018>) {
        __construct_at_45ef(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_0,
            &raw mut (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call_7cd8(this: *const Self, __rhs_alt: *mut __alt<1, tuple_7018>) {
        __construct_at_e0c2(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_1,
            &raw mut (*__rhs_alt).__value,
        );
    }
}

impl __ctor_c3ab___generic_construct_f304_Lambda {
    #[inline]
    pub unsafe fn call___alt_0_FunctionType_ref(this: *const Self, __rhs_alt: *const __alt<0, FunctionType>) {
        __construct_at_04e7(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_0,
            &raw const (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call___alt_1_StructType_ref(this: *const Self, __rhs_alt: *const __alt<1, StructType>) {
        __construct_at_84aa(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_1,
            &raw const (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call___alt_2_ArrayType_ref(this: *const Self, __rhs_alt: *const __alt<2, ArrayType>) {
        __construct_at_92b6(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_2,
            &raw const (*__rhs_alt).__value,
        );
    }
}

impl __ctor_c3ab___generic_construct_7013_Lambda {
    #[inline]
    pub unsafe fn call___alt_0_FunctionType(this: *const Self, __rhs_alt: *mut __alt<0, FunctionType>) {
        __construct_at_de23(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_0,
            &raw mut (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call___alt_1_StructType(this: *const Self, __rhs_alt: *mut __alt<1, StructType>) {
        __construct_at_8122(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_1,
            &raw mut (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call___alt_2_ArrayType(this: *const Self, __rhs_alt: *mut __alt<2, ArrayType>) {
        __construct_at_649d(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_2,
            &raw mut (*__rhs_alt).__value,
        );
    }
}

impl __move_constructor_1163 {
    #[inline]
    pub unsafe fn new_in_place_index_t_1_ElementOfImplCorpusType_ref(
        p1: in_place_index_t<1>,
        p2: ElementOfImplCorpusType,
    ) -> Self {
        Self {
            base: __ctor_3463::new_in_place_index_t_1_ElementOfImplCorpusType_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __variant_detail___move_constructor_6a859<__traits_296e, __base_0_af66> {
    #[inline]
    pub unsafe fn new_in_place_index_t_2_tuple_cefd_ref(p1: in_place_index_t<2>, p2: *mut tuple_cefd) -> Self {
        Self { base: __ctor_97bb::new_in_place_index_t_2_tuple_cefd_ref(p1, p2), _of: std::marker::PhantomData }
    }
}

impl __variant_detail___move_constructor_0d429<__traits_CopyableAny_2370, __base_1_CopyableAny_c312> {
    #[inline]
    pub unsafe fn new_in_place_index_t_3_CopyableAny_ref(p1: in_place_index_t<3>, p2: *mut CopyableAny) -> Self {
        Self { base: __ctor_7157::new_in_place_index_t_3_CopyableAny_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_CopyableAny_ref_defa0(
        p1: in_place_index_t<0>,
        p2: *mut CopyableAny,
    ) -> Self {
        Self {
            base: __ctor_7157::__variant_detail_new_in_place_index_t_0_CopyableAny_ref_8f404(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_CopyableAny_ref(p1: in_place_index_t<2>, p2: *mut CopyableAny) -> Self {
        Self { base: __ctor_7157::new_in_place_index_t_2_CopyableAny_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_CopyableAny_ref(p1: in_place_index_t<1>, p2: *mut CopyableAny) -> Self {
        Self { base: __ctor_7157::new_in_place_index_t_1_CopyableAny_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail_new___valueless_t_b4a7c(p1: __valueless_t) -> Self {
        Self { base: __ctor_7157::__variant_detail_new___valueless_t_065db(p1), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn ctor___move_constructor_b5ca_ref(this: *mut Self, __that: *mut Self) {
        let made_1 = Self::__variant_detail_new___valueless_t_b4a7c(__valueless_t { _empty: 0 });
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(Self, base.base.base.__index) + size_of::<u8>(),
        );
        __ctor_7157::__generic_construct_bcd9(this as *mut __ctor_7157, __that);
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_13645(this: *mut Self) {
        __ctor_7157::__variant_detail_dtor_de517(this as *mut __ctor_7157);
    }
}

impl __variant_detail___move_constructor_0d429<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146> {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_CopyableAny_ref_55b0a(
        p1: in_place_index_t<0>,
        p2: *mut CopyableAny,
    ) -> Self {
        Self {
            base: __ctor_5be1::__variant_detail_new_in_place_index_t_0_CopyableAny_ref_da56e(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2_tuple_list_tuple_string_Copy(
        this: *mut Self,
        p1: in_place_index_t<2>,
        p2: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    ) {
        __ctor_5be1::ctor_in_place_index_t_2_tuple_list_tuple_string_Copy(this as *mut __ctor_5be1, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1_tuple_list_CopyableAny_ref(
        this: *mut Self,
        p1: in_place_index_t<1>,
        p2: *mut __Cr_tuple_39ed7<list_CopyableAny>,
    ) {
        __ctor_5be1::ctor_tuple_list_CopyableAny_ref(this as *mut __ctor_5be1, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor___move_constructor_d4c0_ref(this: *mut Self, __that: *mut Self) {
        let made_1 = Self::__variant_detail_new___valueless_t_e3249(__valueless_t { _empty: 0 });
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(Self, base.base.base.__index) + size_of::<u8>(),
        );
        __ctor_5be1::__generic_construct_2e81(this as *mut __ctor_5be1, __that);
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_78e37(this: *mut Self) {
        __ctor_5be1::__variant_detail_dtor_4484f(this as *mut __ctor_5be1);
    }
}

impl __variant_detail___move_constructor_0d429<__traits_4550, __base_1_49a7> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __that: *mut Self) {
        let made_1 = Self::__variant_detail_new___valueless_t_2606d(__valueless_t { _empty: 0 });
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(Self, base.base.base.__index) + size_of::<u8>(),
        );
        __ctor_d71c::__generic_construct_ea7e(this as *mut __ctor_d71c, __that);
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_c0769(this: *mut Self) {
        __ctor_d71c::__variant_detail_dtor_dbd80(this as *mut __ctor_d71c);
    }
}

impl __variant_detail___move_constructor_0d429<__traits_7b04, __base_1_9e50> {
    #[inline]
    pub unsafe fn ctor___move_constructor_2891_ref(this: *mut Self, __that: *mut Self) {
        let made_1 = Self::__variant_detail_new___valueless_t_2606d(__valueless_t { _empty: 0 });
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(Self, base.base.base.__index) + size_of::<u8>(),
        );
        __ctor_9966::__generic_construct_f2bf(this as *mut __ctor_9966, __that);
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_7c73c(this: *mut Self) {
        __ctor_9966::__variant_detail_dtor_fa0d5(this as *mut __ctor_9966);
    }
}

impl __variant_detail___move_constructor_0d429<__traits_monostate_25bd, __base_1_monostate_dce1> {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_fe37e(p1: in_place_index_t<0>) -> Self {
        Self { base: __ctor_aca6::__variant_detail_new_in_place_index_t_0_16749(p1), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_0_monostate_ref(p1: in_place_index_t<0>, p2: monostate) -> Self {
        Self {
            base: __ctor_aca6::__variant_detail_new_in_place_index_t_0_monostate_ref_48cab(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_vector_ASTNode_ref(p1: in_place_index_t<2>, p2: *mut vector_ASTNode) -> Self {
        Self { base: __ctor_aca6::new_in_place_index_t_2_vector_ASTNode_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_vector_Edge_ref(
        p1: in_place_index_t<1>,
        p2: *mut __Cr_vector_Edge_d92ad,
    ) -> Self {
        Self { base: __ctor_aca6::new_in_place_index_t_1_vector_Edge_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2_vector_ASTNode_ref(
        this: *mut Self,
        p1: in_place_index_t<2>,
        p2: *mut vector_ASTNode,
    ) {
        __ctor_aca6::ctor_in_place_index_t_2_vector_ASTNode_ref(this as *mut __ctor_aca6, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor___move_constructor_5ebd_ref(this: *mut Self, __that: *mut Self) {
        let made_1 = Self::__variant_detail_new___valueless_t_e3249(__valueless_t { _empty: 0 });
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(Self, base.base.base.__index) + size_of::<u8>(),
        );
        __ctor_aca6::__generic_construct_1a17(this as *mut __ctor_aca6, __that);
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_a8df0(this: *mut Self) {
        __ctor_aca6::__variant_detail_dtor_f764b(this as *mut __ctor_aca6);
    }
}

impl __variant_detail___move_constructor_0d429<__traits_monostate_usize_26d2, __base_1_monostate_a896> {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_1f5fc(p1: in_place_index_t<0>) -> Self {
        Self { base: __ctor_fefc::__variant_detail_new_in_place_index_t_0_14394(p1), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_f64_ref(p1: in_place_index_t<2>, p2: f64) -> Self {
        Self { base: __ctor_fefc::new_in_place_index_t_2_f64_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_usize_ref(p1: in_place_index_t<1>, p2: usize) -> Self {
        Self { base: __ctor_fefc::new_in_place_index_t_1_usize_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail_new___valueless_t_2872d(p1: __valueless_t) -> Self {
        Self { base: __ctor_fefc::__variant_detail_new___valueless_t_6c6ba(p1), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_in_place_index_t_3_string_ref_9c99a(
        this: *mut Self,
        p1: in_place_index_t<3>,
        p2: *const basic_string<i8>,
    ) {
        __ctor_fefc::__variant_detail_ctor_in_place_index_t_3_string_ref_5df33(this as *mut __ctor_fefc, p1, p2);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_in_place_index_t_3_string_ref_f44c2(
        this: *mut Self,
        p1: in_place_index_t<3>,
        p2: *mut basic_string<i8>,
    ) {
        __ctor_fefc::__variant_detail_ctor_in_place_index_t_3_string_ref_982e9(this as *mut __ctor_fefc, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor___move_constructor_507c_ref(this: *mut Self, __that: *mut Self) {
        let made_1 = Self::__variant_detail_new___valueless_t_2872d(__valueless_t { _empty: 0 });
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(Self, base.base.base.__index) + size_of::<u8>(),
        );
        __ctor_fefc::__generic_construct_30a9(this as *mut __ctor_fefc, __that);
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_1ee03(this: *mut Self) {
        __ctor_fefc::__variant_detail_dtor_f30ec(this as *mut __ctor_fefc);
    }
}

impl __variant_detail___move_constructor_0d429<__traits_e027, __base_1_2ded> {
    #[inline]
    pub unsafe fn new_in_place_index_t_2_tuple_07ea_ref(
        p1: in_place_index_t<2>,
        p2: *mut __Cr_tuple_39ed7<tuple_f893>,
    ) -> Self {
        Self { base: __ctor_659e::new_in_place_index_t_2_tuple_07ea_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail_new___valueless_t_27ba8(p1: __valueless_t) -> Self {
        Self { base: __ctor_659e::__variant_detail_new___valueless_t_d73b9(p1), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_0_tuple_4b37_ref(
        this: *mut Self,
        p1: in_place_index_t<0>,
        p2: *mut tuple_4b37,
    ) {
        __ctor_659e::ctor_in_place_index_t_0_tuple_4b37_ref(this as *mut __ctor_659e, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1_tuple_a178_ref(
        this: *mut Self,
        p1: in_place_index_t<1>,
        p2: *mut __Cr_tuple_39ed7<list_c801>,
    ) {
        __ctor_659e::ctor_tuple_a178_ref(this as *mut __ctor_659e, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor___move_constructor_c3ad_ref(this: *mut Self, __that: *mut Self) {
        let made_1 = Self::__variant_detail_new___valueless_t_27ba8(__valueless_t { _empty: 0 });
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(Self, base.base.base.__index) + size_of::<u8>(),
        );
        __ctor_659e::__generic_construct_e9f4(this as *mut __ctor_659e, __that);
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_b5788(this: *mut Self) {
        __ctor_659e::__variant_detail_dtor_5e9be(this as *mut __ctor_659e);
    }
}

impl __move_constructor_b07c {
    #[inline]
    pub unsafe fn __variant_detail_new___valueless_t_2abc8(p1: __valueless_t) -> Self {
        Self { base: __ctor_9bd8::__variant_detail_new___valueless_t_5fb5d(p1), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_0_tuple_7018_ref(
        this: *mut Self,
        p1: in_place_index_t<0>,
        p2: *mut tuple_7018,
    ) {
        __ctor_9bd8::ctor_in_place_index_t_0_tuple_7018_ref(this as *mut __ctor_9bd8, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1_tuple_7018_ref(
        this: *mut Self,
        p1: in_place_index_t<1>,
        p2: *mut tuple_7018,
    ) {
        __ctor_9bd8::ctor_tuple_7018_ref(this as *mut __ctor_9bd8, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor___move_constructor_b07c_ref(this: *mut Self, __that: *mut Self) {
        let made_1 = Self::__variant_detail_new___valueless_t_2abc8(__valueless_t { _empty: 0 });
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(Self, base.base.base.__index) + size_of::<u8>(),
        );
        __ctor_9bd8::__generic_construct_0fa4(this as *mut __ctor_9bd8, __that);
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_e18cd(this: *mut Self) {
        __ctor_9bd8::__variant_detail_dtor_e69a0(this as *mut __ctor_9bd8);
    }
}

impl __variant_detail___move_constructor_0d429<__traits_FunctionType_17e1, __base_1_FunctionType_a40a> {
    #[inline]
    pub unsafe fn new_in_place_index_t_0_FunctionType_ref(p1: in_place_index_t<0>, p2: *mut FunctionType) -> Self {
        Self { base: __ctor_c3ab::new_in_place_index_t_0_FunctionType_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_ArrayType_ref(p1: in_place_index_t<2>, p2: *mut ArrayType) -> Self {
        Self { base: __ctor_c3ab::new_in_place_index_t_2_ArrayType_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_StructType_ref(p1: in_place_index_t<1>, p2: *mut StructType) -> Self {
        Self { base: __ctor_c3ab::new_in_place_index_t_1_StructType_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail_new___valueless_t_e6b34(p1: __valueless_t) -> Self {
        Self { base: __ctor_c3ab::__variant_detail_new___valueless_t_f458d(p1), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn ctor___move_constructor_e406_ref(this: *mut Self, __that: *mut Self) {
        let made_1 = Self::__variant_detail_new___valueless_t_e6b34(__valueless_t { _empty: 0 });
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(Self, base.base.base.__index) + size_of::<u8>(),
        );
        __ctor_c3ab::__generic_construct_7013(this as *mut __ctor_c3ab, __that);
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_c9cff(this: *mut Self) {
        __ctor_c3ab::__variant_detail_dtor_96aae(this as *mut __ctor_c3ab);
    }
}

impl __copy_constructor_2dd0 {
    #[inline]
    pub unsafe fn new_in_place_index_t_1_ElementOfImplCorpusType_ref(
        p1: in_place_index_t<1>,
        p2: ElementOfImplCorpusType,
    ) -> Self {
        Self {
            base: __move_constructor_1163::new_in_place_index_t_1_ElementOfImplCorpusType_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __variant_detail___copy_constructor_de01d<__traits_296e, __base_0_af66> {
    #[inline]
    pub unsafe fn new_in_place_index_t_2_tuple_cefd_ref(p1: in_place_index_t<2>, p2: *mut tuple_cefd) -> Self {
        Self { base: __variant_detail___move_constructor_6a859::<__traits_296e, __base_0_af66>::new_in_place_index_t_2_tuple_cefd_ref(p1, p2), _of: std::marker::PhantomData }
    }
}

impl __variant_detail___copy_constructor_f4995<__traits_CopyableAny_2370, __base_1_CopyableAny_c312> {
    #[inline]
    pub unsafe fn new_in_place_index_t_3_CopyableAny_ref(p1: in_place_index_t<3>, p2: *mut CopyableAny) -> Self {
        Self { base: __variant_detail___move_constructor_0d429::<__traits_CopyableAny_2370, __base_1_CopyableAny_c312>::new_in_place_index_t_3_CopyableAny_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_CopyableAny_ref_35e59(
        p1: in_place_index_t<0>,
        p2: *mut CopyableAny,
    ) -> Self {
        Self { base: __variant_detail___move_constructor_0d429::<__traits_CopyableAny_2370, __base_1_CopyableAny_c312>::__variant_detail_new_in_place_index_t_0_CopyableAny_ref_defa0(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_CopyableAny_ref(p1: in_place_index_t<2>, p2: *mut CopyableAny) -> Self {
        Self { base: __variant_detail___move_constructor_0d429::<__traits_CopyableAny_2370, __base_1_CopyableAny_c312>::new_in_place_index_t_2_CopyableAny_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_CopyableAny_ref(p1: in_place_index_t<1>, p2: *mut CopyableAny) -> Self {
        Self { base: __variant_detail___move_constructor_0d429::<__traits_CopyableAny_2370, __base_1_CopyableAny_c312>::new_in_place_index_t_1_CopyableAny_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail_new___valueless_t_b8fee(p1: __valueless_t) -> Self {
        Self { base: __variant_detail___move_constructor_0d429::<__traits_CopyableAny_2370, __base_1_CopyableAny_c312>::__variant_detail_new___valueless_t_b4a7c(p1), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_constructor_20b5_ref_98ea3(this: *mut Self, __that: *const Self) {
        let made_1 = Self::__variant_detail_new___valueless_t_b8fee(__valueless_t { _empty: 0 });
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(Self, base.base.base.base.__index) + size_of::<u8>(),
        );
        __ctor_7157::__generic_construct_05c6(&raw mut (*this).base.base, __that);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_constructor_20b5_ref_45d9f(this: *mut Self, p1: *mut Self) {
        __variant_detail___move_constructor_0d429::<__traits_CopyableAny_2370, __base_1_CopyableAny_c312>::ctor___move_constructor_b5ca_ref(this as *mut __variant_detail___move_constructor_0d429<__traits_CopyableAny_2370, __base_1_CopyableAny_c312>, p1 as *mut __variant_detail___move_constructor_0d429<__traits_CopyableAny_2370, __base_1_CopyableAny_c312>);
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_1077d(this: *mut Self) {
        __variant_detail___move_constructor_0d429::<__traits_CopyableAny_2370, __base_1_CopyableAny_c312>::__variant_detail_dtor_13645(this as *mut __variant_detail___move_constructor_0d429<__traits_CopyableAny_2370, __base_1_CopyableAny_c312>);
    }
}

impl __variant_detail___copy_constructor_f4995<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146> {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_CopyableAny_ref_27dd3(
        p1: in_place_index_t<0>,
        p2: *mut CopyableAny,
    ) -> Self {
        Self { base: __variant_detail___move_constructor_0d429::<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146>::__variant_detail_new_in_place_index_t_0_CopyableAny_ref_55b0a(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2_tuple_list_tuple_string_Copy(
        this: *mut Self,
        p1: in_place_index_t<2>,
        p2: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    ) {
        __variant_detail___move_constructor_0d429::<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146>::ctor_in_place_index_t_2_tuple_list_tuple_string_Copy(this as *mut __variant_detail___move_constructor_0d429<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146>, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1_tuple_list_CopyableAny_ref(
        this: *mut Self,
        p1: in_place_index_t<1>,
        p2: *mut __Cr_tuple_39ed7<list_CopyableAny>,
    ) {
        __variant_detail___move_constructor_0d429::<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146>::ctor_in_place_index_t_1_tuple_list_CopyableAny_ref(this as *mut __variant_detail___move_constructor_0d429<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146>, p1, p2);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_constructor_6586_ref_3679d(this: *mut Self, __that: *const Self) {
        let made_1 = Self::__variant_detail_new___valueless_t_a55f7(__valueless_t { _empty: 0 });
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(Self, base.base.base.base.__index) + size_of::<u8>(),
        );
        __ctor_5be1::__generic_construct_7c08(&raw mut (*this).base.base, __that);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_constructor_6586_ref_24fa8(this: *mut Self, p1: *mut Self) {
        __variant_detail___move_constructor_0d429::<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146>::ctor___move_constructor_d4c0_ref(this as *mut __variant_detail___move_constructor_0d429<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146>, p1 as *mut __variant_detail___move_constructor_0d429<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146>);
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_0c27c(this: *mut Self) {
        __variant_detail___move_constructor_0d429::<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146>::__variant_detail_dtor_78e37(this as *mut __variant_detail___move_constructor_0d429<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146>);
    }
}

impl __variant_detail___copy_constructor_f4995<__traits_4550, __base_1_49a7> {
    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_constructor_acda_ref_9c93e(this: *mut Self, __that: *const Self) {
        let made_1 = Self::__variant_detail_new___valueless_t_34ecd(__valueless_t { _empty: 0 });
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(Self, base.base.base.base.__index) + size_of::<u8>(),
        );
        __ctor_d71c::__generic_construct_c408(&raw mut (*this).base.base, __that);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_constructor_acda_ref_16061(this: *mut Self, p1: *mut Self) {
        __variant_detail___move_constructor_0d429::<__traits_4550, __base_1_49a7>::ctor(
            this as *mut __variant_detail___move_constructor_0d429<__traits_4550, __base_1_49a7>,
            p1 as *mut __variant_detail___move_constructor_0d429<__traits_4550, __base_1_49a7>,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_79cd5(this: *mut Self) {
        __variant_detail___move_constructor_0d429::<__traits_4550, __base_1_49a7>::__variant_detail_dtor_c0769(
            this as *mut __variant_detail___move_constructor_0d429<__traits_4550, __base_1_49a7>,
        );
    }
}

impl __variant_detail___copy_constructor_f4995<__traits_7b04, __base_1_9e50> {
    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_constructor_ba1f_ref_89ceb(this: *mut Self, __that: *const Self) {
        let made_1 = Self::__variant_detail_new___valueless_t_34ecd(__valueless_t { _empty: 0 });
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(Self, base.base.base.base.__index) + size_of::<u8>(),
        );
        __ctor_9966::__generic_construct_15e9(&raw mut (*this).base.base, __that);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_constructor_ba1f_ref_41dae(this: *mut Self, p1: *mut Self) {
        __variant_detail___move_constructor_0d429::<__traits_7b04, __base_1_9e50>::ctor___move_constructor_2891_ref(
            this as *mut __variant_detail___move_constructor_0d429<__traits_7b04, __base_1_9e50>,
            p1 as *mut __variant_detail___move_constructor_0d429<__traits_7b04, __base_1_9e50>,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_05706(this: *mut Self) {
        __variant_detail___move_constructor_0d429::<__traits_7b04, __base_1_9e50>::__variant_detail_dtor_7c73c(
            this as *mut __variant_detail___move_constructor_0d429<__traits_7b04, __base_1_9e50>,
        );
    }
}

impl __variant_detail___copy_constructor_f4995<__traits_monostate_25bd, __base_1_monostate_dce1> {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_b4d7c(p1: in_place_index_t<0>) -> Self {
        Self { base: __variant_detail___move_constructor_0d429::<__traits_monostate_25bd, __base_1_monostate_dce1>::__variant_detail_new_in_place_index_t_0_fe37e(p1), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_0_monostate_ref(p1: in_place_index_t<0>, p2: monostate) -> Self {
        Self { base: __variant_detail___move_constructor_0d429::<__traits_monostate_25bd, __base_1_monostate_dce1>::new_in_place_index_t_0_monostate_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_vector_ASTNode_ref(p1: in_place_index_t<2>, p2: *mut vector_ASTNode) -> Self {
        Self { base: __variant_detail___move_constructor_0d429::<__traits_monostate_25bd, __base_1_monostate_dce1>::new_in_place_index_t_2_vector_ASTNode_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_vector_Edge_ref(
        p1: in_place_index_t<1>,
        p2: *mut __Cr_vector_Edge_d92ad,
    ) -> Self {
        Self { base: __variant_detail___move_constructor_0d429::<__traits_monostate_25bd, __base_1_monostate_dce1>::new_in_place_index_t_1_vector_Edge_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2_vector_ASTNode_ref(
        this: *mut Self,
        p1: in_place_index_t<2>,
        p2: *mut vector_ASTNode,
    ) {
        __variant_detail___move_constructor_0d429::<__traits_monostate_25bd, __base_1_monostate_dce1>::ctor_in_place_index_t_2_vector_ASTNode_ref(this as *mut __variant_detail___move_constructor_0d429<__traits_monostate_25bd, __base_1_monostate_dce1>, p1, p2);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_constructor_0c73_ref_bbae5(this: *mut Self, __that: *const Self) {
        let made_1 = Self::__variant_detail_new___valueless_t_a55f7(__valueless_t { _empty: 0 });
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(Self, base.base.base.base.__index) + size_of::<u8>(),
        );
        __ctor_aca6::__generic_construct_9479(&raw mut (*this).base.base, __that);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_constructor_0c73_ref_d1e61(this: *mut Self, p1: *mut Self) {
        __variant_detail___move_constructor_0d429::<__traits_monostate_25bd, __base_1_monostate_dce1>::ctor___move_constructor_5ebd_ref(this as *mut __variant_detail___move_constructor_0d429<__traits_monostate_25bd, __base_1_monostate_dce1>, p1 as *mut __variant_detail___move_constructor_0d429<__traits_monostate_25bd, __base_1_monostate_dce1>);
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_f4829(this: *mut Self) {
        __variant_detail___move_constructor_0d429::<__traits_monostate_25bd, __base_1_monostate_dce1>::__variant_detail_dtor_a8df0(this as *mut __variant_detail___move_constructor_0d429<__traits_monostate_25bd, __base_1_monostate_dce1>);
    }
}

impl __variant_detail___copy_constructor_f4995<__traits_monostate_usize_26d2, __base_1_monostate_a896> {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_e6390(p1: in_place_index_t<0>) -> Self {
        Self { base: __variant_detail___move_constructor_0d429::<__traits_monostate_usize_26d2, __base_1_monostate_a896>::__variant_detail_new_in_place_index_t_0_1f5fc(p1), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_f64_ref(p1: in_place_index_t<2>, p2: f64) -> Self {
        Self { base: __variant_detail___move_constructor_0d429::<__traits_monostate_usize_26d2, __base_1_monostate_a896>::new_in_place_index_t_2_f64_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_usize_ref(p1: in_place_index_t<1>, p2: usize) -> Self {
        Self { base: __variant_detail___move_constructor_0d429::<__traits_monostate_usize_26d2, __base_1_monostate_a896>::new_in_place_index_t_1_usize_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail_new___valueless_t_83b98(p1: __valueless_t) -> Self {
        Self { base: __variant_detail___move_constructor_0d429::<__traits_monostate_usize_26d2, __base_1_monostate_a896>::__variant_detail_new___valueless_t_2872d(p1), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_in_place_index_t_3_string_ref_5d054(
        this: *mut Self,
        p1: in_place_index_t<3>,
        p2: *const basic_string<i8>,
    ) {
        __variant_detail___move_constructor_0d429::<__traits_monostate_usize_26d2, __base_1_monostate_a896>::__variant_detail_ctor_in_place_index_t_3_string_ref_9c99a(this as *mut __variant_detail___move_constructor_0d429<__traits_monostate_usize_26d2, __base_1_monostate_a896>, p1, p2);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_in_place_index_t_3_string_ref_44a17(
        this: *mut Self,
        p1: in_place_index_t<3>,
        p2: *mut basic_string<i8>,
    ) {
        __variant_detail___move_constructor_0d429::<__traits_monostate_usize_26d2, __base_1_monostate_a896>::__variant_detail_ctor_in_place_index_t_3_string_ref_f44c2(this as *mut __variant_detail___move_constructor_0d429<__traits_monostate_usize_26d2, __base_1_monostate_a896>, p1, p2);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_constructor_54cc_ref_01c5a(this: *mut Self, __that: *const Self) {
        let made_1 = Self::__variant_detail_new___valueless_t_83b98(__valueless_t { _empty: 0 });
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(Self, base.base.base.base.__index) + size_of::<u8>(),
        );
        __ctor_fefc::__generic_construct_9641(&raw mut (*this).base.base, __that);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_constructor_54cc_ref_bcc5e(this: *mut Self, p1: *mut Self) {
        __variant_detail___move_constructor_0d429::<__traits_monostate_usize_26d2, __base_1_monostate_a896>::ctor___move_constructor_507c_ref(this as *mut __variant_detail___move_constructor_0d429<__traits_monostate_usize_26d2, __base_1_monostate_a896>, p1 as *mut __variant_detail___move_constructor_0d429<__traits_monostate_usize_26d2, __base_1_monostate_a896>);
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_3c909(this: *mut Self) {
        __variant_detail___move_constructor_0d429::<__traits_monostate_usize_26d2, __base_1_monostate_a896>::__variant_detail_dtor_1ee03(this as *mut __variant_detail___move_constructor_0d429<__traits_monostate_usize_26d2, __base_1_monostate_a896>);
    }
}

impl __variant_detail___copy_constructor_f4995<__traits_e027, __base_1_2ded> {
    #[inline]
    pub unsafe fn new_in_place_index_t_2_tuple_07ea_ref(
        p1: in_place_index_t<2>,
        p2: *mut __Cr_tuple_39ed7<tuple_f893>,
    ) -> Self {
        Self { base: __variant_detail___move_constructor_0d429::<__traits_e027, __base_1_2ded>::new_in_place_index_t_2_tuple_07ea_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail_new___valueless_t_41b3c(p1: __valueless_t) -> Self {
        Self { base: __variant_detail___move_constructor_0d429::<__traits_e027, __base_1_2ded>::__variant_detail_new___valueless_t_27ba8(p1), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_0_tuple_4b37_ref(
        this: *mut Self,
        p1: in_place_index_t<0>,
        p2: *mut tuple_4b37,
    ) {
        __variant_detail___move_constructor_0d429::<__traits_e027, __base_1_2ded>::ctor_in_place_index_t_0_tuple_4b37_ref(this as *mut __variant_detail___move_constructor_0d429<__traits_e027, __base_1_2ded>, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1_tuple_a178_ref(
        this: *mut Self,
        p1: in_place_index_t<1>,
        p2: *mut __Cr_tuple_39ed7<list_c801>,
    ) {
        __variant_detail___move_constructor_0d429::<__traits_e027, __base_1_2ded>::ctor_in_place_index_t_1_tuple_a178_ref(this as *mut __variant_detail___move_constructor_0d429<__traits_e027, __base_1_2ded>, p1, p2);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_constructor_6182_ref_bc1a8(this: *mut Self, __that: *const Self) {
        let made_1 = Self::__variant_detail_new___valueless_t_41b3c(__valueless_t { _empty: 0 });
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(Self, base.base.base.base.__index) + size_of::<u8>(),
        );
        __ctor_659e::__generic_construct_db0e(this as *mut __ctor_659e, __that);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_constructor_6182_ref_44349(this: *mut Self, p1: *mut Self) {
        __variant_detail___move_constructor_0d429::<__traits_e027, __base_1_2ded>::ctor___move_constructor_c3ad_ref(
            this as *mut __variant_detail___move_constructor_0d429<__traits_e027, __base_1_2ded>,
            p1 as *mut __variant_detail___move_constructor_0d429<__traits_e027, __base_1_2ded>,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_d8e5c(this: *mut Self) {
        __variant_detail___move_constructor_0d429::<__traits_e027, __base_1_2ded>::__variant_detail_dtor_b5788(
            this as *mut __variant_detail___move_constructor_0d429<__traits_e027, __base_1_2ded>,
        );
    }
}

impl __copy_constructor_822d {
    #[inline]
    pub unsafe fn __variant_detail_new___valueless_t_d3717(p1: __valueless_t) -> Self {
        Self {
            base: __move_constructor_b07c::__variant_detail_new___valueless_t_2abc8(p1),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_0_tuple_7018_ref(
        this: *mut Self,
        p1: in_place_index_t<0>,
        p2: *mut tuple_7018,
    ) {
        __move_constructor_b07c::ctor_in_place_index_t_0_tuple_7018_ref(this as *mut __move_constructor_b07c, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1_tuple_7018_ref(
        this: *mut Self,
        p1: in_place_index_t<1>,
        p2: *mut tuple_7018,
    ) {
        __move_constructor_b07c::ctor_in_place_index_t_1_tuple_7018_ref(this as *mut __move_constructor_b07c, p1, p2);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_constructor_822d_ref_342d4(this: *mut Self, __that: *const Self) {
        let made_1 = Self::__variant_detail_new___valueless_t_d3717(__valueless_t { _empty: 0 });
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(Self, base.base.base.base.__index) + size_of::<u8>(),
        );
        __ctor_9bd8::__generic_construct_38be(&raw mut (*this).base.base, __that);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_constructor_822d_ref_fc864(this: *mut Self, p1: *mut Self) {
        __move_constructor_b07c::ctor___move_constructor_b07c_ref(
            this as *mut __move_constructor_b07c,
            p1 as *mut __move_constructor_b07c,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_4e945(this: *mut Self) {
        __move_constructor_b07c::__variant_detail_dtor_e18cd(this as *mut __move_constructor_b07c);
    }
}

impl __variant_detail___copy_constructor_f4995<__traits_FunctionType_17e1, __base_1_FunctionType_a40a> {
    #[inline]
    pub unsafe fn new_in_place_index_t_0_FunctionType_ref(p1: in_place_index_t<0>, p2: *mut FunctionType) -> Self {
        Self { base: __variant_detail___move_constructor_0d429::<__traits_FunctionType_17e1, __base_1_FunctionType_a40a>::new_in_place_index_t_0_FunctionType_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_ArrayType_ref(p1: in_place_index_t<2>, p2: *mut ArrayType) -> Self {
        Self { base: __variant_detail___move_constructor_0d429::<__traits_FunctionType_17e1, __base_1_FunctionType_a40a>::new_in_place_index_t_2_ArrayType_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_StructType_ref(p1: in_place_index_t<1>, p2: *mut StructType) -> Self {
        Self { base: __variant_detail___move_constructor_0d429::<__traits_FunctionType_17e1, __base_1_FunctionType_a40a>::new_in_place_index_t_1_StructType_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail_new___valueless_t_f899b(p1: __valueless_t) -> Self {
        Self { base: __variant_detail___move_constructor_0d429::<__traits_FunctionType_17e1, __base_1_FunctionType_a40a>::__variant_detail_new___valueless_t_e6b34(p1), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_constructor_bb85_ref_aab4a(this: *mut Self, __that: *const Self) {
        let made_1 = Self::__variant_detail_new___valueless_t_f899b(__valueless_t { _empty: 0 });
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(Self, base.base.base.base.__index) + size_of::<u8>(),
        );
        __ctor_c3ab::__generic_construct_f304(&raw mut (*this).base.base, __that);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_constructor_bb85_ref_de5c9(this: *mut Self, p1: *mut Self) {
        __variant_detail___move_constructor_0d429::<__traits_FunctionType_17e1, __base_1_FunctionType_a40a>::ctor___move_constructor_e406_ref(this as *mut __variant_detail___move_constructor_0d429<__traits_FunctionType_17e1, __base_1_FunctionType_a40a>, p1 as *mut __variant_detail___move_constructor_0d429<__traits_FunctionType_17e1, __base_1_FunctionType_a40a>);
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_1af37(this: *mut Self) {
        __variant_detail___move_constructor_0d429::<__traits_FunctionType_17e1, __base_1_FunctionType_a40a>::__variant_detail_dtor_c9cff(this as *mut __variant_detail___move_constructor_0d429<__traits_FunctionType_17e1, __base_1_FunctionType_a40a>);
    }
}

impl __assignment_7f76 {
    #[inline]
    pub unsafe fn new_in_place_index_t_1_ElementOfImplCorpusType_ref(
        p1: in_place_index_t<1>,
        p2: ElementOfImplCorpusType,
    ) -> Self {
        Self {
            base: __copy_constructor_2dd0::new_in_place_index_t_1_ElementOfImplCorpusType_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __emplace_0_i8(this: *mut Self, __args: *mut i8) -> *mut i8 {
        __dtor_fdc2::__variant_detail___destroy_455b3(&raw mut (*this).base.base.base.base);
        __construct_at_8b71(&raw mut (*this).base.base.base.base.base.__data, in_place_index_0, *__args);
        (*this).base.base.base.base.base.__index = 0;
        &raw mut (*__access___base::__get_alt_0_9b6d(this)).__value
    }

    #[inline]
    pub unsafe fn __variant_detail___emplace_1_ElementOfImplCorpusType_ElementOfImplCorpusType_ref_926_8ba71(
        this: *mut Self,
        __args: *mut ElementOfImplCorpusType,
    ) -> *mut ElementOfImplCorpusType {
        __dtor_fdc2::__variant_detail___destroy_455b3(&raw mut (*this).base.base.base.base);
        __construct_at_9b85(&raw mut (*this).base.base.base.base.base.__data, in_place_index_1, *__args);
        (*this).base.base.base.base.base.__index = 1;
        &raw mut (*__access___base::__get_alt_1_f375(this)).__value
    }
}

impl __assignment_4429 {
    #[inline]
    pub unsafe fn __variant_detail_ctor___assignment_4429_ref_4451e(this: *mut Self, p1: *const Self) {
        __variant_detail___copy_constructor_f4995::<__traits_CopyableAny_2370, __base_1_CopyableAny_c312>::__variant_detail_ctor___copy_constructor_20b5_ref_98ea3(this as *mut __variant_detail___copy_constructor_f4995<__traits_CopyableAny_2370, __base_1_CopyableAny_c312>, p1 as *const __variant_detail___copy_constructor_f4995<__traits_CopyableAny_2370, __base_1_CopyableAny_c312>);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___assignment_4429_ref_53227(this: *mut Self, p1: *mut Self) {
        __variant_detail___copy_constructor_f4995::<__traits_CopyableAny_2370, __base_1_CopyableAny_c312>::__variant_detail_ctor___copy_constructor_20b5_ref_45d9f(this as *mut __variant_detail___copy_constructor_f4995<__traits_CopyableAny_2370, __base_1_CopyableAny_c312>, p1 as *mut __variant_detail___copy_constructor_f4995<__traits_CopyableAny_2370, __base_1_CopyableAny_c312>);
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_3_CopyableAny_ref(p1: in_place_index_t<3>, p2: *mut CopyableAny) -> Self {
        Self { base: __variant_detail___copy_constructor_f4995::<__traits_CopyableAny_2370, __base_1_CopyableAny_c312>::new_in_place_index_t_3_CopyableAny_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_CopyableAny_ref_48d8f(
        p1: in_place_index_t<0>,
        p2: *mut CopyableAny,
    ) -> Self {
        Self { base: __variant_detail___copy_constructor_f4995::<__traits_CopyableAny_2370, __base_1_CopyableAny_c312>::__variant_detail_new_in_place_index_t_0_CopyableAny_ref_35e59(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_CopyableAny_ref(p1: in_place_index_t<2>, p2: *mut CopyableAny) -> Self {
        Self { base: __variant_detail___copy_constructor_f4995::<__traits_CopyableAny_2370, __base_1_CopyableAny_c312>::new_in_place_index_t_2_CopyableAny_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_CopyableAny_ref(p1: in_place_index_t<1>, p2: *mut CopyableAny) -> Self {
        Self { base: __variant_detail___copy_constructor_f4995::<__traits_CopyableAny_2370, __base_1_CopyableAny_c312>::new_in_place_index_t_1_CopyableAny_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_28734(this: *mut Self) {
        __variant_detail___copy_constructor_f4995::<__traits_CopyableAny_2370, __base_1_CopyableAny_c312>::__variant_detail_dtor_1077d(this as *mut __variant_detail___copy_constructor_f4995<__traits_CopyableAny_2370, __base_1_CopyableAny_c312>);
    }

    #[inline]
    pub unsafe fn __variant_detail___emplace_0_CopyableAny_CopyableAny_ref_926_cf7f3(
        this: *mut Self,
        __args: *mut CopyableAny,
    ) -> *mut CopyableAny {
        __variant_detail___dtor_ec50d::<__traits_CopyableAny_2370, __base_1_CopyableAny_c312>::__variant_detail___destroy_41217(&raw mut (*this).base.base.base.base);
        __construct_at_cc91(&raw mut (*this).base.base.base.base.base.__data, in_place_index_0, __args);
        (*this).base.base.base.base.base.__index = 0;
        &raw mut (*__access___base::__get_alt_0_c26a(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_1_CopyableAny(this: *mut Self, __args: *mut CopyableAny) -> *mut CopyableAny {
        __variant_detail___dtor_ec50d::<__traits_CopyableAny_2370, __base_1_CopyableAny_c312>::__variant_detail___destroy_41217(&raw mut (*this).base.base.base.base);
        __construct_at_885e(&raw mut (*this).base.base.base.base.base.__data, in_place_index_1, __args);
        (*this).base.base.base.base.base.__index = 1;
        &raw mut (*__access___base::__get_alt_1_dfa9(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_2_CopyableAny(this: *mut Self, __args: *mut CopyableAny) -> *mut CopyableAny {
        __variant_detail___dtor_ec50d::<__traits_CopyableAny_2370, __base_1_CopyableAny_c312>::__variant_detail___destroy_41217(&raw mut (*this).base.base.base.base);
        __construct_at_d27d(&raw mut (*this).base.base.base.base.base.__data, in_place_index_2, __args);
        (*this).base.base.base.base.base.__index = 2;
        &raw mut (*__access___base::__get_alt_2_e918(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_3_CopyableAny(this: *mut Self, __args: *mut CopyableAny) -> *mut CopyableAny {
        __variant_detail___dtor_ec50d::<__traits_CopyableAny_2370, __base_1_CopyableAny_c312>::__variant_detail___destroy_41217(&raw mut (*this).base.base.base.base);
        __construct_at_afce(&raw mut (*this).base.base.base.base.base.__data, in_place_index_3, __args);
        (*this).base.base.base.base.base.__index = 3;
        &raw mut (*__access___base::__get_alt_3_3f3f(this)).__value
    }
}

impl __assignment_0557 {
    #[inline]
    pub unsafe fn __variant_detail_ctor___assignment_0557_ref_7b3d3(this: *mut Self, p1: *const Self) {
        __variant_detail___copy_constructor_f4995::<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146>::__variant_detail_ctor___copy_constructor_6586_ref_3679d(this as *mut __variant_detail___copy_constructor_f4995<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146>, p1 as *const __variant_detail___copy_constructor_f4995<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146>);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___assignment_0557_ref_179e1(this: *mut Self, p1: *mut Self) {
        __variant_detail___copy_constructor_f4995::<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146>::__variant_detail_ctor___copy_constructor_6586_ref_24fa8(this as *mut __variant_detail___copy_constructor_f4995<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146>, p1 as *mut __variant_detail___copy_constructor_f4995<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146>);
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_CopyableAny_ref_0f301(
        p1: in_place_index_t<0>,
        p2: *mut CopyableAny,
    ) -> Self {
        Self { base: __variant_detail___copy_constructor_f4995::<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146>::__variant_detail_new_in_place_index_t_0_CopyableAny_ref_27dd3(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2_tuple_list_tuple_string_Copy(
        this: *mut Self,
        p1: in_place_index_t<2>,
        p2: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    ) {
        __variant_detail___copy_constructor_f4995::<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146>::ctor_in_place_index_t_2_tuple_list_tuple_string_Copy(this as *mut __variant_detail___copy_constructor_f4995<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146>, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1_tuple_list_CopyableAny_ref(
        this: *mut Self,
        p1: in_place_index_t<1>,
        p2: *mut __Cr_tuple_39ed7<list_CopyableAny>,
    ) {
        __variant_detail___copy_constructor_f4995::<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146>::ctor_in_place_index_t_1_tuple_list_CopyableAny_ref(this as *mut __variant_detail___copy_constructor_f4995<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146>, p1, p2);
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_a9f83(this: *mut Self) {
        __variant_detail___copy_constructor_f4995::<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146>::__variant_detail_dtor_0c27c(this as *mut __variant_detail___copy_constructor_f4995<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146>);
    }

    #[inline]
    pub unsafe fn __variant_detail___emplace_0_CopyableAny_CopyableAny_ref_926_5a3d6(
        this: *mut Self,
        __args: *mut CopyableAny,
    ) -> *mut CopyableAny {
        __variant_detail___dtor_ec50d::<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146>::__variant_detail___destroy_8372d(&raw mut (*this).base.base.base.base);
        __construct_at_2ec4(&raw mut (*this).base.base.base.base.base.__data, in_place_index_0, __args);
        (*this).base.base.base.base.base.__index = 0;
        &raw mut (*__access___base::__access___get_alt_T_488_2bf6f::<
            CopyableAny,
            __Cr_tuple_39ed7<list_CopyableAny>,
            __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
        >(this))
        .__value
    }

    #[inline]
    pub unsafe fn __emplace_1_tuple_list_CopyableAny(
        this: *mut Self,
        __args: *mut __Cr_tuple_39ed7<list_CopyableAny>,
    ) -> *mut __Cr_tuple_39ed7<list_CopyableAny> {
        __variant_detail___dtor_ec50d::<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146>::__variant_detail___destroy_8372d(&raw mut (*this).base.base.base.base);
        __construct_at_5139(&raw mut (*this).base.base.base.base.base.__data, in_place_index_1, __args);
        (*this).base.base.base.base.base.__index = 1;
        &raw mut (*__access___base::__access___get_alt_T_488_330ff::<
            CopyableAny,
            __Cr_tuple_39ed7<list_CopyableAny>,
            __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
        >(this))
        .__value
    }

    #[inline]
    pub unsafe fn __emplace_2_386b(
        this: *mut Self,
        __args: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    ) -> *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny> {
        __variant_detail___dtor_ec50d::<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146>::__variant_detail___destroy_8372d(&raw mut (*this).base.base.base.base);
        __construct_at_8d40(&raw mut (*this).base.base.base.base.base.__data, in_place_index_2, __args);
        (*this).base.base.base.base.base.__index = 2;
        &raw mut (*__access___base::__access___get_alt_T_488_b164b::<
            CopyableAny,
            __Cr_tuple_39ed7<list_CopyableAny>,
            __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
        >(this))
        .__value
    }
}

impl __assignment_7871 {
    #[inline]
    pub unsafe fn new_in_place_index_t_2_tuple_cefd_ref(p1: in_place_index_t<2>, p2: *mut tuple_cefd) -> Self {
        Self { base: __variant_detail___copy_constructor_de01d::<__traits_296e, __base_0_af66>::new_in_place_index_t_2_tuple_cefd_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail___emplace_0_ElementOfImplCorpusType_ElementOfImplCorpusType_ref_926_2cc54(
        this: *mut Self,
        __args: *mut ElementOfImplCorpusType,
    ) -> *mut ElementOfImplCorpusType {
        __variant_detail___dtor_c42bd::<__traits_296e, __base_0_af66>::__variant_detail___destroy_9a2ee(
            this as *mut __variant_detail___dtor_c42bd<__traits_296e, __base_0_af66>,
        );
        __construct_at_1094(&raw mut (*(this as *mut __base_0_af66)).__data, in_place_index_0, *__args);
        (*(this as *mut __base_0_af66)).__index = 0;
        &raw mut (*__access___base::__access___get_alt_T_488_b8367::<Self>(this)).__value
    }

    #[inline]
    pub unsafe fn __variant_detail___emplace_1_ElementOfImplCorpusType_ElementOfImplCorpusType_ref_926_db464(
        this: *mut Self,
        __args: *mut ElementOfImplCorpusType,
    ) -> *mut ElementOfImplCorpusType {
        __variant_detail___dtor_c42bd::<__traits_296e, __base_0_af66>::__variant_detail___destroy_9a2ee(
            this as *mut __variant_detail___dtor_c42bd<__traits_296e, __base_0_af66>,
        );
        __construct_at_6de9(&raw mut (*(this as *mut __base_0_af66)).__data, in_place_index_1, *__args);
        (*(this as *mut __base_0_af66)).__index = 1;
        &raw mut (*__access___base::__access___get_alt_T_488_3b933::<Self>(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_2_8083(this: *mut Self, __args: *mut tuple_cefd) -> *mut tuple_cefd {
        __variant_detail___dtor_c42bd::<__traits_296e, __base_0_af66>::__variant_detail___destroy_9a2ee(
            this as *mut __variant_detail___dtor_c42bd<__traits_296e, __base_0_af66>,
        );
        __construct_at_fe4f(&raw mut (*(this as *mut __base_0_af66)).__data, in_place_index_2, __args);
        (*(this as *mut __base_0_af66)).__index = 2;
        &raw mut (*__access___base::__access___get_alt_T_488_5faef::<Self>(this)).__value
    }
}

impl __assignment_fcfa {
    #[inline]
    pub unsafe fn __variant_detail_ctor___assignment_fcfa_ref_52fd9(this: *mut Self, p1: *const Self) {
        __variant_detail___copy_constructor_f4995::<__traits_4550, __base_1_49a7>::__variant_detail_ctor___copy_constructor_acda_ref_9c93e(this as *mut __variant_detail___copy_constructor_f4995<__traits_4550, __base_1_49a7>, p1 as *const __variant_detail___copy_constructor_f4995<__traits_4550, __base_1_49a7>);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___assignment_fcfa_ref_dbb6e(this: *mut Self, p1: *mut Self) {
        __variant_detail___copy_constructor_f4995::<__traits_4550, __base_1_49a7>::__variant_detail_ctor___copy_constructor_acda_ref_16061(this as *mut __variant_detail___copy_constructor_f4995<__traits_4550, __base_1_49a7>, p1 as *mut __variant_detail___copy_constructor_f4995<__traits_4550, __base_1_49a7>);
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_5926d(this: *mut Self) {
        __variant_detail___copy_constructor_f4995::<__traits_4550, __base_1_49a7>::__variant_detail_dtor_79cd5(
            this as *mut __variant_detail___copy_constructor_f4995<__traits_4550, __base_1_49a7>,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail___emplace_0_ElementOfImplCorpusType_ElementOfImplCorpusType_ref_926_a3a0c(
        this: *mut Self,
        __args: *mut ElementOfImplCorpusType,
    ) -> *mut ElementOfImplCorpusType {
        __variant_detail___dtor_ec50d::<__traits_4550, __base_1_49a7>::__variant_detail___destroy_42a3b(
            &raw mut (*this).base.base.base.base,
        );
        __Cr___construct_at_T_in_place_index_t_0_ref_ElementOfImplCorpusTyp_92a97::<u8>(
            &raw mut (*this).base.base.base.base.base.__data,
            in_place_index_0,
            *__args,
        );
        (*this).base.base.base.base.base.__index = 0;
        &raw mut (*__access___base::__access___get_alt_T_488_db22b::<u8>(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_1_0f16(this: *mut Self, __args: *mut list_ff33) -> *mut list_ff33 {
        __variant_detail___dtor_ec50d::<__traits_4550, __base_1_49a7>::__variant_detail___destroy_42a3b(
            &raw mut (*this).base.base.base.base,
        );
        __Cr___construct_at_T_in_place_index_t_1_ref_list_ff33_ref_43_ed6f3::<u8>(
            &raw mut (*this).base.base.base.base.base.__data,
            in_place_index_1,
            __args,
        );
        (*this).base.base.base.base.base.__index = 1;
        &raw mut (*__access___base::__access___get_alt_T_488_3ca07::<u8>(this)).__value
    }

    #[inline]
    pub unsafe fn __variant_detail___emplace_2_list_tuple_i8_list_tuple_i8_ref_926_25796(
        this: *mut Self,
        __args: *mut list_tuple_i8,
    ) -> *mut list_tuple_i8 {
        __variant_detail___dtor_ec50d::<__traits_4550, __base_1_49a7>::__variant_detail___destroy_42a3b(
            &raw mut (*this).base.base.base.base,
        );
        __Cr___construct_at_T_in_place_index_t_2_ref_list_tuple_i8_ref_43_80c23::<u8>(
            &raw mut (*this).base.base.base.base.base.__data,
            in_place_index_2,
            __args,
        );
        (*this).base.base.base.base.base.__index = 2;
        &raw mut (*__access___base::__access___get_alt_T_488_d78e3::<u8>(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_3_vector_u8(this: *mut Self, __args: *mut vector_JsType) -> *mut vector_JsType {
        __variant_detail___dtor_ec50d::<__traits_4550, __base_1_49a7>::__variant_detail___destroy_42a3b(
            &raw mut (*this).base.base.base.base,
        );
        __Cr___construct_at_T_in_place_index_t_3_ref_T_43_97085::<u8>(
            &raw mut (*this).base.base.base.base.base.__data,
            in_place_index_3,
            __args,
        );
        (*this).base.base.base.base.base.__index = 3;
        &raw mut (*__access___base::__access___get_alt_T_488_911d9::<u8>(this)).__value
    }
}

impl __variant_detail___assignment_9978_c9978 {
    #[inline]
    pub unsafe fn __variant_detail_ctor___assignment_9978_ref_bab43(this: *mut Self, p1: *const Self) {
        __variant_detail___copy_constructor_f4995::<__traits_7b04, __base_1_9e50>::__variant_detail_ctor___copy_constructor_ba1f_ref_89ceb(this as *mut __variant_detail___copy_constructor_f4995<__traits_7b04, __base_1_9e50>, p1 as *const __variant_detail___copy_constructor_f4995<__traits_7b04, __base_1_9e50>);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___assignment_9978_ref_1b6f6(this: *mut Self, p1: *mut Self) {
        __variant_detail___copy_constructor_f4995::<__traits_7b04, __base_1_9e50>::__variant_detail_ctor___copy_constructor_ba1f_ref_41dae(this as *mut __variant_detail___copy_constructor_f4995<__traits_7b04, __base_1_9e50>, p1 as *mut __variant_detail___copy_constructor_f4995<__traits_7b04, __base_1_9e50>);
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_e9b56(this: *mut Self) {
        __variant_detail___copy_constructor_f4995::<__traits_7b04, __base_1_9e50>::__variant_detail_dtor_05706(
            this as *mut __variant_detail___copy_constructor_f4995<__traits_7b04, __base_1_9e50>,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail___emplace_0_ElementOfImplCorpusType_ElementOfImplCorpusType_ref_926_f400e(
        this: *mut Self,
        __args: *mut ElementOfImplCorpusType,
    ) -> *mut ElementOfImplCorpusType {
        __variant_detail___dtor_ec50d::<__traits_7b04, __base_1_9e50>::__variant_detail___destroy_162fc(
            &raw mut (*this).base.base.base.base,
        );
        __Cr___construct_at_T_in_place_index_t_0_ref_ElementOfImplCorpusTyp_92a97::<u16>(
            &raw mut (*this).base.base.base.base.base.__data,
            in_place_index_0,
            *__args,
        );
        (*this).base.base.base.base.base.__index = 0;
        &raw mut (*__access___base::__access___get_alt_T_488_db22b::<u16>(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_1_b050(this: *mut Self, __args: *mut list_ff33) -> *mut list_ff33 {
        __variant_detail___dtor_ec50d::<__traits_7b04, __base_1_9e50>::__variant_detail___destroy_162fc(
            &raw mut (*this).base.base.base.base,
        );
        __Cr___construct_at_T_in_place_index_t_1_ref_list_ff33_ref_43_ed6f3::<u16>(
            &raw mut (*this).base.base.base.base.base.__data,
            in_place_index_1,
            __args,
        );
        (*this).base.base.base.base.base.__index = 1;
        &raw mut (*__access___base::__access___get_alt_T_488_3ca07::<u16>(this)).__value
    }

    #[inline]
    pub unsafe fn __variant_detail___emplace_2_list_tuple_i8_list_tuple_i8_ref_926_0d62f(
        this: *mut Self,
        __args: *mut list_tuple_i8,
    ) -> *mut list_tuple_i8 {
        __variant_detail___dtor_ec50d::<__traits_7b04, __base_1_9e50>::__variant_detail___destroy_162fc(
            &raw mut (*this).base.base.base.base,
        );
        __Cr___construct_at_T_in_place_index_t_2_ref_list_tuple_i8_ref_43_80c23::<u16>(
            &raw mut (*this).base.base.base.base.base.__data,
            in_place_index_2,
            __args,
        );
        (*this).base.base.base.base.base.__index = 2;
        &raw mut (*__access___base::__access___get_alt_T_488_d78e3::<u16>(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_3_vector_u16(this: *mut Self, __args: *mut vector_u16) -> *mut vector_u16 {
        __variant_detail___dtor_ec50d::<__traits_7b04, __base_1_9e50>::__variant_detail___destroy_162fc(
            &raw mut (*this).base.base.base.base,
        );
        __Cr___construct_at_T_in_place_index_t_3_ref_T_43_97085::<u16>(
            &raw mut (*this).base.base.base.base.base.__data,
            in_place_index_3,
            __args,
        );
        (*this).base.base.base.base.base.__index = 3;
        &raw mut (*__access___base::__access___get_alt_T_488_911d9::<u16>(this)).__value
    }
}

impl __assignment_a117 {
    #[inline]
    pub unsafe fn __variant_detail_ctor___assignment_a117_ref_94a8c(this: *mut Self, p1: *const Self) {
        __variant_detail___copy_constructor_f4995::<__traits_monostate_25bd, __base_1_monostate_dce1>::__variant_detail_ctor___copy_constructor_0c73_ref_bbae5(this as *mut __variant_detail___copy_constructor_f4995<__traits_monostate_25bd, __base_1_monostate_dce1>, p1 as *const __variant_detail___copy_constructor_f4995<__traits_monostate_25bd, __base_1_monostate_dce1>);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___assignment_a117_ref_b2018(this: *mut Self, p1: *mut Self) {
        __variant_detail___copy_constructor_f4995::<__traits_monostate_25bd, __base_1_monostate_dce1>::__variant_detail_ctor___copy_constructor_0c73_ref_d1e61(this as *mut __variant_detail___copy_constructor_f4995<__traits_monostate_25bd, __base_1_monostate_dce1>, p1 as *mut __variant_detail___copy_constructor_f4995<__traits_monostate_25bd, __base_1_monostate_dce1>);
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_27e9f(p1: in_place_index_t<0>) -> Self {
        Self { base: __variant_detail___copy_constructor_f4995::<__traits_monostate_25bd, __base_1_monostate_dce1>::__variant_detail_new_in_place_index_t_0_b4d7c(p1), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_monostate_ref_d189a(
        p1: in_place_index_t<0>,
        p2: monostate,
    ) -> Self {
        Self { base: __variant_detail___copy_constructor_f4995::<__traits_monostate_25bd, __base_1_monostate_dce1>::new_in_place_index_t_0_monostate_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_vector_ASTNode_ref(p1: in_place_index_t<2>, p2: *mut vector_ASTNode) -> Self {
        Self { base: __variant_detail___copy_constructor_f4995::<__traits_monostate_25bd, __base_1_monostate_dce1>::new_in_place_index_t_2_vector_ASTNode_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_vector_Edge_ref(
        p1: in_place_index_t<1>,
        p2: *mut __Cr_vector_Edge_d92ad,
    ) -> Self {
        Self { base: __variant_detail___copy_constructor_f4995::<__traits_monostate_25bd, __base_1_monostate_dce1>::new_in_place_index_t_1_vector_Edge_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2_vector_ASTNode_ref(
        this: *mut Self,
        p1: in_place_index_t<2>,
        p2: *mut vector_ASTNode,
    ) {
        __variant_detail___copy_constructor_f4995::<__traits_monostate_25bd, __base_1_monostate_dce1>::ctor_in_place_index_t_2_vector_ASTNode_ref(this as *mut __variant_detail___copy_constructor_f4995<__traits_monostate_25bd, __base_1_monostate_dce1>, p1, p2);
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_f05fb(this: *mut Self) {
        __variant_detail___copy_constructor_f4995::<__traits_monostate_25bd, __base_1_monostate_dce1>::__variant_detail_dtor_f4829(this as *mut __variant_detail___copy_constructor_f4995<__traits_monostate_25bd, __base_1_monostate_dce1>);
    }

    #[inline]
    pub unsafe fn __emplace_0_monostate_ref(this: *mut Self, __args: *const monostate) -> *mut monostate {
        __variant_detail___dtor_ec50d::<__traits_monostate_25bd, __base_1_monostate_dce1>::__variant_detail___destroy_63b58(&raw mut (*this).base.base.base.base);
        __construct_at___union_1_0_monostate_959e_ptr(
            &raw mut (*this).base.base.base.base.base.__data,
            in_place_index_0,
            *__args,
        );
        (*this).base.base.base.base.base.__index = 0;
        &raw mut (*__access___base::__access___get_alt_T_488_2bf6f::<monostate, __Cr_vector_Edge_d92ad, vector_ASTNode>(
            this,
        ))
        .__value
    }

    #[inline]
    pub unsafe fn __emplace_0_monostate(this: *mut Self, __args: *mut monostate) -> *mut monostate {
        __variant_detail___dtor_ec50d::<__traits_monostate_25bd, __base_1_monostate_dce1>::__variant_detail___destroy_63b58(&raw mut (*this).base.base.base.base);
        __construct_at___union_1_0_monostate_959e_ptr(
            &raw mut (*this).base.base.base.base.base.__data,
            in_place_index_0,
            *__args,
        );
        (*this).base.base.base.base.base.__index = 0;
        &raw mut (*__access___base::__access___get_alt_T_488_2bf6f::<monostate, __Cr_vector_Edge_d92ad, vector_ASTNode>(
            this,
        ))
        .__value
    }

    #[inline]
    pub unsafe fn __emplace_0(this: *mut Self) -> *mut monostate {
        __variant_detail___dtor_ec50d::<__traits_monostate_25bd, __base_1_monostate_dce1>::__variant_detail___destroy_63b58(&raw mut (*this).base.base.base.base);
        __construct_at_2a87(&raw mut (*this).base.base.base.base.base.__data, in_place_index_0);
        (*this).base.base.base.base.base.__index = 0;
        &raw mut (*__access___base::__access___get_alt_T_488_2bf6f::<monostate, __Cr_vector_Edge_d92ad, vector_ASTNode>(
            this,
        ))
        .__value
    }

    #[inline]
    pub unsafe fn __emplace_1_vector_Edge_ref(
        this: *mut Self,
        __args: *mut __Cr_vector_Edge_d92ad,
    ) -> *mut __Cr_vector_Edge_d92ad {
        __variant_detail___dtor_ec50d::<__traits_monostate_25bd, __base_1_monostate_dce1>::__variant_detail___destroy_63b58(&raw mut (*this).base.base.base.base);
        __construct_at_f08a(&raw mut (*this).base.base.base.base.base.__data, in_place_index_1, __args);
        (*this).base.base.base.base.base.__index = 1;
        &raw mut (*__access___base::__access___get_alt_T_488_330ff::<monostate, __Cr_vector_Edge_d92ad, vector_ASTNode>(
            this,
        ))
        .__value
    }

    #[inline]
    pub unsafe fn __emplace_1_vector_Edge(
        this: *mut Self,
        __args: *mut __Cr_vector_Edge_d92ad,
    ) -> *mut __Cr_vector_Edge_d92ad {
        __variant_detail___dtor_ec50d::<__traits_monostate_25bd, __base_1_monostate_dce1>::__variant_detail___destroy_63b58(&raw mut (*this).base.base.base.base);
        __construct_at_0fc9(&raw mut (*this).base.base.base.base.base.__data, in_place_index_1, __args);
        (*this).base.base.base.base.base.__index = 1;
        &raw mut (*__access___base::__access___get_alt_T_488_330ff::<monostate, __Cr_vector_Edge_d92ad, vector_ASTNode>(
            this,
        ))
        .__value
    }

    #[inline]
    pub unsafe fn __emplace_2_initializer_list_ASTNode_ref(
        this: *mut Self,
        __args: *mut initializer_list<ASTNode>,
    ) -> *mut vector_ASTNode {
        __variant_detail___dtor_ec50d::<__traits_monostate_25bd, __base_1_monostate_dce1>::__variant_detail___destroy_63b58(&raw mut (*this).base.base.base.base);
        __construct_at_612d(&raw mut (*this).base.base.base.base.base.__data, in_place_index_2, *__args);
        (*this).base.base.base.base.base.__index = 2;
        &raw mut (*__access___base::__access___get_alt_T_488_b164b::<monostate, __Cr_vector_Edge_d92ad, vector_ASTNode>(
            this,
        ))
        .__value
    }

    #[inline]
    pub unsafe fn __emplace_2_vector_ASTNode(this: *mut Self, __args: *mut vector_ASTNode) -> *mut vector_ASTNode {
        __variant_detail___dtor_ec50d::<__traits_monostate_25bd, __base_1_monostate_dce1>::__variant_detail___destroy_63b58(&raw mut (*this).base.base.base.base);
        __construct_at_a9ef(&raw mut (*this).base.base.base.base.base.__data, in_place_index_2, __args);
        (*this).base.base.base.base.base.__index = 2;
        &raw mut (*__access___base::__access___get_alt_T_488_b164b::<monostate, __Cr_vector_Edge_d92ad, vector_ASTNode>(
            this,
        ))
        .__value
    }

    #[inline]
    pub unsafe fn __variant_detail___emplace_2_926_2b575(this: *mut Self) -> *mut vector_ASTNode {
        __variant_detail___dtor_ec50d::<__traits_monostate_25bd, __base_1_monostate_dce1>::__variant_detail___destroy_63b58(&raw mut (*this).base.base.base.base);
        __construct_at_18f0(&raw mut (*this).base.base.base.base.base.__data, in_place_index_2);
        (*this).base.base.base.base.base.__index = 2;
        &raw mut (*__access___base::__access___get_alt_T_488_b164b::<monostate, __Cr_vector_Edge_d92ad, vector_ASTNode>(
            this,
        ))
        .__value
    }

    #[inline]
    pub unsafe fn __assign_alt_0_monostate_monostate_ref(
        this: *mut Self,
        __a: *mut __alt<0, monostate>,
        __arg: *const monostate,
    ) {
        if __base_1_monostate_dce1::__variant_detail_index_const_c46d1(&raw const (*this).base.base.base.base.base) != 0
        {
            Self::__emplace_0_monostate_ref(this, __arg);
        }
    }

    #[inline]
    pub unsafe fn __assign_alt_0_monostate_monostate(
        this: *mut Self,
        __a: *mut __alt<0, monostate>,
        __arg: *mut monostate,
    ) {
        if __base_1_monostate_dce1::__variant_detail_index_const_c46d1(&raw const (*this).base.base.base.base.base) != 0
        {
            Self::__emplace_0_monostate(this, __arg);
        }
    }

    #[inline]
    pub unsafe fn __assign_alt_1_vector_Edge_vector_Edge_ref(
        this: *mut Self,
        __a: *mut __alt<1, __Cr_vector_Edge_d92ad>,
        __arg: *const __Cr_vector_Edge_d92ad,
    ) {
        if __base_1_monostate_dce1::__variant_detail_index_const_c46d1(&raw const (*this).base.base.base.base.base) == 1
        {
            __Cr_vector_Edge_d92ad::__Cr_op_assign_T_d372b(&raw mut (*__a).__value, __arg);
        } else {
            {
                rt::temp!(t_1, __Cr_vector_Edge_d92ad);
                __Cr_vector_Edge_d92ad::__Cr_ctor_T_b7b0f(t_1.p(), __arg);
                Self::__emplace_1_vector_Edge(this, t_1.live());
            }
        }
    }

    #[inline]
    pub unsafe fn __assign_alt_1_vector_Edge_vector_Edge(
        this: *mut Self,
        __a: *mut __alt<1, __Cr_vector_Edge_d92ad>,
        __arg: *mut __Cr_vector_Edge_d92ad,
    ) {
        if __base_1_monostate_dce1::__variant_detail_index_const_c46d1(&raw const (*this).base.base.base.base.base) == 1
        {
            __Cr_vector_Edge_d92ad::__Cr_op_assign_T_3184f(&raw mut (*__a).__value, __arg);
        } else {
            Self::__emplace_1_vector_Edge(this, __arg);
        }
    }

    #[inline]
    pub unsafe fn __assign_alt_2_vector_ASTNode_1a3d(
        this: *mut Self,
        __a: *mut __alt<2, vector_ASTNode>,
        __arg: *const vector_ASTNode,
    ) {
        if __base_1_monostate_dce1::__variant_detail_index_const_c46d1(&raw const (*this).base.base.base.base.base) == 2
        {
            vector_ASTNode::__Cr_op_assign_vector_ASTNode_ref_fe7b0(&raw mut (*__a).__value, __arg);
        } else {
            {
                rt::temp!(t_1, vector_ASTNode);
                vector_ASTNode::ctor_vector_ASTNode_ref(t_1.p(), __arg);
                Self::__emplace_2_vector_ASTNode(this, t_1.live());
            }
        }
    }

    #[inline]
    pub unsafe fn __assign_alt_2_vector_ASTNode_vector_ASTNode(
        this: *mut Self,
        __a: *mut __alt<2, vector_ASTNode>,
        __arg: *mut vector_ASTNode,
    ) {
        if __base_1_monostate_dce1::__variant_detail_index_const_c46d1(&raw const (*this).base.base.base.base.base) == 2
        {
            vector_ASTNode::__Cr_op_assign_vector_ASTNode_ref_87b92(&raw mut (*__a).__value, __arg);
        } else {
            Self::__emplace_2_vector_ASTNode(this, __arg);
        }
    }

    #[inline]
    pub unsafe fn __generic_assign_5ec1(this: *mut Self, __that: *const __copy_assignment_aea7) {
        if __base_1_monostate_dce1::__variant_detail_valueless_by_exception_const_c258d(
            &raw const (*this).base.base.base.base.base,
        ) && __base_1_monostate_dce1::__variant_detail_valueless_by_exception_const_c258d(
            &raw const (*__that).base.base.base.base.base.base.base,
        ) {
            // do nothing.
        } else if __base_1_monostate_dce1::__variant_detail_valueless_by_exception_const_c258d(
            &raw const (*__that).base.base.base.base.base.base.base,
        ) {
            __variant_detail___dtor_ec50d::<__traits_monostate_25bd, __base_1_monostate_dce1>::__variant_detail___destroy_63b58(&raw mut (*this).base.base.base.base);
        } else {
            __visitation___base::__visit_alt_at_Lambda_3b73(
                __base_1_monostate_dce1::__variant_detail_index_const_c46d1(
                    &raw const (*__that).base.base.base.base.base.base.base,
                ),
                &mut __assignment_a117___generic_assign_5ec1_Lambda { this_: this, _of: std::marker::PhantomData },
                this,
                __that,
            );
        }
    }

    #[inline]
    pub unsafe fn __generic_assign_d70a(this: *mut Self, __that: *mut __move_assignment_134b) {
        if __base_1_monostate_dce1::__variant_detail_valueless_by_exception_const_c258d(
            &raw const (*this).base.base.base.base.base,
        ) && __base_1_monostate_dce1::__variant_detail_valueless_by_exception_const_c258d(
            __that as *const __base_1_monostate_dce1,
        ) {
            // do nothing.
        } else if __base_1_monostate_dce1::__variant_detail_valueless_by_exception_const_c258d(
            __that as *const __base_1_monostate_dce1,
        ) {
            __variant_detail___dtor_ec50d::<__traits_monostate_25bd, __base_1_monostate_dce1>::__variant_detail___destroy_63b58(&raw mut (*this).base.base.base.base);
        } else {
            __visitation___base::__visit_alt_at_Lambda_f8dd(
                __base_1_monostate_dce1::__variant_detail_index_const_c46d1(__that as *const __base_1_monostate_dce1),
                &mut __assignment_a117___generic_assign_d70a_Lambda { this_: this, _of: std::marker::PhantomData },
                this,
                __that,
            );
        }
    }
}

impl __assignment_09bf {
    #[inline]
    pub unsafe fn __variant_detail_ctor___assignment_09bf_ref_975a0(this: *mut Self, p1: *const Self) {
        __variant_detail___copy_constructor_f4995::<__traits_monostate_usize_26d2, __base_1_monostate_a896>::__variant_detail_ctor___copy_constructor_54cc_ref_01c5a(this as *mut __variant_detail___copy_constructor_f4995<__traits_monostate_usize_26d2, __base_1_monostate_a896>, p1 as *const __variant_detail___copy_constructor_f4995<__traits_monostate_usize_26d2, __base_1_monostate_a896>);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___assignment_09bf_ref_0af92(this: *mut Self, p1: *mut Self) {
        __variant_detail___copy_constructor_f4995::<__traits_monostate_usize_26d2, __base_1_monostate_a896>::__variant_detail_ctor___copy_constructor_54cc_ref_bcc5e(this as *mut __variant_detail___copy_constructor_f4995<__traits_monostate_usize_26d2, __base_1_monostate_a896>, p1 as *mut __variant_detail___copy_constructor_f4995<__traits_monostate_usize_26d2, __base_1_monostate_a896>);
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_2c634(p1: in_place_index_t<0>) -> Self {
        Self { base: __variant_detail___copy_constructor_f4995::<__traits_monostate_usize_26d2, __base_1_monostate_a896>::__variant_detail_new_in_place_index_t_0_e6390(p1), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_f64_ref(p1: in_place_index_t<2>, p2: f64) -> Self {
        Self { base: __variant_detail___copy_constructor_f4995::<__traits_monostate_usize_26d2, __base_1_monostate_a896>::new_in_place_index_t_2_f64_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_usize_ref(p1: in_place_index_t<1>, p2: usize) -> Self {
        Self { base: __variant_detail___copy_constructor_f4995::<__traits_monostate_usize_26d2, __base_1_monostate_a896>::new_in_place_index_t_1_usize_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_in_place_index_t_3_string_ref_4e934(
        this: *mut Self,
        p1: in_place_index_t<3>,
        p2: *const basic_string<i8>,
    ) {
        __variant_detail___copy_constructor_f4995::<__traits_monostate_usize_26d2, __base_1_monostate_a896>::__variant_detail_ctor_in_place_index_t_3_string_ref_5d054(this as *mut __variant_detail___copy_constructor_f4995<__traits_monostate_usize_26d2, __base_1_monostate_a896>, p1, p2);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_in_place_index_t_3_string_ref_3f7a7(
        this: *mut Self,
        p1: in_place_index_t<3>,
        p2: *mut basic_string<i8>,
    ) {
        __variant_detail___copy_constructor_f4995::<__traits_monostate_usize_26d2, __base_1_monostate_a896>::__variant_detail_ctor_in_place_index_t_3_string_ref_44a17(this as *mut __variant_detail___copy_constructor_f4995<__traits_monostate_usize_26d2, __base_1_monostate_a896>, p1, p2);
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_3b1db(this: *mut Self) {
        __variant_detail___copy_constructor_f4995::<__traits_monostate_usize_26d2, __base_1_monostate_a896>::__variant_detail_dtor_3c909(this as *mut __variant_detail___copy_constructor_f4995<__traits_monostate_usize_26d2, __base_1_monostate_a896>);
    }

    #[inline]
    pub unsafe fn __emplace_1(this: *mut Self) -> *mut usize {
        __variant_detail___dtor_ec50d::<__traits_monostate_usize_26d2, __base_1_monostate_a896>::__variant_detail___destroy_32f72(&raw mut (*this).base.base.base.base);
        __construct_at_0144(&raw mut (*this).base.base.base.base.base.__data, in_place_index_1);
        (*this).base.base.base.base.base.__index = 1;
        &raw mut (*__access___base::__get_alt_1_6ad5(this)).__value
    }

    #[inline]
    pub unsafe fn __variant_detail___emplace_2_926_d515d(this: *mut Self) -> *mut f64 {
        __variant_detail___dtor_ec50d::<__traits_monostate_usize_26d2, __base_1_monostate_a896>::__variant_detail___destroy_32f72(&raw mut (*this).base.base.base.base);
        __construct_at_b8f0(&raw mut (*this).base.base.base.base.base.__data, in_place_index_2);
        (*this).base.base.base.base.base.__index = 2;
        &raw mut (*__access___base::__get_alt_2_c2bf(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_3(this: *mut Self) -> *mut basic_string<i8> {
        __variant_detail___dtor_ec50d::<__traits_monostate_usize_26d2, __base_1_monostate_a896>::__variant_detail___destroy_32f72(&raw mut (*this).base.base.base.base);
        __construct_at_c01d(&raw mut (*this).base.base.base.base.base.__data, in_place_index_3);
        (*this).base.base.base.base.base.__index = 3;
        &raw mut (*__access___base::__get_alt_3_a98f(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_4(this: *mut Self) -> *mut vector_IRObject {
        __variant_detail___dtor_ec50d::<__traits_monostate_usize_26d2, __base_1_monostate_a896>::__variant_detail___destroy_32f72(&raw mut (*this).base.base.base.base);
        __construct_at_3b8e(&raw mut (*this).base.base.base.base.base.__data, in_place_index_4);
        (*this).base.base.base.base.base.__index = 4;
        &raw mut (*__access___base::__get_alt_4_5548(this)).__value
    }
}

impl __assignment_4ba6 {
    #[inline]
    pub unsafe fn __variant_detail_ctor___assignment_4ba6_ref_64a23(this: *mut Self, p1: *const Self) {
        __variant_detail___copy_constructor_f4995::<__traits_e027, __base_1_2ded>::__variant_detail_ctor___copy_constructor_6182_ref_bc1a8(this as *mut __variant_detail___copy_constructor_f4995<__traits_e027, __base_1_2ded>, p1 as *const __variant_detail___copy_constructor_f4995<__traits_e027, __base_1_2ded>);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___assignment_4ba6_ref_44d66(this: *mut Self, p1: *mut Self) {
        __variant_detail___copy_constructor_f4995::<__traits_e027, __base_1_2ded>::__variant_detail_ctor___copy_constructor_6182_ref_44349(this as *mut __variant_detail___copy_constructor_f4995<__traits_e027, __base_1_2ded>, p1 as *mut __variant_detail___copy_constructor_f4995<__traits_e027, __base_1_2ded>);
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_tuple_07ea_ref(
        p1: in_place_index_t<2>,
        p2: *mut __Cr_tuple_39ed7<tuple_f893>,
    ) -> Self {
        Self { base: __variant_detail___copy_constructor_f4995::<__traits_e027, __base_1_2ded>::new_in_place_index_t_2_tuple_07ea_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_0_tuple_4b37_ref(
        this: *mut Self,
        p1: in_place_index_t<0>,
        p2: *mut tuple_4b37,
    ) {
        __variant_detail___copy_constructor_f4995::<__traits_e027, __base_1_2ded>::ctor_in_place_index_t_0_tuple_4b37_ref(this as *mut __variant_detail___copy_constructor_f4995<__traits_e027, __base_1_2ded>, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1_tuple_a178_ref(
        this: *mut Self,
        p1: in_place_index_t<1>,
        p2: *mut __Cr_tuple_39ed7<list_c801>,
    ) {
        __variant_detail___copy_constructor_f4995::<__traits_e027, __base_1_2ded>::ctor_in_place_index_t_1_tuple_a178_ref(this as *mut __variant_detail___copy_constructor_f4995<__traits_e027, __base_1_2ded>, p1, p2);
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_d5cfd(this: *mut Self) {
        __variant_detail___copy_constructor_f4995::<__traits_e027, __base_1_2ded>::__variant_detail_dtor_d8e5c(
            this as *mut __variant_detail___copy_constructor_f4995<__traits_e027, __base_1_2ded>,
        );
    }
}

impl __assignment_60f8 {
    #[inline]
    pub unsafe fn __variant_detail_ctor___assignment_60f8_ref_e20c7(this: *mut Self, p1: *const Self) {
        __copy_constructor_822d::__variant_detail_ctor___copy_constructor_822d_ref_342d4(
            this as *mut __copy_constructor_822d,
            p1 as *const __copy_constructor_822d,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___assignment_60f8_ref_f9366(this: *mut Self, p1: *mut Self) {
        __copy_constructor_822d::__variant_detail_ctor___copy_constructor_822d_ref_fc864(
            this as *mut __copy_constructor_822d,
            p1 as *mut __copy_constructor_822d,
        );
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_0_tuple_7018_ref(
        this: *mut Self,
        p1: in_place_index_t<0>,
        p2: *mut tuple_7018,
    ) {
        __copy_constructor_822d::ctor_in_place_index_t_0_tuple_7018_ref(this as *mut __copy_constructor_822d, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1_tuple_7018_ref(
        this: *mut Self,
        p1: in_place_index_t<1>,
        p2: *mut tuple_7018,
    ) {
        __copy_constructor_822d::ctor_in_place_index_t_1_tuple_7018_ref(this as *mut __copy_constructor_822d, p1, p2);
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_335bc(this: *mut Self) {
        __copy_constructor_822d::__variant_detail_dtor_4e945(this as *mut __copy_constructor_822d);
    }

    #[inline]
    pub unsafe fn __emplace_0_dd47(this: *mut Self, __args: *mut tuple_7018) -> *mut tuple_7018 {
        __dtor_7f1e::__variant_detail___destroy_0a83a(&raw mut (*this).base.base.base.base);
        __construct_at_45ef(&raw mut (*this).base.base.base.base.base.__data, in_place_index_0, __args);
        (*this).base.base.base.base.base.__index = 0;
        &raw mut (*__access___base::__get_alt_0_5ff8(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_1_e5b4(this: *mut Self, __args: *mut tuple_7018) -> *mut tuple_7018 {
        __dtor_7f1e::__variant_detail___destroy_0a83a(&raw mut (*this).base.base.base.base);
        __construct_at_e0c2(&raw mut (*this).base.base.base.base.base.__data, in_place_index_1, __args);
        (*this).base.base.base.base.base.__index = 1;
        &raw mut (*__access___base::__get_alt_1_6717(this)).__value
    }
}

impl __assignment_5254 {
    #[inline]
    pub unsafe fn __variant_detail_ctor___assignment_5254_ref_b019d(this: *mut Self, p1: *const Self) {
        __variant_detail___copy_constructor_f4995::<__traits_FunctionType_17e1, __base_1_FunctionType_a40a>::__variant_detail_ctor___copy_constructor_bb85_ref_aab4a(this as *mut __variant_detail___copy_constructor_f4995<__traits_FunctionType_17e1, __base_1_FunctionType_a40a>, p1 as *const __variant_detail___copy_constructor_f4995<__traits_FunctionType_17e1, __base_1_FunctionType_a40a>);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___assignment_5254_ref_afe4f(this: *mut Self, p1: *mut Self) {
        __variant_detail___copy_constructor_f4995::<__traits_FunctionType_17e1, __base_1_FunctionType_a40a>::__variant_detail_ctor___copy_constructor_bb85_ref_de5c9(this as *mut __variant_detail___copy_constructor_f4995<__traits_FunctionType_17e1, __base_1_FunctionType_a40a>, p1 as *mut __variant_detail___copy_constructor_f4995<__traits_FunctionType_17e1, __base_1_FunctionType_a40a>);
    }

    #[inline]
    pub unsafe fn new_FunctionType_ref(p1: in_place_index_t<0>, p2: *mut FunctionType) -> Self {
        Self { base: __variant_detail___copy_constructor_f4995::<__traits_FunctionType_17e1, __base_1_FunctionType_a40a>::new_in_place_index_t_0_FunctionType_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_ArrayType_ref(p1: in_place_index_t<2>, p2: *mut ArrayType) -> Self {
        Self { base: __variant_detail___copy_constructor_f4995::<__traits_FunctionType_17e1, __base_1_FunctionType_a40a>::new_in_place_index_t_2_ArrayType_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_StructType_ref(p1: in_place_index_t<1>, p2: *mut StructType) -> Self {
        Self { base: __variant_detail___copy_constructor_f4995::<__traits_FunctionType_17e1, __base_1_FunctionType_a40a>::new_in_place_index_t_1_StructType_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_859b4(this: *mut Self) {
        __variant_detail___copy_constructor_f4995::<__traits_FunctionType_17e1, __base_1_FunctionType_a40a>::__variant_detail_dtor_1af37(this as *mut __variant_detail___copy_constructor_f4995<__traits_FunctionType_17e1, __base_1_FunctionType_a40a>);
    }

    #[inline]
    pub unsafe fn __emplace_0_FunctionType(this: *mut Self, __args: *mut FunctionType) -> *mut FunctionType {
        __variant_detail___dtor_ec50d::<__traits_FunctionType_17e1, __base_1_FunctionType_a40a>::__variant_detail___destroy_9a957(&raw mut (*this).base.base.base.base);
        __construct_at_de23(&raw mut (*this).base.base.base.base.base.__data, in_place_index_0, __args);
        (*this).base.base.base.base.base.__index = 0;
        &raw mut (*__access___base::__get_alt_0_7ef9(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_1_StructType(this: *mut Self, __args: *mut StructType) -> *mut StructType {
        __variant_detail___dtor_ec50d::<__traits_FunctionType_17e1, __base_1_FunctionType_a40a>::__variant_detail___destroy_9a957(&raw mut (*this).base.base.base.base);
        __construct_at_8122(&raw mut (*this).base.base.base.base.base.__data, in_place_index_1, __args);
        (*this).base.base.base.base.base.__index = 1;
        &raw mut (*__access___base::__get_alt_1_058f(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_2_ArrayType(this: *mut Self, __args: *mut ArrayType) -> *mut ArrayType {
        __variant_detail___dtor_ec50d::<__traits_FunctionType_17e1, __base_1_FunctionType_a40a>::__variant_detail___destroy_9a957(&raw mut (*this).base.base.base.base);
        __construct_at_649d(&raw mut (*this).base.base.base.base.base.__data, in_place_index_2, __args);
        (*this).base.base.base.base.base.__index = 2;
        &raw mut (*__access___base::__get_alt_2_e9bb(this)).__value
    }

    #[inline]
    pub unsafe fn __assign_alt_0_FunctionType_FunctionType(
        this: *mut Self,
        __a: *mut __alt<0, FunctionType>,
        __arg: *mut FunctionType,
    ) {
        if __base_1_FunctionType_a40a::__variant_detail_index_const_c46d1(&raw const (*this).base.base.base.base.base)
            == 0
        {
            FunctionType::op_assign(&raw mut (*__a).__value, __arg);
        } else {
            Self::__emplace_0_FunctionType(this, __arg);
        }
    }

    #[inline]
    pub unsafe fn __assign_alt_1_StructType_StructType(
        this: *mut Self,
        __a: *mut __alt<1, StructType>,
        __arg: *mut StructType,
    ) {
        if __base_1_FunctionType_a40a::__variant_detail_index_const_c46d1(&raw const (*this).base.base.base.base.base)
            == 1
        {
            StructType::op_assign(&raw mut (*__a).__value, __arg);
        } else {
            Self::__emplace_1_StructType(this, __arg);
        }
    }

    #[inline]
    pub unsafe fn __assign_alt_2_ArrayType_ArrayType(
        this: *mut Self,
        __a: *mut __alt<2, ArrayType>,
        __arg: *mut ArrayType,
    ) {
        if __base_1_FunctionType_a40a::__variant_detail_index_const_c46d1(&raw const (*this).base.base.base.base.base)
            == 2
        {
            (*__a).__value = *__arg;
        } else {
            Self::__emplace_2_ArrayType(this, __arg);
        }
    }

    #[inline]
    pub unsafe fn __generic_assign_dbd6(this: *mut Self, __that: *mut __move_assignment_59b4) {
        if __base_1_FunctionType_a40a::__variant_detail_valueless_by_exception_const_c258d(
            &raw const (*this).base.base.base.base.base,
        ) && __base_1_FunctionType_a40a::__variant_detail_valueless_by_exception_const_c258d(
            __that as *const __base_1_FunctionType_a40a,
        ) {
            // do nothing.
        } else if __base_1_FunctionType_a40a::__variant_detail_valueless_by_exception_const_c258d(
            __that as *const __base_1_FunctionType_a40a,
        ) {
            __variant_detail___dtor_ec50d::<__traits_FunctionType_17e1, __base_1_FunctionType_a40a>::__variant_detail___destroy_9a957(&raw mut (*this).base.base.base.base);
        } else {
            __visitation___base::__visit_alt_at_Lambda_2ac7(
                __base_1_FunctionType_a40a::__variant_detail_index_const_c46d1(
                    __that as *const __base_1_FunctionType_a40a,
                ),
                &mut __assignment_5254___generic_assign_dbd6_Lambda { this_: this, _of: std::marker::PhantomData },
                this,
                __that,
            );
        }
    }
}

impl __assignment_93cb {
    #[inline]
    pub unsafe fn __emplace_0_b8dd(
        this: *mut Self,
        __args: *mut __Cr_tuple_39ed7<variant_09ab>,
    ) -> *mut __Cr_tuple_39ed7<variant_09ab> {
        __variant_detail___dtor_c42bd::<__traits_4b88, __base_0_668b>::__variant_detail___destroy_455b3(
            &raw mut (*this).base.base.base.base,
        );
        __construct_at_d56f(&raw mut (*this).base.base.base.base.base.__data, in_place_index_0, __args);
        (*this).base.base.base.base.base.__index = 0;
        &raw mut (*__access___base::__access___get_alt_T_488_226b9::<
            __Cr_tuple_39ed7<variant_09ab>,
            __Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>,
        >(this))
        .__value
    }
}

impl __assignment_a117___generic_assign_5ec1_Lambda {
    #[inline]
    pub unsafe fn call_1033(
        this: *const Self,
        __this_alt: *mut __alt<0, monostate>,
        __that_alt: *const __alt<0, monostate>,
    ) {
        __assignment_a117::__assign_alt_0_monostate_monostate_ref(
            (*this).this_,
            __this_alt,
            &raw const (*__that_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call_83f6(
        this: *const Self,
        __this_alt: *mut __alt<1, __Cr_vector_Edge_d92ad>,
        __that_alt: *const __alt<1, __Cr_vector_Edge_d92ad>,
    ) {
        __assignment_a117::__assign_alt_1_vector_Edge_vector_Edge_ref(
            (*this).this_,
            __this_alt,
            &raw const (*__that_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call_e134(
        this: *const Self,
        __this_alt: *mut __alt<2, vector_ASTNode>,
        __that_alt: *const __alt<2, vector_ASTNode>,
    ) {
        __assignment_a117::__assign_alt_2_vector_ASTNode_1a3d(
            (*this).this_,
            __this_alt,
            &raw const (*__that_alt).__value,
        );
    }
}

impl __assignment_a117___generic_assign_d70a_Lambda {
    #[inline]
    pub unsafe fn call_7236(
        this: *const Self,
        __this_alt: *mut __alt<0, monostate>,
        __that_alt: *mut __alt<0, monostate>,
    ) {
        __assignment_a117::__assign_alt_0_monostate_monostate(
            (*this).this_,
            __this_alt,
            &raw mut (*__that_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call_ac26(
        this: *const Self,
        __this_alt: *mut __alt<1, __Cr_vector_Edge_d92ad>,
        __that_alt: *mut __alt<1, __Cr_vector_Edge_d92ad>,
    ) {
        __assignment_a117::__assign_alt_1_vector_Edge_vector_Edge(
            (*this).this_,
            __this_alt,
            &raw mut (*__that_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call_b793(
        this: *const Self,
        __this_alt: *mut __alt<2, vector_ASTNode>,
        __that_alt: *mut __alt<2, vector_ASTNode>,
    ) {
        __assignment_a117::__assign_alt_2_vector_ASTNode_vector_ASTNode(
            (*this).this_,
            __this_alt,
            &raw mut (*__that_alt).__value,
        );
    }
}

impl __assignment_5254___generic_assign_dbd6_Lambda {
    #[inline]
    pub unsafe fn call_5b07(
        this: *const Self,
        __this_alt: *mut __alt<0, FunctionType>,
        __that_alt: *mut __alt<0, FunctionType>,
    ) {
        __assignment_5254::__assign_alt_0_FunctionType_FunctionType(
            (*this).this_,
            __this_alt,
            &raw mut (*__that_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call_d86c(
        this: *const Self,
        __this_alt: *mut __alt<1, StructType>,
        __that_alt: *mut __alt<1, StructType>,
    ) {
        __assignment_5254::__assign_alt_1_StructType_StructType(
            (*this).this_,
            __this_alt,
            &raw mut (*__that_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call_1d58(
        this: *const Self,
        __this_alt: *mut __alt<2, ArrayType>,
        __that_alt: *mut __alt<2, ArrayType>,
    ) {
        __assignment_5254::__assign_alt_2_ArrayType_ArrayType(
            (*this).this_,
            __this_alt,
            &raw mut (*__that_alt).__value,
        );
    }
}

impl __move_assignment_81cc {
    #[inline]
    pub unsafe fn new_in_place_index_t_1_ElementOfImplCorpusType_ref(
        p1: in_place_index_t<1>,
        p2: ElementOfImplCorpusType,
    ) -> Self {
        Self {
            base: __assignment_7f76::new_in_place_index_t_1_ElementOfImplCorpusType_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __move_assignment_f1d8 {
    #[inline]
    pub unsafe fn new_in_place_index_t_3_CopyableAny_ref(p1: in_place_index_t<3>, p2: *mut CopyableAny) -> Self {
        Self { base: __assignment_4429::new_in_place_index_t_3_CopyableAny_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_CopyableAny_ref_92dff(
        p1: in_place_index_t<0>,
        p2: *mut CopyableAny,
    ) -> Self {
        Self {
            base: __assignment_4429::__variant_detail_new_in_place_index_t_0_CopyableAny_ref_48d8f(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_CopyableAny_ref(p1: in_place_index_t<2>, p2: *mut CopyableAny) -> Self {
        Self { base: __assignment_4429::new_in_place_index_t_2_CopyableAny_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_CopyableAny_ref(p1: in_place_index_t<1>, p2: *mut CopyableAny) -> Self {
        Self { base: __assignment_4429::new_in_place_index_t_1_CopyableAny_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___move_assignment_f1d8_ref_88150(this: *mut Self, p1: *const Self) {
        __assignment_4429::__variant_detail_ctor___assignment_4429_ref_4451e(
            this as *mut __assignment_4429,
            p1 as *const __assignment_4429,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___move_assignment_f1d8_ref_23f31(this: *mut Self, p1: *mut Self) {
        __assignment_4429::__variant_detail_ctor___assignment_4429_ref_53227(
            this as *mut __assignment_4429,
            p1 as *mut __assignment_4429,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_5c2aa(this: *mut Self) {
        __assignment_4429::__variant_detail_dtor_28734(this as *mut __assignment_4429);
    }
}

impl __move_assignment_1325 {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_CopyableAny_ref_7aeed(
        p1: in_place_index_t<0>,
        p2: *mut CopyableAny,
    ) -> Self {
        Self {
            base: __assignment_0557::__variant_detail_new_in_place_index_t_0_CopyableAny_ref_0f301(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2_tuple_list_tuple_string_Copy(
        this: *mut Self,
        p1: in_place_index_t<2>,
        p2: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    ) {
        __assignment_0557::ctor_in_place_index_t_2_tuple_list_tuple_string_Copy(this as *mut __assignment_0557, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1_tuple_list_CopyableAny_ref(
        this: *mut Self,
        p1: in_place_index_t<1>,
        p2: *mut __Cr_tuple_39ed7<list_CopyableAny>,
    ) {
        __assignment_0557::ctor_in_place_index_t_1_tuple_list_CopyableAny_ref(this as *mut __assignment_0557, p1, p2);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___move_assignment_1325_ref_779fc(this: *mut Self, p1: *const Self) {
        __assignment_0557::__variant_detail_ctor___assignment_0557_ref_7b3d3(
            this as *mut __assignment_0557,
            p1 as *const __assignment_0557,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___move_assignment_1325_ref_1cc40(this: *mut Self, p1: *mut Self) {
        __assignment_0557::__variant_detail_ctor___assignment_0557_ref_179e1(
            this as *mut __assignment_0557,
            p1 as *mut __assignment_0557,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_20b21(this: *mut Self) {
        __assignment_0557::__variant_detail_dtor_a9f83(this as *mut __assignment_0557);
    }
}

impl __move_assignment_6aa1 {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_ElementOfImplCorpusType_ref_a2bb2(
        p1: in_place_index_t<0>,
        p2: ElementOfImplCorpusType,
    ) -> Self {
        Self {
            base: __assignment_7871::__variant_detail_new_in_place_index_t_0_T_8e707(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_tuple_cefd_ref(p1: in_place_index_t<2>, p2: *mut tuple_cefd) -> Self {
        Self { base: __assignment_7871::new_in_place_index_t_2_tuple_cefd_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_ElementOfImplCorpusType_ref(
        p1: in_place_index_t<1>,
        p2: ElementOfImplCorpusType,
    ) -> Self {
        Self {
            base: __assignment_7871::__variant_detail_new_in_place_index_t_1_T_bd399(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __move_assignment_7272 {
    #[inline]
    pub unsafe fn __variant_detail_ctor___move_assignment_7272_ref_607f2(this: *mut Self, p1: *const Self) {
        __assignment_fcfa::__variant_detail_ctor___assignment_fcfa_ref_52fd9(
            this as *mut __assignment_fcfa,
            p1 as *const __assignment_fcfa,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___move_assignment_7272_ref_33024(this: *mut Self, p1: *mut Self) {
        __assignment_fcfa::__variant_detail_ctor___assignment_fcfa_ref_dbb6e(
            this as *mut __assignment_fcfa,
            p1 as *mut __assignment_fcfa,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_9298d(this: *mut Self) {
        __assignment_fcfa::__variant_detail_dtor_5926d(this as *mut __assignment_fcfa);
    }
}

impl __move_assignment_601e {
    #[inline]
    pub unsafe fn __variant_detail_ctor___move_assignment_601e_ref_9fdc9(this: *mut Self, p1: *const Self) {
        __variant_detail___assignment_9978_c9978::__variant_detail_ctor___assignment_9978_ref_bab43(
            this as *mut __variant_detail___assignment_9978_c9978,
            p1 as *const __variant_detail___assignment_9978_c9978,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___move_assignment_601e_ref_36c01(this: *mut Self, p1: *mut Self) {
        __variant_detail___assignment_9978_c9978::__variant_detail_ctor___assignment_9978_ref_1b6f6(
            this as *mut __variant_detail___assignment_9978_c9978,
            p1 as *mut __variant_detail___assignment_9978_c9978,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_9ca66(this: *mut Self) {
        __variant_detail___assignment_9978_c9978::__variant_detail_dtor_e9b56(
            this as *mut __variant_detail___assignment_9978_c9978,
        );
    }
}

impl __move_assignment_134b {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_44280(p1: in_place_index_t<0>) -> Self {
        Self {
            base: __assignment_a117::__variant_detail_new_in_place_index_t_0_27e9f(p1),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_monostate_ref(p1: in_place_index_t<0>, p2: monostate) -> Self {
        Self {
            base: __assignment_a117::__variant_detail_new_in_place_index_t_0_monostate_ref_d189a(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_vector_ASTNode_ref(p1: in_place_index_t<2>, p2: *mut vector_ASTNode) -> Self {
        Self {
            base: __assignment_a117::new_in_place_index_t_2_vector_ASTNode_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_vector_Edge_ref(
        p1: in_place_index_t<1>,
        p2: *mut __Cr_vector_Edge_d92ad,
    ) -> Self {
        Self { base: __assignment_a117::new_in_place_index_t_1_vector_Edge_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2_vector_ASTNode_ref(
        this: *mut Self,
        p1: in_place_index_t<2>,
        p2: *mut vector_ASTNode,
    ) {
        __assignment_a117::ctor_in_place_index_t_2_vector_ASTNode_ref(this as *mut __assignment_a117, p1, p2);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___move_assignment_134b_ref_c076f(this: *mut Self, p1: *const Self) {
        __assignment_a117::__variant_detail_ctor___assignment_a117_ref_94a8c(
            this as *mut __assignment_a117,
            p1 as *const __assignment_a117,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___move_assignment_134b_ref_cf97b(this: *mut Self, p1: *mut Self) {
        __assignment_a117::__variant_detail_ctor___assignment_a117_ref_b2018(
            this as *mut __assignment_a117,
            p1 as *mut __assignment_a117,
        );
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __that: *mut Self) -> *mut Self {
        __assignment_a117::__generic_assign_d70a(this as *mut __assignment_a117, __that);
        this
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_62e44(this: *mut Self) {
        __assignment_a117::__variant_detail_dtor_f05fb(this as *mut __assignment_a117);
    }
}

impl __move_assignment_bfff {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_72f06(p1: in_place_index_t<0>) -> Self {
        Self {
            base: __assignment_09bf::__variant_detail_new_in_place_index_t_0_2c634(p1),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_f64_ref(p1: in_place_index_t<2>, p2: f64) -> Self {
        Self { base: __assignment_09bf::new_in_place_index_t_2_f64_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_usize_ref(p1: in_place_index_t<1>, p2: usize) -> Self {
        Self { base: __assignment_09bf::new_in_place_index_t_1_usize_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_in_place_index_t_3_string_ref_239e1(
        this: *mut Self,
        p1: in_place_index_t<3>,
        p2: *const basic_string<i8>,
    ) {
        __assignment_09bf::__variant_detail_ctor_in_place_index_t_3_string_ref_4e934(
            this as *mut __assignment_09bf,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_in_place_index_t_3_string_ref_8aeb9(
        this: *mut Self,
        p1: in_place_index_t<3>,
        p2: *mut basic_string<i8>,
    ) {
        __assignment_09bf::__variant_detail_ctor_in_place_index_t_3_string_ref_3f7a7(
            this as *mut __assignment_09bf,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___move_assignment_bfff_ref_98b14(this: *mut Self, p1: *const Self) {
        __assignment_09bf::__variant_detail_ctor___assignment_09bf_ref_975a0(
            this as *mut __assignment_09bf,
            p1 as *const __assignment_09bf,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___move_assignment_bfff_ref_5391e(this: *mut Self, p1: *mut Self) {
        __assignment_09bf::__variant_detail_ctor___assignment_09bf_ref_0af92(
            this as *mut __assignment_09bf,
            p1 as *mut __assignment_09bf,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_69a48(this: *mut Self) {
        __assignment_09bf::__variant_detail_dtor_3b1db(this as *mut __assignment_09bf);
    }
}

impl __move_assignment_17a5 {
    #[inline]
    pub unsafe fn new_tuple_ElementOfImplCorpusType_ref(p1: in_place_index_t<0>, p2: __Cr_tuple_39ed7<usize>) -> Self {
        Self {
            base: __assignment_8063::__variant_detail_new_in_place_index_t_0_T_bd667(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_tuple_7caf_ref(p1: in_place_index_t<1>, p2: *mut tuple_7caf) -> Self {
        Self {
            base: __assignment_8063::__variant_detail_new_in_place_index_t_1_T_3a1bf(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __move_assignment_fd60 {
    #[inline]
    pub unsafe fn new_in_place_index_t_2_tuple_07ea_ref(
        p1: in_place_index_t<2>,
        p2: *mut __Cr_tuple_39ed7<tuple_f893>,
    ) -> Self {
        Self { base: __assignment_4ba6::new_in_place_index_t_2_tuple_07ea_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_0_tuple_4b37_ref(
        this: *mut Self,
        p1: in_place_index_t<0>,
        p2: *mut tuple_4b37,
    ) {
        __assignment_4ba6::ctor_in_place_index_t_0_tuple_4b37_ref(this as *mut __assignment_4ba6, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1_tuple_a178_ref(
        this: *mut Self,
        p1: in_place_index_t<1>,
        p2: *mut __Cr_tuple_39ed7<list_c801>,
    ) {
        __assignment_4ba6::ctor_in_place_index_t_1_tuple_a178_ref(this as *mut __assignment_4ba6, p1, p2);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___move_assignment_fd60_ref_b520c(this: *mut Self, p1: *const Self) {
        __assignment_4ba6::__variant_detail_ctor___assignment_4ba6_ref_64a23(
            this as *mut __assignment_4ba6,
            p1 as *const __assignment_4ba6,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___move_assignment_fd60_ref_62b37(this: *mut Self, p1: *mut Self) {
        __assignment_4ba6::__variant_detail_ctor___assignment_4ba6_ref_44d66(
            this as *mut __assignment_4ba6,
            p1 as *mut __assignment_4ba6,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_d002c(this: *mut Self) {
        __assignment_4ba6::__variant_detail_dtor_d5cfd(this as *mut __assignment_4ba6);
    }
}

impl __move_assignment_fa7f {
    #[inline]
    pub unsafe fn ctor_in_place_index_t_0_tuple_7018_ref(
        this: *mut Self,
        p1: in_place_index_t<0>,
        p2: *mut tuple_7018,
    ) {
        __assignment_60f8::ctor_in_place_index_t_0_tuple_7018_ref(this as *mut __assignment_60f8, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1_tuple_7018_ref(
        this: *mut Self,
        p1: in_place_index_t<1>,
        p2: *mut tuple_7018,
    ) {
        __assignment_60f8::ctor_in_place_index_t_1_tuple_7018_ref(this as *mut __assignment_60f8, p1, p2);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___move_assignment_fa7f_ref_e30b4(this: *mut Self, p1: *const Self) {
        __assignment_60f8::__variant_detail_ctor___assignment_60f8_ref_e20c7(
            this as *mut __assignment_60f8,
            p1 as *const __assignment_60f8,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___move_assignment_fa7f_ref_f0562(this: *mut Self, p1: *mut Self) {
        __assignment_60f8::__variant_detail_ctor___assignment_60f8_ref_f9366(
            this as *mut __assignment_60f8,
            p1 as *mut __assignment_60f8,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_3e30c(this: *mut Self) {
        __assignment_60f8::__variant_detail_dtor_335bc(this as *mut __assignment_60f8);
    }
}

impl __move_assignment_a907 {
    #[inline]
    pub unsafe fn new_tuple_8365_ref(p1: in_place_index_t<0>, p2: *mut __Cr_tuple_39ed7<variant_09ab>) -> Self {
        Self {
            base: __assignment_93cb::__variant_detail_new_in_place_index_t_0_T_af955(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __move_assignment_59b4 {
    #[inline]
    pub unsafe fn new_FunctionType_ref(p1: in_place_index_t<0>, p2: *mut FunctionType) -> Self {
        Self { base: __assignment_5254::new_FunctionType_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_ArrayType_ref(p1: in_place_index_t<2>, p2: *mut ArrayType) -> Self {
        Self { base: __assignment_5254::new_in_place_index_t_2_ArrayType_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_StructType_ref(p1: in_place_index_t<1>, p2: *mut StructType) -> Self {
        Self { base: __assignment_5254::new_in_place_index_t_1_StructType_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___move_assignment_59b4_ref_9fcfb(this: *mut Self, p1: *const Self) {
        __assignment_5254::__variant_detail_ctor___assignment_5254_ref_b019d(
            this as *mut __assignment_5254,
            p1 as *const __assignment_5254,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___move_assignment_59b4_ref_69668(this: *mut Self, p1: *mut Self) {
        __assignment_5254::__variant_detail_ctor___assignment_5254_ref_afe4f(
            this as *mut __assignment_5254,
            p1 as *mut __assignment_5254,
        );
    }

    #[inline]
    pub unsafe fn op_assign___move_assignment_59b4_ref(this: *mut Self, __that: *mut Self) -> *mut Self {
        __assignment_5254::__generic_assign_dbd6(this as *mut __assignment_5254, __that);
        this
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_330f7(this: *mut Self) {
        __assignment_5254::__variant_detail_dtor_859b4(this as *mut __assignment_5254);
    }
}

impl __copy_assignment_6f27 {
    #[inline]
    pub unsafe fn new_in_place_index_t_1_ElementOfImplCorpusType_ref(
        p1: in_place_index_t<1>,
        p2: ElementOfImplCorpusType,
    ) -> Self {
        Self {
            base: __move_assignment_81cc::new_in_place_index_t_1_ElementOfImplCorpusType_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __copy_assignment_920f {
    #[inline]
    pub unsafe fn new_in_place_index_t_3_CopyableAny_ref(p1: in_place_index_t<3>, p2: *mut CopyableAny) -> Self {
        Self {
            base: __move_assignment_f1d8::new_in_place_index_t_3_CopyableAny_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_CopyableAny_ref_d1b10(
        p1: in_place_index_t<0>,
        p2: *mut CopyableAny,
    ) -> Self {
        Self {
            base: __move_assignment_f1d8::__variant_detail_new_in_place_index_t_0_CopyableAny_ref_92dff(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_CopyableAny_ref(p1: in_place_index_t<2>, p2: *mut CopyableAny) -> Self {
        Self {
            base: __move_assignment_f1d8::new_in_place_index_t_2_CopyableAny_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_CopyableAny_ref(p1: in_place_index_t<1>, p2: *mut CopyableAny) -> Self {
        Self {
            base: __move_assignment_f1d8::new_in_place_index_t_1_CopyableAny_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_assignment_920f_ref_76964(this: *mut Self, p1: *const Self) {
        __move_assignment_f1d8::__variant_detail_ctor___move_assignment_f1d8_ref_88150(
            this as *mut __move_assignment_f1d8,
            p1 as *const __move_assignment_f1d8,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_assignment_920f_ref_b1a78(this: *mut Self, p1: *mut Self) {
        __move_assignment_f1d8::__variant_detail_ctor___move_assignment_f1d8_ref_23f31(
            this as *mut __move_assignment_f1d8,
            p1 as *mut __move_assignment_f1d8,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_34dd0(this: *mut Self) {
        __move_assignment_f1d8::__variant_detail_dtor_5c2aa(this as *mut __move_assignment_f1d8);
    }
}

impl __copy_assignment_e846 {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_CopyableAny_ref_8a511(
        p1: in_place_index_t<0>,
        p2: *mut CopyableAny,
    ) -> Self {
        Self {
            base: __move_assignment_1325::__variant_detail_new_in_place_index_t_0_CopyableAny_ref_7aeed(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2_tuple_list_tuple_string_Copy(
        this: *mut Self,
        p1: in_place_index_t<2>,
        p2: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    ) {
        __move_assignment_1325::ctor_in_place_index_t_2_tuple_list_tuple_string_Copy(
            this as *mut __move_assignment_1325,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1_tuple_list_CopyableAny_ref(
        this: *mut Self,
        p1: in_place_index_t<1>,
        p2: *mut __Cr_tuple_39ed7<list_CopyableAny>,
    ) {
        __move_assignment_1325::ctor_in_place_index_t_1_tuple_list_CopyableAny_ref(
            this as *mut __move_assignment_1325,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_assignment_e846_ref_41669(this: *mut Self, p1: *const Self) {
        __move_assignment_1325::__variant_detail_ctor___move_assignment_1325_ref_779fc(
            this as *mut __move_assignment_1325,
            p1 as *const __move_assignment_1325,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_assignment_e846_ref_092a3(this: *mut Self, p1: *mut Self) {
        __move_assignment_1325::__variant_detail_ctor___move_assignment_1325_ref_1cc40(
            this as *mut __move_assignment_1325,
            p1 as *mut __move_assignment_1325,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_343ea(this: *mut Self) {
        __move_assignment_1325::__variant_detail_dtor_20b21(this as *mut __move_assignment_1325);
    }
}

impl __copy_assignment_0dc8 {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_ElementOfImplCorpusType_ref_18ae5(
        p1: in_place_index_t<0>,
        p2: ElementOfImplCorpusType,
    ) -> Self {
        Self {
            base: __move_assignment_6aa1::__variant_detail_new_in_place_index_t_0_ElementOfImplCorpusType_ref_a2bb2(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_tuple_cefd_ref(p1: in_place_index_t<2>, p2: *mut tuple_cefd) -> Self {
        Self {
            base: __move_assignment_6aa1::new_in_place_index_t_2_tuple_cefd_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_ElementOfImplCorpusType_ref(
        p1: in_place_index_t<1>,
        p2: ElementOfImplCorpusType,
    ) -> Self {
        Self {
            base: __move_assignment_6aa1::new_in_place_index_t_1_ElementOfImplCorpusType_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __copy_assignment_1663 {
    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_assignment_1663_ref_22a33(this: *mut Self, p1: *const Self) {
        __move_assignment_7272::__variant_detail_ctor___move_assignment_7272_ref_607f2(
            this as *mut __move_assignment_7272,
            p1 as *const __move_assignment_7272,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_assignment_1663_ref_c70de(this: *mut Self, p1: *mut Self) {
        __move_assignment_7272::__variant_detail_ctor___move_assignment_7272_ref_33024(
            this as *mut __move_assignment_7272,
            p1 as *mut __move_assignment_7272,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_a3059(this: *mut Self) {
        __move_assignment_7272::__variant_detail_dtor_9298d(this as *mut __move_assignment_7272);
    }
}

impl __copy_assignment_8804 {
    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_assignment_8804_ref_6ab39(this: *mut Self, p1: *const Self) {
        __move_assignment_601e::__variant_detail_ctor___move_assignment_601e_ref_9fdc9(
            this as *mut __move_assignment_601e,
            p1 as *const __move_assignment_601e,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_assignment_8804_ref_2b08e(this: *mut Self, p1: *mut Self) {
        __move_assignment_601e::__variant_detail_ctor___move_assignment_601e_ref_36c01(
            this as *mut __move_assignment_601e,
            p1 as *mut __move_assignment_601e,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_31aa8(this: *mut Self) {
        __move_assignment_601e::__variant_detail_dtor_9ca66(this as *mut __move_assignment_601e);
    }
}

impl __copy_assignment_aea7 {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_822c5(p1: in_place_index_t<0>) -> Self {
        Self {
            base: __move_assignment_134b::__variant_detail_new_in_place_index_t_0_44280(p1),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_monostate_ref(p1: in_place_index_t<0>, p2: monostate) -> Self {
        Self { base: __move_assignment_134b::new_monostate_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_vector_ASTNode_ref(p1: in_place_index_t<2>, p2: *mut vector_ASTNode) -> Self {
        Self {
            base: __move_assignment_134b::new_in_place_index_t_2_vector_ASTNode_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_vector_Edge_ref(
        p1: in_place_index_t<1>,
        p2: *mut __Cr_vector_Edge_d92ad,
    ) -> Self {
        Self {
            base: __move_assignment_134b::new_in_place_index_t_1_vector_Edge_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2_vector_ASTNode_ref(
        this: *mut Self,
        p1: in_place_index_t<2>,
        p2: *mut vector_ASTNode,
    ) {
        __move_assignment_134b::ctor_in_place_index_t_2_vector_ASTNode_ref(this as *mut __move_assignment_134b, p1, p2);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_assignment_aea7_ref_cc266(this: *mut Self, p1: *const Self) {
        __move_assignment_134b::__variant_detail_ctor___move_assignment_134b_ref_c076f(
            this as *mut __move_assignment_134b,
            p1 as *const __move_assignment_134b,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_assignment_aea7_ref_4d4ed(this: *mut Self, p1: *mut Self) {
        __move_assignment_134b::__variant_detail_ctor___move_assignment_134b_ref_cf97b(
            this as *mut __move_assignment_134b,
            p1 as *mut __move_assignment_134b,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_op_assign___copy_assignment_aea7_ref_c0bec(
        this: *mut Self,
        __that: *const Self,
    ) -> *mut Self {
        __assignment_a117::__generic_assign_5ec1(&raw mut (*this).base.base, __that);
        this
    }

    #[inline]
    pub unsafe fn __variant_detail_op_assign___copy_assignment_aea7_ref_22f69(
        this: *mut Self,
        p1: *mut Self,
    ) -> *mut Self {
        __move_assignment_134b::op_assign(this as *mut __move_assignment_134b, p1 as *mut __move_assignment_134b);
        this
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_42ff1(this: *mut Self) {
        __move_assignment_134b::__variant_detail_dtor_62e44(this as *mut __move_assignment_134b);
    }
}

impl __copy_assignment_9ed2 {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_d0ef2(p1: in_place_index_t<0>) -> Self {
        Self {
            base: __move_assignment_bfff::__variant_detail_new_in_place_index_t_0_72f06(p1),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_f64_ref(p1: in_place_index_t<2>, p2: f64) -> Self {
        Self { base: __move_assignment_bfff::new_in_place_index_t_2_f64_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_usize_ref(p1: in_place_index_t<1>, p2: usize) -> Self {
        Self { base: __move_assignment_bfff::new_in_place_index_t_1_usize_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_in_place_index_t_3_string_ref_78d66(
        this: *mut Self,
        p1: in_place_index_t<3>,
        p2: *const basic_string<i8>,
    ) {
        __move_assignment_bfff::__variant_detail_ctor_in_place_index_t_3_string_ref_239e1(
            this as *mut __move_assignment_bfff,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_in_place_index_t_3_string_ref_1b517(
        this: *mut Self,
        p1: in_place_index_t<3>,
        p2: *mut basic_string<i8>,
    ) {
        __move_assignment_bfff::__variant_detail_ctor_in_place_index_t_3_string_ref_8aeb9(
            this as *mut __move_assignment_bfff,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_assignment_9ed2_ref_ed997(this: *mut Self, p1: *const Self) {
        __move_assignment_bfff::__variant_detail_ctor___move_assignment_bfff_ref_98b14(
            this as *mut __move_assignment_bfff,
            p1 as *const __move_assignment_bfff,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_assignment_9ed2_ref_32973(this: *mut Self, p1: *mut Self) {
        __move_assignment_bfff::__variant_detail_ctor___move_assignment_bfff_ref_5391e(
            this as *mut __move_assignment_bfff,
            p1 as *mut __move_assignment_bfff,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_031a6(this: *mut Self) {
        __move_assignment_bfff::__variant_detail_dtor_69a48(this as *mut __move_assignment_bfff);
    }
}

impl __copy_assignment_20e7 {
    #[inline]
    pub unsafe fn new_tuple_ElementOfImplCorpusType_ref(p1: in_place_index_t<0>, p2: __Cr_tuple_39ed7<usize>) -> Self {
        Self {
            base: __move_assignment_17a5::new_tuple_ElementOfImplCorpusType_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_tuple_7caf_ref(p1: in_place_index_t<1>, p2: *mut tuple_7caf) -> Self {
        Self {
            base: __move_assignment_17a5::new_in_place_index_t_1_tuple_7caf_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __copy_assignment_f28d {
    #[inline]
    pub unsafe fn new_in_place_index_t_2_tuple_07ea_ref(
        p1: in_place_index_t<2>,
        p2: *mut __Cr_tuple_39ed7<tuple_f893>,
    ) -> Self {
        Self {
            base: __move_assignment_fd60::new_in_place_index_t_2_tuple_07ea_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_0_tuple_4b37_ref(
        this: *mut Self,
        p1: in_place_index_t<0>,
        p2: *mut tuple_4b37,
    ) {
        __move_assignment_fd60::ctor_in_place_index_t_0_tuple_4b37_ref(this as *mut __move_assignment_fd60, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1_tuple_a178_ref(
        this: *mut Self,
        p1: in_place_index_t<1>,
        p2: *mut __Cr_tuple_39ed7<list_c801>,
    ) {
        __move_assignment_fd60::ctor_in_place_index_t_1_tuple_a178_ref(this as *mut __move_assignment_fd60, p1, p2);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_assignment_f28d_ref_59536(this: *mut Self, p1: *const Self) {
        __move_assignment_fd60::__variant_detail_ctor___move_assignment_fd60_ref_b520c(
            this as *mut __move_assignment_fd60,
            p1 as *const __move_assignment_fd60,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_assignment_f28d_ref_3b2f6(this: *mut Self, p1: *mut Self) {
        __move_assignment_fd60::__variant_detail_ctor___move_assignment_fd60_ref_62b37(
            this as *mut __move_assignment_fd60,
            p1 as *mut __move_assignment_fd60,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_5dcf8(this: *mut Self) {
        __move_assignment_fd60::__variant_detail_dtor_d002c(this as *mut __move_assignment_fd60);
    }
}

impl __copy_assignment_1449 {
    #[inline]
    pub unsafe fn ctor_in_place_index_t_0_tuple_7018_ref(
        this: *mut Self,
        p1: in_place_index_t<0>,
        p2: *mut tuple_7018,
    ) {
        __move_assignment_fa7f::ctor_in_place_index_t_0_tuple_7018_ref(this as *mut __move_assignment_fa7f, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1_tuple_7018_ref(
        this: *mut Self,
        p1: in_place_index_t<1>,
        p2: *mut tuple_7018,
    ) {
        __move_assignment_fa7f::ctor_in_place_index_t_1_tuple_7018_ref(this as *mut __move_assignment_fa7f, p1, p2);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_assignment_1449_ref_c7127(this: *mut Self, p1: *const Self) {
        __move_assignment_fa7f::__variant_detail_ctor___move_assignment_fa7f_ref_e30b4(
            this as *mut __move_assignment_fa7f,
            p1 as *const __move_assignment_fa7f,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_assignment_1449_ref_6a2f4(this: *mut Self, p1: *mut Self) {
        __move_assignment_fa7f::__variant_detail_ctor___move_assignment_fa7f_ref_f0562(
            this as *mut __move_assignment_fa7f,
            p1 as *mut __move_assignment_fa7f,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_710ca(this: *mut Self) {
        __move_assignment_fa7f::__variant_detail_dtor_3e30c(this as *mut __move_assignment_fa7f);
    }
}

impl __copy_assignment_de91 {
    #[inline]
    pub unsafe fn new_tuple_8365_ref(p1: in_place_index_t<0>, p2: *mut __Cr_tuple_39ed7<variant_09ab>) -> Self {
        Self { base: __move_assignment_a907::new_tuple_8365_ref(p1, p2), _of: std::marker::PhantomData }
    }
}

impl __copy_assignment_9e38 {
    #[inline]
    pub unsafe fn new_FunctionType_ref(p1: in_place_index_t<0>, p2: *mut FunctionType) -> Self {
        Self { base: __move_assignment_59b4::new_FunctionType_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_ArrayType_ref(p1: in_place_index_t<2>, p2: *mut ArrayType) -> Self {
        Self {
            base: __move_assignment_59b4::new_in_place_index_t_2_ArrayType_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_StructType_ref(p1: in_place_index_t<1>, p2: *mut StructType) -> Self {
        Self {
            base: __move_assignment_59b4::new_in_place_index_t_1_StructType_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_assignment_9e38_ref_15d6c(this: *mut Self, p1: *const Self) {
        __move_assignment_59b4::__variant_detail_ctor___move_assignment_59b4_ref_9fcfb(
            this as *mut __move_assignment_59b4,
            p1 as *const __move_assignment_59b4,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_assignment_9e38_ref_a3ebf(this: *mut Self, p1: *mut Self) {
        __move_assignment_59b4::__variant_detail_ctor___move_assignment_59b4_ref_69668(
            this as *mut __move_assignment_59b4,
            p1 as *mut __move_assignment_59b4,
        );
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        __move_assignment_59b4::op_assign___move_assignment_59b4_ref(
            this as *mut __move_assignment_59b4,
            p1 as *mut __move_assignment_59b4,
        );
        this
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_f4847(this: *mut Self) {
        __move_assignment_59b4::__variant_detail_dtor_330f7(this as *mut __move_assignment_59b4);
    }
}

impl __impl_i8_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn new_in_place_index_t_1_ElementOfImplCorpusType_ref(
        p1: in_place_index_t<1>,
        p2: ElementOfImplCorpusType,
    ) -> Self {
        Self {
            base: __copy_assignment_6f27::new_in_place_index_t_1_ElementOfImplCorpusType_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __impl_CopyableAny_94ea {
    #[inline]
    pub unsafe fn new_in_place_index_t_3_CopyableAny_ref(p1: in_place_index_t<3>, p2: *mut CopyableAny) -> Self {
        Self {
            base: __copy_assignment_920f::new_in_place_index_t_3_CopyableAny_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_0_CopyableAny_ref(p1: in_place_index_t<0>, p2: *mut CopyableAny) -> Self {
        Self {
            base: __copy_assignment_920f::__variant_detail_new_in_place_index_t_0_CopyableAny_ref_d1b10(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_CopyableAny_ref(p1: in_place_index_t<2>, p2: *mut CopyableAny) -> Self {
        Self {
            base: __copy_assignment_920f::new_in_place_index_t_2_CopyableAny_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t<1>, p2: *mut CopyableAny) -> Self {
        Self {
            base: __copy_assignment_920f::new_in_place_index_t_1_CopyableAny_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_bf7ee(this: *mut Self) {
        __copy_assignment_920f::__variant_detail_dtor_34dd0(this as *mut __copy_assignment_920f);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___impl_CopyableAny_94ea_ref_2b713(this: *mut Self, p1: *const Self) {
        __copy_assignment_920f::__variant_detail_ctor___copy_assignment_920f_ref_76964(
            this as *mut __copy_assignment_920f,
            p1 as *const __copy_assignment_920f,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___impl_CopyableAny_94ea_ref_777a4(this: *mut Self, p1: *mut Self) {
        __copy_assignment_920f::__variant_detail_ctor___copy_assignment_920f_ref_b1a78(
            this as *mut __copy_assignment_920f,
            p1 as *mut __copy_assignment_920f,
        );
    }
}

impl __impl_CopyableAny_3f19 {
    #[inline]
    pub unsafe fn new_CopyableAny_ref(p1: in_place_index_t<0>, p2: *mut CopyableAny) -> Self {
        Self {
            base: __copy_assignment_e846::__variant_detail_new_in_place_index_t_0_CopyableAny_ref_8a511(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2_tuple_list_tuple_string_Copy(
        this: *mut Self,
        p1: in_place_index_t<2>,
        p2: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    ) {
        __copy_assignment_e846::ctor_in_place_index_t_2_tuple_list_tuple_string_Copy(
            this as *mut __copy_assignment_e846,
            p1,
            p2,
        );
        // get in_place_index_t constructor & friends
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1_tuple_list_CopyableAny_ref(
        this: *mut Self,
        p1: in_place_index_t<1>,
        p2: *mut __Cr_tuple_39ed7<list_CopyableAny>,
    ) {
        __copy_assignment_e846::ctor_in_place_index_t_1_tuple_list_CopyableAny_ref(
            this as *mut __copy_assignment_e846,
            p1,
            p2,
        );
        // get in_place_index_t constructor & friends
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_68441(this: *mut Self) {
        __copy_assignment_e846::__variant_detail_dtor_343ea(this as *mut __copy_assignment_e846);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___impl_CopyableAny_3f19_ref_21049(this: *mut Self, p1: *const Self) {
        __copy_assignment_e846::__variant_detail_ctor___copy_assignment_e846_ref_41669(
            this as *mut __copy_assignment_e846,
            p1 as *const __copy_assignment_e846,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___impl_CopyableAny_3f19_ref_962b3(this: *mut Self, p1: *mut Self) {
        __copy_assignment_e846::__variant_detail_ctor___copy_assignment_e846_ref_092a3(
            this as *mut __copy_assignment_e846,
            p1 as *mut __copy_assignment_e846,
        );
    }
}

impl __impl_a508 {
    #[inline]
    pub unsafe fn new_ElementOfImplCorpusType_ref(p1: in_place_index_t<0>, p2: ElementOfImplCorpusType) -> Self {
        Self {
            base: __copy_assignment_0dc8::__variant_detail_new_in_place_index_t_0_ElementOfImplCorpusType_ref_18ae5(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_tuple_cefd_ref(p1: in_place_index_t<2>, p2: *mut tuple_cefd) -> Self {
        Self {
            base: __copy_assignment_0dc8::new_in_place_index_t_2_tuple_cefd_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_ElementOfImplCorpusType_ref(
        p1: in_place_index_t<1>,
        p2: ElementOfImplCorpusType,
    ) -> Self {
        Self {
            base: __copy_assignment_0dc8::new_in_place_index_t_1_ElementOfImplCorpusType_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __impl_5027 {
    #[inline]
    pub unsafe fn __variant_detail_dtor_79d1f(this: *mut Self) {
        __copy_assignment_1663::__variant_detail_dtor_a3059(this as *mut __copy_assignment_1663);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___impl_5027_ref_800f8(this: *mut Self, p1: *const Self) {
        __copy_assignment_1663::__variant_detail_ctor___copy_assignment_1663_ref_22a33(
            this as *mut __copy_assignment_1663,
            p1 as *const __copy_assignment_1663,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___impl_5027_ref_4ecce(this: *mut Self, p1: *mut Self) {
        __copy_assignment_1663::__variant_detail_ctor___copy_assignment_1663_ref_c70de(
            this as *mut __copy_assignment_1663,
            p1 as *mut __copy_assignment_1663,
        );
    }
}

impl __impl_49a2 {
    #[inline]
    pub unsafe fn __variant_detail_dtor_deb59(this: *mut Self) {
        __copy_assignment_8804::__variant_detail_dtor_31aa8(this as *mut __copy_assignment_8804);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___impl_49a2_ref_5ce14(this: *mut Self, p1: *const Self) {
        __copy_assignment_8804::__variant_detail_ctor___copy_assignment_8804_ref_6ab39(
            this as *mut __copy_assignment_8804,
            p1 as *const __copy_assignment_8804,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___impl_49a2_ref_8ed27(this: *mut Self, p1: *mut Self) {
        __copy_assignment_8804::__variant_detail_ctor___copy_assignment_8804_ref_2b08e(
            this as *mut __copy_assignment_8804,
            p1 as *mut __copy_assignment_8804,
        );
    }
}

impl __impl_monostate_2404 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t<0>) -> Self {
        Self {
            base: __copy_assignment_aea7::__variant_detail_new_in_place_index_t_0_822c5(p1),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_monostate_ref_80ad2(
        p1: in_place_index_t<0>,
        p2: monostate,
    ) -> Self {
        Self { base: __copy_assignment_aea7::new_monostate_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_vector_ASTNode_ref(p1: in_place_index_t<2>, p2: *mut vector_ASTNode) -> Self {
        Self {
            base: __copy_assignment_aea7::new_in_place_index_t_2_vector_ASTNode_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_vector_Edge_ref(
        p1: in_place_index_t<1>,
        p2: *mut __Cr_vector_Edge_d92ad,
    ) -> Self {
        Self {
            base: __copy_assignment_aea7::new_in_place_index_t_1_vector_Edge_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2_vector_ASTNode_ref(
        this: *mut Self,
        p1: in_place_index_t<2>,
        p2: *mut vector_ASTNode,
    ) {
        __copy_assignment_aea7::ctor_in_place_index_t_2_vector_ASTNode_ref(this as *mut __copy_assignment_aea7, p1, p2);
        // get in_place_index_t constructor & friends
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_23752(this: *mut Self) {
        __copy_assignment_aea7::__variant_detail_dtor_42ff1(this as *mut __copy_assignment_aea7);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___impl_monostate_2404_ref_64bc5(this: *mut Self, p1: *const Self) {
        __copy_assignment_aea7::__variant_detail_ctor___copy_assignment_aea7_ref_cc266(
            this as *mut __copy_assignment_aea7,
            p1 as *const __copy_assignment_aea7,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___impl_monostate_2404_ref_6c8b5(this: *mut Self, p1: *mut Self) {
        __copy_assignment_aea7::__variant_detail_ctor___copy_assignment_aea7_ref_4d4ed(
            this as *mut __copy_assignment_aea7,
            p1 as *mut __copy_assignment_aea7,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_op_assign___impl_monostate_2404_ref_d9f95(
        this: *mut Self,
        p1: *const Self,
    ) -> *mut Self {
        __copy_assignment_aea7::__variant_detail_op_assign___copy_assignment_aea7_ref_c0bec(
            this as *mut __copy_assignment_aea7,
            p1 as *const __copy_assignment_aea7,
        );
        this
    }

    #[inline]
    pub unsafe fn __variant_detail_op_assign___impl_monostate_2404_ref_dd279(
        this: *mut Self,
        p1: *mut Self,
    ) -> *mut Self {
        __copy_assignment_aea7::__variant_detail_op_assign___copy_assignment_aea7_ref_22f69(
            this as *mut __copy_assignment_aea7,
            p1 as *mut __copy_assignment_aea7,
        );
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_monostate_usize_382a {
    pub base: __copy_assignment_9ed2,
}

impl __impl_monostate_usize_382a {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t<0>) -> Self {
        Self { base: __copy_assignment_9ed2::__variant_detail_new_in_place_index_t_0_d0ef2(p1) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t<2>, p2: f64) -> Self {
        Self { base: __copy_assignment_9ed2::new_in_place_index_t_2_f64_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t<1>, p2: usize) -> Self {
        Self { base: __copy_assignment_9ed2::new_in_place_index_t_1_usize_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_in_place_index_t_3_string_ref_e2183(
        this: *mut Self,
        p1: in_place_index_t<3>,
        p2: *const basic_string<i8>,
    ) {
        __copy_assignment_9ed2::__variant_detail_ctor_in_place_index_t_3_string_ref_78d66(
            this as *mut __copy_assignment_9ed2,
            p1,
            p2,
        );
        // get in_place_index_t constructor & friends
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_in_place_index_t_3_string_ref_654e3(
        this: *mut Self,
        p1: in_place_index_t<3>,
        p2: *mut basic_string<i8>,
    ) {
        __copy_assignment_9ed2::__variant_detail_ctor_in_place_index_t_3_string_ref_1b517(
            this as *mut __copy_assignment_9ed2,
            p1,
            p2,
        );
        // get in_place_index_t constructor & friends
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __copy_assignment_9ed2::__variant_detail_dtor_031a6(this as *mut __copy_assignment_9ed2);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___impl_monostate_usize_382a_ref_dad70(this: *mut Self, p1: *const Self) {
        __copy_assignment_9ed2::__variant_detail_ctor___copy_assignment_9ed2_ref_ed997(
            this as *mut __copy_assignment_9ed2,
            p1 as *const __copy_assignment_9ed2,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___impl_monostate_usize_382a_ref_310a1(this: *mut Self, p1: *mut Self) {
        __copy_assignment_9ed2::__variant_detail_ctor___copy_assignment_9ed2_ref_32973(
            this as *mut __copy_assignment_9ed2,
            p1 as *mut __copy_assignment_9ed2,
        );
    }
}

impl __impl_5eb5 {
    #[inline]
    pub unsafe fn new_tuple_ElementOfImplCorpusType_ref(p1: in_place_index_t<0>, p2: __Cr_tuple_39ed7<usize>) -> Self {
        Self {
            base: __copy_assignment_20e7::new_tuple_ElementOfImplCorpusType_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_tuple_7caf_ref(p1: in_place_index_t<1>, p2: *mut tuple_7caf) -> Self {
        Self {
            base: __copy_assignment_20e7::new_in_place_index_t_1_tuple_7caf_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __impl_e2d6 {
    #[inline]
    pub unsafe fn new_in_place_index_t_2_tuple_07ea_ref(
        p1: in_place_index_t<2>,
        p2: *mut __Cr_tuple_39ed7<tuple_f893>,
    ) -> Self {
        Self {
            base: __copy_assignment_f28d::new_in_place_index_t_2_tuple_07ea_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_0(this: *mut Self, p1: in_place_index_t<0>, p2: *mut tuple_4b37) {
        __copy_assignment_f28d::ctor_in_place_index_t_0_tuple_4b37_ref(this as *mut __copy_assignment_f28d, p1, p2);
        // get in_place_index_t constructor & friends
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1_tuple_a178_ref(
        this: *mut Self,
        p1: in_place_index_t<1>,
        p2: *mut __Cr_tuple_39ed7<list_c801>,
    ) {
        __copy_assignment_f28d::ctor_in_place_index_t_1_tuple_a178_ref(this as *mut __copy_assignment_f28d, p1, p2);
        // get in_place_index_t constructor & friends
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_924bd(this: *mut Self) {
        __copy_assignment_f28d::__variant_detail_dtor_5dcf8(this as *mut __copy_assignment_f28d);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___impl_e2d6_ref_3e03f(this: *mut Self, p1: *const Self) {
        __copy_assignment_f28d::__variant_detail_ctor___copy_assignment_f28d_ref_59536(
            this as *mut __copy_assignment_f28d,
            p1 as *const __copy_assignment_f28d,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___impl_e2d6_ref_e4bc3(this: *mut Self, p1: *mut Self) {
        __copy_assignment_f28d::__variant_detail_ctor___copy_assignment_f28d_ref_3b2f6(
            this as *mut __copy_assignment_f28d,
            p1 as *mut __copy_assignment_f28d,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_5f4a {
    pub base: __copy_assignment_1449,
}

impl __impl_5f4a {
    #[inline]
    pub unsafe fn ctor_in_place_index_t_0(this: *mut Self, p1: in_place_index_t<0>, p2: *mut tuple_7018) {
        __copy_assignment_1449::ctor_in_place_index_t_0_tuple_7018_ref(this as *mut __copy_assignment_1449, p1, p2);
        // get in_place_index_t constructor & friends
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1(this: *mut Self, p1: in_place_index_t<1>, p2: *mut tuple_7018) {
        __copy_assignment_1449::ctor_in_place_index_t_1_tuple_7018_ref(this as *mut __copy_assignment_1449, p1, p2);
        // get in_place_index_t constructor & friends
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __copy_assignment_1449::__variant_detail_dtor_710ca(this as *mut __copy_assignment_1449);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___impl_5f4a_ref_73ec4(this: *mut Self, p1: *const Self) {
        __copy_assignment_1449::__variant_detail_ctor___copy_assignment_1449_ref_c7127(
            this as *mut __copy_assignment_1449,
            p1 as *const __copy_assignment_1449,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___impl_5f4a_ref_2db2f(this: *mut Self, p1: *mut Self) {
        __copy_assignment_1449::__variant_detail_ctor___copy_assignment_1449_ref_6a2f4(
            this as *mut __copy_assignment_1449,
            p1 as *mut __copy_assignment_1449,
        );
    }
}

impl __impl_bc6e {
    #[inline]
    pub unsafe fn new_tuple_8365_ref(p1: in_place_index_t<0>, p2: *mut __Cr_tuple_39ed7<variant_09ab>) -> Self {
        Self { base: __copy_assignment_de91::new_tuple_8365_ref(p1, p2), _of: std::marker::PhantomData }
    }
}

impl __impl_FunctionType_e8f2 {
    #[inline]
    pub unsafe fn new_FunctionType_ref(p1: in_place_index_t<0>, p2: *mut FunctionType) -> Self {
        Self { base: __copy_assignment_9e38::new_FunctionType_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_ArrayType_ref(p1: in_place_index_t<2>, p2: *mut ArrayType) -> Self {
        Self {
            base: __copy_assignment_9e38::new_in_place_index_t_2_ArrayType_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_StructType_ref(p1: in_place_index_t<1>, p2: *mut StructType) -> Self {
        Self {
            base: __copy_assignment_9e38::new_in_place_index_t_1_StructType_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_3acac(this: *mut Self) {
        __copy_assignment_9e38::__variant_detail_dtor_f4847(this as *mut __copy_assignment_9e38);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___impl_FunctionType_e8f2_ref_0fd9d(this: *mut Self, p1: *const Self) {
        __copy_assignment_9e38::__variant_detail_ctor___copy_assignment_9e38_ref_15d6c(
            this as *mut __copy_assignment_9e38,
            p1 as *const __copy_assignment_9e38,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___impl_FunctionType_e8f2_ref_0d368(this: *mut Self, p1: *mut Self) {
        __copy_assignment_9e38::__variant_detail_ctor___copy_assignment_9e38_ref_a3ebf(
            this as *mut __copy_assignment_9e38,
            p1 as *mut __copy_assignment_9e38,
        );
    }

    #[inline]
    pub unsafe fn op_assign___impl_FunctionType_e8f2_ref(this: *mut Self, p1: *mut Self) -> *mut Self {
        __copy_assignment_9e38::op_assign(this as *mut __copy_assignment_9e38, p1 as *mut __copy_assignment_9e38);
        this
    }
}

impl rt::Destroy for variant_CopyableAny_dc04 {
    #[inline(always)]
    unsafe fn destroy(this: *mut variant_CopyableAny_dc04) { variant_CopyableAny_dc04::__Cr_dtor_3abf6(this) }
}

impl rt::Destroy for variant_CopyableAny_f486 {
    #[inline(always)]
    unsafe fn destroy(this: *mut variant_CopyableAny_f486) { variant_CopyableAny_f486::__Cr_dtor_d8613(this) }
}

impl rt::Destroy for variant_d3fa {
    #[inline(always)]
    unsafe fn destroy(this: *mut variant_d3fa) { variant_d3fa::__Cr_dtor_23405(this) }
}

impl rt::Destroy for variant_e1d0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut variant_e1d0) { variant_e1d0::__Cr_dtor_9b7cf(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_monostate_usize_0d8c {
    pub __impl_: __impl_monostate_usize_382a,
}

impl rt::Destroy for variant_monostate_usize_0d8c {
    #[inline(always)]
    unsafe fn destroy(this: *mut variant_monostate_usize_0d8c) { variant_monostate_usize_0d8c::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_09ab {
    pub _empty: [u8; 8],
    pub __impl_: __impl_5eb5,
}

impl rt::Destroy for variant_00fe {
    #[inline(always)]
    unsafe fn destroy(this: *mut variant_00fe) { variant_00fe::__Cr_dtor_8283d(this) }
}

impl rt::Destroy for variant_37e9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut variant_37e9) { variant_37e9::__Cr_dtor_91a2f(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_1f78 {
    pub _empty: [u8; 8],
    pub __impl_: __impl_bc6e,
}

impl rt::Destroy for variant_FunctionType_a37b {
    #[inline(always)]
    unsafe fn destroy(this: *mut variant_FunctionType_a37b) { variant_FunctionType_a37b::__Cr_dtor_a87dc(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_NumType_RefType {
    pub _empty: [u8; 4],
    pub __impl_: __impl_NumType_RefType,
}

impl variant_monostate_0335 {
    #[inline]
    pub unsafe fn new_monostate_0() -> Self {
        Self { __impl_: __impl_monostate_2404::new(in_place_index_0), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_variant_monostate_0335_ref_961f2(this: *mut Self, p1: *const Self) {
        __impl_monostate_2404::__variant_detail_ctor___impl_monostate_2404_ref_64bc5(
            &raw mut (*this).__impl_,
            &raw const (*p1).__impl_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_variant_monostate_0335_ref_84373(this: *mut Self, p1: *mut Self) {
        __impl_monostate_2404::__variant_detail_ctor___impl_monostate_2404_ref_6c8b5(
            &raw mut (*this).__impl_,
            &raw mut (*p1).__impl_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_new_monostate_0_0_0_monostate_0_0_monostate_ref_1199_d2278(__arg: monostate) -> Self {
        Self {
            __impl_: __impl_monostate_2404::__variant_detail_new_in_place_index_t_0_monostate_ref_80ad2(
                in_place_index_0,
                __arg,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_vector_Edge_0_0_af46(__arg: *mut __Cr_vector_Edge_d92ad) -> Self {
        Self {
            __impl_: __impl_monostate_2404::new_in_place_index_t_1_vector_Edge_ref(in_place_index_1, __arg),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_849f(this: *mut Self, __arg: *mut vector_ASTNode) {
        __impl_monostate_2404::ctor_in_place_index_t_2_vector_ASTNode_ref(
            &raw mut (*this).__impl_,
            in_place_index_2,
            __arg,
        );
    }

    #[inline]
    pub unsafe fn new_vector_ASTNode_0_dd4d(__arg: *mut vector_ASTNode) -> Self {
        Self {
            __impl_: __impl_monostate_2404::new_in_place_index_t_2_vector_ASTNode_ref(in_place_index_2, __arg),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_c7763(this: *mut Self) {
        __impl_monostate_2404::__variant_detail_dtor_23752(&raw mut (*this).__impl_);
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_variant_monostate_0335_ref_e23a5(this: *mut Self, p1: *const Self) -> *mut Self {
        __impl_monostate_2404::__variant_detail_op_assign___impl_monostate_2404_ref_d9f95(
            &raw mut (*this).__impl_,
            &raw const (*p1).__impl_,
        );
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_variant_monostate_0335_ref_15561(this: *mut Self, p1: *mut Self) -> *mut Self {
        __impl_monostate_2404::__variant_detail_op_assign___impl_monostate_2404_ref_dd279(
            &raw mut (*this).__impl_,
            &raw mut (*p1).__impl_,
        );
        this
    }

    #[inline]
    pub unsafe fn emplace_monostate_0_0(this: *mut Self) -> *mut monostate {
        __assignment_a117::__emplace_0(&raw mut (*this).__impl_.base.base.base)
    }

    #[inline]
    pub unsafe fn emplace_vector_Edge_vector_Edge_ref_1_0(
        this: *mut Self,
        __args: *mut __Cr_vector_Edge_d92ad,
    ) -> *mut __Cr_vector_Edge_d92ad {
        __assignment_a117::__emplace_1_vector_Edge_ref(&raw mut (*this).__impl_.base.base.base, __args)
    }

    #[inline]
    pub unsafe fn emplace_vector_ASTNode_2_0(this: *mut Self) -> *mut vector_ASTNode {
        __assignment_a117::__variant_detail___emplace_2_926_2b575(&raw mut (*this).__impl_.base.base.base)
    }

    #[inline]
    pub unsafe fn emplace_vector_ASTNode_ASTNode_2_0(
        this: *mut Self,
        mut __il: initializer_list<ASTNode>,
    ) -> *mut vector_ASTNode {
        __assignment_a117::__emplace_2_initializer_list_ASTNode_ref(
            &raw mut (*this).__impl_.base.base.base,
            &raw mut __il,
        )
    }
}

impl variant_monostate_usize_0d8c {
    #[inline]
    pub unsafe fn new_monostate_0() -> Self { Self { __impl_: __impl_monostate_usize_382a::new(in_place_index_0) } }

    #[inline]
    pub unsafe fn __Cr_ctor_variant_monostate_usize_0d8c_ref_a4d4d(this: *mut Self, p1: *const Self) {
        __impl_monostate_usize_382a::__variant_detail_ctor___impl_monostate_usize_382a_ref_dad70(
            &raw mut (*this).__impl_,
            &raw const (*p1).__impl_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_variant_monostate_usize_0d8c_ref_5afe6(this: *mut Self, p1: *mut Self) {
        __impl_monostate_usize_382a::__variant_detail_ctor___impl_monostate_usize_382a_ref_310a1(
            &raw mut (*this).__impl_,
            &raw mut (*p1).__impl_,
        );
    }

    #[inline]
    pub unsafe fn ctor_string_ref_0_0_0_string_3_0(this: *mut Self, __arg: *const basic_string<i8>) {
        __impl_monostate_usize_382a::__variant_detail_ctor_in_place_index_t_3_string_ref_e2183(
            &raw mut (*this).__impl_,
            in_place_index_3,
            __arg,
        );
    }

    #[inline]
    pub unsafe fn new_f64_0_0_0_f64_2_0(__arg: f64) -> Self {
        Self { __impl_: __impl_monostate_usize_382a::new_in_place_index_t_2(in_place_index_2, __arg) }
    }

    #[inline]
    pub unsafe fn ctor_string_0_0_0_string_3_0(this: *mut Self, __arg: *mut basic_string<i8>) {
        __impl_monostate_usize_382a::__variant_detail_ctor_in_place_index_t_3_string_ref_654e3(
            &raw mut (*this).__impl_,
            in_place_index_3,
            __arg,
        );
    }

    #[inline]
    pub unsafe fn new_usize_0_0_0_usize_1_0(__arg: usize) -> Self {
        Self { __impl_: __impl_monostate_usize_382a::new_in_place_index_t_1(in_place_index_1, __arg) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __impl_monostate_usize_382a::dtor(&raw mut (*this).__impl_); }

    #[inline]
    pub unsafe fn emplace_f64_2_0(this: *mut Self) -> *mut f64 {
        __assignment_09bf::__variant_detail___emplace_2_926_d515d(&raw mut (*this).__impl_.base.base.base)
    }

    #[inline]
    pub unsafe fn emplace_string_3_0(this: *mut Self) -> *mut basic_string<i8> {
        __assignment_09bf::__emplace_3(&raw mut (*this).__impl_.base.base.base)
    }

    #[inline]
    pub unsafe fn emplace_vector_IRObject_4_0(this: *mut Self) -> *mut vector_IRObject {
        __assignment_09bf::__emplace_4(&raw mut (*this).__impl_.base.base.base)
    }

    #[inline]
    pub unsafe fn emplace_usize_1_0(this: *mut Self) -> *mut usize {
        __assignment_09bf::__emplace_1(&raw mut (*this).__impl_.base.base.base)
    }

    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __base_1_monostate_a896::valueless_by_exception(
            &raw const (*this).__impl_.base.base.base.base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __base_1_monostate_a896::index(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_CopyableAny_dc04 {
    #[inline]
    pub unsafe fn __Cr_ctor_variant_CopyableAny_dc04_ref_1c58e(this: *mut Self, p1: *const Self) {
        __impl_CopyableAny_94ea::__variant_detail_ctor___impl_CopyableAny_94ea_ref_2b713(
            &raw mut (*this).__impl_,
            &raw const (*p1).__impl_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_variant_CopyableAny_dc04_ref_29f64(this: *mut Self, p1: *mut Self) {
        __impl_CopyableAny_94ea::__variant_detail_ctor___impl_CopyableAny_94ea_ref_777a4(
            &raw mut (*this).__impl_,
            &raw mut (*p1).__impl_,
        );
    }

    #[inline]
    pub unsafe fn new_0_CopyableAny_i32_CopyableAny_0(p1: in_place_index_t<0>, __args: *mut CopyableAny) -> Self {
        Self {
            __impl_: __impl_CopyableAny_94ea::new_in_place_index_t_0_CopyableAny_ref(in_place_index_0, __args),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_1_CopyableAny_i32_CopyableAny_0(p1: in_place_index_t<1>, __args: *mut CopyableAny) -> Self {
        Self {
            __impl_: __impl_CopyableAny_94ea::new_in_place_index_t_1(in_place_index_1, __args),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_2_CopyableAny_i32_CopyableAny_0(p1: in_place_index_t<2>, __args: *mut CopyableAny) -> Self {
        Self {
            __impl_: __impl_CopyableAny_94ea::new_CopyableAny_ref(in_place_index_2, __args),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_3_CopyableAny_i32_CopyableAny_0(p1: in_place_index_t<3>, __args: *mut CopyableAny) -> Self {
        Self {
            __impl_: __impl_CopyableAny_94ea::new_in_place_index_t_3_CopyableAny_ref(in_place_index_3, __args),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_3abf6(this: *mut Self) {
        __impl_CopyableAny_94ea::__variant_detail_dtor_bf7ee(&raw mut (*this).__impl_);
    }

    #[inline]
    pub unsafe fn emplace_0_CopyableAny_0_CopyableAny_0(this: *mut Self, __args: *mut CopyableAny) -> *mut CopyableAny {
        __assignment_4429::__variant_detail___emplace_0_CopyableAny_CopyableAny_ref_926_cf7f3(
            &raw mut (*this).__impl_.base.base.base,
            __args,
        )
    }

    #[inline]
    pub unsafe fn emplace_1_CopyableAny_0_CopyableAny_0(this: *mut Self, __args: *mut CopyableAny) -> *mut CopyableAny {
        __assignment_4429::__emplace_1_CopyableAny(&raw mut (*this).__impl_.base.base.base, __args)
    }

    #[inline]
    pub unsafe fn emplace_2_CopyableAny_0_CopyableAny_0(this: *mut Self, __args: *mut CopyableAny) -> *mut CopyableAny {
        __assignment_4429::__emplace_2_CopyableAny(&raw mut (*this).__impl_.base.base.base, __args)
    }

    #[inline]
    pub unsafe fn emplace_3_CopyableAny_0_CopyableAny_0(this: *mut Self, __args: *mut CopyableAny) -> *mut CopyableAny {
        __assignment_4429::__emplace_3_CopyableAny(&raw mut (*this).__impl_.base.base.base, __args)
    }
}

impl variant_CopyableAny_f486 {
    #[inline]
    pub unsafe fn __Cr_ctor_variant_CopyableAny_f486_ref_ec8df(this: *mut Self, p1: *const Self) {
        __impl_CopyableAny_3f19::__variant_detail_ctor___impl_CopyableAny_3f19_ref_21049(
            &raw mut (*this).__impl_,
            &raw const (*p1).__impl_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_variant_CopyableAny_f486_ref_4af43(this: *mut Self, p1: *mut Self) {
        __impl_CopyableAny_3f19::__variant_detail_ctor___impl_CopyableAny_3f19_ref_962b3(
            &raw mut (*this).__impl_,
            &raw mut (*p1).__impl_,
        );
    }

    #[inline]
    pub unsafe fn new_0_CopyableAny_i32_CopyableAny_0(p1: in_place_index_t<0>, __args: *mut CopyableAny) -> Self {
        Self {
            __impl_: __impl_CopyableAny_3f19::new_CopyableAny_ref(in_place_index_0, __args),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_1_a546(
        this: *mut Self,
        p1: in_place_index_t<1>,
        __args: *mut __Cr_tuple_39ed7<list_CopyableAny>,
    ) {
        __impl_CopyableAny_3f19::ctor_in_place_index_t_1_tuple_list_CopyableAny_ref(
            &raw mut (*this).__impl_,
            in_place_index_1,
            __args,
        );
    }

    #[inline]
    pub unsafe fn ctor_2_88f0(
        this: *mut Self,
        p1: in_place_index_t<2>,
        __args: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    ) {
        __impl_CopyableAny_3f19::ctor_in_place_index_t_2_tuple_list_tuple_string_Copy(
            &raw mut (*this).__impl_,
            in_place_index_2,
            __args,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d8613(this: *mut Self) {
        __impl_CopyableAny_3f19::__variant_detail_dtor_68441(&raw mut (*this).__impl_);
    }

    #[inline]
    pub unsafe fn emplace_0_CopyableAny_0_CopyableAny_0(this: *mut Self, __args: *mut CopyableAny) -> *mut CopyableAny {
        __assignment_0557::__variant_detail___emplace_0_CopyableAny_CopyableAny_ref_926_5a3d6(
            &raw mut (*this).__impl_.base.base.base,
            __args,
        )
    }

    #[inline]
    pub unsafe fn emplace_1_d3b9(
        this: *mut Self,
        __args: *mut __Cr_tuple_39ed7<list_CopyableAny>,
    ) -> *mut __Cr_tuple_39ed7<list_CopyableAny> {
        __assignment_0557::__emplace_1_tuple_list_CopyableAny(&raw mut (*this).__impl_.base.base.base, __args)
    }

    #[inline]
    pub unsafe fn emplace_2_8ccf(
        this: *mut Self,
        __args: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    ) -> *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny> {
        __assignment_0557::__emplace_2_386b(&raw mut (*this).__impl_.base.base.base, __args)
    }
}

impl variant_d3fa {
    #[inline]
    pub unsafe fn __Cr_ctor_variant_d3fa_ref_ed424(this: *mut Self, p1: *const Self) {
        __impl_5027::__variant_detail_ctor___impl_5027_ref_800f8(&raw mut (*this).__impl_, &raw const (*p1).__impl_);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_variant_d3fa_ref_a55b2(this: *mut Self, p1: *mut Self) {
        __impl_5027::__variant_detail_ctor___impl_5027_ref_4ecce(&raw mut (*this).__impl_, &raw mut (*p1).__impl_);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_23405(this: *mut Self) {
        __impl_5027::__variant_detail_dtor_79d1f(&raw mut (*this).__impl_);
    }

    #[inline]
    pub unsafe fn emplace_0_40f6(
        this: *mut Self,
        __args: *mut ElementOfImplCorpusType,
    ) -> *mut ElementOfImplCorpusType {
        __assignment_fcfa::__variant_detail___emplace_0_ElementOfImplCorpusType_ElementOfImplCorpusType_ref_926_a3a0c(
            &raw mut (*this).__impl_.base.base.base,
            __args,
        )
    }

    #[inline]
    pub unsafe fn emplace_1_c9c3(this: *mut Self, __args: *mut list_ff33) -> *mut list_ff33 {
        __assignment_fcfa::__emplace_1_0f16(&raw mut (*this).__impl_.base.base.base, __args)
    }

    #[inline]
    pub unsafe fn emplace_2_list_tuple_i8_c9ca(this: *mut Self, __args: *mut list_tuple_i8) -> *mut list_tuple_i8 {
        __assignment_fcfa::__variant_detail___emplace_2_list_tuple_i8_list_tuple_i8_ref_926_25796(
            &raw mut (*this).__impl_.base.base.base,
            __args,
        )
    }

    #[inline]
    pub unsafe fn emplace_3_vector_u8_0_vector_u8_0(this: *mut Self, __args: *mut vector_JsType) -> *mut vector_JsType {
        __assignment_fcfa::__emplace_3_vector_u8(&raw mut (*this).__impl_.base.base.base, __args)
    }
}

impl variant_e1d0 {
    #[inline]
    pub unsafe fn __Cr_ctor_variant_e1d0_ref_36fee(this: *mut Self, p1: *const Self) {
        __impl_49a2::__variant_detail_ctor___impl_49a2_ref_5ce14(&raw mut (*this).__impl_, &raw const (*p1).__impl_);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_variant_e1d0_ref_67dd9(this: *mut Self, p1: *mut Self) {
        __impl_49a2::__variant_detail_ctor___impl_49a2_ref_8ed27(&raw mut (*this).__impl_, &raw mut (*p1).__impl_);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_9b7cf(this: *mut Self) {
        __impl_49a2::__variant_detail_dtor_deb59(&raw mut (*this).__impl_);
    }

    #[inline]
    pub unsafe fn emplace_0_24b0(
        this: *mut Self,
        __args: *mut ElementOfImplCorpusType,
    ) -> *mut ElementOfImplCorpusType {
        __variant_detail___assignment_9978_c9978::__variant_detail___emplace_0_ElementOfImplCorpusType_ElementOfImplCorpusType_ref_926_f400e(&raw mut (*this).__impl_.base.base.base, __args)
    }

    #[inline]
    pub unsafe fn emplace_1_26b9(this: *mut Self, __args: *mut list_ff33) -> *mut list_ff33 {
        __variant_detail___assignment_9978_c9978::__emplace_1_b050(&raw mut (*this).__impl_.base.base.base, __args)
    }

    #[inline]
    pub unsafe fn emplace_2_list_tuple_i8_f673(this: *mut Self, __args: *mut list_tuple_i8) -> *mut list_tuple_i8 {
        __variant_detail___assignment_9978_c9978::__variant_detail___emplace_2_list_tuple_i8_list_tuple_i8_ref_926_0d62f(
            &raw mut (*this).__impl_.base.base.base,
            __args,
        )
    }

    #[inline]
    pub unsafe fn emplace_3_vector_u16_0_vector_u16_0(this: *mut Self, __args: *mut vector_u16) -> *mut vector_u16 {
        __variant_detail___assignment_9978_c9978::__emplace_3_vector_u16(
            &raw mut (*this).__impl_.base.base.base,
            __args,
        )
    }
}

impl variant_00fe {
    #[inline]
    pub unsafe fn __Cr_ctor_variant_00fe_ref_b09a4(this: *mut Self, p1: *const Self) {
        __impl_e2d6::__variant_detail_ctor___impl_e2d6_ref_3e03f(&raw mut (*this).__impl_, &raw const (*p1).__impl_);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_variant_00fe_ref_5fe48(this: *mut Self, p1: *mut Self) {
        __impl_e2d6::__variant_detail_ctor___impl_e2d6_ref_e4bc3(&raw mut (*this).__impl_, &raw mut (*p1).__impl_);
    }

    #[inline]
    pub unsafe fn ctor_0_942a(this: *mut Self, p1: in_place_index_t<0>, __args: *mut tuple_4b37) {
        __impl_e2d6::ctor_in_place_index_t_0(&raw mut (*this).__impl_, in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn ctor_1_28e5(this: *mut Self, p1: in_place_index_t<1>, __args: *mut __Cr_tuple_39ed7<list_c801>) {
        __impl_e2d6::ctor_in_place_index_t_1_tuple_a178_ref(&raw mut (*this).__impl_, in_place_index_1, __args);
    }

    #[inline]
    pub unsafe fn new_2_c8ba(p1: in_place_index_t<2>, __args: *mut __Cr_tuple_39ed7<tuple_f893>) -> Self {
        Self {
            _empty: [0; 8],
            __impl_: __impl_e2d6::new_in_place_index_t_2_tuple_07ea_ref(in_place_index_2, __args),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_8283d(this: *mut Self) {
        __impl_e2d6::__variant_detail_dtor_924bd(&raw mut (*this).__impl_);
    }
}

impl variant_37e9 {
    #[inline]
    pub unsafe fn __Cr_ctor_variant_37e9_ref_5773c(this: *mut Self, p1: *const Self) {
        __impl_5f4a::__variant_detail_ctor___impl_5f4a_ref_73ec4(&raw mut (*this).__impl_, &raw const (*p1).__impl_);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_variant_37e9_ref_4c451(this: *mut Self, p1: *mut Self) {
        __impl_5f4a::__variant_detail_ctor___impl_5f4a_ref_2db2f(&raw mut (*this).__impl_, &raw mut (*p1).__impl_);
    }

    #[inline]
    pub unsafe fn ctor_0_a8bc(this: *mut Self, p1: in_place_index_t<0>, __args: *mut tuple_7018) {
        __impl_5f4a::ctor_in_place_index_t_0(&raw mut (*this).__impl_, in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn ctor_1_74df(this: *mut Self, p1: in_place_index_t<1>, __args: *mut tuple_7018) {
        __impl_5f4a::ctor_in_place_index_t_1(&raw mut (*this).__impl_, in_place_index_1, __args);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_91a2f(this: *mut Self) { __impl_5f4a::dtor(&raw mut (*this).__impl_); }

    #[inline]
    pub unsafe fn emplace_0_92ea(this: *mut Self, __args: *mut tuple_7018) -> *mut tuple_7018 {
        __assignment_60f8::__emplace_0_dd47(&raw mut (*this).__impl_.base.base.base, __args)
    }

    #[inline]
    pub unsafe fn emplace_1_72ee(this: *mut Self, __args: *mut tuple_7018) -> *mut tuple_7018 {
        __assignment_60f8::__emplace_1_e5b4(&raw mut (*this).__impl_.base.base.base, __args)
    }

    #[inline]
    pub unsafe fn __Cr_valueless_by_exception_const_cfc53(this: *const Self) -> bool {
        __base_1_9fc3::__variant_detail_valueless_by_exception_const_45167(
            &raw const (*this).__impl_.base.base.base.base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn __Cr_index_const_791c8(this: *const Self) -> usize {
        __base_1_9fc3::__variant_detail_index_const_ed213(
            &raw const (*this).__impl_.base.base.base.base.base.base.base.base,
        )
    }
}

impl variant_FunctionType_a37b {
    #[inline]
    pub unsafe fn __Cr_ctor_variant_FunctionType_a37b_ref_57f9c(this: *mut Self, p1: *const Self) {
        __impl_FunctionType_e8f2::__variant_detail_ctor___impl_FunctionType_e8f2_ref_0fd9d(
            &raw mut (*this).__impl_,
            &raw const (*p1).__impl_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_variant_FunctionType_a37b_ref_efe21(this: *mut Self, p1: *mut Self) {
        __impl_FunctionType_e8f2::__variant_detail_ctor___impl_FunctionType_e8f2_ref_0d368(
            &raw mut (*this).__impl_,
            &raw mut (*p1).__impl_,
        );
    }

    #[inline]
    pub unsafe fn new_0_FunctionType_dd09(p1: in_place_index_t<0>, __args: *mut FunctionType) -> Self {
        Self {
            _empty: [0; 8],
            __impl_: __impl_FunctionType_e8f2::new_FunctionType_ref(in_place_index_0, __args),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_1_StructType_i32_StructType_0(p1: in_place_index_t<1>, __args: *mut StructType) -> Self {
        Self {
            _empty: [0; 8],
            __impl_: __impl_FunctionType_e8f2::new_in_place_index_t_1_StructType_ref(in_place_index_1, __args),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_2_ArrayType_i32_ArrayType_0(p1: in_place_index_t<2>, __args: *mut ArrayType) -> Self {
        Self {
            _empty: [0; 8],
            __impl_: __impl_FunctionType_e8f2::new_in_place_index_t_2_ArrayType_ref(in_place_index_2, __args),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a87dc(this: *mut Self) {
        __impl_FunctionType_e8f2::__variant_detail_dtor_3acac(&raw mut (*this).__impl_);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        __impl_FunctionType_e8f2::op_assign___impl_FunctionType_e8f2_ref(
            &raw mut (*this).__impl_,
            &raw mut (*p1).__impl_,
        );
        this
    }
}

impl variant_NumType_RefType {
    #[inline]
    pub unsafe fn new_NumType_0_0_0_NumType_0_0(__arg: NumType) -> Self {
        Self {
            _empty: [0; 4],
            __impl_: __impl_NumType_RefType::__variant_detail_new_in_place_index_t_0_T_9265f(in_place_index_0, __arg),
        }
    }

    #[inline]
    pub unsafe fn new_0_NumType_i32_NumType_0(p1: in_place_index_t<0>, __args: NumType) -> Self {
        Self {
            _empty: [0; 4],
            __impl_: __impl_NumType_RefType::__variant_detail_new_in_place_index_t_0_T_9265f(in_place_index_0, __args),
        }
    }

    #[inline]
    pub unsafe fn new_1_RefType_i32_RefType_0(p1: in_place_index_t<1>, __args: *mut RefType) -> Self {
        Self {
            _empty: [0; 4],
            __impl_: __impl_NumType_RefType::__variant_detail_new_in_place_index_t_1_T_4cc75(in_place_index_1, __args),
        }
    }

    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __base_0_NumType_RefType::__variant_detail_valueless_by_exception_const_45167(
            &raw const (*this).__impl_.base.base.base.base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __base_0_NumType_RefType::__variant_detail_index_const_ed213(
            &raw const (*this).__impl_.base.base.base.base.base.base.base.base,
        )
    }
}

impl variant_i8_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn new_0_i8_i32_i8_0(p1: in_place_index_t<0>, __args: i8) -> Self {
        Self {
            __impl_: __impl_i8_ElementOfImplCorpusType::__variant_detail_new_in_place_index_t_0_T_9265f(
                in_place_index_0,
                __args,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_1_3622(p1: in_place_index_t<1>, __args: ElementOfImplCorpusType) -> Self {
        Self {
            __impl_: __impl_i8_ElementOfImplCorpusType::new_in_place_index_t_1_ElementOfImplCorpusType_ref(
                in_place_index_1,
                __args,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn emplace_0_i8_0_i8_0(this: *mut Self, __args: *mut i8) -> *mut i8 {
        __assignment_7f76::__emplace_0_i8(&raw mut (*this).__impl_.base.base.base, __args)
    }

    #[inline]
    pub unsafe fn emplace_1_df8a(
        this: *mut Self,
        __args: *mut ElementOfImplCorpusType,
    ) -> *mut ElementOfImplCorpusType {
        __assignment_7f76::__variant_detail___emplace_1_ElementOfImplCorpusType_ElementOfImplCorpusType_ref_926_8ba71(
            &raw mut (*this).__impl_.base.base.base,
            __args,
        )
    }
}

impl variant_ede0 {
    #[inline]
    pub unsafe fn new_0_6369(p1: in_place_index_t<0>, __args: ElementOfImplCorpusType) -> Self {
        Self {
            __impl_: __impl_a508::new_ElementOfImplCorpusType_ref(in_place_index_0, __args),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_1_7d6d(p1: in_place_index_t<1>, __args: ElementOfImplCorpusType) -> Self {
        Self {
            __impl_: __impl_a508::new_in_place_index_t_1_ElementOfImplCorpusType_ref(in_place_index_1, __args),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_2_c53b(p1: in_place_index_t<2>, __args: *mut tuple_cefd) -> Self {
        Self {
            __impl_: __impl_a508::new_in_place_index_t_2_tuple_cefd_ref(in_place_index_2, __args),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn emplace_0_7f4c(
        this: *mut Self,
        __args: *mut ElementOfImplCorpusType,
    ) -> *mut ElementOfImplCorpusType {
        __assignment_7871::__variant_detail___emplace_0_ElementOfImplCorpusType_ElementOfImplCorpusType_ref_926_2cc54(
            &raw mut (*this).__impl_.base.base.base,
            __args,
        )
    }

    #[inline]
    pub unsafe fn emplace_1_8cc0(
        this: *mut Self,
        __args: *mut ElementOfImplCorpusType,
    ) -> *mut ElementOfImplCorpusType {
        __assignment_7871::__variant_detail___emplace_1_ElementOfImplCorpusType_ElementOfImplCorpusType_ref_926_db464(
            &raw mut (*this).__impl_.base.base.base,
            __args,
        )
    }

    #[inline]
    pub unsafe fn emplace_2_655a(this: *mut Self, __args: *mut tuple_cefd) -> *mut tuple_cefd {
        __assignment_7871::__emplace_2_8083(&raw mut (*this).__impl_.base.base.base, __args)
    }

    #[inline]
    pub unsafe fn __Cr_valueless_by_exception_const_96a19(this: *const Self) -> bool {
        __base_0_af66::__variant_detail_valueless_by_exception_const_c258d(
            &raw const (*this).__impl_.base.base.base.base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn __Cr_index_const_8e5e9(this: *const Self) -> usize {
        __base_0_af66::__variant_detail_index_const_c46d1(
            &raw const (*this).__impl_.base.base.base.base.base.base.base.base,
        )
    }
}

impl variant_09ab {
    #[inline]
    pub unsafe fn new_0_5270(p1: in_place_index_t<0>, __args: __Cr_tuple_39ed7<usize>) -> Self {
        Self { _empty: [0; 8], __impl_: __impl_5eb5::new_tuple_ElementOfImplCorpusType_ref(in_place_index_0, __args) }
    }

    #[inline]
    pub unsafe fn new_1_9f6c(p1: in_place_index_t<1>, __args: *mut tuple_7caf) -> Self {
        Self { _empty: [0; 8], __impl_: __impl_5eb5::new_in_place_index_t_1_tuple_7caf_ref(in_place_index_1, __args) }
    }

    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __base_0_f023::__variant_detail_valueless_by_exception_const_45167(
            &raw const (*this).__impl_.base.base.base.base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __base_0_f023::__variant_detail_index_const_ed213(
            &raw const (*this).__impl_.base.base.base.base.base.base.base.base,
        )
    }
}

impl variant_1f78 {
    #[inline]
    pub unsafe fn new_0_fdf6(p1: in_place_index_t<0>, __args: *mut __Cr_tuple_39ed7<variant_09ab>) -> Self {
        Self { _empty: [0; 8], __impl_: __impl_bc6e::new_tuple_8365_ref(in_place_index_0, __args) }
    }

    #[inline]
    pub unsafe fn new_1_cd70(p1: in_place_index_t<1>, __args: __Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>) -> Self {
        Self {
            _empty: [0; 8],
            __impl_: __impl_bc6e::__variant_detail_new_in_place_index_t_1_T_87b19(in_place_index_1, __args),
        }
    }

    #[inline]
    pub unsafe fn emplace_0_e8f7(
        this: *mut Self,
        __args: *mut __Cr_tuple_39ed7<variant_09ab>,
    ) -> *mut __Cr_tuple_39ed7<variant_09ab> {
        __assignment_93cb::__emplace_0_b8dd(&raw mut (*this).__impl_.base.base.base, __args)
    }

    #[inline]
    pub unsafe fn emplace_1_c0ff(
        this: *mut Self,
        __args: *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>,
    ) -> *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>> {
        __assignment_93cb::__variant_detail___emplace_T_926_84a31(&raw mut (*this).__impl_.base.base.base, __args)
    }

    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __base_0_668b::__variant_detail_valueless_by_exception_const_45167(
            &raw const (*this).__impl_.base.base.base.base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __base_0_668b::__variant_detail_index_const_ed213(
            &raw const (*this).__impl_.base.base.base.base.base.base.base.base,
        )
    }
}

#[inline]
pub unsafe fn __generic_get_0_24ba(__v: *const variant_i8_ElementOfImplCorpusType) -> *const i8 {
    if !__Cr___holds_alternative_T_1340_39689::<i8, ElementOfImplCorpusType, __union_0_0_i8_ElementOfImplCorpusType, 0>(
        *__v,
    ) {
        if (*__v).__Cr_valueless_by_exception_const_75ea9() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_0_0d72(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_3bcc(__v: *const variant_CopyableAny_dc04) -> *const CopyableAny {
    if !__Cr___holds_alternative_T_1340_d75c1::<
        CopyableAny,
        CopyableAny,
        CopyableAny,
        CopyableAny,
        __union_1_0_CopyableAny_8e33,
        0,
    >(__v)
    {
        if variant_CopyableAny_dc04::__Cr_valueless_by_exception_const_52f93(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_0_8ec2(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_92e6(__v: *const variant_CopyableAny_f486) -> *const CopyableAny {
    if !__Cr___holds_alternative_T_1340_a5585::<
        CopyableAny,
        __Cr_tuple_39ed7<list_CopyableAny>,
        __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
        0,
    >(__v)
    {
        if variant_CopyableAny_f486::__Cr_valueless_by_exception_const_504b5(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__access___get_alt_T_495_48295::<
        CopyableAny,
        __Cr_tuple_39ed7<list_CopyableAny>,
        __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    >(__v))
    .__value
}

#[inline]
pub unsafe fn __generic_get_0_866b(__v: *const variant_ede0) -> *const ElementOfImplCorpusType {
    if !__holds_alternative_variant_ede0_ref::<0>(__v) {
        if variant_ede0::__Cr_valueless_by_exception_const_96a19(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_0_42c5(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_02d6(__v: *const variant_09ab) -> *const __Cr_tuple_39ed7<usize> {
    if !__holds_alternative_variant_09ab_ref::<0>(__v) {
        if variant_09ab::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_0_6ccd(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_d5d0(__v: *const variant_00fe) -> *const tuple_4b37 {
    if !__Cr___holds_alternative_T_1340_34c41::<
        tuple_4b37,
        __Cr_tuple_39ed7<list_c801>,
        __Cr_tuple_39ed7<tuple_f893>,
        __union_1_0_88a5,
        0,
    >(__v)
    {
        if variant_00fe::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_0_b654(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_6e77(__v: *const variant_37e9) -> *const tuple_7018 {
    if !__holds_alternative_variant_37e9_ref::<0>(__v) {
        if variant_37e9::__Cr_valueless_by_exception_const_cfc53(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_0_edd5(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_c022(__v: *const variant_1f78) -> *const __Cr_tuple_39ed7<variant_09ab> {
    if !__holds_alternative_variant_1f78_ref::<0>(__v) {
        if variant_1f78::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_0_a5e3(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_2271(__v: *const variant_FunctionType_a37b) -> *const FunctionType {
    if !__Cr___holds_alternative_T_1340_34c41::<FunctionType, StructType, ArrayType, __union_1_0_FunctionType_3b3d, 0>(
        __v,
    ) {
        if variant_FunctionType_a37b::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_0_adcc(__v)).__value
}

#[inline]
pub unsafe fn __Cr___generic_get_0_variant_NumType_RefType_ref_variant_NumType_RefType_ref_1350_68afb(
    __v: *const variant_NumType_RefType,
) -> *const NumType {
    if !__holds_alternative_variant_NumType_RefType_ref::<0>(__v) {
        if variant_NumType_RefType::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__access___get_alt_0_variant_NumType_RefType_ref_variant_NumType_RefType_ref_495_daf5e(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_a360(__v: *mut variant_i8_ElementOfImplCorpusType) -> *mut i8 {
    if !__Cr___holds_alternative_T_1340_39689::<i8, ElementOfImplCorpusType, __union_0_0_i8_ElementOfImplCorpusType, 0>(
        *__v,
    ) {
        if (*__v).__Cr_valueless_by_exception_const_75ea9() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__access___get_alt_T_495_62f2f::<i8, ElementOfImplCorpusType>(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_d859(__v: *mut variant_CopyableAny_dc04) -> *mut CopyableAny {
    if !__Cr___holds_alternative_T_1340_d75c1::<
        CopyableAny,
        CopyableAny,
        CopyableAny,
        CopyableAny,
        __union_1_0_CopyableAny_8e33,
        0,
    >(__v)
    {
        if variant_CopyableAny_dc04::__Cr_valueless_by_exception_const_52f93(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_0_67ce(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_b5c6(__v: *mut variant_CopyableAny_f486) -> *mut CopyableAny {
    if !__Cr___holds_alternative_T_1340_a5585::<
        CopyableAny,
        __Cr_tuple_39ed7<list_CopyableAny>,
        __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
        0,
    >(__v)
    {
        if variant_CopyableAny_f486::__Cr_valueless_by_exception_const_504b5(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_0_2c3d(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_60b1(__v: *mut variant_ede0) -> *mut ElementOfImplCorpusType {
    if !__holds_alternative_variant_ede0_ref::<0>(__v) {
        if variant_ede0::__Cr_valueless_by_exception_const_96a19(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_0_e757(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_9d00(__v: *mut variant_09ab) -> *mut __Cr_tuple_39ed7<usize> {
    if !__holds_alternative_variant_09ab_ref::<0>(__v) {
        if variant_09ab::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_0_e77c(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_c391(__v: *mut variant_00fe) -> *mut tuple_4b37 {
    if !__Cr___holds_alternative_T_1340_34c41::<
        tuple_4b37,
        __Cr_tuple_39ed7<list_c801>,
        __Cr_tuple_39ed7<tuple_f893>,
        __union_1_0_88a5,
        0,
    >(__v)
    {
        if variant_00fe::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_0_4c0b(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_d82a(__v: *mut variant_37e9) -> *mut tuple_7018 {
    if !__holds_alternative_variant_37e9_ref::<0>(__v) {
        if variant_37e9::__Cr_valueless_by_exception_const_cfc53(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_0_e912(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_1e9d(__v: *mut variant_1f78) -> *mut __Cr_tuple_39ed7<variant_09ab> {
    if !__holds_alternative_variant_1f78_ref::<0>(__v) {
        if variant_1f78::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_0_41f0(__v)).__value
}

#[inline]
pub unsafe fn __Cr___generic_get_0_variant_NumType_RefType_ref_variant_NumType_RefType_ref_1350_f7e9b(
    __v: *mut variant_NumType_RefType,
) -> *mut NumType {
    if !__holds_alternative_variant_NumType_RefType_ref::<0>(__v) {
        if variant_NumType_RefType::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__access___get_alt_0_variant_NumType_RefType_ref_variant_NumType_RefType_ref_495_10a2c(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_8d45(__v: *const variant_i8_ElementOfImplCorpusType) -> *const ElementOfImplCorpusType {
    if !__Cr___holds_alternative_T_1340_39689::<i8, ElementOfImplCorpusType, __union_0_0_i8_ElementOfImplCorpusType, 1>(
        *__v,
    ) {
        if (*__v).__Cr_valueless_by_exception_const_75ea9() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_1_74a7(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_8aba(__v: *const variant_CopyableAny_dc04) -> *const CopyableAny {
    if !__Cr___holds_alternative_T_1340_d75c1::<
        CopyableAny,
        CopyableAny,
        CopyableAny,
        CopyableAny,
        __union_1_0_CopyableAny_8e33,
        1,
    >(__v)
    {
        if variant_CopyableAny_dc04::__Cr_valueless_by_exception_const_52f93(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_1_ff85(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_f8d6(__v: *const variant_ede0) -> *const ElementOfImplCorpusType {
    if !__holds_alternative_variant_ede0_ref::<1>(__v) {
        if variant_ede0::__Cr_valueless_by_exception_const_96a19(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_1_5f34(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_9241(__v: *const variant_09ab) -> *const tuple_7caf {
    if !__holds_alternative_variant_09ab_ref::<1>(__v) {
        if variant_09ab::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_1_9593(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_e274(__v: *const variant_00fe) -> *const __Cr_tuple_39ed7<list_c801> {
    if !__Cr___holds_alternative_T_1340_34c41::<
        tuple_4b37,
        __Cr_tuple_39ed7<list_c801>,
        __Cr_tuple_39ed7<tuple_f893>,
        __union_1_0_88a5,
        1,
    >(__v)
    {
        if variant_00fe::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_1_85c0(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_3e5a(__v: *const variant_37e9) -> *const tuple_7018 {
    if !__holds_alternative_variant_37e9_ref::<1>(__v) {
        if variant_37e9::__Cr_valueless_by_exception_const_cfc53(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_1_89aa(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_3b92(__v: *const variant_1f78) -> *const __Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>> {
    if !__holds_alternative_variant_1f78_ref::<1>(__v) {
        if variant_1f78::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_1_6d21(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_c61e(__v: *const variant_FunctionType_a37b) -> *const StructType {
    if !__Cr___holds_alternative_T_1340_34c41::<FunctionType, StructType, ArrayType, __union_1_0_FunctionType_3b3d, 1>(
        __v,
    ) {
        if variant_FunctionType_a37b::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_1_6c4d(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_variant_NumType_RefType_ref(__v: *const variant_NumType_RefType) -> *const RefType {
    if !__holds_alternative_variant_NumType_RefType_ref::<1>(__v) {
        if variant_NumType_RefType::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__access___get_alt_1_variant_NumType_RefType_ref_variant_NumType_RefType_ref_495_d19fb(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_bf4b(__v: *mut variant_i8_ElementOfImplCorpusType) -> *mut ElementOfImplCorpusType {
    if !__Cr___holds_alternative_T_1340_39689::<i8, ElementOfImplCorpusType, __union_0_0_i8_ElementOfImplCorpusType, 1>(
        *__v,
    ) {
        if (*__v).__Cr_valueless_by_exception_const_75ea9() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__access___get_alt_T_495_7083d::<i8, ElementOfImplCorpusType>(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_d550(__v: *mut variant_CopyableAny_dc04) -> *mut CopyableAny {
    if !__Cr___holds_alternative_T_1340_d75c1::<
        CopyableAny,
        CopyableAny,
        CopyableAny,
        CopyableAny,
        __union_1_0_CopyableAny_8e33,
        1,
    >(__v)
    {
        if variant_CopyableAny_dc04::__Cr_valueless_by_exception_const_52f93(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_126e(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_fcb9(__v: *mut variant_ede0) -> *mut ElementOfImplCorpusType {
    if !__holds_alternative_variant_ede0_ref::<1>(__v) {
        if variant_ede0::__Cr_valueless_by_exception_const_96a19(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_9995(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_738e(__v: *mut variant_monostate_usize_0d8c) -> *mut usize {
    if !__holds_alternative_variant_monostate_usize_0d8c_ref::<1>(__v) {
        if variant_monostate_usize_0d8c::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_22a0(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_2b51(__v: *mut variant_09ab) -> *mut tuple_7caf {
    if !__holds_alternative_variant_09ab_ref::<1>(__v) {
        if variant_09ab::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_aaac(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_5d3b(__v: *mut variant_00fe) -> *mut __Cr_tuple_39ed7<list_c801> {
    if !__Cr___holds_alternative_T_1340_34c41::<
        tuple_4b37,
        __Cr_tuple_39ed7<list_c801>,
        __Cr_tuple_39ed7<tuple_f893>,
        __union_1_0_88a5,
        1,
    >(__v)
    {
        if variant_00fe::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_d296(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_eea0(__v: *mut variant_37e9) -> *mut tuple_7018 {
    if !__holds_alternative_variant_37e9_ref::<1>(__v) {
        if variant_37e9::__Cr_valueless_by_exception_const_cfc53(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_0189(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_02e7(__v: *mut variant_1f78) -> *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>> {
    if !__holds_alternative_variant_1f78_ref::<1>(__v) {
        if variant_1f78::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_2633(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_2_4a2e(__v: *const variant_CopyableAny_dc04) -> *const CopyableAny {
    if !__Cr___holds_alternative_T_1340_d75c1::<
        CopyableAny,
        CopyableAny,
        CopyableAny,
        CopyableAny,
        __union_1_0_CopyableAny_8e33,
        2,
    >(__v)
    {
        if variant_CopyableAny_dc04::__Cr_valueless_by_exception_const_52f93(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_2_eee6(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_2_4880(__v: *const variant_ede0) -> *const tuple_cefd {
    if !__holds_alternative_variant_ede0_ref::<2>(__v) {
        if variant_ede0::__Cr_valueless_by_exception_const_96a19(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_2_6ab3(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_2_c88d(__v: *const variant_00fe) -> *const __Cr_tuple_39ed7<tuple_f893> {
    if !__Cr___holds_alternative_T_1340_34c41::<
        tuple_4b37,
        __Cr_tuple_39ed7<list_c801>,
        __Cr_tuple_39ed7<tuple_f893>,
        __union_1_0_88a5,
        2,
    >(__v)
    {
        if variant_00fe::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_2_8879(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_2_83f0(__v: *const variant_FunctionType_a37b) -> *const ArrayType {
    if !__Cr___holds_alternative_T_1340_34c41::<FunctionType, StructType, ArrayType, __union_1_0_FunctionType_3b3d, 2>(
        __v,
    ) {
        if variant_FunctionType_a37b::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_2_81bc(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_2_ba6c(__v: *mut variant_CopyableAny_dc04) -> *mut CopyableAny {
    if !__Cr___holds_alternative_T_1340_d75c1::<
        CopyableAny,
        CopyableAny,
        CopyableAny,
        CopyableAny,
        __union_1_0_CopyableAny_8e33,
        2,
    >(__v)
    {
        if variant_CopyableAny_dc04::__Cr_valueless_by_exception_const_52f93(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_2_d5f1(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_2_11be(__v: *mut variant_ede0) -> *mut tuple_cefd {
    if !__holds_alternative_variant_ede0_ref::<2>(__v) {
        if variant_ede0::__Cr_valueless_by_exception_const_96a19(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_2_a2a7(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_2_07e4(__v: *mut variant_monostate_usize_0d8c) -> *mut f64 {
    if !__holds_alternative_variant_monostate_usize_0d8c_ref::<2>(__v) {
        if variant_monostate_usize_0d8c::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_2_cd78(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_2_8a40(__v: *mut variant_00fe) -> *mut __Cr_tuple_39ed7<tuple_f893> {
    if !__Cr___holds_alternative_T_1340_34c41::<
        tuple_4b37,
        __Cr_tuple_39ed7<list_c801>,
        __Cr_tuple_39ed7<tuple_f893>,
        __union_1_0_88a5,
        2,
    >(__v)
    {
        if variant_00fe::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_2_97e3(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_3_f884(__v: *const variant_CopyableAny_dc04) -> *const CopyableAny {
    if !__Cr___holds_alternative_T_1340_d75c1::<
        CopyableAny,
        CopyableAny,
        CopyableAny,
        CopyableAny,
        __union_1_0_CopyableAny_8e33,
        3,
    >(__v)
    {
        if variant_CopyableAny_dc04::__Cr_valueless_by_exception_const_52f93(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_3_159a(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_3_214b(__v: *mut variant_CopyableAny_dc04) -> *mut CopyableAny {
    if !__Cr___holds_alternative_T_1340_d75c1::<
        CopyableAny,
        CopyableAny,
        CopyableAny,
        CopyableAny,
        __union_1_0_CopyableAny_8e33,
        3,
    >(__v)
    {
        if variant_CopyableAny_dc04::__Cr_valueless_by_exception_const_52f93(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_3_b7a7(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_3_36c4(__v: *mut variant_monostate_usize_0d8c) -> *mut basic_string<i8> {
    if !__holds_alternative_variant_monostate_usize_0d8c_ref::<3>(__v) {
        if variant_monostate_usize_0d8c::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_3_07df(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_4_5381(__v: *mut variant_monostate_usize_0d8c) -> *mut vector_IRObject {
    if !__holds_alternative_variant_monostate_usize_0d8c_ref::<4>(__v) {
        if variant_monostate_usize_0d8c::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_4_b219(__v)).__value
}

#[inline]
pub unsafe fn get_0_i8_ElementOfImplCorpusType(__v: *mut variant_i8_ElementOfImplCorpusType) -> *mut i8 {
    __generic_get_0_a360(__v)
}

#[inline]
pub unsafe fn get_0_CopyableAny_9bd5(__v: *mut variant_CopyableAny_dc04) -> *mut CopyableAny {
    __generic_get_0_d859(__v)
}

#[inline]
pub unsafe fn get_0_CopyableAny_d3b7(__v: *mut variant_CopyableAny_f486) -> *mut CopyableAny {
    __generic_get_0_b5c6(__v)
}

#[inline]
pub unsafe fn get_0_a7ee(__v: *mut variant_ede0) -> *mut ElementOfImplCorpusType { __generic_get_0_60b1(__v) }

#[inline]
pub unsafe fn get_0_09eb(__v: *mut variant_09ab) -> *mut __Cr_tuple_39ed7<usize> { __generic_get_0_9d00(__v) }

#[inline]
pub unsafe fn get_0_b461(__v: *mut variant_00fe) -> *mut tuple_4b37 { __generic_get_0_c391(__v) }

#[inline]
pub unsafe fn get_0_dfc6(__v: *mut variant_37e9) -> *mut tuple_7018 { __generic_get_0_d82a(__v) }

#[inline]
pub unsafe fn get_0_d487(__v: *mut variant_1f78) -> *mut __Cr_tuple_39ed7<variant_09ab> { __generic_get_0_1e9d(__v) }

#[inline]
pub unsafe fn get_0_NumType_RefType(__v: *mut variant_NumType_RefType) -> *mut NumType {
    __Cr___generic_get_0_variant_NumType_RefType_ref_variant_NumType_RefType_ref_1350_f7e9b(__v)
}

#[inline]
pub unsafe fn get_1_i8_ElementOfImplCorpusType(
    __v: *mut variant_i8_ElementOfImplCorpusType,
) -> *mut ElementOfImplCorpusType {
    __generic_get_1_bf4b(__v)
}

#[inline]
pub unsafe fn get_1_CopyableAny_5b2f(__v: *mut variant_CopyableAny_dc04) -> *mut CopyableAny {
    __generic_get_1_d550(__v)
}

#[inline]
pub unsafe fn get_1_5438(__v: *mut variant_ede0) -> *mut ElementOfImplCorpusType { __generic_get_1_fcb9(__v) }

#[inline]
pub unsafe fn get_1_monostate_40f5(__v: *mut variant_monostate_usize_0d8c) -> *mut usize { __generic_get_1_738e(__v) }

#[inline]
pub unsafe fn get_1_c0e3(__v: *mut variant_09ab) -> *mut tuple_7caf { __generic_get_1_2b51(__v) }

#[inline]
pub unsafe fn get_1_61b6(__v: *mut variant_00fe) -> *mut __Cr_tuple_39ed7<list_c801> { __generic_get_1_5d3b(__v) }

#[inline]
pub unsafe fn get_1_e70a(__v: *mut variant_37e9) -> *mut tuple_7018 { __generic_get_1_eea0(__v) }

#[inline]
pub unsafe fn get_1_8d26(__v: *mut variant_1f78) -> *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>> {
    __generic_get_1_02e7(__v)
}

#[inline]
pub unsafe fn get_2_CopyableAny_8738(__v: *mut variant_CopyableAny_dc04) -> *mut CopyableAny {
    __generic_get_2_ba6c(__v)
}

#[inline]
pub unsafe fn get_2_21bd(__v: *mut variant_ede0) -> *mut tuple_cefd { __generic_get_2_11be(__v) }

#[inline]
pub unsafe fn get_2_monostate_bda9(__v: *mut variant_monostate_usize_0d8c) -> *mut f64 { __generic_get_2_07e4(__v) }

#[inline]
pub unsafe fn get_2_e3d3(__v: *mut variant_00fe) -> *mut __Cr_tuple_39ed7<tuple_f893> { __generic_get_2_8a40(__v) }

#[inline]
pub unsafe fn get_3_CopyableAny_0ef2(__v: *mut variant_CopyableAny_dc04) -> *mut CopyableAny {
    __generic_get_3_214b(__v)
}

#[inline]
pub unsafe fn get_3_monostate_da32(__v: *mut variant_monostate_usize_0d8c) -> *mut basic_string<i8> {
    __generic_get_3_36c4(__v)
}

#[inline]
pub unsafe fn get_4_monostate_8b5e(__v: *mut variant_monostate_usize_0d8c) -> *mut vector_IRObject {
    __generic_get_4_5381(__v)
}

#[inline]
pub unsafe fn get_0_i8_ElementOfImplCorpusType_1378(__v: *const variant_i8_ElementOfImplCorpusType) -> *const i8 {
    __generic_get_0_24ba(__v)
}

#[inline]
pub unsafe fn get_0_CopyableAny_fa7a(__v: *const variant_CopyableAny_dc04) -> *const CopyableAny {
    __generic_get_0_3bcc(__v)
}

#[inline]
pub unsafe fn get_0_CopyableAny_7171(__v: *const variant_CopyableAny_f486) -> *const CopyableAny {
    __generic_get_0_92e6(__v)
}

#[inline]
pub unsafe fn get_0_86fa(__v: *const variant_ede0) -> *const ElementOfImplCorpusType { __generic_get_0_866b(__v) }

#[inline]
pub unsafe fn get_0_96e7(__v: *const variant_09ab) -> *const __Cr_tuple_39ed7<usize> { __generic_get_0_02d6(__v) }

#[inline]
pub unsafe fn get_0_5dc2(__v: *const variant_00fe) -> *const tuple_4b37 { __generic_get_0_d5d0(__v) }

#[inline]
pub unsafe fn get_0_56a9(__v: *const variant_37e9) -> *const tuple_7018 { __generic_get_0_6e77(__v) }

#[inline]
pub unsafe fn get_0_e767(__v: *const variant_1f78) -> *const __Cr_tuple_39ed7<variant_09ab> {
    __generic_get_0_c022(__v)
}

#[inline]
pub unsafe fn get_0_FunctionType_da84(__v: *const variant_FunctionType_a37b) -> *const FunctionType {
    __generic_get_0_2271(__v)
}

#[inline]
pub unsafe fn get_0_NumType_RefType_1378(__v: *const variant_NumType_RefType) -> *const NumType {
    __Cr___generic_get_0_variant_NumType_RefType_ref_variant_NumType_RefType_ref_1350_68afb(__v)
}

#[inline]
pub unsafe fn get_1_i8_ElementOfImplCorpusType_1378(
    __v: *const variant_i8_ElementOfImplCorpusType,
) -> *const ElementOfImplCorpusType {
    __generic_get_1_8d45(__v)
}

#[inline]
pub unsafe fn get_1_CopyableAny_e6b4(__v: *const variant_CopyableAny_dc04) -> *const CopyableAny {
    __generic_get_1_8aba(__v)
}

#[inline]
pub unsafe fn get_1_29e2(__v: *const variant_ede0) -> *const ElementOfImplCorpusType { __generic_get_1_f8d6(__v) }

#[inline]
pub unsafe fn get_1_5b72(__v: *const variant_09ab) -> *const tuple_7caf { __generic_get_1_9241(__v) }

#[inline]
pub unsafe fn get_1_1c26(__v: *const variant_00fe) -> *const __Cr_tuple_39ed7<list_c801> { __generic_get_1_e274(__v) }

#[inline]
pub unsafe fn get_1_3809(__v: *const variant_37e9) -> *const tuple_7018 { __generic_get_1_3e5a(__v) }

#[inline]
pub unsafe fn get_1_cbca(__v: *const variant_1f78) -> *const __Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>> {
    __generic_get_1_3b92(__v)
}

#[inline]
pub unsafe fn get_1_FunctionType_2adc(__v: *const variant_FunctionType_a37b) -> *const StructType {
    __generic_get_1_c61e(__v)
}

#[inline]
pub unsafe fn get_1_NumType_RefType(__v: *const variant_NumType_RefType) -> *const RefType {
    __generic_get_1_variant_NumType_RefType_ref(__v)
}

#[inline]
pub unsafe fn get_2_CopyableAny_04f2(__v: *const variant_CopyableAny_dc04) -> *const CopyableAny {
    __generic_get_2_4a2e(__v)
}

#[inline]
pub unsafe fn get_2_9d0d(__v: *const variant_ede0) -> *const tuple_cefd { __generic_get_2_4880(__v) }

#[inline]
pub unsafe fn get_2_5680(__v: *const variant_00fe) -> *const __Cr_tuple_39ed7<tuple_f893> { __generic_get_2_c88d(__v) }

#[inline]
pub unsafe fn get_2_FunctionType_dbe6(__v: *const variant_FunctionType_a37b) -> *const ArrayType {
    __generic_get_2_83f0(__v)
}

#[inline]
pub unsafe fn get_3_CopyableAny_505c(__v: *const variant_CopyableAny_dc04) -> *const CopyableAny {
    __generic_get_3_f884(__v)
}

#[inline]
pub unsafe fn get_f64_monostate_555e(__v: *mut variant_monostate_usize_0d8c) -> *mut f64 { get_2_monostate_bda9(__v) }

#[inline]
pub unsafe fn get_string_monostate_5b5a(__v: *mut variant_monostate_usize_0d8c) -> *mut basic_string<i8> {
    get_3_monostate_da32(__v)
}

#[inline]
pub unsafe fn get_vector_Edge_6c68(__v: *mut variant_monostate_0335) -> *mut __Cr_vector_Edge_d92ad {
    __Cr_get_T_1362_0bc79::<monostate, __Cr_vector_Edge_d92ad, vector_ASTNode>(__v)
}

#[inline]
pub unsafe fn get_vector_ASTNode_5f90(__v: *mut variant_monostate_0335) -> *mut vector_ASTNode {
    __Cr_get_T_1362_c6f39::<monostate, __Cr_vector_Edge_d92ad, vector_ASTNode>(__v)
}

#[inline]
pub unsafe fn get_vector_IRObject_d9f3(__v: *mut variant_monostate_usize_0d8c) -> *mut vector_IRObject {
    get_4_monostate_8b5e(__v)
}

#[inline]
pub unsafe fn get_usize_monostate_3a78(__v: *mut variant_monostate_usize_0d8c) -> *mut usize {
    get_1_monostate_40f5(__v)
}

#[inline]
pub unsafe fn get_NumType_NumType_RefType(__v: *mut variant_NumType_RefType) -> *mut NumType {
    get_0_NumType_RefType(__v)
}

#[inline]
pub unsafe fn get_vector_Edge_29ec(__v: *const variant_monostate_0335) -> *const __Cr_vector_Edge_d92ad {
    __Cr_get_T_1378_a4a37::<monostate, __Cr_vector_Edge_d92ad, vector_ASTNode>(__v)
}

#[inline]
pub unsafe fn get_vector_ASTNode_ed5d(__v: *const variant_monostate_0335) -> *const vector_ASTNode {
    __Cr_get_T_1378_52a39::<monostate, __Cr_vector_Edge_d92ad, vector_ASTNode>(__v)
}

#[inline]
pub unsafe fn get_GenericKind_GenericKind_u32(__v: *const variant_GenericKind_u32) -> *const GenericKind {
    __Cr_get_T_1378_1c6b7::<GenericKind, u32>(__v)
}

#[inline]
pub unsafe fn get_ArrayType_6b9b(__v: *const variant_FunctionType_a37b) -> *const ArrayType {
    get_2_FunctionType_dbe6(__v)
}

#[inline]
pub unsafe fn get_FunctionType_8008(__v: *const variant_FunctionType_a37b) -> *const FunctionType {
    get_0_FunctionType_da84(__v)
}

#[inline]
pub unsafe fn get_StructType_0d4b(__v: *const variant_FunctionType_a37b) -> *const StructType {
    get_1_FunctionType_2adc(__v)
}

#[inline]
pub unsafe fn __generic_get_if_1_496b(__v: *const variant_monostate_usize_0d8c) -> *const usize {
    if !__v.is_null() && __holds_alternative_variant_monostate_usize_0d8c_ref::<1>(__v) {
        &raw const (*__access___variant::__get_alt_1_3c1d(__v)).__value
    } else {
        std::ptr::null::<usize>()
    }
}

#[inline]
pub unsafe fn __generic_get_if_1_const_variant_GenericKind_u32(__v: *const variant_GenericKind_u32) -> *const u32 {
    if !__v.is_null() && __Cr___holds_alternative_T_1340_39689::<GenericKind, u32, __union_0_0_GenericKind_u32, 1>(*__v)
    {
        &raw const (*__access___variant::__access___get_alt_T_495_a7427::<GenericKind, u32>(__v)).__value
    } else {
        std::ptr::null::<u32>()
    }
}

#[inline]
pub unsafe fn __generic_get_if_1_const_variant_NumType_RefType(__v: *const variant_NumType_RefType) -> *const RefType {
    if !__v.is_null() && __holds_alternative_variant_NumType_RefType_ref::<1>(__v) {
        &raw const (*__access___variant::__access___get_alt_1_variant_NumType_RefType_ref_variant_NumType_RefType_ref_495_d19fb(__v)).__value
    } else {
        std::ptr::null::<RefType>()
    }
}

#[inline]
pub unsafe fn __generic_get_if_1_variant_GenericKind_u32(__v: *mut variant_GenericKind_u32) -> *mut u32 {
    if !__v.is_null() && __Cr___holds_alternative_T_1340_39689::<GenericKind, u32, __union_0_0_GenericKind_u32, 1>(*__v)
    {
        &raw mut (*__access___variant::__access___get_alt_T_495_c5d53::<GenericKind, u32>(__v)).__value
    } else {
        std::ptr::null_mut::<u32>()
    }
}

#[inline]
pub unsafe fn __generic_get_if_1_variant_NumType_RefType(__v: *mut variant_NumType_RefType) -> *mut RefType {
    if !__v.is_null() && __holds_alternative_variant_NumType_RefType_ref::<1>(__v) {
        &raw mut (*__access___variant::__access___get_alt_1_variant_NumType_RefType_ref_variant_NumType_RefType_ref_495_ecc7d(__v)).__value
    } else {
        std::ptr::null_mut::<RefType>()
    }
}

#[inline]
pub unsafe fn __generic_get_if_2_f2ea(__v: *const variant_monostate_usize_0d8c) -> *const f64 {
    if !__v.is_null() && __holds_alternative_variant_monostate_usize_0d8c_ref::<2>(__v) {
        &raw const (*__access___variant::__get_alt_2_6e90(__v)).__value
    } else {
        std::ptr::null::<f64>()
    }
}

#[inline]
pub unsafe fn __generic_get_if_3_631b(__v: *const variant_monostate_usize_0d8c) -> *const basic_string<i8> {
    if !__v.is_null() && __holds_alternative_variant_monostate_usize_0d8c_ref::<3>(__v) {
        &raw const (*__access___variant::__get_alt_3_34e9(__v)).__value
    } else {
        std::ptr::null::<basic_string<i8>>()
    }
}

#[inline]
pub unsafe fn __generic_get_if_4_0c1a(__v: *const variant_monostate_usize_0d8c) -> *const vector_IRObject {
    if !__v.is_null() && __holds_alternative_variant_monostate_usize_0d8c_ref::<4>(__v) {
        &raw const (*__access___variant::__get_alt_4_1140(__v)).__value
    } else {
        std::ptr::null::<vector_IRObject>()
    }
}

#[inline]
pub unsafe fn get_if_1_GenericKind_u32(__v: *mut variant_GenericKind_u32) -> *mut u32 {
    __generic_get_if_1_variant_GenericKind_u32(__v)
}

#[inline]
pub unsafe fn get_if_1_NumType_RefType(__v: *mut variant_NumType_RefType) -> *mut RefType {
    __generic_get_if_1_variant_NumType_RefType(__v)
}

#[inline]
pub unsafe fn get_if_1_monostate_e717(__v: *const variant_monostate_usize_0d8c) -> *const usize {
    __generic_get_if_1_496b(__v)
}

#[inline]
pub unsafe fn get_if_1_GenericKind_u32_1432(__v: *const variant_GenericKind_u32) -> *const u32 {
    __generic_get_if_1_const_variant_GenericKind_u32(__v)
}

#[inline]
pub unsafe fn get_if_1_NumType_RefType_1432(__v: *const variant_NumType_RefType) -> *const RefType {
    __generic_get_if_1_const_variant_NumType_RefType(__v)
}

#[inline]
pub unsafe fn get_if_2_monostate_1e65(__v: *const variant_monostate_usize_0d8c) -> *const f64 {
    __generic_get_if_2_f2ea(__v)
}

#[inline]
pub unsafe fn get_if_3_monostate_ee07(__v: *const variant_monostate_usize_0d8c) -> *const basic_string<i8> {
    __generic_get_if_3_631b(__v)
}

#[inline]
pub unsafe fn get_if_4_monostate_8b9c(__v: *const variant_monostate_usize_0d8c) -> *const vector_IRObject {
    __generic_get_if_4_0c1a(__v)
}

#[inline]
pub unsafe fn get_if_u32_GenericKind_u32(__v: *mut variant_GenericKind_u32) -> *mut u32 {
    get_if_1_GenericKind_u32(__v)
}

#[inline]
pub unsafe fn get_if_RefType_NumType_RefType(__v: *mut variant_NumType_RefType) -> *mut RefType {
    get_if_1_NumType_RefType(__v)
}

#[inline]
pub unsafe fn get_if_f64_monostate_ab77(__v: *const variant_monostate_usize_0d8c) -> *const f64 {
    get_if_2_monostate_1e65(__v)
}

#[inline]
pub unsafe fn get_if_string_monostate_92ff(__v: *const variant_monostate_usize_0d8c) -> *const basic_string<i8> {
    get_if_3_monostate_ee07(__v)
}

#[inline]
pub unsafe fn get_if_vector_IRObject_648c(__v: *const variant_monostate_usize_0d8c) -> *const vector_IRObject {
    get_if_4_monostate_8b9c(__v)
}

#[inline]
pub unsafe fn get_if_u32_GenericKind_u32_1445(__v: *const variant_GenericKind_u32) -> *const u32 {
    get_if_1_GenericKind_u32_1432(__v)
}

#[inline]
pub unsafe fn get_if_usize_monostate_ab4b(__v: *const variant_monostate_usize_0d8c) -> *const usize {
    get_if_1_monostate_e717(__v)
}

#[inline]
pub unsafe fn get_if_RefType_NumType_RefType_1445(__v: *const variant_NumType_RefType) -> *const RefType {
    get_if_1_NumType_RefType_1432(__v)
}

#[inline]
pub unsafe fn __Cr_visit_Lambda_ValType_ref_void_Lambda_ref_ValType_ref_1599_937d0(
    __visitor: *mut ValType_value_type_Lambda,
    __vs: *const ValType,
) -> ValueType {
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on_1 = variant_NumType_RefType::index(&raw const (*__vs).base);
    match on_1 {
        0 => {
            // New line required
            __Cr___invoke_Lambda_NumType_ref_Lambda_ref_NumType_ref_88_3b3ff(
                __visitor,
                (*__access___variant::__get_alt_0_ValType_ref(__vs)).__value,
            )
        }
        1 => {
            // New line required
            __Cr___invoke_Lambda_RefType_ref_Lambda_ref_RefType_ref_88_ea2cd(
                __visitor,
                &raw const (*__access___variant::__get_alt_1_ValType_ref(__vs)).__value,
            )
        }
        _ => {
            match on_1 {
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
pub unsafe fn __Cr_visit_Lambda_ValType_ref_void_Lambda_ref_ValType_ref_1599_3742f(
    __visitor: *mut ValType_Print_Lambda,
    __vs: *const ValType,
) {
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on_1 = variant_NumType_RefType::index(&raw const (*__vs).base);
    match on_1 {
        0 => {
            // New line required
            __Cr___invoke_Lambda_NumType_ref_Lambda_ref_NumType_ref_88_ef753(
                __visitor,
                &raw const (*__access___variant::__get_alt_0_ValType_ref(__vs)).__value,
            );
        }
        1 => {
            // New line required
            __Cr___invoke_Lambda_RefType_ref_Lambda_ref_RefType_ref_88_f4c86(
                __visitor,
                &raw const (*__access___variant::__get_alt_1_ValType_ref(__vs)).__value,
            );
        }
        _ => {
            match on_1 {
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
            __throw_bad_variant_access(c"std::visit: variant is valueless".as_ptr());
        }
    }
}

#[inline]
pub unsafe fn __Cr_visit_Lambda_ValType_ref_void_Lambda_ref_ValType_ref_1599_17a4f(
    __visitor: *mut FieldType_Print_Lambda,
    __vs: *const ValType,
) {
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on_1 = variant_NumType_RefType::index(&raw const (*__vs).base);
    match on_1 {
        0 => {
            // New line required
            __Cr___invoke_Lambda_NumType_ref_Lambda_ref_NumType_ref_88_1764f(
                __visitor,
                &raw const (*__access___variant::__get_alt_0_ValType_ref(__vs)).__value,
            );
        }
        1 => {
            // New line required
            __Cr___invoke_Lambda_RefType_ref_Lambda_ref_RefType_ref_88_8763d(
                __visitor,
                &raw const (*__access___variant::__get_alt_1_ValType_ref(__vs)).__value,
            );
        }
        _ => {
            match on_1 {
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
            __throw_bad_variant_access(c"std::visit: variant is valueless".as_ptr());
        }
    }
}

#[inline]
pub unsafe fn visit_Lambda_19bc(__visitor: *mut op_shl_Lambda, __vs: *const variant_FunctionType_a37b) {
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on_1 = variant_FunctionType_a37b::index(__vs);
    match on_1 {
        0 => {
            // New line required
            __Cr___invoke_Lambda_FunctionType_ref_Lambda_ref_FunctionType_ref_88_d37a2(
                __visitor,
                &raw const (*__access___variant::__get_alt_0_adcc(__vs)).__value,
            );
        }
        1 => {
            // New line required
            __Cr___invoke_Lambda_StructType_ref_Lambda_ref_StructType_ref_88_2f34c(
                __visitor,
                &raw const (*__access___variant::__get_alt_1_6c4d(__vs)).__value,
            );
        }
        2 => {
            // New line required
            __Cr___invoke_Lambda_ArrayType_ref_Lambda_ref_ArrayType_ref_88_08118(
                __visitor,
                &raw const (*__access___variant::__get_alt_2_81bc(__vs)).__value,
            );
        }
        _ => {
            match on_1 {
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
pub unsafe fn visit_Lambda_7b50(
    __visitor: *mut SubType_ref_type_kind_Lambda,
    __vs: *const variant_FunctionType_a37b,
) -> RefTypeKind {
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on_1 = variant_FunctionType_a37b::index(__vs);
    match on_1 {
        0 => {
            // New line required
            __Cr___invoke_Lambda_FunctionType_ref_Lambda_ref_FunctionType_ref_88_4da3d(
                __visitor,
                &raw const (*__access___variant::__get_alt_0_adcc(__vs)).__value,
            )
        }
        1 => {
            // New line required
            __Cr___invoke_Lambda_StructType_ref_Lambda_ref_StructType_ref_88_37692(
                __visitor,
                &raw const (*__access___variant::__get_alt_1_6c4d(__vs)).__value,
            )
        }
        2 => {
            // New line required
            __Cr___invoke_Lambda_ArrayType_ref_Lambda_ref_ArrayType_ref_88_0ff03(
                __visitor,
                &raw const (*__access___variant::__get_alt_2_81bc(__vs)).__value,
            )
        }
        _ => {
            match on_1 {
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
pub unsafe fn visit_Lambda_cd1f(__visitor: *mut SubType_Fixup_Lambda_447, __vs: *mut variant_FunctionType_a37b) {
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on_1 = variant_FunctionType_a37b::index(__vs);
    match on_1 {
        0 => {
            // New line required
            __Cr___invoke_Lambda_FunctionType_ref_Lambda_ref_FunctionType_ref_88_79bf2(
                __visitor,
                &raw mut (*__access___variant::__get_alt_0_1783(__vs)).__value,
            );
        }
        1 => {
            // New line required
            __Cr___invoke_Lambda_StructType_ref_Lambda_ref_StructType_ref_88_a0a41(
                __visitor,
                &raw mut (*__access___variant::__get_alt_1_b084(__vs)).__value,
            );
        }
        2 => {
            // New line required
            __Cr___invoke_Lambda_ArrayType_ref_Lambda_ref_ArrayType_ref_88_38ec8(
                __visitor,
                &raw mut (*__access___variant::__get_alt_2_1a86(__vs)).__value,
            );
        }
        _ => {
            match on_1 {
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
pub unsafe fn visit_Lambda_8fd1(__visitor: *mut SubType_Fixup_Lambda_456, __vs: *mut variant_FunctionType_a37b) {
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on_1 = variant_FunctionType_a37b::index(__vs);
    match on_1 {
        0 => {
            // New line required
            __Cr___invoke_Lambda_FunctionType_ref_Lambda_ref_FunctionType_ref_88_cbc63(
                __visitor,
                &raw mut (*__access___variant::__get_alt_0_1783(__vs)).__value,
            );
        }
        1 => {
            // New line required
            __Cr___invoke_Lambda_StructType_ref_Lambda_ref_StructType_ref_88_47def(
                __visitor,
                &raw mut (*__access___variant::__get_alt_1_b084(__vs)).__value,
            );
        }
        2 => {
            // New line required
            __Cr___invoke_Lambda_ArrayType_ref_Lambda_ref_ArrayType_ref_88_48e27(
                __visitor,
                &raw mut (*__access___variant::__get_alt_2_1a86(__vs)).__value,
            );
        }
        _ => {
            match on_1 {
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
pub unsafe fn visit_Lambda_44d1(
    __visitor: *mut SubType_CanonicalizeIndexes_Lambda,
    __vs: *mut variant_FunctionType_a37b,
) {
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on_1 = variant_FunctionType_a37b::index(__vs);
    match on_1 {
        0 => {
            // New line required
            __Cr___invoke_Lambda_FunctionType_ref_Lambda_ref_FunctionType_ref_88_83f8b(
                __visitor,
                &raw mut (*__access___variant::__get_alt_0_1783(__vs)).__value,
            );
        }
        1 => {
            // New line required
            __Cr___invoke_Lambda_StructType_ref_Lambda_ref_StructType_ref_88_8b86b(
                __visitor,
                &raw mut (*__access___variant::__get_alt_1_b084(__vs)).__value,
            );
        }
        2 => {
            // New line required
            __Cr___invoke_Lambda_ArrayType_ref_Lambda_ref_ArrayType_ref_88_744ff(
                __visitor,
                &raw mut (*__access___variant::__get_alt_2_1a86(__vs)).__value,
            );
        }
        _ => {
            match on_1 {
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
pub unsafe fn visit_Lambda_5b4b(__visitor: *mut SubType_BuildType_Lambda, __vs: *const variant_FunctionType_a37b) {
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on_1 = variant_FunctionType_a37b::index(__vs);
    match on_1 {
        0 => {
            // New line required
            __Cr___invoke_Lambda_FunctionType_ref_Lambda_ref_FunctionType_ref_88_b0ccb(
                __visitor,
                &raw const (*__access___variant::__get_alt_0_adcc(__vs)).__value,
            );
        }
        1 => {
            // New line required
            __Cr___invoke_Lambda_StructType_ref_Lambda_ref_StructType_ref_88_0aa1e(
                __visitor,
                &raw const (*__access___variant::__get_alt_1_6c4d(__vs)).__value,
            );
        }
        2 => {
            // New line required
            __Cr___invoke_Lambda_ArrayType_ref_Lambda_ref_ArrayType_ref_88_cfa33(
                __visitor,
                &raw const (*__access___variant::__get_alt_2_81bc(__vs)).__value,
            );
        }
        _ => {
            match on_1 {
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
pub unsafe fn visit_Lambda_b645(__visitor: *mut GroupElementByASTType_Lambda, __vs: *mut variant_monostate_0335) {
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on_1 = variant_monostate_0335::__Cr_index_const_c68d5(__vs);
    match on_1 {
        0 => {
            // New line required
        }
        1 => {
            // New line required
        }
        2 => {
            // New line required
            __Cr___invoke_Lambda_vector_ASTNode_ref_Lambda_ref_vector_ASTNode_ref_88_1d0d4(
                __visitor,
                &raw mut (*__access___variant::__access___get_alt_T_495_9e35b::<
                    monostate,
                    __Cr_vector_Edge_d92ad,
                    vector_ASTNode,
                >(__vs))
                .__value,
            );
        }
        _ => {
            match on_1 {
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
pub unsafe fn visit_Lambda_57a9(
    __visitor: *mut ASTNode_NodeCount_Lambda,
    __vs: *const variant_monostate_0335,
) -> usize {
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on_1 = variant_monostate_0335::__Cr_index_const_c68d5(__vs);
    match on_1 {
        0 => {
            // New line required
            __Cr___invoke_Lambda_ref_T_88_19dff::<monostate>(
                __visitor,
                (*__access___variant::__access___get_alt_T_495_48295::<
                    monostate,
                    __Cr_vector_Edge_d92ad,
                    vector_ASTNode,
                >(__vs))
                .__value,
            )
        }
        1 => {
            // New line required
            __Cr___invoke_Lambda_ref_T_88_19dff::<*const __Cr_vector_Edge_d92ad>(
                __visitor,
                &raw const (*__access___variant::__access___get_alt_T_495_944c9::<
                    monostate,
                    __Cr_vector_Edge_d92ad,
                    vector_ASTNode,
                >(__vs))
                .__value,
            )
        }
        2 => {
            // New line required
            __Cr___invoke_Lambda_vector_ASTNode_ref_Lambda_ref_vector_ASTNode_ref_88_7e0f3(
                __visitor,
                &raw const (*__access___variant::__access___get_alt_T_495_2a18f::<
                    monostate,
                    __Cr_vector_Edge_d92ad,
                    vector_ASTNode,
                >(__vs))
                .__value,
            )
        }
        _ => {
            match on_1 {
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
pub unsafe fn visit_9895(__visitor: *mut BinaryOutputVisitor, __vs: *const variant_monostate_usize_0d8c) {
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on_1 = variant_monostate_usize_0d8c::index(__vs);
    match on_1 {
        0 => {
            // New line required
            __invoke_d655(__visitor, (*__access___variant::__get_alt_0_42ca(__vs)).__value);
        }
        1 => {
            // New line required
            __invoke_BinaryOutputVisitor_usize_ref(__visitor, (*__access___variant::__get_alt_1_3c1d(__vs)).__value);
        }
        2 => {
            // New line required
            __invoke_BinaryOutputVisitor_f64_ref(__visitor, (*__access___variant::__get_alt_2_6e90(__vs)).__value);
        }
        3 => {
            // New line required
            __invoke_BinaryOutputVisitor_string_ref(
                __visitor,
                &raw const (*__access___variant::__get_alt_3_34e9(__vs)).__value,
            );
        }
        4 => {
            // New line required
            __invoke_fddd(__visitor, &raw const (*__access___variant::__get_alt_4_1140(__vs)).__value);
        }
        _ => {
            match on_1 {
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
pub unsafe fn visit_OutputVisitor_a8e4(__visitor: *mut OutputVisitor, __vs: *const variant_monostate_usize_0d8c) {
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on_1 = variant_monostate_usize_0d8c::index(__vs);
    match on_1 {
        0 => {
            // New line required
        }
        1 => {
            // New line required
            __invoke_OutputVisitor_usize_ref(__visitor, (*__access___variant::__get_alt_1_3c1d(__vs)).__value);
        }
        2 => {
            // New line required
            __invoke_OutputVisitor_f64_ref(__visitor, (*__access___variant::__get_alt_2_6e90(__vs)).__value);
        }
        3 => {
            // New line required
            __invoke_OutputVisitor_string_ref(
                __visitor,
                &raw const (*__access___variant::__get_alt_3_34e9(__vs)).__value,
            );
        }
        4 => {
            // New line required
            __invoke_OutputVisitor_3d38(__visitor, &raw const (*__access___variant::__get_alt_4_1140(__vs)).__value);
        }
        _ => {
            match on_1 {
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
