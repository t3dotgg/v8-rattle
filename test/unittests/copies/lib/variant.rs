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

use crate::include::v8_local_handle::Local_WasmModuleObject;
use crate::lib::__fwd::variant::variant_npos;
use crate::lib::__utility::in_place::{in_place, in_place_t};
use crate::lib::__variant::monostate::monostate;
use crate::lib::string::string;
use crate::lib::variant::{
    __access___base, __access___variant, __alt_0_Local_WasmModuleObject, __alt_0_monostate, __base_0_f6e5,
    __base___dispatcher_0, __base___dispatcher_0_0, __base___dispatcher_1, __base___dispatcher_1_1,
    __base___dispatcher_2_2, __impl_61cb, __throw_bad_variant_access, __union, __union_0_0_cb65, __union_0_2,
    __union_0_3, __union_1_2, __valueless_t, __visitation___base, variant_5f3a,
};
use crate::src::copies::lib::__utility::in_place::{
    in_place_index_0, in_place_index_1, in_place_index_2, in_place_index_3, in_place_index_t_0, in_place_index_t_1,
    in_place_index_t_2, in_place_index_t_3,
};
use crate::src::copies::lib::__vector::vector::{__Cr_vector_u16_afb8d, vector_u8};
use crate::src::regexp::regexp_flags::Flag;
use crate::src::wasm::value_type::{GenericKind, RefTypeKind, ValueType};
use crate::test_::unittests::copies::lib::__memory::construct_at::{
    __construct_at_0144, __construct_at_04e7, __construct_at_0506, __construct_at_093f, __construct_at_0b0d,
    __construct_at_0ebd, __construct_at_0fc9, __construct_at_107c, __construct_at_1094, __construct_at_10cd,
    __construct_at_1663, __construct_at_16e4, __construct_at_18f0, __construct_at_1faa, __construct_at_20d1,
    __construct_at_28c0, __construct_at_2a87, __construct_at_2ec4, __construct_at_2ef6, __construct_at_300c,
    __construct_at_3281, __construct_at_32aa, __construct_at_3384, __construct_at_3b8e, __construct_at_3d2c,
    __construct_at_45ef, __construct_at_48e4, __construct_at_4eba, __construct_at_50f2, __construct_at_5139,
    __construct_at_58c7, __construct_at_5c2b, __construct_at_5db9, __construct_at_5ea9, __construct_at_612d,
    __construct_at_625f, __construct_at_649d, __construct_at_6616, __construct_at_6de9, __construct_at_74d2,
    __construct_at_7e44, __construct_at_8122, __construct_at_8167, __construct_at_84aa, __construct_at_8653,
    __construct_at_885e, __construct_at_89ca, __construct_at_8b71, __construct_at_8c86, __construct_at_8d40,
    __construct_at_92b6, __construct_at_9332, __construct_at_93bf, __construct_at_93c1, __construct_at_9b85,
    __construct_at_9e41, __construct_at_9ef7, __construct_at_a033, __construct_at_a0df, __construct_at_a1dc,
    __construct_at_a24e, __construct_at_a498, __construct_at_a4af, __construct_at_a9ef, __construct_at_afce,
    __construct_at_b1aa, __construct_at_b8f0, __construct_at_c01d, __construct_at_c10f, __construct_at_c7a5,
    __construct_at_c7c3, __construct_at_cb18, __construct_at_cc91, __construct_at_d27d, __construct_at_d518,
    __construct_at_d56f, __construct_at_dc73, __construct_at_de23, __construct_at_e0c2, __construct_at_e52d,
    __construct_at_f08a, __construct_at_f65e, __construct_at_f71f, __construct_at_fe4f,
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
    __Cr___invoke_Lambda___alt_0_CopyableAny_ref_Lambda_ref___alt_0_CopyableAny_ref_88_458fc,
    __Cr___invoke_Lambda___alt_0_CopyableAny_ref_Lambda_ref___alt_0_CopyableAny_ref_88_65f09,
    __Cr___invoke_Lambda___alt_0_CopyableAny_ref_Lambda_ref___alt_0_CopyableAny_ref_88_8ec8e,
    __Cr___invoke_Lambda___alt_0_CopyableAny_ref_Lambda_ref___alt_0_CopyableAny_ref_88_e4cd6,
    __Cr___invoke_Lambda___alt_0_FunctionType_ref_Lambda_ref___alt_0_FunctionType_ref_88_0761d,
    __Cr___invoke_Lambda___alt_0_FunctionType_ref_Lambda_ref___alt_0_FunctionType_ref_88_5e97a,
    __Cr___invoke_Lambda___alt_0_monostate_Lambda_ref___alt_0_monostate_ref_88_95b89,
    __Cr___invoke_Lambda___alt_0_monostate_Lambda_ref___alt_0_monostate_ref_88_af0f0,
    __Cr___invoke_Lambda___alt_0_monostate_ref_Lambda_ref___alt_0_monostate_ref_88_66e8f,
    __Cr___invoke_Lambda___alt_0_monostate_ref_Lambda_ref___alt_0_monostate_ref_88_da0e5,
    __Cr___invoke_Lambda___alt_1_CopyableAny_ref_Lambda_ref___alt_1_CopyableAny_ref_88_29621,
    __Cr___invoke_Lambda___alt_1_CopyableAny_ref_Lambda_ref___alt_1_CopyableAny_ref_88_2dfc8,
    __Cr___invoke_Lambda___alt_1_StructType_ref_Lambda_ref___alt_1_StructType_ref_88_b48b8,
    __Cr___invoke_Lambda___alt_1_StructType_ref_Lambda_ref___alt_1_StructType_ref_88_d1cb8,
    __Cr___invoke_Lambda___alt_1_vector_Edge_ref_Lambda_ref___alt_1_vector_Edge_ref_88_7dd25,
    __Cr___invoke_Lambda___alt_1_vector_Edge_ref_Lambda_ref___alt_1_vector_Edge_ref_88_b3a2f,
    __Cr___invoke_Lambda___alt_2_CopyableAny_ref_Lambda_ref___alt_2_CopyableAny_ref_88_1201e,
    __Cr___invoke_Lambda___alt_2_CopyableAny_ref_Lambda_ref___alt_2_CopyableAny_ref_88_dc60b,
    __Cr___invoke_Lambda___alt_2_list_tuple_i8_Lambda_ref___alt_2_list_tuple_i8_ref_88_495ea,
    __Cr___invoke_Lambda___alt_2_list_tuple_i8_Lambda_ref___alt_2_list_tuple_i8_ref_88_9f488,
    __Cr___invoke_Lambda___alt_2_list_tuple_i8_ref_Lambda_ref___alt_2_list_tuple_i8_ref_88_0b603,
    __Cr___invoke_Lambda___alt_2_list_tuple_i8_ref_Lambda_ref___alt_2_list_tuple_i8_ref_88_3a2ab,
    __Cr___invoke_Lambda___alt_2_list_tuple_i8_ref_Lambda_ref___alt_2_list_tuple_i8_ref_88_c4414,
    __Cr___invoke_Lambda___alt_2_list_tuple_i8_ref_Lambda_ref___alt_2_list_tuple_i8_ref_88_e3dca,
    __Cr___invoke_Lambda___alt_3_CopyableAny_ref_Lambda_ref___alt_3_CopyableAny_ref_88_0e093,
    __Cr___invoke_Lambda___alt_3_CopyableAny_ref_Lambda_ref___alt_3_CopyableAny_ref_88_f8e2e,
    __Cr___invoke_Lambda___alt_3_string_ref_Lambda_ref___alt_3_string_ref_88_315f7,
    __Cr___invoke_Lambda___alt_3_string_ref_Lambda_ref___alt_3_string_ref_88_ee9bd,
    __Cr___invoke_Lambda___alt_3_vector_u16_ref_Lambda_ref___alt_3_vector_u16_ref_88_9cb7f,
    __Cr___invoke_Lambda___alt_3_vector_u16_ref_Lambda_ref___alt_3_vector_u16_ref_88_9e2ba,
    __Cr___invoke_Lambda___alt_3_vector_u8_ref_Lambda_ref___alt_3_vector_u8_ref_88_7c1bb,
    __Cr___invoke_Lambda___alt_3_vector_u8_ref_Lambda_ref___alt_3_vector_u8_ref_88_81824,
    __Cr___invoke_Lambda_vector_ASTNode_ref_Lambda_ref_vector_ASTNode_ref_88_1d0d4,
    __Cr___invoke_Lambda_vector_ASTNode_ref_Lambda_ref_vector_ASTNode_ref_88_7e0f3,
    __invoke_BinaryOutputVisitor_f64_ref, __invoke_BinaryOutputVisitor_string_ref,
    __invoke_BinaryOutputVisitor_usize_ref, __invoke_Lambda_0ab0, __invoke_Lambda_125d, __invoke_Lambda_138a,
    __invoke_Lambda_1526, __invoke_Lambda_1606, __invoke_Lambda_16ef, __invoke_Lambda_2149, __invoke_Lambda_23b7,
    __invoke_Lambda_28a3, __invoke_Lambda_2e77, __invoke_Lambda_339d, __invoke_Lambda_34fd, __invoke_Lambda_3bdb,
    __invoke_Lambda_5897, __invoke_Lambda_63ae, __invoke_Lambda_643d, __invoke_Lambda_714c, __invoke_Lambda_74b2,
    __invoke_Lambda_75ce, __invoke_Lambda_785e, __invoke_Lambda_846e, __invoke_Lambda_924b, __invoke_Lambda_92dc,
    __invoke_Lambda___alt_0_FunctionType, __invoke_Lambda___alt_1_CopyableAny, __invoke_Lambda___alt_1_StructType,
    __invoke_Lambda___alt_1_usize, __invoke_Lambda___alt_1_usize_ref, __invoke_Lambda___alt_1_vector_Edge,
    __invoke_Lambda___alt_2_ArrayType, __invoke_Lambda___alt_2_ArrayType_ref, __invoke_Lambda___alt_2_CopyableAny,
    __invoke_Lambda___alt_2_f64, __invoke_Lambda___alt_2_f64_ref, __invoke_Lambda___alt_2_vector_ASTNode,
    __invoke_Lambda___alt_3_CopyableAny, __invoke_Lambda___alt_3_string, __invoke_Lambda___alt_3_vector_u16,
    __invoke_Lambda___alt_3_vector_u8, __invoke_Lambda___alt_4_vector_IRObject, __invoke_Lambda_a086,
    __invoke_Lambda_b2ce, __invoke_Lambda_c0e8, __invoke_Lambda_c6b0, __invoke_Lambda_ceee, __invoke_Lambda_d57a,
    __invoke_Lambda_d597, __invoke_Lambda_dd50, __invoke_Lambda_dddf, __invoke_Lambda_e16a, __invoke_Lambda_e3be,
    __invoke_Lambda_e4ff, __invoke_Lambda_ef1c, __invoke_Lambda_efe4, __invoke_Lambda_f1b4, __invoke_Lambda_f22a,
    __invoke_Lambda_f429, __invoke_Lambda_f9aa, __invoke_Lambda_fcdf, __invoke_Lambda_feac,
    __invoke_Lambda_monostate_ref, __invoke_Lambda_vector_Edge_ref, __invoke_OutputVisitor_3d38,
    __invoke_OutputVisitor_f64_ref, __invoke_OutputVisitor_string_ref, __invoke_OutputVisitor_usize_ref, __invoke_d655,
    __invoke_fddd,
};
use crate::test_::unittests::copies::lib::__utility::in_place::{in_place_index_4, in_place_index_t_4};
use crate::test_::unittests::copies::lib::__vector::vector::{vector_ASTNode, vector_Edge, vector_IRObject};
use crate::test_::unittests::copies::lib::initializer_list::initializer_list_ASTNode;
use crate::test_::unittests::copies::lib::list::{list_ff33, list_tuple_i8};
use crate::test_::unittests::copies::lib::tuple::{
    tuple_07ea, tuple_4b37, tuple_7018, tuple_7caf, tuple_8365, tuple_ElementOfImplCorpusType, tuple_a178, tuple_cefd,
    tuple_list_CopyableAny, tuple_list_tuple_string_CopyableAny, tuple_tuple_ElementOfImplCorpusType,
};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{
    ArrayType, FieldType_Print_Lambda, FunctionType, NumType, RefType, StructType, SubType_BuildType_Lambda,
    SubType_CanonicalizeIndexes_Lambda, SubType_Fixup_Lambda_447, SubType_Fixup_Lambda_456,
    SubType_ref_type_kind_Lambda, ValType, ValType_Print_Lambda, ValType_value_type_Lambda, op_shl_Lambda,
};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::{
    ASTNode_NodeCount_Lambda, GroupElementByASTType_Lambda,
};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::{BinaryOutputVisitor, OutputVisitor};
use crate::third_party::fuzztest::src::fuzztest::internal::subprocess::{ExitCodeT, SignalT};

// Light N-dimensional array of function pointers. Used in place of std::array to avoid
// adding a dependency.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___farray_fn_4_e2eea {
    pub __buf_: [Option<unsafe fn(*mut __dtor_f6f8___destroy_Lambda, *mut __base_1_CopyableAny_c312)>; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___farray_fn_3_df8d5 {
    pub __buf_: [Option<unsafe fn(*mut __dtor_960c___destroy_Lambda, *mut __base_1_CopyableAny_5146)>; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___farray_fn_4_4c57a {
    pub __buf_: [Option<unsafe fn(*mut __dtor_5dd9___destroy_Lambda, *mut __base_1_49a7)>; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___farray_fn_4_5c892 {
    pub __buf_: [Option<unsafe fn(*mut __dtor_1e07___destroy_Lambda, *mut __base_1_9e50)>; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___farray_fn_3_b1583 {
    pub __buf_: [Option<unsafe fn(*mut __dtor_c774___destroy_Lambda, *mut __base_1_monostate_dce1)>; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___farray_fn_5_d1dfe {
    pub __buf_: [Option<unsafe fn(*mut __dtor_a2b8___destroy_Lambda, *mut __base_1_monostate_a896)>; 5],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___farray_fn_3_b4c5c {
    pub __buf_: [Option<unsafe fn(*mut __dtor_a1fa___destroy_Lambda, *mut __base_1_2ded)>; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___farray_fn_2_b0dc8 {
    pub __buf_: [Option<unsafe fn(*mut __dtor_7f1e___destroy_Lambda, *mut __base_1_9fc3)>; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___farray_fn_3_4dbe2 {
    pub __buf_: [Option<unsafe fn(*mut __dtor_4298___destroy_Lambda, *mut __base_1_FunctionType_a40a)>; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___farray_fn_4_de1dc {
    pub __buf_:
        [Option<unsafe fn(*mut __ctor_7157___generic_construct_05c6_Lambda, *const __base_1_CopyableAny_c312)>; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___farray_fn_3_a8f36 {
    pub __buf_:
        [Option<unsafe fn(*mut __ctor_5be1___generic_construct_7c08_Lambda, *const __base_1_CopyableAny_5146)>; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___farray_fn_4_bb9ee {
    pub __buf_: [Option<unsafe fn(*mut __ctor_d71c___generic_construct_c408_Lambda, *const __base_1_49a7)>; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___farray_fn_4_7be99 {
    pub __buf_: [Option<unsafe fn(*mut __ctor_9966___generic_construct_15e9_Lambda, *const __base_1_9e50)>; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___farray_fn_3_2d0cd {
    pub __buf_:
        [Option<unsafe fn(*mut __ctor_aca6___generic_construct_9479_Lambda, *const __base_1_monostate_dce1)>; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___farray_fn_5_2eacb {
    pub __buf_:
        [Option<unsafe fn(*mut __ctor_fefc___generic_construct_9641_Lambda, *const __base_1_monostate_a896)>; 5],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___farray_fn_3_d6db3 {
    pub __buf_: [Option<unsafe fn(*mut __ctor_659e___generic_construct_db0e_Lambda, *const __base_1_2ded)>; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___farray_fn_2_929a3 {
    pub __buf_: [Option<unsafe fn(*mut __ctor_9bd8___generic_construct_38be_Lambda, *const __base_1_9fc3)>; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___farray_fn_3_e223c {
    pub __buf_:
        [Option<unsafe fn(*mut __ctor_c3ab___generic_construct_f304_Lambda, *const __base_1_FunctionType_a40a)>; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___farray_fn_4_24f1f {
    pub __buf_:
        [Option<unsafe fn(*mut __ctor_7157___generic_construct_bcd9_Lambda, *mut __base_1_CopyableAny_c312)>; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___farray_fn_3_ff923 {
    pub __buf_:
        [Option<unsafe fn(*mut __ctor_5be1___generic_construct_2e81_Lambda, *mut __base_1_CopyableAny_5146)>; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___farray_fn_4_be02c {
    pub __buf_: [Option<unsafe fn(*mut __ctor_d71c___generic_construct_ea7e_Lambda, *mut __base_1_49a7)>; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___farray_fn_4_a2481 {
    pub __buf_: [Option<unsafe fn(*mut __ctor_9966___generic_construct_f2bf_Lambda, *mut __base_1_9e50)>; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___farray_fn_3_a5579 {
    pub __buf_: [Option<unsafe fn(*mut __ctor_aca6___generic_construct_1a17_Lambda, *mut __base_1_monostate_dce1)>; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___farray_fn_5_3b970 {
    pub __buf_: [Option<unsafe fn(*mut __ctor_fefc___generic_construct_30a9_Lambda, *mut __base_1_monostate_a896)>; 5],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___farray_fn_3_f07a3 {
    pub __buf_: [Option<unsafe fn(*mut __ctor_659e___generic_construct_e9f4_Lambda, *mut __base_1_2ded)>; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___farray_fn_2_b1117 {
    pub __buf_: [Option<unsafe fn(*mut __ctor_9bd8___generic_construct_0fa4_Lambda, *mut __base_1_9fc3)>; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___farray_fn_3_41682 {
    pub __buf_:
        [Option<unsafe fn(*mut __ctor_c3ab___generic_construct_7013_Lambda, *mut __base_1_FunctionType_a40a)>; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___farray_fn_3_a33bd {
    pub __buf_: [Option<
        unsafe fn(
            *mut __assignment_a117___generic_assign_5ec1_Lambda,
            *mut __base_1_monostate_dce1,
            *const __base_1_monostate_dce1,
        ),
    >; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___farray_fn_3_309c6 {
    pub __buf_: [Option<
        unsafe fn(
            *mut __assignment_a117___generic_assign_d70a_Lambda,
            *mut __base_1_monostate_dce1,
            *mut __base_1_monostate_dce1,
        ),
    >; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___farray_fn_3_c67c0 {
    pub __buf_: [Option<
        unsafe fn(
            *mut __assignment_5254___generic_assign_dbd6_Lambda,
            *mut __base_1_FunctionType_a40a,
            *mut __base_1_FunctionType_a40a,
        ),
    >; 3],
}

impl __Cr___farray_fn_4_e2eea {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<unsafe fn(*mut __dtor_f6f8___destroy_Lambda, *mut __base_1_CopyableAny_c312)> {
        (&raw const (*this).__buf_
            as *const Option<unsafe fn(*mut __dtor_f6f8___destroy_Lambda, *mut __base_1_CopyableAny_c312)>)
            .add(__n)
    }
}

impl __Cr___farray_fn_3_df8d5 {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<unsafe fn(*mut __dtor_960c___destroy_Lambda, *mut __base_1_CopyableAny_5146)> {
        (&raw const (*this).__buf_
            as *const Option<unsafe fn(*mut __dtor_960c___destroy_Lambda, *mut __base_1_CopyableAny_5146)>)
            .add(__n)
    }
}

impl __Cr___farray_fn_4_4c57a {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<unsafe fn(*mut __dtor_5dd9___destroy_Lambda, *mut __base_1_49a7)> {
        (&raw const (*this).__buf_ as *const Option<unsafe fn(*mut __dtor_5dd9___destroy_Lambda, *mut __base_1_49a7)>)
            .add(__n)
    }
}

impl __Cr___farray_fn_4_5c892 {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<unsafe fn(*mut __dtor_1e07___destroy_Lambda, *mut __base_1_9e50)> {
        (&raw const (*this).__buf_ as *const Option<unsafe fn(*mut __dtor_1e07___destroy_Lambda, *mut __base_1_9e50)>)
            .add(__n)
    }
}

impl __Cr___farray_fn_3_b1583 {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<unsafe fn(*mut __dtor_c774___destroy_Lambda, *mut __base_1_monostate_dce1)> {
        (&raw const (*this).__buf_
            as *const Option<unsafe fn(*mut __dtor_c774___destroy_Lambda, *mut __base_1_monostate_dce1)>)
            .add(__n)
    }
}

impl __Cr___farray_fn_5_d1dfe {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<unsafe fn(*mut __dtor_a2b8___destroy_Lambda, *mut __base_1_monostate_a896)> {
        (&raw const (*this).__buf_
            as *const Option<unsafe fn(*mut __dtor_a2b8___destroy_Lambda, *mut __base_1_monostate_a896)>)
            .add(__n)
    }
}

impl __Cr___farray_fn_3_b4c5c {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<unsafe fn(*mut __dtor_a1fa___destroy_Lambda, *mut __base_1_2ded)> {
        (&raw const (*this).__buf_ as *const Option<unsafe fn(*mut __dtor_a1fa___destroy_Lambda, *mut __base_1_2ded)>)
            .add(__n)
    }
}

impl __Cr___farray_fn_2_b0dc8 {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<unsafe fn(*mut __dtor_7f1e___destroy_Lambda, *mut __base_1_9fc3)> {
        (&raw const (*this).__buf_ as *const Option<unsafe fn(*mut __dtor_7f1e___destroy_Lambda, *mut __base_1_9fc3)>)
            .add(__n)
    }
}

impl __Cr___farray_fn_3_4dbe2 {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<unsafe fn(*mut __dtor_4298___destroy_Lambda, *mut __base_1_FunctionType_a40a)> {
        (&raw const (*this).__buf_
            as *const Option<unsafe fn(*mut __dtor_4298___destroy_Lambda, *mut __base_1_FunctionType_a40a)>)
            .add(__n)
    }
}

impl __Cr___farray_fn_4_de1dc {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<unsafe fn(*mut __ctor_7157___generic_construct_05c6_Lambda, *const __base_1_CopyableAny_c312)>
    {
        (&raw const (*this).__buf_
            as *const Option<
                unsafe fn(*mut __ctor_7157___generic_construct_05c6_Lambda, *const __base_1_CopyableAny_c312),
            >)
            .add(__n)
    }
}

impl __Cr___farray_fn_3_a8f36 {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<unsafe fn(*mut __ctor_5be1___generic_construct_7c08_Lambda, *const __base_1_CopyableAny_5146)>
    {
        (&raw const (*this).__buf_
            as *const Option<
                unsafe fn(*mut __ctor_5be1___generic_construct_7c08_Lambda, *const __base_1_CopyableAny_5146),
            >)
            .add(__n)
    }
}

impl __Cr___farray_fn_4_bb9ee {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<unsafe fn(*mut __ctor_d71c___generic_construct_c408_Lambda, *const __base_1_49a7)> {
        (&raw const (*this).__buf_
            as *const Option<unsafe fn(*mut __ctor_d71c___generic_construct_c408_Lambda, *const __base_1_49a7)>)
            .add(__n)
    }
}

impl __Cr___farray_fn_4_7be99 {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<unsafe fn(*mut __ctor_9966___generic_construct_15e9_Lambda, *const __base_1_9e50)> {
        (&raw const (*this).__buf_
            as *const Option<unsafe fn(*mut __ctor_9966___generic_construct_15e9_Lambda, *const __base_1_9e50)>)
            .add(__n)
    }
}

impl __Cr___farray_fn_3_2d0cd {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<unsafe fn(*mut __ctor_aca6___generic_construct_9479_Lambda, *const __base_1_monostate_dce1)>
    {
        (&raw const (*this).__buf_
            as *const Option<
                unsafe fn(*mut __ctor_aca6___generic_construct_9479_Lambda, *const __base_1_monostate_dce1),
            >)
            .add(__n)
    }
}

impl __Cr___farray_fn_5_2eacb {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<unsafe fn(*mut __ctor_fefc___generic_construct_9641_Lambda, *const __base_1_monostate_a896)>
    {
        (&raw const (*this).__buf_
            as *const Option<
                unsafe fn(*mut __ctor_fefc___generic_construct_9641_Lambda, *const __base_1_monostate_a896),
            >)
            .add(__n)
    }
}

impl __Cr___farray_fn_3_d6db3 {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<unsafe fn(*mut __ctor_659e___generic_construct_db0e_Lambda, *const __base_1_2ded)> {
        (&raw const (*this).__buf_
            as *const Option<unsafe fn(*mut __ctor_659e___generic_construct_db0e_Lambda, *const __base_1_2ded)>)
            .add(__n)
    }
}

impl __Cr___farray_fn_2_929a3 {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<unsafe fn(*mut __ctor_9bd8___generic_construct_38be_Lambda, *const __base_1_9fc3)> {
        (&raw const (*this).__buf_
            as *const Option<unsafe fn(*mut __ctor_9bd8___generic_construct_38be_Lambda, *const __base_1_9fc3)>)
            .add(__n)
    }
}

impl __Cr___farray_fn_3_e223c {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<unsafe fn(*mut __ctor_c3ab___generic_construct_f304_Lambda, *const __base_1_FunctionType_a40a)>
    {
        (&raw const (*this).__buf_
            as *const Option<
                unsafe fn(*mut __ctor_c3ab___generic_construct_f304_Lambda, *const __base_1_FunctionType_a40a),
            >)
            .add(__n)
    }
}

impl __Cr___farray_fn_4_24f1f {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<unsafe fn(*mut __ctor_7157___generic_construct_bcd9_Lambda, *mut __base_1_CopyableAny_c312)>
    {
        (&raw const (*this).__buf_
            as *const Option<
                unsafe fn(*mut __ctor_7157___generic_construct_bcd9_Lambda, *mut __base_1_CopyableAny_c312),
            >)
            .add(__n)
    }
}

impl __Cr___farray_fn_3_ff923 {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<unsafe fn(*mut __ctor_5be1___generic_construct_2e81_Lambda, *mut __base_1_CopyableAny_5146)>
    {
        (&raw const (*this).__buf_
            as *const Option<
                unsafe fn(*mut __ctor_5be1___generic_construct_2e81_Lambda, *mut __base_1_CopyableAny_5146),
            >)
            .add(__n)
    }
}

impl __Cr___farray_fn_4_be02c {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<unsafe fn(*mut __ctor_d71c___generic_construct_ea7e_Lambda, *mut __base_1_49a7)> {
        (&raw const (*this).__buf_
            as *const Option<unsafe fn(*mut __ctor_d71c___generic_construct_ea7e_Lambda, *mut __base_1_49a7)>)
            .add(__n)
    }
}

impl __Cr___farray_fn_4_a2481 {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<unsafe fn(*mut __ctor_9966___generic_construct_f2bf_Lambda, *mut __base_1_9e50)> {
        (&raw const (*this).__buf_
            as *const Option<unsafe fn(*mut __ctor_9966___generic_construct_f2bf_Lambda, *mut __base_1_9e50)>)
            .add(__n)
    }
}

impl __Cr___farray_fn_3_a5579 {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<unsafe fn(*mut __ctor_aca6___generic_construct_1a17_Lambda, *mut __base_1_monostate_dce1)> {
        (&raw const (*this).__buf_
            as *const Option<unsafe fn(*mut __ctor_aca6___generic_construct_1a17_Lambda, *mut __base_1_monostate_dce1)>)
            .add(__n)
    }
}

impl __Cr___farray_fn_5_3b970 {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<unsafe fn(*mut __ctor_fefc___generic_construct_30a9_Lambda, *mut __base_1_monostate_a896)> {
        (&raw const (*this).__buf_
            as *const Option<unsafe fn(*mut __ctor_fefc___generic_construct_30a9_Lambda, *mut __base_1_monostate_a896)>)
            .add(__n)
    }
}

impl __Cr___farray_fn_3_f07a3 {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<unsafe fn(*mut __ctor_659e___generic_construct_e9f4_Lambda, *mut __base_1_2ded)> {
        (&raw const (*this).__buf_
            as *const Option<unsafe fn(*mut __ctor_659e___generic_construct_e9f4_Lambda, *mut __base_1_2ded)>)
            .add(__n)
    }
}

impl __Cr___farray_fn_2_b1117 {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<unsafe fn(*mut __ctor_9bd8___generic_construct_0fa4_Lambda, *mut __base_1_9fc3)> {
        (&raw const (*this).__buf_
            as *const Option<unsafe fn(*mut __ctor_9bd8___generic_construct_0fa4_Lambda, *mut __base_1_9fc3)>)
            .add(__n)
    }
}

impl __Cr___farray_fn_3_41682 {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<unsafe fn(*mut __ctor_c3ab___generic_construct_7013_Lambda, *mut __base_1_FunctionType_a40a)>
    {
        (&raw const (*this).__buf_
            as *const Option<
                unsafe fn(*mut __ctor_c3ab___generic_construct_7013_Lambda, *mut __base_1_FunctionType_a40a),
            >)
            .add(__n)
    }
}

impl __Cr___farray_fn_3_a33bd {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<
        unsafe fn(
            *mut __assignment_a117___generic_assign_5ec1_Lambda,
            *mut __base_1_monostate_dce1,
            *const __base_1_monostate_dce1,
        ),
    > {
        (&raw const (*this).__buf_
            as *const Option<
                unsafe fn(
                    *mut __assignment_a117___generic_assign_5ec1_Lambda,
                    *mut __base_1_monostate_dce1,
                    *const __base_1_monostate_dce1,
                ),
            >)
            .add(__n)
    }
}

impl __Cr___farray_fn_3_309c6 {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<
        unsafe fn(
            *mut __assignment_a117___generic_assign_d70a_Lambda,
            *mut __base_1_monostate_dce1,
            *mut __base_1_monostate_dce1,
        ),
    > {
        (&raw const (*this).__buf_
            as *const Option<
                unsafe fn(
                    *mut __assignment_a117___generic_assign_d70a_Lambda,
                    *mut __base_1_monostate_dce1,
                    *mut __base_1_monostate_dce1,
                ),
            >)
            .add(__n)
    }
}

impl __Cr___farray_fn_3_c67c0 {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<
        unsafe fn(
            *mut __assignment_5254___generic_assign_dbd6_Lambda,
            *mut __base_1_FunctionType_a40a,
            *mut __base_1_FunctionType_a40a,
        ),
    > {
        (&raw const (*this).__buf_
            as *const Option<
                unsafe fn(
                    *mut __assignment_5254___generic_assign_dbd6_Lambda,
                    *mut __base_1_FunctionType_a40a,
                    *mut __base_1_FunctionType_a40a,
                ),
            >)
            .add(__n)
    }
}

impl __union {
    #[inline]
    pub unsafe fn __get_alt_35db(
        __v: *const __union_1_0_CopyableAny_8e33,
        p2: in_place_index_t_0,
    ) -> *const __alt_0_CopyableAny {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_8af3(
        __v: *const __union_1_0_CopyableAny_6f70,
        p2: in_place_index_t_0,
    ) -> *const __alt_0_CopyableAny {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_9e87(
        __v: *const __union_1_0_a1c4,
        p2: in_place_index_t_0,
    ) -> *const __alt_0_ElementOfImplCorpusType {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_19f3(
        __v: *const __union_1_0_19a5,
        p2: in_place_index_t_0,
    ) -> *const __alt_0_ElementOfImplCorpusType {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_87ab(
        __v: *const __union_1_0_monostate_959e,
        p2: in_place_index_t_0,
    ) -> *const __alt_0_monostate {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_0448(
        __v: *const __union_1_0_monostate_3ca4,
        p2: in_place_index_t_0,
    ) -> *const __alt_0_monostate {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_df75(__v: *const __union_1_0_88a5, p2: in_place_index_t_0) -> *const __alt_0_1c6f {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_9c12(__v: *const __union_1_0_48b1, p2: in_place_index_t_0) -> *const __alt_0_9e94 {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_c044(
        __v: *const __union_1_0_FunctionType_3b3d,
        p2: in_place_index_t_0,
    ) -> *const __alt_0_FunctionType {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_f663(
        __v: *const __union_1_1_CopyableAny_8b23,
        p2: in_place_index_t_0,
    ) -> *const __alt_1_CopyableAny {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_0268(__v: *const __union_1_1_a5a8, p2: in_place_index_t_0) -> *const __alt_1_82e1 {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_b7f5(__v: *const __union_1_1_deed, p2: in_place_index_t_0) -> *const __alt_1_82e1 {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_1223(
        __v: *const __union_1_1_a35c,
        p2: in_place_index_t_0,
    ) -> *const __alt_1_tuple_list_CopyableAny {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_8ce0(__v: *const __union_1_1_1539, p2: in_place_index_t_0) -> *const __alt_1_8647 {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_8484(__v: *const __union_1_1_176d, p2: in_place_index_t_0) -> *const __alt_1_67f6 {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_73e4(
        __v: *const __union_1_1_vector_Edge_vector_ASTNode,
        p2: in_place_index_t_0,
    ) -> *const __alt_1_vector_Edge {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_9fc4(
        __v: *const __union_1_1_usize_f64_07af,
        p2: in_place_index_t_0,
    ) -> *const __alt_1_usize {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_f44b(
        __v: *const __union_1_1_StructType_ArrayType,
        p2: in_place_index_t_0,
    ) -> *const __alt_1_StructType {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_2575(
        __v: *const __union_1_2_f64_string_vector_IRObject,
        p2: in_place_index_t_0,
    ) -> *const __alt_2_f64 {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_246e(
        __v: *const __union_1_2_CopyableAny_CopyableAny,
        p2: in_place_index_t_0,
    ) -> *const __alt_2_CopyableAny {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_506f(
        __v: *const __union_1_2_list_tuple_i8_vector_u8,
        p2: in_place_index_t_0,
    ) -> *const __alt_2_list_tuple_i8 {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_f0df(
        __v: *const __union_1_2_list_tuple_i8_vector_u16,
        p2: in_place_index_t_0,
    ) -> *const __alt_2_list_tuple_i8 {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_26b0(__v: *const __union_1_2_0fdc, p2: in_place_index_t_0) -> *const __alt_2_81b2 {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_554b(__v: *const __union_1_2_fcb4, p2: in_place_index_t_0) -> *const __alt_2_56a9 {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __access___get_alt___union_1_2_vector_ASTNode_ref___union_1_2_vector_ASTNode_ref_in_place_index_t_4d848(
        __v: *const __union_1_2_vector_ASTNode,
        p2: in_place_index_t_0,
    ) -> *const __alt_2_vector_ASTNode {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __access___get_alt___union_1_2_ArrayType_ref___union_1_2_ArrayType_ref_in_place_index_t_0_47_631fe(
        __v: *const __union_1_2_ArrayType,
        p2: in_place_index_t_0,
    ) -> *const __alt_2_ArrayType {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __access___get_alt___union_1_3_CopyableAny_ref___union_1_3_CopyableAny_ref_in_place_index_t_0__9396e(
        __v: *const __union_1_3_CopyableAny,
        p2: in_place_index_t_0,
    ) -> *const __alt_3_CopyableAny {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_0457(
        __v: *const __union_1_3_string_vector_IRObject,
        p2: in_place_index_t_0,
    ) -> *const __alt_3_string {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __access___get_alt___union_1_3_vector_u8_ref___union_1_3_vector_u8_ref_in_place_index_t_0_47_67640(
        __v: *const __union_1_3_vector_u8,
        p2: in_place_index_t_0,
    ) -> *const __alt_3_vector_u8 {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __access___get_alt___union_1_3_vector_u16_ref___union_1_3_vector_u16_ref_in_place_index_t_0_4_37b16(
        __v: *const __union_1_3_vector_u16,
        p2: in_place_index_t_0,
    ) -> *const __alt_3_vector_u16 {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __access___get_alt___union_1_4_vector_IRObject_ref___union_1_4_vector_IRObject_ref_in_place_index__72d37(
        __v: *const __union_1_4_vector_IRObject,
        p2: in_place_index_t_0,
    ) -> *const __alt_4_vector_IRObject {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_8c6e(
        __v: *const __union_0_0_i8_ElementOfImplCorpusType,
        p2: in_place_index_t_0,
    ) -> *const __alt_0_i8 {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_dd63(
        __v: *const __union_0_0_47b5,
        p2: in_place_index_t_0,
    ) -> *const __alt_0_ElementOfImplCorpusType {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_f8b2(
        __v: *const __union_0_0_ElementOfImplCorpusType_i32,
        p2: in_place_index_t_0,
    ) -> *const __alt_0_ElementOfImplCorpusType {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_6da3(
        __v: *const __union_0_0_ElementOfImplCorpusType_u32,
        p2: in_place_index_t_0,
    ) -> *const __alt_0_ElementOfImplCorpusType {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_9cca(
        __v: *const __union_0_0_151a,
        p2: in_place_index_t_0,
    ) -> *const __alt_0_tuple_ElementOfImplCorpusType {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_4fe4(__v: *const __union_0_0_d626, p2: in_place_index_t_0) -> *const __alt_0_3cbf {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __access___get_alt___union_0_0_Flag_Flag_ref___union_0_0_Flag_Flag_ref_in_place_index_t_0_47_0a257(
        __v: *const __union_0_0_Flag_Flag,
        p2: in_place_index_t_0,
    ) -> *const __alt_0_Flag {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __access___get_alt___union_0_0_GenericKind_u32_ref___union_0_0_GenericKind_u32_ref_in_place_index__c60ab(
        __v: *const __union_0_0_GenericKind_u32,
        p2: in_place_index_t_0,
    ) -> *const __alt_0_GenericKind {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __access___get_alt___union_0_0_NumType_RefType_ref___union_0_0_NumType_RefType_ref_in_place_index__5abf2(
        __v: *const __union_0_0_NumType_RefType,
        p2: in_place_index_t_0,
    ) -> *const __alt_0_NumType {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_b8ac(
        __v: *const __union_0_1_4488,
        p2: in_place_index_t_0,
    ) -> *const __alt_1_ElementOfImplCorpusType {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_03d5(
        __v: *const __union_0_1_ElementOfImplCorpusType,
        p2: in_place_index_t_0,
    ) -> *const __alt_1_ElementOfImplCorpusType {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __access___get_alt___union_0_1_i32_ref___union_0_1_i32_ref_in_place_index_t_0_476_295f1(
        __v: *const __union_0_1_i32,
        p2: in_place_index_t_0,
    ) -> *const __alt_1_i32 {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_6717(__v: *const __union_0_1_69e4, p2: in_place_index_t_0) -> *const __alt_1_3b78 {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_6c72(__v: *const __union_0_1_2f91, p2: in_place_index_t_0) -> *const __alt_1_6e2a {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __access___get_alt___union_0_1_u32_ref___union_0_1_u32_ref_in_place_index_t_0_476_96d1c(
        __v: *const __union_0_1_u32,
        p2: in_place_index_t_0,
    ) -> *const __alt_1_u32 {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __access___get_alt___union_0_1_Flag_ref___union_0_1_Flag_ref_in_place_index_t_0_476_d409d(
        __v: *const __union_0_1_Flag,
        p2: in_place_index_t_0,
    ) -> *const __alt_1_Flag {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __access___get_alt___union_0_1_RefType_ref___union_0_1_RefType_ref_in_place_index_t_0_476_5cd70(
        __v: *const __union_0_1_RefType,
        p2: in_place_index_t_0,
    ) -> *const __alt_1_RefType {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_98ea(__v: *const __union_0_2_ff82, p2: in_place_index_t_0) -> *const __alt_2_97e7 {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_c09d(
        __v: *mut __union_1_0_CopyableAny_8e33,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_CopyableAny {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_c345(
        __v: *mut __union_1_0_CopyableAny_8e33,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_CopyableAny {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_672e(
        __v: *mut __union_1_0_CopyableAny_6f70,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_CopyableAny {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_0b20(
        __v: *mut __union_1_0_CopyableAny_6f70,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_CopyableAny {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_2ef3(
        __v: *mut __union_1_0_a1c4,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_ElementOfImplCorpusType {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_a881(
        __v: *mut __union_1_0_a1c4,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_ElementOfImplCorpusType {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_2944(
        __v: *mut __union_1_0_19a5,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_ElementOfImplCorpusType {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_546d(
        __v: *mut __union_1_0_19a5,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_ElementOfImplCorpusType {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_e8a3(
        __v: *mut __union_1_0_monostate_959e,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_monostate {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_7fd8(
        __v: *mut __union_1_0_monostate_959e,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_monostate {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_dfb9(
        __v: *mut __union_1_0_monostate_3ca4,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_monostate {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_f2d7(__v: *mut __union_1_0_88a5, p2: in_place_index_t_0) -> *mut __alt_0_1c6f {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_1202(__v: *mut __union_1_0_88a5, p2: in_place_index_t_0) -> *mut __alt_0_1c6f {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_0cc2(__v: *mut __union_1_0_48b1, p2: in_place_index_t_0) -> *mut __alt_0_9e94 {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_fe98(__v: *mut __union_1_0_48b1, p2: in_place_index_t_0) -> *mut __alt_0_9e94 {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_74ae(
        __v: *mut __union_1_0_FunctionType_3b3d,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_FunctionType {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_d008(
        __v: *mut __union_1_0_FunctionType_3b3d,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_FunctionType {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_1688(
        __v: *mut __union_1_1_CopyableAny_8b23,
        p2: in_place_index_t_0,
    ) -> *mut __alt_1_CopyableAny {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_2c93(
        __v: *mut __union_1_1_CopyableAny_8b23,
        p2: in_place_index_t_0,
    ) -> *mut __alt_1_CopyableAny {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_7398(__v: *mut __union_1_1_a5a8, p2: in_place_index_t_0) -> *mut __alt_1_82e1 {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_3beb(__v: *mut __union_1_1_a5a8, p2: in_place_index_t_0) -> *mut __alt_1_82e1 {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_8250(__v: *mut __union_1_1_deed, p2: in_place_index_t_0) -> *mut __alt_1_82e1 {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_2f51(__v: *mut __union_1_1_deed, p2: in_place_index_t_0) -> *mut __alt_1_82e1 {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_4b2d(
        __v: *mut __union_1_1_a35c,
        p2: in_place_index_t_0,
    ) -> *mut __alt_1_tuple_list_CopyableAny {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_9507(
        __v: *mut __union_1_1_a35c,
        p2: in_place_index_t_0,
    ) -> *mut __alt_1_tuple_list_CopyableAny {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_f9dc(__v: *mut __union_1_1_1539, p2: in_place_index_t_0) -> *mut __alt_1_8647 {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_156b(__v: *mut __union_1_1_1539, p2: in_place_index_t_0) -> *mut __alt_1_8647 {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_4b3d(__v: *mut __union_1_1_176d, p2: in_place_index_t_0) -> *mut __alt_1_67f6 {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_f3a8(__v: *mut __union_1_1_176d, p2: in_place_index_t_0) -> *mut __alt_1_67f6 {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_1afd(
        __v: *mut __union_1_1_vector_Edge_vector_ASTNode,
        p2: in_place_index_t_0,
    ) -> *mut __alt_1_vector_Edge {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_cb8c(
        __v: *mut __union_1_1_vector_Edge_vector_ASTNode,
        p2: in_place_index_t_0,
    ) -> *mut __alt_1_vector_Edge {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_ea38(__v: *mut __union_1_1_usize_f64_07af, p2: in_place_index_t_0) -> *mut __alt_1_usize {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_746b(__v: *mut __union_1_1_usize_f64_07af, p2: in_place_index_t_0) -> *mut __alt_1_usize {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_d69a(
        __v: *mut __union_1_1_StructType_ArrayType,
        p2: in_place_index_t_0,
    ) -> *mut __alt_1_StructType {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt___union_1_1_StructType_ArrayType(
        __v: *mut __union_1_1_StructType_ArrayType,
        p2: in_place_index_t_0,
    ) -> *mut __alt_1_StructType {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_2106(
        __v: *mut __union_1_2_f64_string_vector_IRObject,
        p2: in_place_index_t_0,
    ) -> *mut __alt_2_f64 {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_3dc9(
        __v: *mut __union_1_2_f64_string_vector_IRObject,
        p2: in_place_index_t_0,
    ) -> *mut __alt_2_f64 {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_9cb2(
        __v: *mut __union_1_2_CopyableAny_CopyableAny,
        p2: in_place_index_t_0,
    ) -> *mut __alt_2_CopyableAny {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_47d8(
        __v: *mut __union_1_2_CopyableAny_CopyableAny,
        p2: in_place_index_t_0,
    ) -> *mut __alt_2_CopyableAny {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_38e2(
        __v: *mut __union_1_2_list_tuple_i8_vector_u8,
        p2: in_place_index_t_0,
    ) -> *mut __alt_2_list_tuple_i8 {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_b712(
        __v: *mut __union_1_2_list_tuple_i8_vector_u8,
        p2: in_place_index_t_0,
    ) -> *mut __alt_2_list_tuple_i8 {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_bf2f(
        __v: *mut __union_1_2_list_tuple_i8_vector_u16,
        p2: in_place_index_t_0,
    ) -> *mut __alt_2_list_tuple_i8 {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_815b(
        __v: *mut __union_1_2_list_tuple_i8_vector_u16,
        p2: in_place_index_t_0,
    ) -> *mut __alt_2_list_tuple_i8 {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_a1a8(__v: *mut __union_1_2_0fdc, p2: in_place_index_t_0) -> *mut __alt_2_81b2 {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_ab23(__v: *mut __union_1_2_0fdc, p2: in_place_index_t_0) -> *mut __alt_2_81b2 {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_4b39(__v: *mut __union_1_2_fcb4, p2: in_place_index_t_0) -> *mut __alt_2_56a9 {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_34d0(__v: *mut __union_1_2_fcb4, p2: in_place_index_t_0) -> *mut __alt_2_56a9 {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __access___get_alt___union_1_2_vector_ASTNode_ref___union_1_2_vector_ASTNode_ref_in_place_index_t_92a6f(
        __v: *mut __union_1_2_vector_ASTNode,
        p2: in_place_index_t_0,
    ) -> *mut __alt_2_vector_ASTNode {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt___union_1_2_vector_ASTNode(
        __v: *mut __union_1_2_vector_ASTNode,
        p2: in_place_index_t_0,
    ) -> *mut __alt_2_vector_ASTNode {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __access___get_alt___union_1_2_ArrayType_ref___union_1_2_ArrayType_ref_in_place_index_t_0_47_fd122(
        __v: *mut __union_1_2_ArrayType,
        p2: in_place_index_t_0,
    ) -> *mut __alt_2_ArrayType {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt___union_1_2_ArrayType(
        __v: *mut __union_1_2_ArrayType,
        p2: in_place_index_t_0,
    ) -> *mut __alt_2_ArrayType {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __access___get_alt___union_1_3_CopyableAny_ref___union_1_3_CopyableAny_ref_in_place_index_t_0__ce6db(
        __v: *mut __union_1_3_CopyableAny,
        p2: in_place_index_t_0,
    ) -> *mut __alt_3_CopyableAny {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt___union_1_3_CopyableAny(
        __v: *mut __union_1_3_CopyableAny,
        p2: in_place_index_t_0,
    ) -> *mut __alt_3_CopyableAny {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_08f6(
        __v: *mut __union_1_3_string_vector_IRObject,
        p2: in_place_index_t_0,
    ) -> *mut __alt_3_string {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_5d0d(
        __v: *mut __union_1_3_string_vector_IRObject,
        p2: in_place_index_t_0,
    ) -> *mut __alt_3_string {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __access___get_alt___union_1_3_vector_u8_ref___union_1_3_vector_u8_ref_in_place_index_t_0_47_42590(
        __v: *mut __union_1_3_vector_u8,
        p2: in_place_index_t_0,
    ) -> *mut __alt_3_vector_u8 {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt___union_1_3_vector_u8(
        __v: *mut __union_1_3_vector_u8,
        p2: in_place_index_t_0,
    ) -> *mut __alt_3_vector_u8 {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __access___get_alt___union_1_3_vector_u16_ref___union_1_3_vector_u16_ref_in_place_index_t_0_4_bce2f(
        __v: *mut __union_1_3_vector_u16,
        p2: in_place_index_t_0,
    ) -> *mut __alt_3_vector_u16 {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt___union_1_3_vector_u16(
        __v: *mut __union_1_3_vector_u16,
        p2: in_place_index_t_0,
    ) -> *mut __alt_3_vector_u16 {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __access___get_alt___union_1_4_vector_IRObject_ref___union_1_4_vector_IRObject_ref_in_place_index__26da8(
        __v: *mut __union_1_4_vector_IRObject,
        p2: in_place_index_t_0,
    ) -> *mut __alt_4_vector_IRObject {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt___union_1_4_vector_IRObject(
        __v: *mut __union_1_4_vector_IRObject,
        p2: in_place_index_t_0,
    ) -> *mut __alt_4_vector_IRObject {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_4cc6(
        __v: *mut __union_0_0_i8_ElementOfImplCorpusType,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_i8 {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_94cd(
        __v: *mut __union_0_0_47b5,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_ElementOfImplCorpusType {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_5b06(
        __v: *mut __union_0_0_ElementOfImplCorpusType_i32,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_ElementOfImplCorpusType {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_bc8d(
        __v: *mut __union_0_0_ElementOfImplCorpusType_u32,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_ElementOfImplCorpusType {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_cb1a(
        __v: *mut __union_0_0_151a,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_tuple_ElementOfImplCorpusType {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_ff37(__v: *mut __union_0_0_d626, p2: in_place_index_t_0) -> *mut __alt_0_3cbf {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_29ed(
        __v: *mut __union_0_0_cb65,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_Local_WasmModuleObject {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __access___get_alt___union_0_0_Flag_Flag_ref___union_0_0_Flag_Flag_ref_in_place_index_t_0_47_dab31(
        __v: *mut __union_0_0_Flag_Flag,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_Flag {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __access___get_alt___union_0_0_GenericKind_u32_ref___union_0_0_GenericKind_u32_ref_in_place_index__b2ee1(
        __v: *mut __union_0_0_GenericKind_u32,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_GenericKind {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __access___get_alt___union_0_0_NumType_RefType_ref___union_0_0_NumType_RefType_ref_in_place_index__2e56f(
        __v: *mut __union_0_0_NumType_RefType,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_NumType {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_131b(
        __v: *mut __union_0_1_4488,
        p2: in_place_index_t_0,
    ) -> *mut __alt_1_ElementOfImplCorpusType {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_62a2(
        __v: *mut __union_0_1_ElementOfImplCorpusType,
        p2: in_place_index_t_0,
    ) -> *mut __alt_1_ElementOfImplCorpusType {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __access___get_alt___union_0_1_i32_ref___union_0_1_i32_ref_in_place_index_t_0_476_13581(
        __v: *mut __union_0_1_i32,
        p2: in_place_index_t_0,
    ) -> *mut __alt_1_i32 {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_d703(__v: *mut __union_0_1_69e4, p2: in_place_index_t_0) -> *mut __alt_1_3b78 {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_64fc(__v: *mut __union_0_1_2f91, p2: in_place_index_t_0) -> *mut __alt_1_6e2a {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __access___get_alt___union_0_1_u32_ref___union_0_1_u32_ref_in_place_index_t_0_476_d80d0(
        __v: *mut __union_0_1_u32,
        p2: in_place_index_t_0,
    ) -> *mut __alt_1_u32 {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __access___get_alt___union_0_1_Flag_ref___union_0_1_Flag_ref_in_place_index_t_0_476_033ae(
        __v: *mut __union_0_1_Flag,
        p2: in_place_index_t_0,
    ) -> *mut __alt_1_Flag {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __access___get_alt___union_0_1_RefType_ref___union_0_1_RefType_ref_in_place_index_t_0_476_35b4a(
        __v: *mut __union_0_1_RefType,
        p2: in_place_index_t_0,
    ) -> *mut __alt_1_RefType {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_3856(__v: *mut __union_0_2_ff82, p2: in_place_index_t_0) -> *mut __alt_2_97e7 {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_41fa(
        __v: *const __union_1_0_CopyableAny_8e33,
        p2: in_place_index_t_1,
    ) -> *const __alt_1_CopyableAny {
        Self::__get_alt_f663((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_1f73(
        __v: *const __union_1_0_CopyableAny_8e33,
        p2: in_place_index_t_2,
    ) -> *const __alt_2_CopyableAny {
        Self::__get_alt_8c40((*__v).__tail(), in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_bc81(
        __v: *const __union_1_0_CopyableAny_8e33,
        p2: in_place_index_t_3,
    ) -> *const __alt_3_CopyableAny {
        Self::__get_alt_d219((*__v).__tail(), in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_ad9d(
        __v: *const __union_1_0_CopyableAny_6f70,
        p2: in_place_index_t_1,
    ) -> *const __alt_1_tuple_list_CopyableAny {
        Self::__get_alt_1223(&raw const (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_fd7f(
        __v: *const __union_1_0_CopyableAny_6f70,
        p2: in_place_index_t_2,
    ) -> *const __alt_2_81b2 {
        Self::__get_alt_3361(&raw const (*__v).__tail, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_2265(__v: *const __union_1_0_a1c4, p2: in_place_index_t_1) -> *const __alt_1_82e1 {
        Self::__get_alt_0268(&raw const (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_fe60(__v: *const __union_1_0_a1c4, p2: in_place_index_t_2) -> *const __alt_2_list_tuple_i8 {
        Self::__get_alt_94bf(&raw const (*__v).__tail, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_bcf4(__v: *const __union_1_0_a1c4, p2: in_place_index_t_3) -> *const __alt_3_vector_u8 {
        Self::__get_alt_a572(&raw const (*__v).__tail, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_fd08(__v: *const __union_1_0_19a5, p2: in_place_index_t_1) -> *const __alt_1_82e1 {
        Self::__get_alt_b7f5(&raw const (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_36f4(__v: *const __union_1_0_19a5, p2: in_place_index_t_2) -> *const __alt_2_list_tuple_i8 {
        Self::__get_alt_7b83(&raw const (*__v).__tail, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_229b(__v: *const __union_1_0_19a5, p2: in_place_index_t_3) -> *const __alt_3_vector_u16 {
        Self::__get_alt_3648(&raw const (*__v).__tail, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_4ca0(
        __v: *const __union_1_0_monostate_959e,
        p2: in_place_index_t_1,
    ) -> *const __alt_1_vector_Edge {
        Self::__get_alt_73e4(&raw const (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_2e4c(
        __v: *const __union_1_0_monostate_959e,
        p2: in_place_index_t_2,
    ) -> *const __alt_2_vector_ASTNode {
        Self::__get_alt_85a9(&raw const (*__v).__tail, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_a9cd(
        __v: *const __union_1_0_monostate_3ca4,
        p2: in_place_index_t_1,
    ) -> *const __alt_1_usize {
        Self::__get_alt_9fc4(&raw const (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_1dd4(__v: *const __union_1_0_monostate_3ca4, p2: in_place_index_t_2) -> *const __alt_2_f64 {
        Self::__get_alt_6eeb(&raw const (*__v).__tail, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_4044(
        __v: *const __union_1_0_monostate_3ca4,
        p2: in_place_index_t_3,
    ) -> *const __alt_3_string {
        Self::__get_alt_4d92(&raw const (*__v).__tail, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_923c(
        __v: *const __union_1_0_monostate_3ca4,
        p2: in_place_index_t_4,
    ) -> *const __alt_4_vector_IRObject {
        Self::__get_alt_a56f(&raw const (*__v).__tail, in_place_index_3)
    }

    #[inline]
    pub unsafe fn __get_alt_d7a4(__v: *const __union_1_0_88a5, p2: in_place_index_t_1) -> *const __alt_1_67f6 {
        Self::__get_alt_8484((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_da79(__v: *const __union_1_0_88a5, p2: in_place_index_t_2) -> *const __alt_2_56a9 {
        Self::__get_alt_e02e((*__v).__tail(), in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_ca34(__v: *const __union_1_0_48b1, p2: in_place_index_t_1) -> *const __alt_1_8647 {
        Self::__get_alt_8ce0((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_d853(
        __v: *const __union_1_0_FunctionType_3b3d,
        p2: in_place_index_t_1,
    ) -> *const __alt_1_StructType {
        Self::__get_alt_f44b((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_600f(
        __v: *const __union_1_0_FunctionType_3b3d,
        p2: in_place_index_t_2,
    ) -> *const __alt_2_ArrayType {
        Self::__get_alt_fcdc((*__v).__tail(), in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_8c40(
        __v: *const __union_1_1_CopyableAny_8b23,
        p2: in_place_index_t_1,
    ) -> *const __alt_2_CopyableAny {
        Self::__get_alt_246e((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_d219(
        __v: *const __union_1_1_CopyableAny_8b23,
        p2: in_place_index_t_2,
    ) -> *const __alt_3_CopyableAny {
        Self::__get_alt_b615((*__v).__tail(), in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_94bf(__v: *const __union_1_1_a5a8, p2: in_place_index_t_1) -> *const __alt_2_list_tuple_i8 {
        Self::__get_alt_506f((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_a572(__v: *const __union_1_1_a5a8, p2: in_place_index_t_2) -> *const __alt_3_vector_u8 {
        Self::__get_alt_2be8((*__v).__tail(), in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_7b83(__v: *const __union_1_1_deed, p2: in_place_index_t_1) -> *const __alt_2_list_tuple_i8 {
        Self::__get_alt_f0df((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_3648(__v: *const __union_1_1_deed, p2: in_place_index_t_2) -> *const __alt_3_vector_u16 {
        Self::__get_alt_5172((*__v).__tail(), in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_3361(__v: *const __union_1_1_a35c, p2: in_place_index_t_1) -> *const __alt_2_81b2 {
        Self::__get_alt_26b0((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_e02e(__v: *const __union_1_1_176d, p2: in_place_index_t_1) -> *const __alt_2_56a9 {
        Self::__get_alt_554b(&raw const (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_85a9(
        __v: *const __union_1_1_vector_Edge_vector_ASTNode,
        p2: in_place_index_t_1,
    ) -> *const __alt_2_vector_ASTNode {
        Self::__access___get_alt___union_1_2_vector_ASTNode_ref___union_1_2_vector_ASTNode_ref_in_place_index_t_4d848(
            (*__v).__tail(),
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_6eeb(__v: *const __union_1_1_usize_f64_07af, p2: in_place_index_t_1) -> *const __alt_2_f64 {
        Self::__get_alt_2575(&raw const (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_4d92(
        __v: *const __union_1_1_usize_f64_07af,
        p2: in_place_index_t_2,
    ) -> *const __alt_3_string {
        Self::__get_alt_6612(&raw const (*__v).__tail, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_a56f(
        __v: *const __union_1_1_usize_f64_07af,
        p2: in_place_index_t_3,
    ) -> *const __alt_4_vector_IRObject {
        Self::__get_alt_0165(&raw const (*__v).__tail, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_fcdc(
        __v: *const __union_1_1_StructType_ArrayType,
        p2: in_place_index_t_1,
    ) -> *const __alt_2_ArrayType {
        Self::__access___get_alt___union_1_2_ArrayType_ref___union_1_2_ArrayType_ref_in_place_index_t_0_47_631fe(
            (*__v).__tail(),
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_6612(
        __v: *const __union_1_2_f64_string_vector_IRObject,
        p2: in_place_index_t_1,
    ) -> *const __alt_3_string {
        Self::__get_alt_0457(&raw const (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0165(
        __v: *const __union_1_2_f64_string_vector_IRObject,
        p2: in_place_index_t_2,
    ) -> *const __alt_4_vector_IRObject {
        Self::__get_alt_f8ef(&raw const (*__v).__tail, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_b615(
        __v: *const __union_1_2_CopyableAny_CopyableAny,
        p2: in_place_index_t_1,
    ) -> *const __alt_3_CopyableAny {
        Self::__access___get_alt___union_1_3_CopyableAny_ref___union_1_3_CopyableAny_ref_in_place_index_t_0__9396e(
            (*__v).__tail(),
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_2be8(
        __v: *const __union_1_2_list_tuple_i8_vector_u8,
        p2: in_place_index_t_1,
    ) -> *const __alt_3_vector_u8 {
        Self::__access___get_alt___union_1_3_vector_u8_ref___union_1_3_vector_u8_ref_in_place_index_t_0_47_67640(
            (*__v).__tail(),
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_5172(
        __v: *const __union_1_2_list_tuple_i8_vector_u16,
        p2: in_place_index_t_1,
    ) -> *const __alt_3_vector_u16 {
        Self::__access___get_alt___union_1_3_vector_u16_ref___union_1_3_vector_u16_ref_in_place_index_t_0_4_37b16(
            (*__v).__tail(),
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_f8ef(
        __v: *const __union_1_3_string_vector_IRObject,
        p2: in_place_index_t_1,
    ) -> *const __alt_4_vector_IRObject {
        Self::__access___get_alt___union_1_4_vector_IRObject_ref___union_1_4_vector_IRObject_ref_in_place_index__72d37(
            (*__v).__tail(),
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_786e(
        __v: *const __union_0_0_i8_ElementOfImplCorpusType,
        p2: in_place_index_t_1,
    ) -> *const __alt_1_ElementOfImplCorpusType {
        Self::__get_alt_03d5(&raw const (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_10b0(
        __v: *const __union_0_0_47b5,
        p2: in_place_index_t_1,
    ) -> *const __alt_1_ElementOfImplCorpusType {
        Self::__get_alt_b8ac(&raw const (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_f7ea(__v: *const __union_0_0_47b5, p2: in_place_index_t_2) -> *const __alt_2_97e7 {
        Self::__get_alt_04bb(&raw const (*__v).__tail, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_bd3f(
        __v: *const __union_0_0_ElementOfImplCorpusType_i32,
        p2: in_place_index_t_1,
    ) -> *const __alt_1_i32 {
        Self::__access___get_alt___union_0_1_i32_ref___union_0_1_i32_ref_in_place_index_t_0_476_295f1(
            (*__v).__tail(),
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_bb7a(
        __v: *const __union_0_0_ElementOfImplCorpusType_u32,
        p2: in_place_index_t_1,
    ) -> *const __alt_1_u32 {
        Self::__access___get_alt___union_0_1_u32_ref___union_0_1_u32_ref_in_place_index_t_0_476_96d1c(
            (*__v).__tail(),
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_ae32(__v: *const __union_0_0_151a, p2: in_place_index_t_1) -> *const __alt_1_6e2a {
        Self::__get_alt_6c72(&raw const (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_ad5f(__v: *const __union_0_0_d626, p2: in_place_index_t_1) -> *const __alt_1_3b78 {
        Self::__get_alt_6717((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __access___get_alt___union_0_0_Flag_Flag_ref_1___union_0_0_Flag_Flag_ref_in_place_index_t_1_48_9a88b(
        __v: *const __union_0_0_Flag_Flag,
        p2: in_place_index_t_1,
    ) -> *const __alt_1_Flag {
        Self::__access___get_alt___union_0_1_Flag_ref___union_0_1_Flag_ref_in_place_index_t_0_476_d409d(
            (*__v).__tail(),
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_4aa8(
        __v: *const __union_0_0_GenericKind_u32,
        p2: in_place_index_t_1,
    ) -> *const __alt_1_u32 {
        Self::__access___get_alt___union_0_1_u32_ref___union_0_1_u32_ref_in_place_index_t_0_476_96d1c(
            (*__v).__tail(),
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_8f1a(
        __v: *const __union_0_0_NumType_RefType,
        p2: in_place_index_t_1,
    ) -> *const __alt_1_RefType {
        Self::__access___get_alt___union_0_1_RefType_ref___union_0_1_RefType_ref_in_place_index_t_0_476_5cd70(
            &raw const (*__v).__tail,
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_04bb(__v: *const __union_0_1_4488, p2: in_place_index_t_1) -> *const __alt_2_97e7 {
        Self::__get_alt_98ea(&raw const (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_dad2(
        __v: *mut __union_1_0_CopyableAny_8e33,
        p2: in_place_index_t_1,
    ) -> *mut __alt_1_CopyableAny {
        Self::__get_alt_1688((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_5521(
        __v: *mut __union_1_0_CopyableAny_8e33,
        p2: in_place_index_t_2,
    ) -> *mut __alt_2_CopyableAny {
        Self::__get_alt_9aaf((*__v).__tail(), in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_a431(
        __v: *mut __union_1_0_CopyableAny_8e33,
        p2: in_place_index_t_3,
    ) -> *mut __alt_3_CopyableAny {
        Self::__get_alt_239f((*__v).__tail(), in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_0189(
        __v: *mut __union_1_0_CopyableAny_8e33,
        p2: in_place_index_t_1,
    ) -> *mut __alt_1_CopyableAny {
        Self::__get_alt_2c93((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_912b(
        __v: *mut __union_1_0_CopyableAny_8e33,
        p2: in_place_index_t_2,
    ) -> *mut __alt_2_CopyableAny {
        Self::__get_alt_8433((*__v).__tail(), in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_cece(
        __v: *mut __union_1_0_CopyableAny_8e33,
        p2: in_place_index_t_3,
    ) -> *mut __alt_3_CopyableAny {
        Self::__get_alt_52f0((*__v).__tail(), in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_96bd(
        __v: *mut __union_1_0_CopyableAny_6f70,
        p2: in_place_index_t_1,
    ) -> *mut __alt_1_tuple_list_CopyableAny {
        Self::__get_alt_4b2d(&raw mut (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_32e2(__v: *mut __union_1_0_CopyableAny_6f70, p2: in_place_index_t_2) -> *mut __alt_2_81b2 {
        Self::__get_alt_3763(&raw mut (*__v).__tail, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_6495(
        __v: *mut __union_1_0_CopyableAny_6f70,
        p2: in_place_index_t_1,
    ) -> *mut __alt_1_tuple_list_CopyableAny {
        Self::__get_alt_9507(&raw mut (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_f164(__v: *mut __union_1_0_CopyableAny_6f70, p2: in_place_index_t_2) -> *mut __alt_2_81b2 {
        Self::__get_alt_f7ac(&raw mut (*__v).__tail, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_81e3(__v: *mut __union_1_0_a1c4, p2: in_place_index_t_1) -> *mut __alt_1_82e1 {
        Self::__get_alt_7398(&raw mut (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_afd4(__v: *mut __union_1_0_a1c4, p2: in_place_index_t_2) -> *mut __alt_2_list_tuple_i8 {
        Self::__get_alt_bdff(&raw mut (*__v).__tail, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_9c34(__v: *mut __union_1_0_a1c4, p2: in_place_index_t_3) -> *mut __alt_3_vector_u8 {
        Self::__get_alt_abf1(&raw mut (*__v).__tail, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_b544(__v: *mut __union_1_0_a1c4, p2: in_place_index_t_1) -> *mut __alt_1_82e1 {
        Self::__get_alt_3beb(&raw mut (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_71c7(__v: *mut __union_1_0_a1c4, p2: in_place_index_t_2) -> *mut __alt_2_list_tuple_i8 {
        Self::__get_alt_c95f(&raw mut (*__v).__tail, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_277c(__v: *mut __union_1_0_a1c4, p2: in_place_index_t_3) -> *mut __alt_3_vector_u8 {
        Self::__get_alt_19e4(&raw mut (*__v).__tail, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_5997(__v: *mut __union_1_0_19a5, p2: in_place_index_t_1) -> *mut __alt_1_82e1 {
        Self::__get_alt_8250(&raw mut (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_c55c(__v: *mut __union_1_0_19a5, p2: in_place_index_t_2) -> *mut __alt_2_list_tuple_i8 {
        Self::__get_alt_588e(&raw mut (*__v).__tail, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_107e(__v: *mut __union_1_0_19a5, p2: in_place_index_t_3) -> *mut __alt_3_vector_u16 {
        Self::__get_alt_144d(&raw mut (*__v).__tail, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_3441(__v: *mut __union_1_0_19a5, p2: in_place_index_t_1) -> *mut __alt_1_82e1 {
        Self::__get_alt_2f51(&raw mut (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_22d1(__v: *mut __union_1_0_19a5, p2: in_place_index_t_2) -> *mut __alt_2_list_tuple_i8 {
        Self::__get_alt_2833(&raw mut (*__v).__tail, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_0fd5(__v: *mut __union_1_0_19a5, p2: in_place_index_t_3) -> *mut __alt_3_vector_u16 {
        Self::__get_alt_c10f(&raw mut (*__v).__tail, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_355c(
        __v: *mut __union_1_0_monostate_959e,
        p2: in_place_index_t_1,
    ) -> *mut __alt_1_vector_Edge {
        Self::__get_alt_1afd(&raw mut (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_7620(
        __v: *mut __union_1_0_monostate_959e,
        p2: in_place_index_t_2,
    ) -> *mut __alt_2_vector_ASTNode {
        Self::__get_alt_4420(&raw mut (*__v).__tail, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_f705(
        __v: *mut __union_1_0_monostate_959e,
        p2: in_place_index_t_1,
    ) -> *mut __alt_1_vector_Edge {
        Self::__get_alt_cb8c(&raw mut (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_1c71(
        __v: *mut __union_1_0_monostate_959e,
        p2: in_place_index_t_2,
    ) -> *mut __alt_2_vector_ASTNode {
        Self::__get_alt_240f(&raw mut (*__v).__tail, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_74af(__v: *mut __union_1_0_monostate_3ca4, p2: in_place_index_t_1) -> *mut __alt_1_usize {
        Self::__get_alt_ea38(&raw mut (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_708b(__v: *mut __union_1_0_monostate_3ca4, p2: in_place_index_t_2) -> *mut __alt_2_f64 {
        Self::__get_alt_8e21(&raw mut (*__v).__tail, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_f4fc(__v: *mut __union_1_0_monostate_3ca4, p2: in_place_index_t_3) -> *mut __alt_3_string {
        Self::__get_alt_e882(&raw mut (*__v).__tail, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_68db(
        __v: *mut __union_1_0_monostate_3ca4,
        p2: in_place_index_t_4,
    ) -> *mut __alt_4_vector_IRObject {
        Self::__get_alt_4f80(&raw mut (*__v).__tail, in_place_index_3)
    }

    #[inline]
    pub unsafe fn __get_alt_df90(__v: *mut __union_1_0_monostate_3ca4, p2: in_place_index_t_1) -> *mut __alt_1_usize {
        Self::__get_alt_746b(&raw mut (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_7b1c(__v: *mut __union_1_0_monostate_3ca4, p2: in_place_index_t_2) -> *mut __alt_2_f64 {
        Self::__get_alt_6b3b(&raw mut (*__v).__tail, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_34e7(__v: *mut __union_1_0_monostate_3ca4, p2: in_place_index_t_3) -> *mut __alt_3_string {
        Self::__get_alt_8467(&raw mut (*__v).__tail, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_afc0(
        __v: *mut __union_1_0_monostate_3ca4,
        p2: in_place_index_t_4,
    ) -> *mut __alt_4_vector_IRObject {
        Self::__get_alt_c8b4(&raw mut (*__v).__tail, in_place_index_3)
    }

    #[inline]
    pub unsafe fn __get_alt_d14e(__v: *mut __union_1_0_88a5, p2: in_place_index_t_1) -> *mut __alt_1_67f6 {
        Self::__get_alt_4b3d((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_9559(__v: *mut __union_1_0_88a5, p2: in_place_index_t_2) -> *mut __alt_2_56a9 {
        Self::__get_alt_5877((*__v).__tail(), in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_e6de(__v: *mut __union_1_0_88a5, p2: in_place_index_t_1) -> *mut __alt_1_67f6 {
        Self::__get_alt_f3a8((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_dbb2(__v: *mut __union_1_0_88a5, p2: in_place_index_t_2) -> *mut __alt_2_56a9 {
        Self::__get_alt_a1bd((*__v).__tail(), in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_9f84(__v: *mut __union_1_0_48b1, p2: in_place_index_t_1) -> *mut __alt_1_8647 {
        Self::__get_alt_f9dc((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0b19(__v: *mut __union_1_0_48b1, p2: in_place_index_t_1) -> *mut __alt_1_8647 {
        Self::__get_alt_156b((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_b357(
        __v: *mut __union_1_0_FunctionType_3b3d,
        p2: in_place_index_t_1,
    ) -> *mut __alt_1_StructType {
        Self::__get_alt_d69a((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_09cc(
        __v: *mut __union_1_0_FunctionType_3b3d,
        p2: in_place_index_t_2,
    ) -> *mut __alt_2_ArrayType {
        Self::__get_alt_bf7c((*__v).__tail(), in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_379b(
        __v: *mut __union_1_0_FunctionType_3b3d,
        p2: in_place_index_t_1,
    ) -> *mut __alt_1_StructType {
        Self::__get_alt___union_1_1_StructType_ArrayType((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_bba6(
        __v: *mut __union_1_0_FunctionType_3b3d,
        p2: in_place_index_t_2,
    ) -> *mut __alt_2_ArrayType {
        Self::__get_alt_15b6((*__v).__tail(), in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_9aaf(
        __v: *mut __union_1_1_CopyableAny_8b23,
        p2: in_place_index_t_1,
    ) -> *mut __alt_2_CopyableAny {
        Self::__get_alt_9cb2((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_239f(
        __v: *mut __union_1_1_CopyableAny_8b23,
        p2: in_place_index_t_2,
    ) -> *mut __alt_3_CopyableAny {
        Self::__get_alt_9bc3((*__v).__tail(), in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_8433(
        __v: *mut __union_1_1_CopyableAny_8b23,
        p2: in_place_index_t_1,
    ) -> *mut __alt_2_CopyableAny {
        Self::__get_alt_47d8((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_52f0(
        __v: *mut __union_1_1_CopyableAny_8b23,
        p2: in_place_index_t_2,
    ) -> *mut __alt_3_CopyableAny {
        Self::__get_alt_d8d5((*__v).__tail(), in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_bdff(__v: *mut __union_1_1_a5a8, p2: in_place_index_t_1) -> *mut __alt_2_list_tuple_i8 {
        Self::__get_alt_38e2((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_abf1(__v: *mut __union_1_1_a5a8, p2: in_place_index_t_2) -> *mut __alt_3_vector_u8 {
        Self::__get_alt_8a8c((*__v).__tail(), in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_c95f(__v: *mut __union_1_1_a5a8, p2: in_place_index_t_1) -> *mut __alt_2_list_tuple_i8 {
        Self::__get_alt_b712((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_19e4(__v: *mut __union_1_1_a5a8, p2: in_place_index_t_2) -> *mut __alt_3_vector_u8 {
        Self::__get_alt_2ebc((*__v).__tail(), in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_588e(__v: *mut __union_1_1_deed, p2: in_place_index_t_1) -> *mut __alt_2_list_tuple_i8 {
        Self::__get_alt_bf2f((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_144d(__v: *mut __union_1_1_deed, p2: in_place_index_t_2) -> *mut __alt_3_vector_u16 {
        Self::__get_alt_16e9((*__v).__tail(), in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_2833(__v: *mut __union_1_1_deed, p2: in_place_index_t_1) -> *mut __alt_2_list_tuple_i8 {
        Self::__get_alt_815b((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_c10f(__v: *mut __union_1_1_deed, p2: in_place_index_t_2) -> *mut __alt_3_vector_u16 {
        Self::__get_alt_f078((*__v).__tail(), in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_3763(__v: *mut __union_1_1_a35c, p2: in_place_index_t_1) -> *mut __alt_2_81b2 {
        Self::__get_alt_a1a8((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_f7ac(__v: *mut __union_1_1_a35c, p2: in_place_index_t_1) -> *mut __alt_2_81b2 {
        Self::__get_alt_ab23((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_5877(__v: *mut __union_1_1_176d, p2: in_place_index_t_1) -> *mut __alt_2_56a9 {
        Self::__get_alt_4b39(&raw mut (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_a1bd(__v: *mut __union_1_1_176d, p2: in_place_index_t_1) -> *mut __alt_2_56a9 {
        Self::__get_alt_34d0(&raw mut (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_4420(
        __v: *mut __union_1_1_vector_Edge_vector_ASTNode,
        p2: in_place_index_t_1,
    ) -> *mut __alt_2_vector_ASTNode {
        Self::__access___get_alt___union_1_2_vector_ASTNode_ref___union_1_2_vector_ASTNode_ref_in_place_index_t_92a6f(
            (*__v).__tail(),
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_240f(
        __v: *mut __union_1_1_vector_Edge_vector_ASTNode,
        p2: in_place_index_t_1,
    ) -> *mut __alt_2_vector_ASTNode {
        Self::__get_alt___union_1_2_vector_ASTNode((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_8e21(__v: *mut __union_1_1_usize_f64_07af, p2: in_place_index_t_1) -> *mut __alt_2_f64 {
        Self::__get_alt_2106(&raw mut (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_e882(__v: *mut __union_1_1_usize_f64_07af, p2: in_place_index_t_2) -> *mut __alt_3_string {
        Self::__get_alt_8a13(&raw mut (*__v).__tail, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_4f80(
        __v: *mut __union_1_1_usize_f64_07af,
        p2: in_place_index_t_3,
    ) -> *mut __alt_4_vector_IRObject {
        Self::__get_alt_c4e7(&raw mut (*__v).__tail, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_6b3b(__v: *mut __union_1_1_usize_f64_07af, p2: in_place_index_t_1) -> *mut __alt_2_f64 {
        Self::__get_alt_3dc9(&raw mut (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_8467(__v: *mut __union_1_1_usize_f64_07af, p2: in_place_index_t_2) -> *mut __alt_3_string {
        Self::__get_alt_37a1(&raw mut (*__v).__tail, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_c8b4(
        __v: *mut __union_1_1_usize_f64_07af,
        p2: in_place_index_t_3,
    ) -> *mut __alt_4_vector_IRObject {
        Self::__get_alt_f3d0(&raw mut (*__v).__tail, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_bf7c(
        __v: *mut __union_1_1_StructType_ArrayType,
        p2: in_place_index_t_1,
    ) -> *mut __alt_2_ArrayType {
        Self::__access___get_alt___union_1_2_ArrayType_ref___union_1_2_ArrayType_ref_in_place_index_t_0_47_fd122(
            (*__v).__tail(),
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_15b6(
        __v: *mut __union_1_1_StructType_ArrayType,
        p2: in_place_index_t_1,
    ) -> *mut __alt_2_ArrayType {
        Self::__get_alt___union_1_2_ArrayType((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_8a13(
        __v: *mut __union_1_2_f64_string_vector_IRObject,
        p2: in_place_index_t_1,
    ) -> *mut __alt_3_string {
        Self::__get_alt_08f6(&raw mut (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_c4e7(
        __v: *mut __union_1_2_f64_string_vector_IRObject,
        p2: in_place_index_t_2,
    ) -> *mut __alt_4_vector_IRObject {
        Self::__get_alt_f2b2(&raw mut (*__v).__tail, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_37a1(
        __v: *mut __union_1_2_f64_string_vector_IRObject,
        p2: in_place_index_t_1,
    ) -> *mut __alt_3_string {
        Self::__get_alt_5d0d(&raw mut (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_f3d0(
        __v: *mut __union_1_2_f64_string_vector_IRObject,
        p2: in_place_index_t_2,
    ) -> *mut __alt_4_vector_IRObject {
        Self::__get_alt_0f93(&raw mut (*__v).__tail, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_9bc3(
        __v: *mut __union_1_2_CopyableAny_CopyableAny,
        p2: in_place_index_t_1,
    ) -> *mut __alt_3_CopyableAny {
        Self::__access___get_alt___union_1_3_CopyableAny_ref___union_1_3_CopyableAny_ref_in_place_index_t_0__ce6db(
            (*__v).__tail(),
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_d8d5(
        __v: *mut __union_1_2_CopyableAny_CopyableAny,
        p2: in_place_index_t_1,
    ) -> *mut __alt_3_CopyableAny {
        Self::__get_alt___union_1_3_CopyableAny((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_8a8c(
        __v: *mut __union_1_2_list_tuple_i8_vector_u8,
        p2: in_place_index_t_1,
    ) -> *mut __alt_3_vector_u8 {
        Self::__access___get_alt___union_1_3_vector_u8_ref___union_1_3_vector_u8_ref_in_place_index_t_0_47_42590(
            (*__v).__tail(),
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_2ebc(
        __v: *mut __union_1_2_list_tuple_i8_vector_u8,
        p2: in_place_index_t_1,
    ) -> *mut __alt_3_vector_u8 {
        Self::__get_alt___union_1_3_vector_u8((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_16e9(
        __v: *mut __union_1_2_list_tuple_i8_vector_u16,
        p2: in_place_index_t_1,
    ) -> *mut __alt_3_vector_u16 {
        Self::__access___get_alt___union_1_3_vector_u16_ref___union_1_3_vector_u16_ref_in_place_index_t_0_4_bce2f(
            (*__v).__tail(),
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_f078(
        __v: *mut __union_1_2_list_tuple_i8_vector_u16,
        p2: in_place_index_t_1,
    ) -> *mut __alt_3_vector_u16 {
        Self::__get_alt___union_1_3_vector_u16((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_f2b2(
        __v: *mut __union_1_3_string_vector_IRObject,
        p2: in_place_index_t_1,
    ) -> *mut __alt_4_vector_IRObject {
        Self::__access___get_alt___union_1_4_vector_IRObject_ref___union_1_4_vector_IRObject_ref_in_place_index__26da8(
            (*__v).__tail(),
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_0f93(
        __v: *mut __union_1_3_string_vector_IRObject,
        p2: in_place_index_t_1,
    ) -> *mut __alt_4_vector_IRObject {
        Self::__get_alt___union_1_4_vector_IRObject((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_250b(
        __v: *mut __union_0_0_i8_ElementOfImplCorpusType,
        p2: in_place_index_t_1,
    ) -> *mut __alt_1_ElementOfImplCorpusType {
        Self::__get_alt_62a2(&raw mut (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_6b66(
        __v: *mut __union_0_0_47b5,
        p2: in_place_index_t_1,
    ) -> *mut __alt_1_ElementOfImplCorpusType {
        Self::__get_alt_131b(&raw mut (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_d299(__v: *mut __union_0_0_47b5, p2: in_place_index_t_2) -> *mut __alt_2_97e7 {
        Self::__get_alt_4a0b(&raw mut (*__v).__tail, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_a5be(
        __v: *mut __union_0_0_ElementOfImplCorpusType_i32,
        p2: in_place_index_t_1,
    ) -> *mut __alt_1_i32 {
        Self::__access___get_alt___union_0_1_i32_ref___union_0_1_i32_ref_in_place_index_t_0_476_13581(
            (*__v).__tail(),
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_9c5f(
        __v: *mut __union_0_0_ElementOfImplCorpusType_u32,
        p2: in_place_index_t_1,
    ) -> *mut __alt_1_u32 {
        Self::__access___get_alt___union_0_1_u32_ref___union_0_1_u32_ref_in_place_index_t_0_476_d80d0(
            (*__v).__tail(),
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_1082(__v: *mut __union_0_0_151a, p2: in_place_index_t_1) -> *mut __alt_1_6e2a {
        Self::__get_alt_64fc(&raw mut (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_fbac(__v: *mut __union_0_0_d626, p2: in_place_index_t_1) -> *mut __alt_1_3b78 {
        Self::__get_alt_d703((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __access___get_alt___union_0_0_Flag_Flag_ref_1___union_0_0_Flag_Flag_ref_in_place_index_t_1_48_4b776(
        __v: *mut __union_0_0_Flag_Flag,
        p2: in_place_index_t_1,
    ) -> *mut __alt_1_Flag {
        Self::__access___get_alt___union_0_1_Flag_ref___union_0_1_Flag_ref_in_place_index_t_0_476_033ae(
            (*__v).__tail(),
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_aa31(__v: *mut __union_0_0_GenericKind_u32, p2: in_place_index_t_1) -> *mut __alt_1_u32 {
        Self::__access___get_alt___union_0_1_u32_ref___union_0_1_u32_ref_in_place_index_t_0_476_d80d0(
            (*__v).__tail(),
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_0746(
        __v: *mut __union_0_0_NumType_RefType,
        p2: in_place_index_t_1,
    ) -> *mut __alt_1_RefType {
        Self::__access___get_alt___union_0_1_RefType_ref___union_0_1_RefType_ref_in_place_index_t_0_476_35b4a(
            &raw mut (*__v).__tail,
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_4a0b(__v: *mut __union_0_1_4488, p2: in_place_index_t_1) -> *mut __alt_2_97e7 {
        Self::__get_alt_3856(&raw mut (*__v).__tail, in_place_index_0)
    }
}

impl __access___base {
    #[inline]
    pub unsafe fn __get_alt_0_46a7(__v: *const __base_1_CopyableAny_c312) -> *const __alt_0_CopyableAny {
        __union::__get_alt_35db(&raw const (*__v).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_67ae(__v: *const __base_1_CopyableAny_5146) -> *const __alt_0_CopyableAny {
        __union::__get_alt_8af3(&raw const (*__v).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_1459(__v: *const __base_1_49a7) -> *const __alt_0_ElementOfImplCorpusType {
        __union::__get_alt_9e87(&raw const (*__v).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_d2bf(__v: *const __base_1_9e50) -> *const __alt_0_ElementOfImplCorpusType {
        __union::__get_alt_19f3(&raw const (*__v).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_edbd(__v: *const __base_1_monostate_dce1) -> *const __alt_0_monostate {
        __union::__get_alt_87ab(&raw const (*__v).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_3463(__v: *const __base_1_monostate_a896) -> *const __alt_0_monostate {
        __union::__get_alt_0448(&raw const (*__v).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_1782(__v: *const __base_1_2ded) -> *const __alt_0_1c6f {
        __union::__get_alt_df75(&raw const (*__v).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_139a(__v: *const __base_1_9fc3) -> *const __alt_0_9e94 {
        __union::__get_alt_9c12(&raw const (*__v).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_6578(__v: *const __base_1_FunctionType_a40a) -> *const __alt_0_FunctionType {
        __union::__get_alt_c044(&raw const (*__v).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_dc85(__v: *const __impl_i8_ElementOfImplCorpusType) -> *const __alt_0_i8 {
        __union::__get_alt_8c6e(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_ddff(__v: *const __impl_CopyableAny_94ea) -> *const __alt_0_CopyableAny {
        __union::__get_alt_35db(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_184a(__v: *const __impl_CopyableAny_3f19) -> *const __alt_0_CopyableAny {
        __union::__get_alt_8af3(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_8883(__v: *const __impl_a508) -> *const __alt_0_ElementOfImplCorpusType {
        __union::__get_alt_dd63(&raw const (*(__v as *const __base_0_af66)).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_1e85(
        __v: *const __impl_ElementOfImplCorpusType_i32,
    ) -> *const __alt_0_ElementOfImplCorpusType {
        __union::__get_alt_f8b2(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_0455(__v: *const __impl_5027) -> *const __alt_0_ElementOfImplCorpusType {
        __union::__get_alt_9e87(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_d0fd(__v: *const __impl_49a2) -> *const __alt_0_ElementOfImplCorpusType {
        __union::__get_alt_19f3(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_30a3(
        __v: *const __impl_ElementOfImplCorpusType_u32,
    ) -> *const __alt_0_ElementOfImplCorpusType {
        __union::__get_alt_6da3(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_03c1(__v: *const __impl_monostate_2404) -> *const __alt_0_monostate {
        __union::__get_alt_87ab(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_1d54(__v: *const __impl_monostate_usize_382a) -> *const __alt_0_monostate {
        __union::__get_alt_0448(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_b591(__v: *const __impl_5eb5) -> *const __alt_0_tuple_ElementOfImplCorpusType {
        __union::__get_alt_9cca(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_858b(__v: *const __impl_e2d6) -> *const __alt_0_1c6f {
        __union::__get_alt_df75(&raw const (*(__v as *const __base_1_2ded)).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_c96b(__v: *const __impl_5f4a) -> *const __alt_0_9e94 {
        __union::__get_alt_9c12(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_a1ff(__v: *const __impl_bc6e) -> *const __alt_0_3cbf {
        __union::__get_alt_4fe4(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __access___get_alt_0___impl_Flag_Flag_ref___impl_Flag_Flag_ref_488_a03d5(
        __v: *const __impl_Flag_Flag,
    ) -> *const __alt_0_Flag {
        __union::__access___get_alt___union_0_0_Flag_Flag_ref___union_0_0_Flag_Flag_ref_in_place_index_t_0_47_0a257(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_0___impl_GenericKind_u32_ref___impl_GenericKind_u32_ref_488_0b2de(
        __v: *const __impl_GenericKind_u32,
    ) -> *const __alt_0_GenericKind {
        __union::__access___get_alt___union_0_0_GenericKind_u32_ref___union_0_0_GenericKind_u32_ref_in_place_index__c60ab(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_9159(__v: *const __impl_FunctionType_e8f2) -> *const __alt_0_FunctionType {
        __union::__get_alt_c044(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __access___get_alt_0___impl_NumType_RefType_ref___impl_NumType_RefType_ref_488_3c4cf(
        __v: *const __impl_NumType_RefType,
    ) -> *const __alt_0_NumType {
        __union::__access___get_alt___union_0_0_NumType_RefType_ref___union_0_0_NumType_RefType_ref_in_place_index__5abf2(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_9b6d(__v: *mut __assignment_7f76) -> *mut __alt_0_i8 {
        __union::__get_alt_4cc6(&raw mut (*__v).base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_c26a(__v: *mut __assignment_4429) -> *mut __alt_0_CopyableAny {
        __union::__get_alt_c09d(&raw mut (*__v).base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_f4a3(__v: *mut __assignment_0557) -> *mut __alt_0_CopyableAny {
        __union::__get_alt_672e(&raw mut (*__v).base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_1391(__v: *mut __assignment_7871) -> *mut __alt_0_ElementOfImplCorpusType {
        __union::__get_alt_94cd(&raw mut (*(__v as *mut __base_0_af66)).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_f7f8(__v: *mut __assignment_4de0) -> *mut __alt_0_ElementOfImplCorpusType {
        __union::__get_alt_5b06(&raw mut (*__v).base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_a892(__v: *mut __assignment_fcfa) -> *mut __alt_0_ElementOfImplCorpusType {
        __union::__get_alt_2ef3(&raw mut (*__v).base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_abac(__v: *mut __assignment_9978) -> *mut __alt_0_ElementOfImplCorpusType {
        __union::__get_alt_2944(&raw mut (*__v).base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_badf(__v: *mut __assignment_bfbe) -> *mut __alt_0_ElementOfImplCorpusType {
        __union::__get_alt_bc8d(&raw mut (*__v).base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_ec9f(__v: *mut __assignment_a117) -> *mut __alt_0_monostate {
        __union::__get_alt_e8a3(&raw mut (*__v).base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_5ff8(__v: *mut __assignment_60f8) -> *mut __alt_0_9e94 {
        __union::__get_alt_0cc2(&raw mut (*__v).base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_9fd1(__v: *mut __assignment_93cb) -> *mut __alt_0_3cbf {
        __union::__get_alt_ff37(&raw mut (*__v).base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_a70e(__v: *mut __assignment___traits_Flag_Flag) -> *mut __alt_0_Flag {
        __union::__access___get_alt___union_0_0_Flag_Flag_ref___union_0_0_Flag_Flag_ref_in_place_index_t_0_47_dab31(
            &raw mut (*__v).base.base.base.base.base.__data,
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_0_b675(__v: *mut __assignment___traits_GenericKind_u32) -> *mut __alt_0_GenericKind {
        __union::__access___get_alt___union_0_0_GenericKind_u32_ref___union_0_0_GenericKind_u32_ref_in_place_index__b2ee1(&raw mut (*__v).base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_7ef9(__v: *mut __assignment_5254) -> *mut __alt_0_FunctionType {
        __union::__get_alt_74ae(&raw mut (*__v).base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_533a(__v: *mut __base_1_CopyableAny_c312) -> *mut __alt_0_CopyableAny {
        __union::__get_alt_c09d(&raw mut (*__v).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_1553(__v: *mut __base_1_CopyableAny_c312) -> *mut __alt_0_CopyableAny {
        __union::__get_alt_c345(&raw mut (*__v).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_e10d(__v: *mut __base_1_CopyableAny_5146) -> *mut __alt_0_CopyableAny {
        __union::__get_alt_672e(&raw mut (*__v).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_fdb2(__v: *mut __base_1_CopyableAny_5146) -> *mut __alt_0_CopyableAny {
        __union::__get_alt_0b20(&raw mut (*__v).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_aec6(__v: *mut __base_1_49a7) -> *mut __alt_0_ElementOfImplCorpusType {
        __union::__get_alt_a881(&raw mut (*__v).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_d008(__v: *mut __base_1_9e50) -> *mut __alt_0_ElementOfImplCorpusType {
        __union::__get_alt_546d(&raw mut (*__v).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_3e2e(__v: *mut __base_1_monostate_dce1) -> *mut __alt_0_monostate {
        __union::__get_alt_e8a3(&raw mut (*__v).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_2ce8(__v: *mut __base_1_monostate_dce1) -> *mut __alt_0_monostate {
        __union::__get_alt_7fd8(&raw mut (*__v).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_21db(__v: *mut __base_1_monostate_a896) -> *mut __alt_0_monostate {
        __union::__get_alt_dfb9(&raw mut (*__v).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_d50a(__v: *mut __base_1_2ded) -> *mut __alt_0_1c6f {
        __union::__get_alt_f2d7(&raw mut (*__v).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_2cde(__v: *mut __base_1_2ded) -> *mut __alt_0_1c6f {
        __union::__get_alt_1202(&raw mut (*__v).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_1df3(__v: *mut __base_1_9fc3) -> *mut __alt_0_9e94 {
        __union::__get_alt_0cc2(&raw mut (*__v).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_3036(__v: *mut __base_1_9fc3) -> *mut __alt_0_9e94 {
        __union::__get_alt_fe98(&raw mut (*__v).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_ca5f(__v: *mut __base_1_FunctionType_a40a) -> *mut __alt_0_FunctionType {
        __union::__get_alt_74ae(&raw mut (*__v).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_c9b1(__v: *mut __base_1_FunctionType_a40a) -> *mut __alt_0_FunctionType {
        __union::__get_alt_d008(&raw mut (*__v).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_ea91(__v: *mut __impl_i8_ElementOfImplCorpusType) -> *mut __alt_0_i8 {
        __union::__get_alt_4cc6(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_cc62(__v: *mut __impl_CopyableAny_94ea) -> *mut __alt_0_CopyableAny {
        __union::__get_alt_c09d(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_e904(__v: *mut __impl_CopyableAny_3f19) -> *mut __alt_0_CopyableAny {
        __union::__get_alt_672e(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_6953(__v: *mut __impl_a508) -> *mut __alt_0_ElementOfImplCorpusType {
        __union::__get_alt_94cd(&raw mut (*(__v as *mut __base_0_af66)).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_7dd6(
        __v: *mut __impl_ElementOfImplCorpusType_i32,
    ) -> *mut __alt_0_ElementOfImplCorpusType {
        __union::__get_alt_5b06(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_9c52(__v: *mut __impl_5027) -> *mut __alt_0_ElementOfImplCorpusType {
        __union::__get_alt_2ef3(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_c010(__v: *mut __impl_49a2) -> *mut __alt_0_ElementOfImplCorpusType {
        __union::__get_alt_2944(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_b469(
        __v: *mut __impl_ElementOfImplCorpusType_u32,
    ) -> *mut __alt_0_ElementOfImplCorpusType {
        __union::__get_alt_bc8d(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_f1b6(__v: *mut __impl_5eb5) -> *mut __alt_0_tuple_ElementOfImplCorpusType {
        __union::__get_alt_cb1a(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_3ba4(__v: *mut __impl_e2d6) -> *mut __alt_0_1c6f {
        __union::__get_alt_f2d7(&raw mut (*(__v as *mut __base_1_2ded)).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_aeb1(__v: *mut __impl_5f4a) -> *mut __alt_0_9e94 {
        __union::__get_alt_0cc2(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_8091(__v: *mut __impl_bc6e) -> *mut __alt_0_3cbf {
        __union::__get_alt_ff37(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_34e4(__v: *mut __impl_61cb) -> *mut __alt_0_Local_WasmModuleObject {
        __union::__get_alt_29ed(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __access___get_alt_0___impl_Flag_Flag_ref___impl_Flag_Flag_ref_488_3bc32(
        __v: *mut __impl_Flag_Flag,
    ) -> *mut __alt_0_Flag {
        __union::__access___get_alt___union_0_0_Flag_Flag_ref___union_0_0_Flag_Flag_ref_in_place_index_t_0_47_dab31(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_0___impl_GenericKind_u32_ref___impl_GenericKind_u32_ref_488_8b730(
        __v: *mut __impl_GenericKind_u32,
    ) -> *mut __alt_0_GenericKind {
        __union::__access___get_alt___union_0_0_GenericKind_u32_ref___union_0_0_GenericKind_u32_ref_in_place_index__b2ee1(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_6370(__v: *mut __impl_FunctionType_e8f2) -> *mut __alt_0_FunctionType {
        __union::__get_alt_74ae(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __access___get_alt_0___impl_NumType_RefType_ref___impl_NumType_RefType_ref_488_f7011(
        __v: *mut __impl_NumType_RefType,
    ) -> *mut __alt_0_NumType {
        __union::__access___get_alt___union_0_0_NumType_RefType_ref___union_0_0_NumType_RefType_ref_in_place_index__2e56f(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_1_850e(__v: *const __base_1_CopyableAny_c312) -> *const __alt_1_CopyableAny {
        __union::__get_alt_41fa(&raw const (*__v).__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_9ad2(__v: *const __base_1_CopyableAny_5146) -> *const __alt_1_tuple_list_CopyableAny {
        __union::__get_alt_ad9d(&raw const (*__v).__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_9e87(__v: *const __base_1_49a7) -> *const __alt_1_82e1 {
        __union::__get_alt_2265(&raw const (*__v).__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_776d(__v: *const __base_1_9e50) -> *const __alt_1_82e1 {
        __union::__get_alt_fd08(&raw const (*__v).__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_ebbe(__v: *const __base_1_monostate_dce1) -> *const __alt_1_vector_Edge {
        __union::__get_alt_4ca0(&raw const (*__v).__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_4910(__v: *const __base_1_monostate_a896) -> *const __alt_1_usize {
        __union::__get_alt_a9cd(&raw const (*__v).__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_91ee(__v: *const __base_1_2ded) -> *const __alt_1_67f6 {
        __union::__get_alt_d7a4(&raw const (*__v).__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_ab28(__v: *const __base_1_9fc3) -> *const __alt_1_8647 {
        __union::__get_alt_ca34(&raw const (*__v).__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_6d48(__v: *const __base_1_FunctionType_a40a) -> *const __alt_1_StructType {
        __union::__get_alt_d853(&raw const (*__v).__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_dc73(
        __v: *const __impl_i8_ElementOfImplCorpusType,
    ) -> *const __alt_1_ElementOfImplCorpusType {
        __union::__get_alt_786e(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_bd2e(__v: *const __impl_CopyableAny_94ea) -> *const __alt_1_CopyableAny {
        __union::__get_alt_41fa(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_eaff(__v: *const __impl_CopyableAny_3f19) -> *const __alt_1_tuple_list_CopyableAny {
        __union::__get_alt_ad9d(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_7cb2(__v: *const __impl_a508) -> *const __alt_1_ElementOfImplCorpusType {
        __union::__get_alt_10b0(&raw const (*(__v as *const __base_0_af66)).__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_602a(__v: *const __impl_ElementOfImplCorpusType_i32) -> *const __alt_1_i32 {
        __union::__get_alt_bd3f(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_d360(__v: *const __impl_5027) -> *const __alt_1_82e1 {
        __union::__get_alt_2265(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_14c8(__v: *const __impl_49a2) -> *const __alt_1_82e1 {
        __union::__get_alt_fd08(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_1df8(__v: *const __impl_ElementOfImplCorpusType_u32) -> *const __alt_1_u32 {
        __union::__get_alt_bb7a(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_737f(__v: *const __impl_monostate_2404) -> *const __alt_1_vector_Edge {
        __union::__get_alt_4ca0(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_6cf6(__v: *const __impl_monostate_usize_382a) -> *const __alt_1_usize {
        __union::__get_alt_a9cd(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_ef4e(__v: *const __impl_5eb5) -> *const __alt_1_6e2a {
        __union::__get_alt_ae32(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_3ba6(__v: *const __impl_e2d6) -> *const __alt_1_67f6 {
        __union::__get_alt_d7a4(&raw const (*(__v as *const __base_1_2ded)).__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_0770(__v: *const __impl_5f4a) -> *const __alt_1_8647 {
        __union::__get_alt_ca34(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_781b(__v: *const __impl_bc6e) -> *const __alt_1_3b78 {
        __union::__get_alt_ad5f(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __access___get_alt_1___impl_Flag_Flag_ref___impl_Flag_Flag_ref_488_f69b0(
        __v: *const __impl_Flag_Flag,
    ) -> *const __alt_1_Flag {
        __union::__access___get_alt___union_0_0_Flag_Flag_ref_1___union_0_0_Flag_Flag_ref_in_place_index_t_1_48_9a88b(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_1,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_1___impl_GenericKind_u32_ref___impl_GenericKind_u32_ref_488_99f87(
        __v: *const __impl_GenericKind_u32,
    ) -> *const __alt_1_u32 {
        __union::__get_alt_4aa8(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_09c2(__v: *const __impl_FunctionType_e8f2) -> *const __alt_1_StructType {
        __union::__get_alt_d853(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __access___get_alt_1___impl_NumType_RefType_ref___impl_NumType_RefType_ref_488_15e02(
        __v: *const __impl_NumType_RefType,
    ) -> *const __alt_1_RefType {
        __union::__get_alt_8f1a(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_f375(__v: *mut __assignment_7f76) -> *mut __alt_1_ElementOfImplCorpusType {
        __union::__get_alt_250b(&raw mut (*__v).base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_dfa9(__v: *mut __assignment_4429) -> *mut __alt_1_CopyableAny {
        __union::__get_alt_dad2(&raw mut (*__v).base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_27fb(__v: *mut __assignment_0557) -> *mut __alt_1_tuple_list_CopyableAny {
        __union::__get_alt_96bd(&raw mut (*__v).base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_7715(__v: *mut __assignment_7871) -> *mut __alt_1_ElementOfImplCorpusType {
        __union::__get_alt_6b66(&raw mut (*(__v as *mut __base_0_af66)).__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_f0a9(__v: *mut __assignment_4de0) -> *mut __alt_1_i32 {
        __union::__get_alt_a5be(&raw mut (*__v).base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_681a(__v: *mut __assignment_fcfa) -> *mut __alt_1_82e1 {
        __union::__get_alt_81e3(&raw mut (*__v).base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_9b7d(__v: *mut __assignment_9978) -> *mut __alt_1_82e1 {
        __union::__get_alt_5997(&raw mut (*__v).base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_3c90(__v: *mut __assignment_bfbe) -> *mut __alt_1_u32 {
        __union::__get_alt_9c5f(&raw mut (*__v).base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_c93a(__v: *mut __assignment_a117) -> *mut __alt_1_vector_Edge {
        __union::__get_alt_355c(&raw mut (*__v).base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_6ad5(__v: *mut __assignment_09bf) -> *mut __alt_1_usize {
        __union::__get_alt_74af(&raw mut (*__v).base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_6717(__v: *mut __assignment_60f8) -> *mut __alt_1_8647 {
        __union::__get_alt_9f84(&raw mut (*__v).base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_fdbf(__v: *mut __assignment_93cb) -> *mut __alt_1_3b78 {
        __union::__get_alt_fbac(&raw mut (*__v).base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_0907(__v: *mut __assignment___traits_Flag_Flag) -> *mut __alt_1_Flag {
        __union::__access___get_alt___union_0_0_Flag_Flag_ref_1___union_0_0_Flag_Flag_ref_in_place_index_t_1_48_4b776(
            &raw mut (*__v).base.base.base.base.base.__data,
            in_place_index_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_1_058f(__v: *mut __assignment_5254) -> *mut __alt_1_StructType {
        __union::__get_alt_b357(&raw mut (*__v).base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_c97a(__v: *mut __base_1_CopyableAny_c312) -> *mut __alt_1_CopyableAny {
        __union::__get_alt_dad2(&raw mut (*__v).__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_54d8(__v: *mut __base_1_CopyableAny_c312) -> *mut __alt_1_CopyableAny {
        __union::__get_alt_0189(&raw mut (*__v).__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_c35c(__v: *mut __base_1_CopyableAny_5146) -> *mut __alt_1_tuple_list_CopyableAny {
        __union::__get_alt_96bd(&raw mut (*__v).__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_fd45(__v: *mut __base_1_CopyableAny_5146) -> *mut __alt_1_tuple_list_CopyableAny {
        __union::__get_alt_6495(&raw mut (*__v).__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_e6fe(__v: *mut __base_1_49a7) -> *mut __alt_1_82e1 {
        __union::__get_alt_81e3(&raw mut (*__v).__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_0e07(__v: *mut __base_1_49a7) -> *mut __alt_1_82e1 {
        __union::__get_alt_b544(&raw mut (*__v).__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_3e5c(__v: *mut __base_1_9e50) -> *mut __alt_1_82e1 {
        __union::__get_alt_5997(&raw mut (*__v).__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_e613(__v: *mut __base_1_9e50) -> *mut __alt_1_82e1 {
        __union::__get_alt_3441(&raw mut (*__v).__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_0d54(__v: *mut __base_1_monostate_dce1) -> *mut __alt_1_vector_Edge {
        __union::__get_alt_355c(&raw mut (*__v).__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_07a1(__v: *mut __base_1_monostate_dce1) -> *mut __alt_1_vector_Edge {
        __union::__get_alt_f705(&raw mut (*__v).__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_9386(__v: *mut __base_1_monostate_a896) -> *mut __alt_1_usize {
        __union::__get_alt_df90(&raw mut (*__v).__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_bf27(__v: *mut __base_1_2ded) -> *mut __alt_1_67f6 {
        __union::__get_alt_d14e(&raw mut (*__v).__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_0060(__v: *mut __base_1_2ded) -> *mut __alt_1_67f6 {
        __union::__get_alt_e6de(&raw mut (*__v).__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_170b(__v: *mut __base_1_9fc3) -> *mut __alt_1_8647 {
        __union::__get_alt_9f84(&raw mut (*__v).__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_25f1(__v: *mut __base_1_9fc3) -> *mut __alt_1_8647 {
        __union::__get_alt_0b19(&raw mut (*__v).__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_0448(__v: *mut __base_1_FunctionType_a40a) -> *mut __alt_1_StructType {
        __union::__get_alt_b357(&raw mut (*__v).__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_4d34(__v: *mut __base_1_FunctionType_a40a) -> *mut __alt_1_StructType {
        __union::__get_alt_379b(&raw mut (*__v).__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_3d58(
        __v: *mut __impl_i8_ElementOfImplCorpusType,
    ) -> *mut __alt_1_ElementOfImplCorpusType {
        __union::__get_alt_250b(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_4e60(__v: *mut __impl_CopyableAny_94ea) -> *mut __alt_1_CopyableAny {
        __union::__get_alt_dad2(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_718a(__v: *mut __impl_CopyableAny_3f19) -> *mut __alt_1_tuple_list_CopyableAny {
        __union::__get_alt_96bd(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_ea05(__v: *mut __impl_a508) -> *mut __alt_1_ElementOfImplCorpusType {
        __union::__get_alt_6b66(&raw mut (*(__v as *mut __base_0_af66)).__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_f8ea(__v: *mut __impl_ElementOfImplCorpusType_i32) -> *mut __alt_1_i32 {
        __union::__get_alt_a5be(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_ee95(__v: *mut __impl_5027) -> *mut __alt_1_82e1 {
        __union::__get_alt_81e3(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_3fb6(__v: *mut __impl_49a2) -> *mut __alt_1_82e1 {
        __union::__get_alt_5997(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_e1bb(__v: *mut __impl_ElementOfImplCorpusType_u32) -> *mut __alt_1_u32 {
        __union::__get_alt_9c5f(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_5b19(__v: *mut __impl_monostate_2404) -> *mut __alt_1_vector_Edge {
        __union::__get_alt_355c(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_111b(__v: *mut __impl_monostate_usize_382a) -> *mut __alt_1_usize {
        __union::__get_alt_74af(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_00bd(__v: *mut __impl_5eb5) -> *mut __alt_1_6e2a {
        __union::__get_alt_1082(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_bbf7(__v: *mut __impl_e2d6) -> *mut __alt_1_67f6 {
        __union::__get_alt_d14e(&raw mut (*(__v as *mut __base_1_2ded)).__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_49a8(__v: *mut __impl_5f4a) -> *mut __alt_1_8647 {
        __union::__get_alt_9f84(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_a6af(__v: *mut __impl_bc6e) -> *mut __alt_1_3b78 {
        __union::__get_alt_fbac(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __access___get_alt_1___impl_Flag_Flag_ref___impl_Flag_Flag_ref_488_afc9e(
        __v: *mut __impl_Flag_Flag,
    ) -> *mut __alt_1_Flag {
        __union::__access___get_alt___union_0_0_Flag_Flag_ref_1___union_0_0_Flag_Flag_ref_in_place_index_t_1_48_4b776(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_1,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_1___impl_GenericKind_u32_ref___impl_GenericKind_u32_ref_488_fde1b(
        __v: *mut __impl_GenericKind_u32,
    ) -> *mut __alt_1_u32 {
        __union::__get_alt_aa31(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_69e4(__v: *mut __impl_FunctionType_e8f2) -> *mut __alt_1_StructType {
        __union::__get_alt_b357(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __access___get_alt_1___impl_NumType_RefType_ref___impl_NumType_RefType_ref_488_7ca70(
        __v: *mut __impl_NumType_RefType,
    ) -> *mut __alt_1_RefType {
        __union::__get_alt_0746(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_2_1395(__v: *const __base_1_CopyableAny_c312) -> *const __alt_2_CopyableAny {
        __union::__get_alt_1f73(&raw const (*__v).__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_d32d(__v: *const __base_1_CopyableAny_5146) -> *const __alt_2_81b2 {
        __union::__get_alt_fd7f(&raw const (*__v).__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_dcd5(__v: *const __base_1_49a7) -> *const __alt_2_list_tuple_i8 {
        __union::__get_alt_fe60(&raw const (*__v).__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_40a0(__v: *const __base_1_9e50) -> *const __alt_2_list_tuple_i8 {
        __union::__get_alt_36f4(&raw const (*__v).__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_7baa(__v: *const __base_1_monostate_dce1) -> *const __alt_2_vector_ASTNode {
        __union::__get_alt_2e4c(&raw const (*__v).__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_4839(__v: *const __base_1_monostate_a896) -> *const __alt_2_f64 {
        __union::__get_alt_1dd4(&raw const (*__v).__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_1e17(__v: *const __base_1_2ded) -> *const __alt_2_56a9 {
        __union::__get_alt_da79(&raw const (*__v).__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_e49e(__v: *const __base_1_FunctionType_a40a) -> *const __alt_2_ArrayType {
        __union::__get_alt_600f(&raw const (*__v).__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_1c14(__v: *const __impl_CopyableAny_94ea) -> *const __alt_2_CopyableAny {
        __union::__get_alt_1f73(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_f4cb(__v: *const __impl_CopyableAny_3f19) -> *const __alt_2_81b2 {
        __union::__get_alt_fd7f(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_55cd(__v: *const __impl_a508) -> *const __alt_2_97e7 {
        __union::__get_alt_f7ea(&raw const (*(__v as *const __base_0_af66)).__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_4208(__v: *const __impl_5027) -> *const __alt_2_list_tuple_i8 {
        __union::__get_alt_fe60(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_6fb1(__v: *const __impl_49a2) -> *const __alt_2_list_tuple_i8 {
        __union::__get_alt_36f4(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_9731(__v: *const __impl_monostate_2404) -> *const __alt_2_vector_ASTNode {
        __union::__get_alt_2e4c(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_e6f8(__v: *const __impl_monostate_usize_382a) -> *const __alt_2_f64 {
        __union::__get_alt_1dd4(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_07cd(__v: *const __impl_e2d6) -> *const __alt_2_56a9 {
        __union::__get_alt_da79(&raw const (*(__v as *const __base_1_2ded)).__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_2d42(__v: *const __impl_FunctionType_e8f2) -> *const __alt_2_ArrayType {
        __union::__get_alt_600f(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_e918(__v: *mut __assignment_4429) -> *mut __alt_2_CopyableAny {
        __union::__get_alt_5521(&raw mut (*__v).base.base.base.base.base.__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_749d(__v: *mut __assignment_0557) -> *mut __alt_2_81b2 {
        __union::__get_alt_32e2(&raw mut (*__v).base.base.base.base.base.__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_3d54(__v: *mut __assignment_7871) -> *mut __alt_2_97e7 {
        __union::__get_alt_d299(&raw mut (*(__v as *mut __base_0_af66)).__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_80f8(__v: *mut __assignment_fcfa) -> *mut __alt_2_list_tuple_i8 {
        __union::__get_alt_afd4(&raw mut (*__v).base.base.base.base.base.__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_9fed(__v: *mut __assignment_9978) -> *mut __alt_2_list_tuple_i8 {
        __union::__get_alt_c55c(&raw mut (*__v).base.base.base.base.base.__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_307b(__v: *mut __assignment_a117) -> *mut __alt_2_vector_ASTNode {
        __union::__get_alt_7620(&raw mut (*__v).base.base.base.base.base.__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_c2bf(__v: *mut __assignment_09bf) -> *mut __alt_2_f64 {
        __union::__get_alt_708b(&raw mut (*__v).base.base.base.base.base.__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_e9bb(__v: *mut __assignment_5254) -> *mut __alt_2_ArrayType {
        __union::__get_alt_09cc(&raw mut (*__v).base.base.base.base.base.__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_c978(__v: *mut __base_1_CopyableAny_c312) -> *mut __alt_2_CopyableAny {
        __union::__get_alt_5521(&raw mut (*__v).__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_35fa(__v: *mut __base_1_CopyableAny_c312) -> *mut __alt_2_CopyableAny {
        __union::__get_alt_912b(&raw mut (*__v).__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_b057(__v: *mut __base_1_CopyableAny_5146) -> *mut __alt_2_81b2 {
        __union::__get_alt_32e2(&raw mut (*__v).__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_9378(__v: *mut __base_1_CopyableAny_5146) -> *mut __alt_2_81b2 {
        __union::__get_alt_f164(&raw mut (*__v).__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_8ce0(__v: *mut __base_1_49a7) -> *mut __alt_2_list_tuple_i8 {
        __union::__get_alt_afd4(&raw mut (*__v).__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_76ff(__v: *mut __base_1_49a7) -> *mut __alt_2_list_tuple_i8 {
        __union::__get_alt_71c7(&raw mut (*__v).__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_2dc7(__v: *mut __base_1_9e50) -> *mut __alt_2_list_tuple_i8 {
        __union::__get_alt_c55c(&raw mut (*__v).__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_5cf7(__v: *mut __base_1_9e50) -> *mut __alt_2_list_tuple_i8 {
        __union::__get_alt_22d1(&raw mut (*__v).__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_b47f(__v: *mut __base_1_monostate_dce1) -> *mut __alt_2_vector_ASTNode {
        __union::__get_alt_7620(&raw mut (*__v).__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_850a(__v: *mut __base_1_monostate_dce1) -> *mut __alt_2_vector_ASTNode {
        __union::__get_alt_1c71(&raw mut (*__v).__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_b846(__v: *mut __base_1_monostate_a896) -> *mut __alt_2_f64 {
        __union::__get_alt_7b1c(&raw mut (*__v).__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_380d(__v: *mut __base_1_2ded) -> *mut __alt_2_56a9 {
        __union::__get_alt_dbb2(&raw mut (*__v).__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_69d5(__v: *mut __base_1_FunctionType_a40a) -> *mut __alt_2_ArrayType {
        __union::__get_alt_09cc(&raw mut (*__v).__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_f8e5(__v: *mut __base_1_FunctionType_a40a) -> *mut __alt_2_ArrayType {
        __union::__get_alt_bba6(&raw mut (*__v).__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_7a81(__v: *mut __impl_CopyableAny_94ea) -> *mut __alt_2_CopyableAny {
        __union::__get_alt_5521(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_896f(__v: *mut __impl_CopyableAny_3f19) -> *mut __alt_2_81b2 {
        __union::__get_alt_32e2(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_bfec(__v: *mut __impl_a508) -> *mut __alt_2_97e7 {
        __union::__get_alt_d299(&raw mut (*(__v as *mut __base_0_af66)).__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_241f(__v: *mut __impl_5027) -> *mut __alt_2_list_tuple_i8 {
        __union::__get_alt_afd4(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_c5f0(__v: *mut __impl_49a2) -> *mut __alt_2_list_tuple_i8 {
        __union::__get_alt_c55c(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_45b3(__v: *mut __impl_monostate_2404) -> *mut __alt_2_vector_ASTNode {
        __union::__get_alt_7620(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_ab48(__v: *mut __impl_monostate_usize_382a) -> *mut __alt_2_f64 {
        __union::__get_alt_708b(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_40af(__v: *mut __impl_e2d6) -> *mut __alt_2_56a9 {
        __union::__get_alt_9559(&raw mut (*(__v as *mut __base_1_2ded)).__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_7919(__v: *mut __impl_FunctionType_e8f2) -> *mut __alt_2_ArrayType {
        __union::__get_alt_09cc(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_3_b04f(__v: *const __base_1_CopyableAny_c312) -> *const __alt_3_CopyableAny {
        __union::__get_alt_bc81(&raw const (*__v).__data, in_place_index_3)
    }

    #[inline]
    pub unsafe fn __get_alt_3_20c4(__v: *const __base_1_49a7) -> *const __alt_3_vector_u8 {
        __union::__get_alt_bcf4(&raw const (*__v).__data, in_place_index_3)
    }

    #[inline]
    pub unsafe fn __get_alt_3_638f(__v: *const __base_1_9e50) -> *const __alt_3_vector_u16 {
        __union::__get_alt_229b(&raw const (*__v).__data, in_place_index_3)
    }

    #[inline]
    pub unsafe fn __get_alt_3_7252(__v: *const __base_1_monostate_a896) -> *const __alt_3_string {
        __union::__get_alt_4044(&raw const (*__v).__data, in_place_index_3)
    }

    #[inline]
    pub unsafe fn __get_alt_3_2cde(__v: *const __impl_CopyableAny_94ea) -> *const __alt_3_CopyableAny {
        __union::__get_alt_bc81(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_3)
    }

    #[inline]
    pub unsafe fn __get_alt_3_38f8(__v: *const __impl_5027) -> *const __alt_3_vector_u8 {
        __union::__get_alt_bcf4(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_3)
    }

    #[inline]
    pub unsafe fn __get_alt_3_4013(__v: *const __impl_49a2) -> *const __alt_3_vector_u16 {
        __union::__get_alt_229b(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_3)
    }

    #[inline]
    pub unsafe fn __get_alt_3_8359(__v: *const __impl_monostate_usize_382a) -> *const __alt_3_string {
        __union::__get_alt_4044(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_3)
    }

    #[inline]
    pub unsafe fn __get_alt_3_3f3f(__v: *mut __assignment_4429) -> *mut __alt_3_CopyableAny {
        __union::__get_alt_a431(&raw mut (*__v).base.base.base.base.base.__data, in_place_index_3)
    }

    #[inline]
    pub unsafe fn __get_alt_3_b064(__v: *mut __assignment_fcfa) -> *mut __alt_3_vector_u8 {
        __union::__get_alt_9c34(&raw mut (*__v).base.base.base.base.base.__data, in_place_index_3)
    }

    #[inline]
    pub unsafe fn __get_alt_3_f764(__v: *mut __assignment_9978) -> *mut __alt_3_vector_u16 {
        __union::__get_alt_107e(&raw mut (*__v).base.base.base.base.base.__data, in_place_index_3)
    }

    #[inline]
    pub unsafe fn __get_alt_3_a98f(__v: *mut __assignment_09bf) -> *mut __alt_3_string {
        __union::__get_alt_f4fc(&raw mut (*__v).base.base.base.base.base.__data, in_place_index_3)
    }

    #[inline]
    pub unsafe fn __get_alt_3_5d7a(__v: *mut __base_1_CopyableAny_c312) -> *mut __alt_3_CopyableAny {
        __union::__get_alt_a431(&raw mut (*__v).__data, in_place_index_3)
    }

    #[inline]
    pub unsafe fn __get_alt_3_7100(__v: *mut __base_1_CopyableAny_c312) -> *mut __alt_3_CopyableAny {
        __union::__get_alt_cece(&raw mut (*__v).__data, in_place_index_3)
    }

    #[inline]
    pub unsafe fn __get_alt_3_7726(__v: *mut __base_1_49a7) -> *mut __alt_3_vector_u8 {
        __union::__get_alt_9c34(&raw mut (*__v).__data, in_place_index_3)
    }

    #[inline]
    pub unsafe fn __get_alt_3_50e7(__v: *mut __base_1_49a7) -> *mut __alt_3_vector_u8 {
        __union::__get_alt_277c(&raw mut (*__v).__data, in_place_index_3)
    }

    #[inline]
    pub unsafe fn __get_alt_3_1dd0(__v: *mut __base_1_9e50) -> *mut __alt_3_vector_u16 {
        __union::__get_alt_107e(&raw mut (*__v).__data, in_place_index_3)
    }

    #[inline]
    pub unsafe fn __get_alt_3_fbe6(__v: *mut __base_1_9e50) -> *mut __alt_3_vector_u16 {
        __union::__get_alt_0fd5(&raw mut (*__v).__data, in_place_index_3)
    }

    #[inline]
    pub unsafe fn __get_alt_3_7504(__v: *mut __base_1_monostate_a896) -> *mut __alt_3_string {
        __union::__get_alt_f4fc(&raw mut (*__v).__data, in_place_index_3)
    }

    #[inline]
    pub unsafe fn __get_alt_3_a9a2(__v: *mut __base_1_monostate_a896) -> *mut __alt_3_string {
        __union::__get_alt_34e7(&raw mut (*__v).__data, in_place_index_3)
    }

    #[inline]
    pub unsafe fn __get_alt_3_0dd3(__v: *mut __impl_CopyableAny_94ea) -> *mut __alt_3_CopyableAny {
        __union::__get_alt_a431(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_3)
    }

    #[inline]
    pub unsafe fn __get_alt_3_6625(__v: *mut __impl_5027) -> *mut __alt_3_vector_u8 {
        __union::__get_alt_9c34(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_3)
    }

    #[inline]
    pub unsafe fn __get_alt_3_753e(__v: *mut __impl_49a2) -> *mut __alt_3_vector_u16 {
        __union::__get_alt_107e(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_3)
    }

    #[inline]
    pub unsafe fn __get_alt_3_274a(__v: *mut __impl_monostate_usize_382a) -> *mut __alt_3_string {
        __union::__get_alt_f4fc(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_3)
    }

    #[inline]
    pub unsafe fn __get_alt_4_a7ed(__v: *const __base_1_monostate_a896) -> *const __alt_4_vector_IRObject {
        __union::__get_alt_923c(&raw const (*__v).__data, in_place_index_4)
    }

    #[inline]
    pub unsafe fn __get_alt_4_a42e(__v: *const __impl_monostate_usize_382a) -> *const __alt_4_vector_IRObject {
        __union::__get_alt_923c(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_4)
    }

    #[inline]
    pub unsafe fn __get_alt_4_5548(__v: *mut __assignment_09bf) -> *mut __alt_4_vector_IRObject {
        __union::__get_alt_68db(&raw mut (*__v).base.base.base.base.base.__data, in_place_index_4)
    }

    #[inline]
    pub unsafe fn __get_alt_4_af29(__v: *mut __base_1_monostate_a896) -> *mut __alt_4_vector_IRObject {
        __union::__get_alt_68db(&raw mut (*__v).__data, in_place_index_4)
    }

    #[inline]
    pub unsafe fn __get_alt_4_3afc(__v: *mut __base_1_monostate_a896) -> *mut __alt_4_vector_IRObject {
        __union::__get_alt_afc0(&raw mut (*__v).__data, in_place_index_4)
    }

    #[inline]
    pub unsafe fn __get_alt_4_566c(__v: *mut __impl_monostate_usize_382a) -> *mut __alt_4_vector_IRObject {
        __union::__get_alt_68db(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_4)
    }
}

impl __access___variant {
    #[inline]
    pub unsafe fn __get_alt_0_0d72(__v: *const variant_i8_ElementOfImplCorpusType) -> *const __alt_0_i8 {
        __access___base::__get_alt_0_dc85(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_8ec2(__v: *const variant_CopyableAny_dc04) -> *const __alt_0_CopyableAny {
        __access___base::__get_alt_0_ddff(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_1c96(__v: *const variant_CopyableAny_f486) -> *const __alt_0_CopyableAny {
        __access___base::__get_alt_0_184a(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_42c5(__v: *const variant_ede0) -> *const __alt_0_ElementOfImplCorpusType {
        __access___base::__get_alt_0_8883(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_b9a3(
        __v: *const variant_ElementOfImplCorpusType_i32,
    ) -> *const __alt_0_ElementOfImplCorpusType {
        __access___base::__get_alt_0_1e85(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_54cc(__v: *const variant_d3fa) -> *const __alt_0_ElementOfImplCorpusType {
        __access___base::__get_alt_0_0455(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_c4a3(__v: *const variant_e1d0) -> *const __alt_0_ElementOfImplCorpusType {
        __access___base::__get_alt_0_d0fd(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_68fc(
        __v: *const variant_ElementOfImplCorpusType_u32,
    ) -> *const __alt_0_ElementOfImplCorpusType {
        __access___base::__get_alt_0_30a3(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_0d70(__v: *const variant_monostate_0335) -> *const __alt_0_monostate {
        __access___base::__get_alt_0_03c1(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_42ca(__v: *const variant_monostate_usize_0d8c) -> *const __alt_0_monostate {
        __access___base::__get_alt_0_1d54(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_6ccd(__v: *const variant_09ab) -> *const __alt_0_tuple_ElementOfImplCorpusType {
        __access___base::__get_alt_0_b591(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_b654(__v: *const variant_00fe) -> *const __alt_0_1c6f {
        __access___base::__get_alt_0_858b(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_edd5(__v: *const variant_37e9) -> *const __alt_0_9e94 {
        __access___base::__get_alt_0_c96b(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_a5e3(__v: *const variant_1f78) -> *const __alt_0_3cbf {
        __access___base::__get_alt_0_a1ff(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __access___get_alt_0_variant_Flag_Flag_ref_variant_Flag_Flag_ref_495_cbc0c(
        __v: *const variant_Flag_Flag,
    ) -> *const __alt_0_Flag {
        __access___base::__access___get_alt_0___impl_Flag_Flag_ref___impl_Flag_Flag_ref_488_a03d5(
            &raw const (*__v).__impl_,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_0_variant_GenericKind_u32_ref(
        __v: *const variant_GenericKind_u32,
    ) -> *const __alt_0_GenericKind {
        __access___base::__access___get_alt_0___impl_GenericKind_u32_ref___impl_GenericKind_u32_ref_488_0b2de(
            &raw const (*__v).__impl_,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_0_adcc(__v: *const variant_FunctionType_a37b) -> *const __alt_0_FunctionType {
        __access___base::__get_alt_0_9159(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __access___get_alt_0_variant_NumType_RefType_ref_variant_NumType_RefType_ref_495_daf5e(
        __v: *const variant_NumType_RefType,
    ) -> *const __alt_0_NumType {
        __access___base::__access___get_alt_0___impl_NumType_RefType_ref___impl_NumType_RefType_ref_488_3c4cf(
            &raw const (*__v).__impl_,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_0_ValType_ref(__v: *const ValType) -> *const __alt_0_NumType {
        __access___base::__access___get_alt_0___impl_NumType_RefType_ref___impl_NumType_RefType_ref_488_3c4cf(
            &raw const (*__v).base.__impl_,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_0_bd3f(__v: *mut variant_i8_ElementOfImplCorpusType) -> *mut __alt_0_i8 {
        __access___base::__get_alt_0_ea91(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_67ce(__v: *mut variant_CopyableAny_dc04) -> *mut __alt_0_CopyableAny {
        __access___base::__get_alt_0_cc62(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_2c3d(__v: *mut variant_CopyableAny_f486) -> *mut __alt_0_CopyableAny {
        __access___base::__get_alt_0_e904(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_e757(__v: *mut variant_ede0) -> *mut __alt_0_ElementOfImplCorpusType {
        __access___base::__get_alt_0_6953(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_cb50(
        __v: *mut variant_ElementOfImplCorpusType_i32,
    ) -> *mut __alt_0_ElementOfImplCorpusType {
        __access___base::__get_alt_0_7dd6(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_a2b7(__v: *mut variant_d3fa) -> *mut __alt_0_ElementOfImplCorpusType {
        __access___base::__get_alt_0_9c52(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_17d6(__v: *mut variant_e1d0) -> *mut __alt_0_ElementOfImplCorpusType {
        __access___base::__get_alt_0_c010(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_0150(
        __v: *mut variant_ElementOfImplCorpusType_u32,
    ) -> *mut __alt_0_ElementOfImplCorpusType {
        __access___base::__get_alt_0_b469(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_e77c(__v: *mut variant_09ab) -> *mut __alt_0_tuple_ElementOfImplCorpusType {
        __access___base::__get_alt_0_f1b6(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_4c0b(__v: *mut variant_00fe) -> *mut __alt_0_1c6f {
        __access___base::__get_alt_0_3ba4(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_e912(__v: *mut variant_37e9) -> *mut __alt_0_9e94 {
        __access___base::__get_alt_0_aeb1(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_41f0(__v: *mut variant_1f78) -> *mut __alt_0_3cbf {
        __access___base::__get_alt_0_8091(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_e654(__v: *mut variant_5f3a) -> *mut __alt_0_Local_WasmModuleObject {
        __access___base::__get_alt_0_34e4(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __access___get_alt_0_variant_Flag_Flag_ref_variant_Flag_Flag_ref_495_3187c(
        __v: *mut variant_Flag_Flag,
    ) -> *mut __alt_0_Flag {
        __access___base::__access___get_alt_0___impl_Flag_Flag_ref___impl_Flag_Flag_ref_488_3bc32(
            &raw mut (*__v).__impl_,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_0_1783(__v: *mut variant_FunctionType_a37b) -> *mut __alt_0_FunctionType {
        __access___base::__get_alt_0_6370(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __access___get_alt_0_variant_NumType_RefType_ref_variant_NumType_RefType_ref_495_10a2c(
        __v: *mut variant_NumType_RefType,
    ) -> *mut __alt_0_NumType {
        __access___base::__access___get_alt_0___impl_NumType_RefType_ref___impl_NumType_RefType_ref_488_f7011(
            &raw mut (*__v).__impl_,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_1_74a7(
        __v: *const variant_i8_ElementOfImplCorpusType,
    ) -> *const __alt_1_ElementOfImplCorpusType {
        __access___base::__get_alt_1_dc73(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_ff85(__v: *const variant_CopyableAny_dc04) -> *const __alt_1_CopyableAny {
        __access___base::__get_alt_1_bd2e(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_4345(__v: *const variant_CopyableAny_f486) -> *const __alt_1_tuple_list_CopyableAny {
        __access___base::__get_alt_1_eaff(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_5f34(__v: *const variant_ede0) -> *const __alt_1_ElementOfImplCorpusType {
        __access___base::__get_alt_1_7cb2(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_3389(__v: *const variant_ElementOfImplCorpusType_i32) -> *const __alt_1_i32 {
        __access___base::__get_alt_1_602a(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_f1ab(__v: *const variant_d3fa) -> *const __alt_1_82e1 {
        __access___base::__get_alt_1_d360(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_021c(__v: *const variant_e1d0) -> *const __alt_1_82e1 {
        __access___base::__get_alt_1_14c8(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_1866(__v: *const variant_ElementOfImplCorpusType_u32) -> *const __alt_1_u32 {
        __access___base::__get_alt_1_1df8(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_a2cb(__v: *const variant_monostate_0335) -> *const __alt_1_vector_Edge {
        __access___base::__get_alt_1_737f(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_3c1d(__v: *const variant_monostate_usize_0d8c) -> *const __alt_1_usize {
        __access___base::__get_alt_1_6cf6(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_9593(__v: *const variant_09ab) -> *const __alt_1_6e2a {
        __access___base::__get_alt_1_ef4e(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_85c0(__v: *const variant_00fe) -> *const __alt_1_67f6 {
        __access___base::__get_alt_1_3ba6(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_89aa(__v: *const variant_37e9) -> *const __alt_1_8647 {
        __access___base::__get_alt_1_0770(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_6d21(__v: *const variant_1f78) -> *const __alt_1_3b78 {
        __access___base::__get_alt_1_781b(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __access___get_alt_1_variant_Flag_Flag_ref_variant_Flag_Flag_ref_495_289f1(
        __v: *const variant_Flag_Flag,
    ) -> *const __alt_1_Flag {
        __access___base::__access___get_alt_1___impl_Flag_Flag_ref___impl_Flag_Flag_ref_488_f69b0(
            &raw const (*__v).__impl_,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_1_variant_GenericKind_u32_ref_variant_GenericKind_u32_ref_495_38a8b(
        __v: *const variant_GenericKind_u32,
    ) -> *const __alt_1_u32 {
        __access___base::__access___get_alt_1___impl_GenericKind_u32_ref___impl_GenericKind_u32_ref_488_99f87(
            &raw const (*__v).__impl_,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_1_6c4d(__v: *const variant_FunctionType_a37b) -> *const __alt_1_StructType {
        __access___base::__get_alt_1_09c2(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __access___get_alt_1_variant_NumType_RefType_ref_variant_NumType_RefType_ref_495_d19fb(
        __v: *const variant_NumType_RefType,
    ) -> *const __alt_1_RefType {
        __access___base::__access___get_alt_1___impl_NumType_RefType_ref___impl_NumType_RefType_ref_488_15e02(
            &raw const (*__v).__impl_,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_1_ValType_ref(__v: *const ValType) -> *const __alt_1_RefType {
        __access___base::__access___get_alt_1___impl_NumType_RefType_ref___impl_NumType_RefType_ref_488_15e02(
            &raw const (*__v).base.__impl_,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_1_d27f(
        __v: *mut variant_i8_ElementOfImplCorpusType,
    ) -> *mut __alt_1_ElementOfImplCorpusType {
        __access___base::__get_alt_1_3d58(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_126e(__v: *mut variant_CopyableAny_dc04) -> *mut __alt_1_CopyableAny {
        __access___base::__get_alt_1_4e60(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_d46f(__v: *mut variant_CopyableAny_f486) -> *mut __alt_1_tuple_list_CopyableAny {
        __access___base::__get_alt_1_718a(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_9995(__v: *mut variant_ede0) -> *mut __alt_1_ElementOfImplCorpusType {
        __access___base::__get_alt_1_ea05(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_e979(__v: *mut variant_ElementOfImplCorpusType_i32) -> *mut __alt_1_i32 {
        __access___base::__get_alt_1_f8ea(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_d66e(__v: *mut variant_d3fa) -> *mut __alt_1_82e1 {
        __access___base::__get_alt_1_ee95(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_c21c(__v: *mut variant_e1d0) -> *mut __alt_1_82e1 {
        __access___base::__get_alt_1_3fb6(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_f819(__v: *mut variant_ElementOfImplCorpusType_u32) -> *mut __alt_1_u32 {
        __access___base::__get_alt_1_e1bb(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_4bee(__v: *mut variant_monostate_0335) -> *mut __alt_1_vector_Edge {
        __access___base::__get_alt_1_5b19(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_22a0(__v: *mut variant_monostate_usize_0d8c) -> *mut __alt_1_usize {
        __access___base::__get_alt_1_111b(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_aaac(__v: *mut variant_09ab) -> *mut __alt_1_6e2a {
        __access___base::__get_alt_1_00bd(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_d296(__v: *mut variant_00fe) -> *mut __alt_1_67f6 {
        __access___base::__get_alt_1_bbf7(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_0189(__v: *mut variant_37e9) -> *mut __alt_1_8647 {
        __access___base::__get_alt_1_49a8(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_2633(__v: *mut variant_1f78) -> *mut __alt_1_3b78 {
        __access___base::__get_alt_1_a6af(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __access___get_alt_1_variant_Flag_Flag_ref_variant_Flag_Flag_ref_495_2653e(
        __v: *mut variant_Flag_Flag,
    ) -> *mut __alt_1_Flag {
        __access___base::__access___get_alt_1___impl_Flag_Flag_ref___impl_Flag_Flag_ref_488_afc9e(
            &raw mut (*__v).__impl_,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_1_variant_GenericKind_u32_ref_variant_GenericKind_u32_ref_495_9cd0c(
        __v: *mut variant_GenericKind_u32,
    ) -> *mut __alt_1_u32 {
        __access___base::__access___get_alt_1___impl_GenericKind_u32_ref___impl_GenericKind_u32_ref_488_fde1b(
            &raw mut (*__v).__impl_,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_1_b084(__v: *mut variant_FunctionType_a37b) -> *mut __alt_1_StructType {
        __access___base::__get_alt_1_69e4(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __access___get_alt_1_variant_NumType_RefType_ref_variant_NumType_RefType_ref_495_ecc7d(
        __v: *mut variant_NumType_RefType,
    ) -> *mut __alt_1_RefType {
        __access___base::__access___get_alt_1___impl_NumType_RefType_ref___impl_NumType_RefType_ref_488_7ca70(
            &raw mut (*__v).__impl_,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_2_eee6(__v: *const variant_CopyableAny_dc04) -> *const __alt_2_CopyableAny {
        __access___base::__get_alt_2_1c14(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_2_788e(__v: *const variant_CopyableAny_f486) -> *const __alt_2_81b2 {
        __access___base::__get_alt_2_f4cb(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_2_6ab3(__v: *const variant_ede0) -> *const __alt_2_97e7 {
        __access___base::__get_alt_2_55cd(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_2_cbbd(__v: *const variant_d3fa) -> *const __alt_2_list_tuple_i8 {
        __access___base::__get_alt_2_4208(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_2_3294(__v: *const variant_e1d0) -> *const __alt_2_list_tuple_i8 {
        __access___base::__get_alt_2_6fb1(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_2_7be1(__v: *const variant_monostate_0335) -> *const __alt_2_vector_ASTNode {
        __access___base::__get_alt_2_9731(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_2_6e90(__v: *const variant_monostate_usize_0d8c) -> *const __alt_2_f64 {
        __access___base::__get_alt_2_e6f8(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_2_8879(__v: *const variant_00fe) -> *const __alt_2_56a9 {
        __access___base::__get_alt_2_07cd(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_2_81bc(__v: *const variant_FunctionType_a37b) -> *const __alt_2_ArrayType {
        __access___base::__get_alt_2_2d42(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_2_d5f1(__v: *mut variant_CopyableAny_dc04) -> *mut __alt_2_CopyableAny {
        __access___base::__get_alt_2_7a81(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_2_7cf7(__v: *mut variant_CopyableAny_f486) -> *mut __alt_2_81b2 {
        __access___base::__get_alt_2_896f(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_2_a2a7(__v: *mut variant_ede0) -> *mut __alt_2_97e7 {
        __access___base::__get_alt_2_bfec(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_2_e511(__v: *mut variant_d3fa) -> *mut __alt_2_list_tuple_i8 {
        __access___base::__get_alt_2_241f(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_2_0ff3(__v: *mut variant_e1d0) -> *mut __alt_2_list_tuple_i8 {
        __access___base::__get_alt_2_c5f0(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_2_d319(__v: *mut variant_monostate_0335) -> *mut __alt_2_vector_ASTNode {
        __access___base::__get_alt_2_45b3(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_2_cd78(__v: *mut variant_monostate_usize_0d8c) -> *mut __alt_2_f64 {
        __access___base::__get_alt_2_ab48(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_2_97e3(__v: *mut variant_00fe) -> *mut __alt_2_56a9 {
        __access___base::__get_alt_2_40af(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_2_1a86(__v: *mut variant_FunctionType_a37b) -> *mut __alt_2_ArrayType {
        __access___base::__get_alt_2_7919(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_3_159a(__v: *const variant_CopyableAny_dc04) -> *const __alt_3_CopyableAny {
        __access___base::__get_alt_3_2cde(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_3_a872(__v: *const variant_d3fa) -> *const __alt_3_vector_u8 {
        __access___base::__get_alt_3_38f8(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_3_fe03(__v: *const variant_e1d0) -> *const __alt_3_vector_u16 {
        __access___base::__get_alt_3_4013(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_3_34e9(__v: *const variant_monostate_usize_0d8c) -> *const __alt_3_string {
        __access___base::__get_alt_3_8359(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_3_b7a7(__v: *mut variant_CopyableAny_dc04) -> *mut __alt_3_CopyableAny {
        __access___base::__get_alt_3_0dd3(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_3_1ae0(__v: *mut variant_d3fa) -> *mut __alt_3_vector_u8 {
        __access___base::__get_alt_3_6625(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_3_910b(__v: *mut variant_e1d0) -> *mut __alt_3_vector_u16 {
        __access___base::__get_alt_3_753e(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_3_07df(__v: *mut variant_monostate_usize_0d8c) -> *mut __alt_3_string {
        __access___base::__get_alt_3_274a(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_4_1140(__v: *const variant_monostate_usize_0d8c) -> *const __alt_4_vector_IRObject {
        __access___base::__get_alt_4_a42e(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_4_b219(__v: *mut variant_monostate_usize_0d8c) -> *mut __alt_4_vector_IRObject {
        __access___base::__get_alt_4_566c(&raw mut (*__v).__impl_)
    }
}

impl __visitation___base {
    #[inline]
    pub unsafe fn __visit_alt_at_Lambda_987e(
        __index: usize,
        __visitor: *mut __ctor_7157___generic_construct_05c6_Lambda,
        __vs: *const __copy_constructor_20b5,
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
        __vs: *const __copy_constructor_6586,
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
        __vs: *const __copy_constructor_acda,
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
        __vs: *const __copy_constructor_ba1f,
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
        __vs: *const __copy_constructor_0c73,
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
        __vs: *const __copy_constructor_54cc,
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
        __vs: *const __copy_constructor_6182,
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
        __vs: *const __copy_constructor_bb85,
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
        __vs: *mut __move_constructor_b5ca,
    ) {
        rt::known(*__Cr___farray_fn_4_24f1f::op_index(__base___visit_alt_at_Lambda_f326___fdiagonal.p(), __index))(
            __visitor,
            __base_1_CopyableAny_c312::__variant_detail___as_base_46a97(&raw mut (*__vs).base.base.base),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_Lambda_3fc4(
        __index: usize,
        __visitor: *mut __ctor_5be1___generic_construct_2e81_Lambda,
        __vs: *mut __move_constructor_d4c0,
    ) {
        rt::known(*__Cr___farray_fn_3_ff923::op_index(__base___visit_alt_at_Lambda_3fc4___fdiagonal.p(), __index))(
            __visitor,
            __base_1_CopyableAny_5146::__variant_detail___as_base_5e242(&raw mut (*__vs).base.base.base),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_Lambda_f286(
        __index: usize,
        __visitor: *mut __ctor_d71c___generic_construct_ea7e_Lambda,
        __vs: *mut __move_constructor_0e68,
    ) {
        rt::known(*__Cr___farray_fn_4_be02c::op_index(__base___visit_alt_at_Lambda_f286___fdiagonal.p(), __index))(
            __visitor,
            __base_1_49a7::__variant_detail___as_base_24690(&raw mut (*__vs).base.base.base),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_Lambda_2466(
        __index: usize,
        __visitor: *mut __ctor_9966___generic_construct_f2bf_Lambda,
        __vs: *mut __move_constructor_2891,
    ) {
        rt::known(*__Cr___farray_fn_4_a2481::op_index(__base___visit_alt_at_Lambda_2466___fdiagonal.p(), __index))(
            __visitor,
            __base_1_9e50::__variant_detail___as_base_d0147(&raw mut (*__vs).base.base.base),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_Lambda_fd33(
        __index: usize,
        __visitor: *mut __ctor_aca6___generic_construct_1a17_Lambda,
        __vs: *mut __move_constructor_5ebd,
    ) {
        rt::known(*__Cr___farray_fn_3_a5579::op_index(__base___visit_alt_at_Lambda_fd33___fdiagonal.p(), __index))(
            __visitor,
            __base_1_monostate_dce1::__variant_detail___as_base_409b4(&raw mut (*__vs).base.base.base),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_Lambda_0853(
        __index: usize,
        __visitor: *mut __ctor_fefc___generic_construct_30a9_Lambda,
        __vs: *mut __move_constructor_507c,
    ) {
        rt::known(*__Cr___farray_fn_5_3b970::op_index(__base___visit_alt_at_Lambda_0853___fdiagonal.p(), __index))(
            __visitor,
            __base_1_monostate_a896::__variant_detail___as_base_f9397(&raw mut (*__vs).base.base.base),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_Lambda_2da6(
        __index: usize,
        __visitor: *mut __ctor_659e___generic_construct_e9f4_Lambda,
        __vs: *mut __move_constructor_c3ad,
    ) {
        rt::known(*__Cr___farray_fn_3_f07a3::op_index(__base___visit_alt_at_Lambda_2da6___fdiagonal.p(), __index))(
            __visitor,
            __base_1_2ded::__variant_detail___as_base_1aab4(__vs as *mut __base_1_2ded),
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
            __base_1_9fc3::__variant_detail___as_base_7e756(&raw mut (*__vs).base.base.base),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_at_Lambda_02e2(
        __index: usize,
        __visitor: *mut __ctor_c3ab___generic_construct_7013_Lambda,
        __vs: *mut __move_constructor_e406,
    ) {
        rt::known(*__Cr___farray_fn_3_41682::op_index(__base___visit_alt_at_Lambda_02e2___fdiagonal.p(), __index))(
            __visitor,
            __base_1_FunctionType_a40a::__variant_detail___as_base_58459(&raw mut (*__vs).base.base.base),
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
            __base_1_monostate_dce1::__variant_detail___as_base_9cbc8(&raw mut (*__vs).base.base.base.base.base),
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
            __base_1_monostate_dce1::__variant_detail___as_base_9cbc8(&raw mut (*__vs).base.base.base.base.base),
            __base_1_monostate_dce1::__variant_detail___as_base_409b4(&raw mut (*__vs_4).base.base.base.base.base.base),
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
            __base_1_FunctionType_a40a::__variant_detail___as_base_d484d(&raw mut (*__vs).base.base.base.base.base),
            __base_1_FunctionType_a40a::__variant_detail___as_base_58459(
                &raw mut (*__vs_4).base.base.base.base.base.base,
            ),
        );
    }
}

pub static __base___visit_alt_at_Lambda_f326___fdiagonal: rt::Const<__Cr___farray_fn_4_24f1f> =
    rt::Const::new(__Cr___farray_fn_4_24f1f {
        __buf_: [
            Some(
                __base___dispatcher_0::__dispatch_Lambda_ref_bfe4
                    as unsafe fn(*mut __ctor_7157___generic_construct_bcd9_Lambda, *mut __base_1_CopyableAny_c312),
            ),
            Some(
                __base___dispatcher_1::__dispatch_Lambda_ref_d71a
                    as unsafe fn(*mut __ctor_7157___generic_construct_bcd9_Lambda, *mut __base_1_CopyableAny_c312),
            ),
            Some(
                __base___dispatcher_2::__dispatch_Lambda_ref_3584
                    as unsafe fn(*mut __ctor_7157___generic_construct_bcd9_Lambda, *mut __base_1_CopyableAny_c312),
            ),
            Some(
                __base___dispatcher_3::__dispatch_Lambda_ref_6a9e
                    as unsafe fn(*mut __ctor_7157___generic_construct_bcd9_Lambda, *mut __base_1_CopyableAny_c312),
            ),
        ],
    });

pub static __base___visit_alt_at_Lambda_02e2___fdiagonal: rt::Const<__Cr___farray_fn_3_41682> =
    rt::Const::new(__Cr___farray_fn_3_41682 {
        __buf_: [
            Some(
                __base___dispatcher_0::__dispatch_Lambda_ref_36d6
                    as unsafe fn(*mut __ctor_c3ab___generic_construct_7013_Lambda, *mut __base_1_FunctionType_a40a),
            ),
            Some(
                __base___dispatcher_1::__dispatch_Lambda_ref_1607
                    as unsafe fn(*mut __ctor_c3ab___generic_construct_7013_Lambda, *mut __base_1_FunctionType_a40a),
            ),
            Some(
                __base___dispatcher_2::__dispatch_Lambda_ref_72ca
                    as unsafe fn(*mut __ctor_c3ab___generic_construct_7013_Lambda, *mut __base_1_FunctionType_a40a),
            ),
        ],
    });

pub static __base___visit_alt_at_Lambda_f703___fdiagonal: rt::Const<__Cr___farray_fn_3_a8f36> =
    rt::Const::new(__Cr___farray_fn_3_a8f36 {
        __buf_: [
            Some(
                __base___dispatcher_0::__dispatch_Lambda_ref_1e61
                    as unsafe fn(*mut __ctor_5be1___generic_construct_7c08_Lambda, *const __base_1_CopyableAny_5146),
            ),
            Some(
                __base___dispatcher_1::__dispatch_Lambda_ref_ccdc
                    as unsafe fn(*mut __ctor_5be1___generic_construct_7c08_Lambda, *const __base_1_CopyableAny_5146),
            ),
            Some(
                __base___dispatcher_2::__dispatch_Lambda_ref_cd4e
                    as unsafe fn(*mut __ctor_5be1___generic_construct_7c08_Lambda, *const __base_1_CopyableAny_5146),
            ),
        ],
    });

pub static __base___visit_alt_at_Lambda_2466___fdiagonal: rt::Const<__Cr___farray_fn_4_a2481> =
    rt::Const::new(__Cr___farray_fn_4_a2481 {
        __buf_: [
            Some(
                __base___dispatcher_0::__dispatch_Lambda_ref_ac9a
                    as unsafe fn(*mut __ctor_9966___generic_construct_f2bf_Lambda, *mut __base_1_9e50),
            ),
            Some(
                __base___dispatcher_1::__dispatch_Lambda_ref_9d29
                    as unsafe fn(*mut __ctor_9966___generic_construct_f2bf_Lambda, *mut __base_1_9e50),
            ),
            Some(
                __base___dispatcher_2::__dispatch_Lambda_ref_bba5
                    as unsafe fn(*mut __ctor_9966___generic_construct_f2bf_Lambda, *mut __base_1_9e50),
            ),
            Some(
                __base___dispatcher_3::__dispatch_Lambda_ref_794b
                    as unsafe fn(*mut __ctor_9966___generic_construct_f2bf_Lambda, *mut __base_1_9e50),
            ),
        ],
    });

pub static __base___visit_alt_at_Lambda_1ebe___fdiagonal: rt::Const<__Cr___farray_fn_4_bb9ee> =
    rt::Const::new(__Cr___farray_fn_4_bb9ee {
        __buf_: [
            Some(
                __base___dispatcher_0::__dispatch_Lambda_ref_63ce
                    as unsafe fn(*mut __ctor_d71c___generic_construct_c408_Lambda, *const __base_1_49a7),
            ),
            Some(
                __base___dispatcher_1::__dispatch_Lambda_ref_f515
                    as unsafe fn(*mut __ctor_d71c___generic_construct_c408_Lambda, *const __base_1_49a7),
            ),
            Some(
                __base___dispatcher_2::__dispatch_Lambda_ref_1054
                    as unsafe fn(*mut __ctor_d71c___generic_construct_c408_Lambda, *const __base_1_49a7),
            ),
            Some(
                __base___dispatcher_3::__dispatch_Lambda_ref_573f
                    as unsafe fn(*mut __ctor_d71c___generic_construct_c408_Lambda, *const __base_1_49a7),
            ),
        ],
    });

pub static __base___visit_alt_at_Lambda_f286___fdiagonal: rt::Const<__Cr___farray_fn_4_be02c> =
    rt::Const::new(__Cr___farray_fn_4_be02c {
        __buf_: [
            Some(
                __base___dispatcher_0::__dispatch_Lambda_ref_63e2
                    as unsafe fn(*mut __ctor_d71c___generic_construct_ea7e_Lambda, *mut __base_1_49a7),
            ),
            Some(
                __base___dispatcher_1::__dispatch_Lambda_ref_1125
                    as unsafe fn(*mut __ctor_d71c___generic_construct_ea7e_Lambda, *mut __base_1_49a7),
            ),
            Some(
                __base___dispatcher_2::__dispatch_Lambda_ref_d12a
                    as unsafe fn(*mut __ctor_d71c___generic_construct_ea7e_Lambda, *mut __base_1_49a7),
            ),
            Some(
                __base___dispatcher_3::__dispatch_Lambda_ref_d766
                    as unsafe fn(*mut __ctor_d71c___generic_construct_ea7e_Lambda, *mut __base_1_49a7),
            ),
        ],
    });

pub static __base___visit_alt_at_Lambda_c0ae___fdiagonal: rt::Const<__Cr___farray_fn_2_929a3> =
    rt::Const::new(__Cr___farray_fn_2_929a3 {
        __buf_: [
            Some(
                __base___dispatcher_0::__dispatch_Lambda_ref_7eb0
                    as unsafe fn(*mut __ctor_9bd8___generic_construct_38be_Lambda, *const __base_1_9fc3),
            ),
            Some(
                __base___dispatcher_1::__dispatch_Lambda_ref_30b4
                    as unsafe fn(*mut __ctor_9bd8___generic_construct_38be_Lambda, *const __base_1_9fc3),
            ),
        ],
    });

pub static __base___visit_alt_at_Lambda_2da6___fdiagonal: rt::Const<__Cr___farray_fn_3_f07a3> =
    rt::Const::new(__Cr___farray_fn_3_f07a3 {
        __buf_: [
            Some(
                __base___dispatcher_0::__dispatch_Lambda_ref_fc2a
                    as unsafe fn(*mut __ctor_659e___generic_construct_e9f4_Lambda, *mut __base_1_2ded),
            ),
            Some(
                __base___dispatcher_1::__dispatch_Lambda_ref_ceec
                    as unsafe fn(*mut __ctor_659e___generic_construct_e9f4_Lambda, *mut __base_1_2ded),
            ),
            Some(
                __base___dispatcher_2::__dispatch_Lambda_ref_8a32
                    as unsafe fn(*mut __ctor_659e___generic_construct_e9f4_Lambda, *mut __base_1_2ded),
            ),
        ],
    });

pub static __base___visit_alt_at_Lambda_c3dc___fdiagonal: rt::Const<__Cr___farray_fn_4_7be99> =
    rt::Const::new(__Cr___farray_fn_4_7be99 {
        __buf_: [
            Some(
                __base___dispatcher_0::__dispatch_Lambda_ref_c00e
                    as unsafe fn(*mut __ctor_9966___generic_construct_15e9_Lambda, *const __base_1_9e50),
            ),
            Some(
                __base___dispatcher_1::__dispatch_Lambda_ref_1aa1
                    as unsafe fn(*mut __ctor_9966___generic_construct_15e9_Lambda, *const __base_1_9e50),
            ),
            Some(
                __base___dispatcher_2::__dispatch_Lambda_ref_3e9d
                    as unsafe fn(*mut __ctor_9966___generic_construct_15e9_Lambda, *const __base_1_9e50),
            ),
            Some(
                __base___dispatcher_3::__dispatch_Lambda_ref_ef05
                    as unsafe fn(*mut __ctor_9966___generic_construct_15e9_Lambda, *const __base_1_9e50),
            ),
        ],
    });

pub static __base___visit_alt_at_Lambda_6450___fdiagonal: rt::Const<__Cr___farray_fn_5_2eacb> =
    rt::Const::new(__Cr___farray_fn_5_2eacb {
        __buf_: [
            Some(
                __base___dispatcher_0::__dispatch_Lambda_ref_aeb0
                    as unsafe fn(*mut __ctor_fefc___generic_construct_9641_Lambda, *const __base_1_monostate_a896),
            ),
            Some(
                __base___dispatcher_1::__dispatch_Lambda_ref_21e4
                    as unsafe fn(*mut __ctor_fefc___generic_construct_9641_Lambda, *const __base_1_monostate_a896),
            ),
            Some(
                __base___dispatcher_2::__dispatch_Lambda_ref_e383
                    as unsafe fn(*mut __ctor_fefc___generic_construct_9641_Lambda, *const __base_1_monostate_a896),
            ),
            Some(
                __base___dispatcher_3::__dispatch_Lambda_ref_151f
                    as unsafe fn(*mut __ctor_fefc___generic_construct_9641_Lambda, *const __base_1_monostate_a896),
            ),
            Some(
                __base___dispatcher_4::__dispatch_Lambda_ref_2ea4
                    as unsafe fn(*mut __ctor_fefc___generic_construct_9641_Lambda, *const __base_1_monostate_a896),
            ),
        ],
    });

pub static __base___visit_alt_at_Lambda_3b73___fdiagonal: rt::Const<__Cr___farray_fn_3_a33bd> =
    rt::Const::new(__Cr___farray_fn_3_a33bd {
        __buf_: [
            Some(
                __base___dispatcher_0_0::__dispatch_Lambda_ref_2f22
                    as unsafe fn(
                        *mut __assignment_a117___generic_assign_5ec1_Lambda,
                        *mut __base_1_monostate_dce1,
                        *const __base_1_monostate_dce1,
                    ),
            ),
            Some(
                __base___dispatcher_1_1::__dispatch_Lambda_ref_3893
                    as unsafe fn(
                        *mut __assignment_a117___generic_assign_5ec1_Lambda,
                        *mut __base_1_monostate_dce1,
                        *const __base_1_monostate_dce1,
                    ),
            ),
            Some(
                __base___dispatcher_2_2::__dispatch_Lambda_ref_b753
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
                __base___dispatcher_0::__dispatch_Lambda_ref_bdd8
                    as unsafe fn(*mut __ctor_c3ab___generic_construct_f304_Lambda, *const __base_1_FunctionType_a40a),
            ),
            Some(
                __base___dispatcher_1::__dispatch_Lambda_ref_8014
                    as unsafe fn(*mut __ctor_c3ab___generic_construct_f304_Lambda, *const __base_1_FunctionType_a40a),
            ),
            Some(
                __base___dispatcher_2::__dispatch_Lambda_ref_503d
                    as unsafe fn(*mut __ctor_c3ab___generic_construct_f304_Lambda, *const __base_1_FunctionType_a40a),
            ),
        ],
    });

pub static __base___visit_alt_at_Lambda_987e___fdiagonal: rt::Const<__Cr___farray_fn_4_de1dc> =
    rt::Const::new(__Cr___farray_fn_4_de1dc {
        __buf_: [
            Some(
                __base___dispatcher_0::__dispatch_Lambda_ref_5d36
                    as unsafe fn(*mut __ctor_7157___generic_construct_05c6_Lambda, *const __base_1_CopyableAny_c312),
            ),
            Some(
                __base___dispatcher_1::__dispatch_Lambda_ref_fc50
                    as unsafe fn(*mut __ctor_7157___generic_construct_05c6_Lambda, *const __base_1_CopyableAny_c312),
            ),
            Some(
                __base___dispatcher_2::__dispatch_Lambda_ref_5662
                    as unsafe fn(*mut __ctor_7157___generic_construct_05c6_Lambda, *const __base_1_CopyableAny_c312),
            ),
            Some(
                __base___dispatcher_3::__dispatch_Lambda_ref_4222
                    as unsafe fn(*mut __ctor_7157___generic_construct_05c6_Lambda, *const __base_1_CopyableAny_c312),
            ),
        ],
    });

pub static __base___visit_alt_at_Lambda_2ac7___fdiagonal: rt::Const<__Cr___farray_fn_3_c67c0> =
    rt::Const::new(__Cr___farray_fn_3_c67c0 {
        __buf_: [
            Some(
                __base___dispatcher_0_0::__dispatch_Lambda_ref_904d
                    as unsafe fn(
                        *mut __assignment_5254___generic_assign_dbd6_Lambda,
                        *mut __base_1_FunctionType_a40a,
                        *mut __base_1_FunctionType_a40a,
                    ),
            ),
            Some(
                __base___dispatcher_1_1::__dispatch_Lambda_ref_fc31
                    as unsafe fn(
                        *mut __assignment_5254___generic_assign_dbd6_Lambda,
                        *mut __base_1_FunctionType_a40a,
                        *mut __base_1_FunctionType_a40a,
                    ),
            ),
            Some(
                __base___dispatcher_2_2::__dispatch_Lambda_ref_55cb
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
                __base___dispatcher_0::__dispatch_Lambda_ref_4c69
                    as unsafe fn(*mut __ctor_fefc___generic_construct_30a9_Lambda, *mut __base_1_monostate_a896),
            ),
            Some(
                __base___dispatcher_1::__dispatch_Lambda_ref_bb28
                    as unsafe fn(*mut __ctor_fefc___generic_construct_30a9_Lambda, *mut __base_1_monostate_a896),
            ),
            Some(
                __base___dispatcher_2::__dispatch_Lambda_ref_23f0
                    as unsafe fn(*mut __ctor_fefc___generic_construct_30a9_Lambda, *mut __base_1_monostate_a896),
            ),
            Some(
                __base___dispatcher_3::__dispatch_Lambda_ref_6585
                    as unsafe fn(*mut __ctor_fefc___generic_construct_30a9_Lambda, *mut __base_1_monostate_a896),
            ),
            Some(
                __base___dispatcher_4::__dispatch_Lambda_ref_0772
                    as unsafe fn(*mut __ctor_fefc___generic_construct_30a9_Lambda, *mut __base_1_monostate_a896),
            ),
        ],
    });

pub static __base___visit_alt_at_Lambda_3fc4___fdiagonal: rt::Const<__Cr___farray_fn_3_ff923> =
    rt::Const::new(__Cr___farray_fn_3_ff923 {
        __buf_: [
            Some(
                __base___dispatcher_0::__dispatch_Lambda_ref_7caa
                    as unsafe fn(*mut __ctor_5be1___generic_construct_2e81_Lambda, *mut __base_1_CopyableAny_5146),
            ),
            Some(
                __base___dispatcher_1::__dispatch_Lambda_ref_9815
                    as unsafe fn(*mut __ctor_5be1___generic_construct_2e81_Lambda, *mut __base_1_CopyableAny_5146),
            ),
            Some(
                __base___dispatcher_2::__dispatch_Lambda_ref_a61c
                    as unsafe fn(*mut __ctor_5be1___generic_construct_2e81_Lambda, *mut __base_1_CopyableAny_5146),
            ),
        ],
    });

pub static __base___visit_alt_at_Lambda_fd33___fdiagonal: rt::Const<__Cr___farray_fn_3_a5579> =
    rt::Const::new(__Cr___farray_fn_3_a5579 {
        __buf_: [
            Some(
                __base___dispatcher_0::__dispatch_Lambda_ref_2a98
                    as unsafe fn(*mut __ctor_aca6___generic_construct_1a17_Lambda, *mut __base_1_monostate_dce1),
            ),
            Some(
                __base___dispatcher_1::__dispatch_Lambda_ref_5783
                    as unsafe fn(*mut __ctor_aca6___generic_construct_1a17_Lambda, *mut __base_1_monostate_dce1),
            ),
            Some(
                __base___dispatcher_2::__dispatch_Lambda_ref_8679
                    as unsafe fn(*mut __ctor_aca6___generic_construct_1a17_Lambda, *mut __base_1_monostate_dce1),
            ),
        ],
    });

pub static __base___visit_alt_at_Lambda_f8dd___fdiagonal: rt::Const<__Cr___farray_fn_3_309c6> =
    rt::Const::new(__Cr___farray_fn_3_309c6 {
        __buf_: [
            Some(
                __base___dispatcher_0_0::__dispatch_Lambda_ref_8db2
                    as unsafe fn(
                        *mut __assignment_a117___generic_assign_d70a_Lambda,
                        *mut __base_1_monostate_dce1,
                        *mut __base_1_monostate_dce1,
                    ),
            ),
            Some(
                __base___dispatcher_1_1::__dispatch_Lambda_ref_791a
                    as unsafe fn(
                        *mut __assignment_a117___generic_assign_d70a_Lambda,
                        *mut __base_1_monostate_dce1,
                        *mut __base_1_monostate_dce1,
                    ),
            ),
            Some(
                __base___dispatcher_2_2::__dispatch_Lambda_ref_d8c1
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
                __base___dispatcher_0::__dispatch_Lambda_ref_5b57
                    as unsafe fn(*mut __ctor_659e___generic_construct_db0e_Lambda, *const __base_1_2ded),
            ),
            Some(
                __base___dispatcher_1::__dispatch_Lambda_ref_3ae6
                    as unsafe fn(*mut __ctor_659e___generic_construct_db0e_Lambda, *const __base_1_2ded),
            ),
            Some(
                __base___dispatcher_2::__dispatch_Lambda_ref_bdce
                    as unsafe fn(*mut __ctor_659e___generic_construct_db0e_Lambda, *const __base_1_2ded),
            ),
        ],
    });

pub static __base___visit_alt_at_Lambda_c6e3___fdiagonal: rt::Const<__Cr___farray_fn_2_b1117> =
    rt::Const::new(__Cr___farray_fn_2_b1117 {
        __buf_: [
            Some(
                __base___dispatcher_0::__dispatch_Lambda_ref_5d9a
                    as unsafe fn(*mut __ctor_9bd8___generic_construct_0fa4_Lambda, *mut __base_1_9fc3),
            ),
            Some(
                __base___dispatcher_1::__dispatch_Lambda_ref_1310
                    as unsafe fn(*mut __ctor_9bd8___generic_construct_0fa4_Lambda, *mut __base_1_9fc3),
            ),
        ],
    });

pub static __base___visit_alt_at_Lambda_7c3d___fdiagonal: rt::Const<__Cr___farray_fn_3_2d0cd> =
    rt::Const::new(__Cr___farray_fn_3_2d0cd {
        __buf_: [
            Some(
                __base___dispatcher_0::__dispatch_Lambda_ref_a6c4
                    as unsafe fn(*mut __ctor_aca6___generic_construct_9479_Lambda, *const __base_1_monostate_dce1),
            ),
            Some(
                __base___dispatcher_1::__dispatch_Lambda_ref_04eb
                    as unsafe fn(*mut __ctor_aca6___generic_construct_9479_Lambda, *const __base_1_monostate_dce1),
            ),
            Some(
                __base___dispatcher_2::__dispatch_Lambda_ref_5708
                    as unsafe fn(*mut __ctor_aca6___generic_construct_9479_Lambda, *const __base_1_monostate_dce1),
            ),
        ],
    });

impl __visitation___base {
    #[inline]
    pub unsafe fn __visit_alt_Lambda_5b3a(__visitor: *mut __dtor_f6f8___destroy_Lambda, __vs: *mut __dtor_f6f8) {
        rt::known(*Self::__visitation___at_fn_4___farray_fn_4_ref_usize_526_d8174(
            __base___visit_alt_Lambda_5b3a___fmatrix.p(),
            __base_1_CopyableAny_c312::index(__vs as *const __base_1_CopyableAny_c312),
        ))(
            __visitor,
            __base_1_CopyableAny_c312::__variant_detail___as_base_2a227(__vs as *mut __base_1_CopyableAny_c312),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_Lambda_3bee(__visitor: *mut __dtor_960c___destroy_Lambda, __vs: *mut __dtor_960c) {
        rt::known(*Self::__visitation___at_fn_3___farray_fn_3_ref_usize_526_b3256(
            __base___visit_alt_Lambda_3bee___fmatrix.p(),
            __base_1_CopyableAny_5146::index(__vs as *const __base_1_CopyableAny_5146),
        ))(
            __visitor,
            __base_1_CopyableAny_5146::__variant_detail___as_base_04382(__vs as *mut __base_1_CopyableAny_5146),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_Lambda_c719(__visitor: *mut __dtor_5dd9___destroy_Lambda, __vs: *mut __dtor_5dd9) {
        rt::known(*Self::__visitation___at_fn_4___farray_fn_4_ref_usize_526_8dcfa(
            __base___visit_alt_Lambda_c719___fmatrix.p(),
            __base_1_49a7::index(__vs as *const __base_1_49a7),
        ))(__visitor, __base_1_49a7::__variant_detail___as_base_4b952(__vs as *mut __base_1_49a7));
    }

    #[inline]
    pub unsafe fn __visit_alt_Lambda_50fd(__visitor: *mut __dtor_1e07___destroy_Lambda, __vs: *mut __dtor_1e07) {
        rt::known(*Self::__visitation___at_fn_4___farray_fn_4_ref_usize_526_74945(
            __base___visit_alt_Lambda_50fd___fmatrix.p(),
            __base_1_9e50::index(__vs as *const __base_1_9e50),
        ))(__visitor, __base_1_9e50::__variant_detail___as_base_23557(__vs as *mut __base_1_9e50));
    }

    #[inline]
    pub unsafe fn __visit_alt_Lambda_7037(__visitor: *mut __dtor_c774___destroy_Lambda, __vs: *mut __dtor_c774) {
        rt::known(*Self::__visitation___at_fn_3___farray_fn_3_ref_usize_526_6c4e5(
            __base___visit_alt_Lambda_7037___fmatrix.p(),
            __base_1_monostate_dce1::index(__vs as *const __base_1_monostate_dce1),
        ))(
            __visitor, __base_1_monostate_dce1::__variant_detail___as_base_9cbc8(__vs as *mut __base_1_monostate_dce1)
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_Lambda_fd95(__visitor: *mut __dtor_a2b8___destroy_Lambda, __vs: *mut __dtor_a2b8) {
        rt::known(*Self::__at_fn_5(
            __base___visit_alt_Lambda_fd95___fmatrix.p(),
            __base_1_monostate_a896::index(__vs as *const __base_1_monostate_a896),
        ))(
            __visitor, __base_1_monostate_a896::__variant_detail___as_base_0e889(__vs as *mut __base_1_monostate_a896)
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_Lambda_1c8c(__visitor: *mut __dtor_a1fa___destroy_Lambda, __vs: *mut __dtor_a1fa) {
        rt::known(*Self::__visitation___at_fn_3___farray_fn_3_ref_usize_526_ad6be(
            __base___visit_alt_Lambda_1c8c___fmatrix.p(),
            __base_1_2ded::index(__vs as *const __base_1_2ded),
        ))(__visitor, __base_1_2ded::__variant_detail___as_base_e4c0f(__vs as *mut __base_1_2ded));
    }

    #[inline]
    pub unsafe fn __visit_alt_Lambda_7d2b(__visitor: *mut __dtor_7f1e___destroy_Lambda, __vs: *mut __dtor_7f1e) {
        rt::known(*Self::__visitation___at_fn_2___farray_fn_2_ref_usize_526_d0a99(
            __base___visit_alt_Lambda_7d2b___fmatrix.p(),
            __base_1_9fc3::index(__vs as *const __base_1_9fc3),
        ))(__visitor, __base_1_9fc3::__variant_detail___as_base_0c516(__vs as *mut __base_1_9fc3));
    }

    #[inline]
    pub unsafe fn __visit_alt_Lambda_538b(__visitor: *mut __dtor_4298___destroy_Lambda, __vs: *mut __dtor_4298) {
        rt::known(*Self::__visitation___at_fn_3___farray_fn_3_ref_usize_526_69c0b(
            __base___visit_alt_Lambda_538b___fmatrix.p(),
            __base_1_FunctionType_a40a::index(__vs as *const __base_1_FunctionType_a40a),
        ))(
            __visitor,
            __base_1_FunctionType_a40a::__variant_detail___as_base_d484d(__vs as *mut __base_1_FunctionType_a40a),
        );
    }
}

pub static __base___visit_alt_Lambda_c719___fmatrix: rt::Const<__Cr___farray_fn_4_4c57a> =
    rt::Const::new(__Cr___farray_fn_4_4c57a {
        __buf_: [
            Some(
                __base___dispatcher_0::__dispatch_Lambda_ref_e14e
                    as unsafe fn(*mut __dtor_5dd9___destroy_Lambda, *mut __base_1_49a7),
            ),
            Some(
                __base___dispatcher_1::__dispatch_Lambda_ref_f54f
                    as unsafe fn(*mut __dtor_5dd9___destroy_Lambda, *mut __base_1_49a7),
            ),
            Some(
                __base___dispatcher_2::__dispatch_Lambda_ref_1c78
                    as unsafe fn(*mut __dtor_5dd9___destroy_Lambda, *mut __base_1_49a7),
            ),
            Some(
                __base___dispatcher_3::__dispatch_Lambda_ref_d5ea
                    as unsafe fn(*mut __dtor_5dd9___destroy_Lambda, *mut __base_1_49a7),
            ),
        ],
    });

pub static __base___visit_alt_Lambda_50fd___fmatrix: rt::Const<__Cr___farray_fn_4_5c892> =
    rt::Const::new(__Cr___farray_fn_4_5c892 {
        __buf_: [
            Some(
                __base___dispatcher_0::__dispatch_Lambda_ref_d902
                    as unsafe fn(*mut __dtor_1e07___destroy_Lambda, *mut __base_1_9e50),
            ),
            Some(
                __base___dispatcher_1::__dispatch_Lambda_ref_f2b5
                    as unsafe fn(*mut __dtor_1e07___destroy_Lambda, *mut __base_1_9e50),
            ),
            Some(
                __base___dispatcher_2::__dispatch_Lambda_ref_f2d8
                    as unsafe fn(*mut __dtor_1e07___destroy_Lambda, *mut __base_1_9e50),
            ),
            Some(
                __base___dispatcher_3::__dispatch_Lambda_ref_505d
                    as unsafe fn(*mut __dtor_1e07___destroy_Lambda, *mut __base_1_9e50),
            ),
        ],
    });

pub static __base___visit_alt_Lambda_7037___fmatrix: rt::Const<__Cr___farray_fn_3_b1583> =
    rt::Const::new(__Cr___farray_fn_3_b1583 {
        __buf_: [
            Some(
                __base___dispatcher_0::__dispatch_Lambda_ref_80a4
                    as unsafe fn(*mut __dtor_c774___destroy_Lambda, *mut __base_1_monostate_dce1),
            ),
            Some(
                __base___dispatcher_1::__dispatch_Lambda_ref_a8d5
                    as unsafe fn(*mut __dtor_c774___destroy_Lambda, *mut __base_1_monostate_dce1),
            ),
            Some(
                __base___dispatcher_2::__dispatch_Lambda_ref_ccf8
                    as unsafe fn(*mut __dtor_c774___destroy_Lambda, *mut __base_1_monostate_dce1),
            ),
        ],
    });

pub static __base___visit_alt_Lambda_1c8c___fmatrix: rt::Const<__Cr___farray_fn_3_b4c5c> =
    rt::Const::new(__Cr___farray_fn_3_b4c5c {
        __buf_: [
            Some(
                __base___dispatcher_0::__dispatch_Lambda_ref_85a9
                    as unsafe fn(*mut __dtor_a1fa___destroy_Lambda, *mut __base_1_2ded),
            ),
            Some(
                __base___dispatcher_1::__dispatch_Lambda_ref_25dc
                    as unsafe fn(*mut __dtor_a1fa___destroy_Lambda, *mut __base_1_2ded),
            ),
            Some(
                __base___dispatcher_2::__dispatch_Lambda_ref_100c
                    as unsafe fn(*mut __dtor_a1fa___destroy_Lambda, *mut __base_1_2ded),
            ),
        ],
    });

pub static __base___visit_alt_Lambda_fd95___fmatrix: rt::Const<__Cr___farray_fn_5_d1dfe> =
    rt::Const::new(__Cr___farray_fn_5_d1dfe {
        __buf_: [
            Some(
                __base___dispatcher_0::__dispatch_Lambda_ref_54a8
                    as unsafe fn(*mut __dtor_a2b8___destroy_Lambda, *mut __base_1_monostate_a896),
            ),
            Some(
                __base___dispatcher_1::__dispatch_Lambda_ref_d9cc
                    as unsafe fn(*mut __dtor_a2b8___destroy_Lambda, *mut __base_1_monostate_a896),
            ),
            Some(
                __base___dispatcher_2::__dispatch_Lambda_ref_c6cb
                    as unsafe fn(*mut __dtor_a2b8___destroy_Lambda, *mut __base_1_monostate_a896),
            ),
            Some(
                __base___dispatcher_3::__dispatch_Lambda_ref_f2f1
                    as unsafe fn(*mut __dtor_a2b8___destroy_Lambda, *mut __base_1_monostate_a896),
            ),
            Some(
                __base___dispatcher_4::__dispatch_Lambda_ref_eb3c
                    as unsafe fn(*mut __dtor_a2b8___destroy_Lambda, *mut __base_1_monostate_a896),
            ),
        ],
    });

pub static __base___visit_alt_Lambda_538b___fmatrix: rt::Const<__Cr___farray_fn_3_4dbe2> =
    rt::Const::new(__Cr___farray_fn_3_4dbe2 {
        __buf_: [
            Some(
                __base___dispatcher_0::__dispatch_Lambda_ref_a2a3
                    as unsafe fn(*mut __dtor_4298___destroy_Lambda, *mut __base_1_FunctionType_a40a),
            ),
            Some(
                __base___dispatcher_1::__dispatch_Lambda_ref_608d
                    as unsafe fn(*mut __dtor_4298___destroy_Lambda, *mut __base_1_FunctionType_a40a),
            ),
            Some(
                __base___dispatcher_2::__dispatch_Lambda_ref_fb1d
                    as unsafe fn(*mut __dtor_4298___destroy_Lambda, *mut __base_1_FunctionType_a40a),
            ),
        ],
    });

pub static __base___visit_alt_Lambda_7d2b___fmatrix: rt::Const<__Cr___farray_fn_2_b0dc8> =
    rt::Const::new(__Cr___farray_fn_2_b0dc8 {
        __buf_: [
            Some(
                __base___dispatcher_0::__dispatch_Lambda_ref_2807
                    as unsafe fn(*mut __dtor_7f1e___destroy_Lambda, *mut __base_1_9fc3),
            ),
            Some(
                __base___dispatcher_1::__dispatch_Lambda_ref_49f8
                    as unsafe fn(*mut __dtor_7f1e___destroy_Lambda, *mut __base_1_9fc3),
            ),
        ],
    });

pub static __base___visit_alt_Lambda_3bee___fmatrix: rt::Const<__Cr___farray_fn_3_df8d5> =
    rt::Const::new(__Cr___farray_fn_3_df8d5 {
        __buf_: [
            Some(
                __base___dispatcher_0::__dispatch_Lambda_ref_1bbf
                    as unsafe fn(*mut __dtor_960c___destroy_Lambda, *mut __base_1_CopyableAny_5146),
            ),
            Some(
                __base___dispatcher_1::__dispatch_Lambda_ref_fad1
                    as unsafe fn(*mut __dtor_960c___destroy_Lambda, *mut __base_1_CopyableAny_5146),
            ),
            Some(
                __base___dispatcher_2::__dispatch_Lambda_ref_1677
                    as unsafe fn(*mut __dtor_960c___destroy_Lambda, *mut __base_1_CopyableAny_5146),
            ),
        ],
    });

pub static __base___visit_alt_Lambda_5b3a___fmatrix: rt::Const<__Cr___farray_fn_4_e2eea> =
    rt::Const::new(__Cr___farray_fn_4_e2eea {
        __buf_: [
            Some(
                __base___dispatcher_0::__dispatch_Lambda_ref_e9b2
                    as unsafe fn(*mut __dtor_f6f8___destroy_Lambda, *mut __base_1_CopyableAny_c312),
            ),
            Some(
                __base___dispatcher_1::__dispatch_Lambda_ref_310f
                    as unsafe fn(*mut __dtor_f6f8___destroy_Lambda, *mut __base_1_CopyableAny_c312),
            ),
            Some(
                __base___dispatcher_2::__dispatch_Lambda_ref_db8f
                    as unsafe fn(*mut __dtor_f6f8___destroy_Lambda, *mut __base_1_CopyableAny_c312),
            ),
            Some(
                __base___dispatcher_3::__dispatch_Lambda_ref_5ae7
                    as unsafe fn(*mut __dtor_f6f8___destroy_Lambda, *mut __base_1_CopyableAny_c312),
            ),
        ],
    });

impl __visitation___base {
    #[inline]
    pub unsafe fn __visitation___at_fn_fn_ref_520_7daaf(
        __elem: *const Option<unsafe fn(*mut __dtor_f6f8___destroy_Lambda, *mut __base_1_CopyableAny_c312)>,
    ) -> *const Option<unsafe fn(*mut __dtor_f6f8___destroy_Lambda, *mut __base_1_CopyableAny_c312)> {
        __elem
    }

    #[inline]
    pub unsafe fn __visitation___at_fn_fn_ref_520_5351c(
        __elem: *const Option<unsafe fn(*mut __dtor_960c___destroy_Lambda, *mut __base_1_CopyableAny_5146)>,
    ) -> *const Option<unsafe fn(*mut __dtor_960c___destroy_Lambda, *mut __base_1_CopyableAny_5146)> {
        __elem
    }

    #[inline]
    pub unsafe fn __visitation___at_fn_fn_ref_520_fe666(
        __elem: *const Option<unsafe fn(*mut __dtor_5dd9___destroy_Lambda, *mut __base_1_49a7)>,
    ) -> *const Option<unsafe fn(*mut __dtor_5dd9___destroy_Lambda, *mut __base_1_49a7)> {
        __elem
    }

    #[inline]
    pub unsafe fn __visitation___at_fn_fn_ref_520_4b5c7(
        __elem: *const Option<unsafe fn(*mut __dtor_1e07___destroy_Lambda, *mut __base_1_9e50)>,
    ) -> *const Option<unsafe fn(*mut __dtor_1e07___destroy_Lambda, *mut __base_1_9e50)> {
        __elem
    }

    #[inline]
    pub unsafe fn __visitation___at_fn_fn_ref_520_b7ff3(
        __elem: *const Option<unsafe fn(*mut __dtor_c774___destroy_Lambda, *mut __base_1_monostate_dce1)>,
    ) -> *const Option<unsafe fn(*mut __dtor_c774___destroy_Lambda, *mut __base_1_monostate_dce1)> {
        __elem
    }

    #[inline]
    pub unsafe fn __visitation___at_fn_fn_ref_520_a1a32(
        __elem: *const Option<unsafe fn(*mut __dtor_a2b8___destroy_Lambda, *mut __base_1_monostate_a896)>,
    ) -> *const Option<unsafe fn(*mut __dtor_a2b8___destroy_Lambda, *mut __base_1_monostate_a896)> {
        __elem
    }

    #[inline]
    pub unsafe fn __visitation___at_fn_fn_ref_520_9b038(
        __elem: *const Option<unsafe fn(*mut __dtor_a1fa___destroy_Lambda, *mut __base_1_2ded)>,
    ) -> *const Option<unsafe fn(*mut __dtor_a1fa___destroy_Lambda, *mut __base_1_2ded)> {
        __elem
    }

    #[inline]
    pub unsafe fn __visitation___at_fn_fn_ref_520_5a538(
        __elem: *const Option<unsafe fn(*mut __dtor_7f1e___destroy_Lambda, *mut __base_1_9fc3)>,
    ) -> *const Option<unsafe fn(*mut __dtor_7f1e___destroy_Lambda, *mut __base_1_9fc3)> {
        __elem
    }

    #[inline]
    pub unsafe fn __visitation___at_fn_fn_ref_520_36c2d(
        __elem: *const Option<unsafe fn(*mut __dtor_4298___destroy_Lambda, *mut __base_1_FunctionType_a40a)>,
    ) -> *const Option<unsafe fn(*mut __dtor_4298___destroy_Lambda, *mut __base_1_FunctionType_a40a)> {
        __elem
    }

    #[inline]
    pub unsafe fn __visitation___at_fn_4___farray_fn_4_ref_usize_526_d8174(
        __elems: *const __Cr___farray_fn_4_e2eea,
        __index: usize,
    ) -> *const Option<unsafe fn(*mut __dtor_f6f8___destroy_Lambda, *mut __base_1_CopyableAny_c312)> {
        Self::__visitation___at_fn_fn_ref_520_7daaf(__Cr___farray_fn_4_e2eea::op_index(__elems, __index))
    }

    #[inline]
    pub unsafe fn __visitation___at_fn_3___farray_fn_3_ref_usize_526_b3256(
        __elems: *const __Cr___farray_fn_3_df8d5,
        __index: usize,
    ) -> *const Option<unsafe fn(*mut __dtor_960c___destroy_Lambda, *mut __base_1_CopyableAny_5146)> {
        Self::__visitation___at_fn_fn_ref_520_5351c(__Cr___farray_fn_3_df8d5::op_index(__elems, __index))
    }

    #[inline]
    pub unsafe fn __visitation___at_fn_4___farray_fn_4_ref_usize_526_8dcfa(
        __elems: *const __Cr___farray_fn_4_4c57a,
        __index: usize,
    ) -> *const Option<unsafe fn(*mut __dtor_5dd9___destroy_Lambda, *mut __base_1_49a7)> {
        Self::__visitation___at_fn_fn_ref_520_fe666(__Cr___farray_fn_4_4c57a::op_index(__elems, __index))
    }

    #[inline]
    pub unsafe fn __visitation___at_fn_4___farray_fn_4_ref_usize_526_74945(
        __elems: *const __Cr___farray_fn_4_5c892,
        __index: usize,
    ) -> *const Option<unsafe fn(*mut __dtor_1e07___destroy_Lambda, *mut __base_1_9e50)> {
        Self::__visitation___at_fn_fn_ref_520_4b5c7(__Cr___farray_fn_4_5c892::op_index(__elems, __index))
    }

    #[inline]
    pub unsafe fn __visitation___at_fn_3___farray_fn_3_ref_usize_526_6c4e5(
        __elems: *const __Cr___farray_fn_3_b1583,
        __index: usize,
    ) -> *const Option<unsafe fn(*mut __dtor_c774___destroy_Lambda, *mut __base_1_monostate_dce1)> {
        Self::__visitation___at_fn_fn_ref_520_b7ff3(__Cr___farray_fn_3_b1583::op_index(__elems, __index))
    }

    #[inline]
    pub unsafe fn __at_fn_5(
        __elems: *const __Cr___farray_fn_5_d1dfe,
        __index: usize,
    ) -> *const Option<unsafe fn(*mut __dtor_a2b8___destroy_Lambda, *mut __base_1_monostate_a896)> {
        Self::__visitation___at_fn_fn_ref_520_a1a32(__Cr___farray_fn_5_d1dfe::op_index(__elems, __index))
    }

    #[inline]
    pub unsafe fn __visitation___at_fn_3___farray_fn_3_ref_usize_526_ad6be(
        __elems: *const __Cr___farray_fn_3_b4c5c,
        __index: usize,
    ) -> *const Option<unsafe fn(*mut __dtor_a1fa___destroy_Lambda, *mut __base_1_2ded)> {
        Self::__visitation___at_fn_fn_ref_520_9b038(__Cr___farray_fn_3_b4c5c::op_index(__elems, __index))
    }

    #[inline]
    pub unsafe fn __visitation___at_fn_2___farray_fn_2_ref_usize_526_d0a99(
        __elems: *const __Cr___farray_fn_2_b0dc8,
        __index: usize,
    ) -> *const Option<unsafe fn(*mut __dtor_7f1e___destroy_Lambda, *mut __base_1_9fc3)> {
        Self::__visitation___at_fn_fn_ref_520_5a538(__Cr___farray_fn_2_b0dc8::op_index(__elems, __index))
    }

    #[inline]
    pub unsafe fn __visitation___at_fn_3___farray_fn_3_ref_usize_526_69c0b(
        __elems: *const __Cr___farray_fn_3_4dbe2,
        __index: usize,
    ) -> *const Option<unsafe fn(*mut __dtor_4298___destroy_Lambda, *mut __base_1_FunctionType_a40a)> {
        Self::__visitation___at_fn_fn_ref_520_36c2d(__Cr___farray_fn_3_4dbe2::op_index(__elems, __index))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base___dispatcher_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base___dispatcher_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base___dispatcher_4 {
    pub _empty: u8,
}

impl __base___dispatcher_0_0 {
    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_2f22(
        __f: *mut __assignment_a117___generic_assign_5ec1_Lambda,
        __vs: *mut __base_1_monostate_dce1,
        __vs_3: *const __base_1_monostate_dce1,
    ) {
        __invoke_Lambda_3bdb(__f, __access___base::__get_alt_0_3e2e(__vs), __access___base::__get_alt_0_edbd(__vs_3));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_8db2(
        __f: *mut __assignment_a117___generic_assign_d70a_Lambda,
        __vs: *mut __base_1_monostate_dce1,
        __vs_3: *mut __base_1_monostate_dce1,
    ) {
        __invoke_Lambda_c0e8(__f, __access___base::__get_alt_0_3e2e(__vs), __access___base::__get_alt_0_2ce8(__vs_3));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_904d(
        __f: *mut __assignment_5254___generic_assign_dbd6_Lambda,
        __vs: *mut __base_1_FunctionType_a40a,
        __vs_3: *mut __base_1_FunctionType_a40a,
    ) {
        __invoke_Lambda_f9aa(__f, __access___base::__get_alt_0_ca5f(__vs), __access___base::__get_alt_0_c9b1(__vs_3));
    }
}

impl __base___dispatcher_0 {
    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_e9b2(
        __f: *mut __dtor_f6f8___destroy_Lambda,
        __vs: *mut __base_1_CopyableAny_c312,
    ) {
        __Cr___invoke_Lambda___alt_0_CopyableAny_ref_Lambda_ref___alt_0_CopyableAny_ref_88_458fc(
            __f,
            __access___base::__get_alt_0_533a(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_1bbf(
        __f: *mut __dtor_960c___destroy_Lambda,
        __vs: *mut __base_1_CopyableAny_5146,
    ) {
        __Cr___invoke_Lambda___alt_0_CopyableAny_ref_Lambda_ref___alt_0_CopyableAny_ref_88_65f09(
            __f,
            __access___base::__get_alt_0_e10d(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_e14e(__f: *mut __dtor_5dd9___destroy_Lambda, __vs: *mut __base_1_49a7) {}

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_d902(__f: *mut __dtor_1e07___destroy_Lambda, __vs: *mut __base_1_9e50) {}

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_80a4(
        __f: *mut __dtor_c774___destroy_Lambda,
        __vs: *mut __base_1_monostate_dce1,
    ) {
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_54a8(
        __f: *mut __dtor_a2b8___destroy_Lambda,
        __vs: *mut __base_1_monostate_a896,
    ) {
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_85a9(__f: *mut __dtor_a1fa___destroy_Lambda, __vs: *mut __base_1_2ded) {
        __invoke_Lambda_125d(__f, __access___base::__get_alt_0_d50a(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_2807(__f: *mut __dtor_7f1e___destroy_Lambda, __vs: *mut __base_1_9fc3) {
        __invoke_Lambda_846e(__f, __access___base::__get_alt_0_1df3(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_a2a3(
        __f: *mut __dtor_4298___destroy_Lambda,
        __vs: *mut __base_1_FunctionType_a40a,
    ) {
        __Cr___invoke_Lambda___alt_0_FunctionType_ref_Lambda_ref___alt_0_FunctionType_ref_88_0761d(
            __f,
            __access___base::__get_alt_0_ca5f(__vs),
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
            __access___base::__get_alt_0_67ae(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_63ce(
        __f: *mut __ctor_d71c___generic_construct_c408_Lambda,
        __vs: *const __base_1_49a7,
    ) {
        __invoke_Lambda_643d(__f, *__access___base::__get_alt_0_1459(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_c00e(
        __f: *mut __ctor_9966___generic_construct_15e9_Lambda,
        __vs: *const __base_1_9e50,
    ) {
        __invoke_Lambda_dd50(__f, *__access___base::__get_alt_0_d2bf(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_a6c4(
        __f: *mut __ctor_aca6___generic_construct_9479_Lambda,
        __vs: *const __base_1_monostate_dce1,
    ) {
        __Cr___invoke_Lambda___alt_0_monostate_ref_Lambda_ref___alt_0_monostate_ref_88_da0e5(
            __f,
            *__access___base::__get_alt_0_edbd(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_aeb0(
        __f: *mut __ctor_fefc___generic_construct_9641_Lambda,
        __vs: *const __base_1_monostate_a896,
    ) {
        __Cr___invoke_Lambda___alt_0_monostate_ref_Lambda_ref___alt_0_monostate_ref_88_66e8f(
            __f,
            *__access___base::__get_alt_0_3463(__vs),
        );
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
            __access___base::__get_alt_0_1553(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_7caa(
        __f: *mut __ctor_5be1___generic_construct_2e81_Lambda,
        __vs: *mut __base_1_CopyableAny_5146,
    ) {
        __Cr___invoke_Lambda___alt_0_CopyableAny_Lambda_ref___alt_0_CopyableAny_ref_88_a679d(
            __f,
            __access___base::__get_alt_0_fdb2(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_63e2(
        __f: *mut __ctor_d71c___generic_construct_ea7e_Lambda,
        __vs: *mut __base_1_49a7,
    ) {
        __invoke_Lambda_ceee(__f, *__access___base::__get_alt_0_aec6(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_ac9a(
        __f: *mut __ctor_9966___generic_construct_f2bf_Lambda,
        __vs: *mut __base_1_9e50,
    ) {
        __invoke_Lambda_63ae(__f, *__access___base::__get_alt_0_d008(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_2a98(
        __f: *mut __ctor_aca6___generic_construct_1a17_Lambda,
        __vs: *mut __base_1_monostate_dce1,
    ) {
        __Cr___invoke_Lambda___alt_0_monostate_Lambda_ref___alt_0_monostate_ref_88_af0f0(
            __f,
            *__access___base::__get_alt_0_2ce8(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_4c69(
        __f: *mut __ctor_fefc___generic_construct_30a9_Lambda,
        __vs: *mut __base_1_monostate_a896,
    ) {
        __Cr___invoke_Lambda___alt_0_monostate_Lambda_ref___alt_0_monostate_ref_88_95b89(
            __f,
            *__access___base::__get_alt_0_21db(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_fc2a(
        __f: *mut __ctor_659e___generic_construct_e9f4_Lambda,
        __vs: *mut __base_1_2ded,
    ) {
        __invoke_Lambda_924b(__f, __access___base::__get_alt_0_2cde(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_5d9a(
        __f: *mut __ctor_9bd8___generic_construct_0fa4_Lambda,
        __vs: *mut __base_1_9fc3,
    ) {
        __invoke_Lambda_b2ce(__f, __access___base::__get_alt_0_3036(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_36d6(
        __f: *mut __ctor_c3ab___generic_construct_7013_Lambda,
        __vs: *mut __base_1_FunctionType_a40a,
    ) {
        __invoke_Lambda___alt_0_FunctionType(__f, __access___base::__get_alt_0_c9b1(__vs));
    }
}

impl __base___dispatcher_1_1 {
    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_3893(
        __f: *mut __assignment_a117___generic_assign_5ec1_Lambda,
        __vs: *mut __base_1_monostate_dce1,
        __vs_3: *const __base_1_monostate_dce1,
    ) {
        __invoke_Lambda_f1b4(__f, __access___base::__get_alt_1_0d54(__vs), __access___base::__get_alt_1_ebbe(__vs_3));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_791a(
        __f: *mut __assignment_a117___generic_assign_d70a_Lambda,
        __vs: *mut __base_1_monostate_dce1,
        __vs_3: *mut __base_1_monostate_dce1,
    ) {
        __invoke_Lambda_0ab0(__f, __access___base::__get_alt_1_0d54(__vs), __access___base::__get_alt_1_07a1(__vs_3));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_fc31(
        __f: *mut __assignment_5254___generic_assign_dbd6_Lambda,
        __vs: *mut __base_1_FunctionType_a40a,
        __vs_3: *mut __base_1_FunctionType_a40a,
    ) {
        __invoke_Lambda_d597(__f, __access___base::__get_alt_1_0448(__vs), __access___base::__get_alt_1_4d34(__vs_3));
    }
}

impl __base___dispatcher_1 {
    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_310f(
        __f: *mut __dtor_f6f8___destroy_Lambda,
        __vs: *mut __base_1_CopyableAny_c312,
    ) {
        __Cr___invoke_Lambda___alt_1_CopyableAny_ref_Lambda_ref___alt_1_CopyableAny_ref_88_29621(
            __f,
            __access___base::__get_alt_1_c97a(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_fad1(
        __f: *mut __dtor_960c___destroy_Lambda,
        __vs: *mut __base_1_CopyableAny_5146,
    ) {
        __invoke_Lambda_74b2(__f, __access___base::__get_alt_1_c35c(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_f54f(__f: *mut __dtor_5dd9___destroy_Lambda, __vs: *mut __base_1_49a7) {
        __invoke_Lambda_d57a(__f, __access___base::__get_alt_1_e6fe(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_f2b5(__f: *mut __dtor_1e07___destroy_Lambda, __vs: *mut __base_1_9e50) {
        __invoke_Lambda_dddf(__f, __access___base::__get_alt_1_3e5c(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_a8d5(
        __f: *mut __dtor_c774___destroy_Lambda,
        __vs: *mut __base_1_monostate_dce1,
    ) {
        __Cr___invoke_Lambda___alt_1_vector_Edge_ref_Lambda_ref___alt_1_vector_Edge_ref_88_b3a2f(
            __f,
            __access___base::__get_alt_1_0d54(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_d9cc(
        __f: *mut __dtor_a2b8___destroy_Lambda,
        __vs: *mut __base_1_monostate_a896,
    ) {
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_25dc(__f: *mut __dtor_a1fa___destroy_Lambda, __vs: *mut __base_1_2ded) {
        __invoke_Lambda_2149(__f, __access___base::__get_alt_1_bf27(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_49f8(__f: *mut __dtor_7f1e___destroy_Lambda, __vs: *mut __base_1_9fc3) {
        __invoke_Lambda_5897(__f, __access___base::__get_alt_1_170b(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_608d(
        __f: *mut __dtor_4298___destroy_Lambda,
        __vs: *mut __base_1_FunctionType_a40a,
    ) {
        __Cr___invoke_Lambda___alt_1_StructType_ref_Lambda_ref___alt_1_StructType_ref_88_b48b8(
            __f,
            __access___base::__get_alt_1_0448(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_fc50(
        __f: *mut __ctor_7157___generic_construct_05c6_Lambda,
        __vs: *const __base_1_CopyableAny_c312,
    ) {
        __Cr___invoke_Lambda___alt_1_CopyableAny_ref_Lambda_ref___alt_1_CopyableAny_ref_88_2dfc8(
            __f,
            __access___base::__get_alt_1_850e(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_ccdc(
        __f: *mut __ctor_5be1___generic_construct_7c08_Lambda,
        __vs: *const __base_1_CopyableAny_5146,
    ) {
        __invoke_Lambda_23b7(__f, __access___base::__get_alt_1_9ad2(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_f515(
        __f: *mut __ctor_d71c___generic_construct_c408_Lambda,
        __vs: *const __base_1_49a7,
    ) {
        __invoke_Lambda_339d(__f, __access___base::__get_alt_1_9e87(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_1aa1(
        __f: *mut __ctor_9966___generic_construct_15e9_Lambda,
        __vs: *const __base_1_9e50,
    ) {
        __invoke_Lambda_16ef(__f, __access___base::__get_alt_1_776d(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_04eb(
        __f: *mut __ctor_aca6___generic_construct_9479_Lambda,
        __vs: *const __base_1_monostate_dce1,
    ) {
        __Cr___invoke_Lambda___alt_1_vector_Edge_ref_Lambda_ref___alt_1_vector_Edge_ref_88_7dd25(
            __f,
            __access___base::__get_alt_1_ebbe(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_21e4(
        __f: *mut __ctor_fefc___generic_construct_9641_Lambda,
        __vs: *const __base_1_monostate_a896,
    ) {
        __invoke_Lambda___alt_1_usize_ref(__f, *__access___base::__get_alt_1_4910(__vs));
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
        __invoke_Lambda___alt_1_CopyableAny(__f, __access___base::__get_alt_1_54d8(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_9815(
        __f: *mut __ctor_5be1___generic_construct_2e81_Lambda,
        __vs: *mut __base_1_CopyableAny_5146,
    ) {
        __invoke_Lambda_92dc(__f, __access___base::__get_alt_1_fd45(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_1125(
        __f: *mut __ctor_d71c___generic_construct_ea7e_Lambda,
        __vs: *mut __base_1_49a7,
    ) {
        __invoke_Lambda_1606(__f, __access___base::__get_alt_1_0e07(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_9d29(
        __f: *mut __ctor_9966___generic_construct_f2bf_Lambda,
        __vs: *mut __base_1_9e50,
    ) {
        __invoke_Lambda_f429(__f, __access___base::__get_alt_1_e613(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_5783(
        __f: *mut __ctor_aca6___generic_construct_1a17_Lambda,
        __vs: *mut __base_1_monostate_dce1,
    ) {
        __invoke_Lambda___alt_1_vector_Edge(__f, __access___base::__get_alt_1_07a1(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_bb28(
        __f: *mut __ctor_fefc___generic_construct_30a9_Lambda,
        __vs: *mut __base_1_monostate_a896,
    ) {
        __invoke_Lambda___alt_1_usize(__f, *__access___base::__get_alt_1_9386(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_ceec(
        __f: *mut __ctor_659e___generic_construct_e9f4_Lambda,
        __vs: *mut __base_1_2ded,
    ) {
        __invoke_Lambda_2e77(__f, __access___base::__get_alt_1_0060(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_1310(
        __f: *mut __ctor_9bd8___generic_construct_0fa4_Lambda,
        __vs: *mut __base_1_9fc3,
    ) {
        __invoke_Lambda_e3be(__f, __access___base::__get_alt_1_25f1(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_1607(
        __f: *mut __ctor_c3ab___generic_construct_7013_Lambda,
        __vs: *mut __base_1_FunctionType_a40a,
    ) {
        __invoke_Lambda___alt_1_StructType(__f, __access___base::__get_alt_1_4d34(__vs));
    }
}

impl __base___dispatcher_2_2 {
    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_b753(
        __f: *mut __assignment_a117___generic_assign_5ec1_Lambda,
        __vs: *mut __base_1_monostate_dce1,
        __vs_3: *const __base_1_monostate_dce1,
    ) {
        __invoke_Lambda_f22a(__f, __access___base::__get_alt_2_b47f(__vs), __access___base::__get_alt_2_7baa(__vs_3));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_d8c1(
        __f: *mut __assignment_a117___generic_assign_d70a_Lambda,
        __vs: *mut __base_1_monostate_dce1,
        __vs_3: *mut __base_1_monostate_dce1,
    ) {
        __invoke_Lambda_1526(__f, __access___base::__get_alt_2_b47f(__vs), __access___base::__get_alt_2_850a(__vs_3));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_55cb(
        __f: *mut __assignment_5254___generic_assign_dbd6_Lambda,
        __vs: *mut __base_1_FunctionType_a40a,
        __vs_3: *mut __base_1_FunctionType_a40a,
    ) {
        __invoke_Lambda_feac(__f, __access___base::__get_alt_2_69d5(__vs), __access___base::__get_alt_2_f8e5(__vs_3));
    }
}

impl __base___dispatcher_2 {
    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_db8f(
        __f: *mut __dtor_f6f8___destroy_Lambda,
        __vs: *mut __base_1_CopyableAny_c312,
    ) {
        __Cr___invoke_Lambda___alt_2_CopyableAny_ref_Lambda_ref___alt_2_CopyableAny_ref_88_1201e(
            __f,
            __access___base::__get_alt_2_c978(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_1677(
        __f: *mut __dtor_960c___destroy_Lambda,
        __vs: *mut __base_1_CopyableAny_5146,
    ) {
        __invoke_Lambda_28a3(__f, __access___base::__get_alt_2_b057(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_1c78(__f: *mut __dtor_5dd9___destroy_Lambda, __vs: *mut __base_1_49a7) {
        __Cr___invoke_Lambda___alt_2_list_tuple_i8_ref_Lambda_ref___alt_2_list_tuple_i8_ref_88_c4414(
            __f,
            __access___base::__get_alt_2_8ce0(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_f2d8(__f: *mut __dtor_1e07___destroy_Lambda, __vs: *mut __base_1_9e50) {
        __Cr___invoke_Lambda___alt_2_list_tuple_i8_ref_Lambda_ref___alt_2_list_tuple_i8_ref_88_e3dca(
            __f,
            __access___base::__get_alt_2_2dc7(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_ccf8(
        __f: *mut __dtor_c774___destroy_Lambda,
        __vs: *mut __base_1_monostate_dce1,
    ) {
        __invoke_Lambda_34fd(__f, __access___base::__get_alt_2_b47f(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_c6cb(
        __f: *mut __dtor_a2b8___destroy_Lambda,
        __vs: *mut __base_1_monostate_a896,
    ) {
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_100c(__f: *mut __dtor_a1fa___destroy_Lambda, __vs: *mut __base_1_2ded) {}

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_fb1d(
        __f: *mut __dtor_4298___destroy_Lambda,
        __vs: *mut __base_1_FunctionType_a40a,
    ) {
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_5662(
        __f: *mut __ctor_7157___generic_construct_05c6_Lambda,
        __vs: *const __base_1_CopyableAny_c312,
    ) {
        __Cr___invoke_Lambda___alt_2_CopyableAny_ref_Lambda_ref___alt_2_CopyableAny_ref_88_dc60b(
            __f,
            __access___base::__get_alt_2_1395(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_cd4e(
        __f: *mut __ctor_5be1___generic_construct_7c08_Lambda,
        __vs: *const __base_1_CopyableAny_5146,
    ) {
        __invoke_Lambda_efe4(__f, __access___base::__get_alt_2_d32d(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_1054(
        __f: *mut __ctor_d71c___generic_construct_c408_Lambda,
        __vs: *const __base_1_49a7,
    ) {
        __Cr___invoke_Lambda___alt_2_list_tuple_i8_ref_Lambda_ref___alt_2_list_tuple_i8_ref_88_3a2ab(
            __f,
            __access___base::__get_alt_2_dcd5(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_3e9d(
        __f: *mut __ctor_9966___generic_construct_15e9_Lambda,
        __vs: *const __base_1_9e50,
    ) {
        __Cr___invoke_Lambda___alt_2_list_tuple_i8_ref_Lambda_ref___alt_2_list_tuple_i8_ref_88_0b603(
            __f,
            __access___base::__get_alt_2_40a0(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_5708(
        __f: *mut __ctor_aca6___generic_construct_9479_Lambda,
        __vs: *const __base_1_monostate_dce1,
    ) {
        __invoke_Lambda_fcdf(__f, __access___base::__get_alt_2_7baa(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_e383(
        __f: *mut __ctor_fefc___generic_construct_9641_Lambda,
        __vs: *const __base_1_monostate_a896,
    ) {
        __invoke_Lambda___alt_2_f64_ref(__f, *__access___base::__get_alt_2_4839(__vs));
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
        __invoke_Lambda___alt_2_CopyableAny(__f, __access___base::__get_alt_2_35fa(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_a61c(
        __f: *mut __ctor_5be1___generic_construct_2e81_Lambda,
        __vs: *mut __base_1_CopyableAny_5146,
    ) {
        __invoke_Lambda_e4ff(__f, __access___base::__get_alt_2_9378(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_d12a(
        __f: *mut __ctor_d71c___generic_construct_ea7e_Lambda,
        __vs: *mut __base_1_49a7,
    ) {
        __Cr___invoke_Lambda___alt_2_list_tuple_i8_Lambda_ref___alt_2_list_tuple_i8_ref_88_495ea(
            __f,
            __access___base::__get_alt_2_76ff(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_bba5(
        __f: *mut __ctor_9966___generic_construct_f2bf_Lambda,
        __vs: *mut __base_1_9e50,
    ) {
        __Cr___invoke_Lambda___alt_2_list_tuple_i8_Lambda_ref___alt_2_list_tuple_i8_ref_88_9f488(
            __f,
            __access___base::__get_alt_2_5cf7(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_8679(
        __f: *mut __ctor_aca6___generic_construct_1a17_Lambda,
        __vs: *mut __base_1_monostate_dce1,
    ) {
        __invoke_Lambda___alt_2_vector_ASTNode(__f, __access___base::__get_alt_2_850a(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_23f0(
        __f: *mut __ctor_fefc___generic_construct_30a9_Lambda,
        __vs: *mut __base_1_monostate_a896,
    ) {
        __invoke_Lambda___alt_2_f64(__f, *__access___base::__get_alt_2_b846(__vs));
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
        __invoke_Lambda___alt_2_ArrayType(__f, __access___base::__get_alt_2_f8e5(__vs));
    }
}

impl __base___dispatcher_3 {
    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_5ae7(
        __f: *mut __dtor_f6f8___destroy_Lambda,
        __vs: *mut __base_1_CopyableAny_c312,
    ) {
        __Cr___invoke_Lambda___alt_3_CopyableAny_ref_Lambda_ref___alt_3_CopyableAny_ref_88_0e093(
            __f,
            __access___base::__get_alt_3_5d7a(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_d5ea(__f: *mut __dtor_5dd9___destroy_Lambda, __vs: *mut __base_1_49a7) {
        __Cr___invoke_Lambda___alt_3_vector_u8_ref_Lambda_ref___alt_3_vector_u8_ref_88_7c1bb(
            __f,
            __access___base::__get_alt_3_7726(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_505d(__f: *mut __dtor_1e07___destroy_Lambda, __vs: *mut __base_1_9e50) {
        __Cr___invoke_Lambda___alt_3_vector_u16_ref_Lambda_ref___alt_3_vector_u16_ref_88_9e2ba(
            __f,
            __access___base::__get_alt_3_1dd0(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_f2f1(
        __f: *mut __dtor_a2b8___destroy_Lambda,
        __vs: *mut __base_1_monostate_a896,
    ) {
        __Cr___invoke_Lambda___alt_3_string_ref_Lambda_ref___alt_3_string_ref_88_315f7(
            __f,
            __access___base::__get_alt_3_7504(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_4222(
        __f: *mut __ctor_7157___generic_construct_05c6_Lambda,
        __vs: *const __base_1_CopyableAny_c312,
    ) {
        __Cr___invoke_Lambda___alt_3_CopyableAny_ref_Lambda_ref___alt_3_CopyableAny_ref_88_f8e2e(
            __f,
            __access___base::__get_alt_3_b04f(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_573f(
        __f: *mut __ctor_d71c___generic_construct_c408_Lambda,
        __vs: *const __base_1_49a7,
    ) {
        __Cr___invoke_Lambda___alt_3_vector_u8_ref_Lambda_ref___alt_3_vector_u8_ref_88_81824(
            __f,
            __access___base::__get_alt_3_20c4(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_ef05(
        __f: *mut __ctor_9966___generic_construct_15e9_Lambda,
        __vs: *const __base_1_9e50,
    ) {
        __Cr___invoke_Lambda___alt_3_vector_u16_ref_Lambda_ref___alt_3_vector_u16_ref_88_9cb7f(
            __f,
            __access___base::__get_alt_3_638f(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_151f(
        __f: *mut __ctor_fefc___generic_construct_9641_Lambda,
        __vs: *const __base_1_monostate_a896,
    ) {
        __Cr___invoke_Lambda___alt_3_string_ref_Lambda_ref___alt_3_string_ref_88_ee9bd(
            __f,
            __access___base::__get_alt_3_7252(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_6a9e(
        __f: *mut __ctor_7157___generic_construct_bcd9_Lambda,
        __vs: *mut __base_1_CopyableAny_c312,
    ) {
        __invoke_Lambda___alt_3_CopyableAny(__f, __access___base::__get_alt_3_7100(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_d766(
        __f: *mut __ctor_d71c___generic_construct_ea7e_Lambda,
        __vs: *mut __base_1_49a7,
    ) {
        __invoke_Lambda___alt_3_vector_u8(__f, __access___base::__get_alt_3_50e7(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_794b(
        __f: *mut __ctor_9966___generic_construct_f2bf_Lambda,
        __vs: *mut __base_1_9e50,
    ) {
        __invoke_Lambda___alt_3_vector_u16(__f, __access___base::__get_alt_3_fbe6(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_6585(
        __f: *mut __ctor_fefc___generic_construct_30a9_Lambda,
        __vs: *mut __base_1_monostate_a896,
    ) {
        __invoke_Lambda___alt_3_string(__f, __access___base::__get_alt_3_a9a2(__vs));
    }
}

impl __base___dispatcher_4 {
    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_eb3c(
        __f: *mut __dtor_a2b8___destroy_Lambda,
        __vs: *mut __base_1_monostate_a896,
    ) {
        __invoke_Lambda_c6b0(__f, __access___base::__get_alt_4_af29(__vs));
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
        __invoke_Lambda___alt_4_vector_IRObject(__f, __access___base::__get_alt_4_3afc(__vs));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_0_i8 {
    pub __value: i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_0_CopyableAny {
    pub __value: CopyableAny,
}

impl __alt_0_CopyableAny {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CopyableAny::dtor(&raw mut (*this).__value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_0_ElementOfImplCorpusType {
    pub __value: ElementOfImplCorpusType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_0_ExitCodeT {
    pub __value: ExitCodeT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_0_tuple_ElementOfImplCorpusType {
    pub __value: tuple_ElementOfImplCorpusType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_0_1c6f {
    pub __value: tuple_4b37,
}

impl __alt_0_1c6f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { tuple_4b37::dtor(&raw mut (*this).__value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_0_9e94 {
    pub __value: tuple_7018,
}

impl __alt_0_9e94 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { tuple_7018::dtor(&raw mut (*this).__value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_0_3cbf {
    pub __value: tuple_8365,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_0_Flag {
    pub __value: Flag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_0_GenericKind {
    pub __value: GenericKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_0_FunctionType {
    pub __value: FunctionType,
}

impl __alt_0_FunctionType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FunctionType::dtor(&raw mut (*this).__value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_0_NumType {
    pub __value: NumType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_1_CopyableAny {
    pub __value: CopyableAny,
}

impl __alt_1_CopyableAny {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CopyableAny::dtor(&raw mut (*this).__value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_1_ElementOfImplCorpusType {
    pub __value: ElementOfImplCorpusType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_1_SignalT {
    pub __value: SignalT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_1_i32 {
    pub __value: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_1_82e1 {
    pub __value: list_ff33,
}

impl __alt_1_82e1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { list_ff33::dtor(&raw mut (*this).__value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_1_tuple_list_CopyableAny {
    pub __value: tuple_list_CopyableAny,
}

impl __alt_1_tuple_list_CopyableAny {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { tuple_list_CopyableAny::dtor(&raw mut (*this).__value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_1_8647 {
    pub __value: tuple_7018,
}

impl __alt_1_8647 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { tuple_7018::dtor(&raw mut (*this).__value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_1_67f6 {
    pub __value: tuple_a178,
}

impl __alt_1_67f6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { tuple_a178::dtor(&raw mut (*this).__value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_1_3b78 {
    pub __value: tuple_tuple_ElementOfImplCorpusType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_1_6e2a {
    pub __value: tuple_7caf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_1_vector_Edge {
    pub __value: vector_Edge,
}

impl __alt_1_vector_Edge {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_Edge::dtor(&raw mut (*this).__value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_1_u32 {
    pub __value: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_1_usize {
    pub __value: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_1_Flag {
    pub __value: Flag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_1_RefType {
    pub __value: RefType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_1_StructType {
    pub __value: StructType,
}

impl __alt_1_StructType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StructType::dtor(&raw mut (*this).__value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_2_f64 {
    pub __value: f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_2_CopyableAny {
    pub __value: CopyableAny,
}

impl __alt_2_CopyableAny {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CopyableAny::dtor(&raw mut (*this).__value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_2_list_tuple_i8 {
    pub __value: list_tuple_i8,
}

impl __alt_2_list_tuple_i8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { list_tuple_i8::dtor(&raw mut (*this).__value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_2_97e7 {
    pub __value: tuple_cefd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_2_81b2 {
    pub __value: tuple_list_tuple_string_CopyableAny,
}

impl __alt_2_81b2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { tuple_list_tuple_string_CopyableAny::dtor(&raw mut (*this).__value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_2_56a9 {
    pub __value: tuple_07ea,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_2_vector_ASTNode {
    pub __value: vector_ASTNode,
}

impl __alt_2_vector_ASTNode {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_ASTNode::dtor(&raw mut (*this).__value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_2_ArrayType {
    pub __value: ArrayType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_3_CopyableAny {
    pub __value: CopyableAny,
}

impl __alt_3_CopyableAny {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CopyableAny::dtor(&raw mut (*this).__value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_3_string {
    pub __value: string,
}

impl __alt_3_string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).__value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_3_vector_u8 {
    pub __value: vector_u8,
}

impl __alt_3_vector_u8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_u8::dtor(&raw mut (*this).__value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_3_vector_u16 {
    pub __value: __Cr_vector_u16_afb8d,
}

impl __alt_3_vector_u16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_vector_u16_afb8d::dtor(&raw mut (*this).__value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_4_vector_IRObject {
    pub __value: vector_IRObject,
}

impl __alt_4_vector_IRObject {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_IRObject::dtor(&raw mut (*this).__value); }
}

impl __alt_0_i8 {
    #[inline]
    pub unsafe fn new_i8(p1: in_place_t, __args: i8) -> Self { Self { __value: __args } }
}

impl __alt_0_CopyableAny {
    #[inline]
    pub unsafe fn new_CopyableAny_ref(p1: in_place_t, __args: *const CopyableAny) -> Self {
        Self { __value: CopyableAny::internal_new_CopyableAny_ref_11b81(__args) }
    }

    #[inline]
    pub unsafe fn new_CopyableAny(p1: in_place_t, __args: *mut CopyableAny) -> Self {
        Self { __value: CopyableAny::internal_new_CopyableAny_ref_1c830(__args) }
    }
}

impl __alt_0_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn new_ElementOfImplCorpusType_ref(p1: in_place_t, __args: ElementOfImplCorpusType) -> Self {
        Self { __value: __args }
    }

    #[inline]
    pub unsafe fn new_ElementOfImplCorpusType(p1: in_place_t, __args: ElementOfImplCorpusType) -> Self {
        Self { __value: __args }
    }
}

impl __alt_0_ExitCodeT {
    #[inline]
    pub unsafe fn new_ExitCodeT(p1: in_place_t, __args: ExitCodeT) -> Self { Self { __value: __args } }
}

impl __alt_0_monostate {
    #[inline]
    pub unsafe fn new(p1: in_place_t) -> Self { Self { __value: rt::zeroed!(monostate) } }

    #[inline]
    pub unsafe fn new_monostate_ref(p1: in_place_t, __args: monostate) -> Self { Self { __value: __args } }
}

impl __alt_0_tuple_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn new_tuple_ElementOfImplCorpusType(p1: in_place_t, __args: tuple_ElementOfImplCorpusType) -> Self {
        Self { __value: __args }
    }
}

impl __alt_0_1c6f {
    #[inline]
    pub unsafe fn ctor_4ecc(this: *mut Self, p1: in_place_t, __args: *const tuple_4b37) {
        tuple_4b37::__Cr_ctor_tuple_4b37_ref_5ff42(&raw mut (*this).__value, __args);
    }

    #[inline]
    pub unsafe fn ctor_4c7c(this: *mut Self, p1: in_place_t, __args: *mut tuple_4b37) {
        tuple_4b37::__Cr_ctor_tuple_4b37_ref_9744f(&raw mut (*this).__value, __args);
    }
}

impl __alt_0_9e94 {
    #[inline]
    pub unsafe fn ctor_6b2d(this: *mut Self, p1: in_place_t, __args: *const tuple_7018) {
        tuple_7018::__Cr_ctor_tuple_7018_ref_376aa(&raw mut (*this).__value, __args);
    }

    #[inline]
    pub unsafe fn ctor_095f(this: *mut Self, p1: in_place_t, __args: *mut tuple_7018) {
        tuple_7018::__Cr_ctor_tuple_7018_ref_8c52f(&raw mut (*this).__value, __args);
    }
}

impl __alt_0_3cbf {
    #[inline]
    pub unsafe fn new_9366(p1: in_place_t, __args: *mut tuple_8365) -> Self { Self { __value: *__args } }
}

impl __alt_0_Flag {
    #[inline]
    pub unsafe fn new_Flag(p1: in_place_t, __args: Flag) -> Self { Self { __value: __args } }
}

impl __alt_0_GenericKind {
    #[inline]
    pub unsafe fn new_GenericKind_ref(p1: in_place_t, __args: GenericKind) -> Self { Self { __value: __args } }

    #[inline]
    pub unsafe fn new_GenericKind(p1: in_place_t, __args: GenericKind) -> Self { Self { __value: __args } }
}

impl __alt_0_FunctionType {
    #[inline]
    pub unsafe fn ctor_FunctionType_ref(this: *mut Self, p1: in_place_t, __args: *const FunctionType) {
        FunctionType::ctor(&raw mut (*this).__value, __args);
    }

    #[inline]
    pub unsafe fn new_FunctionType(p1: in_place_t, __args: *mut FunctionType) -> Self {
        Self { __value: FunctionType::new(__args) }
    }
}

impl __alt_0_NumType {
    #[inline]
    pub unsafe fn new_NumType(p1: in_place_t, __args: NumType) -> Self { Self { __value: __args } }
}

impl __alt_1_CopyableAny {
    #[inline]
    pub unsafe fn new_CopyableAny_ref(p1: in_place_t, __args: *const CopyableAny) -> Self {
        Self { __value: CopyableAny::internal_new_CopyableAny_ref_11b81(__args) }
    }

    #[inline]
    pub unsafe fn new_CopyableAny(p1: in_place_t, __args: *mut CopyableAny) -> Self {
        Self { __value: CopyableAny::internal_new_CopyableAny_ref_1c830(__args) }
    }
}

impl __alt_1_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn new_ElementOfImplCorpusType(p1: in_place_t, __args: ElementOfImplCorpusType) -> Self {
        Self { __value: __args }
    }
}

impl __alt_1_SignalT {
    #[inline]
    pub unsafe fn new_SignalT(p1: in_place_t, __args: SignalT) -> Self { Self { __value: __args } }
}

impl __alt_1_i32 {
    #[inline]
    pub unsafe fn new_i32(p1: in_place_t, __args: i32) -> Self { Self { __value: __args } }
}

impl __alt_1_82e1 {
    #[inline]
    pub unsafe fn ctor_d6bb(this: *mut Self, p1: in_place_t, __args: *const list_ff33) {
        list_ff33::__Cr_ctor_list_ff33_ref_fee77(&raw mut (*this).__value, __args);
    }

    #[inline]
    pub unsafe fn ctor_40d0(this: *mut Self, p1: in_place_t, __args: *mut list_ff33) {
        list_ff33::__Cr_ctor_list_ff33_ref_f9551(&raw mut (*this).__value, __args);
    }
}

impl __alt_1_tuple_list_CopyableAny {
    #[inline]
    pub unsafe fn ctor_tuple_list_CopyableAny_ref(
        this: *mut Self,
        p1: in_place_t,
        __args: *const tuple_list_CopyableAny,
    ) {
        tuple_list_CopyableAny::__Cr_ctor_tuple_list_CopyableAny_ref_26b79(&raw mut (*this).__value, __args);
    }

    #[inline]
    pub unsafe fn ctor_tuple_list_CopyableAny(this: *mut Self, p1: in_place_t, __args: *mut tuple_list_CopyableAny) {
        tuple_list_CopyableAny::__Cr_ctor_tuple_list_CopyableAny_ref_748b0(&raw mut (*this).__value, __args);
    }
}

impl __alt_1_8647 {
    #[inline]
    pub unsafe fn ctor_1bfb(this: *mut Self, p1: in_place_t, __args: *const tuple_7018) {
        tuple_7018::__Cr_ctor_tuple_7018_ref_376aa(&raw mut (*this).__value, __args);
    }

    #[inline]
    pub unsafe fn ctor_3849(this: *mut Self, p1: in_place_t, __args: *mut tuple_7018) {
        tuple_7018::__Cr_ctor_tuple_7018_ref_8c52f(&raw mut (*this).__value, __args);
    }
}

impl __alt_1_67f6 {
    #[inline]
    pub unsafe fn ctor_9111(this: *mut Self, p1: in_place_t, __args: *const tuple_a178) {
        tuple_a178::__Cr_ctor_tuple_a178_ref_624ba(&raw mut (*this).__value, __args);
    }

    #[inline]
    pub unsafe fn ctor_ddfa(this: *mut Self, p1: in_place_t, __args: *mut tuple_a178) {
        tuple_a178::__Cr_ctor_tuple_a178_ref_1edab(&raw mut (*this).__value, __args);
    }
}

impl __alt_1_3b78 {
    #[inline]
    pub unsafe fn new_4735(p1: in_place_t, __args: tuple_tuple_ElementOfImplCorpusType) -> Self {
        Self { __value: __args }
    }
}

impl __alt_1_6e2a {
    #[inline]
    pub unsafe fn new_bc3e(p1: in_place_t, __args: *mut tuple_7caf) -> Self { Self { __value: *__args } }
}

impl __alt_1_vector_Edge {
    #[inline]
    pub unsafe fn __variant_detail_ctor_vector_Edge_ref_in_place_t_vector_Edge_ref_684_f8933(
        this: *mut Self,
        p1: in_place_t,
        __args: *const vector_Edge,
    ) {
        vector_Edge::ctor(&raw mut (*this).__value, __args);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_vector_Edge_ref_in_place_t_vector_Edge_ref_684_10ab0(
        this: *mut Self,
        p1: in_place_t,
        __args: *mut vector_Edge,
    ) {
        vector_Edge::ctor(&raw mut (*this).__value, __args);
    }

    #[inline]
    pub unsafe fn new_vector_Edge(p1: in_place_t, __args: *mut vector_Edge) -> Self {
        Self { __value: vector_Edge::new_vector_Edge_ref(__args) }
    }
}

impl __alt_1_u32 {
    #[inline]
    pub unsafe fn new_u32(p1: in_place_t, __args: u32) -> Self { Self { __value: __args } }
}

impl __alt_1_usize {
    #[inline]
    pub unsafe fn new(p1: in_place_t) -> Self { Self { __value: 0 } }

    #[inline]
    pub unsafe fn new_usize_ref(p1: in_place_t, __args: usize) -> Self { Self { __value: __args } }

    #[inline]
    pub unsafe fn new_usize(p1: in_place_t, __args: usize) -> Self { Self { __value: __args } }
}

impl __alt_1_Flag {
    #[inline]
    pub unsafe fn new_Flag(p1: in_place_t, __args: Flag) -> Self { Self { __value: __args } }
}

impl __alt_1_RefType {
    #[inline]
    pub unsafe fn new_RefType(p1: in_place_t, __args: *mut RefType) -> Self { Self { __value: *__args } }
}

impl __alt_1_StructType {
    #[inline]
    pub unsafe fn ctor_StructType_ref(this: *mut Self, p1: in_place_t, __args: *const StructType) {
        StructType::ctor(&raw mut (*this).__value, __args);
    }

    #[inline]
    pub unsafe fn new_StructType(p1: in_place_t, __args: *mut StructType) -> Self {
        Self { __value: StructType::new(__args) }
    }
}

impl __alt_2_f64 {
    #[inline]
    pub unsafe fn new(p1: in_place_t) -> Self { Self { __value: 0.0 } }

    #[inline]
    pub unsafe fn new_f64_ref(p1: in_place_t, __args: f64) -> Self { Self { __value: __args } }

    #[inline]
    pub unsafe fn new_f64(p1: in_place_t, __args: f64) -> Self { Self { __value: __args } }
}

impl __alt_2_CopyableAny {
    #[inline]
    pub unsafe fn new_CopyableAny_ref(p1: in_place_t, __args: *const CopyableAny) -> Self {
        Self { __value: CopyableAny::internal_new_CopyableAny_ref_11b81(__args) }
    }

    #[inline]
    pub unsafe fn new_CopyableAny(p1: in_place_t, __args: *mut CopyableAny) -> Self {
        Self { __value: CopyableAny::internal_new_CopyableAny_ref_1c830(__args) }
    }
}

impl __alt_2_list_tuple_i8 {
    #[inline]
    pub unsafe fn ctor_list_tuple_i8_ref(this: *mut Self, p1: in_place_t, __args: *const list_tuple_i8) {
        list_tuple_i8::__Cr_ctor_list_tuple_i8_ref_58866(&raw mut (*this).__value, __args);
    }

    #[inline]
    pub unsafe fn ctor_list_tuple_i8(this: *mut Self, p1: in_place_t, __args: *mut list_tuple_i8) {
        list_tuple_i8::__Cr_ctor_list_tuple_i8_ref_54be9(&raw mut (*this).__value, __args);
    }
}

impl __alt_2_97e7 {
    #[inline]
    pub unsafe fn new_e4cb(p1: in_place_t, __args: *mut tuple_cefd) -> Self { Self { __value: *__args } }
}

impl __alt_2_81b2 {
    #[inline]
    pub unsafe fn ctor_f15c(this: *mut Self, p1: in_place_t, __args: *const tuple_list_tuple_string_CopyableAny) {
        tuple_list_tuple_string_CopyableAny::__Cr_ctor_tuple_list_tuple_string_CopyableAny_ref_bbce9(
            &raw mut (*this).__value,
            __args,
        );
    }

    #[inline]
    pub unsafe fn ctor_8209(this: *mut Self, p1: in_place_t, __args: *mut tuple_list_tuple_string_CopyableAny) {
        tuple_list_tuple_string_CopyableAny::__Cr_ctor_tuple_list_tuple_string_CopyableAny_ref_6e30d(
            &raw mut (*this).__value,
            __args,
        );
    }
}

impl __alt_2_56a9 {
    #[inline]
    pub unsafe fn new_7b3b(p1: in_place_t, __args: *const tuple_07ea) -> Self { Self { __value: *__args } }

    #[inline]
    pub unsafe fn new_4062(p1: in_place_t, __args: *mut tuple_07ea) -> Self { Self { __value: *__args } }
}

impl __alt_2_vector_ASTNode {
    #[inline]
    pub unsafe fn new(p1: in_place_t) -> Self { Self { __value: vector_ASTNode::new() } }

    #[inline]
    pub unsafe fn __variant_detail_ctor_vector_ASTNode_ref_in_place_t_vector_ASTNode_ref_684_a2c5d(
        this: *mut Self,
        p1: in_place_t,
        __args: *const vector_ASTNode,
    ) {
        vector_ASTNode::ctor(&raw mut (*this).__value, __args);
    }

    #[inline]
    pub unsafe fn ctor_initializer_list_ASTNode_ref(this: *mut Self, p1: in_place_t, __args: initializer_list_ASTNode) {
        vector_ASTNode::ctor_initializer_list_ASTNode(&raw mut (*this).__value, __args);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_vector_ASTNode_ref_in_place_t_vector_ASTNode_ref_684_d4eae(
        this: *mut Self,
        p1: in_place_t,
        __args: *mut vector_ASTNode,
    ) {
        vector_ASTNode::ctor(&raw mut (*this).__value, __args);
    }

    #[inline]
    pub unsafe fn new_vector_ASTNode(p1: in_place_t, __args: *mut vector_ASTNode) -> Self {
        Self { __value: vector_ASTNode::new_vector_ASTNode_ref(__args) }
    }
}

impl __alt_2_ArrayType {
    #[inline]
    pub unsafe fn new_ArrayType_ref(p1: in_place_t, __args: *const ArrayType) -> Self { Self { __value: *__args } }

    #[inline]
    pub unsafe fn new_ArrayType(p1: in_place_t, __args: *mut ArrayType) -> Self { Self { __value: *__args } }
}

impl __alt_3_CopyableAny {
    #[inline]
    pub unsafe fn new_CopyableAny_ref(p1: in_place_t, __args: *const CopyableAny) -> Self {
        Self { __value: CopyableAny::internal_new_CopyableAny_ref_11b81(__args) }
    }

    #[inline]
    pub unsafe fn new_CopyableAny(p1: in_place_t, __args: *mut CopyableAny) -> Self {
        Self { __value: CopyableAny::internal_new_CopyableAny_ref_1c830(__args) }
    }
}

impl __alt_3_string {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_t) { string::ctor(&raw mut (*this).__value); }

    #[inline]
    pub unsafe fn ctor_string_ref(this: *mut Self, p1: in_place_t, __args: *const string) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).__value, __args);
    }

    #[inline]
    pub unsafe fn ctor_string(this: *mut Self, p1: in_place_t, __args: *mut string) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).__value, __args);
    }
}

impl __alt_3_vector_u8 {
    #[inline]
    pub unsafe fn ctor_vector_u8_ref(this: *mut Self, p1: in_place_t, __args: *const vector_u8) {
        vector_u8::ctor_vector_u8_ref(&raw mut (*this).__value, __args);
    }

    #[inline]
    pub unsafe fn new_vector_u8(p1: in_place_t, __args: *mut vector_u8) -> Self {
        Self { __value: vector_u8::new_vector_u8_ref(__args) }
    }
}

impl __alt_3_vector_u16 {
    #[inline]
    pub unsafe fn ctor_vector_u16_ref(this: *mut Self, p1: in_place_t, __args: *const __Cr_vector_u16_afb8d) {
        __Cr_vector_u16_afb8d::ctor_vector_u16_ref(&raw mut (*this).__value, __args);
    }

    #[inline]
    pub unsafe fn new_vector_u16(p1: in_place_t, __args: *mut __Cr_vector_u16_afb8d) -> Self {
        Self { __value: __Cr_vector_u16_afb8d::new_vector_u16_ref(__args) }
    }
}

impl __alt_4_vector_IRObject {
    #[inline]
    pub unsafe fn new(p1: in_place_t) -> Self { Self { __value: vector_IRObject::new() } }

    #[inline]
    pub unsafe fn ctor_vector_IRObject_ref(this: *mut Self, p1: in_place_t, __args: *const vector_IRObject) {
        vector_IRObject::ctor(&raw mut (*this).__value, __args);
    }

    #[inline]
    pub unsafe fn new_vector_IRObject(p1: in_place_t, __args: *mut vector_IRObject) -> Self {
        Self { __value: vector_IRObject::new_vector_IRObject_ref(__args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_0_i8_ElementOfImplCorpusType {
    pub __tail: __union_0_1_ElementOfImplCorpusType,
}

impl __union_0_0_i8_ElementOfImplCorpusType {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt_0_i8 { &raw const *self as *mut __alt_0_i8 }
}

impl __union_0_0_i8_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn new_1_ElementOfImplCorpusType(p1: in_place_index_t_1, __args: ElementOfImplCorpusType) -> Self {
        Self { __tail: __union_0_1_ElementOfImplCorpusType::new_ElementOfImplCorpusType(in_place_index_0, __args) }
    }

    #[inline]
    pub unsafe fn new_i8(p1: in_place_index_t_0, __args: i8) -> Self {
        let mut this = Self { __tail: rt::room!(__union_0_1_ElementOfImplCorpusType) };
        *this.__head() = __alt_0_i8::new_i8(in_place, __args);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_0_47b5 {
    pub __tail: __union_0_1_4488,
}

impl __union_0_0_47b5 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt_0_ElementOfImplCorpusType {
        &raw const *self as *mut __alt_0_ElementOfImplCorpusType
    }
}

impl __union_0_0_47b5 {
    #[inline]
    pub unsafe fn new_1_ElementOfImplCorpusType(p1: in_place_index_t_1, __args: ElementOfImplCorpusType) -> Self {
        Self { __tail: __union_0_1_4488::new_ElementOfImplCorpusType(in_place_index_0, __args) }
    }

    #[inline]
    pub unsafe fn new_2_2194(p1: in_place_index_t_2, __args: *mut tuple_cefd) -> Self {
        Self { __tail: __union_0_1_4488::new_1_f4ff(in_place_index_1, __args) }
    }

    #[inline]
    pub unsafe fn new_ElementOfImplCorpusType(p1: in_place_index_t_0, __args: ElementOfImplCorpusType) -> Self {
        let mut this = Self { __tail: rt::room!(__union_0_1_4488) };
        *this.__head() = __alt_0_ElementOfImplCorpusType::new_ElementOfImplCorpusType(in_place, __args);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_0_ElementOfImplCorpusType_i32 {
    pub __head: __alt_0_ElementOfImplCorpusType,
}

impl __union_0_0_ElementOfImplCorpusType_i32 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_1_i32 { &raw const *self as *mut __union_0_1_i32 }
}

impl __union_0_0_ElementOfImplCorpusType_i32 {
    #[inline]
    pub unsafe fn new_1_i32(p1: in_place_index_t_1, __args: i32) -> Self {
        let mut this = Self { __head: rt::room!(__alt_0_ElementOfImplCorpusType) };
        *this.__tail() = __union_0_1_i32::new_i32(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_ElementOfImplCorpusType(p1: in_place_index_t_0, __args: ElementOfImplCorpusType) -> Self {
        Self { __head: __alt_0_ElementOfImplCorpusType::new_ElementOfImplCorpusType(in_place, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_0_ElementOfImplCorpusType_u32 {
    pub __head: __alt_0_ElementOfImplCorpusType,
}

impl __union_0_0_ElementOfImplCorpusType_u32 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_1_u32 { &raw const *self as *mut __union_0_1_u32 }
}

impl __union_0_0_ElementOfImplCorpusType_u32 {
    #[inline]
    pub unsafe fn new_1_u32(p1: in_place_index_t_1, __args: u32) -> Self {
        let mut this = Self { __head: rt::room!(__alt_0_ElementOfImplCorpusType) };
        *this.__tail() = __union_0_1_u32::new_u32(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_ElementOfImplCorpusType(p1: in_place_index_t_0, __args: ElementOfImplCorpusType) -> Self {
        Self { __head: __alt_0_ElementOfImplCorpusType::new_ElementOfImplCorpusType(in_place, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_0_ExitCodeT_SignalT {
    pub __head: __alt_0_ExitCodeT,
}

impl __union_0_0_ExitCodeT_SignalT {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_1_SignalT { &raw const *self as *mut __union_0_1_SignalT }
}

impl __union_0_0_ExitCodeT_SignalT {
    #[inline]
    pub unsafe fn new_1_SignalT(p1: in_place_index_t_1, __args: SignalT) -> Self {
        let mut this = Self { __head: rt::room!(__alt_0_ExitCodeT) };
        *this.__tail() = __union_0_1_SignalT::new_SignalT(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_ExitCodeT(p1: in_place_index_t_0, __args: ExitCodeT) -> Self {
        Self { __head: __alt_0_ExitCodeT::new_ExitCodeT(in_place, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_0_151a {
    pub __tail: __union_0_1_2f91,
}

impl __union_0_0_151a {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt_0_tuple_ElementOfImplCorpusType {
        &raw const *self as *mut __alt_0_tuple_ElementOfImplCorpusType
    }
}

impl __union_0_0_151a {
    #[inline]
    pub unsafe fn new_1_d966(p1: in_place_index_t_1, __args: *mut tuple_7caf) -> Self {
        Self { __tail: __union_0_1_2f91::new_9399(in_place_index_0, __args) }
    }

    #[inline]
    pub unsafe fn new_tuple_ElementOfImplCorpusType(
        p1: in_place_index_t_0,
        __args: tuple_ElementOfImplCorpusType,
    ) -> Self {
        let mut this = Self { __tail: rt::room!(__union_0_1_2f91) };
        *this.__head() = __alt_0_tuple_ElementOfImplCorpusType::new_tuple_ElementOfImplCorpusType(in_place, __args);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_0_d626 {
    pub __head: __alt_0_3cbf,
}

impl __union_0_0_d626 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_1_69e4 { &raw const *self as *mut __union_0_1_69e4 }
}

impl __union_0_0_d626 {
    #[inline]
    pub unsafe fn new_1_1b6e(p1: in_place_index_t_1, __args: tuple_tuple_ElementOfImplCorpusType) -> Self {
        let mut this = Self { __head: rt::room!(__alt_0_3cbf) };
        *this.__tail() = __union_0_1_69e4::new_0715(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_e434(p1: in_place_index_t_0, __args: *mut tuple_8365) -> Self {
        Self { __head: __alt_0_3cbf::new_9366(in_place, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_0_Flag_Flag {
    pub __head: __alt_0_Flag,
}

impl __union_0_0_Flag_Flag {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_1_Flag { &raw const *self as *mut __union_0_1_Flag }
}

impl __union_0_0_Flag_Flag {
    #[inline]
    pub unsafe fn new_1_Flag(p1: in_place_index_t_1, __args: Flag) -> Self {
        let mut this = Self { __head: rt::room!(__alt_0_Flag) };
        *this.__tail() = __union_0_1_Flag::new_Flag(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_Flag(p1: in_place_index_t_0, __args: Flag) -> Self {
        Self { __head: __alt_0_Flag::new_Flag(in_place, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_0_GenericKind_u32 {
    pub __head: __alt_0_GenericKind,
}

impl __union_0_0_GenericKind_u32 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_1_u32 { &raw const *self as *mut __union_0_1_u32 }
}

impl __union_0_0_GenericKind_u32 {
    #[inline]
    pub unsafe fn new_1_u32(p1: in_place_index_t_1, __args: u32) -> Self {
        let mut this = Self { __head: rt::room!(__alt_0_GenericKind) };
        *this.__tail() = __union_0_1_u32::new_u32(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_GenericKind_ref(p1: in_place_index_t_0, __args: GenericKind) -> Self {
        Self { __head: __alt_0_GenericKind::new_GenericKind_ref(in_place, __args) }
    }

    #[inline]
    pub unsafe fn new_GenericKind(p1: in_place_index_t_0, __args: GenericKind) -> Self {
        Self { __head: __alt_0_GenericKind::new_GenericKind(in_place, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_0_NumType_RefType {
    pub __tail: __union_0_1_RefType,
}

impl __union_0_0_NumType_RefType {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt_0_NumType { &raw const *self as *mut __alt_0_NumType }
}

impl __union_0_0_NumType_RefType {
    #[inline]
    pub unsafe fn new_1_RefType(p1: in_place_index_t_1, __args: *mut RefType) -> Self {
        Self { __tail: __union_0_1_RefType::new_RefType(in_place_index_0, __args) }
    }

    #[inline]
    pub unsafe fn new_NumType(p1: in_place_index_t_0, __args: NumType) -> Self {
        let mut this = Self { __tail: rt::room!(__union_0_1_RefType) };
        *this.__head() = __alt_0_NumType::new_NumType(in_place, __args);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_1_4488 {
    pub __tail: __union_0_2_ff82,
}

impl __union_0_1_4488 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt_1_ElementOfImplCorpusType {
        &raw const *self as *mut __alt_1_ElementOfImplCorpusType
    }
}

impl __union_0_1_4488 {
    #[inline]
    pub unsafe fn new_1_f4ff(p1: in_place_index_t_1, __args: *mut tuple_cefd) -> Self {
        Self { __tail: __union_0_2_ff82::new_180d(in_place_index_0, __args) }
    }

    #[inline]
    pub unsafe fn new_ElementOfImplCorpusType(p1: in_place_index_t_0, __args: ElementOfImplCorpusType) -> Self {
        let mut this = Self { __tail: rt::room!(__union_0_2_ff82) };
        *this.__head() = __alt_1_ElementOfImplCorpusType::new_ElementOfImplCorpusType(in_place, __args);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_1_ElementOfImplCorpusType {
    pub __head: __alt_1_ElementOfImplCorpusType,
}

impl __union_0_1_ElementOfImplCorpusType {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_2 { &raw const *self as *mut __union_0_2 }
}

impl __union_0_1_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn new_ElementOfImplCorpusType(p1: in_place_index_t_0, __args: ElementOfImplCorpusType) -> Self {
        Self { __head: __alt_1_ElementOfImplCorpusType::new_ElementOfImplCorpusType(in_place, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_1_SignalT {
    pub __head: __alt_1_SignalT,
}

impl __union_0_1_SignalT {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_2 { &raw const *self as *mut __union_0_2 }
}

impl __union_0_1_SignalT {
    #[inline]
    pub unsafe fn new_SignalT(p1: in_place_index_t_0, __args: SignalT) -> Self {
        Self { __head: __alt_1_SignalT::new_SignalT(in_place, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_1_i32 {
    pub __head: __alt_1_i32,
}

impl __union_0_1_i32 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_2 { &raw const *self as *mut __union_0_2 }
}

impl __union_0_1_i32 {
    #[inline]
    pub unsafe fn new_i32(p1: in_place_index_t_0, __args: i32) -> Self {
        Self { __head: __alt_1_i32::new_i32(in_place, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_1_69e4 {
    pub __head: __alt_1_3b78,
}

impl __union_0_1_69e4 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_2 { &raw const *self as *mut __union_0_2 }
}

impl __union_0_1_69e4 {
    #[inline]
    pub unsafe fn new_0715(p1: in_place_index_t_0, __args: tuple_tuple_ElementOfImplCorpusType) -> Self {
        Self { __head: __alt_1_3b78::new_4735(in_place, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_1_2f91 {
    pub __head: __alt_1_6e2a,
}

impl __union_0_1_2f91 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_2 { &raw const *self as *mut __union_0_2 }
}

impl __union_0_1_2f91 {
    #[inline]
    pub unsafe fn new_9399(p1: in_place_index_t_0, __args: *mut tuple_7caf) -> Self {
        Self { __head: __alt_1_6e2a::new_bc3e(in_place, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_1_u32 {
    pub __head: __alt_1_u32,
}

impl __union_0_1_u32 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_2 { &raw const *self as *mut __union_0_2 }
}

impl __union_0_1_u32 {
    #[inline]
    pub unsafe fn new_u32(p1: in_place_index_t_0, __args: u32) -> Self {
        Self { __head: __alt_1_u32::new_u32(in_place, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_1_Flag {
    pub __head: __alt_1_Flag,
}

impl __union_0_1_Flag {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_2 { &raw const *self as *mut __union_0_2 }
}

impl __union_0_1_Flag {
    #[inline]
    pub unsafe fn new_Flag(p1: in_place_index_t_0, __args: Flag) -> Self {
        Self { __head: __alt_1_Flag::new_Flag(in_place, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_1_RefType {
    pub __head: __alt_1_RefType,
}

impl __union_0_1_RefType {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_2 { &raw const *self as *mut __union_0_2 }
}

impl __union_0_1_RefType {
    #[inline]
    pub unsafe fn new_RefType(p1: in_place_index_t_0, __args: *mut RefType) -> Self {
        Self { __head: __alt_1_RefType::new_RefType(in_place, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_2_ff82 {
    pub __head: __alt_2_97e7,
}

impl __union_0_2_ff82 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_3 { &raw const *self as *mut __union_0_3 }
}

impl __union_0_2_ff82 {
    #[inline]
    pub unsafe fn new_180d(p1: in_place_index_t_0, __args: *mut tuple_cefd) -> Self {
        Self { __head: __alt_2_97e7::new_e4cb(in_place, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_0_CopyableAny_8e33 {
    pub __head: __alt_0_CopyableAny,
}

impl __union_1_0_CopyableAny_8e33 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_1_1_CopyableAny_8b23 {
        &raw const *self as *mut __union_1_1_CopyableAny_8b23
    }
}

impl __union_1_0_CopyableAny_8e33 {
    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self {
        let mut this = Self { __head: rt::room!(__alt_0_CopyableAny) };
        *this.__dummy() = 0;
        this
    }

    #[inline]
    pub unsafe fn new_1_CopyableAny_ref(p1: in_place_index_t_1, __args: *const CopyableAny) -> Self {
        let mut this = Self { __head: rt::room!(__alt_0_CopyableAny) };
        *this.__tail() = __union_1_1_CopyableAny_8b23::new_CopyableAny_ref(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_1_CopyableAny(p1: in_place_index_t_1, __args: *mut CopyableAny) -> Self {
        let mut this = Self { __head: rt::room!(__alt_0_CopyableAny) };
        *this.__tail() = __union_1_1_CopyableAny_8b23::new_CopyableAny(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_2_CopyableAny_ref(p1: in_place_index_t_2, __args: *const CopyableAny) -> Self {
        let mut this = Self { __head: rt::room!(__alt_0_CopyableAny) };
        *this.__tail() = __union_1_1_CopyableAny_8b23::new_1_CopyableAny_ref(in_place_index_1, __args);
        this
    }

    #[inline]
    pub unsafe fn new_2_CopyableAny(p1: in_place_index_t_2, __args: *mut CopyableAny) -> Self {
        let mut this = Self { __head: rt::room!(__alt_0_CopyableAny) };
        *this.__tail() = __union_1_1_CopyableAny_8b23::new_1_CopyableAny(in_place_index_1, __args);
        this
    }

    #[inline]
    pub unsafe fn new_3_CopyableAny_ref(p1: in_place_index_t_3, __args: *const CopyableAny) -> Self {
        let mut this = Self { __head: rt::room!(__alt_0_CopyableAny) };
        *this.__tail() = __union_1_1_CopyableAny_8b23::new_2_CopyableAny_ref(in_place_index_2, __args);
        this
    }

    #[inline]
    pub unsafe fn new_3_CopyableAny(p1: in_place_index_t_3, __args: *mut CopyableAny) -> Self {
        let mut this = Self { __head: rt::room!(__alt_0_CopyableAny) };
        *this.__tail() = __union_1_1_CopyableAny_8b23::new_2_CopyableAny(in_place_index_2, __args);
        this
    }

    #[inline]
    pub unsafe fn new_CopyableAny_ref(p1: in_place_index_t_0, __args: *const CopyableAny) -> Self {
        Self { __head: __alt_0_CopyableAny::new_CopyableAny_ref(in_place, __args) }
    }

    #[inline]
    pub unsafe fn new_CopyableAny(p1: in_place_index_t_0, __args: *mut CopyableAny) -> Self {
        Self { __head: __alt_0_CopyableAny::new_CopyableAny(in_place, __args) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_0_CopyableAny_6f70 {
    pub __tail: __union_1_1_a35c,
}

impl __union_1_0_CopyableAny_6f70 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt_0_CopyableAny { &raw const *self as *mut __alt_0_CopyableAny }
}

impl __union_1_0_CopyableAny_6f70 {
    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self {
        let mut this = Self { __tail: rt::room!(__union_1_1_a35c) };
        *this.__dummy() = 0;
        this
    }

    #[inline]
    pub unsafe fn ctor_1_tuple_list_CopyableAny_ref(
        this: *mut Self,
        p1: in_place_index_t_1,
        __args: *const tuple_list_CopyableAny,
    ) {
        __union_1_1_a35c::ctor_tuple_list_CopyableAny_ref(&raw mut (*this).__tail, in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn ctor_1_tuple_list_CopyableAny(
        this: *mut Self,
        p1: in_place_index_t_1,
        __args: *mut tuple_list_CopyableAny,
    ) {
        __union_1_1_a35c::ctor_tuple_list_CopyableAny(&raw mut (*this).__tail, in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn ctor_2_ff77(
        this: *mut Self,
        p1: in_place_index_t_2,
        __args: *const tuple_list_tuple_string_CopyableAny,
    ) {
        __union_1_1_a35c::ctor_1_94c6(&raw mut (*this).__tail, in_place_index_1, __args);
    }

    #[inline]
    pub unsafe fn ctor_2_4ed5(
        this: *mut Self,
        p1: in_place_index_t_2,
        __args: *mut tuple_list_tuple_string_CopyableAny,
    ) {
        __union_1_1_a35c::ctor_1_95e4(&raw mut (*this).__tail, in_place_index_1, __args);
    }

    #[inline]
    pub unsafe fn new_CopyableAny_ref(p1: in_place_index_t_0, __args: *const CopyableAny) -> Self {
        let mut this = Self { __tail: rt::room!(__union_1_1_a35c) };
        *this.__head() = __alt_0_CopyableAny::new_CopyableAny_ref(in_place, __args);
        this
    }

    #[inline]
    pub unsafe fn new_CopyableAny(p1: in_place_index_t_0, __args: *mut CopyableAny) -> Self {
        let mut this = Self { __tail: rt::room!(__union_1_1_a35c) };
        *this.__head() = __alt_0_CopyableAny::new_CopyableAny(in_place, __args);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_0_a1c4 {
    pub __tail: __union_1_1_a5a8,
}

impl __union_1_0_a1c4 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt_0_ElementOfImplCorpusType {
        &raw const *self as *mut __alt_0_ElementOfImplCorpusType
    }
}

impl __union_1_0_a1c4 {
    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self {
        let mut this = Self { __tail: rt::room!(__union_1_1_a5a8) };
        *this.__dummy() = 0;
        this
    }

    #[inline]
    pub unsafe fn ctor_1_4442(this: *mut Self, p1: in_place_index_t_1, __args: *const list_ff33) {
        __union_1_1_a5a8::ctor_5a17(&raw mut (*this).__tail, in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn ctor_1_9ecf(this: *mut Self, p1: in_place_index_t_1, __args: *mut list_ff33) {
        __union_1_1_a5a8::ctor_739a(&raw mut (*this).__tail, in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn ctor_2_list_tuple_i8_ref(this: *mut Self, p1: in_place_index_t_2, __args: *const list_tuple_i8) {
        __union_1_1_a5a8::ctor_1_list_tuple_i8_ref(&raw mut (*this).__tail, in_place_index_1, __args);
    }

    #[inline]
    pub unsafe fn ctor_2_list_tuple_i8(this: *mut Self, p1: in_place_index_t_2, __args: *mut list_tuple_i8) {
        __union_1_1_a5a8::ctor_1_list_tuple_i8(&raw mut (*this).__tail, in_place_index_1, __args);
    }

    #[inline]
    pub unsafe fn ctor_3_vector_u8_ref(this: *mut Self, p1: in_place_index_t_3, __args: *const vector_u8) {
        __union_1_1_a5a8::ctor_2_vector_u8_ref(&raw mut (*this).__tail, in_place_index_2, __args);
    }

    #[inline]
    pub unsafe fn new_3_vector_u8(p1: in_place_index_t_3, __args: *mut vector_u8) -> Self {
        Self { __tail: __union_1_1_a5a8::new_2_vector_u8(in_place_index_2, __args) }
    }

    #[inline]
    pub unsafe fn new_ElementOfImplCorpusType_ref(p1: in_place_index_t_0, __args: ElementOfImplCorpusType) -> Self {
        let mut this = Self { __tail: rt::room!(__union_1_1_a5a8) };
        *this.__head() = __alt_0_ElementOfImplCorpusType::new_ElementOfImplCorpusType_ref(in_place, __args);
        this
    }

    #[inline]
    pub unsafe fn new_ElementOfImplCorpusType(p1: in_place_index_t_0, __args: ElementOfImplCorpusType) -> Self {
        let mut this = Self { __tail: rt::room!(__union_1_1_a5a8) };
        *this.__head() = __alt_0_ElementOfImplCorpusType::new_ElementOfImplCorpusType(in_place, __args);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_0_19a5 {
    pub __tail: __union_1_1_deed,
}

impl __union_1_0_19a5 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt_0_ElementOfImplCorpusType {
        &raw const *self as *mut __alt_0_ElementOfImplCorpusType
    }
}

impl __union_1_0_19a5 {
    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self {
        let mut this = Self { __tail: rt::room!(__union_1_1_deed) };
        *this.__dummy() = 0;
        this
    }

    #[inline]
    pub unsafe fn ctor_1_9adb(this: *mut Self, p1: in_place_index_t_1, __args: *const list_ff33) {
        __union_1_1_deed::ctor_6c3b(&raw mut (*this).__tail, in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn ctor_1_1798(this: *mut Self, p1: in_place_index_t_1, __args: *mut list_ff33) {
        __union_1_1_deed::ctor_2969(&raw mut (*this).__tail, in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn ctor_2_list_tuple_i8_ref(this: *mut Self, p1: in_place_index_t_2, __args: *const list_tuple_i8) {
        __union_1_1_deed::ctor_1_list_tuple_i8_ref(&raw mut (*this).__tail, in_place_index_1, __args);
    }

    #[inline]
    pub unsafe fn ctor_2_list_tuple_i8(this: *mut Self, p1: in_place_index_t_2, __args: *mut list_tuple_i8) {
        __union_1_1_deed::ctor_1_list_tuple_i8(&raw mut (*this).__tail, in_place_index_1, __args);
    }

    #[inline]
    pub unsafe fn ctor_3_vector_u16_ref(this: *mut Self, p1: in_place_index_t_3, __args: *const __Cr_vector_u16_afb8d) {
        __union_1_1_deed::ctor_2_vector_u16_ref(&raw mut (*this).__tail, in_place_index_2, __args);
    }

    #[inline]
    pub unsafe fn new_3_vector_u16(p1: in_place_index_t_3, __args: *mut __Cr_vector_u16_afb8d) -> Self {
        Self { __tail: __union_1_1_deed::new_2_vector_u16(in_place_index_2, __args) }
    }

    #[inline]
    pub unsafe fn new_ElementOfImplCorpusType_ref(p1: in_place_index_t_0, __args: ElementOfImplCorpusType) -> Self {
        let mut this = Self { __tail: rt::room!(__union_1_1_deed) };
        *this.__head() = __alt_0_ElementOfImplCorpusType::new_ElementOfImplCorpusType_ref(in_place, __args);
        this
    }

    #[inline]
    pub unsafe fn new_ElementOfImplCorpusType(p1: in_place_index_t_0, __args: ElementOfImplCorpusType) -> Self {
        let mut this = Self { __tail: rt::room!(__union_1_1_deed) };
        *this.__head() = __alt_0_ElementOfImplCorpusType::new_ElementOfImplCorpusType(in_place, __args);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_0_monostate_959e {
    pub __tail: __union_1_1_vector_Edge_vector_ASTNode,
}

impl __union_1_0_monostate_959e {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt_0_monostate { &raw const *self as *mut __alt_0_monostate }
}

impl __union_1_0_monostate_959e {
    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self {
        let mut this = Self { __tail: rt::room!(__union_1_1_vector_Edge_vector_ASTNode) };
        *this.__dummy() = 0;
        this
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_1_vector_Edge_ref_in_place_index_t_1_vector_Edge_ref_726_54808(
        this: *mut Self,
        p1: in_place_index_t_1,
        __args: *const vector_Edge,
    ) {
        __union_1_1_vector_Edge_vector_ASTNode::__variant_detail_ctor_vector_Edge_ref_in_place_index_t_0_vector_Edge_ref_726_94584(&raw mut (*this).__tail, in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_1_vector_Edge_ref_in_place_index_t_1_vector_Edge_ref_726_b5cb7(
        this: *mut Self,
        p1: in_place_index_t_1,
        __args: *mut vector_Edge,
    ) {
        __union_1_1_vector_Edge_vector_ASTNode::__variant_detail_ctor_vector_Edge_ref_in_place_index_t_0_vector_Edge_ref_726_f9a98(&raw mut (*this).__tail, in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn new_1_vector_Edge(p1: in_place_index_t_1, __args: *mut vector_Edge) -> Self {
        Self { __tail: __union_1_1_vector_Edge_vector_ASTNode::new_vector_Edge(in_place_index_0, __args) }
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_2_vector_ASTNode_ref_in_place_index_t_2_vector_ASTNode_ref_726_eb0db(
        this: *mut Self,
        p1: in_place_index_t_2,
        __args: *const vector_ASTNode,
    ) {
        __union_1_1_vector_Edge_vector_ASTNode::__variant_detail_ctor_1_vector_ASTNode_ref_in_place_index_t_1_vector_ASTNode_ref_726_42fcb(&raw mut (*this).__tail, in_place_index_1, __args);
    }

    #[inline]
    pub unsafe fn ctor_2_initializer_list_ASTNode_ref(
        this: *mut Self,
        p1: in_place_index_t_2,
        __args: initializer_list_ASTNode,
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
        p1: in_place_index_t_2,
        __args: *mut vector_ASTNode,
    ) {
        __union_1_1_vector_Edge_vector_ASTNode::__variant_detail_ctor_1_vector_ASTNode_ref_in_place_index_t_1_vector_ASTNode_ref_726_fb9b6(&raw mut (*this).__tail, in_place_index_1, __args);
    }

    #[inline]
    pub unsafe fn new_2_vector_ASTNode(p1: in_place_index_t_2, __args: *mut vector_ASTNode) -> Self {
        Self { __tail: __union_1_1_vector_Edge_vector_ASTNode::new_1_vector_ASTNode(in_place_index_1, __args) }
    }

    #[inline]
    pub unsafe fn new_2(p1: in_place_index_t_2) -> Self {
        Self { __tail: __union_1_1_vector_Edge_vector_ASTNode::new_1(in_place_index_1) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0) -> Self {
        let mut this = Self { __tail: rt::room!(__union_1_1_vector_Edge_vector_ASTNode) };
        *this.__head() = __alt_0_monostate::new(in_place);
        this
    }

    #[inline]
    pub unsafe fn new_monostate_ref(p1: in_place_index_t_0, __args: monostate) -> Self {
        let mut this = Self { __tail: rt::room!(__union_1_1_vector_Edge_vector_ASTNode) };
        *this.__head() = __alt_0_monostate::new_monostate_ref(in_place, __args);
        this
    }

    #[inline]
    pub unsafe fn new_monostate(p1: in_place_index_t_0, __args: monostate) -> Self {
        let mut this = Self { __tail: rt::room!(__union_1_1_vector_Edge_vector_ASTNode) };
        *this.__head() = __alt_0_monostate::new_monostate(in_place, __args);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_0_monostate_3ca4 {
    pub __tail: __union_1_1_usize_f64_07af,
}

impl __union_1_0_monostate_3ca4 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt_0_monostate { &raw const *self as *mut __alt_0_monostate }
}

impl __union_1_0_monostate_3ca4 {
    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self {
        let mut this = Self { __tail: rt::room!(__union_1_1_usize_f64_07af) };
        *this.__dummy() = 0;
        this
    }

    #[inline]
    pub unsafe fn new_1_usize_ref(p1: in_place_index_t_1, __args: usize) -> Self {
        Self { __tail: __union_1_1_usize_f64_07af::new_usize_ref(in_place_index_0, __args) }
    }

    #[inline]
    pub unsafe fn new_1_usize(p1: in_place_index_t_1, __args: usize) -> Self {
        Self { __tail: __union_1_1_usize_f64_07af::new_usize(in_place_index_0, __args) }
    }

    #[inline]
    pub unsafe fn new_1(p1: in_place_index_t_1) -> Self {
        Self { __tail: __union_1_1_usize_f64_07af::new(in_place_index_0) }
    }

    #[inline]
    pub unsafe fn new_2_f64_ref(p1: in_place_index_t_2, __args: f64) -> Self {
        Self { __tail: __union_1_1_usize_f64_07af::new_1_f64_ref(in_place_index_1, __args) }
    }

    #[inline]
    pub unsafe fn new_2_f64(p1: in_place_index_t_2, __args: f64) -> Self {
        Self { __tail: __union_1_1_usize_f64_07af::new_1_f64(in_place_index_1, __args) }
    }

    #[inline]
    pub unsafe fn new_2(p1: in_place_index_t_2) -> Self {
        Self { __tail: __union_1_1_usize_f64_07af::new_1(in_place_index_1) }
    }

    #[inline]
    pub unsafe fn ctor_3_string_ref(this: *mut Self, p1: in_place_index_t_3, __args: *const string) {
        __union_1_1_usize_f64_07af::ctor_2_string_ref(&raw mut (*this).__tail, in_place_index_2, __args);
    }

    #[inline]
    pub unsafe fn ctor_3_string(this: *mut Self, p1: in_place_index_t_3, __args: *mut string) {
        __union_1_1_usize_f64_07af::ctor_2_string(&raw mut (*this).__tail, in_place_index_2, __args);
    }

    #[inline]
    pub unsafe fn ctor_3(this: *mut Self, p1: in_place_index_t_3) {
        __union_1_1_usize_f64_07af::ctor_2(&raw mut (*this).__tail, in_place_index_2);
    }

    #[inline]
    pub unsafe fn ctor_4_vector_IRObject_ref(this: *mut Self, p1: in_place_index_t_4, __args: *const vector_IRObject) {
        __union_1_1_usize_f64_07af::ctor_3_vector_IRObject_ref(&raw mut (*this).__tail, in_place_index_3, __args);
    }

    #[inline]
    pub unsafe fn new_4_vector_IRObject(p1: in_place_index_t_4, __args: *mut vector_IRObject) -> Self {
        Self { __tail: __union_1_1_usize_f64_07af::new_3_vector_IRObject(in_place_index_3, __args) }
    }

    #[inline]
    pub unsafe fn new_4(p1: in_place_index_t_4) -> Self {
        Self { __tail: __union_1_1_usize_f64_07af::new_3(in_place_index_3) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0) -> Self {
        let mut this = Self { __tail: rt::room!(__union_1_1_usize_f64_07af) };
        *this.__head() = __alt_0_monostate::new(in_place);
        this
    }

    #[inline]
    pub unsafe fn new_monostate_ref(p1: in_place_index_t_0, __args: monostate) -> Self {
        let mut this = Self { __tail: rt::room!(__union_1_1_usize_f64_07af) };
        *this.__head() = __alt_0_monostate::new_monostate_ref(in_place, __args);
        this
    }

    #[inline]
    pub unsafe fn new_monostate(p1: in_place_index_t_0, __args: monostate) -> Self {
        let mut this = Self { __tail: rt::room!(__union_1_1_usize_f64_07af) };
        *this.__head() = __alt_0_monostate::new_monostate(in_place, __args);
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
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt_0_1c6f { &raw const *self as *mut __alt_0_1c6f }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_1_1_176d { &raw const *self as *mut __union_1_1_176d }
}

impl __union_1_0_88a5 {
    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self {
        let mut this = Self { bytes: [0; 9] };
        *this.__dummy() = 0;
        this
    }

    #[inline]
    pub unsafe fn ctor_1_f544(this: *mut Self, p1: in_place_index_t_1, __args: *const tuple_a178) {
        __union_1_1_176d::ctor_fc89((*this).__tail(), in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn ctor_1_e211(this: *mut Self, p1: in_place_index_t_1, __args: *mut tuple_a178) {
        __union_1_1_176d::ctor_df2d((*this).__tail(), in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn new_2_3718(p1: in_place_index_t_2, __args: *const tuple_07ea) -> Self {
        let mut this = Self { bytes: [0; 9] };
        *this.__tail() = __union_1_1_176d::new_1_cf32(in_place_index_1, __args);
        this
    }

    #[inline]
    pub unsafe fn new_2_75f6(p1: in_place_index_t_2, __args: *mut tuple_07ea) -> Self {
        let mut this = Self { bytes: [0; 9] };
        *this.__tail() = __union_1_1_176d::new_1_771a(in_place_index_1, __args);
        this
    }

    #[inline]
    pub unsafe fn ctor_812e(this: *mut Self, p1: in_place_index_t_0, __args: *const tuple_4b37) {
        __alt_0_1c6f::ctor_4ecc((*this).__head(), in_place, __args);
    }

    #[inline]
    pub unsafe fn ctor_e577(this: *mut Self, p1: in_place_index_t_0, __args: *mut tuple_4b37) {
        __alt_0_1c6f::ctor_4c7c((*this).__head(), in_place, __args);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_0_48b1 {
    pub __head: __alt_0_9e94,
}

impl __union_1_0_48b1 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_1_1_1539 { &raw const *self as *mut __union_1_1_1539 }
}

impl __union_1_0_48b1 {
    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self {
        let mut this = Self { __head: rt::room!(__alt_0_9e94) };
        *this.__dummy() = 0;
        this
    }

    #[inline]
    pub unsafe fn ctor_1_62e8(this: *mut Self, p1: in_place_index_t_1, __args: *const tuple_7018) {
        __union_1_1_1539::ctor_5d32((*this).__tail(), in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn ctor_1_0878(this: *mut Self, p1: in_place_index_t_1, __args: *mut tuple_7018) {
        __union_1_1_1539::ctor_74a7((*this).__tail(), in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn ctor_d5b5(this: *mut Self, p1: in_place_index_t_0, __args: *const tuple_7018) {
        __alt_0_9e94::ctor_6b2d(&raw mut (*this).__head, in_place, __args);
    }

    #[inline]
    pub unsafe fn ctor_4a4f(this: *mut Self, p1: in_place_index_t_0, __args: *mut tuple_7018) {
        __alt_0_9e94::ctor_095f(&raw mut (*this).__head, in_place, __args);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_0_FunctionType_3b3d {
    pub __head: __alt_0_FunctionType,
}

impl __union_1_0_FunctionType_3b3d {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_1_1_StructType_ArrayType {
        &raw const *self as *mut __union_1_1_StructType_ArrayType
    }
}

impl __union_1_0_FunctionType_3b3d {
    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self {
        let mut this = Self { __head: rt::room!(__alt_0_FunctionType) };
        *this.__dummy() = 0;
        this
    }

    #[inline]
    pub unsafe fn ctor_1_StructType_ref(this: *mut Self, p1: in_place_index_t_1, __args: *const StructType) {
        __union_1_1_StructType_ArrayType::ctor_StructType_ref((*this).__tail(), in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn new_1_StructType(p1: in_place_index_t_1, __args: *mut StructType) -> Self {
        let mut this = Self { __head: rt::room!(__alt_0_FunctionType) };
        *this.__tail() = __union_1_1_StructType_ArrayType::new_StructType(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_2_ArrayType_ref(p1: in_place_index_t_2, __args: *const ArrayType) -> Self {
        let mut this = Self { __head: rt::room!(__alt_0_FunctionType) };
        *this.__tail() = __union_1_1_StructType_ArrayType::new_1_ArrayType_ref(in_place_index_1, __args);
        this
    }

    #[inline]
    pub unsafe fn new_2_ArrayType(p1: in_place_index_t_2, __args: *mut ArrayType) -> Self {
        let mut this = Self { __head: rt::room!(__alt_0_FunctionType) };
        *this.__tail() = __union_1_1_StructType_ArrayType::new_1_ArrayType(in_place_index_1, __args);
        this
    }

    #[inline]
    pub unsafe fn ctor_FunctionType_ref(this: *mut Self, p1: in_place_index_t_0, __args: *const FunctionType) {
        __alt_0_FunctionType::ctor_FunctionType_ref(&raw mut (*this).__head, in_place, __args);
    }

    #[inline]
    pub unsafe fn new_FunctionType(p1: in_place_index_t_0, __args: *mut FunctionType) -> Self {
        Self { __head: __alt_0_FunctionType::new_FunctionType(in_place, __args) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_1_CopyableAny_8b23 {
    pub __head: __alt_1_CopyableAny,
}

impl __union_1_1_CopyableAny_8b23 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_1_2_CopyableAny_CopyableAny {
        &raw const *self as *mut __union_1_2_CopyableAny_CopyableAny
    }
}

impl __union_1_1_CopyableAny_8b23 {
    #[inline]
    pub unsafe fn new_1_CopyableAny_ref(p1: in_place_index_t_1, __args: *const CopyableAny) -> Self {
        let mut this = Self { __head: rt::room!(__alt_1_CopyableAny) };
        *this.__tail() = __union_1_2_CopyableAny_CopyableAny::new_CopyableAny_ref(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_1_CopyableAny(p1: in_place_index_t_1, __args: *mut CopyableAny) -> Self {
        let mut this = Self { __head: rt::room!(__alt_1_CopyableAny) };
        *this.__tail() = __union_1_2_CopyableAny_CopyableAny::new_CopyableAny(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_2_CopyableAny_ref(p1: in_place_index_t_2, __args: *const CopyableAny) -> Self {
        let mut this = Self { __head: rt::room!(__alt_1_CopyableAny) };
        *this.__tail() = __union_1_2_CopyableAny_CopyableAny::new_1_CopyableAny_ref(in_place_index_1, __args);
        this
    }

    #[inline]
    pub unsafe fn new_2_CopyableAny(p1: in_place_index_t_2, __args: *mut CopyableAny) -> Self {
        let mut this = Self { __head: rt::room!(__alt_1_CopyableAny) };
        *this.__tail() = __union_1_2_CopyableAny_CopyableAny::new_1_CopyableAny(in_place_index_1, __args);
        this
    }

    #[inline]
    pub unsafe fn new_CopyableAny_ref(p1: in_place_index_t_0, __args: *const CopyableAny) -> Self {
        Self { __head: __alt_1_CopyableAny::new_CopyableAny_ref(in_place, __args) }
    }

    #[inline]
    pub unsafe fn new_CopyableAny(p1: in_place_index_t_0, __args: *mut CopyableAny) -> Self {
        Self { __head: __alt_1_CopyableAny::new_CopyableAny(in_place, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_1_a5a8 {
    pub __head: __alt_1_82e1,
}

impl __union_1_1_a5a8 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_1_2_list_tuple_i8_vector_u8 {
        &raw const *self as *mut __union_1_2_list_tuple_i8_vector_u8
    }
}

impl __union_1_1_a5a8 {
    #[inline]
    pub unsafe fn ctor_1_list_tuple_i8_ref(this: *mut Self, p1: in_place_index_t_1, __args: *const list_tuple_i8) {
        __union_1_2_list_tuple_i8_vector_u8::ctor_list_tuple_i8_ref((*this).__tail(), in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn ctor_1_list_tuple_i8(this: *mut Self, p1: in_place_index_t_1, __args: *mut list_tuple_i8) {
        __union_1_2_list_tuple_i8_vector_u8::ctor_list_tuple_i8((*this).__tail(), in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn ctor_2_vector_u8_ref(this: *mut Self, p1: in_place_index_t_2, __args: *const vector_u8) {
        __union_1_2_list_tuple_i8_vector_u8::ctor_1_vector_u8_ref((*this).__tail(), in_place_index_1, __args);
    }

    #[inline]
    pub unsafe fn new_2_vector_u8(p1: in_place_index_t_2, __args: *mut vector_u8) -> Self {
        let mut this = Self { __head: rt::room!(__alt_1_82e1) };
        *this.__tail() = __union_1_2_list_tuple_i8_vector_u8::new_1_vector_u8(in_place_index_1, __args);
        this
    }

    #[inline]
    pub unsafe fn ctor_5a17(this: *mut Self, p1: in_place_index_t_0, __args: *const list_ff33) {
        __alt_1_82e1::ctor_d6bb(&raw mut (*this).__head, in_place, __args);
    }

    #[inline]
    pub unsafe fn ctor_739a(this: *mut Self, p1: in_place_index_t_0, __args: *mut list_ff33) {
        __alt_1_82e1::ctor_40d0(&raw mut (*this).__head, in_place, __args);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_1_deed {
    pub __head: __alt_1_82e1,
}

impl __union_1_1_deed {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_1_2_list_tuple_i8_vector_u16 {
        &raw const *self as *mut __union_1_2_list_tuple_i8_vector_u16
    }
}

impl __union_1_1_deed {
    #[inline]
    pub unsafe fn ctor_1_list_tuple_i8_ref(this: *mut Self, p1: in_place_index_t_1, __args: *const list_tuple_i8) {
        __union_1_2_list_tuple_i8_vector_u16::ctor_list_tuple_i8_ref((*this).__tail(), in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn ctor_1_list_tuple_i8(this: *mut Self, p1: in_place_index_t_1, __args: *mut list_tuple_i8) {
        __union_1_2_list_tuple_i8_vector_u16::ctor_list_tuple_i8((*this).__tail(), in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn ctor_2_vector_u16_ref(this: *mut Self, p1: in_place_index_t_2, __args: *const __Cr_vector_u16_afb8d) {
        __union_1_2_list_tuple_i8_vector_u16::ctor_1_vector_u16_ref((*this).__tail(), in_place_index_1, __args);
    }

    #[inline]
    pub unsafe fn new_2_vector_u16(p1: in_place_index_t_2, __args: *mut __Cr_vector_u16_afb8d) -> Self {
        let mut this = Self { __head: rt::room!(__alt_1_82e1) };
        *this.__tail() = __union_1_2_list_tuple_i8_vector_u16::new_1_vector_u16(in_place_index_1, __args);
        this
    }

    #[inline]
    pub unsafe fn ctor_6c3b(this: *mut Self, p1: in_place_index_t_0, __args: *const list_ff33) {
        __alt_1_82e1::ctor_d6bb(&raw mut (*this).__head, in_place, __args);
    }

    #[inline]
    pub unsafe fn ctor_2969(this: *mut Self, p1: in_place_index_t_0, __args: *mut list_ff33) {
        __alt_1_82e1::ctor_40d0(&raw mut (*this).__head, in_place, __args);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_1_a35c {
    pub __head: __alt_1_tuple_list_CopyableAny,
}

impl __union_1_1_a35c {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_1_2_0fdc { &raw const *self as *mut __union_1_2_0fdc }
}

impl __union_1_1_a35c {
    #[inline]
    pub unsafe fn ctor_1_94c6(
        this: *mut Self,
        p1: in_place_index_t_1,
        __args: *const tuple_list_tuple_string_CopyableAny,
    ) {
        __union_1_2_0fdc::ctor_91be((*this).__tail(), in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn ctor_1_95e4(
        this: *mut Self,
        p1: in_place_index_t_1,
        __args: *mut tuple_list_tuple_string_CopyableAny,
    ) {
        __union_1_2_0fdc::ctor_ffa7((*this).__tail(), in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn ctor_tuple_list_CopyableAny_ref(
        this: *mut Self,
        p1: in_place_index_t_0,
        __args: *const tuple_list_CopyableAny,
    ) {
        __alt_1_tuple_list_CopyableAny::ctor_tuple_list_CopyableAny_ref(&raw mut (*this).__head, in_place, __args);
    }

    #[inline]
    pub unsafe fn ctor_tuple_list_CopyableAny(
        this: *mut Self,
        p1: in_place_index_t_0,
        __args: *mut tuple_list_CopyableAny,
    ) {
        __alt_1_tuple_list_CopyableAny::ctor_tuple_list_CopyableAny(&raw mut (*this).__head, in_place, __args);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_1_1539 {
    pub __head: __alt_1_8647,
}

impl __union_1_1_1539 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_1_2 { &raw const *self as *mut __union_1_2 }
}

impl __union_1_1_1539 {
    #[inline]
    pub unsafe fn ctor_5d32(this: *mut Self, p1: in_place_index_t_0, __args: *const tuple_7018) {
        __alt_1_8647::ctor_1bfb(&raw mut (*this).__head, in_place, __args);
    }

    #[inline]
    pub unsafe fn ctor_74a7(this: *mut Self, p1: in_place_index_t_0, __args: *mut tuple_7018) {
        __alt_1_8647::ctor_3849(&raw mut (*this).__head, in_place, __args);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_1_176d {
    pub __tail: __union_1_2_fcb4,
}

impl __union_1_1_176d {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt_1_67f6 { &raw const *self as *mut __alt_1_67f6 }
}

impl __union_1_1_176d {
    #[inline]
    pub unsafe fn new_1_cf32(p1: in_place_index_t_1, __args: *const tuple_07ea) -> Self {
        Self { __tail: __union_1_2_fcb4::new_b97f(in_place_index_0, __args) }
    }

    #[inline]
    pub unsafe fn new_1_771a(p1: in_place_index_t_1, __args: *mut tuple_07ea) -> Self {
        Self { __tail: __union_1_2_fcb4::new_7826(in_place_index_0, __args) }
    }

    #[inline]
    pub unsafe fn ctor_fc89(this: *mut Self, p1: in_place_index_t_0, __args: *const tuple_a178) {
        __alt_1_67f6::ctor_9111((*this).__head(), in_place, __args);
    }

    #[inline]
    pub unsafe fn ctor_df2d(this: *mut Self, p1: in_place_index_t_0, __args: *mut tuple_a178) {
        __alt_1_67f6::ctor_ddfa((*this).__head(), in_place, __args);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_1_vector_Edge_vector_ASTNode {
    pub __head: __alt_1_vector_Edge,
}

impl __union_1_1_vector_Edge_vector_ASTNode {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_1_2_vector_ASTNode {
        &raw const *self as *mut __union_1_2_vector_ASTNode
    }
}

impl __union_1_1_vector_Edge_vector_ASTNode {
    #[inline]
    pub unsafe fn __variant_detail_ctor_1_vector_ASTNode_ref_in_place_index_t_1_vector_ASTNode_ref_726_42fcb(
        this: *mut Self,
        p1: in_place_index_t_1,
        __args: *const vector_ASTNode,
    ) {
        __union_1_2_vector_ASTNode::__variant_detail_ctor_vector_ASTNode_ref_in_place_index_t_0_vector_ASTNode_ref_726_f11ce((*this).__tail(), in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn ctor_1_initializer_list_ASTNode_ref(
        this: *mut Self,
        p1: in_place_index_t_1,
        __args: initializer_list_ASTNode,
    ) {
        __union_1_2_vector_ASTNode::ctor_initializer_list_ASTNode_ref((*this).__tail(), in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_1_vector_ASTNode_ref_in_place_index_t_1_vector_ASTNode_ref_726_fb9b6(
        this: *mut Self,
        p1: in_place_index_t_1,
        __args: *mut vector_ASTNode,
    ) {
        __union_1_2_vector_ASTNode::__variant_detail_ctor_vector_ASTNode_ref_in_place_index_t_0_vector_ASTNode_ref_726_41b27((*this).__tail(), in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn new_1_vector_ASTNode(p1: in_place_index_t_1, __args: *mut vector_ASTNode) -> Self {
        let mut this = Self { __head: rt::room!(__alt_1_vector_Edge) };
        *this.__tail() = __union_1_2_vector_ASTNode::new_vector_ASTNode(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_1(p1: in_place_index_t_1) -> Self {
        let mut this = Self { __head: rt::room!(__alt_1_vector_Edge) };
        *this.__tail() = __union_1_2_vector_ASTNode::new(in_place_index_0);
        this
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_vector_Edge_ref_in_place_index_t_0_vector_Edge_ref_726_94584(
        this: *mut Self,
        p1: in_place_index_t_0,
        __args: *const vector_Edge,
    ) {
        __alt_1_vector_Edge::__variant_detail_ctor_vector_Edge_ref_in_place_t_vector_Edge_ref_684_f8933(
            &raw mut (*this).__head,
            in_place,
            __args,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_vector_Edge_ref_in_place_index_t_0_vector_Edge_ref_726_f9a98(
        this: *mut Self,
        p1: in_place_index_t_0,
        __args: *mut vector_Edge,
    ) {
        __alt_1_vector_Edge::__variant_detail_ctor_vector_Edge_ref_in_place_t_vector_Edge_ref_684_10ab0(
            &raw mut (*this).__head,
            in_place,
            __args,
        );
    }

    #[inline]
    pub unsafe fn new_vector_Edge(p1: in_place_index_t_0, __args: *mut vector_Edge) -> Self {
        Self { __head: __alt_1_vector_Edge::new_vector_Edge(in_place, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_1_usize_f64_07af {
    pub __tail: __union_1_2_f64_string_vector_IRObject,
}

impl __union_1_1_usize_f64_07af {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt_1_usize { &raw const *self as *mut __alt_1_usize }
}

impl __union_1_1_usize_f64_07af {
    #[inline]
    pub unsafe fn new_1_f64_ref(p1: in_place_index_t_1, __args: f64) -> Self {
        Self { __tail: __union_1_2_f64_string_vector_IRObject::new_f64_ref(in_place_index_0, __args) }
    }

    #[inline]
    pub unsafe fn new_1_f64(p1: in_place_index_t_1, __args: f64) -> Self {
        Self { __tail: __union_1_2_f64_string_vector_IRObject::new_f64(in_place_index_0, __args) }
    }

    #[inline]
    pub unsafe fn new_1(p1: in_place_index_t_1) -> Self {
        Self { __tail: __union_1_2_f64_string_vector_IRObject::new(in_place_index_0) }
    }

    #[inline]
    pub unsafe fn ctor_2_string_ref(this: *mut Self, p1: in_place_index_t_2, __args: *const string) {
        __union_1_2_f64_string_vector_IRObject::ctor_1_string_ref(&raw mut (*this).__tail, in_place_index_1, __args);
    }

    #[inline]
    pub unsafe fn ctor_2_string(this: *mut Self, p1: in_place_index_t_2, __args: *mut string) {
        __union_1_2_f64_string_vector_IRObject::ctor_1_string(&raw mut (*this).__tail, in_place_index_1, __args);
    }

    #[inline]
    pub unsafe fn ctor_2(this: *mut Self, p1: in_place_index_t_2) {
        __union_1_2_f64_string_vector_IRObject::ctor_1(&raw mut (*this).__tail, in_place_index_1);
    }

    #[inline]
    pub unsafe fn ctor_3_vector_IRObject_ref(this: *mut Self, p1: in_place_index_t_3, __args: *const vector_IRObject) {
        __union_1_2_f64_string_vector_IRObject::ctor_2_vector_IRObject_ref(
            &raw mut (*this).__tail,
            in_place_index_2,
            __args,
        );
    }

    #[inline]
    pub unsafe fn new_3_vector_IRObject(p1: in_place_index_t_3, __args: *mut vector_IRObject) -> Self {
        Self { __tail: __union_1_2_f64_string_vector_IRObject::new_2_vector_IRObject(in_place_index_2, __args) }
    }

    #[inline]
    pub unsafe fn new_3(p1: in_place_index_t_3) -> Self {
        Self { __tail: __union_1_2_f64_string_vector_IRObject::new_2(in_place_index_2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0) -> Self {
        let mut this = Self { __tail: rt::room!(__union_1_2_f64_string_vector_IRObject) };
        *this.__head() = __alt_1_usize::new(in_place);
        this
    }

    #[inline]
    pub unsafe fn new_usize_ref(p1: in_place_index_t_0, __args: usize) -> Self {
        let mut this = Self { __tail: rt::room!(__union_1_2_f64_string_vector_IRObject) };
        *this.__head() = __alt_1_usize::new_usize_ref(in_place, __args);
        this
    }

    #[inline]
    pub unsafe fn new_usize(p1: in_place_index_t_0, __args: usize) -> Self {
        let mut this = Self { __tail: rt::room!(__union_1_2_f64_string_vector_IRObject) };
        *this.__head() = __alt_1_usize::new_usize(in_place, __args);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_1_StructType_ArrayType {
    pub bytes: [u64; 4],
}

impl __union_1_1_StructType_ArrayType {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt_1_StructType { &raw const *self as *mut __alt_1_StructType }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_1_2_ArrayType { &raw const *self as *mut __union_1_2_ArrayType }
}

impl __union_1_1_StructType_ArrayType {
    #[inline]
    pub unsafe fn new_1_ArrayType_ref(p1: in_place_index_t_1, __args: *const ArrayType) -> Self {
        let mut this = Self { bytes: [0; 4] };
        *this.__tail() = __union_1_2_ArrayType::new_ArrayType_ref(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_1_ArrayType(p1: in_place_index_t_1, __args: *mut ArrayType) -> Self {
        let mut this = Self { bytes: [0; 4] };
        *this.__tail() = __union_1_2_ArrayType::new_ArrayType(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn ctor_StructType_ref(this: *mut Self, p1: in_place_index_t_0, __args: *const StructType) {
        __alt_1_StructType::ctor_StructType_ref((*this).__head(), in_place, __args);
    }

    #[inline]
    pub unsafe fn new_StructType(p1: in_place_index_t_0, __args: *mut StructType) -> Self {
        let mut this = Self { bytes: [0; 4] };
        *this.__head() = __alt_1_StructType::new_StructType(in_place, __args);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_2_f64_string_vector_IRObject {
    pub __tail: __union_1_3_string_vector_IRObject,
}

impl __union_1_2_f64_string_vector_IRObject {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt_2_f64 { &raw const *self as *mut __alt_2_f64 }
}

impl __union_1_2_f64_string_vector_IRObject {
    #[inline]
    pub unsafe fn ctor_1_string_ref(this: *mut Self, p1: in_place_index_t_1, __args: *const string) {
        __union_1_3_string_vector_IRObject::ctor_string_ref(&raw mut (*this).__tail, in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn ctor_1_string(this: *mut Self, p1: in_place_index_t_1, __args: *mut string) {
        __union_1_3_string_vector_IRObject::ctor_string(&raw mut (*this).__tail, in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn ctor_1(this: *mut Self, p1: in_place_index_t_1) {
        __union_1_3_string_vector_IRObject::ctor(&raw mut (*this).__tail, in_place_index_0);
    }

    #[inline]
    pub unsafe fn ctor_2_vector_IRObject_ref(this: *mut Self, p1: in_place_index_t_2, __args: *const vector_IRObject) {
        __union_1_3_string_vector_IRObject::ctor_1_vector_IRObject_ref(
            &raw mut (*this).__tail,
            in_place_index_1,
            __args,
        );
    }

    #[inline]
    pub unsafe fn new_2_vector_IRObject(p1: in_place_index_t_2, __args: *mut vector_IRObject) -> Self {
        Self { __tail: __union_1_3_string_vector_IRObject::new_1_vector_IRObject(in_place_index_1, __args) }
    }

    #[inline]
    pub unsafe fn new_2(p1: in_place_index_t_2) -> Self {
        Self { __tail: __union_1_3_string_vector_IRObject::new_1(in_place_index_1) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0) -> Self {
        let mut this = Self { __tail: rt::room!(__union_1_3_string_vector_IRObject) };
        *this.__head() = __alt_2_f64::new(in_place);
        this
    }

    #[inline]
    pub unsafe fn new_f64_ref(p1: in_place_index_t_0, __args: f64) -> Self {
        let mut this = Self { __tail: rt::room!(__union_1_3_string_vector_IRObject) };
        *this.__head() = __alt_2_f64::new_f64_ref(in_place, __args);
        this
    }

    #[inline]
    pub unsafe fn new_f64(p1: in_place_index_t_0, __args: f64) -> Self {
        let mut this = Self { __tail: rt::room!(__union_1_3_string_vector_IRObject) };
        *this.__head() = __alt_2_f64::new_f64(in_place, __args);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_2_CopyableAny_CopyableAny {
    pub __head: __alt_2_CopyableAny,
}

impl __union_1_2_CopyableAny_CopyableAny {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_1_3_CopyableAny { &raw const *self as *mut __union_1_3_CopyableAny }
}

impl __union_1_2_CopyableAny_CopyableAny {
    #[inline]
    pub unsafe fn new_1_CopyableAny_ref(p1: in_place_index_t_1, __args: *const CopyableAny) -> Self {
        let mut this = Self { __head: rt::room!(__alt_2_CopyableAny) };
        *this.__tail() = __union_1_3_CopyableAny::new_CopyableAny_ref(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_1_CopyableAny(p1: in_place_index_t_1, __args: *mut CopyableAny) -> Self {
        let mut this = Self { __head: rt::room!(__alt_2_CopyableAny) };
        *this.__tail() = __union_1_3_CopyableAny::new_CopyableAny(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_CopyableAny_ref(p1: in_place_index_t_0, __args: *const CopyableAny) -> Self {
        Self { __head: __alt_2_CopyableAny::new_CopyableAny_ref(in_place, __args) }
    }

    #[inline]
    pub unsafe fn new_CopyableAny(p1: in_place_index_t_0, __args: *mut CopyableAny) -> Self {
        Self { __head: __alt_2_CopyableAny::new_CopyableAny(in_place, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_2_list_tuple_i8_vector_u8 {
    pub __head: __alt_2_list_tuple_i8,
}

impl __union_1_2_list_tuple_i8_vector_u8 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_1_3_vector_u8 { &raw const *self as *mut __union_1_3_vector_u8 }
}

impl __union_1_2_list_tuple_i8_vector_u8 {
    #[inline]
    pub unsafe fn ctor_1_vector_u8_ref(this: *mut Self, p1: in_place_index_t_1, __args: *const vector_u8) {
        __union_1_3_vector_u8::ctor_vector_u8_ref((*this).__tail(), in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn new_1_vector_u8(p1: in_place_index_t_1, __args: *mut vector_u8) -> Self {
        let mut this = Self { __head: rt::room!(__alt_2_list_tuple_i8) };
        *this.__tail() = __union_1_3_vector_u8::new_vector_u8(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn ctor_list_tuple_i8_ref(this: *mut Self, p1: in_place_index_t_0, __args: *const list_tuple_i8) {
        __alt_2_list_tuple_i8::ctor_list_tuple_i8_ref(&raw mut (*this).__head, in_place, __args);
    }

    #[inline]
    pub unsafe fn ctor_list_tuple_i8(this: *mut Self, p1: in_place_index_t_0, __args: *mut list_tuple_i8) {
        __alt_2_list_tuple_i8::ctor_list_tuple_i8(&raw mut (*this).__head, in_place, __args);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_2_list_tuple_i8_vector_u16 {
    pub __head: __alt_2_list_tuple_i8,
}

impl __union_1_2_list_tuple_i8_vector_u16 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_1_3_vector_u16 { &raw const *self as *mut __union_1_3_vector_u16 }
}

impl __union_1_2_list_tuple_i8_vector_u16 {
    #[inline]
    pub unsafe fn ctor_1_vector_u16_ref(this: *mut Self, p1: in_place_index_t_1, __args: *const __Cr_vector_u16_afb8d) {
        __union_1_3_vector_u16::ctor_vector_u16_ref((*this).__tail(), in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn new_1_vector_u16(p1: in_place_index_t_1, __args: *mut __Cr_vector_u16_afb8d) -> Self {
        let mut this = Self { __head: rt::room!(__alt_2_list_tuple_i8) };
        *this.__tail() = __union_1_3_vector_u16::new_vector_u16(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn ctor_list_tuple_i8_ref(this: *mut Self, p1: in_place_index_t_0, __args: *const list_tuple_i8) {
        __alt_2_list_tuple_i8::ctor_list_tuple_i8_ref(&raw mut (*this).__head, in_place, __args);
    }

    #[inline]
    pub unsafe fn ctor_list_tuple_i8(this: *mut Self, p1: in_place_index_t_0, __args: *mut list_tuple_i8) {
        __alt_2_list_tuple_i8::ctor_list_tuple_i8(&raw mut (*this).__head, in_place, __args);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_2_0fdc {
    pub __head: __alt_2_81b2,
}

impl __union_1_2_0fdc {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_1_3 { &raw const *self as *mut __union_1_3 }
}

impl __union_1_2_0fdc {
    #[inline]
    pub unsafe fn ctor_91be(
        this: *mut Self,
        p1: in_place_index_t_0,
        __args: *const tuple_list_tuple_string_CopyableAny,
    ) {
        __alt_2_81b2::ctor_f15c(&raw mut (*this).__head, in_place, __args);
    }

    #[inline]
    pub unsafe fn ctor_ffa7(this: *mut Self, p1: in_place_index_t_0, __args: *mut tuple_list_tuple_string_CopyableAny) {
        __alt_2_81b2::ctor_8209(&raw mut (*this).__head, in_place, __args);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_2_fcb4 {
    pub __head: __alt_2_56a9,
}

impl __union_1_2_fcb4 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_1_3 { &raw const *self as *mut __union_1_3 }
}

impl __union_1_2_fcb4 {
    #[inline]
    pub unsafe fn new_b97f(p1: in_place_index_t_0, __args: *const tuple_07ea) -> Self {
        Self { __head: __alt_2_56a9::new_7b3b(in_place, __args) }
    }

    #[inline]
    pub unsafe fn new_7826(p1: in_place_index_t_0, __args: *mut tuple_07ea) -> Self {
        Self { __head: __alt_2_56a9::new_4062(in_place, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_2_vector_ASTNode {
    pub __head: __alt_2_vector_ASTNode,
}

impl __union_1_2_vector_ASTNode {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_1_3 { &raw const *self as *mut __union_1_3 }
}

impl __union_1_2_vector_ASTNode {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0) -> Self { Self { __head: __alt_2_vector_ASTNode::new(in_place) } }

    #[inline]
    pub unsafe fn __variant_detail_ctor_vector_ASTNode_ref_in_place_index_t_0_vector_ASTNode_ref_726_f11ce(
        this: *mut Self,
        p1: in_place_index_t_0,
        __args: *const vector_ASTNode,
    ) {
        __alt_2_vector_ASTNode::__variant_detail_ctor_vector_ASTNode_ref_in_place_t_vector_ASTNode_ref_684_a2c5d(
            &raw mut (*this).__head,
            in_place,
            __args,
        );
    }

    #[inline]
    pub unsafe fn ctor_initializer_list_ASTNode_ref(
        this: *mut Self,
        p1: in_place_index_t_0,
        __args: initializer_list_ASTNode,
    ) {
        __alt_2_vector_ASTNode::ctor_initializer_list_ASTNode_ref(&raw mut (*this).__head, in_place, __args);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_vector_ASTNode_ref_in_place_index_t_0_vector_ASTNode_ref_726_41b27(
        this: *mut Self,
        p1: in_place_index_t_0,
        __args: *mut vector_ASTNode,
    ) {
        __alt_2_vector_ASTNode::__variant_detail_ctor_vector_ASTNode_ref_in_place_t_vector_ASTNode_ref_684_d4eae(
            &raw mut (*this).__head,
            in_place,
            __args,
        );
    }

    #[inline]
    pub unsafe fn new_vector_ASTNode(p1: in_place_index_t_0, __args: *mut vector_ASTNode) -> Self {
        Self { __head: __alt_2_vector_ASTNode::new_vector_ASTNode(in_place, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_2_ArrayType {
    pub __head: __alt_2_ArrayType,
}

impl __union_1_2_ArrayType {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_1_3 { &raw const *self as *mut __union_1_3 }
}

impl __union_1_2_ArrayType {
    #[inline]
    pub unsafe fn new_ArrayType_ref(p1: in_place_index_t_0, __args: *const ArrayType) -> Self {
        Self { __head: __alt_2_ArrayType::new_ArrayType_ref(in_place, __args) }
    }

    #[inline]
    pub unsafe fn new_ArrayType(p1: in_place_index_t_0, __args: *mut ArrayType) -> Self {
        Self { __head: __alt_2_ArrayType::new_ArrayType(in_place, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_3_CopyableAny {
    pub __head: __alt_3_CopyableAny,
}

impl __union_1_3_CopyableAny {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_1_4 { &raw const *self as *mut __union_1_4 }
}

impl __union_1_3_CopyableAny {
    #[inline]
    pub unsafe fn new_CopyableAny_ref(p1: in_place_index_t_0, __args: *const CopyableAny) -> Self {
        Self { __head: __alt_3_CopyableAny::new_CopyableAny_ref(in_place, __args) }
    }

    #[inline]
    pub unsafe fn new_CopyableAny(p1: in_place_index_t_0, __args: *mut CopyableAny) -> Self {
        Self { __head: __alt_3_CopyableAny::new_CopyableAny(in_place, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_3_string_vector_IRObject {
    pub __head: __alt_3_string,
}

impl __union_1_3_string_vector_IRObject {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_1_4_vector_IRObject {
        &raw const *self as *mut __union_1_4_vector_IRObject
    }
}

impl __union_1_3_string_vector_IRObject {
    #[inline]
    pub unsafe fn ctor_1_vector_IRObject_ref(this: *mut Self, p1: in_place_index_t_1, __args: *const vector_IRObject) {
        __union_1_4_vector_IRObject::ctor_vector_IRObject_ref((*this).__tail(), in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn new_1_vector_IRObject(p1: in_place_index_t_1, __args: *mut vector_IRObject) -> Self {
        let mut this = Self { __head: rt::room!(__alt_3_string) };
        *this.__tail() = __union_1_4_vector_IRObject::new_vector_IRObject(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_1(p1: in_place_index_t_1) -> Self {
        let mut this = Self { __head: rt::room!(__alt_3_string) };
        *this.__tail() = __union_1_4_vector_IRObject::new(in_place_index_0);
        this
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_index_t_0) {
        __alt_3_string::ctor(&raw mut (*this).__head, in_place);
    }

    #[inline]
    pub unsafe fn ctor_string_ref(this: *mut Self, p1: in_place_index_t_0, __args: *const string) {
        __alt_3_string::ctor_string_ref(&raw mut (*this).__head, in_place, __args);
    }

    #[inline]
    pub unsafe fn ctor_string(this: *mut Self, p1: in_place_index_t_0, __args: *mut string) {
        __alt_3_string::ctor_string(&raw mut (*this).__head, in_place, __args);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_3_vector_u8 {
    pub __head: __alt_3_vector_u8,
}

impl __union_1_3_vector_u8 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_1_4 { &raw const *self as *mut __union_1_4 }
}

impl __union_1_3_vector_u8 {
    #[inline]
    pub unsafe fn ctor_vector_u8_ref(this: *mut Self, p1: in_place_index_t_0, __args: *const vector_u8) {
        __alt_3_vector_u8::ctor_vector_u8_ref(&raw mut (*this).__head, in_place, __args);
    }

    #[inline]
    pub unsafe fn new_vector_u8(p1: in_place_index_t_0, __args: *mut vector_u8) -> Self {
        Self { __head: __alt_3_vector_u8::new_vector_u8(in_place, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_3_vector_u16 {
    pub __head: __alt_3_vector_u16,
}

impl __union_1_3_vector_u16 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_1_4 { &raw const *self as *mut __union_1_4 }
}

impl __union_1_3_vector_u16 {
    #[inline]
    pub unsafe fn ctor_vector_u16_ref(this: *mut Self, p1: in_place_index_t_0, __args: *const __Cr_vector_u16_afb8d) {
        __alt_3_vector_u16::ctor_vector_u16_ref(&raw mut (*this).__head, in_place, __args);
    }

    #[inline]
    pub unsafe fn new_vector_u16(p1: in_place_index_t_0, __args: *mut __Cr_vector_u16_afb8d) -> Self {
        Self { __head: __alt_3_vector_u16::new_vector_u16(in_place, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_4_vector_IRObject {
    pub __head: __alt_4_vector_IRObject,
}

impl __union_1_4_vector_IRObject {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_1_5 { &raw const *self as *mut __union_1_5 }
}

impl __union_1_4_vector_IRObject {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0) -> Self { Self { __head: __alt_4_vector_IRObject::new(in_place) } }

    #[inline]
    pub unsafe fn ctor_vector_IRObject_ref(this: *mut Self, p1: in_place_index_t_0, __args: *const vector_IRObject) {
        __alt_4_vector_IRObject::ctor_vector_IRObject_ref(&raw mut (*this).__head, in_place, __args);
    }

    #[inline]
    pub unsafe fn new_vector_IRObject(p1: in_place_index_t_0, __args: *mut vector_IRObject) -> Self {
        Self { __head: __alt_4_vector_IRObject::new_vector_IRObject(in_place, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_1_CopyableAny_c312 {
    pub __data: __union_1_0_CopyableAny_8e33,
    pub __index: u8,
}

impl __base_1_CopyableAny_c312 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __union_1_0_CopyableAny_8e33::dtor(&raw mut (*this).__data); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_1_CopyableAny_5146 {
    pub __data: __union_1_0_CopyableAny_6f70,
    pub __index: u8,
}

impl __base_1_CopyableAny_5146 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __union_1_0_CopyableAny_6f70::dtor(&raw mut (*this).__data); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_1_49a7 {
    pub __data: __union_1_0_a1c4,
    pub __index: u8,
}

impl __base_1_49a7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __union_1_0_a1c4::dtor(&raw mut (*this).__data); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_1_9e50 {
    pub __data: __union_1_0_19a5,
    pub __index: u8,
}

impl __base_1_9e50 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __union_1_0_19a5::dtor(&raw mut (*this).__data); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_1_monostate_dce1 {
    pub __data: __union_1_0_monostate_959e,
    pub __index: u8,
}

impl __base_1_monostate_dce1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __union_1_0_monostate_959e::dtor(&raw mut (*this).__data); }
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
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_1_2ded {
    pub __data: __union_1_0_88a5,
    pub __index: u8,
}

impl __base_1_2ded {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __union_1_0_88a5::dtor(&raw mut (*this).__data); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_1_9fc3 {
    pub __data: __union_1_0_48b1,
    pub __index: u8,
}

impl __base_1_9fc3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __union_1_0_48b1::dtor(&raw mut (*this).__data); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_1_FunctionType_a40a {
    pub __data: __union_1_0_FunctionType_3b3d,
    pub __index: u8,
}

impl __base_1_FunctionType_a40a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __union_1_0_FunctionType_3b3d::dtor(&raw mut (*this).__data); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_0_i8_ElementOfImplCorpusType {
    pub __data: __union_0_0_i8_ElementOfImplCorpusType,
    pub __index: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_0_af66 {
    pub __data: __union_0_0_47b5,
    pub __index: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_0_ElementOfImplCorpusType_i32 {
    pub __data: __union_0_0_ElementOfImplCorpusType_i32,
    pub __index: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_0_ElementOfImplCorpusType_u32 {
    pub __data: __union_0_0_ElementOfImplCorpusType_u32,
    pub __index: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_0_ExitCodeT_SignalT {
    pub __data: __union_0_0_ExitCodeT_SignalT,
    pub __index: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_0_f023 {
    pub __data: __union_0_0_151a,
    pub __index: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_0_668b {
    pub __data: __union_0_0_d626,
    pub __index: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_0_Flag_Flag {
    pub __data: __union_0_0_Flag_Flag,
    pub __index: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_0_GenericKind_u32 {
    pub __data: __union_0_0_GenericKind_u32,
    pub __index: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_0_NumType_RefType {
    pub __data: __union_0_0_NumType_RefType,
    pub __index: u8,
}

impl __base_1_CopyableAny_c312 {
    #[inline]
    pub unsafe fn new(__tag: __valueless_t) -> Self {
        Self { __data: __union_1_0_CopyableAny_8e33::new(__tag), __index: 255 }
    }
}

impl __base_1_CopyableAny_5146 {
    #[inline]
    pub unsafe fn new(__tag: __valueless_t) -> Self {
        Self { __data: __union_1_0_CopyableAny_6f70::new(__tag), __index: 255 }
    }
}

impl __base_1_49a7 {
    #[inline]
    pub unsafe fn new(__tag: __valueless_t) -> Self { Self { __data: __union_1_0_a1c4::new(__tag), __index: 255 } }
}

impl __base_1_9e50 {
    #[inline]
    pub unsafe fn new(__tag: __valueless_t) -> Self { Self { __data: __union_1_0_19a5::new(__tag), __index: 255 } }
}

impl __base_1_monostate_dce1 {
    #[inline]
    pub unsafe fn new(__tag: __valueless_t) -> Self {
        Self { __data: __union_1_0_monostate_959e::new(__tag), __index: 255 }
    }
}

impl __base_1_monostate_a896 {
    #[inline]
    pub unsafe fn new(__tag: __valueless_t) -> Self {
        Self { __data: __union_1_0_monostate_3ca4::new(__tag), __index: 255 }
    }
}

impl __base_1_2ded {
    #[inline]
    pub unsafe fn new(__tag: __valueless_t) -> Self { Self { __data: __union_1_0_88a5::new(__tag), __index: 255 } }
}

impl __base_1_9fc3 {
    #[inline]
    pub unsafe fn new(__tag: __valueless_t) -> Self { Self { __data: __union_1_0_48b1::new(__tag), __index: 255 } }
}

impl __base_1_FunctionType_a40a {
    #[inline]
    pub unsafe fn new(__tag: __valueless_t) -> Self {
        Self { __data: __union_1_0_FunctionType_3b3d::new(__tag), __index: 255 }
    }
}

impl __base_1_CopyableAny_c312 {
    #[inline]
    pub unsafe fn new_0_CopyableAny(p1: in_place_index_t_0, __args: *mut CopyableAny) -> Self {
        Self { __data: __union_1_0_CopyableAny_8e33::new_CopyableAny(in_place_index_0, __args), __index: 0 }
    }

    #[inline]
    pub unsafe fn new_1_CopyableAny(p1: in_place_index_t_1, __args: *mut CopyableAny) -> Self {
        Self { __data: __union_1_0_CopyableAny_8e33::new_1_CopyableAny(in_place_index_1, __args), __index: 1 }
    }

    #[inline]
    pub unsafe fn new_2_CopyableAny(p1: in_place_index_t_2, __args: *mut CopyableAny) -> Self {
        Self { __data: __union_1_0_CopyableAny_8e33::new_2_CopyableAny(in_place_index_2, __args), __index: 2 }
    }

    #[inline]
    pub unsafe fn new_3_CopyableAny(p1: in_place_index_t_3, __args: *mut CopyableAny) -> Self {
        Self { __data: __union_1_0_CopyableAny_8e33::new_3_CopyableAny(in_place_index_3, __args), __index: 3 }
    }
}

impl __base_1_CopyableAny_5146 {
    #[inline]
    pub unsafe fn new_0_CopyableAny(p1: in_place_index_t_0, __args: *mut CopyableAny) -> Self {
        Self { __data: __union_1_0_CopyableAny_6f70::new_CopyableAny(in_place_index_0, __args), __index: 0 }
    }

    #[inline]
    pub unsafe fn ctor_1_tuple_list_CopyableAny(
        this: *mut Self,
        p1: in_place_index_t_1,
        __args: *mut tuple_list_CopyableAny,
    ) {
        __union_1_0_CopyableAny_6f70::ctor_1_tuple_list_CopyableAny(&raw mut (*this).__data, in_place_index_1, __args);
        (*this).__index = 1;
    }

    #[inline]
    pub unsafe fn ctor_2_e78c(
        this: *mut Self,
        p1: in_place_index_t_2,
        __args: *mut tuple_list_tuple_string_CopyableAny,
    ) {
        __union_1_0_CopyableAny_6f70::ctor_2_4ed5(&raw mut (*this).__data, in_place_index_2, __args);
        (*this).__index = 2;
    }
}

impl __base_1_49a7 {
    #[inline]
    pub unsafe fn new_0_ElementOfImplCorpusType(p1: in_place_index_t_0, __args: ElementOfImplCorpusType) -> Self {
        Self { __data: __union_1_0_a1c4::new_ElementOfImplCorpusType(in_place_index_0, __args), __index: 0 }
    }

    #[inline]
    pub unsafe fn ctor_1_db61(this: *mut Self, p1: in_place_index_t_1, __args: *mut list_ff33) {
        __union_1_0_a1c4::ctor_1_9ecf(&raw mut (*this).__data, in_place_index_1, __args);
        (*this).__index = 1;
    }

    #[inline]
    pub unsafe fn ctor_2_list_tuple_i8(this: *mut Self, p1: in_place_index_t_2, __args: *mut list_tuple_i8) {
        __union_1_0_a1c4::ctor_2_list_tuple_i8(&raw mut (*this).__data, in_place_index_2, __args);
        (*this).__index = 2;
    }

    #[inline]
    pub unsafe fn new_3_vector_u8(p1: in_place_index_t_3, __args: *mut vector_u8) -> Self {
        Self { __data: __union_1_0_a1c4::new_3_vector_u8(in_place_index_3, __args), __index: 3 }
    }
}

impl __base_1_9e50 {
    #[inline]
    pub unsafe fn new_0_ElementOfImplCorpusType(p1: in_place_index_t_0, __args: ElementOfImplCorpusType) -> Self {
        Self { __data: __union_1_0_19a5::new_ElementOfImplCorpusType(in_place_index_0, __args), __index: 0 }
    }

    #[inline]
    pub unsafe fn ctor_1_9f1e(this: *mut Self, p1: in_place_index_t_1, __args: *mut list_ff33) {
        __union_1_0_19a5::ctor_1_1798(&raw mut (*this).__data, in_place_index_1, __args);
        (*this).__index = 1;
    }

    #[inline]
    pub unsafe fn ctor_2_list_tuple_i8(this: *mut Self, p1: in_place_index_t_2, __args: *mut list_tuple_i8) {
        __union_1_0_19a5::ctor_2_list_tuple_i8(&raw mut (*this).__data, in_place_index_2, __args);
        (*this).__index = 2;
    }

    #[inline]
    pub unsafe fn new_3_vector_u16(p1: in_place_index_t_3, __args: *mut __Cr_vector_u16_afb8d) -> Self {
        Self { __data: __union_1_0_19a5::new_3_vector_u16(in_place_index_3, __args), __index: 3 }
    }
}

impl __base_1_monostate_dce1 {
    #[inline]
    pub unsafe fn new_0_monostate(p1: in_place_index_t_0, __args: monostate) -> Self {
        Self { __data: __union_1_0_monostate_959e::new_monostate(in_place_index_0, __args), __index: 0 }
    }

    #[inline]
    pub unsafe fn new_0(p1: in_place_index_t_0) -> Self {
        Self { __data: __union_1_0_monostate_959e::new_in_place_index_t_0(in_place_index_0), __index: 0 }
    }

    #[inline]
    pub unsafe fn new_1_vector_Edge(p1: in_place_index_t_1, __args: *mut vector_Edge) -> Self {
        Self { __data: __union_1_0_monostate_959e::new_1_vector_Edge(in_place_index_1, __args), __index: 1 }
    }

    #[inline]
    pub unsafe fn ctor_2_vector_ASTNode_ref(this: *mut Self, p1: in_place_index_t_2, __args: *mut vector_ASTNode) {
        __union_1_0_monostate_959e::__variant_detail_ctor_2_vector_ASTNode_ref_in_place_index_t_2_vector_ASTNode_ref_726_0c01c(&raw mut (*this).__data, in_place_index_2, __args);
        (*this).__index = 2;
    }

    #[inline]
    pub unsafe fn new_2_vector_ASTNode(p1: in_place_index_t_2, __args: *mut vector_ASTNode) -> Self {
        Self { __data: __union_1_0_monostate_959e::new_2_vector_ASTNode(in_place_index_2, __args), __index: 2 }
    }
}

impl __base_1_monostate_a896 {
    #[inline]
    pub unsafe fn new_0(p1: in_place_index_t_0) -> Self {
        Self { __data: __union_1_0_monostate_3ca4::new_in_place_index_t_0(in_place_index_0), __index: 0 }
    }

    #[inline]
    pub unsafe fn new_1_usize(p1: in_place_index_t_1, __args: usize) -> Self {
        Self { __data: __union_1_0_monostate_3ca4::new_1_usize(in_place_index_1, __args), __index: 1 }
    }

    #[inline]
    pub unsafe fn new_2_f64(p1: in_place_index_t_2, __args: f64) -> Self {
        Self { __data: __union_1_0_monostate_3ca4::new_2_f64(in_place_index_2, __args), __index: 2 }
    }

    #[inline]
    pub unsafe fn ctor_3_string_ref(this: *mut Self, p1: in_place_index_t_3, __args: *const string) {
        __union_1_0_monostate_3ca4::ctor_3_string_ref(&raw mut (*this).__data, in_place_index_3, __args);
        (*this).__index = 3;
    }

    #[inline]
    pub unsafe fn ctor_3_string(this: *mut Self, p1: in_place_index_t_3, __args: *mut string) {
        __union_1_0_monostate_3ca4::ctor_3_string(&raw mut (*this).__data, in_place_index_3, __args);
        (*this).__index = 3;
    }
}

impl __base_1_2ded {
    #[inline]
    pub unsafe fn ctor_0_b3a4(this: *mut Self, p1: in_place_index_t_0, __args: *mut tuple_4b37) {
        __union_1_0_88a5::ctor_e577(&raw mut (*this).__data, in_place_index_0, __args);
        (*this).__index = 0;
    }

    #[inline]
    pub unsafe fn ctor_1_c86f(this: *mut Self, p1: in_place_index_t_1, __args: *mut tuple_a178) {
        __union_1_0_88a5::ctor_1_e211(&raw mut (*this).__data, in_place_index_1, __args);
        (*this).__index = 1;
    }

    #[inline]
    pub unsafe fn new_2_8db8(p1: in_place_index_t_2, __args: *mut tuple_07ea) -> Self {
        Self { __data: __union_1_0_88a5::new_2_75f6(in_place_index_2, __args), __index: 2 }
    }
}

impl __base_1_9fc3 {
    #[inline]
    pub unsafe fn ctor_0_02d1(this: *mut Self, p1: in_place_index_t_0, __args: *mut tuple_7018) {
        __union_1_0_48b1::ctor_4a4f(&raw mut (*this).__data, in_place_index_0, __args);
        (*this).__index = 0;
    }

    #[inline]
    pub unsafe fn ctor_1_b3c4(this: *mut Self, p1: in_place_index_t_1, __args: *mut tuple_7018) {
        __union_1_0_48b1::ctor_1_0878(&raw mut (*this).__data, in_place_index_1, __args);
        (*this).__index = 1;
    }
}

impl __base_1_FunctionType_a40a {
    #[inline]
    pub unsafe fn new_0_FunctionType(p1: in_place_index_t_0, __args: *mut FunctionType) -> Self {
        Self { __data: __union_1_0_FunctionType_3b3d::new_FunctionType(in_place_index_0, __args), __index: 0 }
    }

    #[inline]
    pub unsafe fn new_1_StructType(p1: in_place_index_t_1, __args: *mut StructType) -> Self {
        Self { __data: __union_1_0_FunctionType_3b3d::new_1_StructType(in_place_index_1, __args), __index: 1 }
    }

    #[inline]
    pub unsafe fn new_2_ArrayType(p1: in_place_index_t_2, __args: *mut ArrayType) -> Self {
        Self { __data: __union_1_0_FunctionType_3b3d::new_2_ArrayType(in_place_index_2, __args), __index: 2 }
    }
}

impl __base_0_i8_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn new_0_i8(p1: in_place_index_t_0, __args: i8) -> Self {
        Self { __data: __union_0_0_i8_ElementOfImplCorpusType::new_i8(in_place_index_0, __args), __index: 0 }
    }

    #[inline]
    pub unsafe fn new_1_ElementOfImplCorpusType(p1: in_place_index_t_1, __args: ElementOfImplCorpusType) -> Self {
        Self {
            __data: __union_0_0_i8_ElementOfImplCorpusType::new_1_ElementOfImplCorpusType(in_place_index_1, __args),
            __index: 1,
        }
    }
}

impl __base_0_af66 {
    #[inline]
    pub unsafe fn new_0_ElementOfImplCorpusType(p1: in_place_index_t_0, __args: ElementOfImplCorpusType) -> Self {
        Self { __data: __union_0_0_47b5::new_ElementOfImplCorpusType(in_place_index_0, __args), __index: 0 }
    }

    #[inline]
    pub unsafe fn new_1_ElementOfImplCorpusType(p1: in_place_index_t_1, __args: ElementOfImplCorpusType) -> Self {
        Self { __data: __union_0_0_47b5::new_1_ElementOfImplCorpusType(in_place_index_1, __args), __index: 1 }
    }

    #[inline]
    pub unsafe fn new_2_cfff(p1: in_place_index_t_2, __args: *mut tuple_cefd) -> Self {
        Self { __data: __union_0_0_47b5::new_2_2194(in_place_index_2, __args), __index: 2 }
    }
}

impl __base_0_ElementOfImplCorpusType_i32 {
    #[inline]
    pub unsafe fn new_0_ElementOfImplCorpusType(p1: in_place_index_t_0, __args: ElementOfImplCorpusType) -> Self {
        Self {
            __data: __union_0_0_ElementOfImplCorpusType_i32::new_ElementOfImplCorpusType(in_place_index_0, __args),
            __index: 0,
        }
    }

    #[inline]
    pub unsafe fn new_1_i32(p1: in_place_index_t_1, __args: i32) -> Self {
        Self { __data: __union_0_0_ElementOfImplCorpusType_i32::new_1_i32(in_place_index_1, __args), __index: 1 }
    }
}

impl __base_0_ElementOfImplCorpusType_u32 {
    #[inline]
    pub unsafe fn new_0_ElementOfImplCorpusType(p1: in_place_index_t_0, __args: ElementOfImplCorpusType) -> Self {
        Self {
            __data: __union_0_0_ElementOfImplCorpusType_u32::new_ElementOfImplCorpusType(in_place_index_0, __args),
            __index: 0,
        }
    }

    #[inline]
    pub unsafe fn new_1_u32(p1: in_place_index_t_1, __args: u32) -> Self {
        Self { __data: __union_0_0_ElementOfImplCorpusType_u32::new_1_u32(in_place_index_1, __args), __index: 1 }
    }
}

impl __base_0_ExitCodeT_SignalT {
    #[inline]
    pub unsafe fn new_0_ExitCodeT(p1: in_place_index_t_0, __args: ExitCodeT) -> Self {
        Self { __data: __union_0_0_ExitCodeT_SignalT::new_ExitCodeT(in_place_index_0, __args), __index: 0 }
    }

    #[inline]
    pub unsafe fn new_1_SignalT(p1: in_place_index_t_1, __args: SignalT) -> Self {
        Self { __data: __union_0_0_ExitCodeT_SignalT::new_1_SignalT(in_place_index_1, __args), __index: 1 }
    }
}

impl __base_0_f023 {
    #[inline]
    pub unsafe fn new_0_tuple_ElementOfImplCorpusType(
        p1: in_place_index_t_0,
        __args: tuple_ElementOfImplCorpusType,
    ) -> Self {
        Self { __data: __union_0_0_151a::new_tuple_ElementOfImplCorpusType(in_place_index_0, __args), __index: 0 }
    }

    #[inline]
    pub unsafe fn new_1_7b73(p1: in_place_index_t_1, __args: *mut tuple_7caf) -> Self {
        Self { __data: __union_0_0_151a::new_1_d966(in_place_index_1, __args), __index: 1 }
    }
}

impl __base_0_668b {
    #[inline]
    pub unsafe fn new_0_4756(p1: in_place_index_t_0, __args: *mut tuple_8365) -> Self {
        Self { __data: __union_0_0_d626::new_e434(in_place_index_0, __args), __index: 0 }
    }

    #[inline]
    pub unsafe fn new_1_a498(p1: in_place_index_t_1, __args: tuple_tuple_ElementOfImplCorpusType) -> Self {
        Self { __data: __union_0_0_d626::new_1_1b6e(in_place_index_1, __args), __index: 1 }
    }
}

impl __base_0_Flag_Flag {
    #[inline]
    pub unsafe fn new_0_Flag(p1: in_place_index_t_0, __args: Flag) -> Self {
        Self { __data: __union_0_0_Flag_Flag::new_Flag(in_place_index_0, __args), __index: 0 }
    }

    #[inline]
    pub unsafe fn new_1_Flag(p1: in_place_index_t_1, __args: Flag) -> Self {
        Self { __data: __union_0_0_Flag_Flag::new_1_Flag(in_place_index_1, __args), __index: 1 }
    }
}

impl __base_0_GenericKind_u32 {
    #[inline]
    pub unsafe fn new_0_GenericKind(p1: in_place_index_t_0, __args: GenericKind) -> Self {
        Self { __data: __union_0_0_GenericKind_u32::new_GenericKind(in_place_index_0, __args), __index: 0 }
    }

    #[inline]
    pub unsafe fn new_1_u32(p1: in_place_index_t_1, __args: u32) -> Self {
        Self { __data: __union_0_0_GenericKind_u32::new_1_u32(in_place_index_1, __args), __index: 1 }
    }
}

impl __base_0_NumType_RefType {
    #[inline]
    pub unsafe fn new_0_NumType(p1: in_place_index_t_0, __args: NumType) -> Self {
        Self { __data: __union_0_0_NumType_RefType::new_NumType(in_place_index_0, __args), __index: 0 }
    }

    #[inline]
    pub unsafe fn new_1_RefType(p1: in_place_index_t_1, __args: *mut RefType) -> Self {
        Self { __data: __union_0_0_NumType_RefType::new_1_RefType(in_place_index_1, __args), __index: 1 }
    }
}

impl __base_1_CopyableAny_c312 {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool { Self::index(this) == variant_npos }
}

impl __base_1_CopyableAny_5146 {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool { Self::index(this) == variant_npos }
}

impl __base_1_49a7 {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool { Self::index(this) == variant_npos }
}

impl __base_1_9e50 {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool { Self::index(this) == variant_npos }
}

impl __base_1_monostate_dce1 {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool { Self::index(this) == variant_npos }
}

impl __base_1_monostate_a896 {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool { Self::index(this) == variant_npos }
}

impl __base_1_2ded {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool { Self::index(this) == variant_npos }
}

impl __base_1_9fc3 {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool { Self::index(this) == variant_npos }
}

impl __base_1_FunctionType_a40a {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool { Self::index(this) == variant_npos }
}

impl __base_0_i8_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn valueless_by_exception(self) -> bool { self.index() == variant_npos }
}

impl __base_0_af66 {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool { Self::index(this) == variant_npos }
}

impl __base_0_ElementOfImplCorpusType_i32 {
    #[inline]
    pub unsafe fn valueless_by_exception(self) -> bool { self.index() == variant_npos }
}

impl __base_0_ElementOfImplCorpusType_u32 {
    #[inline]
    pub unsafe fn valueless_by_exception(self) -> bool { self.index() == variant_npos }
}

impl __base_0_f023 {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool { Self::index(this) == variant_npos }
}

impl __base_0_668b {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool { Self::index(this) == variant_npos }
}

impl __base_0_f6e5 {
    #[inline]
    pub unsafe fn valueless_by_exception(self) -> bool { self.index() == variant_npos }
}

impl __base_0_Flag_Flag {
    #[inline]
    pub unsafe fn valueless_by_exception(self) -> bool { self.index() == variant_npos }
}

impl __base_0_GenericKind_u32 {
    #[inline]
    pub unsafe fn valueless_by_exception(self) -> bool { self.index() == variant_npos }
}

impl __base_0_NumType_RefType {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool { Self::index(this) == variant_npos }
}

impl __base_1_CopyableAny_c312 {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        if (*this).__index == 255 { variant_npos } else { (*this).__index as usize }
    }
}

impl __base_1_CopyableAny_5146 {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        if (*this).__index == 255 { variant_npos } else { (*this).__index as usize }
    }
}

impl __base_1_49a7 {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        if (*this).__index == 255 { variant_npos } else { (*this).__index as usize }
    }
}

impl __base_1_9e50 {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        if (*this).__index == 255 { variant_npos } else { (*this).__index as usize }
    }
}

impl __base_1_monostate_dce1 {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        if (*this).__index == 255 { variant_npos } else { (*this).__index as usize }
    }
}

impl __base_1_monostate_a896 {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        if (*this).__index == 255 { variant_npos } else { (*this).__index as usize }
    }
}

impl __base_1_2ded {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        if (*this).__index == 255 { variant_npos } else { (*this).__index as usize }
    }
}

impl __base_1_9fc3 {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        if (*this).__index == 255 { variant_npos } else { (*this).__index as usize }
    }
}

impl __base_1_FunctionType_a40a {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        if (*this).__index == 255 { variant_npos } else { (*this).__index as usize }
    }
}

impl __base_0_i8_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn index(self) -> usize { if self.__index == 255 { variant_npos } else { self.__index as usize } }
}

impl __base_0_af66 {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        if (*this).__index == 255 { variant_npos } else { (*this).__index as usize }
    }
}

impl __base_0_ElementOfImplCorpusType_i32 {
    #[inline]
    pub unsafe fn index(self) -> usize { if self.__index == 255 { variant_npos } else { self.__index as usize } }
}

impl __base_0_ElementOfImplCorpusType_u32 {
    #[inline]
    pub unsafe fn index(self) -> usize { if self.__index == 255 { variant_npos } else { self.__index as usize } }
}

impl __base_0_f023 {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        if (*this).__index == 255 { variant_npos } else { (*this).__index as usize }
    }
}

impl __base_0_668b {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        if (*this).__index == 255 { variant_npos } else { (*this).__index as usize }
    }
}

impl __base_0_f6e5 {
    #[inline]
    pub unsafe fn index(self) -> usize { if self.__index == 255 { variant_npos } else { self.__index as usize } }
}

impl __base_0_Flag_Flag {
    #[inline]
    pub unsafe fn index(self) -> usize { if self.__index == 255 { variant_npos } else { self.__index as usize } }
}

impl __base_0_GenericKind_u32 {
    #[inline]
    pub unsafe fn index(self) -> usize { if self.__index == 255 { variant_npos } else { self.__index as usize } }
}

impl __base_0_NumType_RefType {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        if (*this).__index == 255 { variant_npos } else { (*this).__index as usize }
    }
}

impl __base_1_CopyableAny_c312 {
    #[inline]
    pub unsafe fn __variant_detail___as_base_2a227(this: *mut Self) -> *mut Self { this }
}

impl __base_1_CopyableAny_5146 {
    #[inline]
    pub unsafe fn __variant_detail___as_base_04382(this: *mut Self) -> *mut Self { this }
}

impl __base_1_49a7 {
    #[inline]
    pub unsafe fn __variant_detail___as_base_4b952(this: *mut Self) -> *mut Self { this }
}

impl __base_1_9e50 {
    #[inline]
    pub unsafe fn __variant_detail___as_base_23557(this: *mut Self) -> *mut Self { this }
}

impl __base_1_monostate_dce1 {
    #[inline]
    pub unsafe fn __variant_detail___as_base_9cbc8(this: *mut Self) -> *mut Self { this }
}

impl __base_1_monostate_a896 {
    #[inline]
    pub unsafe fn __variant_detail___as_base_0e889(this: *mut Self) -> *mut Self { this }
}

impl __base_1_2ded {
    #[inline]
    pub unsafe fn __variant_detail___as_base_e4c0f(this: *mut Self) -> *mut Self { this }
}

impl __base_1_9fc3 {
    #[inline]
    pub unsafe fn __variant_detail___as_base_0c516(this: *mut Self) -> *mut Self { this }
}

impl __base_1_FunctionType_a40a {
    #[inline]
    pub unsafe fn __variant_detail___as_base_d484d(this: *mut Self) -> *mut Self { this }
}

impl __base_1_CopyableAny_c312 {
    #[inline]
    pub unsafe fn __variant_detail___as_base_46a97(this: *mut Self) -> *mut Self { this }
}

impl __base_1_CopyableAny_5146 {
    #[inline]
    pub unsafe fn __variant_detail___as_base_5e242(this: *mut Self) -> *mut Self { this }
}

impl __base_1_49a7 {
    #[inline]
    pub unsafe fn __variant_detail___as_base_24690(this: *mut Self) -> *mut Self { this }
}

impl __base_1_9e50 {
    #[inline]
    pub unsafe fn __variant_detail___as_base_d0147(this: *mut Self) -> *mut Self { this }
}

impl __base_1_monostate_dce1 {
    #[inline]
    pub unsafe fn __variant_detail___as_base_409b4(this: *mut Self) -> *mut Self { this }
}

impl __base_1_monostate_a896 {
    #[inline]
    pub unsafe fn __variant_detail___as_base_f9397(this: *mut Self) -> *mut Self { this }
}

impl __base_1_2ded {
    #[inline]
    pub unsafe fn __variant_detail___as_base_1aab4(this: *mut Self) -> *mut Self { this }
}

impl __base_1_9fc3 {
    #[inline]
    pub unsafe fn __variant_detail___as_base_7e756(this: *mut Self) -> *mut Self { this }
}

impl __base_1_FunctionType_a40a {
    #[inline]
    pub unsafe fn __variant_detail___as_base_58459(this: *mut Self) -> *mut Self { this }
}

impl __base_1_CopyableAny_c312 {
    #[inline]
    pub unsafe fn __as_base_const(this: *const Self) -> *const Self { this }
}

impl __base_1_CopyableAny_5146 {
    #[inline]
    pub unsafe fn __as_base_const(this: *const Self) -> *const Self { this }
}

impl __base_1_49a7 {
    #[inline]
    pub unsafe fn __as_base_const(this: *const Self) -> *const Self { this }
}

impl __base_1_9e50 {
    #[inline]
    pub unsafe fn __as_base_const(this: *const Self) -> *const Self { this }
}

impl __base_1_monostate_dce1 {
    #[inline]
    pub unsafe fn __as_base_const(this: *const Self) -> *const Self { this }
}

impl __base_1_monostate_a896 {
    #[inline]
    pub unsafe fn __as_base_const(this: *const Self) -> *const Self { this }
}

impl __base_1_2ded {
    #[inline]
    pub unsafe fn __as_base_const(this: *const Self) -> *const Self { this }
}

impl __base_1_9fc3 {
    #[inline]
    pub unsafe fn __as_base_const(this: *const Self) -> *const Self { this }
}

impl __base_1_FunctionType_a40a {
    #[inline]
    pub unsafe fn __as_base_const(this: *const Self) -> *const Self { this }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_fdc2 {
    pub base: __base_0_i8_ElementOfImplCorpusType,
}

impl __dtor_fdc2 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: i8) -> Self {
        Self { base: __base_0_i8_ElementOfImplCorpusType::new_0_i8(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __base_0_i8_ElementOfImplCorpusType::new_1_ElementOfImplCorpusType(p1, p2) }
    }

    #[inline]
    pub unsafe fn __destroy(this: *mut Self) { (*this).base.__index = 255; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_a1b8 {
    pub base: __base_0_af66,
}

impl __dtor_a1b8 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __base_0_af66::new_0_ElementOfImplCorpusType(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_2, p2: *mut tuple_cefd) -> Self {
        Self { base: __base_0_af66::new_2_cfff(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __base_0_af66::new_1_ElementOfImplCorpusType(p1, p2) }
    }

    #[inline]
    pub unsafe fn __destroy(this: *mut Self) { (*this).base.__index = 255; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_3643 {
    pub base: __base_0_ElementOfImplCorpusType_i32,
}

impl __dtor_3643 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __base_0_ElementOfImplCorpusType_i32::new_0_ElementOfImplCorpusType(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: i32) -> Self {
        Self { base: __base_0_ElementOfImplCorpusType_i32::new_1_i32(p1, p2) }
    }

    #[inline]
    pub unsafe fn __destroy(this: *mut Self) { (*this).base.__index = 255; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_3411 {
    pub base: __base_0_ElementOfImplCorpusType_u32,
}

impl __dtor_3411 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __base_0_ElementOfImplCorpusType_u32::new_0_ElementOfImplCorpusType(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: u32) -> Self {
        Self { base: __base_0_ElementOfImplCorpusType_u32::new_1_u32(p1, p2) }
    }

    #[inline]
    pub unsafe fn __destroy(this: *mut Self) { (*this).base.__index = 255; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor___traits_ExitCodeT_SignalT_0 {
    pub base: __base_0_ExitCodeT_SignalT,
}

impl __dtor___traits_ExitCodeT_SignalT_0 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: ExitCodeT) -> Self {
        Self { base: __base_0_ExitCodeT_SignalT::new_0_ExitCodeT(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: SignalT) -> Self {
        Self { base: __base_0_ExitCodeT_SignalT::new_1_SignalT(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_4674 {
    pub base: __base_0_f023,
}

impl __dtor_4674 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: tuple_ElementOfImplCorpusType) -> Self {
        Self { base: __base_0_f023::new_0_tuple_ElementOfImplCorpusType(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut tuple_7caf) -> Self {
        Self { base: __base_0_f023::new_1_7b73(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_6a13 {
    pub base: __base_0_668b,
}

impl __dtor_6a13 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: *mut tuple_8365) -> Self {
        Self { base: __base_0_668b::new_0_4756(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: tuple_tuple_ElementOfImplCorpusType) -> Self {
        Self { base: __base_0_668b::new_1_a498(p1, p2) }
    }

    #[inline]
    pub unsafe fn __destroy(this: *mut Self) { (*this).base.__index = 255; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor___traits_Flag_Flag_0 {
    pub base: __base_0_Flag_Flag,
}

impl __dtor___traits_Flag_Flag_0 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: Flag) -> Self {
        Self { base: __base_0_Flag_Flag::new_0_Flag(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: Flag) -> Self {
        Self { base: __base_0_Flag_Flag::new_1_Flag(p1, p2) }
    }

    #[inline]
    pub unsafe fn __destroy(this: *mut Self) { (*this).base.__index = 255; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor___traits_GenericKind_u32_0 {
    pub base: __base_0_GenericKind_u32,
}

impl __dtor___traits_GenericKind_u32_0 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: GenericKind) -> Self {
        Self { base: __base_0_GenericKind_u32::new_0_GenericKind(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: u32) -> Self {
        Self { base: __base_0_GenericKind_u32::new_1_u32(p1, p2) }
    }

    #[inline]
    pub unsafe fn __destroy(this: *mut Self) { (*this).base.__index = 255; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor___traits_NumType_RefType_0 {
    pub base: __base_0_NumType_RefType,
}

impl __dtor___traits_NumType_RefType_0 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: NumType) -> Self {
        Self { base: __base_0_NumType_RefType::new_0_NumType(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut RefType) -> Self {
        Self { base: __base_0_NumType_RefType::new_1_RefType(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_a2b8___destroy_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_7f1e___destroy_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_1e07___destroy_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_f6f8___destroy_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_5dd9___destroy_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_a1fa___destroy_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_c774___destroy_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_960c___destroy_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_4298___destroy_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_f6f8 {
    pub base: __base_1_CopyableAny_c312,
}

impl __dtor_f6f8 {
    #[inline]
    pub unsafe fn new_in_place_index_t_3(p1: in_place_index_t_3, p2: *mut CopyableAny) -> Self {
        Self { base: __base_1_CopyableAny_c312::new_3_CopyableAny(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut CopyableAny) -> Self {
        Self { base: __base_1_CopyableAny_c312::new_0_CopyableAny(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: *mut CopyableAny) -> Self {
        Self { base: __base_1_CopyableAny_c312::new_2_CopyableAny(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut CopyableAny) -> Self {
        Self { base: __base_1_CopyableAny_c312::new_1_CopyableAny(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self { Self { base: __base_1_CopyableAny_c312::new(p1) } }

    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !__base_1_CopyableAny_c312::valueless_by_exception(this as *const __base_1_CopyableAny_c312) {
            __visitation___base::__visit_alt_Lambda_5b3a(&mut __dtor_f6f8___destroy_Lambda { _empty: 0 }, this);
        }
        (*this).base.__index = 255;
    }
}

impl __dtor_f6f8___destroy_Lambda {
    #[inline]
    pub unsafe fn call___alt_0_CopyableAny(this: *const Self, __alt: *mut __alt_0_CopyableAny) {
        __alt_0_CopyableAny::dtor(__alt);
    }

    #[inline]
    pub unsafe fn call___alt_1_CopyableAny(this: *const Self, __alt: *mut __alt_1_CopyableAny) {
        __alt_1_CopyableAny::dtor(__alt);
    }

    #[inline]
    pub unsafe fn call___alt_2_CopyableAny(this: *const Self, __alt: *mut __alt_2_CopyableAny) {
        __alt_2_CopyableAny::dtor(__alt);
    }

    #[inline]
    pub unsafe fn call___alt_3_CopyableAny(this: *const Self, __alt: *mut __alt_3_CopyableAny) {
        __alt_3_CopyableAny::dtor(__alt);
    }
}

impl __dtor_f6f8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::__destroy(this);
        __base_1_CopyableAny_c312::dtor(this as *mut __base_1_CopyableAny_c312);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_960c {
    pub base: __base_1_CopyableAny_5146,
}

impl __dtor_960c {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut CopyableAny) -> Self {
        Self { base: __base_1_CopyableAny_5146::new_0_CopyableAny(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self { Self { base: __base_1_CopyableAny_5146::new(p1) } }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2(
        this: *mut Self,
        p1: in_place_index_t_2,
        p2: *mut tuple_list_tuple_string_CopyableAny,
    ) {
        __base_1_CopyableAny_5146::ctor_2_e78c(this as *mut __base_1_CopyableAny_5146, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_index_t_1, p2: *mut tuple_list_CopyableAny) {
        __base_1_CopyableAny_5146::ctor_1_tuple_list_CopyableAny(this as *mut __base_1_CopyableAny_5146, p1, p2);
    }

    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !__base_1_CopyableAny_5146::valueless_by_exception(this as *const __base_1_CopyableAny_5146) {
            __visitation___base::__visit_alt_Lambda_3bee(&mut __dtor_960c___destroy_Lambda { _empty: 0 }, this);
        }
        (*this).base.__index = 255;
    }
}

impl __dtor_960c___destroy_Lambda {
    #[inline]
    pub unsafe fn call___alt_0_CopyableAny(this: *const Self, __alt: *mut __alt_0_CopyableAny) {
        __alt_0_CopyableAny::dtor(__alt);
    }

    #[inline]
    pub unsafe fn call___alt_1_tuple_list_CopyableAny(this: *const Self, __alt: *mut __alt_1_tuple_list_CopyableAny) {
        __alt_1_tuple_list_CopyableAny::dtor(__alt);
    }

    #[inline]
    pub unsafe fn call_c583(this: *const Self, __alt: *mut __alt_2_81b2) { __alt_2_81b2::dtor(__alt); }
}

impl __dtor_960c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::__destroy(this);
        __base_1_CopyableAny_5146::dtor(this as *mut __base_1_CopyableAny_5146);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_5dd9 {
    pub base: __base_1_49a7,
}

impl __dtor_5dd9 {
    #[inline]
    pub unsafe fn new_in_place_index_t_3(p1: in_place_index_t_3, p2: *mut vector_u8) -> Self {
        Self { base: __base_1_49a7::new_3_vector_u8(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __base_1_49a7::new_0_ElementOfImplCorpusType(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self { Self { base: __base_1_49a7::new(p1) } }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2(this: *mut Self, p1: in_place_index_t_2, p2: *mut list_tuple_i8) {
        __base_1_49a7::ctor_2_list_tuple_i8(this as *mut __base_1_49a7, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_index_t_1, p2: *mut list_ff33) {
        __base_1_49a7::ctor_1_db61(this as *mut __base_1_49a7, p1, p2);
    }

    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !__base_1_49a7::valueless_by_exception(this as *const __base_1_49a7) {
            __visitation___base::__visit_alt_Lambda_c719(&mut __dtor_5dd9___destroy_Lambda { _empty: 0 }, this);
        }
        (*this).base.__index = 255;
    }
}

impl __dtor_5dd9___destroy_Lambda {
    #[inline]
    pub unsafe fn call_6b4a(this: *const Self, __alt: *mut __alt_1_82e1) { __alt_1_82e1::dtor(__alt); }

    #[inline]
    pub unsafe fn call___alt_2_list_tuple_i8(this: *const Self, __alt: *mut __alt_2_list_tuple_i8) {
        __alt_2_list_tuple_i8::dtor(__alt);
    }

    #[inline]
    pub unsafe fn call___alt_3_vector_u8(this: *const Self, __alt: *mut __alt_3_vector_u8) {
        __alt_3_vector_u8::dtor(__alt);
    }
}

impl __dtor_5dd9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::__destroy(this);
        __base_1_49a7::dtor(this as *mut __base_1_49a7);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_1e07 {
    pub base: __base_1_9e50,
}

impl __dtor_1e07 {
    #[inline]
    pub unsafe fn new_in_place_index_t_3(p1: in_place_index_t_3, p2: *mut __Cr_vector_u16_afb8d) -> Self {
        Self { base: __base_1_9e50::new_3_vector_u16(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __base_1_9e50::new_0_ElementOfImplCorpusType(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self { Self { base: __base_1_9e50::new(p1) } }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2(this: *mut Self, p1: in_place_index_t_2, p2: *mut list_tuple_i8) {
        __base_1_9e50::ctor_2_list_tuple_i8(this as *mut __base_1_9e50, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_index_t_1, p2: *mut list_ff33) {
        __base_1_9e50::ctor_1_9f1e(this as *mut __base_1_9e50, p1, p2);
    }

    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !__base_1_9e50::valueless_by_exception(this as *const __base_1_9e50) {
            __visitation___base::__visit_alt_Lambda_50fd(&mut __dtor_1e07___destroy_Lambda { _empty: 0 }, this);
        }
        (*this).base.__index = 255;
    }
}

impl __dtor_1e07___destroy_Lambda {
    #[inline]
    pub unsafe fn call_f6f8(this: *const Self, __alt: *mut __alt_1_82e1) { __alt_1_82e1::dtor(__alt); }

    #[inline]
    pub unsafe fn call___alt_2_list_tuple_i8(this: *const Self, __alt: *mut __alt_2_list_tuple_i8) {
        __alt_2_list_tuple_i8::dtor(__alt);
    }

    #[inline]
    pub unsafe fn call___alt_3_vector_u16(this: *const Self, __alt: *mut __alt_3_vector_u16) {
        __alt_3_vector_u16::dtor(__alt);
    }
}

impl __dtor_1e07 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::__destroy(this);
        __base_1_9e50::dtor(this as *mut __base_1_9e50);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_c774 {
    pub base: __base_1_monostate_dce1,
}

impl __dtor_c774 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0) -> Self {
        Self { base: __base_1_monostate_dce1::new_0(p1) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_0_monostate_ref(p1: in_place_index_t_0, p2: monostate) -> Self {
        Self { base: __base_1_monostate_dce1::new_0_monostate(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: *mut vector_ASTNode) -> Self {
        Self { base: __base_1_monostate_dce1::new_2_vector_ASTNode(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut vector_Edge) -> Self {
        Self { base: __base_1_monostate_dce1::new_1_vector_Edge(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self { Self { base: __base_1_monostate_dce1::new(p1) } }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_index_t_2, p2: *mut vector_ASTNode) {
        __base_1_monostate_dce1::ctor_2_vector_ASTNode_ref(this as *mut __base_1_monostate_dce1, p1, p2);
    }

    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !__base_1_monostate_dce1::valueless_by_exception(this as *const __base_1_monostate_dce1) {
            __visitation___base::__visit_alt_Lambda_7037(&mut __dtor_c774___destroy_Lambda { _empty: 0 }, this);
        }
        (*this).base.__index = 255;
    }
}

impl __dtor_c774___destroy_Lambda {
    #[inline]
    pub unsafe fn call___alt_1_vector_Edge(this: *const Self, __alt: *mut __alt_1_vector_Edge) {
        __alt_1_vector_Edge::dtor(__alt);
    }

    #[inline]
    pub unsafe fn call___alt_2_vector_ASTNode(this: *const Self, __alt: *mut __alt_2_vector_ASTNode) {
        __alt_2_vector_ASTNode::dtor(__alt);
    }
}

impl __dtor_c774 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::__destroy(this);
        __base_1_monostate_dce1::dtor(this as *mut __base_1_monostate_dce1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_a2b8 {
    pub base: __base_1_monostate_a896,
}

impl __dtor_a2b8 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0) -> Self {
        Self { base: __base_1_monostate_a896::new_0(p1) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: f64) -> Self {
        Self { base: __base_1_monostate_a896::new_2_f64(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: usize) -> Self {
        Self { base: __base_1_monostate_a896::new_1_usize(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self { Self { base: __base_1_monostate_a896::new(p1) } }

    #[inline]
    pub unsafe fn __variant_detail_ctor_in_place_index_t_3_string_ref_c7b58(
        this: *mut Self,
        p1: in_place_index_t_3,
        p2: *const string,
    ) {
        __base_1_monostate_a896::ctor_3_string_ref(this as *mut __base_1_monostate_a896, p1, p2);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_in_place_index_t_3_string_ref_10a80(
        this: *mut Self,
        p1: in_place_index_t_3,
        p2: *mut string,
    ) {
        __base_1_monostate_a896::ctor_3_string(this as *mut __base_1_monostate_a896, p1, p2);
    }

    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !__base_1_monostate_a896::valueless_by_exception(this as *const __base_1_monostate_a896) {
            __visitation___base::__visit_alt_Lambda_fd95(&mut __dtor_a2b8___destroy_Lambda { _empty: 0 }, this);
        }
        (*this).base.__index = 255;
    }
}

impl __dtor_a2b8___destroy_Lambda {
    #[inline]
    pub unsafe fn call___alt_3_string(this: *const Self, __alt: *mut __alt_3_string) { __alt_3_string::dtor(__alt); }

    #[inline]
    pub unsafe fn call___alt_4_vector_IRObject(this: *const Self, __alt: *mut __alt_4_vector_IRObject) {
        __alt_4_vector_IRObject::dtor(__alt);
    }
}

impl __dtor_a2b8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::__destroy(this);
        __base_1_monostate_a896::dtor(this as *mut __base_1_monostate_a896);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_a1fa {
    pub base: __base_1_2ded,
}

impl __dtor_a1fa {
    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: *mut tuple_07ea) -> Self {
        Self { base: __base_1_2ded::new_2_8db8(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self { Self { base: __base_1_2ded::new(p1) } }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_index_t_0, p2: *mut tuple_4b37) {
        __base_1_2ded::ctor_0_b3a4(this as *mut __base_1_2ded, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1(this: *mut Self, p1: in_place_index_t_1, p2: *mut tuple_a178) {
        __base_1_2ded::ctor_1_c86f(this as *mut __base_1_2ded, p1, p2);
    }

    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !__base_1_2ded::valueless_by_exception(this as *const __base_1_2ded) {
            __visitation___base::__visit_alt_Lambda_1c8c(&mut __dtor_a1fa___destroy_Lambda { _empty: 0 }, this);
        }
        (*this).base.__index = 255;
    }
}

impl __dtor_a1fa___destroy_Lambda {
    #[inline]
    pub unsafe fn call_5f17(this: *const Self, __alt: *mut __alt_0_1c6f) { __alt_0_1c6f::dtor(__alt); }

    #[inline]
    pub unsafe fn call_f640(this: *const Self, __alt: *mut __alt_1_67f6) { __alt_1_67f6::dtor(__alt); }
}

impl __dtor_a1fa {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::__destroy(this);
        __base_1_2ded::dtor(this as *mut __base_1_2ded);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_7f1e {
    pub base: __base_1_9fc3,
}

impl __dtor_7f1e {
    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self { Self { base: __base_1_9fc3::new(p1) } }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_index_t_0, p2: *mut tuple_7018) {
        __base_1_9fc3::ctor_0_02d1(this as *mut __base_1_9fc3, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1(this: *mut Self, p1: in_place_index_t_1, p2: *mut tuple_7018) {
        __base_1_9fc3::ctor_1_b3c4(this as *mut __base_1_9fc3, p1, p2);
    }

    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !__base_1_9fc3::valueless_by_exception(this as *const __base_1_9fc3) {
            __visitation___base::__visit_alt_Lambda_7d2b(&mut __dtor_7f1e___destroy_Lambda { _empty: 0 }, this);
        }
        (*this).base.__index = 255;
    }
}

impl __dtor_7f1e___destroy_Lambda {
    #[inline]
    pub unsafe fn call_7a7d(this: *const Self, __alt: *mut __alt_0_9e94) { __alt_0_9e94::dtor(__alt); }

    #[inline]
    pub unsafe fn call_d6cd(this: *const Self, __alt: *mut __alt_1_8647) { __alt_1_8647::dtor(__alt); }
}

impl __dtor_7f1e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::__destroy(this);
        __base_1_9fc3::dtor(this as *mut __base_1_9fc3);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_4298 {
    pub base: __base_1_FunctionType_a40a,
}

impl __dtor_4298 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut FunctionType) -> Self {
        Self { base: __base_1_FunctionType_a40a::new_0_FunctionType(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: *mut ArrayType) -> Self {
        Self { base: __base_1_FunctionType_a40a::new_2_ArrayType(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut StructType) -> Self {
        Self { base: __base_1_FunctionType_a40a::new_1_StructType(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self { Self { base: __base_1_FunctionType_a40a::new(p1) } }

    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !__base_1_FunctionType_a40a::valueless_by_exception(this as *const __base_1_FunctionType_a40a) {
            __visitation___base::__visit_alt_Lambda_538b(&mut __dtor_4298___destroy_Lambda { _empty: 0 }, this);
        }
        (*this).base.__index = 255;
    }
}

impl __dtor_4298___destroy_Lambda {
    #[inline]
    pub unsafe fn call___alt_0_FunctionType(this: *const Self, __alt: *mut __alt_0_FunctionType) {
        __alt_0_FunctionType::dtor(__alt);
    }

    #[inline]
    pub unsafe fn call___alt_1_StructType(this: *const Self, __alt: *mut __alt_1_StructType) {
        __alt_1_StructType::dtor(__alt);
    }
}

impl __dtor_4298 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::__destroy(this);
        __base_1_FunctionType_a40a::dtor(this as *mut __base_1_FunctionType_a40a);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_3463 {
    pub base: __dtor_fdc2,
}

impl __ctor_3463 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: i8) -> Self { Self { base: __dtor_fdc2::new(p1, p2) } }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __dtor_fdc2::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_7157 {
    pub base: __dtor_f6f8,
}

impl __ctor_7157 {
    #[inline]
    pub unsafe fn new_in_place_index_t_3(p1: in_place_index_t_3, p2: *mut CopyableAny) -> Self {
        Self { base: __dtor_f6f8::new_in_place_index_t_3(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut CopyableAny) -> Self {
        Self { base: __dtor_f6f8::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: *mut CopyableAny) -> Self {
        Self { base: __dtor_f6f8::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut CopyableAny) -> Self {
        Self { base: __dtor_f6f8::new_in_place_index_t_1(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self { Self { base: __dtor_f6f8::new(p1) } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __dtor_f6f8::dtor(this as *mut __dtor_f6f8); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_5be1 {
    pub base: __dtor_960c,
}

impl __ctor_5be1 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut CopyableAny) -> Self {
        Self { base: __dtor_960c::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self { Self { base: __dtor_960c::new(p1) } }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2(
        this: *mut Self,
        p1: in_place_index_t_2,
        p2: *mut tuple_list_tuple_string_CopyableAny,
    ) {
        __dtor_960c::ctor_in_place_index_t_2(this as *mut __dtor_960c, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_index_t_1, p2: *mut tuple_list_CopyableAny) {
        __dtor_960c::ctor(this as *mut __dtor_960c, p1, p2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __dtor_960c::dtor(this as *mut __dtor_960c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_97bb {
    pub base: __dtor_a1b8,
}

impl __ctor_97bb {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __dtor_a1b8::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_2, p2: *mut tuple_cefd) -> Self { Self { base: __dtor_a1b8::new(p1, p2) } }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __dtor_a1b8::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_e681 {
    pub base: __dtor_3643,
}

impl __ctor_e681 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __dtor_3643::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: i32) -> Self { Self { base: __dtor_3643::new(p1, p2) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_d71c {
    pub base: __dtor_5dd9,
}

impl __ctor_d71c {
    #[inline]
    pub unsafe fn new_in_place_index_t_3(p1: in_place_index_t_3, p2: *mut vector_u8) -> Self {
        Self { base: __dtor_5dd9::new_in_place_index_t_3(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __dtor_5dd9::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self { Self { base: __dtor_5dd9::new(p1) } }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2(this: *mut Self, p1: in_place_index_t_2, p2: *mut list_tuple_i8) {
        __dtor_5dd9::ctor_in_place_index_t_2(this as *mut __dtor_5dd9, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_index_t_1, p2: *mut list_ff33) {
        __dtor_5dd9::ctor(this as *mut __dtor_5dd9, p1, p2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __dtor_5dd9::dtor(this as *mut __dtor_5dd9); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_9966 {
    pub base: __dtor_1e07,
}

impl __ctor_9966 {
    #[inline]
    pub unsafe fn new_in_place_index_t_3(p1: in_place_index_t_3, p2: *mut __Cr_vector_u16_afb8d) -> Self {
        Self { base: __dtor_1e07::new_in_place_index_t_3(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __dtor_1e07::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self { Self { base: __dtor_1e07::new(p1) } }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2(this: *mut Self, p1: in_place_index_t_2, p2: *mut list_tuple_i8) {
        __dtor_1e07::ctor_in_place_index_t_2(this as *mut __dtor_1e07, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_index_t_1, p2: *mut list_ff33) {
        __dtor_1e07::ctor(this as *mut __dtor_1e07, p1, p2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __dtor_1e07::dtor(this as *mut __dtor_1e07); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_b05d {
    pub base: __dtor_3411,
}

impl __ctor_b05d {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __dtor_3411::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: u32) -> Self { Self { base: __dtor_3411::new(p1, p2) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor___traits_ExitCodeT_SignalT {
    pub base: __dtor___traits_ExitCodeT_SignalT_0,
}

impl __ctor___traits_ExitCodeT_SignalT {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: ExitCodeT) -> Self {
        Self { base: __dtor___traits_ExitCodeT_SignalT_0::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: SignalT) -> Self {
        Self { base: __dtor___traits_ExitCodeT_SignalT_0::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_aca6 {
    pub base: __dtor_c774,
}

impl __ctor_aca6 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0) -> Self {
        Self { base: __dtor_c774::new_in_place_index_t_0(p1) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_0_monostate_ref(p1: in_place_index_t_0, p2: monostate) -> Self {
        Self { base: __dtor_c774::new_in_place_index_t_0_monostate_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: *mut vector_ASTNode) -> Self {
        Self { base: __dtor_c774::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut vector_Edge) -> Self {
        Self { base: __dtor_c774::new_in_place_index_t_1(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self { Self { base: __dtor_c774::new(p1) } }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_index_t_2, p2: *mut vector_ASTNode) {
        __dtor_c774::ctor(this as *mut __dtor_c774, p1, p2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __dtor_c774::dtor(this as *mut __dtor_c774); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_fefc {
    pub base: __dtor_a2b8,
}

impl __ctor_fefc {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0) -> Self {
        Self { base: __dtor_a2b8::new_in_place_index_t_0(p1) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: f64) -> Self {
        Self { base: __dtor_a2b8::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: usize) -> Self {
        Self { base: __dtor_a2b8::new_in_place_index_t_1(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self { Self { base: __dtor_a2b8::new(p1) } }

    #[inline]
    pub unsafe fn __variant_detail_ctor_in_place_index_t_3_string_ref_5df33(
        this: *mut Self,
        p1: in_place_index_t_3,
        p2: *const string,
    ) {
        __dtor_a2b8::__variant_detail_ctor_in_place_index_t_3_string_ref_c7b58(this as *mut __dtor_a2b8, p1, p2);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_in_place_index_t_3_string_ref_982e9(
        this: *mut Self,
        p1: in_place_index_t_3,
        p2: *mut string,
    ) {
        __dtor_a2b8::__variant_detail_ctor_in_place_index_t_3_string_ref_10a80(this as *mut __dtor_a2b8, p1, p2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __dtor_a2b8::dtor(this as *mut __dtor_a2b8); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_b1e3 {
    pub base: __dtor_4674,
}

impl __ctor_b1e3 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: tuple_ElementOfImplCorpusType) -> Self {
        Self { base: __dtor_4674::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut tuple_7caf) -> Self { Self { base: __dtor_4674::new(p1, p2) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_659e {
    pub base: __dtor_a1fa,
}

impl __ctor_659e {
    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: *mut tuple_07ea) -> Self {
        Self { base: __dtor_a1fa::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self { Self { base: __dtor_a1fa::new(p1) } }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_index_t_0, p2: *mut tuple_4b37) {
        __dtor_a1fa::ctor(this as *mut __dtor_a1fa, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1(this: *mut Self, p1: in_place_index_t_1, p2: *mut tuple_a178) {
        __dtor_a1fa::ctor_in_place_index_t_1(this as *mut __dtor_a1fa, p1, p2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __dtor_a1fa::dtor(this as *mut __dtor_a1fa); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_9bd8 {
    pub base: __dtor_7f1e,
}

impl __ctor_9bd8 {
    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self { Self { base: __dtor_7f1e::new(p1) } }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_index_t_0, p2: *mut tuple_7018) {
        __dtor_7f1e::ctor(this as *mut __dtor_7f1e, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1(this: *mut Self, p1: in_place_index_t_1, p2: *mut tuple_7018) {
        __dtor_7f1e::ctor_in_place_index_t_1(this as *mut __dtor_7f1e, p1, p2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __dtor_7f1e::dtor(this as *mut __dtor_7f1e); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_c2d8 {
    pub base: __dtor_6a13,
}

impl __ctor_c2d8 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: *mut tuple_8365) -> Self { Self { base: __dtor_6a13::new(p1, p2) } }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: tuple_tuple_ElementOfImplCorpusType) -> Self {
        Self { base: __dtor_6a13::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor___traits_Flag_Flag {
    pub base: __dtor___traits_Flag_Flag_0,
}

impl __ctor___traits_Flag_Flag {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: Flag) -> Self {
        Self { base: __dtor___traits_Flag_Flag_0::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: Flag) -> Self {
        Self { base: __dtor___traits_Flag_Flag_0::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor___traits_GenericKind_u32 {
    pub base: __dtor___traits_GenericKind_u32_0,
}

impl __ctor___traits_GenericKind_u32 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: GenericKind) -> Self {
        Self { base: __dtor___traits_GenericKind_u32_0::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: u32) -> Self {
        Self { base: __dtor___traits_GenericKind_u32_0::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_c3ab {
    pub base: __dtor_4298,
}

impl __ctor_c3ab {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut FunctionType) -> Self {
        Self { base: __dtor_4298::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: *mut ArrayType) -> Self {
        Self { base: __dtor_4298::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut StructType) -> Self {
        Self { base: __dtor_4298::new_in_place_index_t_1(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self { Self { base: __dtor_4298::new(p1) } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __dtor_4298::dtor(this as *mut __dtor_4298); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor___traits_NumType_RefType {
    pub base: __dtor___traits_NumType_RefType_0,
}

impl __ctor___traits_NumType_RefType {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: NumType) -> Self {
        Self { base: __dtor___traits_NumType_RefType_0::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut RefType) -> Self {
        Self { base: __dtor___traits_NumType_RefType_0::new_in_place_index_t_1(p1, p2) }
    }
}

impl __ctor_7157 {
    #[inline]
    pub unsafe fn __generic_construct_05c6(__lhs: *mut Self, __rhs: *const __copy_constructor_20b5) {
        __dtor_f6f8::__destroy(__lhs as *mut __dtor_f6f8);
        if !__base_1_CopyableAny_c312::valueless_by_exception(&raw const (*__rhs).base.base.base.base) {
            let rhs_index = __base_1_CopyableAny_c312::index(&raw const (*__rhs).base.base.base.base);
            __visitation___base::__visit_alt_at_Lambda_987e(
                rhs_index,
                &mut __ctor_7157___generic_construct_05c6_Lambda { __lhs },
                __rhs,
            );
            (*__lhs).base.base.__index = rhs_index as u8;
        }
    }

    #[inline]
    pub unsafe fn __generic_construct_bcd9(__lhs: *mut Self, __rhs: *mut __move_constructor_b5ca) {
        __dtor_f6f8::__destroy(__lhs as *mut __dtor_f6f8);
        if !__base_1_CopyableAny_c312::valueless_by_exception(&raw const (*__rhs).base.base.base) {
            let rhs_index = __base_1_CopyableAny_c312::index(&raw const (*__rhs).base.base.base);
            __visitation___base::__visit_alt_at_Lambda_f326(
                rhs_index,
                &mut __ctor_7157___generic_construct_bcd9_Lambda { __lhs },
                __rhs,
            );
            (*__lhs).base.base.__index = rhs_index as u8;
        }
    }
}

impl __ctor_5be1 {
    #[inline]
    pub unsafe fn __generic_construct_7c08(__lhs: *mut Self, __rhs: *const __copy_constructor_6586) {
        __dtor_960c::__destroy(__lhs as *mut __dtor_960c);
        if !__base_1_CopyableAny_5146::valueless_by_exception(&raw const (*__rhs).base.base.base.base) {
            let rhs_index = __base_1_CopyableAny_5146::index(&raw const (*__rhs).base.base.base.base);
            __visitation___base::__visit_alt_at_Lambda_f703(
                rhs_index,
                &mut __ctor_5be1___generic_construct_7c08_Lambda { __lhs },
                __rhs,
            );
            (*__lhs).base.base.__index = rhs_index as u8;
        }
    }

    #[inline]
    pub unsafe fn __generic_construct_2e81(__lhs: *mut Self, __rhs: *mut __move_constructor_d4c0) {
        __dtor_960c::__destroy(__lhs as *mut __dtor_960c);
        if !__base_1_CopyableAny_5146::valueless_by_exception(&raw const (*__rhs).base.base.base) {
            let rhs_index = __base_1_CopyableAny_5146::index(&raw const (*__rhs).base.base.base);
            __visitation___base::__visit_alt_at_Lambda_3fc4(
                rhs_index,
                &mut __ctor_5be1___generic_construct_2e81_Lambda { __lhs },
                __rhs,
            );
            (*__lhs).base.base.__index = rhs_index as u8;
        }
    }
}

impl __ctor_d71c {
    #[inline]
    pub unsafe fn __generic_construct_c408(__lhs: *mut Self, __rhs: *const __copy_constructor_acda) {
        __dtor_5dd9::__destroy(__lhs as *mut __dtor_5dd9);
        if !__base_1_49a7::valueless_by_exception(&raw const (*__rhs).base.base.base.base) {
            let rhs_index = __base_1_49a7::index(&raw const (*__rhs).base.base.base.base);
            __visitation___base::__visit_alt_at_Lambda_1ebe(
                rhs_index,
                &mut __ctor_d71c___generic_construct_c408_Lambda { __lhs },
                __rhs,
            );
            (*__lhs).base.base.__index = rhs_index as u8;
        }
    }

    #[inline]
    pub unsafe fn __generic_construct_ea7e(__lhs: *mut Self, __rhs: *mut __move_constructor_0e68) {
        __dtor_5dd9::__destroy(__lhs as *mut __dtor_5dd9);
        if !__base_1_49a7::valueless_by_exception(&raw const (*__rhs).base.base.base) {
            let rhs_index = __base_1_49a7::index(&raw const (*__rhs).base.base.base);
            __visitation___base::__visit_alt_at_Lambda_f286(
                rhs_index,
                &mut __ctor_d71c___generic_construct_ea7e_Lambda { __lhs },
                __rhs,
            );
            (*__lhs).base.base.__index = rhs_index as u8;
        }
    }
}

impl __ctor_9966 {
    #[inline]
    pub unsafe fn __generic_construct_15e9(__lhs: *mut Self, __rhs: *const __copy_constructor_ba1f) {
        __dtor_1e07::__destroy(__lhs as *mut __dtor_1e07);
        if !__base_1_9e50::valueless_by_exception(&raw const (*__rhs).base.base.base.base) {
            let rhs_index = __base_1_9e50::index(&raw const (*__rhs).base.base.base.base);
            __visitation___base::__visit_alt_at_Lambda_c3dc(
                rhs_index,
                &mut __ctor_9966___generic_construct_15e9_Lambda { __lhs },
                __rhs,
            );
            (*__lhs).base.base.__index = rhs_index as u8;
        }
    }

    #[inline]
    pub unsafe fn __generic_construct_f2bf(__lhs: *mut Self, __rhs: *mut __move_constructor_2891) {
        __dtor_1e07::__destroy(__lhs as *mut __dtor_1e07);
        if !__base_1_9e50::valueless_by_exception(&raw const (*__rhs).base.base.base) {
            let rhs_index = __base_1_9e50::index(&raw const (*__rhs).base.base.base);
            __visitation___base::__visit_alt_at_Lambda_2466(
                rhs_index,
                &mut __ctor_9966___generic_construct_f2bf_Lambda { __lhs },
                __rhs,
            );
            (*__lhs).base.base.__index = rhs_index as u8;
        }
    }
}

impl __ctor_aca6 {
    #[inline]
    pub unsafe fn __generic_construct_9479(__lhs: *mut Self, __rhs: *const __copy_constructor_0c73) {
        __dtor_c774::__destroy(__lhs as *mut __dtor_c774);
        if !__base_1_monostate_dce1::valueless_by_exception(&raw const (*__rhs).base.base.base.base) {
            let rhs_index = __base_1_monostate_dce1::index(&raw const (*__rhs).base.base.base.base);
            __visitation___base::__visit_alt_at_Lambda_7c3d(
                rhs_index,
                &mut __ctor_aca6___generic_construct_9479_Lambda { __lhs },
                __rhs,
            );
            (*__lhs).base.base.__index = rhs_index as u8;
        }
    }

    #[inline]
    pub unsafe fn __generic_construct_1a17(__lhs: *mut Self, __rhs: *mut __move_constructor_5ebd) {
        __dtor_c774::__destroy(__lhs as *mut __dtor_c774);
        if !__base_1_monostate_dce1::valueless_by_exception(&raw const (*__rhs).base.base.base) {
            let rhs_index = __base_1_monostate_dce1::index(&raw const (*__rhs).base.base.base);
            __visitation___base::__visit_alt_at_Lambda_fd33(
                rhs_index,
                &mut __ctor_aca6___generic_construct_1a17_Lambda { __lhs },
                __rhs,
            );
            (*__lhs).base.base.__index = rhs_index as u8;
        }
    }
}

impl __ctor_fefc {
    #[inline]
    pub unsafe fn __generic_construct_9641(__lhs: *mut Self, __rhs: *const __copy_constructor_54cc) {
        __dtor_a2b8::__destroy(__lhs as *mut __dtor_a2b8);
        if !__base_1_monostate_a896::valueless_by_exception(&raw const (*__rhs).base.base.base.base) {
            let rhs_index = __base_1_monostate_a896::index(&raw const (*__rhs).base.base.base.base);
            __visitation___base::__visit_alt_at_Lambda_6450(
                rhs_index,
                &mut __ctor_fefc___generic_construct_9641_Lambda { __lhs },
                __rhs,
            );
            (*__lhs).base.base.__index = rhs_index as u8;
        }
    }

    #[inline]
    pub unsafe fn __generic_construct_30a9(__lhs: *mut Self, __rhs: *mut __move_constructor_507c) {
        __dtor_a2b8::__destroy(__lhs as *mut __dtor_a2b8);
        if !__base_1_monostate_a896::valueless_by_exception(&raw const (*__rhs).base.base.base) {
            let rhs_index = __base_1_monostate_a896::index(&raw const (*__rhs).base.base.base);
            __visitation___base::__visit_alt_at_Lambda_0853(
                rhs_index,
                &mut __ctor_fefc___generic_construct_30a9_Lambda { __lhs },
                __rhs,
            );
            (*__lhs).base.base.__index = rhs_index as u8;
        }
    }
}

impl __ctor_659e {
    #[inline]
    pub unsafe fn __generic_construct_db0e(__lhs: *mut Self, __rhs: *const __copy_constructor_6182) {
        __dtor_a1fa::__destroy(__lhs as *mut __dtor_a1fa);
        if !__base_1_2ded::valueless_by_exception(__rhs as *const __base_1_2ded) {
            let rhs_index = __base_1_2ded::index(__rhs as *const __base_1_2ded);
            __visitation___base::__visit_alt_at_Lambda_648c(
                rhs_index,
                &mut __ctor_659e___generic_construct_db0e_Lambda { __lhs },
                __rhs,
            );
            (*__lhs).base.base.__index = rhs_index as u8;
        }
    }

    #[inline]
    pub unsafe fn __generic_construct_e9f4(__lhs: *mut Self, __rhs: *mut __move_constructor_c3ad) {
        __dtor_a1fa::__destroy(__lhs as *mut __dtor_a1fa);
        if !__base_1_2ded::valueless_by_exception(__rhs as *const __base_1_2ded) {
            let rhs_index = __base_1_2ded::index(__rhs as *const __base_1_2ded);
            __visitation___base::__visit_alt_at_Lambda_2da6(
                rhs_index,
                &mut __ctor_659e___generic_construct_e9f4_Lambda { __lhs },
                __rhs,
            );
            (*__lhs).base.base.__index = rhs_index as u8;
        }
    }
}

impl __ctor_9bd8 {
    #[inline]
    pub unsafe fn __generic_construct_38be(__lhs: *mut Self, __rhs: *const __copy_constructor_822d) {
        __dtor_7f1e::__destroy(__lhs as *mut __dtor_7f1e);
        if !__base_1_9fc3::valueless_by_exception(&raw const (*__rhs).base.base.base.base) {
            let rhs_index = __base_1_9fc3::index(&raw const (*__rhs).base.base.base.base);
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
        __dtor_7f1e::__destroy(__lhs as *mut __dtor_7f1e);
        if !__base_1_9fc3::valueless_by_exception(&raw const (*__rhs).base.base.base) {
            let rhs_index = __base_1_9fc3::index(&raw const (*__rhs).base.base.base);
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
    pub unsafe fn __generic_construct_f304(__lhs: *mut Self, __rhs: *const __copy_constructor_bb85) {
        __dtor_4298::__destroy(__lhs as *mut __dtor_4298);
        if !__base_1_FunctionType_a40a::valueless_by_exception(&raw const (*__rhs).base.base.base.base) {
            let rhs_index = __base_1_FunctionType_a40a::index(&raw const (*__rhs).base.base.base.base);
            __visitation___base::__visit_alt_at_Lambda_38c8(
                rhs_index,
                &mut __ctor_c3ab___generic_construct_f304_Lambda { __lhs },
                __rhs,
            );
            (*__lhs).base.base.__index = rhs_index as u8;
        }
    }

    #[inline]
    pub unsafe fn __generic_construct_7013(__lhs: *mut Self, __rhs: *mut __move_constructor_e406) {
        __dtor_4298::__destroy(__lhs as *mut __dtor_4298);
        if !__base_1_FunctionType_a40a::valueless_by_exception(&raw const (*__rhs).base.base.base) {
            let rhs_index = __base_1_FunctionType_a40a::index(&raw const (*__rhs).base.base.base);
            __visitation___base::__visit_alt_at_Lambda_02e2(
                rhs_index,
                &mut __ctor_c3ab___generic_construct_7013_Lambda { __lhs },
                __rhs,
            );
            (*__lhs).base.base.__index = rhs_index as u8;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_fefc___generic_construct_9641_Lambda {
    pub __lhs: *mut __ctor_fefc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_fefc___generic_construct_30a9_Lambda {
    pub __lhs: *mut __ctor_fefc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_659e___generic_construct_e9f4_Lambda {
    pub __lhs: *mut __ctor_659e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_659e___generic_construct_db0e_Lambda {
    pub __lhs: *mut __ctor_659e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_d71c___generic_construct_c408_Lambda {
    pub __lhs: *mut __ctor_d71c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_d71c___generic_construct_ea7e_Lambda {
    pub __lhs: *mut __ctor_d71c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_aca6___generic_construct_1a17_Lambda {
    pub __lhs: *mut __ctor_aca6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_aca6___generic_construct_9479_Lambda {
    pub __lhs: *mut __ctor_aca6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_9966___generic_construct_15e9_Lambda {
    pub __lhs: *mut __ctor_9966,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_9966___generic_construct_f2bf_Lambda {
    pub __lhs: *mut __ctor_9966,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_7157___generic_construct_05c6_Lambda {
    pub __lhs: *mut __ctor_7157,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_7157___generic_construct_bcd9_Lambda {
    pub __lhs: *mut __ctor_7157,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_5be1___generic_construct_7c08_Lambda {
    pub __lhs: *mut __ctor_5be1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_5be1___generic_construct_2e81_Lambda {
    pub __lhs: *mut __ctor_5be1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_c3ab___generic_construct_7013_Lambda {
    pub __lhs: *mut __ctor_c3ab,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_c3ab___generic_construct_f304_Lambda {
    pub __lhs: *mut __ctor_c3ab,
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
    pub unsafe fn call___alt_0_CopyableAny_ref(this: *const Self, __rhs_alt: *const __alt_0_CopyableAny) {
        __construct_at_1663(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_0,
            &raw const (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call___alt_1_CopyableAny_ref(this: *const Self, __rhs_alt: *const __alt_1_CopyableAny) {
        __construct_at_89ca(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_1,
            &raw const (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call___alt_2_CopyableAny_ref(this: *const Self, __rhs_alt: *const __alt_2_CopyableAny) {
        __construct_at_8653(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_2,
            &raw const (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call___alt_3_CopyableAny_ref(this: *const Self, __rhs_alt: *const __alt_3_CopyableAny) {
        __construct_at_a24e(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_3,
            &raw const (*__rhs_alt).__value,
        );
    }
}

impl __ctor_7157___generic_construct_bcd9_Lambda {
    #[inline]
    pub unsafe fn call___alt_0_CopyableAny(this: *const Self, __rhs_alt: *mut __alt_0_CopyableAny) {
        __construct_at_cc91(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_0,
            &raw mut (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call___alt_1_CopyableAny(this: *const Self, __rhs_alt: *mut __alt_1_CopyableAny) {
        __construct_at_885e(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_1,
            &raw mut (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call___alt_2_CopyableAny(this: *const Self, __rhs_alt: *mut __alt_2_CopyableAny) {
        __construct_at_d27d(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_2,
            &raw mut (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call___alt_3_CopyableAny(this: *const Self, __rhs_alt: *mut __alt_3_CopyableAny) {
        __construct_at_afce(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_3,
            &raw mut (*__rhs_alt).__value,
        );
    }
}

impl __ctor_5be1___generic_construct_7c08_Lambda {
    #[inline]
    pub unsafe fn call___alt_0_CopyableAny_ref(this: *const Self, __rhs_alt: *const __alt_0_CopyableAny) {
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
    pub unsafe fn call___alt_0_CopyableAny(this: *const Self, __rhs_alt: *mut __alt_0_CopyableAny) {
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
    pub unsafe fn call_db60(this: *const Self, __rhs_alt: __alt_0_ElementOfImplCorpusType) {
        __construct_at_58c7(&raw mut (*(*this).__lhs).base.base.__data, in_place_index_0, __rhs_alt.__value);
    }

    #[inline]
    pub unsafe fn call_c706(this: *const Self, __rhs_alt: *const __alt_1_82e1) {
        __construct_at_a498(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_1,
            &raw const (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call___alt_2_list_tuple_i8_ref(this: *const Self, __rhs_alt: *const __alt_2_list_tuple_i8) {
        __construct_at_5c2b(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_2,
            &raw const (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call___alt_3_vector_u8_ref(this: *const Self, __rhs_alt: *const __alt_3_vector_u8) {
        __construct_at_2ef6(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_3,
            &raw const (*__rhs_alt).__value,
        );
    }
}

impl __ctor_d71c___generic_construct_ea7e_Lambda {
    #[inline]
    pub unsafe fn call___alt_0_ElementOfImplCorpusType(this: *const Self, __rhs_alt: __alt_0_ElementOfImplCorpusType) {
        __construct_at_74d2(&raw mut (*(*this).__lhs).base.base.__data, in_place_index_0, __rhs_alt.__value);
    }

    #[inline]
    pub unsafe fn call_87d1(this: *const Self, __rhs_alt: *mut __alt_1_82e1) {
        __construct_at_0ebd(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_1,
            &raw mut (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call___alt_2_list_tuple_i8(this: *const Self, __rhs_alt: *mut __alt_2_list_tuple_i8) {
        __construct_at_5ea9(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_2,
            &raw mut (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call___alt_3_vector_u8(this: *const Self, __rhs_alt: *mut __alt_3_vector_u8) {
        __construct_at_9ef7(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_3,
            &raw mut (*__rhs_alt).__value,
        );
    }
}

impl __ctor_9966___generic_construct_15e9_Lambda {
    #[inline]
    pub unsafe fn call_519c(this: *const Self, __rhs_alt: __alt_0_ElementOfImplCorpusType) {
        __construct_at_0506(&raw mut (*(*this).__lhs).base.base.__data, in_place_index_0, __rhs_alt.__value);
    }

    #[inline]
    pub unsafe fn call_5201(this: *const Self, __rhs_alt: *const __alt_1_82e1) {
        __construct_at_d518(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_1,
            &raw const (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call___alt_2_list_tuple_i8_ref(this: *const Self, __rhs_alt: *const __alt_2_list_tuple_i8) {
        __construct_at_c7c3(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_2,
            &raw const (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call___alt_3_vector_u16_ref(this: *const Self, __rhs_alt: *const __alt_3_vector_u16) {
        __construct_at_10cd(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_3,
            &raw const (*__rhs_alt).__value,
        );
    }
}

impl __ctor_9966___generic_construct_f2bf_Lambda {
    #[inline]
    pub unsafe fn call___alt_0_ElementOfImplCorpusType(this: *const Self, __rhs_alt: __alt_0_ElementOfImplCorpusType) {
        __construct_at_7e44(&raw mut (*(*this).__lhs).base.base.__data, in_place_index_0, __rhs_alt.__value);
    }

    #[inline]
    pub unsafe fn call_5bdc(this: *const Self, __rhs_alt: *mut __alt_1_82e1) {
        __construct_at_32aa(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_1,
            &raw mut (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call___alt_2_list_tuple_i8(this: *const Self, __rhs_alt: *mut __alt_2_list_tuple_i8) {
        __construct_at_8c86(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_2,
            &raw mut (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call___alt_3_vector_u16(this: *const Self, __rhs_alt: *mut __alt_3_vector_u16) {
        __construct_at_f71f(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_3,
            &raw mut (*__rhs_alt).__value,
        );
    }
}

impl __ctor_aca6___generic_construct_9479_Lambda {
    #[inline]
    pub unsafe fn call___alt_0_monostate_ref(this: *const Self, __rhs_alt: __alt_0_monostate) {
        __construct_at_3384(&raw mut (*(*this).__lhs).base.base.__data, in_place_index_0, __rhs_alt.__value);
    }

    #[inline]
    pub unsafe fn call___alt_1_vector_Edge_ref(this: *const Self, __rhs_alt: *const __alt_1_vector_Edge) {
        __construct_at_a033(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_1,
            &raw const (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call___alt_2_vector_ASTNode_ref(this: *const Self, __rhs_alt: *const __alt_2_vector_ASTNode) {
        __construct_at_093f(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_2,
            &raw const (*__rhs_alt).__value,
        );
    }
}

impl __ctor_aca6___generic_construct_1a17_Lambda {
    #[inline]
    pub unsafe fn call___alt_0_monostate(this: *const Self, __rhs_alt: __alt_0_monostate) {
        __construct_at_a1dc(&raw mut (*(*this).__lhs).base.base.__data, in_place_index_0, __rhs_alt.__value);
    }

    #[inline]
    pub unsafe fn call___alt_1_vector_Edge(this: *const Self, __rhs_alt: *mut __alt_1_vector_Edge) {
        __construct_at_0fc9(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_1,
            &raw mut (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call___alt_2_vector_ASTNode(this: *const Self, __rhs_alt: *mut __alt_2_vector_ASTNode) {
        __construct_at_a9ef(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_2,
            &raw mut (*__rhs_alt).__value,
        );
    }
}

impl __ctor_fefc___generic_construct_9641_Lambda {
    #[inline]
    pub unsafe fn call___alt_0_monostate_ref(this: *const Self, __rhs_alt: __alt_0_monostate) {
        __construct_at_1faa(&raw mut (*(*this).__lhs).base.base.__data, in_place_index_0, __rhs_alt.__value);
    }

    #[inline]
    pub unsafe fn call___alt_1_usize_ref(this: *const Self, __rhs_alt: __alt_1_usize) {
        __construct_at_300c(&raw mut (*(*this).__lhs).base.base.__data, in_place_index_1, __rhs_alt.__value);
    }

    #[inline]
    pub unsafe fn call___alt_2_f64_ref(this: *const Self, __rhs_alt: __alt_2_f64) {
        __construct_at_20d1(&raw mut (*(*this).__lhs).base.base.__data, in_place_index_2, __rhs_alt.__value);
    }

    #[inline]
    pub unsafe fn call___alt_3_string_ref(this: *const Self, __rhs_alt: *const __alt_3_string) {
        __construct_at_3d2c(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_3,
            &raw const (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call___alt_4_vector_IRObject_ref(this: *const Self, __rhs_alt: *const __alt_4_vector_IRObject) {
        __construct_at_9e41(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_4,
            &raw const (*__rhs_alt).__value,
        );
    }
}

impl __ctor_fefc___generic_construct_30a9_Lambda {
    #[inline]
    pub unsafe fn call___alt_0_monostate(this: *const Self, __rhs_alt: __alt_0_monostate) {
        __construct_at_5db9(&raw mut (*(*this).__lhs).base.base.__data, in_place_index_0, __rhs_alt.__value);
    }

    #[inline]
    pub unsafe fn call___alt_1_usize(this: *const Self, __rhs_alt: __alt_1_usize) {
        __construct_at_93c1(&raw mut (*(*this).__lhs).base.base.__data, in_place_index_1, __rhs_alt.__value);
    }

    #[inline]
    pub unsafe fn call___alt_2_f64(this: *const Self, __rhs_alt: __alt_2_f64) {
        __construct_at_cb18(&raw mut (*(*this).__lhs).base.base.__data, in_place_index_2, __rhs_alt.__value);
    }

    #[inline]
    pub unsafe fn call___alt_3_string(this: *const Self, __rhs_alt: *mut __alt_3_string) {
        __construct_at_f65e(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_3,
            &raw mut (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call___alt_4_vector_IRObject(this: *const Self, __rhs_alt: *mut __alt_4_vector_IRObject) {
        __construct_at_c10f(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_4,
            &raw mut (*__rhs_alt).__value,
        );
    }
}

impl __ctor_659e___generic_construct_db0e_Lambda {
    #[inline]
    pub unsafe fn call_f6ff(this: *const Self, __rhs_alt: *const __alt_0_1c6f) {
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
    pub unsafe fn call_2b2a(this: *const Self, __rhs_alt: *mut __alt_0_1c6f) {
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
    pub unsafe fn call_3b62(this: *const Self, __rhs_alt: *const __alt_0_9e94) {
        __construct_at_6616(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_0,
            &raw const (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call_c125(this: *const Self, __rhs_alt: *const __alt_1_8647) {
        __construct_at_625f(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_1,
            &raw const (*__rhs_alt).__value,
        );
    }
}

impl __ctor_9bd8___generic_construct_0fa4_Lambda {
    #[inline]
    pub unsafe fn call_3c2b(this: *const Self, __rhs_alt: *mut __alt_0_9e94) {
        __construct_at_45ef(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_0,
            &raw mut (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call_7cd8(this: *const Self, __rhs_alt: *mut __alt_1_8647) {
        __construct_at_e0c2(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_1,
            &raw mut (*__rhs_alt).__value,
        );
    }
}

impl __ctor_c3ab___generic_construct_f304_Lambda {
    #[inline]
    pub unsafe fn call___alt_0_FunctionType_ref(this: *const Self, __rhs_alt: *const __alt_0_FunctionType) {
        __construct_at_04e7(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_0,
            &raw const (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call___alt_1_StructType_ref(this: *const Self, __rhs_alt: *const __alt_1_StructType) {
        __construct_at_84aa(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_1,
            &raw const (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call___alt_2_ArrayType_ref(this: *const Self, __rhs_alt: *const __alt_2_ArrayType) {
        __construct_at_92b6(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_2,
            &raw const (*__rhs_alt).__value,
        );
    }
}

impl __ctor_c3ab___generic_construct_7013_Lambda {
    #[inline]
    pub unsafe fn call___alt_0_FunctionType(this: *const Self, __rhs_alt: *mut __alt_0_FunctionType) {
        __construct_at_de23(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_0,
            &raw mut (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call___alt_1_StructType(this: *const Self, __rhs_alt: *mut __alt_1_StructType) {
        __construct_at_8122(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_1,
            &raw mut (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call___alt_2_ArrayType(this: *const Self, __rhs_alt: *mut __alt_2_ArrayType) {
        __construct_at_649d(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_2,
            &raw mut (*__rhs_alt).__value,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_1163 {
    pub base: __ctor_3463,
}

impl __move_constructor_1163 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: i8) -> Self { Self { base: __ctor_3463::new(p1, p2) } }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __ctor_3463::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_d10c {
    pub base: __ctor_97bb,
}

impl __move_constructor_d10c {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __ctor_97bb::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_2, p2: *mut tuple_cefd) -> Self { Self { base: __ctor_97bb::new(p1, p2) } }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __ctor_97bb::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_cfb5 {
    pub base: __ctor_e681,
}

impl __move_constructor_cfb5 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __ctor_e681::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: i32) -> Self { Self { base: __ctor_e681::new(p1, p2) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_cd7a {
    pub base: __ctor_b05d,
}

impl __move_constructor_cd7a {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __ctor_b05d::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: u32) -> Self { Self { base: __ctor_b05d::new(p1, p2) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor___traits_ExitCodeT_SignalT_0 {
    pub base: __ctor___traits_ExitCodeT_SignalT,
}

impl __move_constructor___traits_ExitCodeT_SignalT_0 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: ExitCodeT) -> Self {
        Self { base: __ctor___traits_ExitCodeT_SignalT::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: SignalT) -> Self {
        Self { base: __ctor___traits_ExitCodeT_SignalT::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_64fd {
    pub base: __ctor_b1e3,
}

impl __move_constructor_64fd {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: tuple_ElementOfImplCorpusType) -> Self {
        Self { base: __ctor_b1e3::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut tuple_7caf) -> Self { Self { base: __ctor_b1e3::new(p1, p2) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_38f9 {
    pub base: __ctor_c2d8,
}

impl __move_constructor_38f9 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: *mut tuple_8365) -> Self { Self { base: __ctor_c2d8::new(p1, p2) } }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: tuple_tuple_ElementOfImplCorpusType) -> Self {
        Self { base: __ctor_c2d8::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor___traits_Flag_Flag_0 {
    pub base: __ctor___traits_Flag_Flag,
}

impl __move_constructor___traits_Flag_Flag_0 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: Flag) -> Self {
        Self { base: __ctor___traits_Flag_Flag::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: Flag) -> Self {
        Self { base: __ctor___traits_Flag_Flag::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor___traits_GenericKind_u32_0 {
    pub base: __ctor___traits_GenericKind_u32,
}

impl __move_constructor___traits_GenericKind_u32_0 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: GenericKind) -> Self {
        Self { base: __ctor___traits_GenericKind_u32::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: u32) -> Self {
        Self { base: __ctor___traits_GenericKind_u32::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor___traits_NumType_RefType_0 {
    pub base: __ctor___traits_NumType_RefType,
}

impl __move_constructor___traits_NumType_RefType_0 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: NumType) -> Self {
        Self { base: __ctor___traits_NumType_RefType::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut RefType) -> Self {
        Self { base: __ctor___traits_NumType_RefType::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_b5ca {
    pub base: __ctor_7157,
}

impl __move_constructor_b5ca {
    #[inline]
    pub unsafe fn new_in_place_index_t_3(p1: in_place_index_t_3, p2: *mut CopyableAny) -> Self {
        Self { base: __ctor_7157::new_in_place_index_t_3(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut CopyableAny) -> Self {
        Self { base: __ctor_7157::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: *mut CopyableAny) -> Self {
        Self { base: __ctor_7157::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut CopyableAny) -> Self {
        Self { base: __ctor_7157::new_in_place_index_t_1(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self { Self { base: __ctor_7157::new(p1) } }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, __that: *mut Self) {
        let made_1 = Self::new(__valueless_t { _empty: 0 });
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 17usize);
        __ctor_7157::__generic_construct_bcd9(this as *mut __ctor_7157, __that);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __ctor_7157::dtor(this as *mut __ctor_7157); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_d4c0 {
    pub base: __ctor_5be1,
}

impl __move_constructor_d4c0 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut CopyableAny) -> Self {
        Self { base: __ctor_5be1::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self { Self { base: __ctor_5be1::new(p1) } }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2(
        this: *mut Self,
        p1: in_place_index_t_2,
        p2: *mut tuple_list_tuple_string_CopyableAny,
    ) {
        __ctor_5be1::ctor_in_place_index_t_2(this as *mut __ctor_5be1, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1(this: *mut Self, p1: in_place_index_t_1, p2: *mut tuple_list_CopyableAny) {
        __ctor_5be1::ctor(this as *mut __ctor_5be1, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, __that: *mut Self) {
        let made_1 = Self::new(__valueless_t { _empty: 0 });
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 25usize);
        __ctor_5be1::__generic_construct_2e81(this as *mut __ctor_5be1, __that);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __ctor_5be1::dtor(this as *mut __ctor_5be1); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_0e68 {
    pub base: __ctor_d71c,
}

impl __move_constructor_0e68 {
    #[inline]
    pub unsafe fn new_in_place_index_t_3(p1: in_place_index_t_3, p2: *mut vector_u8) -> Self {
        Self { base: __ctor_d71c::new_in_place_index_t_3(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __ctor_d71c::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self { Self { base: __ctor_d71c::new(p1) } }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2(this: *mut Self, p1: in_place_index_t_2, p2: *mut list_tuple_i8) {
        __ctor_d71c::ctor_in_place_index_t_2(this as *mut __ctor_d71c, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1(this: *mut Self, p1: in_place_index_t_1, p2: *mut list_ff33) {
        __ctor_d71c::ctor(this as *mut __ctor_d71c, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, __that: *mut Self) {
        let made_1 = Self::new(__valueless_t { _empty: 0 });
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 25usize);
        __ctor_d71c::__generic_construct_ea7e(this as *mut __ctor_d71c, __that);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __ctor_d71c::dtor(this as *mut __ctor_d71c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_2891 {
    pub base: __ctor_9966,
}

impl __move_constructor_2891 {
    #[inline]
    pub unsafe fn new_in_place_index_t_3(p1: in_place_index_t_3, p2: *mut __Cr_vector_u16_afb8d) -> Self {
        Self { base: __ctor_9966::new_in_place_index_t_3(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __ctor_9966::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self { Self { base: __ctor_9966::new(p1) } }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2(this: *mut Self, p1: in_place_index_t_2, p2: *mut list_tuple_i8) {
        __ctor_9966::ctor_in_place_index_t_2(this as *mut __ctor_9966, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1(this: *mut Self, p1: in_place_index_t_1, p2: *mut list_ff33) {
        __ctor_9966::ctor(this as *mut __ctor_9966, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, __that: *mut Self) {
        let made_1 = Self::new(__valueless_t { _empty: 0 });
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 25usize);
        __ctor_9966::__generic_construct_f2bf(this as *mut __ctor_9966, __that);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __ctor_9966::dtor(this as *mut __ctor_9966); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_5ebd {
    pub base: __ctor_aca6,
}

impl __move_constructor_5ebd {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0) -> Self {
        Self { base: __ctor_aca6::new_in_place_index_t_0(p1) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_0_monostate_ref(p1: in_place_index_t_0, p2: monostate) -> Self {
        Self { base: __ctor_aca6::new_in_place_index_t_0_monostate_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: *mut vector_ASTNode) -> Self {
        Self { base: __ctor_aca6::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut vector_Edge) -> Self {
        Self { base: __ctor_aca6::new_in_place_index_t_1(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self { Self { base: __ctor_aca6::new(p1) } }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2(this: *mut Self, p1: in_place_index_t_2, p2: *mut vector_ASTNode) {
        __ctor_aca6::ctor(this as *mut __ctor_aca6, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, __that: *mut Self) {
        let made_1 = Self::new(__valueless_t { _empty: 0 });
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 25usize);
        __ctor_aca6::__generic_construct_1a17(this as *mut __ctor_aca6, __that);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __ctor_aca6::dtor(this as *mut __ctor_aca6); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_507c {
    pub base: __ctor_fefc,
}

impl __move_constructor_507c {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0) -> Self {
        Self { base: __ctor_fefc::new_in_place_index_t_0(p1) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: f64) -> Self {
        Self { base: __ctor_fefc::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: usize) -> Self {
        Self { base: __ctor_fefc::new_in_place_index_t_1(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self { Self { base: __ctor_fefc::new(p1) } }

    #[inline]
    pub unsafe fn __variant_detail_ctor_in_place_index_t_3_string_ref_9c99a(
        this: *mut Self,
        p1: in_place_index_t_3,
        p2: *const string,
    ) {
        __ctor_fefc::__variant_detail_ctor_in_place_index_t_3_string_ref_5df33(this as *mut __ctor_fefc, p1, p2);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_in_place_index_t_3_string_ref_f44c2(
        this: *mut Self,
        p1: in_place_index_t_3,
        p2: *mut string,
    ) {
        __ctor_fefc::__variant_detail_ctor_in_place_index_t_3_string_ref_982e9(this as *mut __ctor_fefc, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, __that: *mut Self) {
        let made_1 = Self::new(__valueless_t { _empty: 0 });
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 25usize);
        __ctor_fefc::__generic_construct_30a9(this as *mut __ctor_fefc, __that);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __ctor_fefc::dtor(this as *mut __ctor_fefc); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_c3ad {
    pub base: __ctor_659e,
}

impl __move_constructor_c3ad {
    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: *mut tuple_07ea) -> Self {
        Self { base: __ctor_659e::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self { Self { base: __ctor_659e::new(p1) } }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_0(this: *mut Self, p1: in_place_index_t_0, p2: *mut tuple_4b37) {
        __ctor_659e::ctor(this as *mut __ctor_659e, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1(this: *mut Self, p1: in_place_index_t_1, p2: *mut tuple_a178) {
        __ctor_659e::ctor_in_place_index_t_1(this as *mut __ctor_659e, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, __that: *mut Self) {
        let made_1 = Self::new(__valueless_t { _empty: 0 });
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 73usize);
        __ctor_659e::__generic_construct_e9f4(this as *mut __ctor_659e, __that);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __ctor_659e::dtor(this as *mut __ctor_659e); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_b07c {
    pub base: __ctor_9bd8,
}

impl __move_constructor_b07c {
    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self { Self { base: __ctor_9bd8::new(p1) } }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_0(this: *mut Self, p1: in_place_index_t_0, p2: *mut tuple_7018) {
        __ctor_9bd8::ctor(this as *mut __ctor_9bd8, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1(this: *mut Self, p1: in_place_index_t_1, p2: *mut tuple_7018) {
        __ctor_9bd8::ctor_in_place_index_t_1(this as *mut __ctor_9bd8, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, __that: *mut Self) {
        let made_1 = Self::new(__valueless_t { _empty: 0 });
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 33usize);
        __ctor_9bd8::__generic_construct_0fa4(this as *mut __ctor_9bd8, __that);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __ctor_9bd8::dtor(this as *mut __ctor_9bd8); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_e406 {
    pub base: __ctor_c3ab,
}

impl __move_constructor_e406 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut FunctionType) -> Self {
        Self { base: __ctor_c3ab::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: *mut ArrayType) -> Self {
        Self { base: __ctor_c3ab::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut StructType) -> Self {
        Self { base: __ctor_c3ab::new_in_place_index_t_1(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self { Self { base: __ctor_c3ab::new(p1) } }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, __that: *mut Self) {
        let made_1 = Self::new(__valueless_t { _empty: 0 });
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 49usize);
        __ctor_c3ab::__generic_construct_7013(this as *mut __ctor_c3ab, __that);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __ctor_c3ab::dtor(this as *mut __ctor_c3ab); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_2dd0 {
    pub base: __move_constructor_1163,
}

impl __copy_constructor_2dd0 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: i8) -> Self { Self { base: __move_constructor_1163::new(p1, p2) } }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __move_constructor_1163::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_5668 {
    pub base: __move_constructor_d10c,
}

impl __copy_constructor_5668 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __move_constructor_d10c::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_2, p2: *mut tuple_cefd) -> Self {
        Self { base: __move_constructor_d10c::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __move_constructor_d10c::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_ebd4 {
    pub base: __move_constructor_cfb5,
}

impl __copy_constructor_ebd4 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __move_constructor_cfb5::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: i32) -> Self { Self { base: __move_constructor_cfb5::new(p1, p2) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_0042 {
    pub base: __move_constructor_cd7a,
}

impl __copy_constructor_0042 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __move_constructor_cd7a::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: u32) -> Self { Self { base: __move_constructor_cd7a::new(p1, p2) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor___traits_ExitCodeT_SignalT_0 {
    pub base: __move_constructor___traits_ExitCodeT_SignalT_0,
}

impl __copy_constructor___traits_ExitCodeT_SignalT_0 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: ExitCodeT) -> Self {
        Self { base: __move_constructor___traits_ExitCodeT_SignalT_0::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: SignalT) -> Self {
        Self { base: __move_constructor___traits_ExitCodeT_SignalT_0::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_1045 {
    pub base: __move_constructor_64fd,
}

impl __copy_constructor_1045 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: tuple_ElementOfImplCorpusType) -> Self {
        Self { base: __move_constructor_64fd::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut tuple_7caf) -> Self {
        Self { base: __move_constructor_64fd::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_440f {
    pub base: __move_constructor_38f9,
}

impl __copy_constructor_440f {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: *mut tuple_8365) -> Self {
        Self { base: __move_constructor_38f9::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: tuple_tuple_ElementOfImplCorpusType) -> Self {
        Self { base: __move_constructor_38f9::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor___traits_Flag_Flag_0 {
    pub base: __move_constructor___traits_Flag_Flag_0,
}

impl __copy_constructor___traits_Flag_Flag_0 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: Flag) -> Self {
        Self { base: __move_constructor___traits_Flag_Flag_0::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: Flag) -> Self {
        Self { base: __move_constructor___traits_Flag_Flag_0::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor___traits_GenericKind_u32_0 {
    pub base: __move_constructor___traits_GenericKind_u32_0,
}

impl __copy_constructor___traits_GenericKind_u32_0 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: GenericKind) -> Self {
        Self { base: __move_constructor___traits_GenericKind_u32_0::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: u32) -> Self {
        Self { base: __move_constructor___traits_GenericKind_u32_0::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor___traits_NumType_RefType_0 {
    pub base: __move_constructor___traits_NumType_RefType_0,
}

impl __copy_constructor___traits_NumType_RefType_0 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: NumType) -> Self {
        Self { base: __move_constructor___traits_NumType_RefType_0::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut RefType) -> Self {
        Self { base: __move_constructor___traits_NumType_RefType_0::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_20b5 {
    pub base: __move_constructor_b5ca,
}

impl __copy_constructor_20b5 {
    #[inline]
    pub unsafe fn new_in_place_index_t_3(p1: in_place_index_t_3, p2: *mut CopyableAny) -> Self {
        Self { base: __move_constructor_b5ca::new_in_place_index_t_3(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut CopyableAny) -> Self {
        Self { base: __move_constructor_b5ca::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: *mut CopyableAny) -> Self {
        Self { base: __move_constructor_b5ca::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut CopyableAny) -> Self {
        Self { base: __move_constructor_b5ca::new_in_place_index_t_1(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self { Self { base: __move_constructor_b5ca::new(p1) } }

    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_constructor_20b5_ref_98ea3(this: *mut Self, __that: *const Self) {
        let made_1 = Self::new(__valueless_t { _empty: 0 });
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 17usize);
        __ctor_7157::__generic_construct_05c6(&raw mut (*this).base.base, __that);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_constructor_20b5_ref_45d9f(this: *mut Self, p1: *mut Self) {
        __move_constructor_b5ca::ctor(this as *mut __move_constructor_b5ca, p1 as *mut __move_constructor_b5ca);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __move_constructor_b5ca::dtor(this as *mut __move_constructor_b5ca); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_6586 {
    pub base: __move_constructor_d4c0,
}

impl __copy_constructor_6586 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut CopyableAny) -> Self {
        Self { base: __move_constructor_d4c0::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self { Self { base: __move_constructor_d4c0::new(p1) } }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2(
        this: *mut Self,
        p1: in_place_index_t_2,
        p2: *mut tuple_list_tuple_string_CopyableAny,
    ) {
        __move_constructor_d4c0::ctor_in_place_index_t_2(this as *mut __move_constructor_d4c0, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1(this: *mut Self, p1: in_place_index_t_1, p2: *mut tuple_list_CopyableAny) {
        __move_constructor_d4c0::ctor_in_place_index_t_1(this as *mut __move_constructor_d4c0, p1, p2);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_constructor_6586_ref_3679d(this: *mut Self, __that: *const Self) {
        let made_1 = Self::new(__valueless_t { _empty: 0 });
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 25usize);
        __ctor_5be1::__generic_construct_7c08(&raw mut (*this).base.base, __that);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_constructor_6586_ref_24fa8(this: *mut Self, p1: *mut Self) {
        __move_constructor_d4c0::ctor(this as *mut __move_constructor_d4c0, p1 as *mut __move_constructor_d4c0);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __move_constructor_d4c0::dtor(this as *mut __move_constructor_d4c0); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_acda {
    pub base: __move_constructor_0e68,
}

impl __copy_constructor_acda {
    #[inline]
    pub unsafe fn new_in_place_index_t_3(p1: in_place_index_t_3, p2: *mut vector_u8) -> Self {
        Self { base: __move_constructor_0e68::new_in_place_index_t_3(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __move_constructor_0e68::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self { Self { base: __move_constructor_0e68::new(p1) } }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2(this: *mut Self, p1: in_place_index_t_2, p2: *mut list_tuple_i8) {
        __move_constructor_0e68::ctor_in_place_index_t_2(this as *mut __move_constructor_0e68, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1(this: *mut Self, p1: in_place_index_t_1, p2: *mut list_ff33) {
        __move_constructor_0e68::ctor_in_place_index_t_1(this as *mut __move_constructor_0e68, p1, p2);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_constructor_acda_ref_9c93e(this: *mut Self, __that: *const Self) {
        let made_1 = Self::new(__valueless_t { _empty: 0 });
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 25usize);
        __ctor_d71c::__generic_construct_c408(&raw mut (*this).base.base, __that);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_constructor_acda_ref_16061(this: *mut Self, p1: *mut Self) {
        __move_constructor_0e68::ctor(this as *mut __move_constructor_0e68, p1 as *mut __move_constructor_0e68);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __move_constructor_0e68::dtor(this as *mut __move_constructor_0e68); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_ba1f {
    pub base: __move_constructor_2891,
}

impl __copy_constructor_ba1f {
    #[inline]
    pub unsafe fn new_in_place_index_t_3(p1: in_place_index_t_3, p2: *mut __Cr_vector_u16_afb8d) -> Self {
        Self { base: __move_constructor_2891::new_in_place_index_t_3(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __move_constructor_2891::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self { Self { base: __move_constructor_2891::new(p1) } }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2(this: *mut Self, p1: in_place_index_t_2, p2: *mut list_tuple_i8) {
        __move_constructor_2891::ctor_in_place_index_t_2(this as *mut __move_constructor_2891, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1(this: *mut Self, p1: in_place_index_t_1, p2: *mut list_ff33) {
        __move_constructor_2891::ctor_in_place_index_t_1(this as *mut __move_constructor_2891, p1, p2);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_constructor_ba1f_ref_89ceb(this: *mut Self, __that: *const Self) {
        let made_1 = Self::new(__valueless_t { _empty: 0 });
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 25usize);
        __ctor_9966::__generic_construct_15e9(&raw mut (*this).base.base, __that);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_constructor_ba1f_ref_41dae(this: *mut Self, p1: *mut Self) {
        __move_constructor_2891::ctor(this as *mut __move_constructor_2891, p1 as *mut __move_constructor_2891);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __move_constructor_2891::dtor(this as *mut __move_constructor_2891); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_0c73 {
    pub base: __move_constructor_5ebd,
}

impl __copy_constructor_0c73 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0) -> Self {
        Self { base: __move_constructor_5ebd::new_in_place_index_t_0(p1) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_0_monostate_ref(p1: in_place_index_t_0, p2: monostate) -> Self {
        Self { base: __move_constructor_5ebd::new_in_place_index_t_0_monostate_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: *mut vector_ASTNode) -> Self {
        Self { base: __move_constructor_5ebd::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut vector_Edge) -> Self {
        Self { base: __move_constructor_5ebd::new_in_place_index_t_1(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self { Self { base: __move_constructor_5ebd::new(p1) } }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2(this: *mut Self, p1: in_place_index_t_2, p2: *mut vector_ASTNode) {
        __move_constructor_5ebd::ctor_in_place_index_t_2(this as *mut __move_constructor_5ebd, p1, p2);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_constructor_0c73_ref_bbae5(this: *mut Self, __that: *const Self) {
        let made_1 = Self::new(__valueless_t { _empty: 0 });
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 25usize);
        __ctor_aca6::__generic_construct_9479(&raw mut (*this).base.base, __that);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_constructor_0c73_ref_d1e61(this: *mut Self, p1: *mut Self) {
        __move_constructor_5ebd::ctor(this as *mut __move_constructor_5ebd, p1 as *mut __move_constructor_5ebd);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __move_constructor_5ebd::dtor(this as *mut __move_constructor_5ebd); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_54cc {
    pub base: __move_constructor_507c,
}

impl __copy_constructor_54cc {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0) -> Self {
        Self { base: __move_constructor_507c::new_in_place_index_t_0(p1) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: f64) -> Self {
        Self { base: __move_constructor_507c::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: usize) -> Self {
        Self { base: __move_constructor_507c::new_in_place_index_t_1(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self { Self { base: __move_constructor_507c::new(p1) } }

    #[inline]
    pub unsafe fn __variant_detail_ctor_in_place_index_t_3_string_ref_5d054(
        this: *mut Self,
        p1: in_place_index_t_3,
        p2: *const string,
    ) {
        __move_constructor_507c::__variant_detail_ctor_in_place_index_t_3_string_ref_9c99a(
            this as *mut __move_constructor_507c,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_in_place_index_t_3_string_ref_44a17(
        this: *mut Self,
        p1: in_place_index_t_3,
        p2: *mut string,
    ) {
        __move_constructor_507c::__variant_detail_ctor_in_place_index_t_3_string_ref_f44c2(
            this as *mut __move_constructor_507c,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_constructor_54cc_ref_01c5a(this: *mut Self, __that: *const Self) {
        let made_1 = Self::new(__valueless_t { _empty: 0 });
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 25usize);
        __ctor_fefc::__generic_construct_9641(&raw mut (*this).base.base, __that);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_constructor_54cc_ref_bcc5e(this: *mut Self, p1: *mut Self) {
        __move_constructor_507c::ctor(this as *mut __move_constructor_507c, p1 as *mut __move_constructor_507c);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __move_constructor_507c::dtor(this as *mut __move_constructor_507c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_6182 {
    pub base: __move_constructor_c3ad,
}

impl __copy_constructor_6182 {
    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: *mut tuple_07ea) -> Self {
        Self { base: __move_constructor_c3ad::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self { Self { base: __move_constructor_c3ad::new(p1) } }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_0(this: *mut Self, p1: in_place_index_t_0, p2: *mut tuple_4b37) {
        __move_constructor_c3ad::ctor_in_place_index_t_0(this as *mut __move_constructor_c3ad, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1(this: *mut Self, p1: in_place_index_t_1, p2: *mut tuple_a178) {
        __move_constructor_c3ad::ctor_in_place_index_t_1(this as *mut __move_constructor_c3ad, p1, p2);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_constructor_6182_ref_bc1a8(this: *mut Self, __that: *const Self) {
        let made_1 = Self::new(__valueless_t { _empty: 0 });
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 73usize);
        __ctor_659e::__generic_construct_db0e(this as *mut __ctor_659e, __that);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_constructor_6182_ref_44349(this: *mut Self, p1: *mut Self) {
        __move_constructor_c3ad::ctor(this as *mut __move_constructor_c3ad, p1 as *mut __move_constructor_c3ad);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __move_constructor_c3ad::dtor(this as *mut __move_constructor_c3ad); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_822d {
    pub base: __move_constructor_b07c,
}

impl __copy_constructor_822d {
    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self { Self { base: __move_constructor_b07c::new(p1) } }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_0(this: *mut Self, p1: in_place_index_t_0, p2: *mut tuple_7018) {
        __move_constructor_b07c::ctor_in_place_index_t_0(this as *mut __move_constructor_b07c, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1(this: *mut Self, p1: in_place_index_t_1, p2: *mut tuple_7018) {
        __move_constructor_b07c::ctor_in_place_index_t_1(this as *mut __move_constructor_b07c, p1, p2);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_constructor_822d_ref_342d4(this: *mut Self, __that: *const Self) {
        let made_1 = Self::new(__valueless_t { _empty: 0 });
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 33usize);
        __ctor_9bd8::__generic_construct_38be(&raw mut (*this).base.base, __that);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_constructor_822d_ref_fc864(this: *mut Self, p1: *mut Self) {
        __move_constructor_b07c::ctor(this as *mut __move_constructor_b07c, p1 as *mut __move_constructor_b07c);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __move_constructor_b07c::dtor(this as *mut __move_constructor_b07c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_bb85 {
    pub base: __move_constructor_e406,
}

impl __copy_constructor_bb85 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut FunctionType) -> Self {
        Self { base: __move_constructor_e406::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: *mut ArrayType) -> Self {
        Self { base: __move_constructor_e406::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut StructType) -> Self {
        Self { base: __move_constructor_e406::new_in_place_index_t_1(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self { Self { base: __move_constructor_e406::new(p1) } }

    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_constructor_bb85_ref_aab4a(this: *mut Self, __that: *const Self) {
        let made_1 = Self::new(__valueless_t { _empty: 0 });
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 49usize);
        __ctor_c3ab::__generic_construct_f304(&raw mut (*this).base.base, __that);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___copy_constructor_bb85_ref_de5c9(this: *mut Self, p1: *mut Self) {
        __move_constructor_e406::ctor(this as *mut __move_constructor_e406, p1 as *mut __move_constructor_e406);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __move_constructor_e406::dtor(this as *mut __move_constructor_e406); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment_7f76 {
    pub base: __copy_constructor_2dd0,
}

impl __assignment_7f76 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: i8) -> Self { Self { base: __copy_constructor_2dd0::new(p1, p2) } }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __copy_constructor_2dd0::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment_4429 {
    pub base: __copy_constructor_20b5,
}

impl __assignment_4429 {
    #[inline]
    pub unsafe fn __variant_detail_ctor___assignment_4429_ref_4451e(this: *mut Self, p1: *const Self) {
        __copy_constructor_20b5::__variant_detail_ctor___copy_constructor_20b5_ref_98ea3(
            this as *mut __copy_constructor_20b5,
            p1 as *const __copy_constructor_20b5,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___assignment_4429_ref_53227(this: *mut Self, p1: *mut Self) {
        __copy_constructor_20b5::__variant_detail_ctor___copy_constructor_20b5_ref_45d9f(
            this as *mut __copy_constructor_20b5,
            p1 as *mut __copy_constructor_20b5,
        );
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_3(p1: in_place_index_t_3, p2: *mut CopyableAny) -> Self {
        Self { base: __copy_constructor_20b5::new_in_place_index_t_3(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: *mut CopyableAny) -> Self {
        Self { base: __copy_constructor_20b5::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: *mut CopyableAny) -> Self {
        Self { base: __copy_constructor_20b5::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut CopyableAny) -> Self {
        Self { base: __copy_constructor_20b5::new_in_place_index_t_1(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __copy_constructor_20b5::dtor(this as *mut __copy_constructor_20b5); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment_0557 {
    pub base: __copy_constructor_6586,
}

impl __assignment_0557 {
    #[inline]
    pub unsafe fn __variant_detail_ctor___assignment_0557_ref_7b3d3(this: *mut Self, p1: *const Self) {
        __copy_constructor_6586::__variant_detail_ctor___copy_constructor_6586_ref_3679d(
            this as *mut __copy_constructor_6586,
            p1 as *const __copy_constructor_6586,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___assignment_0557_ref_179e1(this: *mut Self, p1: *mut Self) {
        __copy_constructor_6586::__variant_detail_ctor___copy_constructor_6586_ref_24fa8(
            this as *mut __copy_constructor_6586,
            p1 as *mut __copy_constructor_6586,
        );
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: *mut CopyableAny) -> Self {
        Self { base: __copy_constructor_6586::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2(
        this: *mut Self,
        p1: in_place_index_t_2,
        p2: *mut tuple_list_tuple_string_CopyableAny,
    ) {
        __copy_constructor_6586::ctor_in_place_index_t_2(this as *mut __copy_constructor_6586, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1(this: *mut Self, p1: in_place_index_t_1, p2: *mut tuple_list_CopyableAny) {
        __copy_constructor_6586::ctor_in_place_index_t_1(this as *mut __copy_constructor_6586, p1, p2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __copy_constructor_6586::dtor(this as *mut __copy_constructor_6586); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment_7871 {
    pub base: __copy_constructor_5668,
}

impl __assignment_7871 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __copy_constructor_5668::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_2, p2: *mut tuple_cefd) -> Self {
        Self { base: __copy_constructor_5668::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __copy_constructor_5668::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment_4de0 {
    pub base: __copy_constructor_ebd4,
}

impl __assignment_4de0 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __copy_constructor_ebd4::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: i32) -> Self { Self { base: __copy_constructor_ebd4::new(p1, p2) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment_fcfa {
    pub base: __copy_constructor_acda,
}

impl __assignment_fcfa {
    #[inline]
    pub unsafe fn __variant_detail_ctor___assignment_fcfa_ref_52fd9(this: *mut Self, p1: *const Self) {
        __copy_constructor_acda::__variant_detail_ctor___copy_constructor_acda_ref_9c93e(
            this as *mut __copy_constructor_acda,
            p1 as *const __copy_constructor_acda,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___assignment_fcfa_ref_dbb6e(this: *mut Self, p1: *mut Self) {
        __copy_constructor_acda::__variant_detail_ctor___copy_constructor_acda_ref_16061(
            this as *mut __copy_constructor_acda,
            p1 as *mut __copy_constructor_acda,
        );
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_3, p2: *mut vector_u8) -> Self {
        Self { base: __copy_constructor_acda::new_in_place_index_t_3(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __copy_constructor_acda::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2(this: *mut Self, p1: in_place_index_t_2, p2: *mut list_tuple_i8) {
        __copy_constructor_acda::ctor_in_place_index_t_2(this as *mut __copy_constructor_acda, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1(this: *mut Self, p1: in_place_index_t_1, p2: *mut list_ff33) {
        __copy_constructor_acda::ctor_in_place_index_t_1(this as *mut __copy_constructor_acda, p1, p2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __copy_constructor_acda::dtor(this as *mut __copy_constructor_acda); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment_9978 {
    pub base: __copy_constructor_ba1f,
}

impl __assignment_9978 {
    #[inline]
    pub unsafe fn __variant_detail_ctor___assignment_9978_ref_bab43(this: *mut Self, p1: *const Self) {
        __copy_constructor_ba1f::__variant_detail_ctor___copy_constructor_ba1f_ref_89ceb(
            this as *mut __copy_constructor_ba1f,
            p1 as *const __copy_constructor_ba1f,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___assignment_9978_ref_1b6f6(this: *mut Self, p1: *mut Self) {
        __copy_constructor_ba1f::__variant_detail_ctor___copy_constructor_ba1f_ref_41dae(
            this as *mut __copy_constructor_ba1f,
            p1 as *mut __copy_constructor_ba1f,
        );
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_3, p2: *mut __Cr_vector_u16_afb8d) -> Self {
        Self { base: __copy_constructor_ba1f::new_in_place_index_t_3(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __copy_constructor_ba1f::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2(this: *mut Self, p1: in_place_index_t_2, p2: *mut list_tuple_i8) {
        __copy_constructor_ba1f::ctor_in_place_index_t_2(this as *mut __copy_constructor_ba1f, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1(this: *mut Self, p1: in_place_index_t_1, p2: *mut list_ff33) {
        __copy_constructor_ba1f::ctor_in_place_index_t_1(this as *mut __copy_constructor_ba1f, p1, p2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __copy_constructor_ba1f::dtor(this as *mut __copy_constructor_ba1f); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment_bfbe {
    pub base: __copy_constructor_0042,
}

impl __assignment_bfbe {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __copy_constructor_0042::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: u32) -> Self { Self { base: __copy_constructor_0042::new(p1, p2) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment___traits_ExitCodeT_SignalT {
    pub base: __copy_constructor___traits_ExitCodeT_SignalT_0,
}

impl __assignment___traits_ExitCodeT_SignalT {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: ExitCodeT) -> Self {
        Self { base: __copy_constructor___traits_ExitCodeT_SignalT_0::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: SignalT) -> Self {
        Self { base: __copy_constructor___traits_ExitCodeT_SignalT_0::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment_a117 {
    pub base: __copy_constructor_0c73,
}

impl __assignment_a117 {
    #[inline]
    pub unsafe fn __variant_detail_ctor___assignment_a117_ref_94a8c(this: *mut Self, p1: *const Self) {
        __copy_constructor_0c73::__variant_detail_ctor___copy_constructor_0c73_ref_bbae5(
            this as *mut __copy_constructor_0c73,
            p1 as *const __copy_constructor_0c73,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___assignment_a117_ref_b2018(this: *mut Self, p1: *mut Self) {
        __copy_constructor_0c73::__variant_detail_ctor___copy_constructor_0c73_ref_d1e61(
            this as *mut __copy_constructor_0c73,
            p1 as *mut __copy_constructor_0c73,
        );
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0) -> Self {
        Self { base: __copy_constructor_0c73::new_in_place_index_t_0(p1) }
    }

    #[inline]
    pub unsafe fn new_monostate_ref(p1: in_place_index_t_0, p2: monostate) -> Self {
        Self { base: __copy_constructor_0c73::new_in_place_index_t_0_monostate_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: *mut vector_ASTNode) -> Self {
        Self { base: __copy_constructor_0c73::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut vector_Edge) -> Self {
        Self { base: __copy_constructor_0c73::new_in_place_index_t_1(p1, p2) }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2(this: *mut Self, p1: in_place_index_t_2, p2: *mut vector_ASTNode) {
        __copy_constructor_0c73::ctor_in_place_index_t_2(this as *mut __copy_constructor_0c73, p1, p2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __copy_constructor_0c73::dtor(this as *mut __copy_constructor_0c73); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment_09bf {
    pub base: __copy_constructor_54cc,
}

impl __assignment_09bf {
    #[inline]
    pub unsafe fn __variant_detail_ctor___assignment_09bf_ref_975a0(this: *mut Self, p1: *const Self) {
        __copy_constructor_54cc::__variant_detail_ctor___copy_constructor_54cc_ref_01c5a(
            this as *mut __copy_constructor_54cc,
            p1 as *const __copy_constructor_54cc,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___assignment_09bf_ref_0af92(this: *mut Self, p1: *mut Self) {
        __copy_constructor_54cc::__variant_detail_ctor___copy_constructor_54cc_ref_bcc5e(
            this as *mut __copy_constructor_54cc,
            p1 as *mut __copy_constructor_54cc,
        );
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0) -> Self {
        Self { base: __copy_constructor_54cc::new_in_place_index_t_0(p1) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: f64) -> Self {
        Self { base: __copy_constructor_54cc::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: usize) -> Self {
        Self { base: __copy_constructor_54cc::new_in_place_index_t_1(p1, p2) }
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_in_place_index_t_3_string_ref_4e934(
        this: *mut Self,
        p1: in_place_index_t_3,
        p2: *const string,
    ) {
        __copy_constructor_54cc::__variant_detail_ctor_in_place_index_t_3_string_ref_5d054(
            this as *mut __copy_constructor_54cc,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_in_place_index_t_3_string_ref_3f7a7(
        this: *mut Self,
        p1: in_place_index_t_3,
        p2: *mut string,
    ) {
        __copy_constructor_54cc::__variant_detail_ctor_in_place_index_t_3_string_ref_44a17(
            this as *mut __copy_constructor_54cc,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __copy_constructor_54cc::dtor(this as *mut __copy_constructor_54cc); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment_8063 {
    pub base: __copy_constructor_1045,
}

impl __assignment_8063 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: tuple_ElementOfImplCorpusType) -> Self {
        Self { base: __copy_constructor_1045::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut tuple_7caf) -> Self {
        Self { base: __copy_constructor_1045::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment_4ba6 {
    pub base: __copy_constructor_6182,
}

impl __assignment_4ba6 {
    #[inline]
    pub unsafe fn __variant_detail_ctor___assignment_4ba6_ref_64a23(this: *mut Self, p1: *const Self) {
        __copy_constructor_6182::__variant_detail_ctor___copy_constructor_6182_ref_bc1a8(
            this as *mut __copy_constructor_6182,
            p1 as *const __copy_constructor_6182,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___assignment_4ba6_ref_44d66(this: *mut Self, p1: *mut Self) {
        __copy_constructor_6182::__variant_detail_ctor___copy_constructor_6182_ref_44349(
            this as *mut __copy_constructor_6182,
            p1 as *mut __copy_constructor_6182,
        );
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_2, p2: *mut tuple_07ea) -> Self {
        Self { base: __copy_constructor_6182::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_0(this: *mut Self, p1: in_place_index_t_0, p2: *mut tuple_4b37) {
        __copy_constructor_6182::ctor_in_place_index_t_0(this as *mut __copy_constructor_6182, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1(this: *mut Self, p1: in_place_index_t_1, p2: *mut tuple_a178) {
        __copy_constructor_6182::ctor_in_place_index_t_1(this as *mut __copy_constructor_6182, p1, p2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __copy_constructor_6182::dtor(this as *mut __copy_constructor_6182); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment_60f8 {
    pub base: __copy_constructor_822d,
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
    pub unsafe fn ctor_in_place_index_t_0(this: *mut Self, p1: in_place_index_t_0, p2: *mut tuple_7018) {
        __copy_constructor_822d::ctor_in_place_index_t_0(this as *mut __copy_constructor_822d, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1(this: *mut Self, p1: in_place_index_t_1, p2: *mut tuple_7018) {
        __copy_constructor_822d::ctor_in_place_index_t_1(this as *mut __copy_constructor_822d, p1, p2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __copy_constructor_822d::dtor(this as *mut __copy_constructor_822d); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment_93cb {
    pub base: __copy_constructor_440f,
}

impl __assignment_93cb {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: *mut tuple_8365) -> Self {
        Self { base: __copy_constructor_440f::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: tuple_tuple_ElementOfImplCorpusType) -> Self {
        Self { base: __copy_constructor_440f::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment___traits_Flag_Flag {
    pub base: __copy_constructor___traits_Flag_Flag_0,
}

impl __assignment___traits_Flag_Flag {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: Flag) -> Self {
        Self { base: __copy_constructor___traits_Flag_Flag_0::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: Flag) -> Self {
        Self { base: __copy_constructor___traits_Flag_Flag_0::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment___traits_GenericKind_u32 {
    pub base: __copy_constructor___traits_GenericKind_u32_0,
}

impl __assignment___traits_GenericKind_u32 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: GenericKind) -> Self {
        Self { base: __copy_constructor___traits_GenericKind_u32_0::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: u32) -> Self {
        Self { base: __copy_constructor___traits_GenericKind_u32_0::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment_5254 {
    pub base: __copy_constructor_bb85,
}

impl __assignment_5254 {
    #[inline]
    pub unsafe fn __variant_detail_ctor___assignment_5254_ref_b019d(this: *mut Self, p1: *const Self) {
        __copy_constructor_bb85::__variant_detail_ctor___copy_constructor_bb85_ref_aab4a(
            this as *mut __copy_constructor_bb85,
            p1 as *const __copy_constructor_bb85,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___assignment_5254_ref_afe4f(this: *mut Self, p1: *mut Self) {
        __copy_constructor_bb85::__variant_detail_ctor___copy_constructor_bb85_ref_de5c9(
            this as *mut __copy_constructor_bb85,
            p1 as *mut __copy_constructor_bb85,
        );
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut FunctionType) -> Self {
        Self { base: __copy_constructor_bb85::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_2, p2: *mut ArrayType) -> Self {
        Self { base: __copy_constructor_bb85::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut StructType) -> Self {
        Self { base: __copy_constructor_bb85::new_in_place_index_t_1(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __copy_constructor_bb85::dtor(this as *mut __copy_constructor_bb85); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment___traits_NumType_RefType {
    pub base: __copy_constructor___traits_NumType_RefType_0,
}

impl __assignment___traits_NumType_RefType {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: NumType) -> Self {
        Self { base: __copy_constructor___traits_NumType_RefType_0::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut RefType) -> Self {
        Self { base: __copy_constructor___traits_NumType_RefType_0::new_in_place_index_t_1(p1, p2) }
    }
}

impl __assignment_7f76 {
    #[inline]
    pub unsafe fn __emplace_0_i8(this: *mut Self, __args: *mut i8) -> *mut i8 {
        __dtor_fdc2::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_8b71(&raw mut (*this).base.base.base.base.base.__data, in_place_index_0, *__args);
        (*this).base.base.base.base.base.__index = 0;
        &raw mut (*__access___base::__get_alt_0_9b6d(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_1_ElementOfImplCorpusType(
        this: *mut Self,
        __args: *mut ElementOfImplCorpusType,
    ) -> *mut ElementOfImplCorpusType {
        __dtor_fdc2::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_9b85(&raw mut (*this).base.base.base.base.base.__data, in_place_index_1, *__args);
        (*this).base.base.base.base.base.__index = 1;
        &raw mut (*__access___base::__get_alt_1_f375(this)).__value
    }
}

impl __assignment_4429 {
    #[inline]
    pub unsafe fn __emplace_0_CopyableAny(this: *mut Self, __args: *mut CopyableAny) -> *mut CopyableAny {
        __dtor_f6f8::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_cc91(&raw mut (*this).base.base.base.base.base.__data, in_place_index_0, __args);
        (*this).base.base.base.base.base.__index = 0;
        &raw mut (*__access___base::__get_alt_0_c26a(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_1_CopyableAny(this: *mut Self, __args: *mut CopyableAny) -> *mut CopyableAny {
        __dtor_f6f8::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_885e(&raw mut (*this).base.base.base.base.base.__data, in_place_index_1, __args);
        (*this).base.base.base.base.base.__index = 1;
        &raw mut (*__access___base::__get_alt_1_dfa9(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_2_CopyableAny(this: *mut Self, __args: *mut CopyableAny) -> *mut CopyableAny {
        __dtor_f6f8::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_d27d(&raw mut (*this).base.base.base.base.base.__data, in_place_index_2, __args);
        (*this).base.base.base.base.base.__index = 2;
        &raw mut (*__access___base::__get_alt_2_e918(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_3_CopyableAny(this: *mut Self, __args: *mut CopyableAny) -> *mut CopyableAny {
        __dtor_f6f8::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_afce(&raw mut (*this).base.base.base.base.base.__data, in_place_index_3, __args);
        (*this).base.base.base.base.base.__index = 3;
        &raw mut (*__access___base::__get_alt_3_3f3f(this)).__value
    }
}

impl __assignment_0557 {
    #[inline]
    pub unsafe fn __emplace_0_CopyableAny(this: *mut Self, __args: *mut CopyableAny) -> *mut CopyableAny {
        __dtor_960c::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_2ec4(&raw mut (*this).base.base.base.base.base.__data, in_place_index_0, __args);
        (*this).base.base.base.base.base.__index = 0;
        &raw mut (*__access___base::__get_alt_0_f4a3(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_1_tuple_list_CopyableAny(
        this: *mut Self,
        __args: *mut tuple_list_CopyableAny,
    ) -> *mut tuple_list_CopyableAny {
        __dtor_960c::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_5139(&raw mut (*this).base.base.base.base.base.__data, in_place_index_1, __args);
        (*this).base.base.base.base.base.__index = 1;
        &raw mut (*__access___base::__get_alt_1_27fb(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_2_386b(
        this: *mut Self,
        __args: *mut tuple_list_tuple_string_CopyableAny,
    ) -> *mut tuple_list_tuple_string_CopyableAny {
        __dtor_960c::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_8d40(&raw mut (*this).base.base.base.base.base.__data, in_place_index_2, __args);
        (*this).base.base.base.base.base.__index = 2;
        &raw mut (*__access___base::__get_alt_2_749d(this)).__value
    }
}

impl __assignment_7871 {
    #[inline]
    pub unsafe fn __emplace_0_ElementOfImplCorpusType(
        this: *mut Self,
        __args: *mut ElementOfImplCorpusType,
    ) -> *mut ElementOfImplCorpusType {
        __dtor_a1b8::__destroy(this as *mut __dtor_a1b8);
        __construct_at_1094(&raw mut (*(this as *mut __base_0_af66)).__data, in_place_index_0, *__args);
        (*(this as *mut __base_0_af66)).__index = 0;
        &raw mut (*__access___base::__get_alt_0_1391(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_1_ElementOfImplCorpusType(
        this: *mut Self,
        __args: *mut ElementOfImplCorpusType,
    ) -> *mut ElementOfImplCorpusType {
        __dtor_a1b8::__destroy(this as *mut __dtor_a1b8);
        __construct_at_6de9(&raw mut (*(this as *mut __base_0_af66)).__data, in_place_index_1, *__args);
        (*(this as *mut __base_0_af66)).__index = 1;
        &raw mut (*__access___base::__get_alt_1_7715(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_2_8083(this: *mut Self, __args: *mut tuple_cefd) -> *mut tuple_cefd {
        __dtor_a1b8::__destroy(this as *mut __dtor_a1b8);
        __construct_at_fe4f(&raw mut (*(this as *mut __base_0_af66)).__data, in_place_index_2, __args);
        (*(this as *mut __base_0_af66)).__index = 2;
        &raw mut (*__access___base::__get_alt_2_3d54(this)).__value
    }
}

impl __assignment_4de0 {
    #[inline]
    pub unsafe fn __emplace_0_ElementOfImplCorpusType(
        this: *mut Self,
        __args: *mut ElementOfImplCorpusType,
    ) -> *mut ElementOfImplCorpusType {
        __dtor_3643::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_dc73(&raw mut (*this).base.base.base.base.base.__data, in_place_index_0, *__args);
        (*this).base.base.base.base.base.__index = 0;
        &raw mut (*__access___base::__get_alt_0_f7f8(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_1_i32(this: *mut Self, __args: *mut i32) -> *mut i32 {
        __dtor_3643::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_9332(&raw mut (*this).base.base.base.base.base.__data, in_place_index_1, *__args);
        (*this).base.base.base.base.base.__index = 1;
        &raw mut (*__access___base::__get_alt_1_f0a9(this)).__value
    }
}

impl __assignment_fcfa {
    #[inline]
    pub unsafe fn __emplace_0_ElementOfImplCorpusType(
        this: *mut Self,
        __args: *mut ElementOfImplCorpusType,
    ) -> *mut ElementOfImplCorpusType {
        __dtor_5dd9::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_74d2(&raw mut (*this).base.base.base.base.base.__data, in_place_index_0, *__args);
        (*this).base.base.base.base.base.__index = 0;
        &raw mut (*__access___base::__get_alt_0_a892(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_1_0f16(this: *mut Self, __args: *mut list_ff33) -> *mut list_ff33 {
        __dtor_5dd9::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_0ebd(&raw mut (*this).base.base.base.base.base.__data, in_place_index_1, __args);
        (*this).base.base.base.base.base.__index = 1;
        &raw mut (*__access___base::__get_alt_1_681a(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_2_list_tuple_i8(this: *mut Self, __args: *mut list_tuple_i8) -> *mut list_tuple_i8 {
        __dtor_5dd9::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_5ea9(&raw mut (*this).base.base.base.base.base.__data, in_place_index_2, __args);
        (*this).base.base.base.base.base.__index = 2;
        &raw mut (*__access___base::__get_alt_2_80f8(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_3_vector_u8(this: *mut Self, __args: *mut vector_u8) -> *mut vector_u8 {
        __dtor_5dd9::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_9ef7(&raw mut (*this).base.base.base.base.base.__data, in_place_index_3, __args);
        (*this).base.base.base.base.base.__index = 3;
        &raw mut (*__access___base::__get_alt_3_b064(this)).__value
    }
}

impl __assignment_9978 {
    #[inline]
    pub unsafe fn __emplace_0_ElementOfImplCorpusType(
        this: *mut Self,
        __args: *mut ElementOfImplCorpusType,
    ) -> *mut ElementOfImplCorpusType {
        __dtor_1e07::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_7e44(&raw mut (*this).base.base.base.base.base.__data, in_place_index_0, *__args);
        (*this).base.base.base.base.base.__index = 0;
        &raw mut (*__access___base::__get_alt_0_abac(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_1_b050(this: *mut Self, __args: *mut list_ff33) -> *mut list_ff33 {
        __dtor_1e07::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_32aa(&raw mut (*this).base.base.base.base.base.__data, in_place_index_1, __args);
        (*this).base.base.base.base.base.__index = 1;
        &raw mut (*__access___base::__get_alt_1_9b7d(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_2_list_tuple_i8(this: *mut Self, __args: *mut list_tuple_i8) -> *mut list_tuple_i8 {
        __dtor_1e07::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_8c86(&raw mut (*this).base.base.base.base.base.__data, in_place_index_2, __args);
        (*this).base.base.base.base.base.__index = 2;
        &raw mut (*__access___base::__get_alt_2_9fed(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_3_vector_u16(
        this: *mut Self,
        __args: *mut __Cr_vector_u16_afb8d,
    ) -> *mut __Cr_vector_u16_afb8d {
        __dtor_1e07::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_f71f(&raw mut (*this).base.base.base.base.base.__data, in_place_index_3, __args);
        (*this).base.base.base.base.base.__index = 3;
        &raw mut (*__access___base::__get_alt_3_f764(this)).__value
    }
}

impl __assignment_bfbe {
    #[inline]
    pub unsafe fn __emplace_0_ElementOfImplCorpusType(
        this: *mut Self,
        __args: *mut ElementOfImplCorpusType,
    ) -> *mut ElementOfImplCorpusType {
        __dtor_3411::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_48e4(&raw mut (*this).base.base.base.base.base.__data, in_place_index_0, *__args);
        (*this).base.base.base.base.base.__index = 0;
        &raw mut (*__access___base::__get_alt_0_badf(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_1_u32(this: *mut Self, __args: *mut u32) -> *mut u32 {
        __dtor_3411::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_16e4(&raw mut (*this).base.base.base.base.base.__data, in_place_index_1, *__args);
        (*this).base.base.base.base.base.__index = 1;
        &raw mut (*__access___base::__get_alt_1_3c90(this)).__value
    }
}

impl __assignment_a117 {
    #[inline]
    pub unsafe fn __emplace_0_monostate_ref(this: *mut Self, __args: *const monostate) -> *mut monostate {
        __dtor_c774::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_3384(&raw mut (*this).base.base.base.base.base.__data, in_place_index_0, *__args);
        (*this).base.base.base.base.base.__index = 0;
        &raw mut (*__access___base::__get_alt_0_ec9f(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_0_monostate(this: *mut Self, __args: *mut monostate) -> *mut monostate {
        __dtor_c774::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_a1dc(&raw mut (*this).base.base.base.base.base.__data, in_place_index_0, *__args);
        (*this).base.base.base.base.base.__index = 0;
        &raw mut (*__access___base::__get_alt_0_ec9f(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_0(this: *mut Self) -> *mut monostate {
        __dtor_c774::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_2a87(&raw mut (*this).base.base.base.base.base.__data, in_place_index_0);
        (*this).base.base.base.base.base.__index = 0;
        &raw mut (*__access___base::__get_alt_0_ec9f(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_1_vector_Edge_ref(this: *mut Self, __args: *mut vector_Edge) -> *mut vector_Edge {
        __dtor_c774::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_f08a(&raw mut (*this).base.base.base.base.base.__data, in_place_index_1, __args);
        (*this).base.base.base.base.base.__index = 1;
        &raw mut (*__access___base::__get_alt_1_c93a(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_1_vector_Edge(this: *mut Self, __args: *mut vector_Edge) -> *mut vector_Edge {
        __dtor_c774::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_0fc9(&raw mut (*this).base.base.base.base.base.__data, in_place_index_1, __args);
        (*this).base.base.base.base.base.__index = 1;
        &raw mut (*__access___base::__get_alt_1_c93a(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_2_initializer_list_ASTNode_ref(
        this: *mut Self,
        __args: *mut initializer_list_ASTNode,
    ) -> *mut vector_ASTNode {
        __dtor_c774::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_612d(&raw mut (*this).base.base.base.base.base.__data, in_place_index_2, *__args);
        (*this).base.base.base.base.base.__index = 2;
        &raw mut (*__access___base::__get_alt_2_307b(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_2_vector_ASTNode(this: *mut Self, __args: *mut vector_ASTNode) -> *mut vector_ASTNode {
        __dtor_c774::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_a9ef(&raw mut (*this).base.base.base.base.base.__data, in_place_index_2, __args);
        (*this).base.base.base.base.base.__index = 2;
        &raw mut (*__access___base::__get_alt_2_307b(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_2(this: *mut Self) -> *mut vector_ASTNode {
        __dtor_c774::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_18f0(&raw mut (*this).base.base.base.base.base.__data, in_place_index_2);
        (*this).base.base.base.base.base.__index = 2;
        &raw mut (*__access___base::__get_alt_2_307b(this)).__value
    }
}

impl __assignment_09bf {
    #[inline]
    pub unsafe fn __emplace_1(this: *mut Self) -> *mut usize {
        __dtor_a2b8::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_0144(&raw mut (*this).base.base.base.base.base.__data, in_place_index_1);
        (*this).base.base.base.base.base.__index = 1;
        &raw mut (*__access___base::__get_alt_1_6ad5(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_2(this: *mut Self) -> *mut f64 {
        __dtor_a2b8::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_b8f0(&raw mut (*this).base.base.base.base.base.__data, in_place_index_2);
        (*this).base.base.base.base.base.__index = 2;
        &raw mut (*__access___base::__get_alt_2_c2bf(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_3(this: *mut Self) -> *mut string {
        __dtor_a2b8::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_c01d(&raw mut (*this).base.base.base.base.base.__data, in_place_index_3);
        (*this).base.base.base.base.base.__index = 3;
        &raw mut (*__access___base::__get_alt_3_a98f(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_4(this: *mut Self) -> *mut vector_IRObject {
        __dtor_a2b8::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_3b8e(&raw mut (*this).base.base.base.base.base.__data, in_place_index_4);
        (*this).base.base.base.base.base.__index = 4;
        &raw mut (*__access___base::__get_alt_4_5548(this)).__value
    }
}

impl __assignment_60f8 {
    #[inline]
    pub unsafe fn __emplace_0_dd47(this: *mut Self, __args: *mut tuple_7018) -> *mut tuple_7018 {
        __dtor_7f1e::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_45ef(&raw mut (*this).base.base.base.base.base.__data, in_place_index_0, __args);
        (*this).base.base.base.base.base.__index = 0;
        &raw mut (*__access___base::__get_alt_0_5ff8(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_1_e5b4(this: *mut Self, __args: *mut tuple_7018) -> *mut tuple_7018 {
        __dtor_7f1e::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_e0c2(&raw mut (*this).base.base.base.base.base.__data, in_place_index_1, __args);
        (*this).base.base.base.base.base.__index = 1;
        &raw mut (*__access___base::__get_alt_1_6717(this)).__value
    }
}

impl __assignment_93cb {
    #[inline]
    pub unsafe fn __emplace_0_b8dd(this: *mut Self, __args: *mut tuple_8365) -> *mut tuple_8365 {
        __dtor_6a13::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_d56f(&raw mut (*this).base.base.base.base.base.__data, in_place_index_0, __args);
        (*this).base.base.base.base.base.__index = 0;
        &raw mut (*__access___base::__get_alt_0_9fd1(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_1_055d(
        this: *mut Self,
        __args: *mut tuple_tuple_ElementOfImplCorpusType,
    ) -> *mut tuple_tuple_ElementOfImplCorpusType {
        __dtor_6a13::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_107c(&raw mut (*this).base.base.base.base.base.__data, in_place_index_1, *__args);
        (*this).base.base.base.base.base.__index = 1;
        &raw mut (*__access___base::__get_alt_1_fdbf(this)).__value
    }
}

impl __assignment___traits_Flag_Flag {
    #[inline]
    pub unsafe fn __emplace_0_Flag(this: *mut Self, __args: *mut Flag) -> *mut Flag {
        __dtor___traits_Flag_Flag_0::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_8167(&raw mut (*this).base.base.base.base.base.__data, in_place_index_0, *__args);
        (*this).base.base.base.base.base.__index = 0;
        &raw mut (*__access___base::__get_alt_0_a70e(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_1_Flag(this: *mut Self, __args: *mut Flag) -> *mut Flag {
        __dtor___traits_Flag_Flag_0::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_c7a5(&raw mut (*this).base.base.base.base.base.__data, in_place_index_1, *__args);
        (*this).base.base.base.base.base.__index = 1;
        &raw mut (*__access___base::__get_alt_1_0907(this)).__value
    }
}

impl __assignment___traits_GenericKind_u32 {
    #[inline]
    pub unsafe fn __emplace_0_GenericKind_ref(this: *mut Self, __args: *mut GenericKind) -> *mut GenericKind {
        __dtor___traits_GenericKind_u32_0::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_e52d(&raw mut (*this).base.base.base.base.base.__data, in_place_index_0, *__args);
        (*this).base.base.base.base.base.__index = 0;
        &raw mut (*__access___base::__get_alt_0_b675(this)).__value
    }
}

impl __assignment_5254 {
    #[inline]
    pub unsafe fn __emplace_0_FunctionType(this: *mut Self, __args: *mut FunctionType) -> *mut FunctionType {
        __dtor_4298::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_de23(&raw mut (*this).base.base.base.base.base.__data, in_place_index_0, __args);
        (*this).base.base.base.base.base.__index = 0;
        &raw mut (*__access___base::__get_alt_0_7ef9(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_1_StructType(this: *mut Self, __args: *mut StructType) -> *mut StructType {
        __dtor_4298::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_8122(&raw mut (*this).base.base.base.base.base.__data, in_place_index_1, __args);
        (*this).base.base.base.base.base.__index = 1;
        &raw mut (*__access___base::__get_alt_1_058f(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_2_ArrayType(this: *mut Self, __args: *mut ArrayType) -> *mut ArrayType {
        __dtor_4298::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_649d(&raw mut (*this).base.base.base.base.base.__data, in_place_index_2, __args);
        (*this).base.base.base.base.base.__index = 2;
        &raw mut (*__access___base::__get_alt_2_e9bb(this)).__value
    }
}

impl __assignment_a117 {
    #[inline]
    pub unsafe fn __assign_alt_0_monostate_monostate_ref(
        this: *mut Self,
        __a: *mut __alt_0_monostate,
        __arg: *const monostate,
    ) {
        if __base_1_monostate_dce1::index(&raw const (*this).base.base.base.base.base) != 0 {
            Self::__emplace_0_monostate_ref(this, __arg);
        }
    }

    #[inline]
    pub unsafe fn __assign_alt_0_monostate_monostate(
        this: *mut Self,
        __a: *mut __alt_0_monostate,
        __arg: *mut monostate,
    ) {
        if __base_1_monostate_dce1::index(&raw const (*this).base.base.base.base.base) != 0 {
            Self::__emplace_0_monostate(this, __arg);
        }
    }

    #[inline]
    pub unsafe fn __assign_alt_1_vector_Edge_vector_Edge_ref(
        this: *mut Self,
        __a: *mut __alt_1_vector_Edge,
        __arg: *const vector_Edge,
    ) {
        if __base_1_monostate_dce1::index(&raw const (*this).base.base.base.base.base) == 1 {
            vector_Edge::__Cr_op_assign_vector_Edge_ref_ae14d(&raw mut (*__a).__value, __arg);
        } else {
            {
                rt::temp!(t_1, vector_Edge);
                vector_Edge::ctor(t_1.p(), __arg);
                Self::__emplace_1_vector_Edge(this, t_1.live())
            };
        }
    }

    #[inline]
    pub unsafe fn __assign_alt_1_vector_Edge_vector_Edge(
        this: *mut Self,
        __a: *mut __alt_1_vector_Edge,
        __arg: *mut vector_Edge,
    ) {
        if __base_1_monostate_dce1::index(&raw const (*this).base.base.base.base.base) == 1 {
            vector_Edge::__Cr_op_assign_vector_Edge_ref_766ec(&raw mut (*__a).__value, __arg);
        } else {
            Self::__emplace_1_vector_Edge(this, __arg);
        }
    }

    #[inline]
    pub unsafe fn __assign_alt_2_vector_ASTNode_1a3d(
        this: *mut Self,
        __a: *mut __alt_2_vector_ASTNode,
        __arg: *const vector_ASTNode,
    ) {
        if __base_1_monostate_dce1::index(&raw const (*this).base.base.base.base.base) == 2 {
            vector_ASTNode::__Cr_op_assign_vector_ASTNode_ref_fe7b0(&raw mut (*__a).__value, __arg);
        } else {
            {
                rt::temp!(t_1, vector_ASTNode);
                vector_ASTNode::ctor(t_1.p(), __arg);
                Self::__emplace_2_vector_ASTNode(this, t_1.live())
            };
        }
    }

    #[inline]
    pub unsafe fn __assign_alt_2_vector_ASTNode_vector_ASTNode(
        this: *mut Self,
        __a: *mut __alt_2_vector_ASTNode,
        __arg: *mut vector_ASTNode,
    ) {
        if __base_1_monostate_dce1::index(&raw const (*this).base.base.base.base.base) == 2 {
            vector_ASTNode::__Cr_op_assign_vector_ASTNode_ref_87b92(&raw mut (*__a).__value, __arg);
        } else {
            Self::__emplace_2_vector_ASTNode(this, __arg);
        }
    }
}

impl __assignment___traits_GenericKind_u32 {
    #[inline]
    pub unsafe fn __assign_alt_0_GenericKind_GenericKind_ref(
        this: *mut Self,
        __a: *mut __alt_0_GenericKind,
        __arg: *mut GenericKind,
    ) {
        if (*this).base.base.base.base.base.index() == 0 {
            (*__a).__value = *__arg;
        } else {
            Self::__emplace_0_GenericKind_ref(this, __arg);
        }
    }
}

impl __assignment_5254 {
    #[inline]
    pub unsafe fn __assign_alt_0_FunctionType_FunctionType(
        this: *mut Self,
        __a: *mut __alt_0_FunctionType,
        __arg: *mut FunctionType,
    ) {
        if __base_1_FunctionType_a40a::index(&raw const (*this).base.base.base.base.base) == 0 {
            FunctionType::op_assign(&raw mut (*__a).__value, __arg);
        } else {
            Self::__emplace_0_FunctionType(this, __arg);
        }
    }

    #[inline]
    pub unsafe fn __assign_alt_1_StructType_StructType(
        this: *mut Self,
        __a: *mut __alt_1_StructType,
        __arg: *mut StructType,
    ) {
        if __base_1_FunctionType_a40a::index(&raw const (*this).base.base.base.base.base) == 1 {
            StructType::op_assign(&raw mut (*__a).__value, __arg);
        } else {
            Self::__emplace_1_StructType(this, __arg);
        }
    }

    #[inline]
    pub unsafe fn __assign_alt_2_ArrayType_ArrayType(
        this: *mut Self,
        __a: *mut __alt_2_ArrayType,
        __arg: *mut ArrayType,
    ) {
        if __base_1_FunctionType_a40a::index(&raw const (*this).base.base.base.base.base) == 2 {
            (*__a).__value = *__arg;
        } else {
            Self::__emplace_2_ArrayType(this, __arg);
        }
    }
}

impl __assignment_a117 {
    #[inline]
    pub unsafe fn __generic_assign_5ec1(this: *mut Self, __that: *const __copy_assignment_aea7) {
        if !(__base_1_monostate_dce1::valueless_by_exception(&raw const (*this).base.base.base.base.base)
            && __base_1_monostate_dce1::valueless_by_exception(&raw const (*__that).base.base.base.base.base.base.base))
        {
            if __base_1_monostate_dce1::valueless_by_exception(&raw const (*__that).base.base.base.base.base.base.base)
            {
                __dtor_c774::__destroy(&raw mut (*this).base.base.base.base);
            } else {
                __visitation___base::__visit_alt_at_Lambda_3b73(
                    __base_1_monostate_dce1::index(&raw const (*__that).base.base.base.base.base.base.base),
                    &mut __assignment_a117___generic_assign_5ec1_Lambda { this_: this },
                    this,
                    __that,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn __generic_assign_d70a(this: *mut Self, __that: *mut __move_assignment_134b) {
        if !(__base_1_monostate_dce1::valueless_by_exception(&raw const (*this).base.base.base.base.base)
            && __base_1_monostate_dce1::valueless_by_exception(&raw const (*__that).base.base.base.base.base.base))
        {
            if __base_1_monostate_dce1::valueless_by_exception(&raw const (*__that).base.base.base.base.base.base) {
                __dtor_c774::__destroy(&raw mut (*this).base.base.base.base);
            } else {
                __visitation___base::__visit_alt_at_Lambda_f8dd(
                    __base_1_monostate_dce1::index(&raw const (*__that).base.base.base.base.base.base),
                    &mut __assignment_a117___generic_assign_d70a_Lambda { this_: this },
                    this,
                    __that,
                );
            }
        }
    }
}

impl __assignment_5254 {
    #[inline]
    pub unsafe fn __generic_assign_dbd6(this: *mut Self, __that: *mut __move_assignment_59b4) {
        if !(__base_1_FunctionType_a40a::valueless_by_exception(&raw const (*this).base.base.base.base.base)
            && __base_1_FunctionType_a40a::valueless_by_exception(&raw const (*__that).base.base.base.base.base.base))
        {
            if __base_1_FunctionType_a40a::valueless_by_exception(&raw const (*__that).base.base.base.base.base.base) {
                __dtor_4298::__destroy(&raw mut (*this).base.base.base.base);
            } else {
                __visitation___base::__visit_alt_at_Lambda_2ac7(
                    __base_1_FunctionType_a40a::index(&raw const (*__that).base.base.base.base.base.base),
                    &mut __assignment_5254___generic_assign_dbd6_Lambda { this_: this },
                    this,
                    __that,
                );
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment_5254___generic_assign_dbd6_Lambda {
    pub this_: *mut __assignment_5254,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment_a117___generic_assign_d70a_Lambda {
    pub this_: *mut __assignment_a117,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment_a117___generic_assign_5ec1_Lambda {
    pub this_: *mut __assignment_a117,
}

impl __assignment_a117___generic_assign_5ec1_Lambda {
    #[inline]
    pub unsafe fn call_1033(
        this: *const Self,
        __this_alt: *mut __alt_0_monostate,
        __that_alt: *const __alt_0_monostate,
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
        __this_alt: *mut __alt_1_vector_Edge,
        __that_alt: *const __alt_1_vector_Edge,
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
        __this_alt: *mut __alt_2_vector_ASTNode,
        __that_alt: *const __alt_2_vector_ASTNode,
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
    pub unsafe fn call_7236(this: *const Self, __this_alt: *mut __alt_0_monostate, __that_alt: *mut __alt_0_monostate) {
        __assignment_a117::__assign_alt_0_monostate_monostate(
            (*this).this_,
            __this_alt,
            &raw mut (*__that_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call_ac26(
        this: *const Self,
        __this_alt: *mut __alt_1_vector_Edge,
        __that_alt: *mut __alt_1_vector_Edge,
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
        __this_alt: *mut __alt_2_vector_ASTNode,
        __that_alt: *mut __alt_2_vector_ASTNode,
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
        __this_alt: *mut __alt_0_FunctionType,
        __that_alt: *mut __alt_0_FunctionType,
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
        __this_alt: *mut __alt_1_StructType,
        __that_alt: *mut __alt_1_StructType,
    ) {
        __assignment_5254::__assign_alt_1_StructType_StructType(
            (*this).this_,
            __this_alt,
            &raw mut (*__that_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call_1d58(this: *const Self, __this_alt: *mut __alt_2_ArrayType, __that_alt: *mut __alt_2_ArrayType) {
        __assignment_5254::__assign_alt_2_ArrayType_ArrayType(
            (*this).this_,
            __this_alt,
            &raw mut (*__that_alt).__value,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_81cc {
    pub base: __assignment_7f76,
}

impl __move_assignment_81cc {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: i8) -> Self { Self { base: __assignment_7f76::new(p1, p2) } }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __assignment_7f76::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_4ada {
    pub base: __assignment_4de0,
}

impl __move_assignment_4ada {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __assignment_4de0::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: i32) -> Self { Self { base: __assignment_4de0::new(p1, p2) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_65e9 {
    pub base: __assignment_bfbe,
}

impl __move_assignment_65e9 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __assignment_bfbe::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: u32) -> Self { Self { base: __assignment_bfbe::new(p1, p2) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment___traits_ExitCodeT_SignalT_0 {
    pub base: __assignment___traits_ExitCodeT_SignalT,
}

impl __move_assignment___traits_ExitCodeT_SignalT_0 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: ExitCodeT) -> Self {
        Self { base: __assignment___traits_ExitCodeT_SignalT::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: SignalT) -> Self {
        Self { base: __assignment___traits_ExitCodeT_SignalT::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment___traits_Flag_Flag_0 {
    pub base: __assignment___traits_Flag_Flag,
}

impl __move_assignment___traits_Flag_Flag_0 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: Flag) -> Self {
        Self { base: __assignment___traits_Flag_Flag::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: Flag) -> Self {
        Self { base: __assignment___traits_Flag_Flag::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment___traits_GenericKind_u32_0 {
    pub base: __assignment___traits_GenericKind_u32,
}

impl __move_assignment___traits_GenericKind_u32_0 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: GenericKind) -> Self {
        Self { base: __assignment___traits_GenericKind_u32::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: u32) -> Self {
        Self { base: __assignment___traits_GenericKind_u32::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment___traits_NumType_RefType_0 {
    pub base: __assignment___traits_NumType_RefType,
}

impl __move_assignment___traits_NumType_RefType_0 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: NumType) -> Self {
        Self { base: __assignment___traits_NumType_RefType::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut RefType) -> Self {
        Self { base: __assignment___traits_NumType_RefType::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_f1d8 {
    pub base: __assignment_4429,
}

impl __move_assignment_f1d8 {
    #[inline]
    pub unsafe fn new_in_place_index_t_3(p1: in_place_index_t_3, p2: *mut CopyableAny) -> Self {
        Self { base: __assignment_4429::new_in_place_index_t_3(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: *mut CopyableAny) -> Self {
        Self { base: __assignment_4429::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: *mut CopyableAny) -> Self {
        Self { base: __assignment_4429::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut CopyableAny) -> Self {
        Self { base: __assignment_4429::new_in_place_index_t_1(p1, p2) }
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
    pub unsafe fn dtor(this: *mut Self) { __assignment_4429::dtor(this as *mut __assignment_4429); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_1325 {
    pub base: __assignment_0557,
}

impl __move_assignment_1325 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: *mut CopyableAny) -> Self {
        Self { base: __assignment_0557::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2(
        this: *mut Self,
        p1: in_place_index_t_2,
        p2: *mut tuple_list_tuple_string_CopyableAny,
    ) {
        __assignment_0557::ctor_in_place_index_t_2(this as *mut __assignment_0557, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1(this: *mut Self, p1: in_place_index_t_1, p2: *mut tuple_list_CopyableAny) {
        __assignment_0557::ctor_in_place_index_t_1(this as *mut __assignment_0557, p1, p2);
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
    pub unsafe fn dtor(this: *mut Self) { __assignment_0557::dtor(this as *mut __assignment_0557); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_6aa1 {
    pub base: __assignment_7871,
}

impl __move_assignment_6aa1 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __assignment_7871::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_2, p2: *mut tuple_cefd) -> Self {
        Self { base: __assignment_7871::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __assignment_7871::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_7272 {
    pub base: __assignment_fcfa,
}

impl __move_assignment_7272 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_3, p2: *mut vector_u8) -> Self {
        Self { base: __assignment_fcfa::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __assignment_fcfa::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2(this: *mut Self, p1: in_place_index_t_2, p2: *mut list_tuple_i8) {
        __assignment_fcfa::ctor_in_place_index_t_2(this as *mut __assignment_fcfa, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1(this: *mut Self, p1: in_place_index_t_1, p2: *mut list_ff33) {
        __assignment_fcfa::ctor_in_place_index_t_1(this as *mut __assignment_fcfa, p1, p2);
    }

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
    pub unsafe fn dtor(this: *mut Self) { __assignment_fcfa::dtor(this as *mut __assignment_fcfa); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_601e {
    pub base: __assignment_9978,
}

impl __move_assignment_601e {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_3, p2: *mut __Cr_vector_u16_afb8d) -> Self {
        Self { base: __assignment_9978::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __assignment_9978::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2(this: *mut Self, p1: in_place_index_t_2, p2: *mut list_tuple_i8) {
        __assignment_9978::ctor_in_place_index_t_2(this as *mut __assignment_9978, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1(this: *mut Self, p1: in_place_index_t_1, p2: *mut list_ff33) {
        __assignment_9978::ctor_in_place_index_t_1(this as *mut __assignment_9978, p1, p2);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___move_assignment_601e_ref_9fdc9(this: *mut Self, p1: *const Self) {
        __assignment_9978::__variant_detail_ctor___assignment_9978_ref_bab43(
            this as *mut __assignment_9978,
            p1 as *const __assignment_9978,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor___move_assignment_601e_ref_36c01(this: *mut Self, p1: *mut Self) {
        __assignment_9978::__variant_detail_ctor___assignment_9978_ref_1b6f6(
            this as *mut __assignment_9978,
            p1 as *mut __assignment_9978,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __assignment_9978::dtor(this as *mut __assignment_9978); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_134b {
    pub base: __assignment_a117,
}

impl __move_assignment_134b {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0) -> Self { Self { base: __assignment_a117::new(p1) } }

    #[inline]
    pub unsafe fn new_monostate_ref(p1: in_place_index_t_0, p2: monostate) -> Self {
        Self { base: __assignment_a117::new_monostate_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: *mut vector_ASTNode) -> Self {
        Self { base: __assignment_a117::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut vector_Edge) -> Self {
        Self { base: __assignment_a117::new_in_place_index_t_1(p1, p2) }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2(this: *mut Self, p1: in_place_index_t_2, p2: *mut vector_ASTNode) {
        __assignment_a117::ctor_in_place_index_t_2(this as *mut __assignment_a117, p1, p2);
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
    pub unsafe fn dtor(this: *mut Self) { __assignment_a117::dtor(this as *mut __assignment_a117); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_bfff {
    pub base: __assignment_09bf,
}

impl __move_assignment_bfff {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0) -> Self { Self { base: __assignment_09bf::new(p1) } }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: f64) -> Self {
        Self { base: __assignment_09bf::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: usize) -> Self {
        Self { base: __assignment_09bf::new_in_place_index_t_1(p1, p2) }
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_in_place_index_t_3_string_ref_239e1(
        this: *mut Self,
        p1: in_place_index_t_3,
        p2: *const string,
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
        p1: in_place_index_t_3,
        p2: *mut string,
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
    pub unsafe fn dtor(this: *mut Self) { __assignment_09bf::dtor(this as *mut __assignment_09bf); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_17a5 {
    pub base: __assignment_8063,
}

impl __move_assignment_17a5 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: tuple_ElementOfImplCorpusType) -> Self {
        Self { base: __assignment_8063::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut tuple_7caf) -> Self {
        Self { base: __assignment_8063::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_fd60 {
    pub base: __assignment_4ba6,
}

impl __move_assignment_fd60 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_2, p2: *mut tuple_07ea) -> Self {
        Self { base: __assignment_4ba6::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_0(this: *mut Self, p1: in_place_index_t_0, p2: *mut tuple_4b37) {
        __assignment_4ba6::ctor_in_place_index_t_0(this as *mut __assignment_4ba6, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1(this: *mut Self, p1: in_place_index_t_1, p2: *mut tuple_a178) {
        __assignment_4ba6::ctor_in_place_index_t_1(this as *mut __assignment_4ba6, p1, p2);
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
    pub unsafe fn dtor(this: *mut Self) { __assignment_4ba6::dtor(this as *mut __assignment_4ba6); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_fa7f {
    pub base: __assignment_60f8,
}

impl __move_assignment_fa7f {
    #[inline]
    pub unsafe fn ctor_in_place_index_t_0(this: *mut Self, p1: in_place_index_t_0, p2: *mut tuple_7018) {
        __assignment_60f8::ctor_in_place_index_t_0(this as *mut __assignment_60f8, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1(this: *mut Self, p1: in_place_index_t_1, p2: *mut tuple_7018) {
        __assignment_60f8::ctor_in_place_index_t_1(this as *mut __assignment_60f8, p1, p2);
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
    pub unsafe fn dtor(this: *mut Self) { __assignment_60f8::dtor(this as *mut __assignment_60f8); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_a907 {
    pub base: __assignment_93cb,
}

impl __move_assignment_a907 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: *mut tuple_8365) -> Self {
        Self { base: __assignment_93cb::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: tuple_tuple_ElementOfImplCorpusType) -> Self {
        Self { base: __assignment_93cb::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_59b4 {
    pub base: __assignment_5254,
}

impl __move_assignment_59b4 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut FunctionType) -> Self {
        Self { base: __assignment_5254::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_2, p2: *mut ArrayType) -> Self {
        Self { base: __assignment_5254::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut StructType) -> Self {
        Self { base: __assignment_5254::new_in_place_index_t_1(p1, p2) }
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
    pub unsafe fn op_assign(this: *mut Self, __that: *mut Self) -> *mut Self {
        __assignment_5254::__generic_assign_dbd6(this as *mut __assignment_5254, __that);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __assignment_5254::dtor(this as *mut __assignment_5254); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_6f27 {
    pub base: __move_assignment_81cc,
}

impl __copy_assignment_6f27 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: i8) -> Self { Self { base: __move_assignment_81cc::new(p1, p2) } }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __move_assignment_81cc::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_6846 {
    pub base: __move_assignment_4ada,
}

impl __copy_assignment_6846 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __move_assignment_4ada::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: i32) -> Self { Self { base: __move_assignment_4ada::new(p1, p2) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_9e6e {
    pub base: __move_assignment_65e9,
}

impl __copy_assignment_9e6e {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __move_assignment_65e9::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: u32) -> Self { Self { base: __move_assignment_65e9::new(p1, p2) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment___traits_ExitCodeT_SignalT_0 {
    pub base: __move_assignment___traits_ExitCodeT_SignalT_0,
}

impl __copy_assignment___traits_ExitCodeT_SignalT_0 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: ExitCodeT) -> Self {
        Self { base: __move_assignment___traits_ExitCodeT_SignalT_0::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: SignalT) -> Self {
        Self { base: __move_assignment___traits_ExitCodeT_SignalT_0::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment___traits_Flag_Flag_0 {
    pub base: __move_assignment___traits_Flag_Flag_0,
}

impl __copy_assignment___traits_Flag_Flag_0 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: Flag) -> Self {
        Self { base: __move_assignment___traits_Flag_Flag_0::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: Flag) -> Self {
        Self { base: __move_assignment___traits_Flag_Flag_0::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment___traits_GenericKind_u32_0 {
    pub base: __move_assignment___traits_GenericKind_u32_0,
}

impl __copy_assignment___traits_GenericKind_u32_0 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: GenericKind) -> Self {
        Self { base: __move_assignment___traits_GenericKind_u32_0::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: u32) -> Self {
        Self { base: __move_assignment___traits_GenericKind_u32_0::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment___traits_NumType_RefType_0 {
    pub base: __move_assignment___traits_NumType_RefType_0,
}

impl __copy_assignment___traits_NumType_RefType_0 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: NumType) -> Self {
        Self { base: __move_assignment___traits_NumType_RefType_0::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut RefType) -> Self {
        Self { base: __move_assignment___traits_NumType_RefType_0::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_920f {
    pub base: __move_assignment_f1d8,
}

impl __copy_assignment_920f {
    #[inline]
    pub unsafe fn new_in_place_index_t_3(p1: in_place_index_t_3, p2: *mut CopyableAny) -> Self {
        Self { base: __move_assignment_f1d8::new_in_place_index_t_3(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: *mut CopyableAny) -> Self {
        Self { base: __move_assignment_f1d8::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: *mut CopyableAny) -> Self {
        Self { base: __move_assignment_f1d8::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut CopyableAny) -> Self {
        Self { base: __move_assignment_f1d8::new_in_place_index_t_1(p1, p2) }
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
    pub unsafe fn dtor(this: *mut Self) { __move_assignment_f1d8::dtor(this as *mut __move_assignment_f1d8); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_e846 {
    pub base: __move_assignment_1325,
}

impl __copy_assignment_e846 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: *mut CopyableAny) -> Self {
        Self { base: __move_assignment_1325::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2(
        this: *mut Self,
        p1: in_place_index_t_2,
        p2: *mut tuple_list_tuple_string_CopyableAny,
    ) {
        __move_assignment_1325::ctor_in_place_index_t_2(this as *mut __move_assignment_1325, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1(this: *mut Self, p1: in_place_index_t_1, p2: *mut tuple_list_CopyableAny) {
        __move_assignment_1325::ctor_in_place_index_t_1(this as *mut __move_assignment_1325, p1, p2);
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
    pub unsafe fn dtor(this: *mut Self) { __move_assignment_1325::dtor(this as *mut __move_assignment_1325); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_0dc8 {
    pub base: __move_assignment_6aa1,
}

impl __copy_assignment_0dc8 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __move_assignment_6aa1::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_2, p2: *mut tuple_cefd) -> Self {
        Self { base: __move_assignment_6aa1::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __move_assignment_6aa1::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_1663 {
    pub base: __move_assignment_7272,
}

impl __copy_assignment_1663 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_3, p2: *mut vector_u8) -> Self {
        Self { base: __move_assignment_7272::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __move_assignment_7272::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2(this: *mut Self, p1: in_place_index_t_2, p2: *mut list_tuple_i8) {
        __move_assignment_7272::ctor_in_place_index_t_2(this as *mut __move_assignment_7272, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1(this: *mut Self, p1: in_place_index_t_1, p2: *mut list_ff33) {
        __move_assignment_7272::ctor_in_place_index_t_1(this as *mut __move_assignment_7272, p1, p2);
    }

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
    pub unsafe fn dtor(this: *mut Self) { __move_assignment_7272::dtor(this as *mut __move_assignment_7272); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_8804 {
    pub base: __move_assignment_601e,
}

impl __copy_assignment_8804 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_3, p2: *mut __Cr_vector_u16_afb8d) -> Self {
        Self { base: __move_assignment_601e::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __move_assignment_601e::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2(this: *mut Self, p1: in_place_index_t_2, p2: *mut list_tuple_i8) {
        __move_assignment_601e::ctor_in_place_index_t_2(this as *mut __move_assignment_601e, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1(this: *mut Self, p1: in_place_index_t_1, p2: *mut list_ff33) {
        __move_assignment_601e::ctor_in_place_index_t_1(this as *mut __move_assignment_601e, p1, p2);
    }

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
    pub unsafe fn dtor(this: *mut Self) { __move_assignment_601e::dtor(this as *mut __move_assignment_601e); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_aea7 {
    pub base: __move_assignment_134b,
}

impl __copy_assignment_aea7 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0) -> Self { Self { base: __move_assignment_134b::new(p1) } }

    #[inline]
    pub unsafe fn new_monostate_ref(p1: in_place_index_t_0, p2: monostate) -> Self {
        Self { base: __move_assignment_134b::new_monostate_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: *mut vector_ASTNode) -> Self {
        Self { base: __move_assignment_134b::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut vector_Edge) -> Self {
        Self { base: __move_assignment_134b::new_in_place_index_t_1(p1, p2) }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2(this: *mut Self, p1: in_place_index_t_2, p2: *mut vector_ASTNode) {
        __move_assignment_134b::ctor_in_place_index_t_2(this as *mut __move_assignment_134b, p1, p2);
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
    pub unsafe fn dtor(this: *mut Self) { __move_assignment_134b::dtor(this as *mut __move_assignment_134b); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_9ed2 {
    pub base: __move_assignment_bfff,
}

impl __copy_assignment_9ed2 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0) -> Self { Self { base: __move_assignment_bfff::new(p1) } }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: f64) -> Self {
        Self { base: __move_assignment_bfff::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: usize) -> Self {
        Self { base: __move_assignment_bfff::new_in_place_index_t_1(p1, p2) }
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_in_place_index_t_3_string_ref_78d66(
        this: *mut Self,
        p1: in_place_index_t_3,
        p2: *const string,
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
        p1: in_place_index_t_3,
        p2: *mut string,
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
    pub unsafe fn dtor(this: *mut Self) { __move_assignment_bfff::dtor(this as *mut __move_assignment_bfff); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_20e7 {
    pub base: __move_assignment_17a5,
}

impl __copy_assignment_20e7 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: tuple_ElementOfImplCorpusType) -> Self {
        Self { base: __move_assignment_17a5::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut tuple_7caf) -> Self {
        Self { base: __move_assignment_17a5::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_f28d {
    pub base: __move_assignment_fd60,
}

impl __copy_assignment_f28d {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_2, p2: *mut tuple_07ea) -> Self {
        Self { base: __move_assignment_fd60::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_0(this: *mut Self, p1: in_place_index_t_0, p2: *mut tuple_4b37) {
        __move_assignment_fd60::ctor_in_place_index_t_0(this as *mut __move_assignment_fd60, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1(this: *mut Self, p1: in_place_index_t_1, p2: *mut tuple_a178) {
        __move_assignment_fd60::ctor_in_place_index_t_1(this as *mut __move_assignment_fd60, p1, p2);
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
    pub unsafe fn dtor(this: *mut Self) { __move_assignment_fd60::dtor(this as *mut __move_assignment_fd60); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_1449 {
    pub base: __move_assignment_fa7f,
}

impl __copy_assignment_1449 {
    #[inline]
    pub unsafe fn ctor_in_place_index_t_0(this: *mut Self, p1: in_place_index_t_0, p2: *mut tuple_7018) {
        __move_assignment_fa7f::ctor_in_place_index_t_0(this as *mut __move_assignment_fa7f, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1(this: *mut Self, p1: in_place_index_t_1, p2: *mut tuple_7018) {
        __move_assignment_fa7f::ctor_in_place_index_t_1(this as *mut __move_assignment_fa7f, p1, p2);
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
    pub unsafe fn dtor(this: *mut Self) { __move_assignment_fa7f::dtor(this as *mut __move_assignment_fa7f); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_de91 {
    pub base: __move_assignment_a907,
}

impl __copy_assignment_de91 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: *mut tuple_8365) -> Self {
        Self { base: __move_assignment_a907::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: tuple_tuple_ElementOfImplCorpusType) -> Self {
        Self { base: __move_assignment_a907::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_9e38 {
    pub base: __move_assignment_59b4,
}

impl __copy_assignment_9e38 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut FunctionType) -> Self {
        Self { base: __move_assignment_59b4::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_2, p2: *mut ArrayType) -> Self {
        Self { base: __move_assignment_59b4::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut StructType) -> Self {
        Self { base: __move_assignment_59b4::new_in_place_index_t_1(p1, p2) }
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
        __move_assignment_59b4::op_assign(this as *mut __move_assignment_59b4, p1 as *mut __move_assignment_59b4);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __move_assignment_59b4::dtor(this as *mut __move_assignment_59b4); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_i8_ElementOfImplCorpusType {
    pub base: __copy_assignment_6f27,
}

impl __impl_i8_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: i8) -> Self { Self { base: __copy_assignment_6f27::new(p1, p2) } }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __copy_assignment_6f27::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_CopyableAny_94ea {
    pub base: __copy_assignment_920f,
}

impl __impl_CopyableAny_94ea {
    #[inline]
    pub unsafe fn new_in_place_index_t_3(p1: in_place_index_t_3, p2: *mut CopyableAny) -> Self {
        Self { base: __copy_assignment_920f::new_in_place_index_t_3(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: *mut CopyableAny) -> Self {
        Self { base: __copy_assignment_920f::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: *mut CopyableAny) -> Self {
        Self { base: __copy_assignment_920f::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut CopyableAny) -> Self {
        Self { base: __copy_assignment_920f::new_in_place_index_t_1(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __copy_assignment_920f::dtor(this as *mut __copy_assignment_920f); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_CopyableAny_3f19 {
    pub base: __copy_assignment_e846,
}

impl __impl_CopyableAny_3f19 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: *mut CopyableAny) -> Self {
        Self { base: __copy_assignment_e846::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2(
        this: *mut Self,
        p1: in_place_index_t_2,
        p2: *mut tuple_list_tuple_string_CopyableAny,
    ) {
        __copy_assignment_e846::ctor_in_place_index_t_2(this as *mut __copy_assignment_e846, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1(this: *mut Self, p1: in_place_index_t_1, p2: *mut tuple_list_CopyableAny) {
        __copy_assignment_e846::ctor_in_place_index_t_1(this as *mut __copy_assignment_e846, p1, p2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __copy_assignment_e846::dtor(this as *mut __copy_assignment_e846); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_a508 {
    pub base: __copy_assignment_0dc8,
}

impl __impl_a508 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __copy_assignment_0dc8::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_2, p2: *mut tuple_cefd) -> Self {
        Self { base: __copy_assignment_0dc8::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __copy_assignment_0dc8::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_ElementOfImplCorpusType_i32 {
    pub base: __copy_assignment_6846,
}

impl __impl_ElementOfImplCorpusType_i32 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __copy_assignment_6846::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: i32) -> Self { Self { base: __copy_assignment_6846::new(p1, p2) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_5027 {
    pub base: __copy_assignment_1663,
}

impl __impl_5027 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_3, p2: *mut vector_u8) -> Self {
        Self { base: __copy_assignment_1663::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __copy_assignment_1663::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2(this: *mut Self, p1: in_place_index_t_2, p2: *mut list_tuple_i8) {
        __copy_assignment_1663::ctor_in_place_index_t_2(this as *mut __copy_assignment_1663, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1(this: *mut Self, p1: in_place_index_t_1, p2: *mut list_ff33) {
        __copy_assignment_1663::ctor_in_place_index_t_1(this as *mut __copy_assignment_1663, p1, p2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __copy_assignment_1663::dtor(this as *mut __copy_assignment_1663); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_49a2 {
    pub base: __copy_assignment_8804,
}

impl __impl_49a2 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_3, p2: *mut __Cr_vector_u16_afb8d) -> Self {
        Self { base: __copy_assignment_8804::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __copy_assignment_8804::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2(this: *mut Self, p1: in_place_index_t_2, p2: *mut list_tuple_i8) {
        __copy_assignment_8804::ctor_in_place_index_t_2(this as *mut __copy_assignment_8804, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1(this: *mut Self, p1: in_place_index_t_1, p2: *mut list_ff33) {
        __copy_assignment_8804::ctor_in_place_index_t_1(this as *mut __copy_assignment_8804, p1, p2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __copy_assignment_8804::dtor(this as *mut __copy_assignment_8804); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_ElementOfImplCorpusType_u32 {
    pub base: __copy_assignment_9e6e,
}

impl __impl_ElementOfImplCorpusType_u32 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: ElementOfImplCorpusType) -> Self {
        Self { base: __copy_assignment_9e6e::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: u32) -> Self { Self { base: __copy_assignment_9e6e::new(p1, p2) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_ExitCodeT_SignalT {
    pub base: __copy_assignment___traits_ExitCodeT_SignalT_0,
}

impl __impl_ExitCodeT_SignalT {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: ExitCodeT) -> Self {
        Self { base: __copy_assignment___traits_ExitCodeT_SignalT_0::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: SignalT) -> Self {
        Self { base: __copy_assignment___traits_ExitCodeT_SignalT_0::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_monostate_2404 {
    pub base: __copy_assignment_aea7,
}

impl __impl_monostate_2404 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0) -> Self { Self { base: __copy_assignment_aea7::new(p1) } }

    #[inline]
    pub unsafe fn new_monostate_ref(p1: in_place_index_t_0, p2: monostate) -> Self {
        Self { base: __copy_assignment_aea7::new_monostate_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: *mut vector_ASTNode) -> Self {
        Self { base: __copy_assignment_aea7::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut vector_Edge) -> Self {
        Self { base: __copy_assignment_aea7::new_in_place_index_t_1(p1, p2) }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2(this: *mut Self, p1: in_place_index_t_2, p2: *mut vector_ASTNode) {
        __copy_assignment_aea7::ctor_in_place_index_t_2(this as *mut __copy_assignment_aea7, p1, p2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __copy_assignment_aea7::dtor(this as *mut __copy_assignment_aea7); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_monostate_usize_382a {
    pub base: __copy_assignment_9ed2,
}

impl __impl_monostate_usize_382a {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0) -> Self { Self { base: __copy_assignment_9ed2::new(p1) } }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: f64) -> Self {
        Self { base: __copy_assignment_9ed2::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: usize) -> Self {
        Self { base: __copy_assignment_9ed2::new_in_place_index_t_1(p1, p2) }
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_in_place_index_t_3_string_ref_e2183(
        this: *mut Self,
        p1: in_place_index_t_3,
        p2: *const string,
    ) {
        __copy_assignment_9ed2::__variant_detail_ctor_in_place_index_t_3_string_ref_78d66(
            this as *mut __copy_assignment_9ed2,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_in_place_index_t_3_string_ref_654e3(
        this: *mut Self,
        p1: in_place_index_t_3,
        p2: *mut string,
    ) {
        __copy_assignment_9ed2::__variant_detail_ctor_in_place_index_t_3_string_ref_1b517(
            this as *mut __copy_assignment_9ed2,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __copy_assignment_9ed2::dtor(this as *mut __copy_assignment_9ed2); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_5eb5 {
    pub base: __copy_assignment_20e7,
}

impl __impl_5eb5 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: tuple_ElementOfImplCorpusType) -> Self {
        Self { base: __copy_assignment_20e7::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut tuple_7caf) -> Self {
        Self { base: __copy_assignment_20e7::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_e2d6 {
    pub base: __copy_assignment_f28d,
}

impl __impl_e2d6 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_2, p2: *mut tuple_07ea) -> Self {
        Self { base: __copy_assignment_f28d::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_0(this: *mut Self, p1: in_place_index_t_0, p2: *mut tuple_4b37) {
        __copy_assignment_f28d::ctor_in_place_index_t_0(this as *mut __copy_assignment_f28d, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1(this: *mut Self, p1: in_place_index_t_1, p2: *mut tuple_a178) {
        __copy_assignment_f28d::ctor_in_place_index_t_1(this as *mut __copy_assignment_f28d, p1, p2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __copy_assignment_f28d::dtor(this as *mut __copy_assignment_f28d); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_5f4a {
    pub base: __copy_assignment_1449,
}

impl __impl_5f4a {
    #[inline]
    pub unsafe fn ctor_in_place_index_t_0(this: *mut Self, p1: in_place_index_t_0, p2: *mut tuple_7018) {
        __copy_assignment_1449::ctor_in_place_index_t_0(this as *mut __copy_assignment_1449, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1(this: *mut Self, p1: in_place_index_t_1, p2: *mut tuple_7018) {
        __copy_assignment_1449::ctor_in_place_index_t_1(this as *mut __copy_assignment_1449, p1, p2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __copy_assignment_1449::dtor(this as *mut __copy_assignment_1449); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_bc6e {
    pub base: __copy_assignment_de91,
}

impl __impl_bc6e {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: *mut tuple_8365) -> Self {
        Self { base: __copy_assignment_de91::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: tuple_tuple_ElementOfImplCorpusType) -> Self {
        Self { base: __copy_assignment_de91::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_Flag_Flag {
    pub base: __copy_assignment___traits_Flag_Flag_0,
}

impl __impl_Flag_Flag {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: Flag) -> Self {
        Self { base: __copy_assignment___traits_Flag_Flag_0::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: Flag) -> Self {
        Self { base: __copy_assignment___traits_Flag_Flag_0::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_GenericKind_u32 {
    pub base: __copy_assignment___traits_GenericKind_u32_0,
}

impl __impl_GenericKind_u32 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: GenericKind) -> Self {
        Self { base: __copy_assignment___traits_GenericKind_u32_0::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: u32) -> Self {
        Self { base: __copy_assignment___traits_GenericKind_u32_0::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_FunctionType_e8f2 {
    pub base: __copy_assignment_9e38,
}

impl __impl_FunctionType_e8f2 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut FunctionType) -> Self {
        Self { base: __copy_assignment_9e38::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_2, p2: *mut ArrayType) -> Self {
        Self { base: __copy_assignment_9e38::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut StructType) -> Self {
        Self { base: __copy_assignment_9e38::new_in_place_index_t_1(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __copy_assignment_9e38::dtor(this as *mut __copy_assignment_9e38); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_NumType_RefType {
    pub base: __copy_assignment___traits_NumType_RefType_0,
}

impl __impl_NumType_RefType {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: NumType) -> Self {
        Self { base: __copy_assignment___traits_NumType_RefType_0::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut RefType) -> Self {
        Self { base: __copy_assignment___traits_NumType_RefType_0::new_in_place_index_t_1(p1, p2) }
    }
}

impl __impl_CopyableAny_94ea {
    #[inline]
    pub unsafe fn __variant_detail_ctor___impl_CopyableAny_94ea_ref_2b713(this: *mut Self, p1: *const Self) {
        __copy_assignment_920f::__variant_detail_ctor___copy_assignment_920f_ref_76964(
            this as *mut __copy_assignment_920f,
            p1 as *const __copy_assignment_920f,
        );
    }
}

impl __impl_CopyableAny_3f19 {
    #[inline]
    pub unsafe fn __variant_detail_ctor___impl_CopyableAny_3f19_ref_21049(this: *mut Self, p1: *const Self) {
        __copy_assignment_e846::__variant_detail_ctor___copy_assignment_e846_ref_41669(
            this as *mut __copy_assignment_e846,
            p1 as *const __copy_assignment_e846,
        );
    }
}

impl __impl_5027 {
    #[inline]
    pub unsafe fn __variant_detail_ctor___impl_5027_ref_800f8(this: *mut Self, p1: *const Self) {
        __copy_assignment_1663::__variant_detail_ctor___copy_assignment_1663_ref_22a33(
            this as *mut __copy_assignment_1663,
            p1 as *const __copy_assignment_1663,
        );
    }
}

impl __impl_49a2 {
    #[inline]
    pub unsafe fn __variant_detail_ctor___impl_49a2_ref_5ce14(this: *mut Self, p1: *const Self) {
        __copy_assignment_8804::__variant_detail_ctor___copy_assignment_8804_ref_6ab39(
            this as *mut __copy_assignment_8804,
            p1 as *const __copy_assignment_8804,
        );
    }
}

impl __impl_monostate_2404 {
    #[inline]
    pub unsafe fn __variant_detail_ctor___impl_monostate_2404_ref_64bc5(this: *mut Self, p1: *const Self) {
        __copy_assignment_aea7::__variant_detail_ctor___copy_assignment_aea7_ref_cc266(
            this as *mut __copy_assignment_aea7,
            p1 as *const __copy_assignment_aea7,
        );
    }
}

impl __impl_monostate_usize_382a {
    #[inline]
    pub unsafe fn __variant_detail_ctor___impl_monostate_usize_382a_ref_dad70(this: *mut Self, p1: *const Self) {
        __copy_assignment_9ed2::__variant_detail_ctor___copy_assignment_9ed2_ref_ed997(
            this as *mut __copy_assignment_9ed2,
            p1 as *const __copy_assignment_9ed2,
        );
    }
}

impl __impl_e2d6 {
    #[inline]
    pub unsafe fn __variant_detail_ctor___impl_e2d6_ref_3e03f(this: *mut Self, p1: *const Self) {
        __copy_assignment_f28d::__variant_detail_ctor___copy_assignment_f28d_ref_59536(
            this as *mut __copy_assignment_f28d,
            p1 as *const __copy_assignment_f28d,
        );
    }
}

impl __impl_5f4a {
    #[inline]
    pub unsafe fn __variant_detail_ctor___impl_5f4a_ref_73ec4(this: *mut Self, p1: *const Self) {
        __copy_assignment_1449::__variant_detail_ctor___copy_assignment_1449_ref_c7127(
            this as *mut __copy_assignment_1449,
            p1 as *const __copy_assignment_1449,
        );
    }
}

impl __impl_FunctionType_e8f2 {
    #[inline]
    pub unsafe fn __variant_detail_ctor___impl_FunctionType_e8f2_ref_0fd9d(this: *mut Self, p1: *const Self) {
        __copy_assignment_9e38::__variant_detail_ctor___copy_assignment_9e38_ref_15d6c(
            this as *mut __copy_assignment_9e38,
            p1 as *const __copy_assignment_9e38,
        );
    }
}

impl __impl_CopyableAny_94ea {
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
    pub unsafe fn __variant_detail_ctor___impl_CopyableAny_3f19_ref_962b3(this: *mut Self, p1: *mut Self) {
        __copy_assignment_e846::__variant_detail_ctor___copy_assignment_e846_ref_092a3(
            this as *mut __copy_assignment_e846,
            p1 as *mut __copy_assignment_e846,
        );
    }
}

impl __impl_5027 {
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
    pub unsafe fn __variant_detail_ctor___impl_49a2_ref_8ed27(this: *mut Self, p1: *mut Self) {
        __copy_assignment_8804::__variant_detail_ctor___copy_assignment_8804_ref_2b08e(
            this as *mut __copy_assignment_8804,
            p1 as *mut __copy_assignment_8804,
        );
    }
}

impl __impl_monostate_2404 {
    #[inline]
    pub unsafe fn __variant_detail_ctor___impl_monostate_2404_ref_6c8b5(this: *mut Self, p1: *mut Self) {
        __copy_assignment_aea7::__variant_detail_ctor___copy_assignment_aea7_ref_4d4ed(
            this as *mut __copy_assignment_aea7,
            p1 as *mut __copy_assignment_aea7,
        );
    }
}

impl __impl_monostate_usize_382a {
    #[inline]
    pub unsafe fn __variant_detail_ctor___impl_monostate_usize_382a_ref_310a1(this: *mut Self, p1: *mut Self) {
        __copy_assignment_9ed2::__variant_detail_ctor___copy_assignment_9ed2_ref_32973(
            this as *mut __copy_assignment_9ed2,
            p1 as *mut __copy_assignment_9ed2,
        );
    }
}

impl __impl_e2d6 {
    #[inline]
    pub unsafe fn __variant_detail_ctor___impl_e2d6_ref_e4bc3(this: *mut Self, p1: *mut Self) {
        __copy_assignment_f28d::__variant_detail_ctor___copy_assignment_f28d_ref_3b2f6(
            this as *mut __copy_assignment_f28d,
            p1 as *mut __copy_assignment_f28d,
        );
    }
}

impl __impl_5f4a {
    #[inline]
    pub unsafe fn __variant_detail_ctor___impl_5f4a_ref_2db2f(this: *mut Self, p1: *mut Self) {
        __copy_assignment_1449::__variant_detail_ctor___copy_assignment_1449_ref_6a2f4(
            this as *mut __copy_assignment_1449,
            p1 as *mut __copy_assignment_1449,
        );
    }
}

impl __impl_FunctionType_e8f2 {
    #[inline]
    pub unsafe fn __variant_detail_ctor___impl_FunctionType_e8f2_ref_0d368(this: *mut Self, p1: *mut Self) {
        __copy_assignment_9e38::__variant_detail_ctor___copy_assignment_9e38_ref_a3ebf(
            this as *mut __copy_assignment_9e38,
            p1 as *mut __copy_assignment_9e38,
        );
    }
}

impl __impl_monostate_2404 {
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

impl __impl_FunctionType_e8f2 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        __copy_assignment_9e38::op_assign(this as *mut __copy_assignment_9e38, p1 as *mut __copy_assignment_9e38);
        this
    }
}

impl __impl_GenericKind_u32 {
    #[inline]
    pub unsafe fn __assign_0_GenericKind_ref(this: *mut Self, __arg: *mut GenericKind) {
        __assignment___traits_GenericKind_u32::__assign_alt_0_GenericKind_GenericKind_ref(
            &raw mut (*this).base.base.base,
            __access___base::__access___get_alt_0___impl_GenericKind_u32_ref___impl_GenericKind_u32_ref_488_8b730(this),
            __arg,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_i8_ElementOfImplCorpusType {
    pub __impl_: __impl_i8_ElementOfImplCorpusType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_CopyableAny_dc04 {
    pub __impl_: __impl_CopyableAny_94ea,
}

impl rt::Destroy for variant_CopyableAny_dc04 {
    #[inline(always)]
    unsafe fn destroy(this: *mut variant_CopyableAny_dc04) { variant_CopyableAny_dc04::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_CopyableAny_f486 {
    pub __impl_: __impl_CopyableAny_3f19,
}

impl rt::Destroy for variant_CopyableAny_f486 {
    #[inline(always)]
    unsafe fn destroy(this: *mut variant_CopyableAny_f486) { variant_CopyableAny_f486::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_ede0 {
    pub __impl_: __impl_a508,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_ElementOfImplCorpusType_i32 {
    pub __impl_: __impl_ElementOfImplCorpusType_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_d3fa {
    pub __impl_: __impl_5027,
}

impl rt::Destroy for variant_d3fa {
    #[inline(always)]
    unsafe fn destroy(this: *mut variant_d3fa) { variant_d3fa::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_e1d0 {
    pub __impl_: __impl_49a2,
}

impl rt::Destroy for variant_e1d0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut variant_e1d0) { variant_e1d0::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_ElementOfImplCorpusType_u32 {
    pub __impl_: __impl_ElementOfImplCorpusType_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_ExitCodeT_SignalT {
    pub __impl_: __impl_ExitCodeT_SignalT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_monostate_0335 {
    pub __impl_: __impl_monostate_2404,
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_00fe {
    pub _empty: [u8; 8],
    pub __impl_: __impl_e2d6,
}

impl rt::Destroy for variant_00fe {
    #[inline(always)]
    unsafe fn destroy(this: *mut variant_00fe) { variant_00fe::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_37e9 {
    pub __impl_: __impl_5f4a,
}

impl rt::Destroy for variant_37e9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut variant_37e9) { variant_37e9::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_1f78 {
    pub _empty: [u8; 8],
    pub __impl_: __impl_bc6e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_Flag_Flag {
    pub __impl_: __impl_Flag_Flag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_GenericKind_u32 {
    pub __impl_: __impl_GenericKind_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_FunctionType_a37b {
    pub _empty: [u8; 8],
    pub __impl_: __impl_FunctionType_e8f2,
}

impl rt::Destroy for variant_FunctionType_a37b {
    #[inline(always)]
    unsafe fn destroy(this: *mut variant_FunctionType_a37b) { variant_FunctionType_a37b::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_NumType_RefType {
    pub _empty: [u8; 4],
    pub __impl_: __impl_NumType_RefType,
}

impl variant_monostate_0335 {
    #[inline]
    pub unsafe fn new_monostate_0() -> Self { Self { __impl_: __impl_monostate_2404::new(in_place_index_0) } }
}

impl variant_monostate_usize_0d8c {
    #[inline]
    pub unsafe fn new_monostate_0() -> Self { Self { __impl_: __impl_monostate_usize_382a::new(in_place_index_0) } }
}

impl variant_CopyableAny_dc04 {
    #[inline]
    pub unsafe fn __Cr_ctor_variant_CopyableAny_dc04_ref_1c58e(this: *mut Self, p1: *const Self) {
        __impl_CopyableAny_94ea::__variant_detail_ctor___impl_CopyableAny_94ea_ref_2b713(
            &raw mut (*this).__impl_,
            &raw const (*p1).__impl_,
        );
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
}

impl variant_d3fa {
    #[inline]
    pub unsafe fn __Cr_ctor_variant_d3fa_ref_ed424(this: *mut Self, p1: *const Self) {
        __impl_5027::__variant_detail_ctor___impl_5027_ref_800f8(&raw mut (*this).__impl_, &raw const (*p1).__impl_);
    }
}

impl variant_e1d0 {
    #[inline]
    pub unsafe fn __Cr_ctor_variant_e1d0_ref_36fee(this: *mut Self, p1: *const Self) {
        __impl_49a2::__variant_detail_ctor___impl_49a2_ref_5ce14(&raw mut (*this).__impl_, &raw const (*p1).__impl_);
    }
}

impl variant_monostate_0335 {
    #[inline]
    pub unsafe fn __Cr_ctor_variant_monostate_0335_ref_961f2(this: *mut Self, p1: *const Self) {
        __impl_monostate_2404::__variant_detail_ctor___impl_monostate_2404_ref_64bc5(
            &raw mut (*this).__impl_,
            &raw const (*p1).__impl_,
        );
    }
}

impl variant_monostate_usize_0d8c {
    #[inline]
    pub unsafe fn __Cr_ctor_variant_monostate_usize_0d8c_ref_a4d4d(this: *mut Self, p1: *const Self) {
        __impl_monostate_usize_382a::__variant_detail_ctor___impl_monostate_usize_382a_ref_dad70(
            &raw mut (*this).__impl_,
            &raw const (*p1).__impl_,
        );
    }
}

impl variant_00fe {
    #[inline]
    pub unsafe fn __Cr_ctor_variant_00fe_ref_b09a4(this: *mut Self, p1: *const Self) {
        __impl_e2d6::__variant_detail_ctor___impl_e2d6_ref_3e03f(&raw mut (*this).__impl_, &raw const (*p1).__impl_);
    }
}

impl variant_37e9 {
    #[inline]
    pub unsafe fn __Cr_ctor_variant_37e9_ref_5773c(this: *mut Self, p1: *const Self) {
        __impl_5f4a::__variant_detail_ctor___impl_5f4a_ref_73ec4(&raw mut (*this).__impl_, &raw const (*p1).__impl_);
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
}

impl variant_CopyableAny_dc04 {
    #[inline]
    pub unsafe fn __Cr_ctor_variant_CopyableAny_dc04_ref_29f64(this: *mut Self, p1: *mut Self) {
        __impl_CopyableAny_94ea::__variant_detail_ctor___impl_CopyableAny_94ea_ref_777a4(
            &raw mut (*this).__impl_,
            &raw mut (*p1).__impl_,
        );
    }
}

impl variant_CopyableAny_f486 {
    #[inline]
    pub unsafe fn __Cr_ctor_variant_CopyableAny_f486_ref_4af43(this: *mut Self, p1: *mut Self) {
        __impl_CopyableAny_3f19::__variant_detail_ctor___impl_CopyableAny_3f19_ref_962b3(
            &raw mut (*this).__impl_,
            &raw mut (*p1).__impl_,
        );
    }
}

impl variant_d3fa {
    #[inline]
    pub unsafe fn __Cr_ctor_variant_d3fa_ref_a55b2(this: *mut Self, p1: *mut Self) {
        __impl_5027::__variant_detail_ctor___impl_5027_ref_4ecce(&raw mut (*this).__impl_, &raw mut (*p1).__impl_);
    }
}

impl variant_e1d0 {
    #[inline]
    pub unsafe fn __Cr_ctor_variant_e1d0_ref_67dd9(this: *mut Self, p1: *mut Self) {
        __impl_49a2::__variant_detail_ctor___impl_49a2_ref_8ed27(&raw mut (*this).__impl_, &raw mut (*p1).__impl_);
    }
}

impl variant_monostate_0335 {
    #[inline]
    pub unsafe fn __Cr_ctor_variant_monostate_0335_ref_84373(this: *mut Self, p1: *mut Self) {
        __impl_monostate_2404::__variant_detail_ctor___impl_monostate_2404_ref_6c8b5(
            &raw mut (*this).__impl_,
            &raw mut (*p1).__impl_,
        );
    }
}

impl variant_monostate_usize_0d8c {
    #[inline]
    pub unsafe fn __Cr_ctor_variant_monostate_usize_0d8c_ref_5afe6(this: *mut Self, p1: *mut Self) {
        __impl_monostate_usize_382a::__variant_detail_ctor___impl_monostate_usize_382a_ref_310a1(
            &raw mut (*this).__impl_,
            &raw mut (*p1).__impl_,
        );
    }
}

impl variant_00fe {
    #[inline]
    pub unsafe fn __Cr_ctor_variant_00fe_ref_5fe48(this: *mut Self, p1: *mut Self) {
        __impl_e2d6::__variant_detail_ctor___impl_e2d6_ref_e4bc3(&raw mut (*this).__impl_, &raw mut (*p1).__impl_);
    }
}

impl variant_37e9 {
    #[inline]
    pub unsafe fn __Cr_ctor_variant_37e9_ref_4c451(this: *mut Self, p1: *mut Self) {
        __impl_5f4a::__variant_detail_ctor___impl_5f4a_ref_2db2f(&raw mut (*this).__impl_, &raw mut (*p1).__impl_);
    }
}

impl variant_FunctionType_a37b {
    #[inline]
    pub unsafe fn __Cr_ctor_variant_FunctionType_a37b_ref_efe21(this: *mut Self, p1: *mut Self) {
        __impl_FunctionType_e8f2::__variant_detail_ctor___impl_FunctionType_e8f2_ref_0d368(
            &raw mut (*this).__impl_,
            &raw mut (*p1).__impl_,
        );
    }
}

impl variant_ExitCodeT_SignalT {
    #[inline]
    pub unsafe fn new_ExitCodeT_0_0_0_ExitCodeT_0_0(__arg: ExitCodeT) -> Self {
        Self { __impl_: __impl_ExitCodeT_SignalT::new_in_place_index_t_0(in_place_index_0, __arg) }
    }

    #[inline]
    pub unsafe fn new_SignalT_0_0_0_SignalT_1_0(__arg: SignalT) -> Self {
        Self { __impl_: __impl_ExitCodeT_SignalT::new(in_place_index_1, __arg) }
    }
}

impl variant_monostate_0335 {
    #[inline]
    pub unsafe fn new_monostate_0_0_0_monostate_0_0(__arg: monostate) -> Self {
        Self { __impl_: __impl_monostate_2404::new_monostate_ref(in_place_index_0, __arg) }
    }

    #[inline]
    pub unsafe fn new_vector_Edge_0_0_af46(__arg: *mut vector_Edge) -> Self {
        Self { __impl_: __impl_monostate_2404::new_in_place_index_t_1(in_place_index_1, __arg) }
    }

    #[inline]
    pub unsafe fn ctor_849f(this: *mut Self, __arg: *mut vector_ASTNode) {
        __impl_monostate_2404::ctor_in_place_index_t_2(&raw mut (*this).__impl_, in_place_index_2, __arg);
    }

    #[inline]
    pub unsafe fn new_vector_ASTNode_0_dd4d(__arg: *mut vector_ASTNode) -> Self {
        Self { __impl_: __impl_monostate_2404::new_in_place_index_t_2(in_place_index_2, __arg) }
    }
}

impl variant_monostate_usize_0d8c {
    #[inline]
    pub unsafe fn ctor_string_ref_0_0_0_string_3_0(this: *mut Self, __arg: *const string) {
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
    pub unsafe fn ctor_string_0_0_0_string_3_0(this: *mut Self, __arg: *mut string) {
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
}

impl variant_NumType_RefType {
    #[inline]
    pub unsafe fn new_NumType_0_0_0_NumType_0_0(__arg: NumType) -> Self {
        Self { _empty: [0; 4], __impl_: __impl_NumType_RefType::new(in_place_index_0, __arg) }
    }
}

impl variant_i8_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn new_0_i8_i32_i8_0(p1: in_place_index_t_0, __args: i8) -> Self {
        Self { __impl_: __impl_i8_ElementOfImplCorpusType::new(in_place_index_0, __args) }
    }

    #[inline]
    pub unsafe fn new_1_3622(p1: in_place_index_t_1, __args: ElementOfImplCorpusType) -> Self {
        Self { __impl_: __impl_i8_ElementOfImplCorpusType::new_in_place_index_t_1(in_place_index_1, __args) }
    }
}

impl variant_CopyableAny_dc04 {
    #[inline]
    pub unsafe fn new_0_CopyableAny_i32_CopyableAny_0(p1: in_place_index_t_0, __args: *mut CopyableAny) -> Self {
        Self { __impl_: __impl_CopyableAny_94ea::new(in_place_index_0, __args) }
    }

    #[inline]
    pub unsafe fn new_1_CopyableAny_i32_CopyableAny_0(p1: in_place_index_t_1, __args: *mut CopyableAny) -> Self {
        Self { __impl_: __impl_CopyableAny_94ea::new_in_place_index_t_1(in_place_index_1, __args) }
    }

    #[inline]
    pub unsafe fn new_2_CopyableAny_i32_CopyableAny_0(p1: in_place_index_t_2, __args: *mut CopyableAny) -> Self {
        Self { __impl_: __impl_CopyableAny_94ea::new_in_place_index_t_2(in_place_index_2, __args) }
    }

    #[inline]
    pub unsafe fn new_3_CopyableAny_i32_CopyableAny_0(p1: in_place_index_t_3, __args: *mut CopyableAny) -> Self {
        Self { __impl_: __impl_CopyableAny_94ea::new_in_place_index_t_3(in_place_index_3, __args) }
    }
}

impl variant_CopyableAny_f486 {
    #[inline]
    pub unsafe fn new_0_CopyableAny_i32_CopyableAny_0(p1: in_place_index_t_0, __args: *mut CopyableAny) -> Self {
        Self { __impl_: __impl_CopyableAny_3f19::new(in_place_index_0, __args) }
    }

    #[inline]
    pub unsafe fn ctor_1_a546(this: *mut Self, p1: in_place_index_t_1, __args: *mut tuple_list_CopyableAny) {
        __impl_CopyableAny_3f19::ctor_in_place_index_t_1(&raw mut (*this).__impl_, in_place_index_1, __args);
    }

    #[inline]
    pub unsafe fn ctor_2_88f0(
        this: *mut Self,
        p1: in_place_index_t_2,
        __args: *mut tuple_list_tuple_string_CopyableAny,
    ) {
        __impl_CopyableAny_3f19::ctor_in_place_index_t_2(&raw mut (*this).__impl_, in_place_index_2, __args);
    }
}

impl variant_ede0 {
    #[inline]
    pub unsafe fn new_0_6369(p1: in_place_index_t_0, __args: ElementOfImplCorpusType) -> Self {
        Self { __impl_: __impl_a508::new_in_place_index_t_0(in_place_index_0, __args) }
    }

    #[inline]
    pub unsafe fn new_1_7d6d(p1: in_place_index_t_1, __args: ElementOfImplCorpusType) -> Self {
        Self { __impl_: __impl_a508::new_in_place_index_t_1(in_place_index_1, __args) }
    }

    #[inline]
    pub unsafe fn new_2_c53b(p1: in_place_index_t_2, __args: *mut tuple_cefd) -> Self {
        Self { __impl_: __impl_a508::new(in_place_index_2, __args) }
    }
}

impl variant_ElementOfImplCorpusType_i32 {
    #[inline]
    pub unsafe fn new_0_2c05(p1: in_place_index_t_0, __args: ElementOfImplCorpusType) -> Self {
        Self { __impl_: __impl_ElementOfImplCorpusType_i32::new_in_place_index_t_0(in_place_index_0, __args) }
    }

    #[inline]
    pub unsafe fn new_1_i32_i32_i32_0(p1: in_place_index_t_1, __args: i32) -> Self {
        Self { __impl_: __impl_ElementOfImplCorpusType_i32::new(in_place_index_1, __args) }
    }
}

impl variant_d3fa {
    #[inline]
    pub unsafe fn new_0_e1ed(p1: in_place_index_t_0, __args: ElementOfImplCorpusType) -> Self {
        Self { __impl_: __impl_5027::new_in_place_index_t_0(in_place_index_0, __args) }
    }

    #[inline]
    pub unsafe fn ctor_1_5ce8(this: *mut Self, p1: in_place_index_t_1, __args: *mut list_ff33) {
        __impl_5027::ctor_in_place_index_t_1(&raw mut (*this).__impl_, in_place_index_1, __args);
    }

    #[inline]
    pub unsafe fn ctor_2_list_tuple_i8_98f7(this: *mut Self, p1: in_place_index_t_2, __args: *mut list_tuple_i8) {
        __impl_5027::ctor_in_place_index_t_2(&raw mut (*this).__impl_, in_place_index_2, __args);
    }

    #[inline]
    pub unsafe fn new_3_vector_u8_i32_vector_u8_0(p1: in_place_index_t_3, __args: *mut vector_u8) -> Self {
        Self { __impl_: __impl_5027::new(in_place_index_3, __args) }
    }
}

impl variant_e1d0 {
    #[inline]
    pub unsafe fn new_0_c4e1(p1: in_place_index_t_0, __args: ElementOfImplCorpusType) -> Self {
        Self { __impl_: __impl_49a2::new_in_place_index_t_0(in_place_index_0, __args) }
    }

    #[inline]
    pub unsafe fn ctor_1_798f(this: *mut Self, p1: in_place_index_t_1, __args: *mut list_ff33) {
        __impl_49a2::ctor_in_place_index_t_1(&raw mut (*this).__impl_, in_place_index_1, __args);
    }

    #[inline]
    pub unsafe fn ctor_2_list_tuple_i8_51ac(this: *mut Self, p1: in_place_index_t_2, __args: *mut list_tuple_i8) {
        __impl_49a2::ctor_in_place_index_t_2(&raw mut (*this).__impl_, in_place_index_2, __args);
    }

    #[inline]
    pub unsafe fn new_3_vector_u16_i32_vector_u16_0(
        p1: in_place_index_t_3,
        __args: *mut __Cr_vector_u16_afb8d,
    ) -> Self {
        Self { __impl_: __impl_49a2::new(in_place_index_3, __args) }
    }
}

impl variant_ElementOfImplCorpusType_u32 {
    #[inline]
    pub unsafe fn new_0_22aa(p1: in_place_index_t_0, __args: ElementOfImplCorpusType) -> Self {
        Self { __impl_: __impl_ElementOfImplCorpusType_u32::new_in_place_index_t_0(in_place_index_0, __args) }
    }

    #[inline]
    pub unsafe fn new_1_u32_i32_u32_0(p1: in_place_index_t_1, __args: u32) -> Self {
        Self { __impl_: __impl_ElementOfImplCorpusType_u32::new(in_place_index_1, __args) }
    }
}

impl variant_09ab {
    #[inline]
    pub unsafe fn new_0_5270(p1: in_place_index_t_0, __args: tuple_ElementOfImplCorpusType) -> Self {
        Self { _empty: [0; 8], __impl_: __impl_5eb5::new_in_place_index_t_0(in_place_index_0, __args) }
    }

    #[inline]
    pub unsafe fn new_1_9f6c(p1: in_place_index_t_1, __args: *mut tuple_7caf) -> Self {
        Self { _empty: [0; 8], __impl_: __impl_5eb5::new(in_place_index_1, __args) }
    }
}

impl variant_00fe {
    #[inline]
    pub unsafe fn ctor_0_942a(this: *mut Self, p1: in_place_index_t_0, __args: *mut tuple_4b37) {
        __impl_e2d6::ctor_in_place_index_t_0(&raw mut (*this).__impl_, in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn ctor_1_28e5(this: *mut Self, p1: in_place_index_t_1, __args: *mut tuple_a178) {
        __impl_e2d6::ctor_in_place_index_t_1(&raw mut (*this).__impl_, in_place_index_1, __args);
    }

    #[inline]
    pub unsafe fn new_2_c8ba(p1: in_place_index_t_2, __args: *mut tuple_07ea) -> Self {
        Self { _empty: [0; 8], __impl_: __impl_e2d6::new(in_place_index_2, __args) }
    }
}

impl variant_37e9 {
    #[inline]
    pub unsafe fn ctor_0_a8bc(this: *mut Self, p1: in_place_index_t_0, __args: *mut tuple_7018) {
        __impl_5f4a::ctor_in_place_index_t_0(&raw mut (*this).__impl_, in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn ctor_1_74df(this: *mut Self, p1: in_place_index_t_1, __args: *mut tuple_7018) {
        __impl_5f4a::ctor_in_place_index_t_1(&raw mut (*this).__impl_, in_place_index_1, __args);
    }
}

impl variant_1f78 {
    #[inline]
    pub unsafe fn new_0_fdf6(p1: in_place_index_t_0, __args: *mut tuple_8365) -> Self {
        Self { _empty: [0; 8], __impl_: __impl_bc6e::new(in_place_index_0, __args) }
    }

    #[inline]
    pub unsafe fn new_1_cd70(p1: in_place_index_t_1, __args: tuple_tuple_ElementOfImplCorpusType) -> Self {
        Self { _empty: [0; 8], __impl_: __impl_bc6e::new_in_place_index_t_1(in_place_index_1, __args) }
    }
}

impl variant_Flag_Flag {
    #[inline]
    pub unsafe fn new_0_Flag_i32_Flag_0(p1: in_place_index_t_0, __args: Flag) -> Self {
        Self { __impl_: __impl_Flag_Flag::new(in_place_index_0, __args) }
    }

    #[inline]
    pub unsafe fn new_1_Flag_i32_Flag_0(p1: in_place_index_t_1, __args: Flag) -> Self {
        Self { __impl_: __impl_Flag_Flag::new_in_place_index_t_1(in_place_index_1, __args) }
    }
}

impl variant_GenericKind_u32 {
    #[inline]
    pub unsafe fn new_0_GenericKind_i32_GenericKind_0(p1: in_place_index_t_0, __args: GenericKind) -> Self {
        Self { __impl_: __impl_GenericKind_u32::new_in_place_index_t_0(in_place_index_0, __args) }
    }

    #[inline]
    pub unsafe fn new_1_u32_i32_u32_0(p1: in_place_index_t_1, __args: u32) -> Self {
        Self { __impl_: __impl_GenericKind_u32::new(in_place_index_1, __args) }
    }
}

impl variant_FunctionType_a37b {
    #[inline]
    pub unsafe fn new_0_FunctionType_dd09(p1: in_place_index_t_0, __args: *mut FunctionType) -> Self {
        Self { _empty: [0; 8], __impl_: __impl_FunctionType_e8f2::new_in_place_index_t_0(in_place_index_0, __args) }
    }

    #[inline]
    pub unsafe fn new_1_StructType_i32_StructType_0(p1: in_place_index_t_1, __args: *mut StructType) -> Self {
        Self { _empty: [0; 8], __impl_: __impl_FunctionType_e8f2::new_in_place_index_t_1(in_place_index_1, __args) }
    }

    #[inline]
    pub unsafe fn new_2_ArrayType_i32_ArrayType_0(p1: in_place_index_t_2, __args: *mut ArrayType) -> Self {
        Self { _empty: [0; 8], __impl_: __impl_FunctionType_e8f2::new(in_place_index_2, __args) }
    }
}

impl variant_NumType_RefType {
    #[inline]
    pub unsafe fn new_0_NumType_i32_NumType_0(p1: in_place_index_t_0, __args: NumType) -> Self {
        Self { _empty: [0; 4], __impl_: __impl_NumType_RefType::new(in_place_index_0, __args) }
    }

    #[inline]
    pub unsafe fn new_1_RefType_i32_RefType_0(p1: in_place_index_t_1, __args: *mut RefType) -> Self {
        Self { _empty: [0; 4], __impl_: __impl_NumType_RefType::new_in_place_index_t_1(in_place_index_1, __args) }
    }
}

impl variant_CopyableAny_dc04 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __impl_CopyableAny_94ea::dtor(&raw mut (*this).__impl_); }
}

impl variant_CopyableAny_f486 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __impl_CopyableAny_3f19::dtor(&raw mut (*this).__impl_); }
}

impl variant_d3fa {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __impl_5027::dtor(&raw mut (*this).__impl_); }
}

impl variant_e1d0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __impl_49a2::dtor(&raw mut (*this).__impl_); }
}

impl variant_monostate_0335 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __impl_monostate_2404::dtor(&raw mut (*this).__impl_); }
}

impl variant_monostate_usize_0d8c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __impl_monostate_usize_382a::dtor(&raw mut (*this).__impl_); }
}

impl variant_00fe {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __impl_e2d6::dtor(&raw mut (*this).__impl_); }
}

impl variant_37e9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __impl_5f4a::dtor(&raw mut (*this).__impl_); }
}

impl variant_FunctionType_a37b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __impl_FunctionType_e8f2::dtor(&raw mut (*this).__impl_); }
}

impl variant_monostate_0335 {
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
}

impl variant_FunctionType_a37b {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        __impl_FunctionType_e8f2::op_assign(&raw mut (*this).__impl_, &raw mut (*p1).__impl_);
        this
    }
}

impl variant_GenericKind_u32 {
    #[inline]
    pub unsafe fn op_assign_GenericKind_ref_07d1(this: *mut Self, __arg: *mut GenericKind) -> *mut Self {
        __impl_GenericKind_u32::__assign_0_GenericKind_ref(&raw mut (*this).__impl_, __arg);
        this
    }
}

impl variant_i8_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn emplace_0_i8_0_i8_0(this: *mut Self, __args: *mut i8) -> *mut i8 {
        __assignment_7f76::__emplace_0_i8(&raw mut (*this).__impl_.base.base.base, __args)
    }

    #[inline]
    pub unsafe fn emplace_1_df8a(
        this: *mut Self,
        __args: *mut ElementOfImplCorpusType,
    ) -> *mut ElementOfImplCorpusType {
        __assignment_7f76::__emplace_1_ElementOfImplCorpusType(&raw mut (*this).__impl_.base.base.base, __args)
    }
}

impl variant_CopyableAny_dc04 {
    #[inline]
    pub unsafe fn emplace_0_CopyableAny_0_CopyableAny_0(this: *mut Self, __args: *mut CopyableAny) -> *mut CopyableAny {
        __assignment_4429::__emplace_0_CopyableAny(&raw mut (*this).__impl_.base.base.base, __args)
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
    pub unsafe fn emplace_0_CopyableAny_0_CopyableAny_0(this: *mut Self, __args: *mut CopyableAny) -> *mut CopyableAny {
        __assignment_0557::__emplace_0_CopyableAny(&raw mut (*this).__impl_.base.base.base, __args)
    }

    #[inline]
    pub unsafe fn emplace_1_d3b9(this: *mut Self, __args: *mut tuple_list_CopyableAny) -> *mut tuple_list_CopyableAny {
        __assignment_0557::__emplace_1_tuple_list_CopyableAny(&raw mut (*this).__impl_.base.base.base, __args)
    }

    #[inline]
    pub unsafe fn emplace_2_8ccf(
        this: *mut Self,
        __args: *mut tuple_list_tuple_string_CopyableAny,
    ) -> *mut tuple_list_tuple_string_CopyableAny {
        __assignment_0557::__emplace_2_386b(&raw mut (*this).__impl_.base.base.base, __args)
    }
}

impl variant_ede0 {
    #[inline]
    pub unsafe fn emplace_0_7f4c(
        this: *mut Self,
        __args: *mut ElementOfImplCorpusType,
    ) -> *mut ElementOfImplCorpusType {
        __assignment_7871::__emplace_0_ElementOfImplCorpusType(&raw mut (*this).__impl_.base.base.base, __args)
    }

    #[inline]
    pub unsafe fn emplace_1_8cc0(
        this: *mut Self,
        __args: *mut ElementOfImplCorpusType,
    ) -> *mut ElementOfImplCorpusType {
        __assignment_7871::__emplace_1_ElementOfImplCorpusType(&raw mut (*this).__impl_.base.base.base, __args)
    }

    #[inline]
    pub unsafe fn emplace_2_655a(this: *mut Self, __args: *mut tuple_cefd) -> *mut tuple_cefd {
        __assignment_7871::__emplace_2_8083(&raw mut (*this).__impl_.base.base.base, __args)
    }
}

impl variant_ElementOfImplCorpusType_i32 {
    #[inline]
    pub unsafe fn emplace_0_a4a3(
        this: *mut Self,
        __args: *mut ElementOfImplCorpusType,
    ) -> *mut ElementOfImplCorpusType {
        __assignment_4de0::__emplace_0_ElementOfImplCorpusType(&raw mut (*this).__impl_.base.base.base, __args)
    }

    #[inline]
    pub unsafe fn emplace_1_i32_0_i32_0(this: *mut Self, __args: *mut i32) -> *mut i32 {
        __assignment_4de0::__emplace_1_i32(&raw mut (*this).__impl_.base.base.base, __args)
    }
}

impl variant_d3fa {
    #[inline]
    pub unsafe fn emplace_0_40f6(
        this: *mut Self,
        __args: *mut ElementOfImplCorpusType,
    ) -> *mut ElementOfImplCorpusType {
        __assignment_fcfa::__emplace_0_ElementOfImplCorpusType(&raw mut (*this).__impl_.base.base.base, __args)
    }

    #[inline]
    pub unsafe fn emplace_1_c9c3(this: *mut Self, __args: *mut list_ff33) -> *mut list_ff33 {
        __assignment_fcfa::__emplace_1_0f16(&raw mut (*this).__impl_.base.base.base, __args)
    }

    #[inline]
    pub unsafe fn emplace_2_list_tuple_i8_c9ca(this: *mut Self, __args: *mut list_tuple_i8) -> *mut list_tuple_i8 {
        __assignment_fcfa::__emplace_2_list_tuple_i8(&raw mut (*this).__impl_.base.base.base, __args)
    }

    #[inline]
    pub unsafe fn emplace_3_vector_u8_0_vector_u8_0(this: *mut Self, __args: *mut vector_u8) -> *mut vector_u8 {
        __assignment_fcfa::__emplace_3_vector_u8(&raw mut (*this).__impl_.base.base.base, __args)
    }
}

impl variant_e1d0 {
    #[inline]
    pub unsafe fn emplace_0_24b0(
        this: *mut Self,
        __args: *mut ElementOfImplCorpusType,
    ) -> *mut ElementOfImplCorpusType {
        __assignment_9978::__emplace_0_ElementOfImplCorpusType(&raw mut (*this).__impl_.base.base.base, __args)
    }

    #[inline]
    pub unsafe fn emplace_1_26b9(this: *mut Self, __args: *mut list_ff33) -> *mut list_ff33 {
        __assignment_9978::__emplace_1_b050(&raw mut (*this).__impl_.base.base.base, __args)
    }

    #[inline]
    pub unsafe fn emplace_2_list_tuple_i8_f673(this: *mut Self, __args: *mut list_tuple_i8) -> *mut list_tuple_i8 {
        __assignment_9978::__emplace_2_list_tuple_i8(&raw mut (*this).__impl_.base.base.base, __args)
    }

    #[inline]
    pub unsafe fn emplace_3_vector_u16_0_vector_u16_0(
        this: *mut Self,
        __args: *mut __Cr_vector_u16_afb8d,
    ) -> *mut __Cr_vector_u16_afb8d {
        __assignment_9978::__emplace_3_vector_u16(&raw mut (*this).__impl_.base.base.base, __args)
    }
}

impl variant_ElementOfImplCorpusType_u32 {
    #[inline]
    pub unsafe fn emplace_0_ce60(
        this: *mut Self,
        __args: *mut ElementOfImplCorpusType,
    ) -> *mut ElementOfImplCorpusType {
        __assignment_bfbe::__emplace_0_ElementOfImplCorpusType(&raw mut (*this).__impl_.base.base.base, __args)
    }

    #[inline]
    pub unsafe fn emplace_1_u32_0_u32_0(this: *mut Self, __args: *mut u32) -> *mut u32 {
        __assignment_bfbe::__emplace_1_u32(&raw mut (*this).__impl_.base.base.base, __args)
    }
}

impl variant_37e9 {
    #[inline]
    pub unsafe fn emplace_0_92ea(this: *mut Self, __args: *mut tuple_7018) -> *mut tuple_7018 {
        __assignment_60f8::__emplace_0_dd47(&raw mut (*this).__impl_.base.base.base, __args)
    }

    #[inline]
    pub unsafe fn emplace_1_72ee(this: *mut Self, __args: *mut tuple_7018) -> *mut tuple_7018 {
        __assignment_60f8::__emplace_1_e5b4(&raw mut (*this).__impl_.base.base.base, __args)
    }
}

impl variant_1f78 {
    #[inline]
    pub unsafe fn emplace_0_e8f7(this: *mut Self, __args: *mut tuple_8365) -> *mut tuple_8365 {
        __assignment_93cb::__emplace_0_b8dd(&raw mut (*this).__impl_.base.base.base, __args)
    }

    #[inline]
    pub unsafe fn emplace_1_c0ff(
        this: *mut Self,
        __args: *mut tuple_tuple_ElementOfImplCorpusType,
    ) -> *mut tuple_tuple_ElementOfImplCorpusType {
        __assignment_93cb::__emplace_1_055d(&raw mut (*this).__impl_.base.base.base, __args)
    }
}

impl variant_Flag_Flag {
    #[inline]
    pub unsafe fn emplace_0_Flag_0_Flag_0(this: *mut Self, __args: *mut Flag) -> *mut Flag {
        __assignment___traits_Flag_Flag::__emplace_0_Flag(&raw mut (*this).__impl_.base.base.base, __args)
    }

    #[inline]
    pub unsafe fn emplace_1_Flag_0_Flag_0(this: *mut Self, __args: *mut Flag) -> *mut Flag {
        __assignment___traits_Flag_Flag::__emplace_1_Flag(&raw mut (*this).__impl_.base.base.base, __args)
    }
}

impl variant_monostate_0335 {
    #[inline]
    pub unsafe fn emplace_monostate_0_0(this: *mut Self) -> *mut monostate {
        __assignment_a117::__emplace_0(&raw mut (*this).__impl_.base.base.base)
    }

    #[inline]
    pub unsafe fn emplace_vector_Edge_vector_Edge_ref_1_0(
        this: *mut Self,
        __args: *mut vector_Edge,
    ) -> *mut vector_Edge {
        __assignment_a117::__emplace_1_vector_Edge_ref(&raw mut (*this).__impl_.base.base.base, __args)
    }

    #[inline]
    pub unsafe fn emplace_vector_ASTNode_2_0(this: *mut Self) -> *mut vector_ASTNode {
        __assignment_a117::__emplace_2(&raw mut (*this).__impl_.base.base.base)
    }
}

impl variant_monostate_usize_0d8c {
    #[inline]
    pub unsafe fn emplace_f64_2_0(this: *mut Self) -> *mut f64 {
        __assignment_09bf::__emplace_2(&raw mut (*this).__impl_.base.base.base)
    }

    #[inline]
    pub unsafe fn emplace_string_3_0(this: *mut Self) -> *mut string {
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
}

impl variant_monostate_0335 {
    #[inline]
    pub unsafe fn emplace_vector_ASTNode_ASTNode_2_0(
        this: *mut Self,
        mut __il: initializer_list_ASTNode,
    ) -> *mut vector_ASTNode {
        __assignment_a117::__emplace_2_initializer_list_ASTNode_ref(
            &raw mut (*this).__impl_.base.base.base,
            &raw mut __il,
        )
    }
}

impl variant_i8_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn valueless_by_exception(self) -> bool {
        self.__impl_.base.base.base.base.base.base.base.base.valueless_by_exception()
    }
}

impl variant_CopyableAny_dc04 {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __base_1_CopyableAny_c312::valueless_by_exception(
            &raw const (*this).__impl_.base.base.base.base.base.base.base.base,
        )
    }
}

impl variant_CopyableAny_f486 {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __base_1_CopyableAny_5146::valueless_by_exception(
            &raw const (*this).__impl_.base.base.base.base.base.base.base.base,
        )
    }
}

impl variant_ede0 {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __base_0_af66::valueless_by_exception(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_ElementOfImplCorpusType_i32 {
    #[inline]
    pub unsafe fn valueless_by_exception(self) -> bool {
        self.__impl_.base.base.base.base.base.base.base.base.valueless_by_exception()
    }
}

impl variant_d3fa {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __base_1_49a7::valueless_by_exception(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_e1d0 {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __base_1_9e50::valueless_by_exception(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_ElementOfImplCorpusType_u32 {
    #[inline]
    pub unsafe fn valueless_by_exception(self) -> bool {
        self.__impl_.base.base.base.base.base.base.base.base.valueless_by_exception()
    }
}

impl variant_monostate_0335 {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __base_1_monostate_dce1::valueless_by_exception(
            &raw const (*this).__impl_.base.base.base.base.base.base.base.base,
        )
    }
}

impl variant_monostate_usize_0d8c {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __base_1_monostate_a896::valueless_by_exception(
            &raw const (*this).__impl_.base.base.base.base.base.base.base.base,
        )
    }
}

impl variant_09ab {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __base_0_f023::valueless_by_exception(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_00fe {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __base_1_2ded::valueless_by_exception(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_37e9 {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __base_1_9fc3::valueless_by_exception(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_1f78 {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __base_0_668b::valueless_by_exception(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_5f3a {
    #[inline]
    pub unsafe fn valueless_by_exception(self) -> bool {
        self.__impl_.base.base.base.base.base.base.base.base.valueless_by_exception()
    }
}

impl variant_Flag_Flag {
    #[inline]
    pub unsafe fn valueless_by_exception(self) -> bool {
        self.__impl_.base.base.base.base.base.base.base.base.valueless_by_exception()
    }
}

impl variant_GenericKind_u32 {
    #[inline]
    pub unsafe fn valueless_by_exception(self) -> bool {
        self.__impl_.base.base.base.base.base.base.base.base.valueless_by_exception()
    }
}

impl variant_FunctionType_a37b {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __base_1_FunctionType_a40a::valueless_by_exception(
            &raw const (*this).__impl_.base.base.base.base.base.base.base.base,
        )
    }
}

impl variant_NumType_RefType {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __base_0_NumType_RefType::valueless_by_exception(
            &raw const (*this).__impl_.base.base.base.base.base.base.base.base,
        )
    }
}

impl variant_i8_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn index(self) -> usize { self.__impl_.base.base.base.base.base.base.base.base.index() }
}

impl variant_CopyableAny_dc04 {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __base_1_CopyableAny_c312::index(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_CopyableAny_f486 {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __base_1_CopyableAny_5146::index(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_ede0 {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __base_0_af66::index(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_ElementOfImplCorpusType_i32 {
    #[inline]
    pub unsafe fn index(self) -> usize { self.__impl_.base.base.base.base.base.base.base.base.index() }
}

impl variant_d3fa {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __base_1_49a7::index(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_e1d0 {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __base_1_9e50::index(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_ElementOfImplCorpusType_u32 {
    #[inline]
    pub unsafe fn index(self) -> usize { self.__impl_.base.base.base.base.base.base.base.base.index() }
}

impl variant_monostate_0335 {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __base_1_monostate_dce1::index(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_monostate_usize_0d8c {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __base_1_monostate_a896::index(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_09ab {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __base_0_f023::index(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_00fe {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __base_1_2ded::index(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_37e9 {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __base_1_9fc3::index(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_1f78 {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __base_0_668b::index(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_5f3a {
    #[inline]
    pub unsafe fn index(self) -> usize { self.__impl_.base.base.base.base.base.base.base.base.index() }
}

impl variant_Flag_Flag {
    #[inline]
    pub unsafe fn index(self) -> usize { self.__impl_.base.base.base.base.base.base.base.base.index() }
}

impl variant_GenericKind_u32 {
    #[inline]
    pub unsafe fn index(self) -> usize { self.__impl_.base.base.base.base.base.base.base.base.index() }
}

impl variant_FunctionType_a37b {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __base_1_FunctionType_a40a::index(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_NumType_RefType {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __base_0_NumType_RefType::index(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

#[inline]
pub unsafe fn __holds_alternative_0_i8_ElementOfImplCorpusType(__v: variant_i8_ElementOfImplCorpusType) -> bool {
    __v.index() == 0
}

#[inline]
pub unsafe fn __holds_alternative_0_CopyableAny_0179(__v: *const variant_CopyableAny_dc04) -> bool {
    variant_CopyableAny_dc04::index(__v) == 0
}

#[inline]
pub unsafe fn __holds_alternative_0_CopyableAny_c8fb(__v: *const variant_CopyableAny_f486) -> bool {
    variant_CopyableAny_f486::index(__v) == 0
}

#[inline]
pub unsafe fn __holds_alternative_0_1484(__v: *const variant_ede0) -> bool { variant_ede0::index(__v) == 0 }

#[inline]
pub unsafe fn __holds_alternative_0_ElementOfImplCorpusType_i32(__v: variant_ElementOfImplCorpusType_i32) -> bool {
    __v.index() == 0
}

#[inline]
pub unsafe fn __holds_alternative_0_1556(__v: *const variant_d3fa) -> bool { variant_d3fa::index(__v) == 0 }

#[inline]
pub unsafe fn __holds_alternative_0_1ab0(__v: *const variant_e1d0) -> bool { variant_e1d0::index(__v) == 0 }

#[inline]
pub unsafe fn __holds_alternative_0_ElementOfImplCorpusType_u32(__v: variant_ElementOfImplCorpusType_u32) -> bool {
    __v.index() == 0
}

#[inline]
pub unsafe fn __holds_alternative_0_monostate_2f20(__v: *const variant_monostate_0335) -> bool {
    variant_monostate_0335::index(__v) == 0
}

#[inline]
pub unsafe fn __holds_alternative_0_monostate_9337(__v: *const variant_monostate_usize_0d8c) -> bool {
    variant_monostate_usize_0d8c::index(__v) == 0
}

#[inline]
pub unsafe fn __holds_alternative_0_45c8(__v: *const variant_09ab) -> bool { variant_09ab::index(__v) == 0 }

#[inline]
pub unsafe fn __holds_alternative_0_be20(__v: *const variant_00fe) -> bool { variant_00fe::index(__v) == 0 }

#[inline]
pub unsafe fn __holds_alternative_0_8313(__v: *const variant_37e9) -> bool { variant_37e9::index(__v) == 0 }

#[inline]
pub unsafe fn __holds_alternative_0_274a(__v: *const variant_1f78) -> bool { variant_1f78::index(__v) == 0 }

#[inline]
pub unsafe fn __holds_alternative_0_f765(__v: variant_5f3a) -> bool { __v.index() == 0 }

#[inline]
pub unsafe fn __holds_alternative_0_Flag_Flag(__v: variant_Flag_Flag) -> bool { __v.index() == 0 }

#[inline]
pub unsafe fn __holds_alternative_0_GenericKind_u32(__v: variant_GenericKind_u32) -> bool { __v.index() == 0 }

#[inline]
pub unsafe fn __holds_alternative_0_FunctionType_7565(__v: *const variant_FunctionType_a37b) -> bool {
    variant_FunctionType_a37b::index(__v) == 0
}

#[inline]
pub unsafe fn __holds_alternative_0_NumType_RefType(__v: *const variant_NumType_RefType) -> bool {
    variant_NumType_RefType::index(__v) == 0
}

#[inline]
pub unsafe fn __holds_alternative_1_i8_ElementOfImplCorpusType(__v: variant_i8_ElementOfImplCorpusType) -> bool {
    __v.index() == 1
}

#[inline]
pub unsafe fn __holds_alternative_1_CopyableAny_6e29(__v: *const variant_CopyableAny_dc04) -> bool {
    variant_CopyableAny_dc04::index(__v) == 1
}

#[inline]
pub unsafe fn __holds_alternative_1_CopyableAny_c0ff(__v: *const variant_CopyableAny_f486) -> bool {
    variant_CopyableAny_f486::index(__v) == 1
}

#[inline]
pub unsafe fn __holds_alternative_1_78ad(__v: *const variant_ede0) -> bool { variant_ede0::index(__v) == 1 }

#[inline]
pub unsafe fn __holds_alternative_1_ElementOfImplCorpusType_i32(__v: variant_ElementOfImplCorpusType_i32) -> bool {
    __v.index() == 1
}

#[inline]
pub unsafe fn __holds_alternative_1_ee11(__v: *const variant_d3fa) -> bool { variant_d3fa::index(__v) == 1 }

#[inline]
pub unsafe fn __holds_alternative_1_7fb5(__v: *const variant_e1d0) -> bool { variant_e1d0::index(__v) == 1 }

#[inline]
pub unsafe fn __holds_alternative_1_ElementOfImplCorpusType_u32(__v: variant_ElementOfImplCorpusType_u32) -> bool {
    __v.index() == 1
}

#[inline]
pub unsafe fn __holds_alternative_1_monostate_c32a(__v: *const variant_monostate_0335) -> bool {
    variant_monostate_0335::index(__v) == 1
}

#[inline]
pub unsafe fn __holds_alternative_1_monostate_00fe(__v: *const variant_monostate_usize_0d8c) -> bool {
    variant_monostate_usize_0d8c::index(__v) == 1
}

#[inline]
pub unsafe fn __holds_alternative_1_6666(__v: *const variant_09ab) -> bool { variant_09ab::index(__v) == 1 }

#[inline]
pub unsafe fn __holds_alternative_1_9a9b(__v: *const variant_00fe) -> bool { variant_00fe::index(__v) == 1 }

#[inline]
pub unsafe fn __holds_alternative_1_ff99(__v: *const variant_37e9) -> bool { variant_37e9::index(__v) == 1 }

#[inline]
pub unsafe fn __holds_alternative_1_03c5(__v: *const variant_1f78) -> bool { variant_1f78::index(__v) == 1 }

#[inline]
pub unsafe fn __holds_alternative_1_Flag_Flag(__v: variant_Flag_Flag) -> bool { __v.index() == 1 }

#[inline]
pub unsafe fn __holds_alternative_1_GenericKind_u32(__v: variant_GenericKind_u32) -> bool { __v.index() == 1 }

#[inline]
pub unsafe fn __holds_alternative_1_FunctionType_0b19(__v: *const variant_FunctionType_a37b) -> bool {
    variant_FunctionType_a37b::index(__v) == 1
}

#[inline]
pub unsafe fn __holds_alternative_1_NumType_RefType(__v: *const variant_NumType_RefType) -> bool {
    variant_NumType_RefType::index(__v) == 1
}

#[inline]
pub unsafe fn __holds_alternative_2_CopyableAny_61ba(__v: *const variant_CopyableAny_dc04) -> bool {
    variant_CopyableAny_dc04::index(__v) == 2
}

#[inline]
pub unsafe fn __holds_alternative_2_CopyableAny_03e6(__v: *const variant_CopyableAny_f486) -> bool {
    variant_CopyableAny_f486::index(__v) == 2
}

#[inline]
pub unsafe fn __holds_alternative_2_5a7a(__v: *const variant_ede0) -> bool { variant_ede0::index(__v) == 2 }

#[inline]
pub unsafe fn __holds_alternative_2_679d(__v: *const variant_d3fa) -> bool { variant_d3fa::index(__v) == 2 }

#[inline]
pub unsafe fn __holds_alternative_2_50df(__v: *const variant_e1d0) -> bool { variant_e1d0::index(__v) == 2 }

#[inline]
pub unsafe fn __holds_alternative_2_monostate_4b50(__v: *const variant_monostate_0335) -> bool {
    variant_monostate_0335::index(__v) == 2
}

#[inline]
pub unsafe fn __holds_alternative_2_monostate_447d(__v: *const variant_monostate_usize_0d8c) -> bool {
    variant_monostate_usize_0d8c::index(__v) == 2
}

#[inline]
pub unsafe fn __holds_alternative_2_6b5e(__v: *const variant_00fe) -> bool { variant_00fe::index(__v) == 2 }

#[inline]
pub unsafe fn __holds_alternative_2_FunctionType_386f(__v: *const variant_FunctionType_a37b) -> bool {
    variant_FunctionType_a37b::index(__v) == 2
}

#[inline]
pub unsafe fn __holds_alternative_3_CopyableAny_e5dc(__v: *const variant_CopyableAny_dc04) -> bool {
    variant_CopyableAny_dc04::index(__v) == 3
}

#[inline]
pub unsafe fn __holds_alternative_3_f576(__v: *const variant_d3fa) -> bool { variant_d3fa::index(__v) == 3 }

#[inline]
pub unsafe fn __holds_alternative_3_769f(__v: *const variant_e1d0) -> bool { variant_e1d0::index(__v) == 3 }

#[inline]
pub unsafe fn __holds_alternative_3_monostate_f7ee(__v: *const variant_monostate_usize_0d8c) -> bool {
    variant_monostate_usize_0d8c::index(__v) == 3
}

#[inline]
pub unsafe fn __holds_alternative_4_monostate_04a0(__v: *const variant_monostate_usize_0d8c) -> bool {
    variant_monostate_usize_0d8c::index(__v) == 4
}

#[inline]
pub unsafe fn holds_alternative_f64_monostate_3573(__v: *const variant_monostate_usize_0d8c) -> bool {
    __holds_alternative_2_monostate_447d(__v)
}

#[inline]
pub unsafe fn holds_alternative_monostate_ce10(__v: *const variant_monostate_0335) -> bool {
    __holds_alternative_0_monostate_2f20(__v)
}

#[inline]
pub unsafe fn holds_alternative_monostate_a41c(__v: *const variant_monostate_usize_0d8c) -> bool {
    __holds_alternative_0_monostate_9337(__v)
}

#[inline]
pub unsafe fn holds_alternative_string_monostate_35a2(__v: *const variant_monostate_usize_0d8c) -> bool {
    __holds_alternative_3_monostate_f7ee(__v)
}

#[inline]
pub unsafe fn holds_alternative_vector_Edge_8e65(__v: *const variant_monostate_0335) -> bool {
    __holds_alternative_1_monostate_c32a(__v)
}

#[inline]
pub unsafe fn holds_alternative_vector_ASTNode_fb5c(__v: *const variant_monostate_0335) -> bool {
    __holds_alternative_2_monostate_4b50(__v)
}

#[inline]
pub unsafe fn holds_alternative_vector_IRObject_d0de(__v: *const variant_monostate_usize_0d8c) -> bool {
    __holds_alternative_4_monostate_04a0(__v)
}

#[inline]
pub unsafe fn holds_alternative_u32_GenericKind_u32(__v: variant_GenericKind_u32) -> bool {
    __holds_alternative_1_GenericKind_u32(__v)
}

#[inline]
pub unsafe fn holds_alternative_usize_monostate_2952(__v: *const variant_monostate_usize_0d8c) -> bool {
    __holds_alternative_1_monostate_00fe(__v)
}

#[inline]
pub unsafe fn holds_alternative_dbca(__v: variant_5f3a) -> bool { __holds_alternative_0_f765(__v) }

#[inline]
pub unsafe fn __generic_get_0_24ba(__v: *const variant_i8_ElementOfImplCorpusType) -> *const i8 {
    if !__holds_alternative_0_i8_ElementOfImplCorpusType(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_0_0d72(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_3bcc(__v: *const variant_CopyableAny_dc04) -> *const CopyableAny {
    if !__holds_alternative_0_CopyableAny_0179(__v) {
        if variant_CopyableAny_dc04::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_0_8ec2(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_92e6(__v: *const variant_CopyableAny_f486) -> *const CopyableAny {
    if !__holds_alternative_0_CopyableAny_c8fb(__v) {
        if variant_CopyableAny_f486::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_0_1c96(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_866b(__v: *const variant_ede0) -> *const ElementOfImplCorpusType {
    if !__holds_alternative_0_1484(__v) {
        if variant_ede0::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_0_42c5(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_bff8(__v: *const variant_ElementOfImplCorpusType_i32) -> *const ElementOfImplCorpusType {
    if !__holds_alternative_0_ElementOfImplCorpusType_i32(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_0_b9a3(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_85ff(__v: *const variant_d3fa) -> *const ElementOfImplCorpusType {
    if !__holds_alternative_0_1556(__v) {
        if variant_d3fa::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_0_54cc(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_c810(__v: *const variant_e1d0) -> *const ElementOfImplCorpusType {
    if !__holds_alternative_0_1ab0(__v) {
        if variant_e1d0::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_0_c4a3(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_488d(__v: *const variant_ElementOfImplCorpusType_u32) -> *const ElementOfImplCorpusType {
    if !__holds_alternative_0_ElementOfImplCorpusType_u32(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_0_68fc(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_02d6(__v: *const variant_09ab) -> *const tuple_ElementOfImplCorpusType {
    if !__holds_alternative_0_45c8(__v) {
        if variant_09ab::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_0_6ccd(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_d5d0(__v: *const variant_00fe) -> *const tuple_4b37 {
    if !__holds_alternative_0_be20(__v) {
        if variant_00fe::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_0_b654(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_6e77(__v: *const variant_37e9) -> *const tuple_7018 {
    if !__holds_alternative_0_8313(__v) {
        if variant_37e9::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_0_edd5(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_c022(__v: *const variant_1f78) -> *const tuple_8365 {
    if !__holds_alternative_0_274a(__v) {
        if variant_1f78::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_0_a5e3(__v)).__value
}

#[inline]
pub unsafe fn __Cr___generic_get_0_variant_Flag_Flag_ref_variant_Flag_Flag_ref_1350_4a3d4(
    __v: *const variant_Flag_Flag,
) -> *const Flag {
    if !__holds_alternative_0_Flag_Flag(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__access___get_alt_0_variant_Flag_Flag_ref_variant_Flag_Flag_ref_495_cbc0c(__v))
        .__value
}

#[inline]
pub unsafe fn __generic_get_0_variant_GenericKind_u32_ref(__v: *const variant_GenericKind_u32) -> *const GenericKind {
    if !__holds_alternative_0_GenericKind_u32(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_0_variant_GenericKind_u32_ref(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_2271(__v: *const variant_FunctionType_a37b) -> *const FunctionType {
    if !__holds_alternative_0_FunctionType_7565(__v) {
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
    if !__holds_alternative_0_NumType_RefType(__v) {
        if variant_NumType_RefType::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__access___get_alt_0_variant_NumType_RefType_ref_variant_NumType_RefType_ref_495_daf5e(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_a360(__v: *mut variant_i8_ElementOfImplCorpusType) -> *mut i8 {
    if !__holds_alternative_0_i8_ElementOfImplCorpusType(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_0_bd3f(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_d859(__v: *mut variant_CopyableAny_dc04) -> *mut CopyableAny {
    if !__holds_alternative_0_CopyableAny_0179(__v) {
        if variant_CopyableAny_dc04::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_0_67ce(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_b5c6(__v: *mut variant_CopyableAny_f486) -> *mut CopyableAny {
    if !__holds_alternative_0_CopyableAny_c8fb(__v) {
        if variant_CopyableAny_f486::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_0_2c3d(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_60b1(__v: *mut variant_ede0) -> *mut ElementOfImplCorpusType {
    if !__holds_alternative_0_1484(__v) {
        if variant_ede0::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_0_e757(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_26b8(__v: *mut variant_ElementOfImplCorpusType_i32) -> *mut ElementOfImplCorpusType {
    if !__holds_alternative_0_ElementOfImplCorpusType_i32(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_0_cb50(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_3034(__v: *mut variant_d3fa) -> *mut ElementOfImplCorpusType {
    if !__holds_alternative_0_1556(__v) {
        if variant_d3fa::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_0_a2b7(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_eb7d(__v: *mut variant_e1d0) -> *mut ElementOfImplCorpusType {
    if !__holds_alternative_0_1ab0(__v) {
        if variant_e1d0::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_0_17d6(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_5e31(__v: *mut variant_ElementOfImplCorpusType_u32) -> *mut ElementOfImplCorpusType {
    if !__holds_alternative_0_ElementOfImplCorpusType_u32(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_0_0150(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_9d00(__v: *mut variant_09ab) -> *mut tuple_ElementOfImplCorpusType {
    if !__holds_alternative_0_45c8(__v) {
        if variant_09ab::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_0_e77c(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_c391(__v: *mut variant_00fe) -> *mut tuple_4b37 {
    if !__holds_alternative_0_be20(__v) {
        if variant_00fe::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_0_4c0b(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_d82a(__v: *mut variant_37e9) -> *mut tuple_7018 {
    if !__holds_alternative_0_8313(__v) {
        if variant_37e9::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_0_e912(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_1e9d(__v: *mut variant_1f78) -> *mut tuple_8365 {
    if !__holds_alternative_0_274a(__v) {
        if variant_1f78::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_0_41f0(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_6e4d(__v: *mut variant_5f3a) -> *mut Local_WasmModuleObject {
    if !__holds_alternative_0_f765(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_0_e654(__v)).__value
}

#[inline]
pub unsafe fn __Cr___generic_get_0_variant_Flag_Flag_ref_variant_Flag_Flag_ref_1350_3221d(
    __v: *mut variant_Flag_Flag,
) -> *mut Flag {
    if !__holds_alternative_0_Flag_Flag(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__access___get_alt_0_variant_Flag_Flag_ref_variant_Flag_Flag_ref_495_3187c(__v))
        .__value
}

#[inline]
pub unsafe fn __Cr___generic_get_0_variant_NumType_RefType_ref_variant_NumType_RefType_ref_1350_f7e9b(
    __v: *mut variant_NumType_RefType,
) -> *mut NumType {
    if !__holds_alternative_0_NumType_RefType(__v) {
        if variant_NumType_RefType::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__access___get_alt_0_variant_NumType_RefType_ref_variant_NumType_RefType_ref_495_10a2c(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_8d45(__v: *const variant_i8_ElementOfImplCorpusType) -> *const ElementOfImplCorpusType {
    if !__holds_alternative_1_i8_ElementOfImplCorpusType(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_1_74a7(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_8aba(__v: *const variant_CopyableAny_dc04) -> *const CopyableAny {
    if !__holds_alternative_1_CopyableAny_6e29(__v) {
        if variant_CopyableAny_dc04::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_1_ff85(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_53fe(__v: *const variant_CopyableAny_f486) -> *const tuple_list_CopyableAny {
    if !__holds_alternative_1_CopyableAny_c0ff(__v) {
        if variant_CopyableAny_f486::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_1_4345(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_f8d6(__v: *const variant_ede0) -> *const ElementOfImplCorpusType {
    if !__holds_alternative_1_78ad(__v) {
        if variant_ede0::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_1_5f34(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_0282(__v: *const variant_ElementOfImplCorpusType_i32) -> *const i32 {
    if !__holds_alternative_1_ElementOfImplCorpusType_i32(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_1_3389(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_f41b(__v: *const variant_d3fa) -> *const list_ff33 {
    if !__holds_alternative_1_ee11(__v) {
        if variant_d3fa::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_1_f1ab(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_3a25(__v: *const variant_e1d0) -> *const list_ff33 {
    if !__holds_alternative_1_7fb5(__v) {
        if variant_e1d0::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_1_021c(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_0ed0(__v: *const variant_ElementOfImplCorpusType_u32) -> *const u32 {
    if !__holds_alternative_1_ElementOfImplCorpusType_u32(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_1_1866(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_acf4(__v: *const variant_monostate_0335) -> *const vector_Edge {
    if !__holds_alternative_1_monostate_c32a(__v) {
        if variant_monostate_0335::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_1_a2cb(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_9241(__v: *const variant_09ab) -> *const tuple_7caf {
    if !__holds_alternative_1_6666(__v) {
        if variant_09ab::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_1_9593(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_e274(__v: *const variant_00fe) -> *const tuple_a178 {
    if !__holds_alternative_1_9a9b(__v) {
        if variant_00fe::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_1_85c0(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_3e5a(__v: *const variant_37e9) -> *const tuple_7018 {
    if !__holds_alternative_1_ff99(__v) {
        if variant_37e9::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_1_89aa(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_3b92(__v: *const variant_1f78) -> *const tuple_tuple_ElementOfImplCorpusType {
    if !__holds_alternative_1_03c5(__v) {
        if variant_1f78::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_1_6d21(__v)).__value
}

#[inline]
pub unsafe fn __Cr___generic_get_1_variant_Flag_Flag_ref_variant_Flag_Flag_ref_1350_3ce2f(
    __v: *const variant_Flag_Flag,
) -> *const Flag {
    if !__holds_alternative_1_Flag_Flag(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__access___get_alt_1_variant_Flag_Flag_ref_variant_Flag_Flag_ref_495_289f1(__v))
        .__value
}

#[inline]
pub unsafe fn __Cr___generic_get_1_variant_GenericKind_u32_ref_variant_GenericKind_u32_ref_1350_898d0(
    __v: *const variant_GenericKind_u32,
) -> *const u32 {
    if !__holds_alternative_1_GenericKind_u32(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__access___get_alt_1_variant_GenericKind_u32_ref_variant_GenericKind_u32_ref_495_38a8b(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_c61e(__v: *const variant_FunctionType_a37b) -> *const StructType {
    if !__holds_alternative_1_FunctionType_0b19(__v) {
        if variant_FunctionType_a37b::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_1_6c4d(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_variant_NumType_RefType_ref(__v: *const variant_NumType_RefType) -> *const RefType {
    if !__holds_alternative_1_NumType_RefType(__v) {
        if variant_NumType_RefType::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__access___get_alt_1_variant_NumType_RefType_ref_variant_NumType_RefType_ref_495_d19fb(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_bf4b(__v: *mut variant_i8_ElementOfImplCorpusType) -> *mut ElementOfImplCorpusType {
    if !__holds_alternative_1_i8_ElementOfImplCorpusType(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_d27f(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_d550(__v: *mut variant_CopyableAny_dc04) -> *mut CopyableAny {
    if !__holds_alternative_1_CopyableAny_6e29(__v) {
        if variant_CopyableAny_dc04::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_126e(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_bfb1(__v: *mut variant_CopyableAny_f486) -> *mut tuple_list_CopyableAny {
    if !__holds_alternative_1_CopyableAny_c0ff(__v) {
        if variant_CopyableAny_f486::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_d46f(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_fcb9(__v: *mut variant_ede0) -> *mut ElementOfImplCorpusType {
    if !__holds_alternative_1_78ad(__v) {
        if variant_ede0::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_9995(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_6e55(__v: *mut variant_ElementOfImplCorpusType_i32) -> *mut i32 {
    if !__holds_alternative_1_ElementOfImplCorpusType_i32(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_e979(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_bfb3(__v: *mut variant_d3fa) -> *mut list_ff33 {
    if !__holds_alternative_1_ee11(__v) {
        if variant_d3fa::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_d66e(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_3adb(__v: *mut variant_e1d0) -> *mut list_ff33 {
    if !__holds_alternative_1_7fb5(__v) {
        if variant_e1d0::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_c21c(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_d9df(__v: *mut variant_ElementOfImplCorpusType_u32) -> *mut u32 {
    if !__holds_alternative_1_ElementOfImplCorpusType_u32(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_f819(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_89b5(__v: *mut variant_monostate_0335) -> *mut vector_Edge {
    if !__holds_alternative_1_monostate_c32a(__v) {
        if variant_monostate_0335::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_4bee(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_738e(__v: *mut variant_monostate_usize_0d8c) -> *mut usize {
    if !__holds_alternative_1_monostate_00fe(__v) {
        if variant_monostate_usize_0d8c::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_22a0(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_2b51(__v: *mut variant_09ab) -> *mut tuple_7caf {
    if !__holds_alternative_1_6666(__v) {
        if variant_09ab::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_aaac(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_5d3b(__v: *mut variant_00fe) -> *mut tuple_a178 {
    if !__holds_alternative_1_9a9b(__v) {
        if variant_00fe::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_d296(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_eea0(__v: *mut variant_37e9) -> *mut tuple_7018 {
    if !__holds_alternative_1_ff99(__v) {
        if variant_37e9::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_0189(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_02e7(__v: *mut variant_1f78) -> *mut tuple_tuple_ElementOfImplCorpusType {
    if !__holds_alternative_1_03c5(__v) {
        if variant_1f78::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_2633(__v)).__value
}

#[inline]
pub unsafe fn __Cr___generic_get_1_variant_Flag_Flag_ref_variant_Flag_Flag_ref_1350_a151b(
    __v: *mut variant_Flag_Flag,
) -> *mut Flag {
    if !__holds_alternative_1_Flag_Flag(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__access___get_alt_1_variant_Flag_Flag_ref_variant_Flag_Flag_ref_495_2653e(__v))
        .__value
}

#[inline]
pub unsafe fn __Cr___generic_get_1_variant_GenericKind_u32_ref_variant_GenericKind_u32_ref_1350_44a6c(
    __v: *mut variant_GenericKind_u32,
) -> *mut u32 {
    if !__holds_alternative_1_GenericKind_u32(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__access___get_alt_1_variant_GenericKind_u32_ref_variant_GenericKind_u32_ref_495_9cd0c(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_2_4a2e(__v: *const variant_CopyableAny_dc04) -> *const CopyableAny {
    if !__holds_alternative_2_CopyableAny_61ba(__v) {
        if variant_CopyableAny_dc04::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_2_eee6(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_2_222f(__v: *const variant_CopyableAny_f486) -> *const tuple_list_tuple_string_CopyableAny {
    if !__holds_alternative_2_CopyableAny_03e6(__v) {
        if variant_CopyableAny_f486::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_2_788e(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_2_4880(__v: *const variant_ede0) -> *const tuple_cefd {
    if !__holds_alternative_2_5a7a(__v) {
        if variant_ede0::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_2_6ab3(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_2_cd18(__v: *const variant_d3fa) -> *const list_tuple_i8 {
    if !__holds_alternative_2_679d(__v) {
        if variant_d3fa::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_2_cbbd(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_2_c779(__v: *const variant_e1d0) -> *const list_tuple_i8 {
    if !__holds_alternative_2_50df(__v) {
        if variant_e1d0::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_2_3294(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_2_8ee0(__v: *const variant_monostate_0335) -> *const vector_ASTNode {
    if !__holds_alternative_2_monostate_4b50(__v) {
        if variant_monostate_0335::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_2_7be1(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_2_c88d(__v: *const variant_00fe) -> *const tuple_07ea {
    if !__holds_alternative_2_6b5e(__v) {
        if variant_00fe::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_2_8879(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_2_83f0(__v: *const variant_FunctionType_a37b) -> *const ArrayType {
    if !__holds_alternative_2_FunctionType_386f(__v) {
        if variant_FunctionType_a37b::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_2_81bc(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_2_ba6c(__v: *mut variant_CopyableAny_dc04) -> *mut CopyableAny {
    if !__holds_alternative_2_CopyableAny_61ba(__v) {
        if variant_CopyableAny_dc04::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_2_d5f1(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_2_1f34(__v: *mut variant_CopyableAny_f486) -> *mut tuple_list_tuple_string_CopyableAny {
    if !__holds_alternative_2_CopyableAny_03e6(__v) {
        if variant_CopyableAny_f486::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_2_7cf7(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_2_11be(__v: *mut variant_ede0) -> *mut tuple_cefd {
    if !__holds_alternative_2_5a7a(__v) {
        if variant_ede0::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_2_a2a7(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_2_07da(__v: *mut variant_d3fa) -> *mut list_tuple_i8 {
    if !__holds_alternative_2_679d(__v) {
        if variant_d3fa::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_2_e511(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_2_9fef(__v: *mut variant_e1d0) -> *mut list_tuple_i8 {
    if !__holds_alternative_2_50df(__v) {
        if variant_e1d0::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_2_0ff3(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_2_467f(__v: *mut variant_monostate_0335) -> *mut vector_ASTNode {
    if !__holds_alternative_2_monostate_4b50(__v) {
        if variant_monostate_0335::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_2_d319(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_2_07e4(__v: *mut variant_monostate_usize_0d8c) -> *mut f64 {
    if !__holds_alternative_2_monostate_447d(__v) {
        if variant_monostate_usize_0d8c::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_2_cd78(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_2_8a40(__v: *mut variant_00fe) -> *mut tuple_07ea {
    if !__holds_alternative_2_6b5e(__v) {
        if variant_00fe::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_2_97e3(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_3_f884(__v: *const variant_CopyableAny_dc04) -> *const CopyableAny {
    if !__holds_alternative_3_CopyableAny_e5dc(__v) {
        if variant_CopyableAny_dc04::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_3_159a(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_3_f15a(__v: *const variant_d3fa) -> *const vector_u8 {
    if !__holds_alternative_3_f576(__v) {
        if variant_d3fa::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_3_a872(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_3_c731(__v: *const variant_e1d0) -> *const __Cr_vector_u16_afb8d {
    if !__holds_alternative_3_769f(__v) {
        if variant_e1d0::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_3_fe03(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_3_214b(__v: *mut variant_CopyableAny_dc04) -> *mut CopyableAny {
    if !__holds_alternative_3_CopyableAny_e5dc(__v) {
        if variant_CopyableAny_dc04::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_3_b7a7(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_3_0b2e(__v: *mut variant_d3fa) -> *mut vector_u8 {
    if !__holds_alternative_3_f576(__v) {
        if variant_d3fa::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_3_1ae0(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_3_7d49(__v: *mut variant_e1d0) -> *mut __Cr_vector_u16_afb8d {
    if !__holds_alternative_3_769f(__v) {
        if variant_e1d0::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_3_910b(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_3_36c4(__v: *mut variant_monostate_usize_0d8c) -> *mut string {
    if !__holds_alternative_3_monostate_f7ee(__v) {
        if variant_monostate_usize_0d8c::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_3_07df(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_4_5381(__v: *mut variant_monostate_usize_0d8c) -> *mut vector_IRObject {
    if !__holds_alternative_4_monostate_04a0(__v) {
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
pub unsafe fn get_0_ElementOfImplCorpusType_i32(
    __v: *mut variant_ElementOfImplCorpusType_i32,
) -> *mut ElementOfImplCorpusType {
    __generic_get_0_26b8(__v)
}

#[inline]
pub unsafe fn get_0_c861(__v: *mut variant_d3fa) -> *mut ElementOfImplCorpusType { __generic_get_0_3034(__v) }

#[inline]
pub unsafe fn get_0_ebba(__v: *mut variant_e1d0) -> *mut ElementOfImplCorpusType { __generic_get_0_eb7d(__v) }

#[inline]
pub unsafe fn get_0_ElementOfImplCorpusType_u32(
    __v: *mut variant_ElementOfImplCorpusType_u32,
) -> *mut ElementOfImplCorpusType {
    __generic_get_0_5e31(__v)
}

#[inline]
pub unsafe fn get_0_09eb(__v: *mut variant_09ab) -> *mut tuple_ElementOfImplCorpusType { __generic_get_0_9d00(__v) }

#[inline]
pub unsafe fn get_0_b461(__v: *mut variant_00fe) -> *mut tuple_4b37 { __generic_get_0_c391(__v) }

#[inline]
pub unsafe fn get_0_dfc6(__v: *mut variant_37e9) -> *mut tuple_7018 { __generic_get_0_d82a(__v) }

#[inline]
pub unsafe fn get_0_d487(__v: *mut variant_1f78) -> *mut tuple_8365 { __generic_get_0_1e9d(__v) }

#[inline]
pub unsafe fn get_0_a86c(__v: *mut variant_5f3a) -> *mut Local_WasmModuleObject { __generic_get_0_6e4d(__v) }

#[inline]
pub unsafe fn get_0_Flag_Flag(__v: *mut variant_Flag_Flag) -> *mut Flag {
    __Cr___generic_get_0_variant_Flag_Flag_ref_variant_Flag_Flag_ref_1350_3221d(__v)
}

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
pub unsafe fn get_1_CopyableAny_c1b4(__v: *mut variant_CopyableAny_f486) -> *mut tuple_list_CopyableAny {
    __generic_get_1_bfb1(__v)
}

#[inline]
pub unsafe fn get_1_5438(__v: *mut variant_ede0) -> *mut ElementOfImplCorpusType { __generic_get_1_fcb9(__v) }

#[inline]
pub unsafe fn get_1_ElementOfImplCorpusType_i32(__v: *mut variant_ElementOfImplCorpusType_i32) -> *mut i32 {
    __generic_get_1_6e55(__v)
}

#[inline]
pub unsafe fn get_1_a522(__v: *mut variant_d3fa) -> *mut list_ff33 { __generic_get_1_bfb3(__v) }

#[inline]
pub unsafe fn get_1_9aae(__v: *mut variant_e1d0) -> *mut list_ff33 { __generic_get_1_3adb(__v) }

#[inline]
pub unsafe fn get_1_ElementOfImplCorpusType_u32(__v: *mut variant_ElementOfImplCorpusType_u32) -> *mut u32 {
    __generic_get_1_d9df(__v)
}

#[inline]
pub unsafe fn get_1_monostate_11ca(__v: *mut variant_monostate_0335) -> *mut vector_Edge { __generic_get_1_89b5(__v) }

#[inline]
pub unsafe fn get_1_monostate_40f5(__v: *mut variant_monostate_usize_0d8c) -> *mut usize { __generic_get_1_738e(__v) }

#[inline]
pub unsafe fn get_1_c0e3(__v: *mut variant_09ab) -> *mut tuple_7caf { __generic_get_1_2b51(__v) }

#[inline]
pub unsafe fn get_1_61b6(__v: *mut variant_00fe) -> *mut tuple_a178 { __generic_get_1_5d3b(__v) }

#[inline]
pub unsafe fn get_1_e70a(__v: *mut variant_37e9) -> *mut tuple_7018 { __generic_get_1_eea0(__v) }

#[inline]
pub unsafe fn get_1_8d26(__v: *mut variant_1f78) -> *mut tuple_tuple_ElementOfImplCorpusType {
    __generic_get_1_02e7(__v)
}

#[inline]
pub unsafe fn get_1_Flag_Flag(__v: *mut variant_Flag_Flag) -> *mut Flag {
    __Cr___generic_get_1_variant_Flag_Flag_ref_variant_Flag_Flag_ref_1350_a151b(__v)
}

#[inline]
pub unsafe fn get_1_GenericKind_u32(__v: *mut variant_GenericKind_u32) -> *mut u32 {
    __Cr___generic_get_1_variant_GenericKind_u32_ref_variant_GenericKind_u32_ref_1350_44a6c(__v)
}

#[inline]
pub unsafe fn get_2_CopyableAny_8738(__v: *mut variant_CopyableAny_dc04) -> *mut CopyableAny {
    __generic_get_2_ba6c(__v)
}

#[inline]
pub unsafe fn get_2_CopyableAny_8d9b(__v: *mut variant_CopyableAny_f486) -> *mut tuple_list_tuple_string_CopyableAny {
    __generic_get_2_1f34(__v)
}

#[inline]
pub unsafe fn get_2_21bd(__v: *mut variant_ede0) -> *mut tuple_cefd { __generic_get_2_11be(__v) }

#[inline]
pub unsafe fn get_2_a849(__v: *mut variant_d3fa) -> *mut list_tuple_i8 { __generic_get_2_07da(__v) }

#[inline]
pub unsafe fn get_2_9abc(__v: *mut variant_e1d0) -> *mut list_tuple_i8 { __generic_get_2_9fef(__v) }

#[inline]
pub unsafe fn get_2_monostate_746e(__v: *mut variant_monostate_0335) -> *mut vector_ASTNode {
    __generic_get_2_467f(__v)
}

#[inline]
pub unsafe fn get_2_monostate_bda9(__v: *mut variant_monostate_usize_0d8c) -> *mut f64 { __generic_get_2_07e4(__v) }

#[inline]
pub unsafe fn get_2_e3d3(__v: *mut variant_00fe) -> *mut tuple_07ea { __generic_get_2_8a40(__v) }

#[inline]
pub unsafe fn get_3_CopyableAny_0ef2(__v: *mut variant_CopyableAny_dc04) -> *mut CopyableAny {
    __generic_get_3_214b(__v)
}

#[inline]
pub unsafe fn get_3_3fce(__v: *mut variant_d3fa) -> *mut vector_u8 { __generic_get_3_0b2e(__v) }

#[inline]
pub unsafe fn get_3_fd47(__v: *mut variant_e1d0) -> *mut __Cr_vector_u16_afb8d { __generic_get_3_7d49(__v) }

#[inline]
pub unsafe fn get_3_monostate_da32(__v: *mut variant_monostate_usize_0d8c) -> *mut string { __generic_get_3_36c4(__v) }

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
pub unsafe fn get_0_ElementOfImplCorpusType_i32_1378(
    __v: *const variant_ElementOfImplCorpusType_i32,
) -> *const ElementOfImplCorpusType {
    __generic_get_0_bff8(__v)
}

#[inline]
pub unsafe fn get_0_6e70(__v: *const variant_d3fa) -> *const ElementOfImplCorpusType { __generic_get_0_85ff(__v) }

#[inline]
pub unsafe fn get_0_a0e4(__v: *const variant_e1d0) -> *const ElementOfImplCorpusType { __generic_get_0_c810(__v) }

#[inline]
pub unsafe fn get_0_ElementOfImplCorpusType_u32_1378(
    __v: *const variant_ElementOfImplCorpusType_u32,
) -> *const ElementOfImplCorpusType {
    __generic_get_0_488d(__v)
}

#[inline]
pub unsafe fn get_0_96e7(__v: *const variant_09ab) -> *const tuple_ElementOfImplCorpusType { __generic_get_0_02d6(__v) }

#[inline]
pub unsafe fn get_0_5dc2(__v: *const variant_00fe) -> *const tuple_4b37 { __generic_get_0_d5d0(__v) }

#[inline]
pub unsafe fn get_0_56a9(__v: *const variant_37e9) -> *const tuple_7018 { __generic_get_0_6e77(__v) }

#[inline]
pub unsafe fn get_0_e767(__v: *const variant_1f78) -> *const tuple_8365 { __generic_get_0_c022(__v) }

#[inline]
pub unsafe fn get_0_Flag_Flag_1378(__v: *const variant_Flag_Flag) -> *const Flag {
    __Cr___generic_get_0_variant_Flag_Flag_ref_variant_Flag_Flag_ref_1350_4a3d4(__v)
}

#[inline]
pub unsafe fn get_0_GenericKind_u32(__v: *const variant_GenericKind_u32) -> *const GenericKind {
    __generic_get_0_variant_GenericKind_u32_ref(__v)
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
pub unsafe fn get_1_CopyableAny_26f6(__v: *const variant_CopyableAny_f486) -> *const tuple_list_CopyableAny {
    __generic_get_1_53fe(__v)
}

#[inline]
pub unsafe fn get_1_29e2(__v: *const variant_ede0) -> *const ElementOfImplCorpusType { __generic_get_1_f8d6(__v) }

#[inline]
pub unsafe fn get_1_ElementOfImplCorpusType_i32_1378(__v: *const variant_ElementOfImplCorpusType_i32) -> *const i32 {
    __generic_get_1_0282(__v)
}

#[inline]
pub unsafe fn get_1_090c(__v: *const variant_d3fa) -> *const list_ff33 { __generic_get_1_f41b(__v) }

#[inline]
pub unsafe fn get_1_1a8c(__v: *const variant_e1d0) -> *const list_ff33 { __generic_get_1_3a25(__v) }

#[inline]
pub unsafe fn get_1_ElementOfImplCorpusType_u32_1378(__v: *const variant_ElementOfImplCorpusType_u32) -> *const u32 {
    __generic_get_1_0ed0(__v)
}

#[inline]
pub unsafe fn get_1_monostate_db46(__v: *const variant_monostate_0335) -> *const vector_Edge {
    __generic_get_1_acf4(__v)
}

#[inline]
pub unsafe fn get_1_5b72(__v: *const variant_09ab) -> *const tuple_7caf { __generic_get_1_9241(__v) }

#[inline]
pub unsafe fn get_1_1c26(__v: *const variant_00fe) -> *const tuple_a178 { __generic_get_1_e274(__v) }

#[inline]
pub unsafe fn get_1_3809(__v: *const variant_37e9) -> *const tuple_7018 { __generic_get_1_3e5a(__v) }

#[inline]
pub unsafe fn get_1_cbca(__v: *const variant_1f78) -> *const tuple_tuple_ElementOfImplCorpusType {
    __generic_get_1_3b92(__v)
}

#[inline]
pub unsafe fn get_1_Flag_Flag_1378(__v: *const variant_Flag_Flag) -> *const Flag {
    __Cr___generic_get_1_variant_Flag_Flag_ref_variant_Flag_Flag_ref_1350_3ce2f(__v)
}

#[inline]
pub unsafe fn get_1_GenericKind_u32_1378(__v: *const variant_GenericKind_u32) -> *const u32 {
    __Cr___generic_get_1_variant_GenericKind_u32_ref_variant_GenericKind_u32_ref_1350_898d0(__v)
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
pub unsafe fn get_2_CopyableAny_60b2(
    __v: *const variant_CopyableAny_f486,
) -> *const tuple_list_tuple_string_CopyableAny {
    __generic_get_2_222f(__v)
}

#[inline]
pub unsafe fn get_2_9d0d(__v: *const variant_ede0) -> *const tuple_cefd { __generic_get_2_4880(__v) }

#[inline]
pub unsafe fn get_2_e205(__v: *const variant_d3fa) -> *const list_tuple_i8 { __generic_get_2_cd18(__v) }

#[inline]
pub unsafe fn get_2_b3b2(__v: *const variant_e1d0) -> *const list_tuple_i8 { __generic_get_2_c779(__v) }

#[inline]
pub unsafe fn get_2_monostate_ed8f(__v: *const variant_monostate_0335) -> *const vector_ASTNode {
    __generic_get_2_8ee0(__v)
}

#[inline]
pub unsafe fn get_2_5680(__v: *const variant_00fe) -> *const tuple_07ea { __generic_get_2_c88d(__v) }

#[inline]
pub unsafe fn get_2_FunctionType_dbe6(__v: *const variant_FunctionType_a37b) -> *const ArrayType {
    __generic_get_2_83f0(__v)
}

#[inline]
pub unsafe fn get_3_CopyableAny_505c(__v: *const variant_CopyableAny_dc04) -> *const CopyableAny {
    __generic_get_3_f884(__v)
}

#[inline]
pub unsafe fn get_3_4e45(__v: *const variant_d3fa) -> *const vector_u8 { __generic_get_3_f15a(__v) }

#[inline]
pub unsafe fn get_3_019c(__v: *const variant_e1d0) -> *const __Cr_vector_u16_afb8d { __generic_get_3_c731(__v) }

#[inline]
pub unsafe fn get_f64_monostate_555e(__v: *mut variant_monostate_usize_0d8c) -> *mut f64 { get_2_monostate_bda9(__v) }

#[inline]
pub unsafe fn get_string_monostate_5b5a(__v: *mut variant_monostate_usize_0d8c) -> *mut string {
    get_3_monostate_da32(__v)
}

#[inline]
pub unsafe fn get_vector_Edge_6c68(__v: *mut variant_monostate_0335) -> *mut vector_Edge { get_1_monostate_11ca(__v) }

#[inline]
pub unsafe fn get_vector_ASTNode_5f90(__v: *mut variant_monostate_0335) -> *mut vector_ASTNode {
    get_2_monostate_746e(__v)
}

#[inline]
pub unsafe fn get_vector_IRObject_d9f3(__v: *mut variant_monostate_usize_0d8c) -> *mut vector_IRObject {
    get_4_monostate_8b5e(__v)
}

#[inline]
pub unsafe fn get_u32_GenericKind_u32(__v: *mut variant_GenericKind_u32) -> *mut u32 { get_1_GenericKind_u32(__v) }

#[inline]
pub unsafe fn get_usize_monostate_3a78(__v: *mut variant_monostate_usize_0d8c) -> *mut usize {
    get_1_monostate_40f5(__v)
}

#[inline]
pub unsafe fn get_6be7(__v: *mut variant_5f3a) -> *mut Local_WasmModuleObject { get_0_a86c(__v) }

#[inline]
pub unsafe fn get_NumType_NumType_RefType(__v: *mut variant_NumType_RefType) -> *mut NumType {
    get_0_NumType_RefType(__v)
}

#[inline]
pub unsafe fn get_vector_Edge_29ec(__v: *const variant_monostate_0335) -> *const vector_Edge {
    get_1_monostate_db46(__v)
}

#[inline]
pub unsafe fn get_vector_ASTNode_ed5d(__v: *const variant_monostate_0335) -> *const vector_ASTNode {
    get_2_monostate_ed8f(__v)
}

#[inline]
pub unsafe fn get_GenericKind_GenericKind_u32(__v: *const variant_GenericKind_u32) -> *const GenericKind {
    get_0_GenericKind_u32(__v)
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
    if !__v.is_null() && __holds_alternative_1_monostate_00fe(__v) {
        &raw const (*__access___variant::__get_alt_1_3c1d(__v)).__value
    } else {
        std::ptr::null::<usize>()
    }
}

#[inline]
pub unsafe fn __generic_get_if_1_const_variant_GenericKind_u32(__v: *const variant_GenericKind_u32) -> *const u32 {
    if !__v.is_null() && __holds_alternative_1_GenericKind_u32(*__v) {
        &raw const (*__access___variant::__access___get_alt_1_variant_GenericKind_u32_ref_variant_GenericKind_u32_ref_495_38a8b(__v)).__value
    } else {
        std::ptr::null::<u32>()
    }
}

#[inline]
pub unsafe fn __generic_get_if_1_const_variant_NumType_RefType(__v: *const variant_NumType_RefType) -> *const RefType {
    if !__v.is_null() && __holds_alternative_1_NumType_RefType(__v) {
        &raw const (*__access___variant::__access___get_alt_1_variant_NumType_RefType_ref_variant_NumType_RefType_ref_495_d19fb(__v)).__value
    } else {
        std::ptr::null::<RefType>()
    }
}

#[inline]
pub unsafe fn __generic_get_if_1_variant_GenericKind_u32(__v: *mut variant_GenericKind_u32) -> *mut u32 {
    if !__v.is_null() && __holds_alternative_1_GenericKind_u32(*__v) {
        &raw mut (*__access___variant::__access___get_alt_1_variant_GenericKind_u32_ref_variant_GenericKind_u32_ref_495_9cd0c(__v)).__value
    } else {
        std::ptr::null_mut::<u32>()
    }
}

#[inline]
pub unsafe fn __generic_get_if_1_variant_NumType_RefType(__v: *mut variant_NumType_RefType) -> *mut RefType {
    if !__v.is_null() && __holds_alternative_1_NumType_RefType(__v) {
        &raw mut (*__access___variant::__access___get_alt_1_variant_NumType_RefType_ref_variant_NumType_RefType_ref_495_ecc7d(__v)).__value
    } else {
        std::ptr::null_mut::<RefType>()
    }
}

#[inline]
pub unsafe fn __generic_get_if_2_f2ea(__v: *const variant_monostate_usize_0d8c) -> *const f64 {
    if !__v.is_null() && __holds_alternative_2_monostate_447d(__v) {
        &raw const (*__access___variant::__get_alt_2_6e90(__v)).__value
    } else {
        std::ptr::null::<f64>()
    }
}

#[inline]
pub unsafe fn __generic_get_if_3_631b(__v: *const variant_monostate_usize_0d8c) -> *const string {
    if !__v.is_null() && __holds_alternative_3_monostate_f7ee(__v) {
        &raw const (*__access___variant::__get_alt_3_34e9(__v)).__value
    } else {
        std::ptr::null::<string>()
    }
}

#[inline]
pub unsafe fn __generic_get_if_4_0c1a(__v: *const variant_monostate_usize_0d8c) -> *const vector_IRObject {
    if !__v.is_null() && __holds_alternative_4_monostate_04a0(__v) {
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
pub unsafe fn get_if_3_monostate_ee07(__v: *const variant_monostate_usize_0d8c) -> *const string {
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
pub unsafe fn get_if_string_monostate_92ff(__v: *const variant_monostate_usize_0d8c) -> *const string {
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
        0 => __Cr___invoke_Lambda_NumType_ref_Lambda_ref_NumType_ref_88_3b3ff(
            __visitor,
            (*__access___variant::__get_alt_0_ValType_ref(__vs)).__value,
        ),
        1 => __Cr___invoke_Lambda_RefType_ref_Lambda_ref_RefType_ref_88_ea2cd(
            __visitor,
            &raw const (*__access___variant::__get_alt_1_ValType_ref(__vs)).__value,
        ),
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
            __Cr___invoke_Lambda_NumType_ref_Lambda_ref_NumType_ref_88_ef753(
                __visitor,
                &raw const (*__access___variant::__get_alt_0_ValType_ref(__vs)).__value,
            );
        }
        1 => {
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
            __Cr___invoke_Lambda_NumType_ref_Lambda_ref_NumType_ref_88_1764f(
                __visitor,
                &raw const (*__access___variant::__get_alt_0_ValType_ref(__vs)).__value,
            );
        }
        1 => {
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
            __Cr___invoke_Lambda_FunctionType_ref_Lambda_ref_FunctionType_ref_88_d37a2(
                __visitor,
                &raw const (*__access___variant::__get_alt_0_adcc(__vs)).__value,
            );
        }
        1 => {
            __Cr___invoke_Lambda_StructType_ref_Lambda_ref_StructType_ref_88_2f34c(
                __visitor,
                &raw const (*__access___variant::__get_alt_1_6c4d(__vs)).__value,
            );
        }
        2 => {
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
        0 => __Cr___invoke_Lambda_FunctionType_ref_Lambda_ref_FunctionType_ref_88_4da3d(
            __visitor,
            &raw const (*__access___variant::__get_alt_0_adcc(__vs)).__value,
        ),
        1 => __Cr___invoke_Lambda_StructType_ref_Lambda_ref_StructType_ref_88_37692(
            __visitor,
            &raw const (*__access___variant::__get_alt_1_6c4d(__vs)).__value,
        ),
        2 => __Cr___invoke_Lambda_ArrayType_ref_Lambda_ref_ArrayType_ref_88_0ff03(
            __visitor,
            &raw const (*__access___variant::__get_alt_2_81bc(__vs)).__value,
        ),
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
            __Cr___invoke_Lambda_FunctionType_ref_Lambda_ref_FunctionType_ref_88_79bf2(
                __visitor,
                &raw mut (*__access___variant::__get_alt_0_1783(__vs)).__value,
            );
        }
        1 => {
            __Cr___invoke_Lambda_StructType_ref_Lambda_ref_StructType_ref_88_a0a41(
                __visitor,
                &raw mut (*__access___variant::__get_alt_1_b084(__vs)).__value,
            );
        }
        2 => {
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
            __Cr___invoke_Lambda_FunctionType_ref_Lambda_ref_FunctionType_ref_88_cbc63(
                __visitor,
                &raw mut (*__access___variant::__get_alt_0_1783(__vs)).__value,
            );
        }
        1 => {
            __Cr___invoke_Lambda_StructType_ref_Lambda_ref_StructType_ref_88_47def(
                __visitor,
                &raw mut (*__access___variant::__get_alt_1_b084(__vs)).__value,
            );
        }
        2 => {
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
            __Cr___invoke_Lambda_FunctionType_ref_Lambda_ref_FunctionType_ref_88_83f8b(
                __visitor,
                &raw mut (*__access___variant::__get_alt_0_1783(__vs)).__value,
            );
        }
        1 => {
            __Cr___invoke_Lambda_StructType_ref_Lambda_ref_StructType_ref_88_8b86b(
                __visitor,
                &raw mut (*__access___variant::__get_alt_1_b084(__vs)).__value,
            );
        }
        2 => {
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
            __Cr___invoke_Lambda_FunctionType_ref_Lambda_ref_FunctionType_ref_88_b0ccb(
                __visitor,
                &raw const (*__access___variant::__get_alt_0_adcc(__vs)).__value,
            );
        }
        1 => {
            __Cr___invoke_Lambda_StructType_ref_Lambda_ref_StructType_ref_88_0aa1e(
                __visitor,
                &raw const (*__access___variant::__get_alt_1_6c4d(__vs)).__value,
            );
        }
        2 => {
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
    let on_1 = variant_monostate_0335::index(__vs);
    match on_1 {
        0 => {}
        1 => {}
        2 => {
            __Cr___invoke_Lambda_vector_ASTNode_ref_Lambda_ref_vector_ASTNode_ref_88_1d0d4(
                __visitor,
                &raw mut (*__access___variant::__get_alt_2_d319(__vs)).__value,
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
    let on_1 = variant_monostate_0335::index(__vs);
    match on_1 {
        0 => __invoke_Lambda_monostate_ref(__visitor, (*__access___variant::__get_alt_0_0d70(__vs)).__value),
        1 => {
            __invoke_Lambda_vector_Edge_ref(__visitor, &raw const (*__access___variant::__get_alt_1_a2cb(__vs)).__value)
        }
        2 => __Cr___invoke_Lambda_vector_ASTNode_ref_Lambda_ref_vector_ASTNode_ref_88_7e0f3(
            __visitor,
            &raw const (*__access___variant::__get_alt_2_7be1(__vs)).__value,
        ),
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
            __invoke_d655(__visitor, (*__access___variant::__get_alt_0_42ca(__vs)).__value);
        }
        1 => {
            __invoke_BinaryOutputVisitor_usize_ref(__visitor, (*__access___variant::__get_alt_1_3c1d(__vs)).__value);
        }
        2 => {
            __invoke_BinaryOutputVisitor_f64_ref(__visitor, (*__access___variant::__get_alt_2_6e90(__vs)).__value);
        }
        3 => {
            __invoke_BinaryOutputVisitor_string_ref(
                __visitor,
                &raw const (*__access___variant::__get_alt_3_34e9(__vs)).__value,
            );
        }
        4 => {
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
        0 => {}
        1 => {
            __invoke_OutputVisitor_usize_ref(__visitor, (*__access___variant::__get_alt_1_3c1d(__vs)).__value);
        }
        2 => {
            __invoke_OutputVisitor_f64_ref(__visitor, (*__access___variant::__get_alt_2_6e90(__vs)).__value);
        }
        3 => {
            __invoke_OutputVisitor_string_ref(
                __visitor,
                &raw const (*__access___variant::__get_alt_3_34e9(__vs)).__value,
            );
        }
        4 => {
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
