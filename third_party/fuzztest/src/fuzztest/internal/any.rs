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
// From third_party/fuzztest/src/fuzztest/internal/any.h

use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, DriverActionSpec, EdgeKind, EdgeSpec, ModuleGraphSpec, OpKind,
    SourceModuleSpec, StmtSpec, SyntheticModuleKind, ThenExportSpec, ThenSettleKind, WrapperKind,
};
use crate::imports::{Json_ctor_Value_ref_6eaf1, Json_dtor_2e845, ctor_i8_ptr_i32_i8_ptr};
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__utility::exchange::{__Cr_exchange_T_mutrtcvoid_ref_42_9923b, __Cr_exchange_T_mutrtcvoid_ref_42_f4029};
use crate::lib::__utility::in_place::{
    in_place, in_place_t, in_place_type_t, in_place_type_t_8362, in_place_type_t_Flags, in_place_type_t_SharedFlag,
    in_place_type_t_array_Simd128_2, in_place_type_t_array_Simd128_3, in_place_type_t_array_Simd128_4,
    in_place_type_t_array_i32_4, in_place_type_t_array_u8_16, in_place_type_t_c315, in_place_type_t_pair_string_Value,
    in_place_type_t_tuple_CopyableAny_CopyableAny, in_place_type_t_tuple_tuple_CopyableAny,
    in_place_type_t_tuple_u8_ElementOfImplCorpusType,
};
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::{
    __Cr_vector_Edge_d92ad, __Cr_vector_Value_e452e, vector_DriverActionSpec, vector_EdgeSpec, vector_FieldType,
    vector_FuzzBinopOp, vector_JsType, vector_Module, vector_RecursionGroup, vector_SourceModuleSpec, vector_StmtSpec,
    vector_SubType, vector_ValType, vector_i32, vector_u16,
};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::json::value::Value;
use crate::lib::list::{
    list_6dd3, list_98dd, list_CopyableAny, list_ElementOfImplCorpusType, list_c7b7, list_c801, list_db77, list_ff33,
    list_i32, list_tuple_ElementOfImplCorpusType_u8, list_tuple_i8, list_tuple_string_CopyableAny,
    list_tuple_u8_ElementOfImplCorpusType,
};
use crate::lib::map::map_string_Value;
use crate::lib::set::set_i32;
use crate::lib::string::string;
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::tuple::{
    __Cr_tuple_273e7, __Cr_tuple_39ed7, tuple_1705, tuple_225c, tuple_292b, tuple_4b37, tuple_59c5, tuple_5abf,
    tuple_5bd2, tuple_7018, tuple_7caf, tuple_8356, tuple_8723, tuple_ASTNode_CopyableAny_CopyableAny,
    tuple_CopyableAny_7dda, tuple_CopyableAny_aefe, tuple_ElementOfImplCorpusType_u8, tuple_WasmOpcode_25df,
    tuple_WasmOpcode_7741, tuple_WasmOpcode_913c, tuple_WasmOpcode_Float32, tuple_WasmOpcode_Float32_Float32,
    tuple_WasmOpcode_ca5a, tuple_array_Simd128_4_a123, tuple_array_i32_4, tuple_b38f, tuple_c20e, tuple_cefd,
    tuple_d73d, tuple_f893, tuple_fff1, tuple_i32_i32_tuple_i32, tuple_i32_i32_vector_u8, tuple_i32_i32_vector_u8_bool,
    tuple_list_i32_list_i32, tuple_set_i32_set_i32, tuple_string_CopyableAny, tuple_string_Flags_vector_u16,
    tuple_string_Flags_vector_u8, tuple_string_string, tuple_vector_i32_i32,
};
use crate::lib::variant::{
    __Cr_variant_38731, __union_0_0_ElementOfImplCorpusType_i32, variant_00fe, variant_37e9, variant_CopyableAny_dc04,
    variant_CopyableAny_f486, variant_ElementOfImplCorpusType_u32, variant_ExitCodeT_SignalT,
    variant_FunctionType_a37b, variant_GenericKind_u32, variant_d3fa, variant_e1d0, variant_ede0,
    variant_i8_ElementOfImplCorpusType,
};
use crate::opaque::SharedFlagTag;
use crate::src::base::flags::Flags;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::simd128::Simd128;
use crate::src::regexp::regexp_flags::Flag;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::value_type::{GenericKind, Nullability, ValueType};
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::unittests::copies::lib::list::list_24c3;
use crate::test_::unittests::copies::lib::tuple::{__tuple_impl_2842, __tuple_impl_d752};
use crate::test_::unittests::copies::lib::variant::{variant_09ab, variant_1f78, variant_NumType_RefType};
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{FuzzBinopOp, FuzzExtMulPairwiseTree};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{
    ArrayType, FieldType, FunctionType, Module, NumType, RecursionGroup, RefType, StructType, SubType, ValType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::TypedDomainConcept;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{
    type_id_06ae, type_id_0f8b, type_id_15da, type_id_1f51, type_id_2102, type_id_2283, type_id_241d, type_id_2fb0,
    type_id_3146, type_id_34b3, type_id_3ada, type_id_4252, type_id_4329, type_id_4429, type_id_4665, type_id_4725,
    type_id_48de, type_id_50f1, type_id_552f, type_id_5b90, type_id_5d1b, type_id_6439, type_id_66cb, type_id_6e96,
    type_id_6f74, type_id_7437, type_id_7467, type_id_8812, type_id_8fe3, type_id_939f, type_id_955e, type_id_ASTNode,
    type_id_ArrayType, type_id_CopyableAny, type_id_DefaultExportKind, type_id_Domain_Value, type_id_DriverActionKind,
    type_id_DriverActionSpec, type_id_EdgeKind, type_id_EdgeSpec, type_id_ElementOfImplCorpusType, type_id_FieldType,
    type_id_Flag, type_id_Flags, type_id_Float32, type_id_FunctionType, type_id_FuzzBinopOp,
    type_id_FuzzExtMulPairwiseTree, type_id_GenericKind, type_id_Module, type_id_ModuleGraphSpec, type_id_Nullability,
    type_id_NumType, type_id_OpKind, type_id_RecursionGroup, type_id_RefType, type_id_SharedFlag, type_id_Simd128,
    type_id_SourceModuleSpec, type_id_StmtSpec, type_id_StructType, type_id_SubType, type_id_SyntheticModuleKind,
    type_id_ThenExportSpec, type_id_ThenSettleKind, type_id_ValType, type_id_Value, type_id_ValueType,
    type_id_WasmOpcode, type_id_WrapperKind, type_id_a1e3, type_id_a67a, type_id_a7ec, type_id_a832, type_id_a9ca,
    type_id_a9fd, type_id_aa8c, type_id_array_Simd128_2, type_id_array_Simd128_3, type_id_array_Simd128_4,
    type_id_array_i32_4, type_id_array_u8_16, type_id_b05c, type_id_b2e2, type_id_be35, type_id_bffd, type_id_bool,
    type_id_c352, type_id_c439, type_id_cdb1, type_id_e007, type_id_e09a, type_id_e589, type_id_eb47, type_id_f0bc,
    type_id_f2a4, type_id_f311, type_id_f64, type_id_f98e, type_id_fa09, type_id_fda6, type_id_i32, type_id_i8,
    type_id_list_CopyableAny, type_id_list_ElementOfImplCorpusType, type_id_list_i32, type_id_list_tuple_i8,
    type_id_list_tuple_string_CopyableAny, type_id_map_string_Value, type_id_pair_string_Value, type_id_set_i32,
    type_id_string, type_id_tuple_CopyableAny, type_id_tuple_CopyableAny_CopyableAny,
    type_id_tuple_ElementOfImplCorpusType, type_id_tuple_ElementOfImplCorpusType_u8, type_id_tuple_ModuleGraphSpec,
    type_id_tuple_WasmOpcode_Float32, type_id_tuple_WasmOpcode_Float32_Float32, type_id_tuple_array_i32_4,
    type_id_tuple_bool, type_id_tuple_f64, type_id_tuple_i32, type_id_tuple_i32_i32_tuple_i32,
    type_id_tuple_i32_i32_vector_u8, type_id_tuple_i32_i32_vector_u8_bool, type_id_tuple_i8,
    type_id_tuple_list_CopyableAny, type_id_tuple_list_i32_list_i32, type_id_tuple_set_i32_set_i32,
    type_id_tuple_string, type_id_tuple_string_CopyableAny, type_id_tuple_string_Flags_vector_u16,
    type_id_tuple_string_Flags_vector_u8, type_id_tuple_string_string, type_id_tuple_tuple_CopyableAny,
    type_id_tuple_u32, type_id_tuple_u8_ElementOfImplCorpusType, type_id_tuple_variant_Flag_Flag,
    type_id_tuple_vector_Module, type_id_tuple_vector_i32_i32, type_id_u16, type_id_u32, type_id_u8,
    type_id_variant_Flag_Flag, type_id_variant_GenericKind_u32, type_id_variant_NumType_RefType,
    type_id_vector_DriverActionSpec, type_id_vector_Edge, type_id_vector_EdgeSpec, type_id_vector_FieldType,
    type_id_vector_FuzzBinopOp, type_id_vector_Module, type_id_vector_RecursionGroup, type_id_vector_SourceModuleSpec,
    type_id_vector_StmtSpec, type_id_vector_SubType, type_id_vector_SyntheticModuleKind, type_id_vector_ValType,
    type_id_vector_Value, type_id_vector_i32, type_id_vector_u16, type_id_vector_u8,
};

/// Base class for both implementations of Any below, and should not be used
/// directly. The caller to the constructor decides if they want a copy operation
/// or not.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnyBase {
    pub vtable_: *const AnyBase_VTable,
    pub value_: *mut rt::c_void,
}

impl AnyBase {
    #[inline]
    pub unsafe fn new_bool(p1: in_place_t, p2: integral_constant<bool>, value: *mut bool) -> Self {
        Self { vtable_: AnyBase_new_bool_kVTable_36.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_i8(p1: in_place_t, p2: integral_constant<bool>, value: *mut i8) -> Self {
        Self { vtable_: AnyBase_new_i8_kVTable_36.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_f64(p1: in_place_t, p2: integral_constant<bool>, value: *mut f64) -> Self {
        Self { vtable_: AnyBase_new_f64_kVTable_36.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_CopyableAny(p1: in_place_t, p2: integral_constant<bool>, value: *mut CopyableAny) -> Self {
        Self { vtable_: AnyBase_new_CopyableAny_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_ElementOfImplCorpusType(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut ElementOfImplCorpusType,
    ) -> Self {
        Self { vtable_: AnyBase_new_ElementOfImplCorpusType_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_ASTNode(p1: in_place_t, p2: integral_constant<bool>, value: *mut ASTNode) -> Self {
        Self { vtable_: AnyBase_new_ASTNode_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_i32(p1: in_place_t, p2: integral_constant<bool>, value: *mut i32) -> Self {
        Self { vtable_: AnyBase_new_i32_kVTable_36.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_array_i32_4(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut __Cr_array_b7f31<i32, 4>,
    ) -> Self {
        Self { vtable_: AnyBase_new_array_i32_4_kVTable_36.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_array_u8_16(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut __Cr_array_b7f31<u8, 16>,
    ) -> Self {
        Self { vtable_: AnyBase_new_array_u8_16_kVTable_36.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_list_CopyableAny(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut list_CopyableAny,
    ) -> Self {
        Self { vtable_: AnyBase_new_list_CopyableAny_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_list_ElementOfImplCorpusType(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut list_ElementOfImplCorpusType,
    ) -> Self {
        Self { vtable_: AnyBase_new_list_ElementOfImplCorpusType_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_list_i32(p1: in_place_t, p2: integral_constant<bool>, value: *mut list_i32) -> Self {
        Self { vtable_: AnyBase_new_list_i32_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_list_tuple_i8(p1: in_place_t, p2: integral_constant<bool>, value: *mut list_tuple_i8) -> Self {
        Self { vtable_: AnyBase_new_list_tuple_i8_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_f878(p1: in_place_t, p2: integral_constant<bool>, value: *mut list_db77) -> Self {
        Self { vtable_: AnyBase_new_f878_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_674a(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut list_tuple_ElementOfImplCorpusType_u8,
    ) -> Self {
        Self { vtable_: AnyBase_new_674a_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_a3e8(p1: in_place_t, p2: integral_constant<bool>, value: *mut list_6dd3) -> Self {
        Self { vtable_: AnyBase_new_a3e8_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_list_tuple_string_CopyableAny(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut list_tuple_string_CopyableAny,
    ) -> Self {
        Self { vtable_: AnyBase_new_list_tuple_string_CopyableAny_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_f7e9(p1: in_place_t, p2: integral_constant<bool>, value: *mut list_ff33) -> Self {
        Self { vtable_: AnyBase_new_f7e9_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_2c33(p1: in_place_t, p2: integral_constant<bool>, value: *mut list_98dd) -> Self {
        Self { vtable_: AnyBase_new_2c33_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_1880(p1: in_place_t, p2: integral_constant<bool>, value: *mut list_c7b7) -> Self {
        Self { vtable_: AnyBase_new_1880_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_a5e0(p1: in_place_t, p2: integral_constant<bool>, value: *mut list_c801) -> Self {
        Self { vtable_: AnyBase_new_a5e0_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_3dbe(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut list_tuple_u8_ElementOfImplCorpusType,
    ) -> Self {
        Self { vtable_: AnyBase_new_3dbe_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_b964(p1: in_place_t, p2: integral_constant<bool>, value: *mut list_24c3) -> Self {
        Self { vtable_: AnyBase_new_b964_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_string(p1: in_place_t, p2: integral_constant<bool>, value: *mut string) -> Self {
        Self { vtable_: AnyBase_new_string_kVTable_36.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_tuple_bool(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut __Cr_tuple_39ed7<bool>,
    ) -> Self {
        Self { vtable_: AnyBase_new_tuple_bool_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_tuple_i8(p1: in_place_t, p2: integral_constant<bool>, value: *mut __Cr_tuple_39ed7<i8>) -> Self {
        Self { vtable_: AnyBase_new_tuple_i8_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_tuple_f64(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut __Cr_tuple_39ed7<f64>,
    ) -> Self {
        Self { vtable_: AnyBase_new_tuple_f64_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_77f2(p1: in_place_t, p2: integral_constant<bool>, value: *mut tuple_CopyableAny_7dda) -> Self {
        Self { vtable_: AnyBase_new_77f2_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_d9d3(p1: in_place_t, p2: integral_constant<bool>, value: *mut tuple_CopyableAny_aefe) -> Self {
        Self { vtable_: AnyBase_new_d9d3_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_tuple_CopyableAny_CopyableAny(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut __Cr_tuple_273e7<CopyableAny, CopyableAny, __tuple_impl_d752>,
    ) -> Self {
        Self { vtable_: AnyBase_new_tuple_CopyableAny_CopyableAny_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_tuple_CopyableAny(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut __Cr_tuple_39ed7<CopyableAny>,
    ) -> Self {
        Self { vtable_: AnyBase_new_tuple_CopyableAny_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_a294(p1: in_place_t, p2: integral_constant<bool>, value: *mut tuple_b38f) -> Self {
        Self { vtable_: AnyBase_new_a294_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_881a(p1: in_place_t, p2: integral_constant<bool>, value: *mut tuple_1705) -> Self {
        Self { vtable_: AnyBase_new_881a_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_3876(p1: in_place_t, p2: integral_constant<bool>, value: *mut tuple_c20e) -> Self {
        Self { vtable_: AnyBase_new_3876_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_5508(p1: in_place_t, p2: integral_constant<bool>, value: *mut tuple_5abf) -> Self {
        Self { vtable_: AnyBase_new_5508_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_090e(p1: in_place_t, p2: integral_constant<bool>, value: *mut tuple_8723) -> Self {
        Self { vtable_: AnyBase_new_090e_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_c92f(p1: in_place_t, p2: integral_constant<bool>, value: *mut tuple_59c5) -> Self {
        Self { vtable_: AnyBase_new_c92f_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_301e(p1: in_place_t, p2: integral_constant<bool>, value: *mut tuple_cefd) -> Self {
        Self { vtable_: AnyBase_new_301e_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_938a(p1: in_place_t, p2: integral_constant<bool>, value: *mut tuple_225c) -> Self {
        Self { vtable_: AnyBase_new_938a_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_d444(p1: in_place_t, p2: integral_constant<bool>, value: *mut tuple_292b) -> Self {
        Self { vtable_: AnyBase_new_d444_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_tuple_ElementOfImplCorpusType_u8(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut tuple_ElementOfImplCorpusType_u8,
    ) -> Self {
        Self { vtable_: AnyBase_new_tuple_ElementOfImplCorpusType_u8_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_tuple_ElementOfImplCorpusType(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut __Cr_tuple_39ed7<usize>,
    ) -> Self {
        Self { vtable_: AnyBase_new_tuple_ElementOfImplCorpusType_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_ef3c(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut tuple_ASTNode_CopyableAny_CopyableAny,
    ) -> Self {
        Self { vtable_: AnyBase_new_ef3c_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_tuple_i32_i32_tuple_i32(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut tuple_i32_i32_tuple_i32,
    ) -> Self {
        Self { vtable_: AnyBase_new_tuple_i32_i32_tuple_i32_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_tuple_i32_i32_vector_u8_bool(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut tuple_i32_i32_vector_u8_bool,
    ) -> Self {
        Self { vtable_: AnyBase_new_tuple_i32_i32_vector_u8_bool_kVTable_36.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_tuple_i32_i32_vector_u8(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut tuple_i32_i32_vector_u8,
    ) -> Self {
        Self { vtable_: AnyBase_new_tuple_i32_i32_vector_u8_kVTable_36.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_tuple_i32(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut __Cr_tuple_39ed7<i32>,
    ) -> Self {
        Self { vtable_: AnyBase_new_tuple_i32_kVTable_36.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_tuple_array_i32_4(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut tuple_array_i32_4,
    ) -> Self {
        Self { vtable_: AnyBase_new_tuple_array_i32_4_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_tuple_list_CopyableAny(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut __Cr_tuple_39ed7<list_CopyableAny>,
    ) -> Self {
        Self { vtable_: AnyBase_new_tuple_list_CopyableAny_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_tuple_list_i32_list_i32(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut tuple_list_i32_list_i32,
    ) -> Self {
        Self { vtable_: AnyBase_new_tuple_list_i32_list_i32_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_0124(p1: in_place_t, p2: integral_constant<bool>, value: *mut tuple_fff1) -> Self {
        Self { vtable_: AnyBase_new_0124_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_73fd(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    ) -> Self {
        Self { vtable_: AnyBase_new_73fd_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_be08(p1: in_place_t, p2: integral_constant<bool>, value: *mut tuple_4b37) -> Self {
        Self { vtable_: AnyBase_new_be08_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_c99d(p1: in_place_t, p2: integral_constant<bool>, value: *mut tuple_7018) -> Self {
        Self { vtable_: AnyBase_new_c99d_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_6b78(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut __Cr_tuple_39ed7<list_c801>,
    ) -> Self {
        Self { vtable_: AnyBase_new_6b78_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_f6ff(p1: in_place_t, p2: integral_constant<bool>, value: *mut tuple_5bd2) -> Self {
        Self { vtable_: AnyBase_new_f6ff_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_06e7(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut __Cr_tuple_39ed7<list_24c3>,
    ) -> Self {
        Self { vtable_: AnyBase_new_06e7_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_tuple_string_CopyableAny(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut tuple_string_CopyableAny,
    ) -> Self {
        Self { vtable_: AnyBase_new_tuple_string_CopyableAny_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_tuple_string_string(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut tuple_string_string,
    ) -> Self {
        Self { vtable_: AnyBase_new_tuple_string_string_kVTable_36.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_tuple_string(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut __Cr_tuple_39ed7<string>,
    ) -> Self {
        Self { vtable_: AnyBase_new_tuple_string_kVTable_36.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_581f(p1: in_place_t, p2: integral_constant<bool>, value: *mut tuple_8356) -> Self {
        Self { vtable_: AnyBase_new_581f_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_tuple_tuple_CopyableAny(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
    ) -> Self {
        Self { vtable_: AnyBase_new_tuple_tuple_CopyableAny_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_8700(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>,
    ) -> Self {
        Self { vtable_: AnyBase_new_8700_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_29bb(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut __Cr_tuple_39ed7<tuple_fff1>,
    ) -> Self {
        Self { vtable_: AnyBase_new_29bb_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_021a(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut __Cr_tuple_39ed7<tuple_f893>,
    ) -> Self {
        Self { vtable_: AnyBase_new_021a_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_3961(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>,
    ) -> Self {
        Self { vtable_: AnyBase_new_3961_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_9511(p1: in_place_t, p2: integral_constant<bool>, value: *mut tuple_7caf) -> Self {
        Self { vtable_: AnyBase_new_9511_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_3d57(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut __Cr_tuple_39ed7<variant_09ab>,
    ) -> Self {
        Self { vtable_: AnyBase_new_3d57_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_86ee(p1: in_place_t, p2: integral_constant<bool>, value: *mut tuple_d73d) -> Self {
        Self { vtable_: AnyBase_new_86ee_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_5909(p1: in_place_t, p2: integral_constant<bool>, value: *mut tuple_f893) -> Self {
        Self { vtable_: AnyBase_new_5909_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_tuple_variant_Flag_Flag(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut __Cr_tuple_39ed7<variant_ExitCodeT_SignalT>,
    ) -> Self {
        Self { vtable_: AnyBase_new_tuple_variant_Flag_Flag_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_tuple_vector_i32_i32(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut tuple_vector_i32_i32,
    ) -> Self {
        Self { vtable_: AnyBase_new_tuple_vector_i32_i32_kVTable_36.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_tuple_u8_ElementOfImplCorpusType(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut __Cr_tuple_273e7<u8, ElementOfImplCorpusType, __tuple_impl_2842>,
    ) -> Self {
        Self { vtable_: AnyBase_new_tuple_u8_ElementOfImplCorpusType_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_tuple_u32(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut __Cr_tuple_39ed7<u32>,
    ) -> Self {
        Self { vtable_: AnyBase_new_tuple_u32_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_f902(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut variant_i8_ElementOfImplCorpusType,
    ) -> Self {
        Self { vtable_: AnyBase_new_f902_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_faa6(p1: in_place_t, p2: integral_constant<bool>, value: *mut variant_CopyableAny_dc04) -> Self {
        Self { vtable_: AnyBase_new_faa6_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_1810(p1: in_place_t, p2: integral_constant<bool>, value: *mut variant_CopyableAny_f486) -> Self {
        Self { vtable_: AnyBase_new_1810_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_54ef(p1: in_place_t, p2: integral_constant<bool>, value: *mut variant_ede0) -> Self {
        Self { vtable_: AnyBase_new_54ef_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_ebb0(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut __Cr_variant_38731<ElementOfImplCorpusType, i32, __union_0_0_ElementOfImplCorpusType_i32>,
    ) -> Self {
        Self { vtable_: AnyBase_new_ebb0_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_a3c7(p1: in_place_t, p2: integral_constant<bool>, value: *mut variant_d3fa) -> Self {
        Self { vtable_: AnyBase_new_a3c7_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_2081(p1: in_place_t, p2: integral_constant<bool>, value: *mut variant_e1d0) -> Self {
        Self { vtable_: AnyBase_new_2081_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_7c70(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut variant_ElementOfImplCorpusType_u32,
    ) -> Self {
        Self { vtable_: AnyBase_new_7c70_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_c647(p1: in_place_t, p2: integral_constant<bool>, value: *mut variant_09ab) -> Self {
        Self { vtable_: AnyBase_new_c647_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_bc56(p1: in_place_t, p2: integral_constant<bool>, value: *mut variant_00fe) -> Self {
        Self { vtable_: AnyBase_new_bc56_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_3355(p1: in_place_t, p2: integral_constant<bool>, value: *mut variant_37e9) -> Self {
        Self { vtable_: AnyBase_new_3355_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_e725(p1: in_place_t, p2: integral_constant<bool>, value: *mut variant_1f78) -> Self {
        Self { vtable_: AnyBase_new_e725_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_variant_Flag_Flag(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut variant_ExitCodeT_SignalT,
    ) -> Self {
        Self { vtable_: AnyBase_new_variant_Flag_Flag_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_vector_Edge(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut __Cr_vector_Edge_d92ad,
    ) -> Self {
        Self { vtable_: AnyBase_new_vector_Edge_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_vector_i32(p1: in_place_t, p2: integral_constant<bool>, value: *mut vector_i32) -> Self {
        Self { vtable_: AnyBase_new_vector_i32_kVTable_36.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_vector_u8(p1: in_place_t, p2: integral_constant<bool>, value: *mut vector_JsType) -> Self {
        Self { vtable_: AnyBase_new_vector_u8_kVTable_36.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_vector_u16(p1: in_place_t, p2: integral_constant<bool>, value: *mut vector_u16) -> Self {
        Self { vtable_: AnyBase_new_vector_u16_kVTable_36.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_u8(p1: in_place_t, p2: integral_constant<bool>, value: *mut u8) -> Self {
        Self { vtable_: AnyBase_new_u8_kVTable_36.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_u32(p1: in_place_t, p2: integral_constant<bool>, value: *mut u32) -> Self {
        Self { vtable_: AnyBase_new_u32_kVTable_36.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_u16(p1: in_place_t, p2: integral_constant<bool>, value: *mut u16) -> Self {
        Self { vtable_: AnyBase_new_u16_kVTable_36.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_Flag(p1: in_place_t, p2: integral_constant<bool>, value: *mut Flag) -> Self {
        Self { vtable_: AnyBase_new_Flag_kVTable_36.p(), value_: value as *mut rt::c_void }
    }
}

pub static AnyBase_new_d9d3_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_241d.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_b713),
    copy: Some(AnyBase::CopyImpl_5500),
});

pub static AnyBase_new_f64_kVTable_36: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_f64.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_f64),
    copy: Some(AnyBase::CopyImpl_f64),
});

pub static AnyBase_new_list_tuple_i8_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_list_tuple_i8.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_list_tuple_i8),
    copy: Some(AnyBase::CopyImpl_list_tuple_i8),
});

pub static AnyBase_new_c647_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_fda6.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_6c05),
    copy: Some(AnyBase::CopyImpl_ba85),
});

pub static AnyBase_new_090e_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_fa09.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_61f3),
    copy: Some(AnyBase::CopyImpl_25fa),
});

pub static AnyBase_new_5909_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_a1e3.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_61ce),
    copy: Some(AnyBase::CopyImpl_eff8),
});

pub static AnyBase_new_3876_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_e09a.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_8c96),
    copy: Some(AnyBase::CopyImpl_b708),
});

pub static AnyBase_new_tuple_vector_i32_i32_kVTable_36: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_tuple_vector_i32_i32.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_tuple_vector_i32_i32),
    copy: Some(AnyBase::CopyImpl_tuple_vector_i32_i32),
});

pub static AnyBase_new_tuple_string_string_kVTable_36: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_tuple_string_string.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_tuple_string_string),
    copy: Some(AnyBase::CopyImpl_tuple_string_string),
});

pub static AnyBase_new_u8_kVTable_36: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_u8.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_u8),
    copy: Some(AnyBase::CopyImpl_u8),
});

pub static AnyBase_new_6b78_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_a832.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_ab06),
    copy: Some(AnyBase::CopyImpl_9382),
});

pub static AnyBase_new_tuple_i32_i32_tuple_i32_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_tuple_i32_i32_tuple_i32.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_tuple_i32_i32_tuple_i32),
    copy: Some(AnyBase::CopyImpl_tuple_i32_i32_tuple_i32),
});

pub static AnyBase_new_f902_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_0f8b.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_3f2c),
    copy: Some(AnyBase::CopyImpl_afcd),
});

pub static AnyBase_new_tuple_array_i32_4_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_tuple_array_i32_4.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_tuple_array_i32_4),
    copy: Some(AnyBase::CopyImpl_tuple_array_i32_4),
});

pub static AnyBase_new_0124_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_955e.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_3efe),
    copy: Some(AnyBase::CopyImpl_5b6f),
});

pub static AnyBase_new_tuple_tuple_CopyableAny_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_tuple_tuple_CopyableAny.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_tuple_tuple_CopyableAny),
    copy: Some(AnyBase::CopyImpl_tuple_tuple_CopyableAny),
});

pub static AnyBase_new_tuple_CopyableAny_CopyableAny_kVTable: rt::Const<AnyBase_VTable> =
    rt::Const::new(AnyBase_VTable {
        type_id: type_id_tuple_CopyableAny_CopyableAny.p() as *const rt::c_void,
        destroy: Some(AnyBase::DestroyImpl_tuple_CopyableAny_CopyableAny),
        copy: Some(AnyBase::CopyImpl_tuple_CopyableAny_CopyableAny),
    });

pub static AnyBase_new_tuple_i8_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_tuple_i8.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_tuple_i8),
    copy: Some(AnyBase::CopyImpl_tuple_i8),
});

pub static AnyBase_new_ElementOfImplCorpusType_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_ElementOfImplCorpusType.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_ElementOfImplCorpusType),
    copy: Some(AnyBase::CopyImpl_ElementOfImplCorpusType),
});

pub static AnyBase_new_a3e8_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_06ae.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_a285),
    copy: Some(AnyBase::CopyImpl_67ec),
});

pub static AnyBase_new_list_tuple_string_CopyableAny_kVTable: rt::Const<AnyBase_VTable> =
    rt::Const::new(AnyBase_VTable {
        type_id: type_id_list_tuple_string_CopyableAny.p() as *const rt::c_void,
        destroy: Some(AnyBase::DestroyImpl_list_tuple_string_CopyableAny),
        copy: Some(AnyBase::CopyImpl_list_tuple_string_CopyableAny),
    });

pub static AnyBase_new_tuple_ElementOfImplCorpusType_u8_kVTable: rt::Const<AnyBase_VTable> =
    rt::Const::new(AnyBase_VTable {
        type_id: type_id_tuple_ElementOfImplCorpusType_u8.p() as *const rt::c_void,
        destroy: Some(AnyBase::DestroyImpl_tuple_ElementOfImplCorpusType_u8),
        copy: Some(AnyBase::CopyImpl_tuple_ElementOfImplCorpusType_u8),
    });

pub static AnyBase_new_i8_kVTable_36: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_i8.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_i8),
    copy: Some(AnyBase::CopyImpl_i8),
});

pub static AnyBase_new_ASTNode_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_ASTNode.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_ASTNode),
    copy: Some(AnyBase::CopyImpl_ASTNode),
});

pub static AnyBase_new_b964_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_f2a4.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_60cc),
    copy: Some(AnyBase::CopyImpl_fa97),
});

pub static AnyBase_new_tuple_ElementOfImplCorpusType_kVTable: rt::Const<AnyBase_VTable> =
    rt::Const::new(AnyBase_VTable {
        type_id: type_id_tuple_ElementOfImplCorpusType.p() as *const rt::c_void,
        destroy: Some(AnyBase::DestroyImpl_tuple_ElementOfImplCorpusType),
        copy: Some(AnyBase::CopyImpl_tuple_ElementOfImplCorpusType),
    });

pub static AnyBase_new_f878_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_1f51.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_9074),
    copy: Some(AnyBase::CopyImpl_61ea),
});

pub static AnyBase_new_list_CopyableAny_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_list_CopyableAny.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_list_CopyableAny),
    copy: Some(AnyBase::CopyImpl_list_CopyableAny),
});

pub static AnyBase_new_tuple_CopyableAny_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_tuple_CopyableAny.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_tuple_CopyableAny),
    copy: Some(AnyBase::CopyImpl_tuple_CopyableAny),
});

pub static AnyBase_new_tuple_i32_i32_vector_u8_bool_kVTable_36: rt::Const<AnyBase_VTable> =
    rt::Const::new(AnyBase_VTable {
        type_id: type_id_tuple_i32_i32_vector_u8_bool.p() as *const rt::c_void,
        destroy: Some(AnyBase::DestroyImpl_tuple_i32_i32_vector_u8_bool),
        copy: Some(AnyBase::CopyImpl_tuple_i32_i32_vector_u8_bool),
    });

pub static AnyBase_new_faa6_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_8812.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_03c7),
    copy: Some(AnyBase::CopyImpl_aa28),
});

pub static AnyBase_new_bc56_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_eb47.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_8ba6),
    copy: Some(AnyBase::CopyImpl_22fa),
});

pub static AnyBase_new_301e_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_4725.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_5e5d),
    copy: Some(AnyBase::CopyImpl_e652),
});

pub static AnyBase_new_c92f_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_b05c.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_a4ac),
    copy: Some(AnyBase::CopyImpl_0d8b),
});

pub static AnyBase_new_2081_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_4429.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_4b4c),
    copy: Some(AnyBase::CopyImpl_4e63),
});

pub static AnyBase_new_3355_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_b2e2.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_712a),
    copy: Some(AnyBase::CopyImpl_5523),
});

pub static AnyBase_new_u32_kVTable_36: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_u32.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_u32),
    copy: Some(AnyBase::CopyImpl_u32),
});

pub static AnyBase_new_7c70_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_8fe3.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_1fcd),
    copy: Some(AnyBase::CopyImpl_6f05),
});

pub static AnyBase_new_tuple_string_CopyableAny_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_tuple_string_CopyableAny.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_tuple_string_CopyableAny),
    copy: Some(AnyBase::CopyImpl_tuple_string_CopyableAny),
});

pub static AnyBase_new_tuple_i32_kVTable_36: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_tuple_i32.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_tuple_i32),
    copy: Some(AnyBase::CopyImpl_tuple_i32),
});

pub static AnyBase_new_73fd_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_34b3.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_81b8),
    copy: Some(AnyBase::CopyImpl_ab23),
});

pub static AnyBase_new_list_i32_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_list_i32.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_list_i32),
    copy: Some(AnyBase::CopyImpl_list_i32),
});

pub static AnyBase_new_i32_kVTable_36: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_i32.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_i32),
    copy: Some(AnyBase::CopyImpl_i32),
});

pub static AnyBase_new_8700_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_552f.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_7026),
    copy: Some(AnyBase::CopyImpl_5935),
});

pub static AnyBase_new_f6ff_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_3146.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_6354),
    copy: Some(AnyBase::CopyImpl_60a1),
});

pub static AnyBase_new_881a_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_50f1.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_3b97),
    copy: Some(AnyBase::CopyImpl_c974),
});

pub static AnyBase_new_674a_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_e589.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_80c0),
    copy: Some(AnyBase::CopyImpl_5806),
});

pub static AnyBase_new_tuple_u32_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_tuple_u32.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_tuple_u32),
    copy: Some(AnyBase::CopyImpl_tuple_u32),
});

pub static AnyBase_new_e725_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_a9fd.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_7c2b),
    copy: Some(AnyBase::CopyImpl_6475),
});

pub static AnyBase_new_list_ElementOfImplCorpusType_kVTable: rt::Const<AnyBase_VTable> =
    rt::Const::new(AnyBase_VTable {
        type_id: type_id_list_ElementOfImplCorpusType.p() as *const rt::c_void,
        destroy: Some(AnyBase::DestroyImpl_list_ElementOfImplCorpusType),
        copy: Some(AnyBase::CopyImpl_list_ElementOfImplCorpusType),
    });

pub static AnyBase_new_1880_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_a67a.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_b64b),
    copy: Some(AnyBase::CopyImpl_1126),
});

pub static AnyBase_new_bool_kVTable_36: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_bool.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_bool),
    copy: Some(AnyBase::CopyImpl_bool),
});

pub static AnyBase_new_c99d_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_4665.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_5b6e),
    copy: Some(AnyBase::CopyImpl_2d17),
});

pub static AnyBase_new_29bb_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_15da.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_0dba),
    copy: Some(AnyBase::CopyImpl_ca9b),
});

pub static AnyBase_new_021a_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_2102.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_5f03),
    copy: Some(AnyBase::CopyImpl_a406),
});

pub static AnyBase_new_a5e0_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_66cb.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_358f),
    copy: Some(AnyBase::CopyImpl_3e02),
});

pub static AnyBase_new_string_kVTable_36: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_string.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_string),
    copy: Some(AnyBase::CopyImpl_string),
});

pub static AnyBase_new_1810_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_2fb0.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_ae3c),
    copy: Some(AnyBase::CopyImpl_0e50),
});

pub static AnyBase_new_d444_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_be35.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_105f),
    copy: Some(AnyBase::CopyImpl_ed83),
});

pub static AnyBase_new_tuple_variant_Flag_Flag_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_tuple_variant_Flag_Flag.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_tuple_variant_Flag_Flag),
    copy: Some(AnyBase::CopyImpl_tuple_variant_Flag_Flag),
});

pub static AnyBase_new_tuple_string_kVTable_36: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_tuple_string.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_tuple_string),
    copy: Some(AnyBase::CopyImpl_tuple_string),
});

pub static AnyBase_new_array_u8_16_kVTable_36: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_array_u8_16.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_array_u8_16),
    copy: Some(AnyBase::CopyImpl_array_u8_16),
});

pub static AnyBase_new_86ee_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_f98e.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_4774),
    copy: Some(AnyBase::CopyImpl_a464),
});

pub static AnyBase_new_vector_Edge_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_vector_Edge.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_vector_Edge),
    copy: Some(AnyBase::CopyImpl_vector_Edge),
});

pub static AnyBase_new_Flag_kVTable_36: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_Flag.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_Flag),
    copy: Some(AnyBase::CopyImpl_Flag),
});

pub static AnyBase_new_be08_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_7467.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_fb86),
    copy: Some(AnyBase::CopyImpl_0e4e),
});

pub static AnyBase_new_5508_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_4252.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_044b),
    copy: Some(AnyBase::CopyImpl_d1f3),
});

pub static AnyBase_new_3961_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_6f74.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_716c),
    copy: Some(AnyBase::CopyImpl_ed84),
});

pub static AnyBase_new_ebb0_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_3ada.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_db20),
    copy: Some(AnyBase::CopyImpl_c111),
});

pub static AnyBase_new_tuple_bool_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_tuple_bool.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_tuple_bool),
    copy: Some(AnyBase::CopyImpl_tuple_bool),
});

pub static AnyBase_new_3d57_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_bffd.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_e838),
    copy: Some(AnyBase::CopyImpl_df22),
});

pub static AnyBase_new_54ef_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_5d1b.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_317a),
    copy: Some(AnyBase::CopyImpl_cccc),
});

pub static AnyBase_new_tuple_u8_ElementOfImplCorpusType_kVTable: rt::Const<AnyBase_VTable> =
    rt::Const::new(AnyBase_VTable {
        type_id: type_id_tuple_u8_ElementOfImplCorpusType.p() as *const rt::c_void,
        destroy: Some(AnyBase::DestroyImpl_tuple_u8_ElementOfImplCorpusType),
        copy: Some(AnyBase::CopyImpl_tuple_u8_ElementOfImplCorpusType),
    });

pub static AnyBase_new_u16_kVTable_36: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_u16.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_u16),
    copy: Some(AnyBase::CopyImpl_u16),
});

pub static AnyBase_new_2c33_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_6439.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_d274),
    copy: Some(AnyBase::CopyImpl_4a3d),
});

pub static AnyBase_new_tuple_list_i32_list_i32_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_tuple_list_i32_list_i32.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_tuple_list_i32_list_i32),
    copy: Some(AnyBase::CopyImpl_tuple_list_i32_list_i32),
});

pub static AnyBase_new_77f2_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_f311.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_8b75),
    copy: Some(AnyBase::CopyImpl_b987),
});

pub static AnyBase_new_3dbe_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_4329.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_6364),
    copy: Some(AnyBase::CopyImpl_aa83),
});

pub static AnyBase_new_tuple_list_CopyableAny_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_tuple_list_CopyableAny.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_tuple_list_CopyableAny),
    copy: Some(AnyBase::CopyImpl_tuple_list_CopyableAny),
});

pub static AnyBase_new_f7e9_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_f0bc.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_8056),
    copy: Some(AnyBase::CopyImpl_6258),
});

pub static AnyBase_new_vector_u16_kVTable_36: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_vector_u16.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_vector_u16),
    copy: Some(AnyBase::CopyImpl_vector_u16),
});

pub static AnyBase_new_vector_i32_kVTable_36: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_vector_i32.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_vector_i32),
    copy: Some(AnyBase::CopyImpl_vector_i32),
});

pub static AnyBase_new_9511_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_a9ca.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_9829),
    copy: Some(AnyBase::CopyImpl_2452),
});

pub static AnyBase_new_variant_Flag_Flag_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_variant_Flag_Flag.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_variant_Flag_Flag),
    copy: Some(AnyBase::CopyImpl_variant_Flag_Flag),
});

pub static AnyBase_new_938a_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_c439.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_8742),
    copy: Some(AnyBase::CopyImpl_df53),
});

pub static AnyBase_new_a294_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_c352.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_9d53),
    copy: Some(AnyBase::CopyImpl_18d3),
});

pub static AnyBase_new_581f_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_aa8c.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_cd08),
    copy: Some(AnyBase::CopyImpl_fc66),
});

pub static AnyBase_new_CopyableAny_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_CopyableAny.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_CopyableAny),
    copy: Some(AnyBase::CopyImpl_CopyableAny),
});

pub static AnyBase_new_array_i32_4_kVTable_36: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_array_i32_4.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_array_i32_4),
    copy: Some(AnyBase::CopyImpl_array_i32_4),
});

pub static AnyBase_new_tuple_f64_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_tuple_f64.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_tuple_f64),
    copy: Some(AnyBase::CopyImpl_tuple_f64),
});

pub static AnyBase_new_06e7_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_6e96.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_6be4),
    copy: Some(AnyBase::CopyImpl_dbaa),
});

pub static AnyBase_new_a3c7_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_5b90.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_52a1),
    copy: Some(AnyBase::CopyImpl_da41),
});

pub static AnyBase_new_ef3c_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_939f.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_db23),
    copy: Some(AnyBase::CopyImpl_cdd4),
});

pub static AnyBase_new_tuple_i32_i32_vector_u8_kVTable_36: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_tuple_i32_i32_vector_u8.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_tuple_i32_i32_vector_u8),
    copy: Some(AnyBase::CopyImpl_tuple_i32_i32_vector_u8),
});

pub static AnyBase_new_vector_u8_kVTable_36: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_vector_u8.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_vector_u8),
    copy: Some(AnyBase::CopyImpl_vector_u8),
});

impl AnyBase {
    #[inline]
    pub unsafe fn new_Value(p1: in_place_t, p2: integral_constant<bool>, value: *mut Value) -> Self {
        Self { vtable_: AnyBase_new_Value_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_bool_false_type(p1: in_place_t, p2: integral_constant<bool>, value: *mut bool) -> Self {
        Self { vtable_: AnyBase_new_bool_kVTable_42.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_i8_false_type(p1: in_place_t, p2: integral_constant<bool>, value: *mut i8) -> Self {
        Self { vtable_: AnyBase_new_i8_kVTable_42.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_f64_false_type(p1: in_place_t, p2: integral_constant<bool>, value: *mut f64) -> Self {
        Self { vtable_: AnyBase_new_f64_kVTable_42.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_Domain_Value(p1: in_place_t, p2: integral_constant<bool>, value: *mut Domain<Value>) -> Self {
        Self { vtable_: AnyBase_new_Domain_Value_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_i32_false_type(p1: in_place_t, p2: integral_constant<bool>, value: *mut i32) -> Self {
        Self { vtable_: AnyBase_new_i32_kVTable_42.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_array_i32_4_false_type(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut __Cr_array_b7f31<i32, 4>,
    ) -> Self {
        Self { vtable_: AnyBase_new_array_i32_4_kVTable_42.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_array_u8_16_false_type(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut __Cr_array_b7f31<u8, 16>,
    ) -> Self {
        Self { vtable_: AnyBase_new_array_u8_16_kVTable_42.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_array_Simd128_2(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut __Cr_array_b7f31<Simd128, 2>,
    ) -> Self {
        Self { vtable_: AnyBase_new_array_Simd128_2_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_array_Simd128_3(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut __Cr_array_b7f31<Simd128, 3>,
    ) -> Self {
        Self { vtable_: AnyBase_new_array_Simd128_3_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_array_Simd128_4(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut __Cr_array_b7f31<Simd128, 4>,
    ) -> Self {
        Self { vtable_: AnyBase_new_array_Simd128_4_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_map_string_Value(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut map_string_Value,
    ) -> Self {
        Self { vtable_: AnyBase_new_map_string_Value_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_pair_string_Value(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut pair<string, Value>,
    ) -> Self {
        Self { vtable_: AnyBase_new_pair_string_Value_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_set_i32(p1: in_place_t, p2: integral_constant<bool>, value: *mut set_i32) -> Self {
        Self { vtable_: AnyBase_new_set_i32_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_string_false_type(p1: in_place_t, p2: integral_constant<bool>, value: *mut string) -> Self {
        Self { vtable_: AnyBase_new_string_kVTable_42.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_tuple_i32_i32_vector_u8_bool_false_type(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut tuple_i32_i32_vector_u8_bool,
    ) -> Self {
        Self { vtable_: AnyBase_new_tuple_i32_i32_vector_u8_bool_kVTable_42.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_tuple_i32_i32_vector_u8_false_type(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut tuple_i32_i32_vector_u8,
    ) -> Self {
        Self { vtable_: AnyBase_new_tuple_i32_i32_vector_u8_kVTable_42.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_tuple_i32_false_type(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut __Cr_tuple_39ed7<i32>,
    ) -> Self {
        Self { vtable_: AnyBase_new_tuple_i32_kVTable_42.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_71c2(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut tuple_array_Simd128_4_a123,
    ) -> Self {
        Self { vtable_: AnyBase_new_71c2_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_tuple_set_i32_set_i32(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut tuple_set_i32_set_i32,
    ) -> Self {
        Self { vtable_: AnyBase_new_tuple_set_i32_set_i32_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_tuple_string_string_false_type(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut tuple_string_string,
    ) -> Self {
        Self { vtable_: AnyBase_new_tuple_string_string_kVTable_42.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_tuple_string_Flags_vector_u8(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut tuple_string_Flags_vector_u8,
    ) -> Self {
        Self { vtable_: AnyBase_new_tuple_string_Flags_vector_u8_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_tuple_string_Flags_vector_u16(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut tuple_string_Flags_vector_u16,
    ) -> Self {
        Self { vtable_: AnyBase_new_tuple_string_Flags_vector_u16_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_tuple_string_false_type(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut __Cr_tuple_39ed7<string>,
    ) -> Self {
        Self { vtable_: AnyBase_new_tuple_string_kVTable_42.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_tuple_vector_i32_i32_false_type(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut tuple_vector_i32_i32,
    ) -> Self {
        Self { vtable_: AnyBase_new_tuple_vector_i32_i32_kVTable_42.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_tuple_vector_Module(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut __Cr_tuple_39ed7<vector_Module>,
    ) -> Self {
        Self { vtable_: AnyBase_new_tuple_vector_Module_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_tuple_ModuleGraphSpec(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut __Cr_tuple_39ed7<ModuleGraphSpec>,
    ) -> Self {
        Self { vtable_: AnyBase_new_tuple_ModuleGraphSpec_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_8155(p1: in_place_t, p2: integral_constant<bool>, value: *mut tuple_WasmOpcode_7741) -> Self {
        Self { vtable_: AnyBase_new_8155_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_tuple_WasmOpcode_Float32_Float32(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut tuple_WasmOpcode_Float32_Float32,
    ) -> Self {
        Self { vtable_: AnyBase_new_tuple_WasmOpcode_Float32_Float32_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_tuple_WasmOpcode_Float32(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut tuple_WasmOpcode_Float32,
    ) -> Self {
        Self { vtable_: AnyBase_new_tuple_WasmOpcode_Float32_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_b191(p1: in_place_t, p2: integral_constant<bool>, value: *mut tuple_WasmOpcode_ca5a) -> Self {
        Self { vtable_: AnyBase_new_b191_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_2949(p1: in_place_t, p2: integral_constant<bool>, value: *mut tuple_WasmOpcode_913c) -> Self {
        Self { vtable_: AnyBase_new_2949_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_78ed(p1: in_place_t, p2: integral_constant<bool>, value: *mut tuple_WasmOpcode_25df) -> Self {
        Self { vtable_: AnyBase_new_78ed_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_variant_GenericKind_u32(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut variant_GenericKind_u32,
    ) -> Self {
        Self { vtable_: AnyBase_new_variant_GenericKind_u32_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_e0ad(p1: in_place_t, p2: integral_constant<bool>, value: *mut variant_FunctionType_a37b) -> Self {
        Self { vtable_: AnyBase_new_e0ad_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_variant_NumType_RefType(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut variant_NumType_RefType,
    ) -> Self {
        Self { vtable_: AnyBase_new_variant_NumType_RefType_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_vector_Value(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut __Cr_vector_Value_e452e,
    ) -> Self {
        Self { vtable_: AnyBase_new_vector_Value_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_vector_i32_false_type(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut vector_i32,
    ) -> Self {
        Self { vtable_: AnyBase_new_vector_i32_kVTable_42.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_vector_u8_false_type(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut vector_JsType,
    ) -> Self {
        Self { vtable_: AnyBase_new_vector_u8_kVTable_42.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_vector_u16_false_type(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut vector_u16,
    ) -> Self {
        Self { vtable_: AnyBase_new_vector_u16_kVTable_42.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_vector_DriverActionSpec(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut vector_DriverActionSpec,
    ) -> Self {
        Self { vtable_: AnyBase_new_vector_DriverActionSpec_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_vector_EdgeSpec(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut vector_EdgeSpec,
    ) -> Self {
        Self { vtable_: AnyBase_new_vector_EdgeSpec_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_vector_SourceModuleSpec(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut vector_SourceModuleSpec,
    ) -> Self {
        Self { vtable_: AnyBase_new_vector_SourceModuleSpec_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_vector_StmtSpec(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut vector_StmtSpec,
    ) -> Self {
        Self { vtable_: AnyBase_new_vector_StmtSpec_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_vector_SyntheticModuleKind(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut vector_JsType,
    ) -> Self {
        Self { vtable_: AnyBase_new_vector_SyntheticModuleKind_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_vector_FuzzBinopOp(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut vector_FuzzBinopOp,
    ) -> Self {
        Self { vtable_: AnyBase_new_vector_FuzzBinopOp_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_vector_FieldType(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut vector_FieldType,
    ) -> Self {
        Self { vtable_: AnyBase_new_vector_FieldType_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_vector_Module(p1: in_place_t, p2: integral_constant<bool>, value: *mut vector_Module) -> Self {
        Self { vtable_: AnyBase_new_vector_Module_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_vector_RecursionGroup(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut vector_RecursionGroup,
    ) -> Self {
        Self { vtable_: AnyBase_new_vector_RecursionGroup_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_vector_SubType(p1: in_place_t, p2: integral_constant<bool>, value: *mut vector_SubType) -> Self {
        Self { vtable_: AnyBase_new_vector_SubType_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_vector_ValType(p1: in_place_t, p2: integral_constant<bool>, value: *mut vector_ValType) -> Self {
        Self { vtable_: AnyBase_new_vector_ValType_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_u8_false_type(p1: in_place_t, p2: integral_constant<bool>, value: *mut u8) -> Self {
        Self { vtable_: AnyBase_new_u8_kVTable_42.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_u32_false_type(p1: in_place_t, p2: integral_constant<bool>, value: *mut u32) -> Self {
        Self { vtable_: AnyBase_new_u32_kVTable_42.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_u16_false_type(p1: in_place_t, p2: integral_constant<bool>, value: *mut u16) -> Self {
        Self { vtable_: AnyBase_new_u16_kVTable_42.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_DefaultExportKind(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut DefaultExportKind,
    ) -> Self {
        Self { vtable_: AnyBase_new_DefaultExportKind_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_DriverActionKind(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut DriverActionKind,
    ) -> Self {
        Self { vtable_: AnyBase_new_DriverActionKind_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_DriverActionSpec(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut DriverActionSpec,
    ) -> Self {
        Self { vtable_: AnyBase_new_DriverActionSpec_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_EdgeKind(p1: in_place_t, p2: integral_constant<bool>, value: *mut EdgeKind) -> Self {
        Self { vtable_: AnyBase_new_EdgeKind_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_EdgeSpec(p1: in_place_t, p2: integral_constant<bool>, value: *mut EdgeSpec) -> Self {
        Self { vtable_: AnyBase_new_EdgeSpec_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_ModuleGraphSpec(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut ModuleGraphSpec,
    ) -> Self {
        Self { vtable_: AnyBase_new_ModuleGraphSpec_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_OpKind(p1: in_place_t, p2: integral_constant<bool>, value: *mut OpKind) -> Self {
        Self { vtable_: AnyBase_new_OpKind_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_SourceModuleSpec(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut SourceModuleSpec,
    ) -> Self {
        Self { vtable_: AnyBase_new_SourceModuleSpec_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_StmtSpec(p1: in_place_t, p2: integral_constant<bool>, value: *mut StmtSpec) -> Self {
        Self { vtable_: AnyBase_new_StmtSpec_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_SyntheticModuleKind(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut SyntheticModuleKind,
    ) -> Self {
        Self { vtable_: AnyBase_new_SyntheticModuleKind_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_ThenExportSpec(p1: in_place_t, p2: integral_constant<bool>, value: *mut ThenExportSpec) -> Self {
        Self { vtable_: AnyBase_new_ThenExportSpec_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_ThenSettleKind(p1: in_place_t, p2: integral_constant<bool>, value: *mut ThenSettleKind) -> Self {
        Self { vtable_: AnyBase_new_ThenSettleKind_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_WrapperKind(p1: in_place_t, p2: integral_constant<bool>, value: *mut WrapperKind) -> Self {
        Self { vtable_: AnyBase_new_WrapperKind_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_Flags(p1: in_place_t, p2: integral_constant<bool>, value: *mut Flags<i32, i32>) -> Self {
        Self { vtable_: AnyBase_new_Flags_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_SharedFlag(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut StrongAlias<SharedFlagTag, bool>,
    ) -> Self {
        Self { vtable_: AnyBase_new_SharedFlag_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_Float32(p1: in_place_t, p2: integral_constant<bool>, value: *mut Float32) -> Self {
        Self { vtable_: AnyBase_new_Float32_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_Simd128(p1: in_place_t, p2: integral_constant<bool>, value: *mut Simd128) -> Self {
        Self { vtable_: AnyBase_new_Simd128_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_Flag_false_type(p1: in_place_t, p2: integral_constant<bool>, value: *mut Flag) -> Self {
        Self { vtable_: AnyBase_new_Flag_kVTable_42.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_FuzzBinopOp(p1: in_place_t, p2: integral_constant<bool>, value: *mut FuzzBinopOp) -> Self {
        Self { vtable_: AnyBase_new_FuzzBinopOp_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_FuzzExtMulPairwiseTree(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut FuzzExtMulPairwiseTree,
    ) -> Self {
        Self { vtable_: AnyBase_new_FuzzExtMulPairwiseTree_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_GenericKind(p1: in_place_t, p2: integral_constant<bool>, value: *mut GenericKind) -> Self {
        Self { vtable_: AnyBase_new_GenericKind_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_Nullability(p1: in_place_t, p2: integral_constant<bool>, value: *mut Nullability) -> Self {
        Self { vtable_: AnyBase_new_Nullability_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_ValueType(p1: in_place_t, p2: integral_constant<bool>, value: *mut ValueType) -> Self {
        Self { vtable_: AnyBase_new_ValueType_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_WasmOpcode(p1: in_place_t, p2: integral_constant<bool>, value: *mut WasmOpcode) -> Self {
        Self { vtable_: AnyBase_new_WasmOpcode_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_ArrayType(p1: in_place_t, p2: integral_constant<bool>, value: *mut ArrayType) -> Self {
        Self { vtable_: AnyBase_new_ArrayType_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_FieldType(p1: in_place_t, p2: integral_constant<bool>, value: *mut FieldType) -> Self {
        Self { vtable_: AnyBase_new_FieldType_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_FunctionType(p1: in_place_t, p2: integral_constant<bool>, value: *mut FunctionType) -> Self {
        Self { vtable_: AnyBase_new_FunctionType_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_Module(p1: in_place_t, p2: integral_constant<bool>, value: *mut Module) -> Self {
        Self { vtable_: AnyBase_new_Module_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_NumType(p1: in_place_t, p2: integral_constant<bool>, value: *mut NumType) -> Self {
        Self { vtable_: AnyBase_new_NumType_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_RecursionGroup(p1: in_place_t, p2: integral_constant<bool>, value: *mut RecursionGroup) -> Self {
        Self { vtable_: AnyBase_new_RecursionGroup_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_RefType(p1: in_place_t, p2: integral_constant<bool>, value: *mut RefType) -> Self {
        Self { vtable_: AnyBase_new_RefType_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_StructType(p1: in_place_t, p2: integral_constant<bool>, value: *mut StructType) -> Self {
        Self { vtable_: AnyBase_new_StructType_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_SubType(p1: in_place_t, p2: integral_constant<bool>, value: *mut SubType) -> Self {
        Self { vtable_: AnyBase_new_SubType_kVTable.p(), value_: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn new_ValType(p1: in_place_t, p2: integral_constant<bool>, value: *mut ValType) -> Self {
        Self { vtable_: AnyBase_new_ValType_kVTable.p(), value_: value as *mut rt::c_void }
    }
}

pub static AnyBase_new_tuple_string_Flags_vector_u16_kVTable: rt::Const<AnyBase_VTable> =
    rt::Const::new(AnyBase_VTable {
        type_id: type_id_tuple_string_Flags_vector_u16.p() as *const rt::c_void,
        destroy: Some(AnyBase::DestroyImpl_tuple_string_Flags_vector_u16),
        copy: None,
    });

pub static AnyBase_new_f64_kVTable_42: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_f64.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_f64),
    copy: None,
});

pub static AnyBase_new_StmtSpec_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_StmtSpec.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_StmtSpec),
    copy: None,
});

pub static AnyBase_new_Value_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_Value.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_Value),
    copy: None,
});

pub static AnyBase_new_tuple_vector_i32_i32_kVTable_42: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_tuple_vector_i32_i32.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_tuple_vector_i32_i32),
    copy: None,
});

pub static AnyBase_new_GenericKind_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_GenericKind.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_GenericKind),
    copy: None,
});

pub static AnyBase_new_tuple_string_string_kVTable_42: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_tuple_string_string.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_tuple_string_string),
    copy: None,
});

pub static AnyBase_new_u8_kVTable_42: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_u8.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_u8),
    copy: None,
});

pub static AnyBase_new_WrapperKind_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_WrapperKind.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_WrapperKind),
    copy: None,
});

pub static AnyBase_new_vector_ValType_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_vector_ValType.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_vector_ValType),
    copy: None,
});

pub static AnyBase_new_vector_SyntheticModuleKind_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_vector_SyntheticModuleKind.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_vector_SyntheticModuleKind),
    copy: None,
});

pub static AnyBase_new_vector_StmtSpec_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_vector_StmtSpec.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_vector_StmtSpec),
    copy: None,
});

pub static AnyBase_new_EdgeSpec_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_EdgeSpec.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_EdgeSpec),
    copy: None,
});

pub static AnyBase_new_vector_DriverActionSpec_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_vector_DriverActionSpec.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_vector_DriverActionSpec),
    copy: None,
});

pub static AnyBase_new_i8_kVTable_42: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_i8.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_i8),
    copy: None,
});

pub static AnyBase_new_DefaultExportKind_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_DefaultExportKind.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_DefaultExportKind),
    copy: None,
});

pub static AnyBase_new_map_string_Value_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_map_string_Value.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_map_string_Value),
    copy: None,
});

pub static AnyBase_new_vector_Module_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_vector_Module.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_vector_Module),
    copy: None,
});

pub static AnyBase_new_2949_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_48de.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_b272),
    copy: None,
});

pub static AnyBase_new_ValueType_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_ValueType.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_ValueType),
    copy: None,
});

pub static AnyBase_new_tuple_i32_i32_vector_u8_bool_kVTable_42: rt::Const<AnyBase_VTable> =
    rt::Const::new(AnyBase_VTable {
        type_id: type_id_tuple_i32_i32_vector_u8_bool.p() as *const rt::c_void,
        destroy: Some(AnyBase::DestroyImpl_tuple_i32_i32_vector_u8_bool),
        copy: None,
    });

pub static AnyBase_new_tuple_vector_Module_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_tuple_vector_Module.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_tuple_vector_Module),
    copy: None,
});

pub static AnyBase_new_ThenSettleKind_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_ThenSettleKind.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_ThenSettleKind),
    copy: None,
});

pub static AnyBase_new_8155_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_e007.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_1f57),
    copy: None,
});

pub static AnyBase_new_b191_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_2283.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_cf9b),
    copy: None,
});

pub static AnyBase_new_RefType_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_RefType.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_RefType),
    copy: None,
});

pub static AnyBase_new_SyntheticModuleKind_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_SyntheticModuleKind.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_SyntheticModuleKind),
    copy: None,
});

pub static AnyBase_new_e0ad_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_7437.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_45e2),
    copy: None,
});

pub static AnyBase_new_u32_kVTable_42: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_u32.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_u32),
    copy: None,
});

pub static AnyBase_new_array_Simd128_4_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_array_Simd128_4.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_array_Simd128_4),
    copy: None,
});

pub static AnyBase_new_71c2_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_a7ec.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_c2dc),
    copy: None,
});

pub static AnyBase_new_FuzzBinopOp_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_FuzzBinopOp.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_FuzzBinopOp),
    copy: None,
});

pub static AnyBase_new_Module_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_Module.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_Module),
    copy: None,
});

pub static AnyBase_new_tuple_i32_kVTable_42: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_tuple_i32.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_tuple_i32),
    copy: None,
});

pub static AnyBase_new_vector_RecursionGroup_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_vector_RecursionGroup.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_vector_RecursionGroup),
    copy: None,
});

pub static AnyBase_new_vector_Value_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_vector_Value.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_vector_Value),
    copy: None,
});

pub static AnyBase_new_FunctionType_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_FunctionType.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_FunctionType),
    copy: None,
});

pub static AnyBase_new_ThenExportSpec_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_ThenExportSpec.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_ThenExportSpec),
    copy: None,
});

pub static AnyBase_new_FieldType_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_FieldType.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_FieldType),
    copy: None,
});

pub static AnyBase_new_Simd128_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_Simd128.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_Simd128),
    copy: None,
});

pub static AnyBase_new_i32_kVTable_42: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_i32.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_i32),
    copy: None,
});

pub static AnyBase_new_WasmOpcode_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_WasmOpcode.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_WasmOpcode),
    copy: None,
});

pub static AnyBase_new_DriverActionSpec_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_DriverActionSpec.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_DriverActionSpec),
    copy: None,
});

pub static AnyBase_new_variant_NumType_RefType_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_variant_NumType_RefType.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_variant_NumType_RefType),
    copy: None,
});

pub static AnyBase_new_Flags_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_Flags.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_Flags),
    copy: None,
});

pub static AnyBase_new_variant_GenericKind_u32_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_variant_GenericKind_u32.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_variant_GenericKind_u32),
    copy: None,
});

pub static AnyBase_new_tuple_string_Flags_vector_u8_kVTable: rt::Const<AnyBase_VTable> =
    rt::Const::new(AnyBase_VTable {
        type_id: type_id_tuple_string_Flags_vector_u8.p() as *const rt::c_void,
        destroy: Some(AnyBase::DestroyImpl_tuple_string_Flags_vector_u8),
        copy: None,
    });

pub static AnyBase_new_vector_FieldType_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_vector_FieldType.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_vector_FieldType),
    copy: None,
});

pub static AnyBase_new_Float32_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_Float32.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_Float32),
    copy: None,
});

pub static AnyBase_new_tuple_WasmOpcode_Float32_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_tuple_WasmOpcode_Float32.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_tuple_WasmOpcode_Float32),
    copy: None,
});

pub static AnyBase_new_ArrayType_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_ArrayType.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_ArrayType),
    copy: None,
});

pub static AnyBase_new_bool_kVTable_42: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_bool.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_bool),
    copy: None,
});

pub static AnyBase_new_array_Simd128_2_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_array_Simd128_2.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_array_Simd128_2),
    copy: None,
});

pub static AnyBase_new_tuple_ModuleGraphSpec_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_tuple_ModuleGraphSpec.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_tuple_ModuleGraphSpec),
    copy: None,
});

pub static AnyBase_new_SourceModuleSpec_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_SourceModuleSpec.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_SourceModuleSpec),
    copy: None,
});

pub static AnyBase_new_string_kVTable_42: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_string.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_string),
    copy: None,
});

pub static AnyBase_new_RecursionGroup_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_RecursionGroup.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_RecursionGroup),
    copy: None,
});

pub static AnyBase_new_tuple_string_kVTable_42: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_tuple_string.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_tuple_string),
    copy: None,
});

pub static AnyBase_new_array_u8_16_kVTable_42: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_array_u8_16.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_array_u8_16),
    copy: None,
});

pub static AnyBase_new_NumType_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_NumType.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_NumType),
    copy: None,
});

pub static AnyBase_new_SharedFlag_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_SharedFlag.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_SharedFlag),
    copy: None,
});

pub static AnyBase_new_Flag_kVTable_42: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_Flag.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_Flag),
    copy: None,
});

pub static AnyBase_new_ModuleGraphSpec_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_ModuleGraphSpec.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_ModuleGraphSpec),
    copy: None,
});

pub static AnyBase_new_vector_EdgeSpec_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_vector_EdgeSpec.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_vector_EdgeSpec),
    copy: None,
});

pub static AnyBase_new_FuzzExtMulPairwiseTree_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_FuzzExtMulPairwiseTree.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_FuzzExtMulPairwiseTree),
    copy: None,
});

pub static AnyBase_new_OpKind_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_OpKind.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_OpKind),
    copy: None,
});

pub static AnyBase_new_tuple_set_i32_set_i32_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_tuple_set_i32_set_i32.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_tuple_set_i32_set_i32),
    copy: None,
});

pub static AnyBase_new_Nullability_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_Nullability.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_Nullability),
    copy: None,
});

pub static AnyBase_new_SubType_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_SubType.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_SubType),
    copy: None,
});

pub static AnyBase_new_vector_SourceModuleSpec_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_vector_SourceModuleSpec.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_vector_SourceModuleSpec),
    copy: None,
});

pub static AnyBase_new_DriverActionKind_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_DriverActionKind.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_DriverActionKind),
    copy: None,
});

pub static AnyBase_new_Domain_Value_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_Domain_Value.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_Domain_Value),
    copy: None,
});

pub static AnyBase_new_tuple_WasmOpcode_Float32_Float32_kVTable: rt::Const<AnyBase_VTable> =
    rt::Const::new(AnyBase_VTable {
        type_id: type_id_tuple_WasmOpcode_Float32_Float32.p() as *const rt::c_void,
        destroy: Some(AnyBase::DestroyImpl_tuple_WasmOpcode_Float32_Float32),
        copy: None,
    });

pub static AnyBase_new_EdgeKind_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_EdgeKind.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_EdgeKind),
    copy: None,
});

pub static AnyBase_new_array_Simd128_3_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_array_Simd128_3.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_array_Simd128_3),
    copy: None,
});

pub static AnyBase_new_u16_kVTable_42: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_u16.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_u16),
    copy: None,
});

pub static AnyBase_new_ValType_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_ValType.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_ValType),
    copy: None,
});

pub static AnyBase_new_vector_u16_kVTable_42: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_vector_u16.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_vector_u16),
    copy: None,
});

pub static AnyBase_new_vector_FuzzBinopOp_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_vector_FuzzBinopOp.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_vector_FuzzBinopOp),
    copy: None,
});

pub static AnyBase_new_vector_i32_kVTable_42: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_vector_i32.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_vector_i32),
    copy: None,
});

pub static AnyBase_new_StructType_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_StructType.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_StructType),
    copy: None,
});

pub static AnyBase_new_pair_string_Value_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_pair_string_Value.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_pair_string_Value),
    copy: None,
});

pub static AnyBase_new_set_i32_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_set_i32.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_set_i32),
    copy: None,
});

pub static AnyBase_new_array_i32_4_kVTable_42: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_array_i32_4.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_array_i32_4),
    copy: None,
});

pub static AnyBase_new_78ed_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_cdb1.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_2974),
    copy: None,
});

pub static AnyBase_new_vector_SubType_kVTable: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_vector_SubType.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_vector_SubType),
    copy: None,
});

pub static AnyBase_new_tuple_i32_i32_vector_u8_kVTable_42: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_tuple_i32_i32_vector_u8.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_tuple_i32_i32_vector_u8),
    copy: None,
});

pub static AnyBase_new_vector_u8_kVTable_42: rt::Const<AnyBase_VTable> = rt::Const::new(AnyBase_VTable {
    type_id: type_id_vector_u8.p() as *const rt::c_void,
    destroy: Some(AnyBase::DestroyImpl_vector_u8),
    copy: None,
});

impl AnyBase {
    #[inline]
    pub unsafe fn has_value(this: *const Self) -> bool {
        {
            rt::temp!(t_1, LogMessageFatal);
            if (*this).vtable_.is_null() != (*this).value_.is_null() {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    48,
                    c"(vtable_ == nullptr) == (value_ == nullptr)".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<45>(
                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                    c"Inconsistent state between value and vtable.".as_ptr() as *const [i8; 45],
                ));
            }
        }
        !(*this).value_.is_null()
    }

    #[inline]
    pub unsafe fn Has_bool(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_bool.p()
    }

    #[inline]
    pub unsafe fn Has_i8(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_i8.p()
    }

    #[inline]
    pub unsafe fn Has_f64(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_f64.p()
    }

    #[inline]
    pub unsafe fn Has_Domain_Value(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_Domain_Value.p()
    }

    #[inline]
    pub unsafe fn Has_CopyableAny(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_CopyableAny.p()
    }

    #[inline]
    pub unsafe fn Has_ElementOfImplCorpusType(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_ElementOfImplCorpusType.p()
    }

    #[inline]
    pub unsafe fn Has_ASTNode(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_ASTNode.p()
    }

    #[inline]
    pub unsafe fn Has_i32(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_i32.p()
    }

    #[inline]
    pub unsafe fn Has_array_i32_4(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_array_i32_4.p()
    }

    #[inline]
    pub unsafe fn Has_array_u8_16(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_array_u8_16.p()
    }

    #[inline]
    pub unsafe fn Has_list_CopyableAny(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_list_CopyableAny.p()
    }

    #[inline]
    pub unsafe fn Has_list_ElementOfImplCorpusType(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_list_ElementOfImplCorpusType.p()
    }

    #[inline]
    pub unsafe fn Has_list_i32(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_list_i32.p()
    }

    #[inline]
    pub unsafe fn Has_list_tuple_i8(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_list_tuple_i8.p()
    }

    #[inline]
    pub unsafe fn Has_fd0d(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_1f51.p()
    }

    #[inline]
    pub unsafe fn Has_8451(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_e589.p()
    }

    #[inline]
    pub unsafe fn Has_b235(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_06ae.p()
    }

    #[inline]
    pub unsafe fn Has_list_tuple_string_CopyableAny(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_list_tuple_string_CopyableAny.p()
    }

    #[inline]
    pub unsafe fn Has_aa82(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_f0bc.p()
    }

    #[inline]
    pub unsafe fn Has_342f(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_6439.p()
    }

    #[inline]
    pub unsafe fn Has_0d31(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_a67a.p()
    }

    #[inline]
    pub unsafe fn Has_b13d(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_66cb.p()
    }

    #[inline]
    pub unsafe fn Has_a204(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_4329.p()
    }

    #[inline]
    pub unsafe fn Has_9a15(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_f2a4.p()
    }

    #[inline]
    pub unsafe fn Has_string(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_string.p()
    }

    #[inline]
    pub unsafe fn Has_tuple_bool(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_tuple_bool.p()
    }

    #[inline]
    pub unsafe fn Has_tuple_i8(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_tuple_i8.p()
    }

    #[inline]
    pub unsafe fn Has_tuple_f64(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_tuple_f64.p()
    }

    #[inline]
    pub unsafe fn Has_9238(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_f311.p()
    }

    #[inline]
    pub unsafe fn Has_faa3(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_241d.p()
    }

    #[inline]
    pub unsafe fn Has_tuple_CopyableAny_CopyableAny(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_tuple_CopyableAny_CopyableAny.p()
    }

    #[inline]
    pub unsafe fn Has_tuple_CopyableAny(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_tuple_CopyableAny.p()
    }

    #[inline]
    pub unsafe fn Has_ebf2(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_c352.p()
    }

    #[inline]
    pub unsafe fn Has_ac94(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_50f1.p()
    }

    #[inline]
    pub unsafe fn Has_ad3d(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_e09a.p()
    }

    #[inline]
    pub unsafe fn Has_de80(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_4252.p()
    }

    #[inline]
    pub unsafe fn Has_3b94(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_fa09.p()
    }

    #[inline]
    pub unsafe fn Has_5ae2(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_b05c.p()
    }

    #[inline]
    pub unsafe fn Has_5602(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_4725.p()
    }

    #[inline]
    pub unsafe fn Has_6344(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_c439.p()
    }

    #[inline]
    pub unsafe fn Has_e834(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_be35.p()
    }

    #[inline]
    pub unsafe fn Has_tuple_ElementOfImplCorpusType_u8(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_tuple_ElementOfImplCorpusType_u8.p()
    }

    #[inline]
    pub unsafe fn Has_tuple_ElementOfImplCorpusType(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_tuple_ElementOfImplCorpusType.p()
    }

    #[inline]
    pub unsafe fn Has_1de0(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_939f.p()
    }

    #[inline]
    pub unsafe fn Has_tuple_i32_i32_tuple_i32(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_tuple_i32_i32_tuple_i32.p()
    }

    #[inline]
    pub unsafe fn Has_tuple_i32_i32_vector_u8_bool(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_tuple_i32_i32_vector_u8_bool.p()
    }

    #[inline]
    pub unsafe fn Has_tuple_i32_i32_vector_u8(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_tuple_i32_i32_vector_u8.p()
    }

    #[inline]
    pub unsafe fn Has_tuple_i32(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_tuple_i32.p()
    }

    #[inline]
    pub unsafe fn Has_tuple_array_i32_4(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_tuple_array_i32_4.p()
    }

    #[inline]
    pub unsafe fn Has_3342(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_a7ec.p()
    }

    #[inline]
    pub unsafe fn Has_tuple_list_CopyableAny(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_tuple_list_CopyableAny.p()
    }

    #[inline]
    pub unsafe fn Has_tuple_list_i32_list_i32(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_tuple_list_i32_list_i32.p()
    }

    #[inline]
    pub unsafe fn Has_9e6c(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_955e.p()
    }

    #[inline]
    pub unsafe fn Has_2a39(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_34b3.p()
    }

    #[inline]
    pub unsafe fn Has_dea5(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_7467.p()
    }

    #[inline]
    pub unsafe fn Has_da1c(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_4665.p()
    }

    #[inline]
    pub unsafe fn Has_5035(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_a832.p()
    }

    #[inline]
    pub unsafe fn Has_9caf(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_3146.p()
    }

    #[inline]
    pub unsafe fn Has_4cb3(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_6e96.p()
    }

    #[inline]
    pub unsafe fn Has_tuple_set_i32_set_i32(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_tuple_set_i32_set_i32.p()
    }

    #[inline]
    pub unsafe fn Has_tuple_string_CopyableAny(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_tuple_string_CopyableAny.p()
    }

    #[inline]
    pub unsafe fn Has_tuple_string_string(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_tuple_string_string.p()
    }

    #[inline]
    pub unsafe fn Has_tuple_string_Flags_vector_u8(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_tuple_string_Flags_vector_u8.p()
    }

    #[inline]
    pub unsafe fn Has_tuple_string_Flags_vector_u16(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_tuple_string_Flags_vector_u16.p()
    }

    #[inline]
    pub unsafe fn Has_tuple_string(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_tuple_string.p()
    }

    #[inline]
    pub unsafe fn Has_7730(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_aa8c.p()
    }

    #[inline]
    pub unsafe fn Has_tuple_tuple_CopyableAny(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_tuple_tuple_CopyableAny.p()
    }

    #[inline]
    pub unsafe fn Has_cf56(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_552f.p()
    }

    #[inline]
    pub unsafe fn Has_afc8(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_15da.p()
    }

    #[inline]
    pub unsafe fn Has_546e(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_2102.p()
    }

    #[inline]
    pub unsafe fn Has_ed77(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_6f74.p()
    }

    #[inline]
    pub unsafe fn Has_0eaf(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_a9ca.p()
    }

    #[inline]
    pub unsafe fn Has_a01a(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_bffd.p()
    }

    #[inline]
    pub unsafe fn Has_708a(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_f98e.p()
    }

    #[inline]
    pub unsafe fn Has_1d9b(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_a1e3.p()
    }

    #[inline]
    pub unsafe fn Has_tuple_variant_Flag_Flag(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_tuple_variant_Flag_Flag.p()
    }

    #[inline]
    pub unsafe fn Has_tuple_vector_i32_i32(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_tuple_vector_i32_i32.p()
    }

    #[inline]
    pub unsafe fn Has_tuple_vector_Module(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_tuple_vector_Module.p()
    }

    #[inline]
    pub unsafe fn Has_tuple_u8_ElementOfImplCorpusType(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_tuple_u8_ElementOfImplCorpusType.p()
    }

    #[inline]
    pub unsafe fn Has_tuple_u32(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_tuple_u32.p()
    }

    #[inline]
    pub unsafe fn Has_tuple_ModuleGraphSpec(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_tuple_ModuleGraphSpec.p()
    }

    #[inline]
    pub unsafe fn Has_b228(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_e007.p()
    }

    #[inline]
    pub unsafe fn Has_tuple_WasmOpcode_Float32_Float32(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_tuple_WasmOpcode_Float32_Float32.p()
    }

    #[inline]
    pub unsafe fn Has_tuple_WasmOpcode_Float32(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_tuple_WasmOpcode_Float32.p()
    }

    #[inline]
    pub unsafe fn Has_05fb(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_2283.p()
    }

    #[inline]
    pub unsafe fn Has_32c0(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_48de.p()
    }

    #[inline]
    pub unsafe fn Has_bf80(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_cdb1.p()
    }

    #[inline]
    pub unsafe fn Has_31e2(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_0f8b.p()
    }

    #[inline]
    pub unsafe fn Has_9649(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_8812.p()
    }

    #[inline]
    pub unsafe fn Has_83a0(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_2fb0.p()
    }

    #[inline]
    pub unsafe fn Has_1cbc(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_5d1b.p()
    }

    #[inline]
    pub unsafe fn Has_b479(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_3ada.p()
    }

    #[inline]
    pub unsafe fn Has_48cc(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_5b90.p()
    }

    #[inline]
    pub unsafe fn Has_ff30(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_4429.p()
    }

    #[inline]
    pub unsafe fn Has_c23d(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_8fe3.p()
    }

    #[inline]
    pub unsafe fn Has_2270(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_fda6.p()
    }

    #[inline]
    pub unsafe fn Has_1b2b(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_eb47.p()
    }

    #[inline]
    pub unsafe fn Has_7c87(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_b2e2.p()
    }

    #[inline]
    pub unsafe fn Has_0ed8(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_a9fd.p()
    }

    #[inline]
    pub unsafe fn Has_variant_Flag_Flag(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_variant_Flag_Flag.p()
    }

    #[inline]
    pub unsafe fn Has_vector_Edge(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_vector_Edge.p()
    }

    #[inline]
    pub unsafe fn Has_vector_i32(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_vector_i32.p()
    }

    #[inline]
    pub unsafe fn Has_vector_u8(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_vector_u8.p()
    }

    #[inline]
    pub unsafe fn Has_vector_u16(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_vector_u16.p()
    }

    #[inline]
    pub unsafe fn Has_u8(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_u8.p()
    }

    #[inline]
    pub unsafe fn Has_u32(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_u32.p()
    }

    #[inline]
    pub unsafe fn Has_u16(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_u16.p()
    }

    #[inline]
    pub unsafe fn Has_Flag(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable_).type_id == *type_id_Flag.p()
    }

    #[inline]
    pub unsafe fn GetAs_bool(this: *mut Self) -> *mut bool {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_bool(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut bool
    }

    #[inline]
    pub unsafe fn GetAs_i8(this: *mut Self) -> *mut i8 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_i8(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut i8
    }

    #[inline]
    pub unsafe fn GetAs_f64(this: *mut Self) -> *mut f64 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_f64(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut f64
    }

    #[inline]
    pub unsafe fn GetAs_Domain_Value(this: *mut Self) -> *mut Domain<Value> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_Domain_Value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut Domain<Value>
    }

    #[inline]
    pub unsafe fn GetAs_CopyableAny(this: *mut Self) -> *mut CopyableAny {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_CopyableAny(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut CopyableAny
    }

    #[inline]
    pub unsafe fn GetAs_ElementOfImplCorpusType(this: *mut Self) -> *mut ElementOfImplCorpusType {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_ElementOfImplCorpusType(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut ElementOfImplCorpusType
    }

    #[inline]
    pub unsafe fn GetAs_ASTNode(this: *mut Self) -> *mut ASTNode {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_ASTNode(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut ASTNode
    }

    #[inline]
    pub unsafe fn GetAs_i32(this: *mut Self) -> *mut i32 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_i32(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut i32
    }

    #[inline]
    pub unsafe fn GetAs_array_i32_4(this: *mut Self) -> *mut __Cr_array_b7f31<i32, 4> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_array_i32_4(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut __Cr_array_b7f31<i32, 4>
    }

    #[inline]
    pub unsafe fn GetAs_array_u8_16(this: *mut Self) -> *mut __Cr_array_b7f31<u8, 16> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_array_u8_16(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut __Cr_array_b7f31<u8, 16>
    }

    #[inline]
    pub unsafe fn GetAs_list_CopyableAny(this: *mut Self) -> *mut list_CopyableAny {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_list_CopyableAny(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut list_CopyableAny
    }

    #[inline]
    pub unsafe fn GetAs_list_ElementOfImplCorpusType(this: *mut Self) -> *mut list_ElementOfImplCorpusType {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_list_ElementOfImplCorpusType(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut list_ElementOfImplCorpusType
    }

    #[inline]
    pub unsafe fn GetAs_list_i32(this: *mut Self) -> *mut list_i32 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_list_i32(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut list_i32
    }

    #[inline]
    pub unsafe fn GetAs_list_tuple_i8(this: *mut Self) -> *mut list_tuple_i8 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_list_tuple_i8(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut list_tuple_i8
    }

    #[inline]
    pub unsafe fn GetAs_bdc3(this: *mut Self) -> *mut list_db77 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_fd0d(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut list_db77
    }

    #[inline]
    pub unsafe fn GetAs_41e7(this: *mut Self) -> *mut list_tuple_ElementOfImplCorpusType_u8 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_8451(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut list_tuple_ElementOfImplCorpusType_u8
    }

    #[inline]
    pub unsafe fn GetAs_bdc8(this: *mut Self) -> *mut list_6dd3 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_b235(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut list_6dd3
    }

    #[inline]
    pub unsafe fn GetAs_list_tuple_string_CopyableAny(this: *mut Self) -> *mut list_tuple_string_CopyableAny {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_list_tuple_string_CopyableAny(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut list_tuple_string_CopyableAny
    }

    #[inline]
    pub unsafe fn GetAs_bb5f(this: *mut Self) -> *mut list_ff33 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_aa82(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut list_ff33
    }

    #[inline]
    pub unsafe fn GetAs_fa58(this: *mut Self) -> *mut list_98dd {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_342f(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut list_98dd
    }

    #[inline]
    pub unsafe fn GetAs_90c4(this: *mut Self) -> *mut list_c7b7 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_0d31(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut list_c7b7
    }

    #[inline]
    pub unsafe fn GetAs_edb0(this: *mut Self) -> *mut list_c801 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_b13d(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut list_c801
    }

    #[inline]
    pub unsafe fn GetAs_0fc4(this: *mut Self) -> *mut list_tuple_u8_ElementOfImplCorpusType {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_a204(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut list_tuple_u8_ElementOfImplCorpusType
    }

    #[inline]
    pub unsafe fn GetAs_8d73(this: *mut Self) -> *mut list_24c3 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_9a15(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut list_24c3
    }

    #[inline]
    pub unsafe fn GetAs_string(this: *mut Self) -> *mut string {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_string(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut string
    }

    #[inline]
    pub unsafe fn GetAs_tuple_bool(this: *mut Self) -> *mut __Cr_tuple_39ed7<bool> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_tuple_bool(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut __Cr_tuple_39ed7<bool>
    }

    #[inline]
    pub unsafe fn GetAs_tuple_i8(this: *mut Self) -> *mut __Cr_tuple_39ed7<i8> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_tuple_i8(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut __Cr_tuple_39ed7<i8>
    }

    #[inline]
    pub unsafe fn GetAs_tuple_f64(this: *mut Self) -> *mut __Cr_tuple_39ed7<f64> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_tuple_f64(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut __Cr_tuple_39ed7<f64>
    }

    #[inline]
    pub unsafe fn GetAs_4810(this: *mut Self) -> *mut tuple_CopyableAny_7dda {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_9238(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut tuple_CopyableAny_7dda
    }

    #[inline]
    pub unsafe fn GetAs_0558(this: *mut Self) -> *mut tuple_CopyableAny_aefe {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_faa3(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut tuple_CopyableAny_aefe
    }

    #[inline]
    pub unsafe fn GetAs_tuple_CopyableAny_CopyableAny(
        this: *mut Self,
    ) -> *mut __Cr_tuple_273e7<CopyableAny, CopyableAny, __tuple_impl_d752> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_tuple_CopyableAny_CopyableAny(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut __Cr_tuple_273e7<CopyableAny, CopyableAny, __tuple_impl_d752>
    }

    #[inline]
    pub unsafe fn GetAs_tuple_CopyableAny(this: *mut Self) -> *mut __Cr_tuple_39ed7<CopyableAny> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_tuple_CopyableAny(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut __Cr_tuple_39ed7<CopyableAny>
    }

    #[inline]
    pub unsafe fn GetAs_074a(this: *mut Self) -> *mut tuple_b38f {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_ebf2(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut tuple_b38f
    }

    #[inline]
    pub unsafe fn GetAs_c54b(this: *mut Self) -> *mut tuple_1705 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_ac94(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut tuple_1705
    }

    #[inline]
    pub unsafe fn GetAs_757f(this: *mut Self) -> *mut tuple_c20e {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_ad3d(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut tuple_c20e
    }

    #[inline]
    pub unsafe fn GetAs_3851(this: *mut Self) -> *mut tuple_5abf {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_de80(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut tuple_5abf
    }

    #[inline]
    pub unsafe fn GetAs_c409(this: *mut Self) -> *mut tuple_8723 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_3b94(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut tuple_8723
    }

    #[inline]
    pub unsafe fn GetAs_aaa1(this: *mut Self) -> *mut tuple_59c5 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_5ae2(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut tuple_59c5
    }

    #[inline]
    pub unsafe fn GetAs_193c(this: *mut Self) -> *mut tuple_cefd {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_5602(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut tuple_cefd
    }

    #[inline]
    pub unsafe fn GetAs_5939(this: *mut Self) -> *mut tuple_225c {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_6344(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut tuple_225c
    }

    #[inline]
    pub unsafe fn GetAs_1638(this: *mut Self) -> *mut tuple_292b {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_e834(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut tuple_292b
    }

    #[inline]
    pub unsafe fn GetAs_tuple_ElementOfImplCorpusType_u8(this: *mut Self) -> *mut tuple_ElementOfImplCorpusType_u8 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_tuple_ElementOfImplCorpusType_u8(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut tuple_ElementOfImplCorpusType_u8
    }

    #[inline]
    pub unsafe fn GetAs_tuple_ElementOfImplCorpusType(this: *mut Self) -> *mut __Cr_tuple_39ed7<usize> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_tuple_ElementOfImplCorpusType(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut __Cr_tuple_39ed7<usize>
    }

    #[inline]
    pub unsafe fn GetAs_238b(this: *mut Self) -> *mut tuple_ASTNode_CopyableAny_CopyableAny {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_1de0(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut tuple_ASTNode_CopyableAny_CopyableAny
    }

    #[inline]
    pub unsafe fn GetAs_tuple_i32_i32_tuple_i32(this: *mut Self) -> *mut tuple_i32_i32_tuple_i32 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_tuple_i32_i32_tuple_i32(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut tuple_i32_i32_tuple_i32
    }

    #[inline]
    pub unsafe fn GetAs_tuple_i32_i32_vector_u8_bool(this: *mut Self) -> *mut tuple_i32_i32_vector_u8_bool {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_tuple_i32_i32_vector_u8_bool(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut tuple_i32_i32_vector_u8_bool
    }

    #[inline]
    pub unsafe fn GetAs_tuple_i32_i32_vector_u8(this: *mut Self) -> *mut tuple_i32_i32_vector_u8 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_tuple_i32_i32_vector_u8(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut tuple_i32_i32_vector_u8
    }

    #[inline]
    pub unsafe fn GetAs_tuple_i32(this: *mut Self) -> *mut __Cr_tuple_39ed7<i32> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_tuple_i32(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut __Cr_tuple_39ed7<i32>
    }

    #[inline]
    pub unsafe fn GetAs_tuple_array_i32_4(this: *mut Self) -> *mut tuple_array_i32_4 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_tuple_array_i32_4(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut tuple_array_i32_4
    }

    #[inline]
    pub unsafe fn GetAs_74e0(this: *mut Self) -> *mut tuple_array_Simd128_4_a123 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_3342(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut tuple_array_Simd128_4_a123
    }

    #[inline]
    pub unsafe fn GetAs_tuple_list_CopyableAny(this: *mut Self) -> *mut __Cr_tuple_39ed7<list_CopyableAny> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_tuple_list_CopyableAny(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut __Cr_tuple_39ed7<list_CopyableAny>
    }

    #[inline]
    pub unsafe fn GetAs_tuple_list_i32_list_i32(this: *mut Self) -> *mut tuple_list_i32_list_i32 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_tuple_list_i32_list_i32(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut tuple_list_i32_list_i32
    }

    #[inline]
    pub unsafe fn GetAs_ebc8(this: *mut Self) -> *mut tuple_fff1 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_9e6c(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut tuple_fff1
    }

    #[inline]
    pub unsafe fn GetAs_a751(this: *mut Self) -> *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_2a39(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>
    }

    #[inline]
    pub unsafe fn GetAs_3fe7(this: *mut Self) -> *mut tuple_4b37 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_dea5(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut tuple_4b37
    }

    #[inline]
    pub unsafe fn GetAs_cc82(this: *mut Self) -> *mut tuple_7018 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_da1c(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut tuple_7018
    }

    #[inline]
    pub unsafe fn GetAs_6101(this: *mut Self) -> *mut __Cr_tuple_39ed7<list_c801> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_5035(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut __Cr_tuple_39ed7<list_c801>
    }

    #[inline]
    pub unsafe fn GetAs_cc9f(this: *mut Self) -> *mut tuple_5bd2 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_9caf(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut tuple_5bd2
    }

    #[inline]
    pub unsafe fn GetAs_384a(this: *mut Self) -> *mut __Cr_tuple_39ed7<list_24c3> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_4cb3(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut __Cr_tuple_39ed7<list_24c3>
    }

    #[inline]
    pub unsafe fn GetAs_tuple_set_i32_set_i32(this: *mut Self) -> *mut tuple_set_i32_set_i32 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_tuple_set_i32_set_i32(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut tuple_set_i32_set_i32
    }

    #[inline]
    pub unsafe fn GetAs_tuple_string_CopyableAny(this: *mut Self) -> *mut tuple_string_CopyableAny {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_tuple_string_CopyableAny(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut tuple_string_CopyableAny
    }

    #[inline]
    pub unsafe fn GetAs_tuple_string_string(this: *mut Self) -> *mut tuple_string_string {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_tuple_string_string(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut tuple_string_string
    }

    #[inline]
    pub unsafe fn GetAs_tuple_string_Flags_vector_u8(this: *mut Self) -> *mut tuple_string_Flags_vector_u8 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_tuple_string_Flags_vector_u8(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut tuple_string_Flags_vector_u8
    }

    #[inline]
    pub unsafe fn GetAs_tuple_string_Flags_vector_u16(this: *mut Self) -> *mut tuple_string_Flags_vector_u16 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_tuple_string_Flags_vector_u16(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut tuple_string_Flags_vector_u16
    }

    #[inline]
    pub unsafe fn GetAs_tuple_string(this: *mut Self) -> *mut __Cr_tuple_39ed7<string> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_tuple_string(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut __Cr_tuple_39ed7<string>
    }

    #[inline]
    pub unsafe fn GetAs_96ad(this: *mut Self) -> *mut tuple_8356 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_7730(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut tuple_8356
    }

    #[inline]
    pub unsafe fn GetAs_tuple_tuple_CopyableAny(
        this: *mut Self,
    ) -> *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_tuple_tuple_CopyableAny(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>
    }

    #[inline]
    pub unsafe fn GetAs_250f(this: *mut Self) -> *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_cf56(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>
    }

    #[inline]
    pub unsafe fn GetAs_fd22(this: *mut Self) -> *mut __Cr_tuple_39ed7<tuple_fff1> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_afc8(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut __Cr_tuple_39ed7<tuple_fff1>
    }

    #[inline]
    pub unsafe fn GetAs_ac9d(this: *mut Self) -> *mut __Cr_tuple_39ed7<tuple_f893> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_546e(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut __Cr_tuple_39ed7<tuple_f893>
    }

    #[inline]
    pub unsafe fn GetAs_1dbf(this: *mut Self) -> *mut __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_ed77(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>
    }

    #[inline]
    pub unsafe fn GetAs_6388(this: *mut Self) -> *mut tuple_7caf {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_0eaf(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut tuple_7caf
    }

    #[inline]
    pub unsafe fn GetAs_5016(this: *mut Self) -> *mut __Cr_tuple_39ed7<variant_09ab> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_a01a(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut __Cr_tuple_39ed7<variant_09ab>
    }

    #[inline]
    pub unsafe fn GetAs_639f(this: *mut Self) -> *mut tuple_d73d {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_708a(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut tuple_d73d
    }

    #[inline]
    pub unsafe fn GetAs_7dc6(this: *mut Self) -> *mut tuple_f893 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_1d9b(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut tuple_f893
    }

    #[inline]
    pub unsafe fn GetAs_tuple_variant_Flag_Flag(this: *mut Self) -> *mut __Cr_tuple_39ed7<variant_ExitCodeT_SignalT> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_tuple_variant_Flag_Flag(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut __Cr_tuple_39ed7<variant_ExitCodeT_SignalT>
    }

    #[inline]
    pub unsafe fn GetAs_tuple_vector_i32_i32(this: *mut Self) -> *mut tuple_vector_i32_i32 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_tuple_vector_i32_i32(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut tuple_vector_i32_i32
    }

    #[inline]
    pub unsafe fn GetAs_tuple_vector_Module(this: *mut Self) -> *mut __Cr_tuple_39ed7<vector_Module> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_tuple_vector_Module(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut __Cr_tuple_39ed7<vector_Module>
    }

    #[inline]
    pub unsafe fn GetAs_tuple_u8_ElementOfImplCorpusType(
        this: *mut Self,
    ) -> *mut __Cr_tuple_273e7<u8, ElementOfImplCorpusType, __tuple_impl_2842> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_tuple_u8_ElementOfImplCorpusType(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut __Cr_tuple_273e7<u8, ElementOfImplCorpusType, __tuple_impl_2842>
    }

    #[inline]
    pub unsafe fn GetAs_tuple_u32(this: *mut Self) -> *mut __Cr_tuple_39ed7<u32> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_tuple_u32(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut __Cr_tuple_39ed7<u32>
    }

    #[inline]
    pub unsafe fn GetAs_tuple_ModuleGraphSpec(this: *mut Self) -> *mut __Cr_tuple_39ed7<ModuleGraphSpec> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_tuple_ModuleGraphSpec(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut __Cr_tuple_39ed7<ModuleGraphSpec>
    }

    #[inline]
    pub unsafe fn GetAs_4a69(this: *mut Self) -> *mut tuple_WasmOpcode_7741 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_b228(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut tuple_WasmOpcode_7741
    }

    #[inline]
    pub unsafe fn GetAs_tuple_WasmOpcode_Float32_Float32(this: *mut Self) -> *mut tuple_WasmOpcode_Float32_Float32 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_tuple_WasmOpcode_Float32_Float32(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut tuple_WasmOpcode_Float32_Float32
    }

    #[inline]
    pub unsafe fn GetAs_tuple_WasmOpcode_Float32(this: *mut Self) -> *mut tuple_WasmOpcode_Float32 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_tuple_WasmOpcode_Float32(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut tuple_WasmOpcode_Float32
    }

    #[inline]
    pub unsafe fn GetAs_8c82(this: *mut Self) -> *mut tuple_WasmOpcode_ca5a {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_05fb(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut tuple_WasmOpcode_ca5a
    }

    #[inline]
    pub unsafe fn GetAs_7d21(this: *mut Self) -> *mut tuple_WasmOpcode_913c {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_32c0(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut tuple_WasmOpcode_913c
    }

    #[inline]
    pub unsafe fn GetAs_c35f(this: *mut Self) -> *mut tuple_WasmOpcode_25df {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_bf80(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut tuple_WasmOpcode_25df
    }

    #[inline]
    pub unsafe fn GetAs_99d8(this: *mut Self) -> *mut variant_i8_ElementOfImplCorpusType {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_31e2(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut variant_i8_ElementOfImplCorpusType
    }

    #[inline]
    pub unsafe fn GetAs_37f1(this: *mut Self) -> *mut variant_CopyableAny_dc04 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_9649(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut variant_CopyableAny_dc04
    }

    #[inline]
    pub unsafe fn GetAs_9f39(this: *mut Self) -> *mut variant_CopyableAny_f486 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_83a0(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut variant_CopyableAny_f486
    }

    #[inline]
    pub unsafe fn GetAs_3ce5(this: *mut Self) -> *mut variant_ede0 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_1cbc(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut variant_ede0
    }

    #[inline]
    pub unsafe fn GetAs_bdbc(
        this: *mut Self,
    ) -> *mut __Cr_variant_38731<ElementOfImplCorpusType, i32, __union_0_0_ElementOfImplCorpusType_i32> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_b479(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut __Cr_variant_38731<ElementOfImplCorpusType, i32, __union_0_0_ElementOfImplCorpusType_i32>
    }

    #[inline]
    pub unsafe fn GetAs_66a4(this: *mut Self) -> *mut variant_d3fa {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_48cc(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut variant_d3fa
    }

    #[inline]
    pub unsafe fn GetAs_f633(this: *mut Self) -> *mut variant_e1d0 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_ff30(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut variant_e1d0
    }

    #[inline]
    pub unsafe fn GetAs_cb7f(this: *mut Self) -> *mut variant_ElementOfImplCorpusType_u32 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_c23d(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut variant_ElementOfImplCorpusType_u32
    }

    #[inline]
    pub unsafe fn GetAs_7900(this: *mut Self) -> *mut variant_09ab {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_2270(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut variant_09ab
    }

    #[inline]
    pub unsafe fn GetAs_ff2f(this: *mut Self) -> *mut variant_00fe {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_1b2b(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut variant_00fe
    }

    #[inline]
    pub unsafe fn GetAs_266e(this: *mut Self) -> *mut variant_37e9 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_7c87(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut variant_37e9
    }

    #[inline]
    pub unsafe fn GetAs_619e(this: *mut Self) -> *mut variant_1f78 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_0ed8(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut variant_1f78
    }

    #[inline]
    pub unsafe fn GetAs_variant_Flag_Flag(this: *mut Self) -> *mut variant_ExitCodeT_SignalT {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_variant_Flag_Flag(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut variant_ExitCodeT_SignalT
    }

    #[inline]
    pub unsafe fn GetAs_vector_Edge(this: *mut Self) -> *mut __Cr_vector_Edge_d92ad {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/./fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_vector_Edge(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/./fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut __Cr_vector_Edge_d92ad
    }

    #[inline]
    pub unsafe fn GetAs_vector_i32(this: *mut Self) -> *mut vector_i32 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_vector_i32(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut vector_i32
    }

    #[inline]
    pub unsafe fn GetAs_vector_u8(this: *mut Self) -> *mut vector_JsType {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_vector_u8(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut vector_JsType
    }

    #[inline]
    pub unsafe fn GetAs_vector_u16(this: *mut Self) -> *mut vector_u16 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_vector_u16(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut vector_u16
    }

    #[inline]
    pub unsafe fn GetAs_u8(this: *mut Self) -> *mut u8 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_u8(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut u8
    }

    #[inline]
    pub unsafe fn GetAs_u32(this: *mut Self) -> *mut u32 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_u32(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut u32
    }

    #[inline]
    pub unsafe fn GetAs_u16(this: *mut Self) -> *mut u16 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_u16(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut u16
    }

    #[inline]
    pub unsafe fn GetAs_Flag(this: *mut Self) -> *mut Flag {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_Flag(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *mut Flag
    }

    #[inline]
    pub unsafe fn GetAs_bool_const(this: *const Self) -> *const bool {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_bool(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const bool
    }

    #[inline]
    pub unsafe fn GetAs_i8_const(this: *const Self) -> *const i8 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_i8(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const i8
    }

    #[inline]
    pub unsafe fn GetAs_f64_const(this: *const Self) -> *const f64 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_f64(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const f64
    }

    #[inline]
    pub unsafe fn GetAs_CopyableAny_const(this: *const Self) -> *const CopyableAny {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_CopyableAny(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const CopyableAny
    }

    #[inline]
    pub unsafe fn GetAs_ElementOfImplCorpusType_const(this: *const Self) -> *const ElementOfImplCorpusType {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_ElementOfImplCorpusType(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const ElementOfImplCorpusType
    }

    #[inline]
    pub unsafe fn GetAs_ASTNode_const(this: *const Self) -> *const ASTNode {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_ASTNode(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const ASTNode
    }

    #[inline]
    pub unsafe fn GetAs_i32_const(this: *const Self) -> *const i32 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_i32(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const i32
    }

    #[inline]
    pub unsafe fn GetAs_array_i32_4_const(this: *const Self) -> *const __Cr_array_b7f31<i32, 4> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_array_i32_4(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const __Cr_array_b7f31<i32, 4>
    }

    #[inline]
    pub unsafe fn GetAs_array_u8_16_const(this: *const Self) -> *const __Cr_array_b7f31<u8, 16> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_array_u8_16(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const __Cr_array_b7f31<u8, 16>
    }

    #[inline]
    pub unsafe fn GetAs_list_CopyableAny_const(this: *const Self) -> *const list_CopyableAny {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_list_CopyableAny(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const list_CopyableAny
    }

    #[inline]
    pub unsafe fn GetAs_list_ElementOfImplCorpusType_const(this: *const Self) -> *const list_ElementOfImplCorpusType {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_list_ElementOfImplCorpusType(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const list_ElementOfImplCorpusType
    }

    #[inline]
    pub unsafe fn GetAs_list_i32_const(this: *const Self) -> *const list_i32 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_list_i32(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const list_i32
    }

    #[inline]
    pub unsafe fn GetAs_list_tuple_i8_const(this: *const Self) -> *const list_tuple_i8 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_list_tuple_i8(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const list_tuple_i8
    }

    #[inline]
    pub unsafe fn GetAs_aa4f(this: *const Self) -> *const list_db77 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_fd0d(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const list_db77
    }

    #[inline]
    pub unsafe fn GetAs_537a(this: *const Self) -> *const list_tuple_ElementOfImplCorpusType_u8 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_8451(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const list_tuple_ElementOfImplCorpusType_u8
    }

    #[inline]
    pub unsafe fn GetAs_9b48(this: *const Self) -> *const list_6dd3 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_b235(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const list_6dd3
    }

    #[inline]
    pub unsafe fn GetAs_list_tuple_string_CopyableAny_const(this: *const Self) -> *const list_tuple_string_CopyableAny {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_list_tuple_string_CopyableAny(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const list_tuple_string_CopyableAny
    }

    #[inline]
    pub unsafe fn GetAs_0349(this: *const Self) -> *const list_ff33 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_aa82(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const list_ff33
    }

    #[inline]
    pub unsafe fn GetAs_bbd1(this: *const Self) -> *const list_98dd {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_342f(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const list_98dd
    }

    #[inline]
    pub unsafe fn GetAs_c1c1(this: *const Self) -> *const list_c7b7 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_0d31(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const list_c7b7
    }

    #[inline]
    pub unsafe fn GetAs_5f76(this: *const Self) -> *const list_c801 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_b13d(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const list_c801
    }

    #[inline]
    pub unsafe fn GetAs_58f8(this: *const Self) -> *const list_tuple_u8_ElementOfImplCorpusType {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_a204(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const list_tuple_u8_ElementOfImplCorpusType
    }

    #[inline]
    pub unsafe fn GetAs_24c8(this: *const Self) -> *const list_24c3 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_9a15(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const list_24c3
    }

    #[inline]
    pub unsafe fn GetAs_string_const(this: *const Self) -> *const string {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_string(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const string
    }

    #[inline]
    pub unsafe fn GetAs_tuple_bool_const(this: *const Self) -> *const __Cr_tuple_39ed7<bool> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_tuple_bool(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const __Cr_tuple_39ed7<bool>
    }

    #[inline]
    pub unsafe fn GetAs_tuple_i8_const(this: *const Self) -> *const __Cr_tuple_39ed7<i8> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_tuple_i8(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const __Cr_tuple_39ed7<i8>
    }

    #[inline]
    pub unsafe fn GetAs_tuple_f64_const(this: *const Self) -> *const __Cr_tuple_39ed7<f64> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_tuple_f64(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const __Cr_tuple_39ed7<f64>
    }

    #[inline]
    pub unsafe fn GetAs_c456(this: *const Self) -> *const tuple_CopyableAny_7dda {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_9238(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const tuple_CopyableAny_7dda
    }

    #[inline]
    pub unsafe fn GetAs_f5f9(this: *const Self) -> *const tuple_CopyableAny_aefe {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_faa3(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const tuple_CopyableAny_aefe
    }

    #[inline]
    pub unsafe fn GetAs_tuple_CopyableAny_CopyableAny_const(
        this: *const Self,
    ) -> *const __Cr_tuple_273e7<CopyableAny, CopyableAny, __tuple_impl_d752> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_tuple_CopyableAny_CopyableAny(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const __Cr_tuple_273e7<CopyableAny, CopyableAny, __tuple_impl_d752>
    }

    #[inline]
    pub unsafe fn GetAs_tuple_CopyableAny_const(this: *const Self) -> *const __Cr_tuple_39ed7<CopyableAny> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_tuple_CopyableAny(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const __Cr_tuple_39ed7<CopyableAny>
    }

    #[inline]
    pub unsafe fn GetAs_c266(this: *const Self) -> *const tuple_b38f {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_ebf2(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const tuple_b38f
    }

    #[inline]
    pub unsafe fn GetAs_6c5c(this: *const Self) -> *const tuple_1705 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_ac94(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const tuple_1705
    }

    #[inline]
    pub unsafe fn GetAs_34ba(this: *const Self) -> *const tuple_c20e {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_ad3d(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const tuple_c20e
    }

    #[inline]
    pub unsafe fn GetAs_a134(this: *const Self) -> *const tuple_5abf {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_de80(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const tuple_5abf
    }

    #[inline]
    pub unsafe fn GetAs_589f(this: *const Self) -> *const tuple_8723 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_3b94(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const tuple_8723
    }

    #[inline]
    pub unsafe fn GetAs_e86e(this: *const Self) -> *const tuple_59c5 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_5ae2(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const tuple_59c5
    }

    #[inline]
    pub unsafe fn GetAs_d56f(this: *const Self) -> *const tuple_cefd {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_5602(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const tuple_cefd
    }

    #[inline]
    pub unsafe fn GetAs_1614(this: *const Self) -> *const tuple_225c {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_6344(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const tuple_225c
    }

    #[inline]
    pub unsafe fn GetAs_b458(this: *const Self) -> *const tuple_292b {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_e834(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const tuple_292b
    }

    #[inline]
    pub unsafe fn GetAs_tuple_ElementOfImplCorpusType_u8_const(
        this: *const Self,
    ) -> *const tuple_ElementOfImplCorpusType_u8 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_tuple_ElementOfImplCorpusType_u8(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const tuple_ElementOfImplCorpusType_u8
    }

    #[inline]
    pub unsafe fn GetAs_tuple_ElementOfImplCorpusType_const(this: *const Self) -> *const __Cr_tuple_39ed7<usize> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_tuple_ElementOfImplCorpusType(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const __Cr_tuple_39ed7<usize>
    }

    #[inline]
    pub unsafe fn GetAs_2a63(this: *const Self) -> *const tuple_ASTNode_CopyableAny_CopyableAny {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_1de0(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const tuple_ASTNode_CopyableAny_CopyableAny
    }

    #[inline]
    pub unsafe fn GetAs_tuple_i32_i32_tuple_i32_const(this: *const Self) -> *const tuple_i32_i32_tuple_i32 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_tuple_i32_i32_tuple_i32(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const tuple_i32_i32_tuple_i32
    }

    #[inline]
    pub unsafe fn GetAs_tuple_i32_i32_vector_u8_bool_const(this: *const Self) -> *const tuple_i32_i32_vector_u8_bool {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_tuple_i32_i32_vector_u8_bool(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const tuple_i32_i32_vector_u8_bool
    }

    #[inline]
    pub unsafe fn GetAs_tuple_i32_i32_vector_u8_const(this: *const Self) -> *const tuple_i32_i32_vector_u8 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_tuple_i32_i32_vector_u8(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const tuple_i32_i32_vector_u8
    }

    #[inline]
    pub unsafe fn GetAs_tuple_i32_const(this: *const Self) -> *const __Cr_tuple_39ed7<i32> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_tuple_i32(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const __Cr_tuple_39ed7<i32>
    }

    #[inline]
    pub unsafe fn GetAs_tuple_array_i32_4_const(this: *const Self) -> *const tuple_array_i32_4 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_tuple_array_i32_4(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const tuple_array_i32_4
    }

    #[inline]
    pub unsafe fn GetAs_tuple_list_CopyableAny_const(this: *const Self) -> *const __Cr_tuple_39ed7<list_CopyableAny> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_tuple_list_CopyableAny(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const __Cr_tuple_39ed7<list_CopyableAny>
    }

    #[inline]
    pub unsafe fn GetAs_tuple_list_i32_list_i32_const(this: *const Self) -> *const tuple_list_i32_list_i32 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_tuple_list_i32_list_i32(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const tuple_list_i32_list_i32
    }

    #[inline]
    pub unsafe fn GetAs_c772(this: *const Self) -> *const tuple_fff1 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_9e6c(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const tuple_fff1
    }

    #[inline]
    pub unsafe fn GetAs_d985(this: *const Self) -> *const __Cr_tuple_39ed7<list_tuple_string_CopyableAny> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_2a39(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const __Cr_tuple_39ed7<list_tuple_string_CopyableAny>
    }

    #[inline]
    pub unsafe fn GetAs_58e9(this: *const Self) -> *const tuple_4b37 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_dea5(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const tuple_4b37
    }

    #[inline]
    pub unsafe fn GetAs_7004(this: *const Self) -> *const tuple_7018 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_da1c(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const tuple_7018
    }

    #[inline]
    pub unsafe fn GetAs_dfef(this: *const Self) -> *const __Cr_tuple_39ed7<list_c801> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_5035(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const __Cr_tuple_39ed7<list_c801>
    }

    #[inline]
    pub unsafe fn GetAs_a8e2(this: *const Self) -> *const tuple_5bd2 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_9caf(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const tuple_5bd2
    }

    #[inline]
    pub unsafe fn GetAs_5cbc(this: *const Self) -> *const __Cr_tuple_39ed7<list_24c3> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_4cb3(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const __Cr_tuple_39ed7<list_24c3>
    }

    #[inline]
    pub unsafe fn GetAs_tuple_string_CopyableAny_const(this: *const Self) -> *const tuple_string_CopyableAny {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_tuple_string_CopyableAny(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const tuple_string_CopyableAny
    }

    #[inline]
    pub unsafe fn GetAs_tuple_string_string_const(this: *const Self) -> *const tuple_string_string {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_tuple_string_string(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const tuple_string_string
    }

    #[inline]
    pub unsafe fn GetAs_tuple_string_const(this: *const Self) -> *const __Cr_tuple_39ed7<string> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_tuple_string(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const __Cr_tuple_39ed7<string>
    }

    #[inline]
    pub unsafe fn GetAs_56d3(this: *const Self) -> *const tuple_8356 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_7730(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const tuple_8356
    }

    #[inline]
    pub unsafe fn GetAs_tuple_tuple_CopyableAny_const(
        this: *const Self,
    ) -> *const __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_tuple_tuple_CopyableAny(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>
    }

    #[inline]
    pub unsafe fn GetAs_a607(this: *const Self) -> *const __Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_cf56(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const __Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>
    }

    #[inline]
    pub unsafe fn GetAs_95d6(this: *const Self) -> *const __Cr_tuple_39ed7<tuple_fff1> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_afc8(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const __Cr_tuple_39ed7<tuple_fff1>
    }

    #[inline]
    pub unsafe fn GetAs_cbd5(this: *const Self) -> *const __Cr_tuple_39ed7<tuple_f893> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_546e(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const __Cr_tuple_39ed7<tuple_f893>
    }

    #[inline]
    pub unsafe fn GetAs_d055(this: *const Self) -> *const __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_ed77(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>
    }

    #[inline]
    pub unsafe fn GetAs_44ce(this: *const Self) -> *const tuple_7caf {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_0eaf(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const tuple_7caf
    }

    #[inline]
    pub unsafe fn GetAs_b2a6(this: *const Self) -> *const __Cr_tuple_39ed7<variant_09ab> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_a01a(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const __Cr_tuple_39ed7<variant_09ab>
    }

    #[inline]
    pub unsafe fn GetAs_89f8(this: *const Self) -> *const tuple_d73d {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_708a(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const tuple_d73d
    }

    #[inline]
    pub unsafe fn GetAs_b688(this: *const Self) -> *const tuple_f893 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_1d9b(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const tuple_f893
    }

    #[inline]
    pub unsafe fn GetAs_tuple_variant_Flag_Flag_const(
        this: *const Self,
    ) -> *const __Cr_tuple_39ed7<variant_ExitCodeT_SignalT> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_tuple_variant_Flag_Flag(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const __Cr_tuple_39ed7<variant_ExitCodeT_SignalT>
    }

    #[inline]
    pub unsafe fn GetAs_tuple_vector_i32_i32_const(this: *const Self) -> *const tuple_vector_i32_i32 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_tuple_vector_i32_i32(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const tuple_vector_i32_i32
    }

    #[inline]
    pub unsafe fn GetAs_tuple_u8_ElementOfImplCorpusType_const(
        this: *const Self,
    ) -> *const __Cr_tuple_273e7<u8, ElementOfImplCorpusType, __tuple_impl_2842> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_tuple_u8_ElementOfImplCorpusType(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const __Cr_tuple_273e7<u8, ElementOfImplCorpusType, __tuple_impl_2842>
    }

    #[inline]
    pub unsafe fn GetAs_tuple_u32_const(this: *const Self) -> *const __Cr_tuple_39ed7<u32> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_tuple_u32(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const __Cr_tuple_39ed7<u32>
    }

    #[inline]
    pub unsafe fn GetAs_6c3e(this: *const Self) -> *const variant_i8_ElementOfImplCorpusType {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_31e2(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const variant_i8_ElementOfImplCorpusType
    }

    #[inline]
    pub unsafe fn GetAs_526e(this: *const Self) -> *const variant_CopyableAny_dc04 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_9649(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const variant_CopyableAny_dc04
    }

    #[inline]
    pub unsafe fn GetAs_e0f8(this: *const Self) -> *const variant_CopyableAny_f486 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_83a0(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const variant_CopyableAny_f486
    }

    #[inline]
    pub unsafe fn GetAs_0e32(this: *const Self) -> *const variant_ede0 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_1cbc(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const variant_ede0
    }

    #[inline]
    pub unsafe fn GetAs_367c(
        this: *const Self,
    ) -> *const __Cr_variant_38731<ElementOfImplCorpusType, i32, __union_0_0_ElementOfImplCorpusType_i32> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_b479(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_
            as *const __Cr_variant_38731<ElementOfImplCorpusType, i32, __union_0_0_ElementOfImplCorpusType_i32>
    }

    #[inline]
    pub unsafe fn GetAs_ede6(this: *const Self) -> *const variant_d3fa {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_48cc(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const variant_d3fa
    }

    #[inline]
    pub unsafe fn GetAs_e904(this: *const Self) -> *const variant_e1d0 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_ff30(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const variant_e1d0
    }

    #[inline]
    pub unsafe fn GetAs_51aa(this: *const Self) -> *const variant_ElementOfImplCorpusType_u32 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_c23d(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const variant_ElementOfImplCorpusType_u32
    }

    #[inline]
    pub unsafe fn GetAs_2d20(this: *const Self) -> *const variant_09ab {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_2270(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const variant_09ab
    }

    #[inline]
    pub unsafe fn GetAs_3c24(this: *const Self) -> *const variant_00fe {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_1b2b(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const variant_00fe
    }

    #[inline]
    pub unsafe fn GetAs_e2ee(this: *const Self) -> *const variant_37e9 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_7c87(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const variant_37e9
    }

    #[inline]
    pub unsafe fn GetAs_254e(this: *const Self) -> *const variant_1f78 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_0ed8(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const variant_1f78
    }

    #[inline]
    pub unsafe fn GetAs_variant_Flag_Flag_const(this: *const Self) -> *const variant_ExitCodeT_SignalT {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_variant_Flag_Flag(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const variant_ExitCodeT_SignalT
    }

    #[inline]
    pub unsafe fn GetAs_vector_Edge_const(this: *const Self) -> *const __Cr_vector_Edge_d92ad {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/./fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_vector_Edge(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/./fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const __Cr_vector_Edge_d92ad
    }

    #[inline]
    pub unsafe fn GetAs_vector_i32_const(this: *const Self) -> *const vector_i32 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_vector_i32(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const vector_i32
    }

    #[inline]
    pub unsafe fn GetAs_vector_u8_const(this: *const Self) -> *const vector_JsType {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_vector_u8(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const vector_JsType
    }

    #[inline]
    pub unsafe fn GetAs_vector_u16_const(this: *const Self) -> *const vector_u16 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_vector_u16(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const vector_u16
    }

    #[inline]
    pub unsafe fn GetAs_u8_const(this: *const Self) -> *const u8 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_u8(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const u8
    }

    #[inline]
    pub unsafe fn GetAs_u32_const(this: *const Self) -> *const u32 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_u32(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const u32
    }

    #[inline]
    pub unsafe fn GetAs_u16_const(this: *const Self) -> *const u16 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_u16(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const u16
    }

    #[inline]
    pub unsafe fn GetAs_Flag_const(this: *const Self) -> *const Flag {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Object is empty!".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !Self::Has_Flag(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<12>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Wrong type!".as_ptr() as *const [i8; 12],
                ));
            }
        }
        (*this).value_ as *const Flag
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { vtable_: std::ptr::null::<AnyBase_VTable>(), value_: std::ptr::null_mut::<rt::c_void>() }
    }

    #[inline]
    pub unsafe fn new_AnyBase_ref(other: *mut Self) -> Self {
        Self {
            vtable_: __Cr_exchange_T_mutrtcvoid_ref_42_9923b::<AnyBase_VTable>(
                &raw mut (*other).vtable_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            value_: __Cr_exchange_T_mutrtcvoid_ref_42_f4029::<rt::c_void>(
                &raw mut (*other).value_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
        }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        Self::Destroy(this);
        (*this).vtable_ = __Cr_exchange_T_mutrtcvoid_ref_42_9923b::<AnyBase_VTable>(
            &raw mut (*other).vtable_,
            &mut std::ptr::null_mut::<rt::c_void>(),
        );
        (*this).value_ = __Cr_exchange_T_mutrtcvoid_ref_42_f4029::<rt::c_void>(
            &raw mut (*other).value_,
            &mut std::ptr::null_mut::<rt::c_void>(),
        );
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Destroy(this); }

    #[inline]
    pub unsafe fn Destroy(this: *mut Self) {
        if Self::has_value(this) {
            rt::known((*(*this).vtable_).destroy)((*this).value_);
        }
    }

    #[inline]
    pub unsafe fn CopyFrom(this: *mut Self, other: *const Self) {
        {
            rt::temp!(t_1, LogMessageFatal);
            if Self::has_value(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    108,
                    c"!has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<33>(
                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                    c"CopyFrom called on a full object".as_ptr() as *const [i8; 33],
                ));
            }
        }
        if Self::has_value(other) {
            (*this).vtable_ = (*other).vtable_;
            (*this).value_ = rt::known((*(*this).vtable_).copy)((*other).value_);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnyBase_VTable {
    pub type_id: *const rt::c_void,
    pub destroy: Option<unsafe fn(*mut rt::c_void)>,
    pub copy: Option<unsafe fn(*mut rt::c_void) -> *mut rt::c_void>,
}

impl AnyBase {
    #[inline]
    pub unsafe fn DestroyImpl_Value(p: *mut rt::c_void) {
        if !(p as *mut Value).is_null() {
            Json_dtor_2e845(p as *mut Value);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_bool(p: *mut rt::c_void) {
        if !(p as *mut bool).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_i8(p: *mut rt::c_void) {
        if !(p as *mut i8).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_f64(p: *mut rt::c_void) {
        if !(p as *mut f64).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_Domain_Value(p: *mut rt::c_void) {
        if !(p as *mut Domain<Value>).is_null() {
            Domain::<Value>::dtor::<
                unsafe fn(*mut Value, *mut TypedDomainConcept<Value>, BitGenRef),
                unsafe fn(*mut Value, *const TypedDomainConcept<Value>, *const CopyableAny),
            >(p as *mut Domain<Value>);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_CopyableAny(p: *mut rt::c_void) {
        if !(p as *mut CopyableAny).is_null() {
            CopyableAny::dtor(p as *mut CopyableAny);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_ElementOfImplCorpusType(p: *mut rt::c_void) {
        if !(p as *mut ElementOfImplCorpusType).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_ASTNode(p: *mut rt::c_void) {
        if !(p as *mut ASTNode).is_null() {
            ASTNode::dtor(p as *mut ASTNode);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_i32(p: *mut rt::c_void) {
        if !(p as *mut i32).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_array_i32_4(p: *mut rt::c_void) {
        if !(p as *mut __Cr_array_b7f31<i32, 4>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_array_u8_16(p: *mut rt::c_void) {
        if !(p as *mut __Cr_array_b7f31<u8, 16>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_array_Simd128_2(p: *mut rt::c_void) {
        if !(p as *mut __Cr_array_b7f31<Simd128, 2>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_array_Simd128_3(p: *mut rt::c_void) {
        if !(p as *mut __Cr_array_b7f31<Simd128, 3>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_array_Simd128_4(p: *mut rt::c_void) {
        if !(p as *mut __Cr_array_b7f31<Simd128, 4>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_list_CopyableAny(p: *mut rt::c_void) {
        if !(p as *mut list_CopyableAny).is_null() {
            list_CopyableAny::__Cr_dtor_47ce2(p as *mut list_CopyableAny);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_list_ElementOfImplCorpusType(p: *mut rt::c_void) {
        if !(p as *mut list_ElementOfImplCorpusType).is_null() {
            list_ElementOfImplCorpusType::__Cr_dtor_abdb5(p as *mut list_ElementOfImplCorpusType);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_list_i32(p: *mut rt::c_void) {
        if !(p as *mut list_i32).is_null() {
            list_i32::__Cr_dtor_abdb5(p as *mut list_i32);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_list_tuple_i8(p: *mut rt::c_void) {
        if !(p as *mut list_tuple_i8).is_null() {
            list_tuple_i8::__Cr_dtor_abdb5(p as *mut list_tuple_i8);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_9074(p: *mut rt::c_void) {
        if !(p as *mut list_db77).is_null() {
            list_db77::__Cr_dtor_abdb5(p as *mut list_db77);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_80c0(p: *mut rt::c_void) {
        if !(p as *mut list_tuple_ElementOfImplCorpusType_u8).is_null() {
            list_tuple_ElementOfImplCorpusType_u8::__Cr_dtor_abdb5(p as *mut list_tuple_ElementOfImplCorpusType_u8);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_a285(p: *mut rt::c_void) {
        if !(p as *mut list_6dd3).is_null() {
            list_6dd3::__Cr_dtor_335b2(p as *mut list_6dd3);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_list_tuple_string_CopyableAny(p: *mut rt::c_void) {
        if !(p as *mut list_tuple_string_CopyableAny).is_null() {
            list_tuple_string_CopyableAny::__Cr_dtor_f588a(p as *mut list_tuple_string_CopyableAny);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_8056(p: *mut rt::c_void) {
        if !(p as *mut list_ff33).is_null() {
            list_ff33::__Cr_dtor_abdb5(p as *mut list_ff33);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_d274(p: *mut rt::c_void) {
        if !(p as *mut list_98dd).is_null() {
            list_98dd::__Cr_dtor_abdb5(p as *mut list_98dd);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_b64b(p: *mut rt::c_void) {
        if !(p as *mut list_c7b7).is_null() {
            list_c7b7::__Cr_dtor_9e5d6(p as *mut list_c7b7);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_358f(p: *mut rt::c_void) {
        if !(p as *mut list_c801).is_null() {
            list_c801::__Cr_dtor_abdb5(p as *mut list_c801);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_6364(p: *mut rt::c_void) {
        if !(p as *mut list_tuple_u8_ElementOfImplCorpusType).is_null() {
            list_tuple_u8_ElementOfImplCorpusType::__Cr_dtor_abdb5(p as *mut list_tuple_u8_ElementOfImplCorpusType);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_60cc(p: *mut rt::c_void) {
        if !(p as *mut list_24c3).is_null() {
            list_24c3::dtor(p as *mut list_24c3);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_map_string_Value(p: *mut rt::c_void) {
        if !(p as *mut map_string_Value).is_null() {
            map_string_Value::__Cr_dtor_69acd(p as *mut map_string_Value);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_pair_string_Value(p: *mut rt::c_void) {
        if !(p as *mut pair<string, Value>).is_null() {
            pair::<string, Value>::__Cr_dtor_5a50b(p as *mut pair<string, Value>);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_set_i32(p: *mut rt::c_void) {
        if !(p as *mut set_i32).is_null() {
            set_i32::__Cr_dtor_92975(p as *mut set_i32);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_string(p: *mut rt::c_void) {
        if !(p as *mut string).is_null() {
            string::__Cr_dtor_8796b(p as *mut string);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_tuple_bool(p: *mut rt::c_void) {
        if !(p as *mut __Cr_tuple_39ed7<bool>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_tuple_i8(p: *mut rt::c_void) {
        if !(p as *mut __Cr_tuple_39ed7<i8>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_tuple_f64(p: *mut rt::c_void) {
        if !(p as *mut __Cr_tuple_39ed7<f64>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_8b75(p: *mut rt::c_void) {
        if !(p as *mut tuple_CopyableAny_7dda).is_null() {
            tuple_CopyableAny_7dda::__Cr_dtor_65ed1(p as *mut tuple_CopyableAny_7dda);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_b713(p: *mut rt::c_void) {
        if !(p as *mut tuple_CopyableAny_aefe).is_null() {
            tuple_CopyableAny_aefe::__Cr_dtor_2c7e4(p as *mut tuple_CopyableAny_aefe);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_tuple_CopyableAny_CopyableAny(p: *mut rt::c_void) {
        if !(p as *mut __Cr_tuple_273e7<CopyableAny, CopyableAny, __tuple_impl_d752>).is_null() {
            __Cr_tuple_273e7::<CopyableAny, CopyableAny, __tuple_impl_d752>::__Cr_dtor_abd5e(
                p as *mut __Cr_tuple_273e7<CopyableAny, CopyableAny, __tuple_impl_d752>,
            );
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_tuple_CopyableAny(p: *mut rt::c_void) {
        if !(p as *mut __Cr_tuple_39ed7<CopyableAny>).is_null() {
            __Cr_tuple_39ed7::<CopyableAny>::__Cr_dtor_3c021(p as *mut __Cr_tuple_39ed7<CopyableAny>);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_9d53(p: *mut rt::c_void) {
        if !(p as *mut tuple_b38f).is_null() {
            tuple_b38f::__Cr_dtor_73e3b(p as *mut tuple_b38f);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_3b97(p: *mut rt::c_void) {
        if !(p as *mut tuple_1705).is_null() {
            tuple_1705::__Cr_dtor_77a86(p as *mut tuple_1705);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_8c96(p: *mut rt::c_void) {
        if !(p as *mut tuple_c20e).is_null() {
            tuple_c20e::__Cr_dtor_ef013(p as *mut tuple_c20e);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_044b(p: *mut rt::c_void) {
        if !(p as *mut tuple_5abf).is_null() {
            tuple_5abf::__Cr_dtor_f6581(p as *mut tuple_5abf);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_61f3(p: *mut rt::c_void) {
        if !(p as *mut tuple_8723).is_null() {
            tuple_8723::__Cr_dtor_72d57(p as *mut tuple_8723);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_a4ac(p: *mut rt::c_void) {
        if !(p as *mut tuple_59c5).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_5e5d(p: *mut rt::c_void) {
        if !(p as *mut tuple_cefd).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_8742(p: *mut rt::c_void) {
        if !(p as *mut tuple_225c).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_105f(p: *mut rt::c_void) {
        if !(p as *mut tuple_292b).is_null() {
            tuple_292b::__Cr_dtor_b6111(p as *mut tuple_292b);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_tuple_ElementOfImplCorpusType_u8(p: *mut rt::c_void) {
        if !(p as *mut tuple_ElementOfImplCorpusType_u8).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_tuple_ElementOfImplCorpusType(p: *mut rt::c_void) {
        if !(p as *mut __Cr_tuple_39ed7<usize>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_db23(p: *mut rt::c_void) {
        if !(p as *mut tuple_ASTNode_CopyableAny_CopyableAny).is_null() {
            tuple_ASTNode_CopyableAny_CopyableAny::__Cr_dtor_88a9f(p as *mut tuple_ASTNode_CopyableAny_CopyableAny);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_tuple_i32_i32_tuple_i32(p: *mut rt::c_void) {
        if !(p as *mut tuple_i32_i32_tuple_i32).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_tuple_i32_i32_vector_u8_bool(p: *mut rt::c_void) {
        if !(p as *mut tuple_i32_i32_vector_u8_bool).is_null() {
            tuple_i32_i32_vector_u8_bool::__Cr_dtor_38b9f(p as *mut tuple_i32_i32_vector_u8_bool);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_tuple_i32_i32_vector_u8(p: *mut rt::c_void) {
        if !(p as *mut tuple_i32_i32_vector_u8).is_null() {
            tuple_i32_i32_vector_u8::__Cr_dtor_2d5ca(p as *mut tuple_i32_i32_vector_u8);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_tuple_i32(p: *mut rt::c_void) {
        if !(p as *mut __Cr_tuple_39ed7<i32>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_tuple_array_i32_4(p: *mut rt::c_void) {
        if !(p as *mut tuple_array_i32_4).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_c2dc(p: *mut rt::c_void) {
        if !(p as *mut tuple_array_Simd128_4_a123).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_tuple_list_CopyableAny(p: *mut rt::c_void) {
        if !(p as *mut __Cr_tuple_39ed7<list_CopyableAny>).is_null() {
            __Cr_tuple_39ed7::<list_CopyableAny>::__Cr_dtor_987c6(p as *mut __Cr_tuple_39ed7<list_CopyableAny>);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_tuple_list_i32_list_i32(p: *mut rt::c_void) {
        if !(p as *mut tuple_list_i32_list_i32).is_null() {
            tuple_list_i32_list_i32::__Cr_dtor_9cc93(p as *mut tuple_list_i32_list_i32);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_3efe(p: *mut rt::c_void) {
        if !(p as *mut tuple_fff1).is_null() {
            tuple_fff1::__Cr_dtor_795da(p as *mut tuple_fff1);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_81b8(p: *mut rt::c_void) {
        if !(p as *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>).is_null() {
            __Cr_tuple_39ed7::<list_tuple_string_CopyableAny>::__Cr_dtor_3876e(
                p as *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
            );
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_fb86(p: *mut rt::c_void) {
        if !(p as *mut tuple_4b37).is_null() {
            tuple_4b37::__Cr_dtor_e0165(p as *mut tuple_4b37);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_5b6e(p: *mut rt::c_void) {
        if !(p as *mut tuple_7018).is_null() {
            tuple_7018::__Cr_dtor_2229c(p as *mut tuple_7018);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_ab06(p: *mut rt::c_void) {
        if !(p as *mut __Cr_tuple_39ed7<list_c801>).is_null() {
            __Cr_tuple_39ed7::<list_c801>::__Cr_dtor_33bbd(p as *mut __Cr_tuple_39ed7<list_c801>);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_6354(p: *mut rt::c_void) {
        if !(p as *mut tuple_5bd2).is_null() {
            tuple_5bd2::__Cr_dtor_8935c(p as *mut tuple_5bd2);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_6be4(p: *mut rt::c_void) {
        if !(p as *mut __Cr_tuple_39ed7<list_24c3>).is_null() {
            __Cr_tuple_39ed7::<list_24c3>::__Cr_dtor_2724b(p as *mut __Cr_tuple_39ed7<list_24c3>);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_tuple_set_i32_set_i32(p: *mut rt::c_void) {
        if !(p as *mut tuple_set_i32_set_i32).is_null() {
            tuple_set_i32_set_i32::__Cr_dtor_e0b54(p as *mut tuple_set_i32_set_i32);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_tuple_string_CopyableAny(p: *mut rt::c_void) {
        if !(p as *mut tuple_string_CopyableAny).is_null() {
            tuple_string_CopyableAny::__Cr_dtor_b3680(p as *mut tuple_string_CopyableAny);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_tuple_string_string(p: *mut rt::c_void) {
        if !(p as *mut tuple_string_string).is_null() {
            tuple_string_string::__Cr_dtor_2bba3(p as *mut tuple_string_string);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_tuple_string_Flags_vector_u8(p: *mut rt::c_void) {
        if !(p as *mut tuple_string_Flags_vector_u8).is_null() {
            tuple_string_Flags_vector_u8::__Cr_dtor_213b3(p as *mut tuple_string_Flags_vector_u8);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_tuple_string_Flags_vector_u16(p: *mut rt::c_void) {
        if !(p as *mut tuple_string_Flags_vector_u16).is_null() {
            tuple_string_Flags_vector_u16::__Cr_dtor_5d92b(p as *mut tuple_string_Flags_vector_u16);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_tuple_string(p: *mut rt::c_void) {
        if !(p as *mut __Cr_tuple_39ed7<string>).is_null() {
            __Cr_tuple_39ed7::<string>::__Cr_dtor_2d73a(p as *mut __Cr_tuple_39ed7<string>);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_cd08(p: *mut rt::c_void) {
        if !(p as *mut tuple_8356).is_null() {
            tuple_8356::__Cr_dtor_df4f6(p as *mut tuple_8356);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_tuple_tuple_CopyableAny(p: *mut rt::c_void) {
        if !(p as *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>).is_null() {
            __Cr_tuple_39ed7::<__Cr_tuple_39ed7<CopyableAny>>::__Cr_dtor_1737f(
                p as *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
            );
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_7026(p: *mut rt::c_void) {
        if !(p as *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_0dba(p: *mut rt::c_void) {
        if !(p as *mut __Cr_tuple_39ed7<tuple_fff1>).is_null() {
            __Cr_tuple_39ed7::<tuple_fff1>::__Cr_dtor_a6ef5(p as *mut __Cr_tuple_39ed7<tuple_fff1>);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_5f03(p: *mut rt::c_void) {
        if !(p as *mut __Cr_tuple_39ed7<tuple_f893>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_716c(p: *mut rt::c_void) {
        if !(p as *mut __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_9829(p: *mut rt::c_void) {
        if !(p as *mut tuple_7caf).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_e838(p: *mut rt::c_void) {
        if !(p as *mut __Cr_tuple_39ed7<variant_09ab>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_4774(p: *mut rt::c_void) {
        if !(p as *mut tuple_d73d).is_null() {
            tuple_d73d::__Cr_dtor_7c047(p as *mut tuple_d73d);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_61ce(p: *mut rt::c_void) {
        if !(p as *mut tuple_f893).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_tuple_variant_Flag_Flag(p: *mut rt::c_void) {
        if !(p as *mut __Cr_tuple_39ed7<variant_ExitCodeT_SignalT>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_tuple_vector_i32_i32(p: *mut rt::c_void) {
        if !(p as *mut tuple_vector_i32_i32).is_null() {
            tuple_vector_i32_i32::__Cr_dtor_7580d(p as *mut tuple_vector_i32_i32);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_tuple_vector_Module(p: *mut rt::c_void) {
        if !(p as *mut __Cr_tuple_39ed7<vector_Module>).is_null() {
            __Cr_tuple_39ed7::<vector_Module>::__Cr_dtor_c8d26(p as *mut __Cr_tuple_39ed7<vector_Module>);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_tuple_u8_ElementOfImplCorpusType(p: *mut rt::c_void) {
        if !(p as *mut __Cr_tuple_273e7<u8, ElementOfImplCorpusType, __tuple_impl_2842>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_tuple_u32(p: *mut rt::c_void) {
        if !(p as *mut __Cr_tuple_39ed7<u32>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_tuple_ModuleGraphSpec(p: *mut rt::c_void) {
        if !(p as *mut __Cr_tuple_39ed7<ModuleGraphSpec>).is_null() {
            __Cr_tuple_39ed7::<ModuleGraphSpec>::__Cr_dtor_169cd(p as *mut __Cr_tuple_39ed7<ModuleGraphSpec>);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_1f57(p: *mut rt::c_void) {
        if !(p as *mut tuple_WasmOpcode_7741).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_tuple_WasmOpcode_Float32_Float32(p: *mut rt::c_void) {
        if !(p as *mut tuple_WasmOpcode_Float32_Float32).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_tuple_WasmOpcode_Float32(p: *mut rt::c_void) {
        if !(p as *mut tuple_WasmOpcode_Float32).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_cf9b(p: *mut rt::c_void) {
        if !(p as *mut tuple_WasmOpcode_ca5a).is_null() {
            tuple_WasmOpcode_ca5a::__Cr_dtor_30589(p as *mut tuple_WasmOpcode_ca5a);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_b272(p: *mut rt::c_void) {
        if !(p as *mut tuple_WasmOpcode_913c).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_2974(p: *mut rt::c_void) {
        if !(p as *mut tuple_WasmOpcode_25df).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_3f2c(p: *mut rt::c_void) {
        if !(p as *mut variant_i8_ElementOfImplCorpusType).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_03c7(p: *mut rt::c_void) {
        if !(p as *mut variant_CopyableAny_dc04).is_null() {
            variant_CopyableAny_dc04::__Cr_dtor_3abf6(p as *mut variant_CopyableAny_dc04);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_ae3c(p: *mut rt::c_void) {
        if !(p as *mut variant_CopyableAny_f486).is_null() {
            variant_CopyableAny_f486::__Cr_dtor_d8613(p as *mut variant_CopyableAny_f486);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_317a(p: *mut rt::c_void) {
        if !(p as *mut variant_ede0).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_db20(p: *mut rt::c_void) {
        if !(p as *mut __Cr_variant_38731<ElementOfImplCorpusType, i32, __union_0_0_ElementOfImplCorpusType_i32>)
            .is_null()
        {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_52a1(p: *mut rt::c_void) {
        if !(p as *mut variant_d3fa).is_null() {
            variant_d3fa::__Cr_dtor_23405(p as *mut variant_d3fa);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_4b4c(p: *mut rt::c_void) {
        if !(p as *mut variant_e1d0).is_null() {
            variant_e1d0::__Cr_dtor_9b7cf(p as *mut variant_e1d0);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_1fcd(p: *mut rt::c_void) {
        if !(p as *mut variant_ElementOfImplCorpusType_u32).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_6c05(p: *mut rt::c_void) {
        if !(p as *mut variant_09ab).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_8ba6(p: *mut rt::c_void) {
        if !(p as *mut variant_00fe).is_null() {
            variant_00fe::__Cr_dtor_8283d(p as *mut variant_00fe);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_712a(p: *mut rt::c_void) {
        if !(p as *mut variant_37e9).is_null() {
            variant_37e9::__Cr_dtor_91a2f(p as *mut variant_37e9);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_7c2b(p: *mut rt::c_void) {
        if !(p as *mut variant_1f78).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_variant_Flag_Flag(p: *mut rt::c_void) {
        if !(p as *mut variant_ExitCodeT_SignalT).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_variant_GenericKind_u32(p: *mut rt::c_void) {
        if !(p as *mut variant_GenericKind_u32).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_45e2(p: *mut rt::c_void) {
        if !(p as *mut variant_FunctionType_a37b).is_null() {
            variant_FunctionType_a37b::__Cr_dtor_a87dc(p as *mut variant_FunctionType_a37b);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_variant_NumType_RefType(p: *mut rt::c_void) {
        if !(p as *mut variant_NumType_RefType).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_vector_Value(p: *mut rt::c_void) {
        if !(p as *mut __Cr_vector_Value_e452e).is_null() {
            __Cr_vector_Value_e452e::__Cr_dtor_7b13c(p as *mut __Cr_vector_Value_e452e);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_vector_Edge(p: *mut rt::c_void) {
        if !(p as *mut __Cr_vector_Edge_d92ad).is_null() {
            __Cr_vector_Edge_d92ad::__Cr_dtor_6810b(p as *mut __Cr_vector_Edge_d92ad);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_vector_i32(p: *mut rt::c_void) {
        if !(p as *mut vector_i32).is_null() {
            vector_i32::__Cr_dtor_6810b(p as *mut vector_i32);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_vector_u8(p: *mut rt::c_void) {
        if !(p as *mut vector_JsType).is_null() {
            vector_JsType::__Cr_dtor_6810b(p as *mut vector_JsType);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_vector_u16(p: *mut rt::c_void) {
        if !(p as *mut vector_u16).is_null() {
            vector_u16::__Cr_dtor_6810b(p as *mut vector_u16);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_vector_DriverActionSpec(p: *mut rt::c_void) {
        if !(p as *mut vector_DriverActionSpec).is_null() {
            vector_DriverActionSpec::__Cr_dtor_6810b(p as *mut vector_DriverActionSpec);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_vector_EdgeSpec(p: *mut rt::c_void) {
        if !(p as *mut vector_EdgeSpec).is_null() {
            vector_EdgeSpec::__Cr_dtor_6810b(p as *mut vector_EdgeSpec);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_vector_SourceModuleSpec(p: *mut rt::c_void) {
        if !(p as *mut vector_SourceModuleSpec).is_null() {
            vector_SourceModuleSpec::__Cr_dtor_7d18b(p as *mut vector_SourceModuleSpec);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_vector_StmtSpec(p: *mut rt::c_void) {
        if !(p as *mut vector_StmtSpec).is_null() {
            vector_StmtSpec::__Cr_dtor_6810b(p as *mut vector_StmtSpec);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_vector_SyntheticModuleKind(p: *mut rt::c_void) {
        if !(p as *mut vector_JsType).is_null() {
            vector_JsType::__Cr_dtor_6810b(p as *mut vector_JsType);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_vector_FuzzBinopOp(p: *mut rt::c_void) {
        if !(p as *mut vector_FuzzBinopOp).is_null() {
            vector_FuzzBinopOp::__Cr_dtor_6810b(p as *mut vector_FuzzBinopOp);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_vector_FieldType(p: *mut rt::c_void) {
        if !(p as *mut vector_FieldType).is_null() {
            vector_FieldType::__Cr_dtor_6810b(p as *mut vector_FieldType);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_vector_Module(p: *mut rt::c_void) {
        if !(p as *mut vector_Module).is_null() {
            vector_Module::__Cr_dtor_b6134(p as *mut vector_Module);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_vector_RecursionGroup(p: *mut rt::c_void) {
        if !(p as *mut vector_RecursionGroup).is_null() {
            vector_RecursionGroup::__Cr_dtor_94404(p as *mut vector_RecursionGroup);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_vector_SubType(p: *mut rt::c_void) {
        if !(p as *mut vector_SubType).is_null() {
            vector_SubType::__Cr_dtor_52a82(p as *mut vector_SubType);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_vector_ValType(p: *mut rt::c_void) {
        if !(p as *mut vector_ValType).is_null() {
            vector_ValType::__Cr_dtor_6810b(p as *mut vector_ValType);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_u8(p: *mut rt::c_void) {
        if !(p as *mut u8).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_u32(p: *mut rt::c_void) {
        if !(p as *mut u32).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_u16(p: *mut rt::c_void) {
        if !(p as *mut u16).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_DefaultExportKind(p: *mut rt::c_void) {
        if !(p as *mut DefaultExportKind).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_DriverActionKind(p: *mut rt::c_void) {
        if !(p as *mut DriverActionKind).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_DriverActionSpec(p: *mut rt::c_void) {
        if !(p as *mut DriverActionSpec).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_EdgeKind(p: *mut rt::c_void) {
        if !(p as *mut EdgeKind).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_EdgeSpec(p: *mut rt::c_void) {
        if !(p as *mut EdgeSpec).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_ModuleGraphSpec(p: *mut rt::c_void) {
        if !(p as *mut ModuleGraphSpec).is_null() {
            ModuleGraphSpec::dtor(p as *mut ModuleGraphSpec);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_OpKind(p: *mut rt::c_void) {
        if !(p as *mut OpKind).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_SourceModuleSpec(p: *mut rt::c_void) {
        if !(p as *mut SourceModuleSpec).is_null() {
            SourceModuleSpec::dtor(p as *mut SourceModuleSpec);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_StmtSpec(p: *mut rt::c_void) {
        if !(p as *mut StmtSpec).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_SyntheticModuleKind(p: *mut rt::c_void) {
        if !(p as *mut SyntheticModuleKind).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_ThenExportSpec(p: *mut rt::c_void) {
        if !(p as *mut ThenExportSpec).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_ThenSettleKind(p: *mut rt::c_void) {
        if !(p as *mut ThenSettleKind).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_WrapperKind(p: *mut rt::c_void) {
        if !(p as *mut WrapperKind).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_Flags(p: *mut rt::c_void) {
        if !(p as *mut Flags<i32, i32>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_SharedFlag(p: *mut rt::c_void) {
        if !(p as *mut StrongAlias<SharedFlagTag, bool>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_Float32(p: *mut rt::c_void) {
        if !(p as *mut Float32).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_Simd128(p: *mut rt::c_void) {
        if !(p as *mut Simd128).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_Flag(p: *mut rt::c_void) {
        if !(p as *mut Flag).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_FuzzBinopOp(p: *mut rt::c_void) {
        if !(p as *mut FuzzBinopOp).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_FuzzExtMulPairwiseTree(p: *mut rt::c_void) {
        if !(p as *mut FuzzExtMulPairwiseTree).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_GenericKind(p: *mut rt::c_void) {
        if !(p as *mut GenericKind).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_Nullability(p: *mut rt::c_void) {
        if !(p as *mut Nullability).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_ValueType(p: *mut rt::c_void) {
        if !(p as *mut ValueType).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_WasmOpcode(p: *mut rt::c_void) {
        if !(p as *mut WasmOpcode).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_ArrayType(p: *mut rt::c_void) {
        if !(p as *mut ArrayType).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_FieldType(p: *mut rt::c_void) {
        if !(p as *mut FieldType).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_FunctionType(p: *mut rt::c_void) {
        if !(p as *mut FunctionType).is_null() {
            FunctionType::dtor(p as *mut FunctionType);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_Module(p: *mut rt::c_void) {
        if !(p as *mut Module).is_null() {
            Module::dtor(p as *mut Module);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_NumType(p: *mut rt::c_void) {
        if !(p as *mut NumType).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_RecursionGroup(p: *mut rt::c_void) {
        if !(p as *mut RecursionGroup).is_null() {
            RecursionGroup::dtor(p as *mut RecursionGroup);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_RefType(p: *mut rt::c_void) {
        if !(p as *mut RefType).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_StructType(p: *mut rt::c_void) {
        if !(p as *mut StructType).is_null() {
            StructType::dtor(p as *mut StructType);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_SubType(p: *mut rt::c_void) {
        if !(p as *mut SubType).is_null() {
            SubType::dtor(p as *mut SubType);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn DestroyImpl_ValType(p: *mut rt::c_void) {
        if !(p as *mut ValType).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn CopyImpl_bool(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(rt::operator_new(size_of::<bool>()) as *mut bool, *(p as *mut bool)) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_i8(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(rt::operator_new(size_of::<i8>()) as *mut i8, *(p as *mut i8)) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_f64(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(rt::operator_new(size_of::<f64>()) as *mut f64, *(p as *mut f64)) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_CopyableAny(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<CopyableAny>()) as *mut CopyableAny,
            CopyableAny::internal_new_CopyableAny_ref_11b81(p as *const CopyableAny),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_ElementOfImplCorpusType(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<ElementOfImplCorpusType>()) as *mut ElementOfImplCorpusType,
            *(p as *mut ElementOfImplCorpusType),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_ASTNode(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_1 = rt::operator_new(size_of::<ASTNode>()) as *mut ASTNode;
        ASTNode::grammar_ctor_ASTNode_ref_b2e0b(p_1, p as *const ASTNode);
        p_1 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_i32(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(rt::operator_new(size_of::<i32>()) as *mut i32, *(p as *mut i32)) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_array_i32_4(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<__Cr_array_b7f31<i32, 4>>()) as *mut __Cr_array_b7f31<i32, 4>,
            *(p as *mut __Cr_array_b7f31<i32, 4>),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_array_u8_16(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<__Cr_array_b7f31<u8, 16>>()) as *mut __Cr_array_b7f31<u8, 16>,
            *(p as *mut __Cr_array_b7f31<u8, 16>),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_list_CopyableAny(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_1 = rt::operator_new(size_of::<list_CopyableAny>()) as *mut list_CopyableAny;
        list_CopyableAny::ctor_list_CopyableAny_ref(p_1, p as *const list_CopyableAny);
        p_1 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_list_ElementOfImplCorpusType(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_1 = rt::operator_new(size_of::<list_ElementOfImplCorpusType>()) as *mut list_ElementOfImplCorpusType;
        list_ElementOfImplCorpusType::ctor_list_ElementOfImplCorpusType_ref(
            p_1,
            p as *const list_ElementOfImplCorpusType,
        );
        p_1 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_list_i32(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_1 = rt::operator_new(size_of::<list_i32>()) as *mut list_i32;
        list_i32::ctor_list_i32_ref(p_1, p as *const list_i32);
        p_1 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_list_tuple_i8(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_1 = rt::operator_new(size_of::<list_tuple_i8>()) as *mut list_tuple_i8;
        list_tuple_i8::__Cr_ctor_T_f7d39(p_1, p as *const list_tuple_i8);
        p_1 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_61ea(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_1 = rt::operator_new(size_of::<list_db77>()) as *mut list_db77;
        list_db77::__Cr_ctor_T_c76db(p_1, p as *const list_db77);
        p_1 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_5806(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_1 = rt::operator_new(size_of::<list_tuple_ElementOfImplCorpusType_u8>())
            as *mut list_tuple_ElementOfImplCorpusType_u8;
        list_tuple_ElementOfImplCorpusType_u8::__Cr_ctor_T_f7d39(
            p_1,
            p as *const list_tuple_ElementOfImplCorpusType_u8,
        );
        p_1 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_67ec(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_1 = rt::operator_new(size_of::<list_6dd3>()) as *mut list_6dd3;
        list_6dd3::ctor_list_6dd3_ref(p_1, p as *const list_6dd3);
        p_1 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_list_tuple_string_CopyableAny(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_1 = rt::operator_new(size_of::<list_tuple_string_CopyableAny>()) as *mut list_tuple_string_CopyableAny;
        list_tuple_string_CopyableAny::ctor_list_tuple_string_CopyableAny_ref(
            p_1,
            p as *const list_tuple_string_CopyableAny,
        );
        p_1 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_6258(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_1 = rt::operator_new(size_of::<list_ff33>()) as *mut list_ff33;
        list_ff33::__Cr_ctor_T_f7d39(p_1, p as *const list_ff33);
        p_1 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_4a3d(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_1 = rt::operator_new(size_of::<list_98dd>()) as *mut list_98dd;
        list_98dd::__Cr_ctor_T_c76db(p_1, p as *const list_98dd);
        p_1 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_1126(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_1 = rt::operator_new(size_of::<list_c7b7>()) as *mut list_c7b7;
        list_c7b7::ctor_list_c7b7_ref(p_1, p as *const list_c7b7);
        p_1 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_3e02(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_1 = rt::operator_new(size_of::<list_c801>()) as *mut list_c801;
        list_c801::__Cr_ctor_T_c76db(p_1, p as *const list_c801);
        p_1 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_aa83(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_1 = rt::operator_new(size_of::<list_tuple_u8_ElementOfImplCorpusType>())
            as *mut list_tuple_u8_ElementOfImplCorpusType;
        list_tuple_u8_ElementOfImplCorpusType::__Cr_ctor_T_f7d39(
            p_1,
            p as *const list_tuple_u8_ElementOfImplCorpusType,
        );
        p_1 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_fa97(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_1 = rt::operator_new(size_of::<list_24c3>()) as *mut list_24c3;
        list_24c3::__Cr_ctor_list_24c3_ref_889f8(p_1, p as *const list_24c3);
        p_1 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_string(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_1 = rt::operator_new(size_of::<string>()) as *mut string;
        string::__Cr_ctor_string_ref_366d5(p_1, p as *const string);
        p_1 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_tuple_bool(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<__Cr_tuple_39ed7<bool>>()) as *mut __Cr_tuple_39ed7<bool>,
            *(p as *mut __Cr_tuple_39ed7<bool>),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_tuple_i8(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<__Cr_tuple_39ed7<i8>>()) as *mut __Cr_tuple_39ed7<i8>,
            *(p as *mut __Cr_tuple_39ed7<i8>),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_tuple_f64(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<__Cr_tuple_39ed7<f64>>()) as *mut __Cr_tuple_39ed7<f64>,
            *(p as *mut __Cr_tuple_39ed7<f64>),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_b987(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<tuple_CopyableAny_7dda>()) as *mut tuple_CopyableAny_7dda,
            tuple_CopyableAny_7dda::__Cr_new_tuple_CopyableAny_7dda_ref_f57c7(p as *const tuple_CopyableAny_7dda),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_5500(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<tuple_CopyableAny_aefe>()) as *mut tuple_CopyableAny_aefe,
            tuple_CopyableAny_aefe::__Cr_new_tuple_CopyableAny_aefe_ref_00fcb(p as *const tuple_CopyableAny_aefe),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_tuple_CopyableAny_CopyableAny(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(rt::operator_new(size_of::<__Cr_tuple_273e7<CopyableAny, CopyableAny, __tuple_impl_d752>>()) as *mut __Cr_tuple_273e7<CopyableAny, CopyableAny, __tuple_impl_d752>, __Cr_tuple_273e7::<CopyableAny, CopyableAny, __tuple_impl_d752>::__Cr_new_tuple_CopyableAny_CopyableAny_ref_02ceb(p as *const __Cr_tuple_273e7<CopyableAny, CopyableAny, __tuple_impl_d752>)) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_tuple_CopyableAny(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<__Cr_tuple_39ed7<CopyableAny>>()) as *mut __Cr_tuple_39ed7<CopyableAny>,
            __Cr_tuple_39ed7::<CopyableAny>::__Cr_new_tuple_CopyableAny_ref_f755c(
                p as *const __Cr_tuple_39ed7<CopyableAny>,
            ),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_18d3(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<tuple_b38f>()) as *mut tuple_b38f,
            tuple_b38f::__Cr_new_tuple_b38f_ref_f6742(p as *const tuple_b38f),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_c974(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<tuple_1705>()) as *mut tuple_1705,
            tuple_1705::__Cr_new_tuple_1705_ref_6dc64(p as *const tuple_1705),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_b708(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<tuple_c20e>()) as *mut tuple_c20e,
            tuple_c20e::__Cr_new_tuple_c20e_ref_b4dfc(p as *const tuple_c20e),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_d1f3(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<tuple_5abf>()) as *mut tuple_5abf,
            tuple_5abf::__Cr_new_tuple_5abf_ref_c892a(p as *const tuple_5abf),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_25fa(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_1 = rt::operator_new(size_of::<tuple_8723>()) as *mut tuple_8723;
        tuple_8723::__Cr_ctor_tuple_8723_ref_5f181(p_1, p as *const tuple_8723);
        p_1 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_0d8b(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(rt::operator_new(size_of::<tuple_59c5>()) as *mut tuple_59c5, *(p as *mut tuple_59c5))
            as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_e652(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(rt::operator_new(size_of::<tuple_cefd>()) as *mut tuple_cefd, *(p as *mut tuple_cefd))
            as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_df53(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(rt::operator_new(size_of::<tuple_225c>()) as *mut tuple_225c, *(p as *mut tuple_225c))
            as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_ed83(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<tuple_292b>()) as *mut tuple_292b,
            tuple_292b::__Cr_new_tuple_292b_ref_0da78(p as *const tuple_292b),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_tuple_ElementOfImplCorpusType_u8(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<tuple_ElementOfImplCorpusType_u8>()) as *mut tuple_ElementOfImplCorpusType_u8,
            *(p as *mut tuple_ElementOfImplCorpusType_u8),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_tuple_ElementOfImplCorpusType(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<__Cr_tuple_39ed7<usize>>()) as *mut __Cr_tuple_39ed7<usize>,
            *(p as *mut __Cr_tuple_39ed7<usize>),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_cdd4(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_1 = rt::operator_new(size_of::<tuple_ASTNode_CopyableAny_CopyableAny>())
            as *mut tuple_ASTNode_CopyableAny_CopyableAny;
        tuple_ASTNode_CopyableAny_CopyableAny::__Cr_ctor_tuple_ASTNode_CopyableAny_CopyableAny_ref_113fd(
            p_1,
            p as *const tuple_ASTNode_CopyableAny_CopyableAny,
        );
        p_1 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_tuple_i32_i32_tuple_i32(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<tuple_i32_i32_tuple_i32>()) as *mut tuple_i32_i32_tuple_i32,
            *(p as *mut tuple_i32_i32_tuple_i32),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_tuple_i32_i32_vector_u8_bool(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_1 = rt::operator_new(size_of::<tuple_i32_i32_vector_u8_bool>()) as *mut tuple_i32_i32_vector_u8_bool;
        tuple_i32_i32_vector_u8_bool::ctor_tuple_i32_i32_vector_u8_bool_ref(
            p_1,
            p as *const tuple_i32_i32_vector_u8_bool,
        );
        p_1 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_tuple_i32_i32_vector_u8(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_1 = rt::operator_new(size_of::<tuple_i32_i32_vector_u8>()) as *mut tuple_i32_i32_vector_u8;
        tuple_i32_i32_vector_u8::ctor_tuple_i32_i32_vector_u8_ref(p_1, p as *const tuple_i32_i32_vector_u8);
        p_1 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_tuple_i32(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<__Cr_tuple_39ed7<i32>>()) as *mut __Cr_tuple_39ed7<i32>,
            *(p as *mut __Cr_tuple_39ed7<i32>),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_tuple_array_i32_4(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<tuple_array_i32_4>()) as *mut tuple_array_i32_4,
            *(p as *mut tuple_array_i32_4),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_tuple_list_CopyableAny(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_1 = rt::operator_new(size_of::<__Cr_tuple_39ed7<list_CopyableAny>>())
            as *mut __Cr_tuple_39ed7<list_CopyableAny>;
        __Cr_tuple_39ed7::<list_CopyableAny>::ctor_tuple_list_CopyableAny_ref(
            p_1,
            p as *const __Cr_tuple_39ed7<list_CopyableAny>,
        );
        p_1 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_tuple_list_i32_list_i32(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_1 = rt::operator_new(size_of::<tuple_list_i32_list_i32>()) as *mut tuple_list_i32_list_i32;
        tuple_list_i32_list_i32::__Cr_ctor_tuple_list_i32_list_i32_ref_f1df1(p_1, p as *const tuple_list_i32_list_i32);
        p_1 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_5b6f(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_1 = rt::operator_new(size_of::<tuple_fff1>()) as *mut tuple_fff1;
        tuple_fff1::__Cr_ctor_tuple_fff1_ref_617e5(p_1, p as *const tuple_fff1);
        p_1 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_ab23(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_1 = rt::operator_new(size_of::<__Cr_tuple_39ed7<list_tuple_string_CopyableAny>>())
            as *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>;
        __Cr_tuple_39ed7::<list_tuple_string_CopyableAny>::ctor_tuple_list_tuple_string_CopyableAny_ref(
            p_1,
            p as *const __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
        );
        p_1 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_0e4e(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_1 = rt::operator_new(size_of::<tuple_4b37>()) as *mut tuple_4b37;
        tuple_4b37::__Cr_ctor_tuple_4b37_ref_5ff42(p_1, p as *const tuple_4b37);
        p_1 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_2d17(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_1 = rt::operator_new(size_of::<tuple_7018>()) as *mut tuple_7018;
        tuple_7018::__Cr_ctor_tuple_7018_ref_376aa(p_1, p as *const tuple_7018);
        p_1 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_9382(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_1 = rt::operator_new(size_of::<__Cr_tuple_39ed7<list_c801>>()) as *mut __Cr_tuple_39ed7<list_c801>;
        __Cr_tuple_39ed7::<list_c801>::ctor_tuple_a178_ref(p_1, p as *const __Cr_tuple_39ed7<list_c801>);
        p_1 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_60a1(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_1 = rt::operator_new(size_of::<tuple_5bd2>()) as *mut tuple_5bd2;
        tuple_5bd2::__Cr_ctor_tuple_5bd2_ref_8f14c(p_1, p as *const tuple_5bd2);
        p_1 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_dbaa(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_1 = rt::operator_new(size_of::<__Cr_tuple_39ed7<list_24c3>>()) as *mut __Cr_tuple_39ed7<list_24c3>;
        __Cr_tuple_39ed7::<list_24c3>::__Cr_ctor_tuple_44cc_ref_05ed5(p_1, p as *const __Cr_tuple_39ed7<list_24c3>);
        p_1 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_tuple_string_CopyableAny(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_1 = rt::operator_new(size_of::<tuple_string_CopyableAny>()) as *mut tuple_string_CopyableAny;
        tuple_string_CopyableAny::__Cr_ctor_tuple_string_CopyableAny_ref_71026(
            p_1,
            p as *const tuple_string_CopyableAny,
        );
        p_1 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_tuple_string_string(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_1 = rt::operator_new(size_of::<tuple_string_string>()) as *mut tuple_string_string;
        tuple_string_string::__Cr_ctor_tuple_string_string_ref_f5f54(p_1, p as *const tuple_string_string);
        p_1 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_tuple_string(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_1 = rt::operator_new(size_of::<__Cr_tuple_39ed7<string>>()) as *mut __Cr_tuple_39ed7<string>;
        __Cr_tuple_39ed7::<string>::__Cr_ctor_tuple_string_ref_07300(p_1, p as *const __Cr_tuple_39ed7<string>);
        p_1 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_fc66(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<tuple_8356>()) as *mut tuple_8356,
            tuple_8356::__Cr_new_tuple_8356_ref_601f6(p as *const tuple_8356),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_tuple_tuple_CopyableAny(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<__Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>>())
                as *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
            __Cr_tuple_39ed7::<__Cr_tuple_39ed7<CopyableAny>>::__Cr_new_tuple_tuple_CopyableAny_ref_3e027(
                p as *const __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
            ),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_5935(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<__Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>>())
                as *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>,
            *(p as *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_ca9b(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_1 = rt::operator_new(size_of::<__Cr_tuple_39ed7<tuple_fff1>>()) as *mut __Cr_tuple_39ed7<tuple_fff1>;
        __Cr_tuple_39ed7::<tuple_fff1>::__Cr_ctor_tuple_59d1_ref_3f4db(p_1, p as *const __Cr_tuple_39ed7<tuple_fff1>);
        p_1 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_a406(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<__Cr_tuple_39ed7<tuple_f893>>()) as *mut __Cr_tuple_39ed7<tuple_f893>,
            *(p as *mut __Cr_tuple_39ed7<tuple_f893>),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_ed84(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>>())
                as *mut __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>,
            *(p as *mut __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_2452(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(rt::operator_new(size_of::<tuple_7caf>()) as *mut tuple_7caf, *(p as *mut tuple_7caf))
            as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_df22(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<__Cr_tuple_39ed7<variant_09ab>>()) as *mut __Cr_tuple_39ed7<variant_09ab>,
            *(p as *mut __Cr_tuple_39ed7<variant_09ab>),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_a464(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_1 = rt::operator_new(size_of::<tuple_d73d>()) as *mut tuple_d73d;
        tuple_d73d::__Cr_ctor_tuple_d73d_ref_8c89c(p_1, p as *const tuple_d73d);
        p_1 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_eff8(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(rt::operator_new(size_of::<tuple_f893>()) as *mut tuple_f893, *(p as *mut tuple_f893))
            as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_tuple_variant_Flag_Flag(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<__Cr_tuple_39ed7<variant_ExitCodeT_SignalT>>())
                as *mut __Cr_tuple_39ed7<variant_ExitCodeT_SignalT>,
            *(p as *mut __Cr_tuple_39ed7<variant_ExitCodeT_SignalT>),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_tuple_vector_i32_i32(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_1 = rt::operator_new(size_of::<tuple_vector_i32_i32>()) as *mut tuple_vector_i32_i32;
        tuple_vector_i32_i32::ctor_tuple_vector_i32_i32_ref(p_1, p as *const tuple_vector_i32_i32);
        p_1 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_tuple_u8_ElementOfImplCorpusType(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<__Cr_tuple_273e7<u8, ElementOfImplCorpusType, __tuple_impl_2842>>())
                as *mut __Cr_tuple_273e7<u8, ElementOfImplCorpusType, __tuple_impl_2842>,
            *(p as *mut __Cr_tuple_273e7<u8, ElementOfImplCorpusType, __tuple_impl_2842>),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_tuple_u32(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<__Cr_tuple_39ed7<u32>>()) as *mut __Cr_tuple_39ed7<u32>,
            *(p as *mut __Cr_tuple_39ed7<u32>),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_afcd(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<variant_i8_ElementOfImplCorpusType>())
                as *mut variant_i8_ElementOfImplCorpusType,
            *(p as *mut variant_i8_ElementOfImplCorpusType),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_aa28(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_1 = rt::operator_new(size_of::<variant_CopyableAny_dc04>()) as *mut variant_CopyableAny_dc04;
        variant_CopyableAny_dc04::__Cr_ctor_variant_CopyableAny_dc04_ref_1c58e(
            p_1,
            p as *const variant_CopyableAny_dc04,
        );
        p_1 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_0e50(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_1 = rt::operator_new(size_of::<variant_CopyableAny_f486>()) as *mut variant_CopyableAny_f486;
        variant_CopyableAny_f486::__Cr_ctor_variant_CopyableAny_f486_ref_ec8df(
            p_1,
            p as *const variant_CopyableAny_f486,
        );
        p_1 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_cccc(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(rt::operator_new(size_of::<variant_ede0>()) as *mut variant_ede0, *(p as *mut variant_ede0))
            as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_c111(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<
                __Cr_variant_38731<ElementOfImplCorpusType, i32, __union_0_0_ElementOfImplCorpusType_i32>,
            >())
                as *mut __Cr_variant_38731<ElementOfImplCorpusType, i32, __union_0_0_ElementOfImplCorpusType_i32>,
            *(p as *mut __Cr_variant_38731<ElementOfImplCorpusType, i32, __union_0_0_ElementOfImplCorpusType_i32>),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_da41(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_1 = rt::operator_new(size_of::<variant_d3fa>()) as *mut variant_d3fa;
        variant_d3fa::__Cr_ctor_variant_d3fa_ref_ed424(p_1, p as *const variant_d3fa);
        p_1 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_4e63(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_1 = rt::operator_new(size_of::<variant_e1d0>()) as *mut variant_e1d0;
        variant_e1d0::__Cr_ctor_variant_e1d0_ref_36fee(p_1, p as *const variant_e1d0);
        p_1 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_6f05(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<variant_ElementOfImplCorpusType_u32>())
                as *mut variant_ElementOfImplCorpusType_u32,
            *(p as *mut variant_ElementOfImplCorpusType_u32),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_ba85(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(rt::operator_new(size_of::<variant_09ab>()) as *mut variant_09ab, *(p as *mut variant_09ab))
            as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_22fa(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_1 = rt::operator_new(size_of::<variant_00fe>()) as *mut variant_00fe;
        variant_00fe::__Cr_ctor_variant_00fe_ref_b09a4(p_1, p as *const variant_00fe);
        p_1 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_5523(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_1 = rt::operator_new(size_of::<variant_37e9>()) as *mut variant_37e9;
        variant_37e9::__Cr_ctor_variant_37e9_ref_5773c(p_1, p as *const variant_37e9);
        p_1 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_6475(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(rt::operator_new(size_of::<variant_1f78>()) as *mut variant_1f78, *(p as *mut variant_1f78))
            as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_variant_Flag_Flag(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<variant_ExitCodeT_SignalT>()) as *mut variant_ExitCodeT_SignalT,
            *(p as *mut variant_ExitCodeT_SignalT),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_vector_Edge(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_1 = rt::operator_new(size_of::<__Cr_vector_Edge_d92ad>()) as *mut __Cr_vector_Edge_d92ad;
        __Cr_vector_Edge_d92ad::__Cr_ctor_T_b7b0f(p_1, p as *const __Cr_vector_Edge_d92ad);
        p_1 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_vector_i32(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_1 = rt::operator_new(size_of::<vector_i32>()) as *mut vector_i32;
        vector_i32::__Cr_ctor_T_b7b0f(p_1, p as *const vector_i32);
        p_1 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_vector_u8(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_1 = rt::operator_new(size_of::<vector_JsType>()) as *mut vector_JsType;
        vector_JsType::__Cr_ctor_T_b7b0f(p_1, p as *const vector_JsType);
        p_1 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_vector_u16(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_1 = rt::operator_new(size_of::<vector_u16>()) as *mut vector_u16;
        vector_u16::__Cr_ctor_T_b7b0f(p_1, p as *const vector_u16);
        p_1 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_u8(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(rt::operator_new(size_of::<u8>()) as *mut u8, *(p as *mut u8)) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_u32(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(rt::operator_new(size_of::<u32>()) as *mut u32, *(p as *mut u32)) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_u16(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(rt::operator_new(size_of::<u16>()) as *mut u16, *(p as *mut u16)) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn CopyImpl_Flag(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(rt::operator_new(size_of::<Flag>()) as *mut Flag, *(p as *mut Flag)) as *mut rt::c_void
    }
}

/// These classes are similar to `std::any` but we implement our own because:
///  - We need a move only implementation of it for certain cases (MoveOnlyAny),
///    and `std::any` requires copyability.
///  - The implicit conversions of `std::any` are dangerous and easy to use
///    wrong. The conversions here are explicit and require an
///    `std::in_place_type<T>` tag.
///  - `std::any` causes compile time issues when mixed with other generic
///    types like std::pair/std::tuple/etc, because of their aggressive SFINAE
///    checks.
///
///  To access the object you use Has<T>()/GetAs<T>() instead of any_cast.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOnlyAny {
    pub base: AnyBase,
}

impl rt::Destroy for MoveOnlyAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut MoveOnlyAny) { MoveOnlyAny::dtor(this) }
}

impl MoveOnlyAny {
    #[inline]
    pub unsafe fn new_Value_Value(p1: in_place_type_t<Value>, args: *mut Value) -> Self {
        Self {
            base: AnyBase::new_Value(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p_1 = rt::operator_new(size_of::<Value>()) as *mut Value;
                    Json_ctor_Value_ref_6eaf1(p_1, args);
                    p_1
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_bool_bool(p1: in_place_type_t<bool>, args: bool) -> Self {
        Self {
            base: AnyBase::new_bool_false_type(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<bool>()) as *mut bool, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_i8_i8(p1: in_place_type_t<i8>, args: i8) -> Self {
        Self {
            base: AnyBase::new_i8_false_type(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<i8>()) as *mut i8, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_f64_f64(p1: in_place_type_t<f64>, args: f64) -> Self {
        Self {
            base: AnyBase::new_f64_false_type(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<f64>()) as *mut f64, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_Domain_Value_Domain_Value_ref(
        p1: in_place_type_t<Domain<Value>>,
        args: *const Domain<Value>,
    ) -> Self {
        Self {
            base: AnyBase::new_Domain_Value(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p_1 = rt::operator_new(size_of::<Domain<Value>>()) as *mut Domain<Value>;
                    Domain::<Value>::ctor::<
                        unsafe fn(*mut Value, *mut TypedDomainConcept<Value>, BitGenRef),
                        unsafe fn(*mut Value, *const TypedDomainConcept<Value>, *const CopyableAny),
                    >(p_1, args);
                    p_1
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_i32_i32(p1: in_place_type_t<i32>, args: i32) -> Self {
        Self {
            base: AnyBase::new_i32_false_type(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<i32>()) as *mut i32, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_array_i32_4_array_i32_4(p1: in_place_type_t_array_i32_4, args: __Cr_array_b7f31<i32, 4>) -> Self {
        Self {
            base: AnyBase::new_array_i32_4_false_type(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<__Cr_array_b7f31<i32, 4>>()) as *mut __Cr_array_b7f31<i32, 4>,
                    args,
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_array_u8_16_array_u8_16(p1: in_place_type_t_array_u8_16, args: __Cr_array_b7f31<u8, 16>) -> Self {
        Self {
            base: AnyBase::new_array_u8_16_false_type(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<__Cr_array_b7f31<u8, 16>>()) as *mut __Cr_array_b7f31<u8, 16>,
                    args,
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_array_Simd128_2_array_Simd128_2(
        p1: in_place_type_t_array_Simd128_2,
        args: *mut __Cr_array_b7f31<Simd128, 2>,
    ) -> Self {
        Self {
            base: AnyBase::new_array_Simd128_2(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<__Cr_array_b7f31<Simd128, 2>>()) as *mut __Cr_array_b7f31<Simd128, 2>,
                    *args,
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_array_Simd128_3_array_Simd128_3(
        p1: in_place_type_t_array_Simd128_3,
        args: *mut __Cr_array_b7f31<Simd128, 3>,
    ) -> Self {
        Self {
            base: AnyBase::new_array_Simd128_3(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<__Cr_array_b7f31<Simd128, 3>>()) as *mut __Cr_array_b7f31<Simd128, 3>,
                    *args,
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_array_Simd128_4_array_Simd128_4(
        p1: in_place_type_t_array_Simd128_4,
        args: *mut __Cr_array_b7f31<Simd128, 4>,
    ) -> Self {
        Self {
            base: AnyBase::new_array_Simd128_4(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<__Cr_array_b7f31<Simd128, 4>>()) as *mut __Cr_array_b7f31<Simd128, 4>,
                    *args,
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_map_string_Value_a7d2(
        p1: in_place_type_t<map_string_Value>,
        args: *mut map_string_Value,
    ) -> Self {
        Self {
            base: AnyBase::new_map_string_Value(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p_1 = rt::operator_new(size_of::<map_string_Value>()) as *mut map_string_Value;
                    map_string_Value::ctor_T(p_1, args);
                    p_1
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_ac6f(p1: in_place_type_t_pair_string_Value, args: *mut pair<string, Value>) -> Self {
        Self {
            base: AnyBase::new_pair_string_Value(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p_1 = rt::operator_new(size_of::<pair<string, Value>>()) as *mut pair<string, Value>;
                    pair::<string, Value>::ctor_pair_string_Value_ref(p_1, args);
                    p_1
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_set_i32_set_i32(p1: in_place_type_t<set_i32>, args: *mut set_i32) -> Self {
        Self {
            base: AnyBase::new_set_i32(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p_1 = rt::operator_new(size_of::<set_i32>()) as *mut set_i32;
                    set_i32::ctor_T(p_1, args);
                    p_1
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_string_string(p1: in_place_type_t<string>, args: *mut string) -> Self {
        Self {
            base: AnyBase::new_string_false_type(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p_1 = rt::operator_new(size_of::<string>()) as *mut string;
                    string::__Cr_ctor_string_ref_c350e(p_1, args);
                    p_1
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_c7eb(
        p1: in_place_type_t<tuple_i32_i32_vector_u8_bool>,
        args: *mut tuple_i32_i32_vector_u8_bool,
    ) -> Self {
        Self {
            base: AnyBase::new_tuple_i32_i32_vector_u8_bool_false_type(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<tuple_i32_i32_vector_u8_bool>()) as *mut tuple_i32_i32_vector_u8_bool,
                    tuple_i32_i32_vector_u8_bool::new_tuple_i32_i32_vector_u8_bool_ref(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_5832(p1: in_place_type_t<tuple_i32_i32_vector_u8>, args: *mut tuple_i32_i32_vector_u8) -> Self {
        Self {
            base: AnyBase::new_tuple_i32_i32_vector_u8_false_type(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<tuple_i32_i32_vector_u8>()) as *mut tuple_i32_i32_vector_u8,
                    tuple_i32_i32_vector_u8::new_tuple_i32_i32_vector_u8_ref(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_tuple_i32_tuple_i32(
        p1: in_place_type_t<__Cr_tuple_39ed7<i32>>,
        args: __Cr_tuple_39ed7<i32>,
    ) -> Self {
        Self {
            base: AnyBase::new_tuple_i32_false_type(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<__Cr_tuple_39ed7<i32>>()) as *mut __Cr_tuple_39ed7<i32>, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_3b84(
        p1: in_place_type_t<tuple_array_Simd128_4_a123>,
        args: *mut tuple_array_Simd128_4_a123,
    ) -> Self {
        Self {
            base: AnyBase::new_71c2(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<tuple_array_Simd128_4_a123>()) as *mut tuple_array_Simd128_4_a123,
                    *args,
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_31b0(p1: in_place_type_t<tuple_set_i32_set_i32>, args: *mut tuple_set_i32_set_i32) -> Self {
        Self {
            base: AnyBase::new_tuple_set_i32_set_i32(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p_1 = rt::operator_new(size_of::<tuple_set_i32_set_i32>()) as *mut tuple_set_i32_set_i32;
                    tuple_set_i32_set_i32::ctor_tuple_set_i32_set_i32_ref(p_1, args);
                    p_1
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_d02d(p1: in_place_type_t<tuple_string_string>, args: *mut tuple_string_string) -> Self {
        Self {
            base: AnyBase::new_tuple_string_string_false_type(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p_1 = rt::operator_new(size_of::<tuple_string_string>()) as *mut tuple_string_string;
                    tuple_string_string::__Cr_ctor_tuple_string_string_ref_a0b05(p_1, args);
                    p_1
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_b460(
        p1: in_place_type_t<tuple_string_Flags_vector_u8>,
        args: *mut tuple_string_Flags_vector_u8,
    ) -> Self {
        Self {
            base: AnyBase::new_tuple_string_Flags_vector_u8(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p_1 = rt::operator_new(size_of::<tuple_string_Flags_vector_u8>())
                        as *mut tuple_string_Flags_vector_u8;
                    tuple_string_Flags_vector_u8::ctor_tuple_string_Flags_vector_u8_ref(p_1, args);
                    p_1
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_f03b(
        p1: in_place_type_t<tuple_string_Flags_vector_u16>,
        args: *mut tuple_string_Flags_vector_u16,
    ) -> Self {
        Self {
            base: AnyBase::new_tuple_string_Flags_vector_u16(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p_1 = rt::operator_new(size_of::<tuple_string_Flags_vector_u16>())
                        as *mut tuple_string_Flags_vector_u16;
                    tuple_string_Flags_vector_u16::ctor_tuple_string_Flags_vector_u16_ref(p_1, args);
                    p_1
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_tuple_string_tuple_string(
        p1: in_place_type_t<__Cr_tuple_39ed7<string>>,
        args: *mut __Cr_tuple_39ed7<string>,
    ) -> Self {
        Self {
            base: AnyBase::new_tuple_string_false_type(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p_1 = rt::operator_new(size_of::<__Cr_tuple_39ed7<string>>()) as *mut __Cr_tuple_39ed7<string>;
                    __Cr_tuple_39ed7::<string>::__Cr_ctor_tuple_string_ref_0aaaf(p_1, args);
                    p_1
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_01ff(p1: in_place_type_t<tuple_vector_i32_i32>, args: *mut tuple_vector_i32_i32) -> Self {
        Self {
            base: AnyBase::new_tuple_vector_i32_i32_false_type(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<tuple_vector_i32_i32>()) as *mut tuple_vector_i32_i32,
                    tuple_vector_i32_i32::new_tuple_vector_i32_i32_ref(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_1511(
        p1: in_place_type_t<__Cr_tuple_39ed7<vector_Module>>,
        args: *mut __Cr_tuple_39ed7<vector_Module>,
    ) -> Self {
        Self {
            base: AnyBase::new_tuple_vector_Module(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<__Cr_tuple_39ed7<vector_Module>>())
                        as *mut __Cr_tuple_39ed7<vector_Module>,
                    __Cr_tuple_39ed7::<vector_Module>::new_tuple_vector_Module_ref(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_46aa(
        p1: in_place_type_t<__Cr_tuple_39ed7<ModuleGraphSpec>>,
        args: *mut __Cr_tuple_39ed7<ModuleGraphSpec>,
    ) -> Self {
        Self {
            base: AnyBase::new_tuple_ModuleGraphSpec(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<__Cr_tuple_39ed7<ModuleGraphSpec>>())
                        as *mut __Cr_tuple_39ed7<ModuleGraphSpec>,
                    __Cr_tuple_39ed7::<ModuleGraphSpec>::new_tuple_ModuleGraphSpec_ref(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_dbf4(p1: in_place_type_t<tuple_WasmOpcode_7741>, args: *mut tuple_WasmOpcode_7741) -> Self {
        Self {
            base: AnyBase::new_8155(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<tuple_WasmOpcode_7741>()) as *mut tuple_WasmOpcode_7741, *args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_6547(
        p1: in_place_type_t<tuple_WasmOpcode_Float32_Float32>,
        args: tuple_WasmOpcode_Float32_Float32,
    ) -> Self {
        Self {
            base: AnyBase::new_tuple_WasmOpcode_Float32_Float32(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<tuple_WasmOpcode_Float32_Float32>())
                        as *mut tuple_WasmOpcode_Float32_Float32,
                    args,
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_89aa(p1: in_place_type_t<tuple_WasmOpcode_Float32>, args: tuple_WasmOpcode_Float32) -> Self {
        Self {
            base: AnyBase::new_tuple_WasmOpcode_Float32(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<tuple_WasmOpcode_Float32>()) as *mut tuple_WasmOpcode_Float32,
                    args,
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_6a6c(p1: in_place_type_t<tuple_WasmOpcode_ca5a>, args: *mut tuple_WasmOpcode_ca5a) -> Self {
        Self {
            base: AnyBase::new_b191(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<tuple_WasmOpcode_ca5a>()) as *mut tuple_WasmOpcode_ca5a,
                    tuple_WasmOpcode_ca5a::new_tuple_WasmOpcode_ca5a_ref(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_63d5(p1: in_place_type_t<tuple_WasmOpcode_913c>, args: *mut tuple_WasmOpcode_913c) -> Self {
        Self {
            base: AnyBase::new_2949(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<tuple_WasmOpcode_913c>()) as *mut tuple_WasmOpcode_913c, *args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_f253(p1: in_place_type_t<tuple_WasmOpcode_25df>, args: *mut tuple_WasmOpcode_25df) -> Self {
        Self {
            base: AnyBase::new_78ed(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<tuple_WasmOpcode_25df>()) as *mut tuple_WasmOpcode_25df, *args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_374d(p1: in_place_type_t<variant_GenericKind_u32>, args: variant_GenericKind_u32) -> Self {
        Self {
            base: AnyBase::new_variant_GenericKind_u32(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<variant_GenericKind_u32>()) as *mut variant_GenericKind_u32,
                    args,
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_4d6a(
        p1: in_place_type_t<variant_FunctionType_a37b>,
        args: *mut variant_FunctionType_a37b,
    ) -> Self {
        Self {
            base: AnyBase::new_e0ad(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p_1 =
                        rt::operator_new(size_of::<variant_FunctionType_a37b>()) as *mut variant_FunctionType_a37b;
                    variant_FunctionType_a37b::__Cr_ctor_variant_FunctionType_a37b_ref_efe21(p_1, args);
                    p_1
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_e2bd(p1: in_place_type_t<variant_NumType_RefType>, args: *mut variant_NumType_RefType) -> Self {
        Self {
            base: AnyBase::new_variant_NumType_RefType(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<variant_NumType_RefType>()) as *mut variant_NumType_RefType,
                    *args,
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_vector_Value_vector_Value(
        p1: in_place_type_t<__Cr_vector_Value_e452e>,
        args: *mut __Cr_vector_Value_e452e,
    ) -> Self {
        Self {
            base: AnyBase::new_vector_Value(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<__Cr_vector_Value_e452e>()) as *mut __Cr_vector_Value_e452e,
                    __Cr_vector_Value_e452e::__Cr_new_T_8c437(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_vector_i32_vector_i32(p1: in_place_type_t<vector_i32>, args: *mut vector_i32) -> Self {
        Self {
            base: AnyBase::new_vector_i32_false_type(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<vector_i32>()) as *mut vector_i32,
                    vector_i32::__Cr_new_T_8c437(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_vector_u8_vector_u8(p1: in_place_type_t<vector_JsType>, args: *mut vector_JsType) -> Self {
        Self {
            base: AnyBase::new_vector_u8_false_type(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<vector_JsType>()) as *mut vector_JsType,
                    vector_JsType::__Cr_new_T_8c437(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_vector_u16_vector_u16(p1: in_place_type_t<vector_u16>, args: *mut vector_u16) -> Self {
        Self {
            base: AnyBase::new_vector_u16_false_type(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<vector_u16>()) as *mut vector_u16,
                    vector_u16::__Cr_new_T_8c437(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_42ed(p1: in_place_type_t<vector_DriverActionSpec>, args: *mut vector_DriverActionSpec) -> Self {
        Self {
            base: AnyBase::new_vector_DriverActionSpec(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<vector_DriverActionSpec>()) as *mut vector_DriverActionSpec,
                    vector_DriverActionSpec::__Cr_new_T_8c437(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_vector_EdgeSpec_vector_EdgeSpec(
        p1: in_place_type_t<vector_EdgeSpec>,
        args: *mut vector_EdgeSpec,
    ) -> Self {
        Self {
            base: AnyBase::new_vector_EdgeSpec(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<vector_EdgeSpec>()) as *mut vector_EdgeSpec,
                    vector_EdgeSpec::__Cr_new_T_8c437(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_3538(p1: in_place_type_t<vector_SourceModuleSpec>, args: *mut vector_SourceModuleSpec) -> Self {
        Self {
            base: AnyBase::new_vector_SourceModuleSpec(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<vector_SourceModuleSpec>()) as *mut vector_SourceModuleSpec,
                    vector_SourceModuleSpec::__Cr_new_T_8c437(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_vector_StmtSpec_vector_StmtSpec(
        p1: in_place_type_t<vector_StmtSpec>,
        args: *mut vector_StmtSpec,
    ) -> Self {
        Self {
            base: AnyBase::new_vector_StmtSpec(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<vector_StmtSpec>()) as *mut vector_StmtSpec,
                    vector_StmtSpec::__Cr_new_T_8c437(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_b52c(p1: in_place_type_t<vector_JsType>, args: *mut vector_JsType) -> Self {
        Self {
            base: AnyBase::new_vector_SyntheticModuleKind(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<vector_JsType>()) as *mut vector_JsType,
                    vector_JsType::__Cr_new_T_8c437(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_c3e2(p1: in_place_type_t<vector_FuzzBinopOp>, args: *mut vector_FuzzBinopOp) -> Self {
        Self {
            base: AnyBase::new_vector_FuzzBinopOp(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<vector_FuzzBinopOp>()) as *mut vector_FuzzBinopOp,
                    vector_FuzzBinopOp::__Cr_new_T_8c437(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_vector_FieldType_f499(
        p1: in_place_type_t<vector_FieldType>,
        args: *mut vector_FieldType,
    ) -> Self {
        Self {
            base: AnyBase::new_vector_FieldType(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<vector_FieldType>()) as *mut vector_FieldType,
                    vector_FieldType::__Cr_new_T_8c437(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_vector_Module_vector_Module(
        p1: in_place_type_t<vector_Module>,
        args: *mut vector_Module,
    ) -> Self {
        Self {
            base: AnyBase::new_vector_Module(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<vector_Module>()) as *mut vector_Module,
                    vector_Module::__Cr_new_T_8c437(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_b483(p1: in_place_type_t<vector_RecursionGroup>, args: *mut vector_RecursionGroup) -> Self {
        Self {
            base: AnyBase::new_vector_RecursionGroup(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<vector_RecursionGroup>()) as *mut vector_RecursionGroup,
                    vector_RecursionGroup::__Cr_new_T_8c437(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_vector_SubType_vector_SubType(
        p1: in_place_type_t<vector_SubType>,
        args: *mut vector_SubType,
    ) -> Self {
        Self {
            base: AnyBase::new_vector_SubType(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<vector_SubType>()) as *mut vector_SubType,
                    vector_SubType::__Cr_new_T_8c437(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_vector_ValType_vector_ValType(
        p1: in_place_type_t<vector_ValType>,
        args: *mut vector_ValType,
    ) -> Self {
        Self {
            base: AnyBase::new_vector_ValType(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<vector_ValType>()) as *mut vector_ValType,
                    vector_ValType::__Cr_new_T_8c437(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_u8_u8(p1: in_place_type_t<u8>, args: u8) -> Self {
        Self {
            base: AnyBase::new_u8_false_type(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<u8>()) as *mut u8, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_u32_u32(p1: in_place_type_t<u32>, args: u32) -> Self {
        Self {
            base: AnyBase::new_u32_false_type(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<u32>()) as *mut u32, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_u16_u16(p1: in_place_type_t<u16>, args: u16) -> Self {
        Self {
            base: AnyBase::new_u16_false_type(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<u16>()) as *mut u16, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_b411(p1: in_place_type_t<u8>, args: DefaultExportKind) -> Self {
        Self {
            base: AnyBase::new_DefaultExportKind(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<DefaultExportKind>()) as *mut DefaultExportKind, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_DriverActionKind_7eba(p1: in_place_type_t<u8>, args: DriverActionKind) -> Self {
        Self {
            base: AnyBase::new_DriverActionKind(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<DriverActionKind>()) as *mut DriverActionKind, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_DriverActionSpec_fe24(p1: in_place_type_t<DriverActionSpec>, args: DriverActionSpec) -> Self {
        Self {
            base: AnyBase::new_DriverActionSpec(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<DriverActionSpec>()) as *mut DriverActionSpec, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_EdgeKind_EdgeKind(p1: in_place_type_t<u8>, args: EdgeKind) -> Self {
        Self {
            base: AnyBase::new_EdgeKind(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<EdgeKind>()) as *mut EdgeKind, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_EdgeSpec_EdgeSpec(p1: in_place_type_t<EdgeSpec>, args: EdgeSpec) -> Self {
        Self {
            base: AnyBase::new_EdgeSpec(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<EdgeSpec>()) as *mut EdgeSpec, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_ModuleGraphSpec_ModuleGraphSpec(
        p1: in_place_type_t<ModuleGraphSpec>,
        args: *mut ModuleGraphSpec,
    ) -> Self {
        Self {
            base: AnyBase::new_ModuleGraphSpec(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<ModuleGraphSpec>()) as *mut ModuleGraphSpec,
                    ModuleGraphSpec::new(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_OpKind_OpKind(p1: in_place_type_t<u8>, args: OpKind) -> Self {
        Self {
            base: AnyBase::new_OpKind(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<OpKind>()) as *mut OpKind, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_SourceModuleSpec_ef0f(
        p1: in_place_type_t<SourceModuleSpec>,
        args: *mut SourceModuleSpec,
    ) -> Self {
        Self {
            base: AnyBase::new_SourceModuleSpec(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<SourceModuleSpec>()) as *mut SourceModuleSpec,
                    SourceModuleSpec::new(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_StmtSpec_StmtSpec(p1: in_place_type_t<StmtSpec>, args: StmtSpec) -> Self {
        Self {
            base: AnyBase::new_StmtSpec(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<StmtSpec>()) as *mut StmtSpec, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_dd48(p1: in_place_type_t<u8>, args: SyntheticModuleKind) -> Self {
        Self {
            base: AnyBase::new_SyntheticModuleKind(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<SyntheticModuleKind>()) as *mut SyntheticModuleKind, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_ThenExportSpec_ThenExportSpec(p1: in_place_type_t<ThenExportSpec>, args: ThenExportSpec) -> Self {
        Self {
            base: AnyBase::new_ThenExportSpec(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<ThenExportSpec>()) as *mut ThenExportSpec, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_ThenSettleKind_ThenSettleKind(p1: in_place_type_t<u8>, args: ThenSettleKind) -> Self {
        Self {
            base: AnyBase::new_ThenSettleKind(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<ThenSettleKind>()) as *mut ThenSettleKind, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_WrapperKind_WrapperKind(p1: in_place_type_t<u8>, args: WrapperKind) -> Self {
        Self {
            base: AnyBase::new_WrapperKind(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<WrapperKind>()) as *mut WrapperKind, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_Flags_Flags(p1: in_place_type_t_Flags, args: Flags<i32, i32>) -> Self {
        Self {
            base: AnyBase::new_Flags(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<Flags<i32, i32>>()) as *mut Flags<i32, i32>, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_SharedFlag_SharedFlag(
        p1: in_place_type_t_SharedFlag,
        args: StrongAlias<SharedFlagTag, bool>,
    ) -> Self {
        Self {
            base: AnyBase::new_SharedFlag(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<StrongAlias<SharedFlagTag, bool>>())
                        as *mut StrongAlias<SharedFlagTag, bool>,
                    args,
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_Float32_Float32(p1: in_place_type_t<Float32>, args: Float32) -> Self {
        Self {
            base: AnyBase::new_Float32(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<Float32>()) as *mut Float32, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_Simd128_Simd128(p1: in_place_type_t<Simd128>, args: Simd128) -> Self {
        Self {
            base: AnyBase::new_Simd128(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<Simd128>()) as *mut Simd128, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_Flag_Flag(p1: in_place_type_t<i32>, args: Flag) -> Self {
        Self {
            base: AnyBase::new_Flag_false_type(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<Flag>()) as *mut Flag, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_FuzzBinopOp_FuzzBinopOp(p1: in_place_type_t<FuzzBinopOp>, args: FuzzBinopOp) -> Self {
        Self {
            base: AnyBase::new_FuzzBinopOp(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<FuzzBinopOp>()) as *mut FuzzBinopOp, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_9637(p1: in_place_type_t<FuzzExtMulPairwiseTree>, args: *mut FuzzExtMulPairwiseTree) -> Self {
        Self {
            base: AnyBase::new_FuzzExtMulPairwiseTree(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<FuzzExtMulPairwiseTree>()) as *mut FuzzExtMulPairwiseTree, *args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_GenericKind_GenericKind(p1: in_place_type_t<u32>, args: GenericKind) -> Self {
        Self {
            base: AnyBase::new_GenericKind(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<GenericKind>()) as *mut GenericKind, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_Nullability_Nullability(p1: in_place_type_t<bool>, args: Nullability) -> Self {
        Self {
            base: AnyBase::new_Nullability(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<Nullability>()) as *mut Nullability, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_ValueType_ValueType(p1: in_place_type_t<ValueType>, args: ValueType) -> Self {
        Self {
            base: AnyBase::new_ValueType(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<ValueType>()) as *mut ValueType, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_WasmOpcode_WasmOpcode(p1: in_place_type_t<u32>, args: WasmOpcode) -> Self {
        Self {
            base: AnyBase::new_WasmOpcode(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<WasmOpcode>()) as *mut WasmOpcode, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_ArrayType_ArrayType(p1: in_place_type_t<ArrayType>, args: *mut ArrayType) -> Self {
        Self {
            base: AnyBase::new_ArrayType(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<ArrayType>()) as *mut ArrayType, *args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_FieldType_FieldType(p1: in_place_type_t<FieldType>, args: *mut FieldType) -> Self {
        Self {
            base: AnyBase::new_FieldType(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<FieldType>()) as *mut FieldType, *args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_FunctionType_FunctionType(p1: in_place_type_t<FunctionType>, args: *mut FunctionType) -> Self {
        Self {
            base: AnyBase::new_FunctionType(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<FunctionType>()) as *mut FunctionType, FunctionType::new(args)),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_Module_Module(p1: in_place_type_t<Module>, args: *mut Module) -> Self {
        Self {
            base: AnyBase::new_Module(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<Module>()) as *mut Module, Module::new(args)),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_NumType_NumType(p1: in_place_type_t<NumType>, args: NumType) -> Self {
        Self {
            base: AnyBase::new_NumType(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<NumType>()) as *mut NumType, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_RecursionGroup_RecursionGroup(
        p1: in_place_type_t<RecursionGroup>,
        args: *mut RecursionGroup,
    ) -> Self {
        Self {
            base: AnyBase::new_RecursionGroup(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<RecursionGroup>()) as *mut RecursionGroup,
                    RecursionGroup::new(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_RefType_RefType(p1: in_place_type_t<RefType>, args: *mut RefType) -> Self {
        Self {
            base: AnyBase::new_RefType(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<RefType>()) as *mut RefType, *args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_StructType_StructType(p1: in_place_type_t<StructType>, args: *mut StructType) -> Self {
        Self {
            base: AnyBase::new_StructType(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<StructType>()) as *mut StructType, StructType::new(args)),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_SubType_SubType(p1: in_place_type_t<SubType>, args: *mut SubType) -> Self {
        Self {
            base: AnyBase::new_SubType(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p_1 = rt::operator_new(size_of::<SubType>()) as *mut SubType;
                    SubType::test_ctor_SubType_ref_499f6(p_1, args);
                    p_1
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_ValType_ValType(p1: in_place_type_t<ValType>, args: *mut ValType) -> Self {
        Self {
            base: AnyBase::new_ValType(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<ValType>()) as *mut ValType, *args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: AnyBase::new() } }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        AnyBase::op_assign(this as *mut AnyBase, other as *mut AnyBase);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AnyBase::dtor(this as *mut AnyBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyableAny {
    pub base: AnyBase,
}

impl rt::Destroy for CopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut CopyableAny) { CopyableAny::dtor(this) }
}

impl CopyableAny {
    #[inline]
    pub unsafe fn new_bool_bool(p1: in_place_type_t<bool>, args: bool) -> Self {
        Self {
            base: AnyBase::new_bool(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<bool>()) as *mut bool, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_i8_i8(p1: in_place_type_t<i8>, args: i8) -> Self {
        Self {
            base: AnyBase::new_i8(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<i8>()) as *mut i8, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_f64_f64(p1: in_place_type_t<f64>, args: f64) -> Self {
        Self {
            base: AnyBase::new_f64(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<f64>()) as *mut f64, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_CopyableAny_CopyableAny(p1: in_place_type_t<Self>, args: *mut Self) -> Self {
        Self {
            base: AnyBase::new_CopyableAny(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<Self>()) as *mut Self,
                    Self::internal_new_CopyableAny_ref_1c830(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_4da4(p1: in_place_type_t<ElementOfImplCorpusType>, args: ElementOfImplCorpusType) -> Self {
        Self {
            base: AnyBase::new_ElementOfImplCorpusType(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<ElementOfImplCorpusType>()) as *mut ElementOfImplCorpusType,
                    args,
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_ASTNode_ASTNode(p1: in_place_type_t<ASTNode>, args: *mut ASTNode) -> Self {
        Self {
            base: AnyBase::new_ASTNode(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p_1 = rt::operator_new(size_of::<ASTNode>()) as *mut ASTNode;
                    ASTNode::grammar_ctor_ASTNode_ref_82944(p_1, args);
                    p_1
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_i32_i32(p1: in_place_type_t<i32>, args: i32) -> Self {
        Self {
            base: AnyBase::new_i32(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<i32>()) as *mut i32, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_array_i32_4_array_i32_4(p1: in_place_type_t_array_i32_4, args: __Cr_array_b7f31<i32, 4>) -> Self {
        Self {
            base: AnyBase::new_array_i32_4(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<__Cr_array_b7f31<i32, 4>>()) as *mut __Cr_array_b7f31<i32, 4>,
                    args,
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_array_u8_16_array_u8_16(p1: in_place_type_t_array_u8_16, args: __Cr_array_b7f31<u8, 16>) -> Self {
        Self {
            base: AnyBase::new_array_u8_16(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<__Cr_array_b7f31<u8, 16>>()) as *mut __Cr_array_b7f31<u8, 16>,
                    args,
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_list_CopyableAny_da32(
        p1: in_place_type_t<list_CopyableAny>,
        args: *mut list_CopyableAny,
    ) -> Self {
        Self {
            base: AnyBase::new_list_CopyableAny(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p_1 = rt::operator_new(size_of::<list_CopyableAny>()) as *mut list_CopyableAny;
                    list_CopyableAny::__Cr_ctor_T_4486f(p_1, args);
                    p_1
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_b311(
        p1: in_place_type_t<list_ElementOfImplCorpusType>,
        args: *mut list_ElementOfImplCorpusType,
    ) -> Self {
        Self {
            base: AnyBase::new_list_ElementOfImplCorpusType(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p_1 = rt::operator_new(size_of::<list_ElementOfImplCorpusType>())
                        as *mut list_ElementOfImplCorpusType;
                    list_ElementOfImplCorpusType::__Cr_ctor_T_4486f(p_1, args);
                    p_1
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_list_i32_list_i32(p1: in_place_type_t<list_i32>, args: *mut list_i32) -> Self {
        Self {
            base: AnyBase::new_list_i32(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p_1 = rt::operator_new(size_of::<list_i32>()) as *mut list_i32;
                    list_i32::__Cr_ctor_T_4486f(p_1, args);
                    p_1
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_list_tuple_i8_list_tuple_i8(
        p1: in_place_type_t<list_tuple_i8>,
        args: *mut list_tuple_i8,
    ) -> Self {
        Self {
            base: AnyBase::new_list_tuple_i8(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p_1 = rt::operator_new(size_of::<list_tuple_i8>()) as *mut list_tuple_i8;
                    list_tuple_i8::__Cr_ctor_T_4486f(p_1, args);
                    p_1
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_26f5(p1: in_place_type_t<list_db77>, args: *mut list_db77) -> Self {
        Self {
            base: AnyBase::new_f878(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p_1 = rt::operator_new(size_of::<list_db77>()) as *mut list_db77;
                    list_db77::__Cr_ctor_T_4486f(p_1, args);
                    p_1
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_4595(
        p1: in_place_type_t<list_tuple_ElementOfImplCorpusType_u8>,
        args: *mut list_tuple_ElementOfImplCorpusType_u8,
    ) -> Self {
        Self {
            base: AnyBase::new_674a(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p_1 = rt::operator_new(size_of::<list_tuple_ElementOfImplCorpusType_u8>())
                        as *mut list_tuple_ElementOfImplCorpusType_u8;
                    list_tuple_ElementOfImplCorpusType_u8::__Cr_ctor_T_4486f(p_1, args);
                    p_1
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_8cb2(p1: in_place_type_t<list_6dd3>, args: *mut list_6dd3) -> Self {
        Self {
            base: AnyBase::new_a3e8(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p_1 = rt::operator_new(size_of::<list_6dd3>()) as *mut list_6dd3;
                    list_6dd3::__Cr_ctor_T_4486f(p_1, args);
                    p_1
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_1127(
        p1: in_place_type_t<list_tuple_string_CopyableAny>,
        args: *mut list_tuple_string_CopyableAny,
    ) -> Self {
        Self {
            base: AnyBase::new_list_tuple_string_CopyableAny(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p_1 = rt::operator_new(size_of::<list_tuple_string_CopyableAny>())
                        as *mut list_tuple_string_CopyableAny;
                    list_tuple_string_CopyableAny::__Cr_ctor_T_4486f(p_1, args);
                    p_1
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_32b7(p1: in_place_type_t<list_ff33>, args: *mut list_ff33) -> Self {
        Self {
            base: AnyBase::new_f7e9(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p_1 = rt::operator_new(size_of::<list_ff33>()) as *mut list_ff33;
                    list_ff33::__Cr_ctor_T_4486f(p_1, args);
                    p_1
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_295e(p1: in_place_type_t<list_98dd>, args: *mut list_98dd) -> Self {
        Self {
            base: AnyBase::new_2c33(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p_1 = rt::operator_new(size_of::<list_98dd>()) as *mut list_98dd;
                    list_98dd::__Cr_ctor_T_4486f(p_1, args);
                    p_1
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_b29d(p1: in_place_type_t<list_c7b7>, args: *mut list_c7b7) -> Self {
        Self {
            base: AnyBase::new_1880(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p_1 = rt::operator_new(size_of::<list_c7b7>()) as *mut list_c7b7;
                    list_c7b7::__Cr_ctor_T_4486f(p_1, args);
                    p_1
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_d80e(p1: in_place_type_t<list_c801>, args: *mut list_c801) -> Self {
        Self {
            base: AnyBase::new_a5e0(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p_1 = rt::operator_new(size_of::<list_c801>()) as *mut list_c801;
                    list_c801::__Cr_ctor_T_4486f(p_1, args);
                    p_1
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_0ec3(
        p1: in_place_type_t<list_tuple_u8_ElementOfImplCorpusType>,
        args: *mut list_tuple_u8_ElementOfImplCorpusType,
    ) -> Self {
        Self {
            base: AnyBase::new_3dbe(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p_1 = rt::operator_new(size_of::<list_tuple_u8_ElementOfImplCorpusType>())
                        as *mut list_tuple_u8_ElementOfImplCorpusType;
                    list_tuple_u8_ElementOfImplCorpusType::__Cr_ctor_T_4486f(p_1, args);
                    p_1
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_9c28(p1: in_place_type_t<list_24c3>, args: *mut list_24c3) -> Self {
        Self {
            base: AnyBase::new_b964(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p_1 = rt::operator_new(size_of::<list_24c3>()) as *mut list_24c3;
                    list_24c3::__Cr_ctor_list_24c3_ref_6e85b(p_1, args);
                    p_1
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_string_string(p1: in_place_type_t<string>, args: *mut string) -> Self {
        Self {
            base: AnyBase::new_string(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p_1 = rt::operator_new(size_of::<string>()) as *mut string;
                    string::__Cr_ctor_string_ref_c350e(p_1, args);
                    p_1
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_tuple_bool_tuple_bool(
        p1: in_place_type_t<__Cr_tuple_39ed7<bool>>,
        args: __Cr_tuple_39ed7<bool>,
    ) -> Self {
        Self {
            base: AnyBase::new_tuple_bool(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<__Cr_tuple_39ed7<bool>>()) as *mut __Cr_tuple_39ed7<bool>, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_tuple_i8_tuple_i8(p1: in_place_type_t<__Cr_tuple_39ed7<i8>>, args: __Cr_tuple_39ed7<i8>) -> Self {
        Self {
            base: AnyBase::new_tuple_i8(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<__Cr_tuple_39ed7<i8>>()) as *mut __Cr_tuple_39ed7<i8>, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_tuple_f64_tuple_f64(
        p1: in_place_type_t<__Cr_tuple_39ed7<f64>>,
        args: __Cr_tuple_39ed7<f64>,
    ) -> Self {
        Self {
            base: AnyBase::new_tuple_f64(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<__Cr_tuple_39ed7<f64>>()) as *mut __Cr_tuple_39ed7<f64>, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_d3a6(p1: in_place_type_t<tuple_CopyableAny_7dda>, args: *mut tuple_CopyableAny_7dda) -> Self {
        Self {
            base: AnyBase::new_77f2(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<tuple_CopyableAny_7dda>()) as *mut tuple_CopyableAny_7dda,
                    tuple_CopyableAny_7dda::__Cr_new_tuple_CopyableAny_7dda_ref_2e1f2(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_9b16(p1: in_place_type_t<tuple_CopyableAny_aefe>, args: *mut tuple_CopyableAny_aefe) -> Self {
        Self {
            base: AnyBase::new_d9d3(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<tuple_CopyableAny_aefe>()) as *mut tuple_CopyableAny_aefe,
                    tuple_CopyableAny_aefe::__Cr_new_tuple_CopyableAny_aefe_ref_adc4c(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_d189(
        p1: in_place_type_t_tuple_CopyableAny_CopyableAny,
        args: *mut __Cr_tuple_273e7<Self, Self, __tuple_impl_d752>,
    ) -> Self {
        Self {
            base: AnyBase::new_tuple_CopyableAny_CopyableAny(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<__Cr_tuple_273e7<Self, Self, __tuple_impl_d752>>())
                        as *mut __Cr_tuple_273e7<Self, Self, __tuple_impl_d752>,
                    __Cr_tuple_273e7::<Self, Self, __tuple_impl_d752>::__Cr_new_tuple_CopyableAny_CopyableAny_ref_93e4a(
                        args,
                    ),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_429b(p1: in_place_type_t<__Cr_tuple_39ed7<Self>>, args: *mut __Cr_tuple_39ed7<Self>) -> Self {
        Self {
            base: AnyBase::new_tuple_CopyableAny(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<__Cr_tuple_39ed7<Self>>()) as *mut __Cr_tuple_39ed7<Self>,
                    __Cr_tuple_39ed7::<Self>::__Cr_new_tuple_CopyableAny_ref_a8ca5(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_cb67(p1: in_place_type_t<tuple_b38f>, args: *mut tuple_b38f) -> Self {
        Self {
            base: AnyBase::new_a294(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<tuple_b38f>()) as *mut tuple_b38f,
                    tuple_b38f::__Cr_new_tuple_b38f_ref_cb8f9(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_18ee(p1: in_place_type_t<tuple_1705>, args: *mut tuple_1705) -> Self {
        Self {
            base: AnyBase::new_881a(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<tuple_1705>()) as *mut tuple_1705,
                    tuple_1705::__Cr_new_tuple_1705_ref_89fd7(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_2f5e(p1: in_place_type_t<tuple_c20e>, args: *mut tuple_c20e) -> Self {
        Self {
            base: AnyBase::new_3876(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<tuple_c20e>()) as *mut tuple_c20e,
                    tuple_c20e::__Cr_new_tuple_c20e_ref_03fe5(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_449c(p1: in_place_type_t<tuple_5abf>, args: *mut tuple_5abf) -> Self {
        Self {
            base: AnyBase::new_5508(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<tuple_5abf>()) as *mut tuple_5abf,
                    tuple_5abf::__Cr_new_tuple_5abf_ref_f77d4(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_e181(p1: in_place_type_t<tuple_8723>, args: *mut tuple_8723) -> Self {
        Self {
            base: AnyBase::new_090e(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p_1 = rt::operator_new(size_of::<tuple_8723>()) as *mut tuple_8723;
                    tuple_8723::__Cr_ctor_tuple_8723_ref_0bd1f(p_1, args);
                    p_1
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_fcc4(p1: in_place_type_t<tuple_59c5>, args: *mut tuple_59c5) -> Self {
        Self {
            base: AnyBase::new_c92f(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<tuple_59c5>()) as *mut tuple_59c5, *args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_d402(p1: in_place_type_t<tuple_cefd>, args: *mut tuple_cefd) -> Self {
        Self {
            base: AnyBase::new_301e(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<tuple_cefd>()) as *mut tuple_cefd, *args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_bf70(p1: in_place_type_t<tuple_225c>, args: *mut tuple_225c) -> Self {
        Self {
            base: AnyBase::new_938a(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<tuple_225c>()) as *mut tuple_225c, *args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_e508(p1: in_place_type_t<tuple_292b>, args: *mut tuple_292b) -> Self {
        Self {
            base: AnyBase::new_d444(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<tuple_292b>()) as *mut tuple_292b,
                    tuple_292b::__Cr_new_tuple_292b_ref_3a25d(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_e5d2(
        p1: in_place_type_t<tuple_ElementOfImplCorpusType_u8>,
        args: tuple_ElementOfImplCorpusType_u8,
    ) -> Self {
        Self {
            base: AnyBase::new_tuple_ElementOfImplCorpusType_u8(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<tuple_ElementOfImplCorpusType_u8>())
                        as *mut tuple_ElementOfImplCorpusType_u8,
                    args,
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_1faa(p1: in_place_type_t<__Cr_tuple_39ed7<usize>>, args: __Cr_tuple_39ed7<usize>) -> Self {
        Self {
            base: AnyBase::new_tuple_ElementOfImplCorpusType(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<__Cr_tuple_39ed7<usize>>()) as *mut __Cr_tuple_39ed7<usize>,
                    args,
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_2514(
        p1: in_place_type_t<tuple_ASTNode_CopyableAny_CopyableAny>,
        args: *mut tuple_ASTNode_CopyableAny_CopyableAny,
    ) -> Self {
        Self {
            base: AnyBase::new_ef3c(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p_1 = rt::operator_new(size_of::<tuple_ASTNode_CopyableAny_CopyableAny>())
                        as *mut tuple_ASTNode_CopyableAny_CopyableAny;
                    tuple_ASTNode_CopyableAny_CopyableAny::__Cr_ctor_tuple_ASTNode_CopyableAny_CopyableAny_ref_3ee67(
                        p_1, args,
                    );
                    p_1
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_d463(p1: in_place_type_t<tuple_i32_i32_tuple_i32>, args: tuple_i32_i32_tuple_i32) -> Self {
        Self {
            base: AnyBase::new_tuple_i32_i32_tuple_i32(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<tuple_i32_i32_tuple_i32>()) as *mut tuple_i32_i32_tuple_i32,
                    args,
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_7a8a(
        p1: in_place_type_t<tuple_i32_i32_vector_u8_bool>,
        args: *mut tuple_i32_i32_vector_u8_bool,
    ) -> Self {
        Self {
            base: AnyBase::new_tuple_i32_i32_vector_u8_bool(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<tuple_i32_i32_vector_u8_bool>()) as *mut tuple_i32_i32_vector_u8_bool,
                    tuple_i32_i32_vector_u8_bool::new_tuple_i32_i32_vector_u8_bool_ref(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_b806(p1: in_place_type_t<tuple_i32_i32_vector_u8>, args: *mut tuple_i32_i32_vector_u8) -> Self {
        Self {
            base: AnyBase::new_tuple_i32_i32_vector_u8(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<tuple_i32_i32_vector_u8>()) as *mut tuple_i32_i32_vector_u8,
                    tuple_i32_i32_vector_u8::new_tuple_i32_i32_vector_u8_ref(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_tuple_i32_tuple_i32(
        p1: in_place_type_t<__Cr_tuple_39ed7<i32>>,
        args: __Cr_tuple_39ed7<i32>,
    ) -> Self {
        Self {
            base: AnyBase::new_tuple_i32(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<__Cr_tuple_39ed7<i32>>()) as *mut __Cr_tuple_39ed7<i32>, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_7e75(p1: in_place_type_t<tuple_array_i32_4>, args: tuple_array_i32_4) -> Self {
        Self {
            base: AnyBase::new_tuple_array_i32_4(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<tuple_array_i32_4>()) as *mut tuple_array_i32_4, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_d596(
        p1: in_place_type_t<__Cr_tuple_39ed7<list_CopyableAny>>,
        args: *mut __Cr_tuple_39ed7<list_CopyableAny>,
    ) -> Self {
        Self {
            base: AnyBase::new_tuple_list_CopyableAny(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p_1 = rt::operator_new(size_of::<__Cr_tuple_39ed7<list_CopyableAny>>())
                        as *mut __Cr_tuple_39ed7<list_CopyableAny>;
                    __Cr_tuple_39ed7::<list_CopyableAny>::ctor(p_1, args);
                    p_1
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_b1e3(p1: in_place_type_t<tuple_list_i32_list_i32>, args: *mut tuple_list_i32_list_i32) -> Self {
        Self {
            base: AnyBase::new_tuple_list_i32_list_i32(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p_1 = rt::operator_new(size_of::<tuple_list_i32_list_i32>()) as *mut tuple_list_i32_list_i32;
                    tuple_list_i32_list_i32::__Cr_ctor_tuple_list_i32_list_i32_ref_50bfa(p_1, args);
                    p_1
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_237e(p1: in_place_type_t<tuple_fff1>, args: *mut tuple_fff1) -> Self {
        Self {
            base: AnyBase::new_0124(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p_1 = rt::operator_new(size_of::<tuple_fff1>()) as *mut tuple_fff1;
                    tuple_fff1::__Cr_ctor_tuple_fff1_ref_50875(p_1, args);
                    p_1
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_d25c(
        p1: in_place_type_t<__Cr_tuple_39ed7<list_tuple_string_CopyableAny>>,
        args: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    ) -> Self {
        Self {
            base: AnyBase::new_73fd(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p_1 = rt::operator_new(size_of::<__Cr_tuple_39ed7<list_tuple_string_CopyableAny>>())
                        as *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>;
                    __Cr_tuple_39ed7::<list_tuple_string_CopyableAny>::ctor(p_1, args);
                    p_1
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_413a(p1: in_place_type_t<tuple_4b37>, args: *mut tuple_4b37) -> Self {
        Self {
            base: AnyBase::new_be08(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p_1 = rt::operator_new(size_of::<tuple_4b37>()) as *mut tuple_4b37;
                    tuple_4b37::__Cr_ctor_tuple_4b37_ref_9744f(p_1, args);
                    p_1
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_bbc9(p1: in_place_type_t<tuple_7018>, args: *mut tuple_7018) -> Self {
        Self {
            base: AnyBase::new_c99d(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p_1 = rt::operator_new(size_of::<tuple_7018>()) as *mut tuple_7018;
                    tuple_7018::__Cr_ctor_tuple_7018_ref_8c52f(p_1, args);
                    p_1
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_4bd9(
        p1: in_place_type_t<__Cr_tuple_39ed7<list_c801>>,
        args: *mut __Cr_tuple_39ed7<list_c801>,
    ) -> Self {
        Self {
            base: AnyBase::new_6b78(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p_1 =
                        rt::operator_new(size_of::<__Cr_tuple_39ed7<list_c801>>()) as *mut __Cr_tuple_39ed7<list_c801>;
                    __Cr_tuple_39ed7::<list_c801>::ctor(p_1, args);
                    p_1
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_5ae3(p1: in_place_type_t<tuple_5bd2>, args: *mut tuple_5bd2) -> Self {
        Self {
            base: AnyBase::new_f6ff(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p_1 = rt::operator_new(size_of::<tuple_5bd2>()) as *mut tuple_5bd2;
                    tuple_5bd2::__Cr_ctor_tuple_5bd2_ref_16550(p_1, args);
                    p_1
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_65d1(
        p1: in_place_type_t<__Cr_tuple_39ed7<list_24c3>>,
        args: *mut __Cr_tuple_39ed7<list_24c3>,
    ) -> Self {
        Self {
            base: AnyBase::new_06e7(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p_1 =
                        rt::operator_new(size_of::<__Cr_tuple_39ed7<list_24c3>>()) as *mut __Cr_tuple_39ed7<list_24c3>;
                    __Cr_tuple_39ed7::<list_24c3>::__Cr_ctor_tuple_44cc_ref_da1a7(p_1, args);
                    p_1
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_8304(p1: in_place_type_t<tuple_string_CopyableAny>, args: *mut tuple_string_CopyableAny) -> Self {
        Self {
            base: AnyBase::new_tuple_string_CopyableAny(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p_1 = rt::operator_new(size_of::<tuple_string_CopyableAny>()) as *mut tuple_string_CopyableAny;
                    tuple_string_CopyableAny::__Cr_ctor_tuple_string_CopyableAny_ref_1373a(p_1, args);
                    p_1
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_47fe(p1: in_place_type_t<tuple_string_string>, args: *mut tuple_string_string) -> Self {
        Self {
            base: AnyBase::new_tuple_string_string(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p_1 = rt::operator_new(size_of::<tuple_string_string>()) as *mut tuple_string_string;
                    tuple_string_string::__Cr_ctor_tuple_string_string_ref_a0b05(p_1, args);
                    p_1
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_tuple_string_tuple_string(
        p1: in_place_type_t<__Cr_tuple_39ed7<string>>,
        args: *mut __Cr_tuple_39ed7<string>,
    ) -> Self {
        Self {
            base: AnyBase::new_tuple_string(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p_1 = rt::operator_new(size_of::<__Cr_tuple_39ed7<string>>()) as *mut __Cr_tuple_39ed7<string>;
                    __Cr_tuple_39ed7::<string>::__Cr_ctor_tuple_string_ref_0aaaf(p_1, args);
                    p_1
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_0370(p1: in_place_type_t<tuple_8356>, args: *mut tuple_8356) -> Self {
        Self {
            base: AnyBase::new_581f(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<tuple_8356>()) as *mut tuple_8356,
                    tuple_8356::__Cr_new_tuple_8356_ref_70492(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_ed47(
        p1: in_place_type_t_tuple_tuple_CopyableAny,
        args: *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<Self>>,
    ) -> Self {
        Self {
            base: AnyBase::new_tuple_tuple_CopyableAny(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<__Cr_tuple_39ed7<__Cr_tuple_39ed7<Self>>>())
                        as *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<Self>>,
                    __Cr_tuple_39ed7::<__Cr_tuple_39ed7<Self>>::__Cr_new_tuple_tuple_CopyableAny_ref_7e915(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_e9e6(p1: in_place_type_t_c315, args: __Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>) -> Self {
        Self {
            base: AnyBase::new_8700(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<__Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>>())
                        as *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>,
                    args,
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_0fa1(
        p1: in_place_type_t<__Cr_tuple_39ed7<tuple_fff1>>,
        args: *mut __Cr_tuple_39ed7<tuple_fff1>,
    ) -> Self {
        Self {
            base: AnyBase::new_29bb(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p_1 = rt::operator_new(size_of::<__Cr_tuple_39ed7<tuple_fff1>>())
                        as *mut __Cr_tuple_39ed7<tuple_fff1>;
                    __Cr_tuple_39ed7::<tuple_fff1>::__Cr_ctor_tuple_59d1_ref_9f9d3(p_1, args);
                    p_1
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_a900(
        p1: in_place_type_t<__Cr_tuple_39ed7<tuple_f893>>,
        args: *mut __Cr_tuple_39ed7<tuple_f893>,
    ) -> Self {
        Self {
            base: AnyBase::new_021a(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<__Cr_tuple_39ed7<tuple_f893>>()) as *mut __Cr_tuple_39ed7<tuple_f893>,
                    *args,
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_3206(
        p1: in_place_type_t<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>>,
        args: __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>,
    ) -> Self {
        Self {
            base: AnyBase::new_3961(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>>())
                        as *mut __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>,
                    args,
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_fc73(p1: in_place_type_t<tuple_7caf>, args: *mut tuple_7caf) -> Self {
        Self {
            base: AnyBase::new_9511(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<tuple_7caf>()) as *mut tuple_7caf, *args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_9287(
        p1: in_place_type_t<__Cr_tuple_39ed7<variant_09ab>>,
        args: *mut __Cr_tuple_39ed7<variant_09ab>,
    ) -> Self {
        Self {
            base: AnyBase::new_3d57(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<__Cr_tuple_39ed7<variant_09ab>>())
                        as *mut __Cr_tuple_39ed7<variant_09ab>,
                    *args,
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_1600(p1: in_place_type_t<tuple_d73d>, args: *mut tuple_d73d) -> Self {
        Self {
            base: AnyBase::new_86ee(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p_1 = rt::operator_new(size_of::<tuple_d73d>()) as *mut tuple_d73d;
                    tuple_d73d::__Cr_ctor_tuple_d73d_ref_b9fff(p_1, args);
                    p_1
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_fd8a(p1: in_place_type_t<tuple_f893>, args: *mut tuple_f893) -> Self {
        Self {
            base: AnyBase::new_5909(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<tuple_f893>()) as *mut tuple_f893, *args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_f5c1(
        p1: in_place_type_t<__Cr_tuple_39ed7<variant_ExitCodeT_SignalT>>,
        args: __Cr_tuple_39ed7<variant_ExitCodeT_SignalT>,
    ) -> Self {
        Self {
            base: AnyBase::new_tuple_variant_Flag_Flag(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<__Cr_tuple_39ed7<variant_ExitCodeT_SignalT>>())
                        as *mut __Cr_tuple_39ed7<variant_ExitCodeT_SignalT>,
                    args,
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_3dc3(p1: in_place_type_t<tuple_vector_i32_i32>, args: *mut tuple_vector_i32_i32) -> Self {
        Self {
            base: AnyBase::new_tuple_vector_i32_i32(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<tuple_vector_i32_i32>()) as *mut tuple_vector_i32_i32,
                    tuple_vector_i32_i32::new_tuple_vector_i32_i32_ref(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_2eb0(
        p1: in_place_type_t_tuple_u8_ElementOfImplCorpusType,
        args: __Cr_tuple_273e7<u8, ElementOfImplCorpusType, __tuple_impl_2842>,
    ) -> Self {
        Self {
            base: AnyBase::new_tuple_u8_ElementOfImplCorpusType(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<__Cr_tuple_273e7<u8, ElementOfImplCorpusType, __tuple_impl_2842>>())
                        as *mut __Cr_tuple_273e7<u8, ElementOfImplCorpusType, __tuple_impl_2842>,
                    args,
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_tuple_u32_tuple_u32(
        p1: in_place_type_t<__Cr_tuple_39ed7<u32>>,
        args: __Cr_tuple_39ed7<u32>,
    ) -> Self {
        Self {
            base: AnyBase::new_tuple_u32(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<__Cr_tuple_39ed7<u32>>()) as *mut __Cr_tuple_39ed7<u32>, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_00f6(
        p1: in_place_type_t<variant_i8_ElementOfImplCorpusType>,
        args: variant_i8_ElementOfImplCorpusType,
    ) -> Self {
        Self {
            base: AnyBase::new_f902(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<variant_i8_ElementOfImplCorpusType>())
                        as *mut variant_i8_ElementOfImplCorpusType,
                    args,
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_b962(p1: in_place_type_t<variant_CopyableAny_dc04>, args: *mut variant_CopyableAny_dc04) -> Self {
        Self {
            base: AnyBase::new_faa6(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p_1 = rt::operator_new(size_of::<variant_CopyableAny_dc04>()) as *mut variant_CopyableAny_dc04;
                    variant_CopyableAny_dc04::__Cr_ctor_variant_CopyableAny_dc04_ref_29f64(p_1, args);
                    p_1
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_ff68(p1: in_place_type_t<variant_CopyableAny_f486>, args: *mut variant_CopyableAny_f486) -> Self {
        Self {
            base: AnyBase::new_1810(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p_1 = rt::operator_new(size_of::<variant_CopyableAny_f486>()) as *mut variant_CopyableAny_f486;
                    variant_CopyableAny_f486::__Cr_ctor_variant_CopyableAny_f486_ref_4af43(p_1, args);
                    p_1
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_3a97(p1: in_place_type_t<variant_ede0>, args: *mut variant_ede0) -> Self {
        Self {
            base: AnyBase::new_54ef(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<variant_ede0>()) as *mut variant_ede0, *args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_7184(
        p1: in_place_type_t_8362,
        args: __Cr_variant_38731<ElementOfImplCorpusType, i32, __union_0_0_ElementOfImplCorpusType_i32>,
    ) -> Self {
        Self {
            base: AnyBase::new_ebb0(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<
                        __Cr_variant_38731<ElementOfImplCorpusType, i32, __union_0_0_ElementOfImplCorpusType_i32>,
                    >())
                        as *mut __Cr_variant_38731<
                            ElementOfImplCorpusType,
                            i32,
                            __union_0_0_ElementOfImplCorpusType_i32,
                        >,
                    args,
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_e3f1(p1: in_place_type_t<variant_d3fa>, args: *mut variant_d3fa) -> Self {
        Self {
            base: AnyBase::new_a3c7(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p_1 = rt::operator_new(size_of::<variant_d3fa>()) as *mut variant_d3fa;
                    variant_d3fa::__Cr_ctor_variant_d3fa_ref_a55b2(p_1, args);
                    p_1
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_8542(p1: in_place_type_t<variant_e1d0>, args: *mut variant_e1d0) -> Self {
        Self {
            base: AnyBase::new_2081(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p_1 = rt::operator_new(size_of::<variant_e1d0>()) as *mut variant_e1d0;
                    variant_e1d0::__Cr_ctor_variant_e1d0_ref_67dd9(p_1, args);
                    p_1
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_0698(
        p1: in_place_type_t<variant_ElementOfImplCorpusType_u32>,
        args: variant_ElementOfImplCorpusType_u32,
    ) -> Self {
        Self {
            base: AnyBase::new_7c70(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<variant_ElementOfImplCorpusType_u32>())
                        as *mut variant_ElementOfImplCorpusType_u32,
                    args,
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_31b6(p1: in_place_type_t<variant_09ab>, args: *mut variant_09ab) -> Self {
        Self {
            base: AnyBase::new_c647(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<variant_09ab>()) as *mut variant_09ab, *args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_c35d(p1: in_place_type_t<variant_00fe>, args: *mut variant_00fe) -> Self {
        Self {
            base: AnyBase::new_bc56(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p_1 = rt::operator_new(size_of::<variant_00fe>()) as *mut variant_00fe;
                    variant_00fe::__Cr_ctor_variant_00fe_ref_5fe48(p_1, args);
                    p_1
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_a3d8(p1: in_place_type_t<variant_37e9>, args: *mut variant_37e9) -> Self {
        Self {
            base: AnyBase::new_3355(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p_1 = rt::operator_new(size_of::<variant_37e9>()) as *mut variant_37e9;
                    variant_37e9::__Cr_ctor_variant_37e9_ref_4c451(p_1, args);
                    p_1
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_a695(p1: in_place_type_t<variant_1f78>, args: *mut variant_1f78) -> Self {
        Self {
            base: AnyBase::new_e725(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<variant_1f78>()) as *mut variant_1f78, *args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_b9ce(p1: in_place_type_t<variant_ExitCodeT_SignalT>, args: variant_ExitCodeT_SignalT) -> Self {
        Self {
            base: AnyBase::new_variant_Flag_Flag(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<variant_ExitCodeT_SignalT>()) as *mut variant_ExitCodeT_SignalT,
                    args,
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_vector_Edge_vector_Edge(
        p1: in_place_type_t<__Cr_vector_Edge_d92ad>,
        args: *mut __Cr_vector_Edge_d92ad,
    ) -> Self {
        Self {
            base: AnyBase::new_vector_Edge(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<__Cr_vector_Edge_d92ad>()) as *mut __Cr_vector_Edge_d92ad,
                    __Cr_vector_Edge_d92ad::__Cr_new_T_8c437(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_vector_i32_vector_i32(p1: in_place_type_t<vector_i32>, args: *mut vector_i32) -> Self {
        Self {
            base: AnyBase::new_vector_i32(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<vector_i32>()) as *mut vector_i32,
                    vector_i32::__Cr_new_T_8c437(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_vector_u8_vector_u8(p1: in_place_type_t<vector_JsType>, args: *mut vector_JsType) -> Self {
        Self {
            base: AnyBase::new_vector_u8(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<vector_JsType>()) as *mut vector_JsType,
                    vector_JsType::__Cr_new_T_8c437(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_vector_u16_vector_u16(p1: in_place_type_t<vector_u16>, args: *mut vector_u16) -> Self {
        Self {
            base: AnyBase::new_vector_u16(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<vector_u16>()) as *mut vector_u16,
                    vector_u16::__Cr_new_T_8c437(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_u8_u8(p1: in_place_type_t<u8>, args: u8) -> Self {
        Self {
            base: AnyBase::new_u8(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<u8>()) as *mut u8, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_u32_u32(p1: in_place_type_t<u32>, args: u32) -> Self {
        Self {
            base: AnyBase::new_u32(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<u32>()) as *mut u32, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_u16_u16(p1: in_place_type_t<u16>, args: u16) -> Self {
        Self {
            base: AnyBase::new_u16(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<u16>()) as *mut u16, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_Flag_Flag(p1: in_place_type_t<i32>, args: Flag) -> Self {
        Self {
            base: AnyBase::new_Flag(
                in_place,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<Flag>()) as *mut Flag, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn internal_new_CopyableAny_ref_11b81(other: *const Self) -> Self {
        let mut this = Self { base: AnyBase::new() };
        AnyBase::CopyFrom(&raw mut this as *mut AnyBase, other as *const AnyBase);
        this
    }

    #[inline]
    pub unsafe fn internal_new_CopyableAny_ref_1c830(other: *mut Self) -> Self {
        Self { base: AnyBase::new_AnyBase_ref(other as *mut AnyBase) }
    }

    #[inline]
    pub unsafe fn internal_op_assign_CopyableAny_ref_e5c9b(this: *mut Self, other: *const Self) -> *mut Self {
        Self::internal_op_assign_CopyableAny_ref_dd759(
            this,
            &mut rt::scoped(Self::internal_new_CopyableAny_ref_11b81(other)).0,
        );
        this
    }

    #[inline]
    pub unsafe fn internal_op_assign_CopyableAny_ref_dd759(this: *mut Self, other: *mut Self) -> *mut Self {
        AnyBase::op_assign(this as *mut AnyBase, other as *mut AnyBase);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AnyBase::dtor(this as *mut AnyBase); }
}
