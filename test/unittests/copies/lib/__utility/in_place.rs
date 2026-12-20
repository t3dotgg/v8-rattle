//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/in_place.h

use crate::experimental::fuzztests::modules_fuzztest::{
    DriverActionSpec, EdgeSpec, ModuleGraphSpec, SourceModuleSpec, StmtSpec, ThenExportSpec,
};
use crate::lib::__utility::in_place::{
    in_place_index_t, in_place_type_t, in_place_type_t_SharedFlag, in_place_type_t_array_Simd128_2,
    in_place_type_t_array_Simd128_3, in_place_type_t_array_Simd128_4, in_place_type_t_array_i32_4,
    in_place_type_t_array_u8_16, in_place_type_t_c315, in_place_type_t_tuple_string,
    in_place_type_t_tuple_tuple_CopyableAny,
};
use crate::lib::__utility::pair::pair_const_string_Value;
use crate::lib::__vector::vector::{
    __Cr_vector_Edge_d92ad, __Cr_vector_Value_e452e, vector_DriverActionSpec, vector_EdgeSpec, vector_FieldType,
    vector_FuzzBinopOp, vector_JsType, vector_Module, vector_RecursionGroup, vector_SourceModuleSpec, vector_StmtSpec,
    vector_SubType, vector_ValType, vector_i32, vector_u16,
};
use crate::lib::json::value::Value;
use crate::lib::list::{
    list_6dd3, list_98dd, list_CopyableAny, list_ElementOfImplCorpusType, list_c7b7, list_c801, list_db77, list_ff33,
    list_i32, list_tuple_ElementOfImplCorpusType_u8, list_tuple_i8, list_tuple_string_CopyableAny,
    list_tuple_u8_ElementOfImplCorpusType,
};
use crate::lib::map::map_string_Value;
use crate::lib::set::set_i32;
use crate::lib::string::basic_string;
use crate::lib::tuple::{
    __Cr_tuple_39ed7, tuple_1705, tuple_225c, tuple_292b, tuple_4b37, tuple_59c5, tuple_5abf, tuple_5bd2, tuple_7018,
    tuple_7caf, tuple_8356, tuple_8723, tuple_ASTNode_CopyableAny_CopyableAny, tuple_CopyableAny_7dda,
    tuple_CopyableAny_CopyableAny, tuple_CopyableAny_aefe, tuple_ElementOfImplCorpusType_u8, tuple_WasmOpcode_25df,
    tuple_WasmOpcode_7741, tuple_WasmOpcode_913c, tuple_WasmOpcode_Float32, tuple_WasmOpcode_Float32_Float32,
    tuple_WasmOpcode_ca5a, tuple_array_Simd128_4_a123, tuple_array_i32_4, tuple_b38f, tuple_c20e, tuple_cefd,
    tuple_d73d, tuple_f893, tuple_fff1, tuple_i32_i32_tuple_i32, tuple_i32_i32_vector_u8, tuple_i32_i32_vector_u8_bool,
    tuple_list_i32_list_i32, tuple_set_i32_set_i32, tuple_string_CopyableAny, tuple_string_Flags_vector_u16,
    tuple_string_Flags_vector_u8, tuple_string_string, tuple_u8_ElementOfImplCorpusType, tuple_vector_i32_i32,
};
use crate::lib::variant::{
    variant_00fe, variant_37e9, variant_CopyableAny_dc04, variant_CopyableAny_f486,
    variant_ElementOfImplCorpusType_i32, variant_ElementOfImplCorpusType_u32, variant_ExitCodeT_SignalT,
    variant_FunctionType_a37b, variant_GenericKind_u32, variant_d3fa, variant_e1d0, variant_ede0,
    variant_i8_ElementOfImplCorpusType,
};
use crate::src::base::flags::Flags;
use crate::src::common::simd128::Simd128;
use crate::src::copies::lib::__utility::in_place::{in_place_index_0, in_place_index_1, in_place_index_2, in_place_index_3};
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::value_type::ValueType;
use crate::test_::unittests::copies::lib::list::list_24c3;
use crate::test_::unittests::copies::lib::variant::{variant_09ab, variant_1f78, variant_NumType_RefType};
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{FuzzBinopOp, FuzzExtMulPairwiseTree};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{
    ArrayType, FieldType, FunctionType, Module, NumType, RecursionGroup, RefType, StructType, SubType, ValType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;

pub const in_place_type_Value: in_place_type_t<Value> =
    in_place_type_t::<Value> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_bool: in_place_type_t<bool> =
    in_place_type_t::<bool> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_i8: in_place_type_t<i8> = in_place_type_t::<i8> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_f64: in_place_type_t<f64> = in_place_type_t::<f64> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_Domain_Value: in_place_type_t<Domain<Value>> =
    in_place_type_t::<Domain<Value>> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_CopyableAny: in_place_type_t<CopyableAny> =
    in_place_type_t::<CopyableAny> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_ElementOfImplCorpusType: in_place_type_t<ElementOfImplCorpusType> =
    in_place_type_t::<ElementOfImplCorpusType> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_ASTNode: in_place_type_t<ASTNode> =
    in_place_type_t::<ASTNode> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_i32: in_place_type_t<i32> = in_place_type_t::<i32> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_array_i32_4: in_place_type_t_array_i32_4 =
    in_place_type_t_array_i32_4 { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_array_u8_16: in_place_type_t_array_u8_16 =
    in_place_type_t_array_u8_16 { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_array_Simd128_2: in_place_type_t_array_Simd128_2 =
    in_place_type_t_array_Simd128_2 { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_array_Simd128_3: in_place_type_t_array_Simd128_3 =
    in_place_type_t_array_Simd128_3 { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_array_Simd128_4: in_place_type_t_array_Simd128_4 =
    in_place_type_t_array_Simd128_4 { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_list_CopyableAny: in_place_type_t<list_CopyableAny> =
    in_place_type_t::<list_CopyableAny> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_list_ElementOfImplCorpusType: in_place_type_t<list_ElementOfImplCorpusType> =
    in_place_type_t::<list_ElementOfImplCorpusType> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_list_i32: in_place_type_t<list_i32> =
    in_place_type_t::<list_i32> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_list_tuple_i8: in_place_type_t<list_tuple_i8> =
    in_place_type_t::<list_tuple_i8> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_12fd: in_place_type_t<list_db77> =
    in_place_type_t::<list_db77> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_ea30: in_place_type_t<list_tuple_ElementOfImplCorpusType_u8> =
    in_place_type_t::<list_tuple_ElementOfImplCorpusType_u8> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_8b3d: in_place_type_t<list_6dd3> =
    in_place_type_t::<list_6dd3> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_list_tuple_string_CopyableAny: in_place_type_t<list_tuple_string_CopyableAny> =
    in_place_type_t::<list_tuple_string_CopyableAny> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_edb8: in_place_type_t<list_ff33> =
    in_place_type_t::<list_ff33> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_0132: in_place_type_t<list_98dd> =
    in_place_type_t::<list_98dd> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_fcc6: in_place_type_t<list_c7b7> =
    in_place_type_t::<list_c7b7> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_a93f: in_place_type_t<list_c801> =
    in_place_type_t::<list_c801> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_1ea2: in_place_type_t<list_tuple_u8_ElementOfImplCorpusType> =
    in_place_type_t::<list_tuple_u8_ElementOfImplCorpusType> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_5c3d: in_place_type_t<list_24c3> =
    in_place_type_t::<list_24c3> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_map_string_Value: in_place_type_t<map_string_Value> =
    in_place_type_t::<map_string_Value> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_pair_string_Value: in_place_type_t<pair_const_string_Value> =
    in_place_type_t::<pair_const_string_Value> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_set_i32: in_place_type_t<set_i32> =
    in_place_type_t::<set_i32> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_string: in_place_type_t<basic_string<i8>> =
    in_place_type_t::<basic_string<i8>> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_tuple_bool: in_place_type_t<__Cr_tuple_39ed7<bool>> =
    in_place_type_t::<__Cr_tuple_39ed7<bool>> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_tuple_i8: in_place_type_t<__Cr_tuple_39ed7<i8>> =
    in_place_type_t::<__Cr_tuple_39ed7<i8>> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_tuple_f64: in_place_type_t<__Cr_tuple_39ed7<f64>> =
    in_place_type_t::<__Cr_tuple_39ed7<f64>> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_7b90: in_place_type_t<tuple_CopyableAny_7dda> =
    in_place_type_t::<tuple_CopyableAny_7dda> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_c9b2: in_place_type_t<tuple_CopyableAny_aefe> =
    in_place_type_t::<tuple_CopyableAny_aefe> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_tuple_CopyableAny_CopyableAny: in_place_type_t<tuple_CopyableAny_CopyableAny> =
    in_place_type_t::<tuple_CopyableAny_CopyableAny> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_tuple_CopyableAny: in_place_type_t<__Cr_tuple_39ed7<CopyableAny>> =
    in_place_type_t::<__Cr_tuple_39ed7<CopyableAny>> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_559d: in_place_type_t<tuple_b38f> =
    in_place_type_t::<tuple_b38f> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_998f: in_place_type_t<tuple_1705> =
    in_place_type_t::<tuple_1705> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_3f23: in_place_type_t<tuple_c20e> =
    in_place_type_t::<tuple_c20e> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_ffa4: in_place_type_t<tuple_5abf> =
    in_place_type_t::<tuple_5abf> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_6778: in_place_type_t<tuple_8723> =
    in_place_type_t::<tuple_8723> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_b9e9: in_place_type_t<tuple_59c5> =
    in_place_type_t::<tuple_59c5> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_3706: in_place_type_t<tuple_cefd> =
    in_place_type_t::<tuple_cefd> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_9e58: in_place_type_t<tuple_225c> =
    in_place_type_t::<tuple_225c> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_79ab: in_place_type_t<tuple_292b> =
    in_place_type_t::<tuple_292b> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_tuple_ElementOfImplCorpusType_u8: in_place_type_t<tuple_ElementOfImplCorpusType_u8> =
    in_place_type_t::<tuple_ElementOfImplCorpusType_u8> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_tuple_ElementOfImplCorpusType: in_place_type_t<__Cr_tuple_39ed7<usize>> =
    in_place_type_t::<__Cr_tuple_39ed7<usize>> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_3d91: in_place_type_t<tuple_ASTNode_CopyableAny_CopyableAny> =
    in_place_type_t::<tuple_ASTNode_CopyableAny_CopyableAny> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_tuple_i32_i32_tuple_i32: in_place_type_t<tuple_i32_i32_tuple_i32> =
    in_place_type_t::<tuple_i32_i32_tuple_i32> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_tuple_i32_i32_vector_u8_bool: in_place_type_t<tuple_i32_i32_vector_u8_bool> =
    in_place_type_t::<tuple_i32_i32_vector_u8_bool> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_tuple_i32_i32_vector_u8: in_place_type_t<tuple_i32_i32_vector_u8> =
    in_place_type_t::<tuple_i32_i32_vector_u8> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_tuple_i32: in_place_type_t<__Cr_tuple_39ed7<i32>> =
    in_place_type_t::<__Cr_tuple_39ed7<i32>> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_tuple_array_i32_4: in_place_type_t<tuple_array_i32_4> =
    in_place_type_t::<tuple_array_i32_4> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_d255: in_place_type_t<tuple_array_Simd128_4_a123> =
    in_place_type_t::<tuple_array_Simd128_4_a123> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_tuple_list_CopyableAny: in_place_type_t<__Cr_tuple_39ed7<list_CopyableAny>> =
    in_place_type_t::<__Cr_tuple_39ed7<list_CopyableAny>> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_tuple_list_i32_list_i32: in_place_type_t<tuple_list_i32_list_i32> =
    in_place_type_t::<tuple_list_i32_list_i32> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_1139: in_place_type_t<tuple_fff1> =
    in_place_type_t::<tuple_fff1> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_9997: in_place_type_t<__Cr_tuple_39ed7<list_tuple_string_CopyableAny>> =
    in_place_type_t::<__Cr_tuple_39ed7<list_tuple_string_CopyableAny>> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_e896: in_place_type_t<tuple_4b37> =
    in_place_type_t::<tuple_4b37> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_f7b2: in_place_type_t<tuple_7018> =
    in_place_type_t::<tuple_7018> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_3cdb: in_place_type_t<__Cr_tuple_39ed7<list_c801>> =
    in_place_type_t::<__Cr_tuple_39ed7<list_c801>> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_7c9d: in_place_type_t<tuple_5bd2> =
    in_place_type_t::<tuple_5bd2> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_5bb1: in_place_type_t<__Cr_tuple_39ed7<list_24c3>> =
    in_place_type_t::<__Cr_tuple_39ed7<list_24c3>> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_tuple_set_i32_set_i32: in_place_type_t<tuple_set_i32_set_i32> =
    in_place_type_t::<tuple_set_i32_set_i32> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_tuple_string_CopyableAny: in_place_type_t<tuple_string_CopyableAny> =
    in_place_type_t::<tuple_string_CopyableAny> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_tuple_string_string: in_place_type_t<tuple_string_string> =
    in_place_type_t::<tuple_string_string> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_tuple_string_Flags_vector_u8: in_place_type_t<tuple_string_Flags_vector_u8> =
    in_place_type_t::<tuple_string_Flags_vector_u8> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_tuple_string_Flags_vector_u16: in_place_type_t<tuple_string_Flags_vector_u16> =
    in_place_type_t::<tuple_string_Flags_vector_u16> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_tuple_string: in_place_type_t_tuple_string =
    in_place_type_t_tuple_string { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_e386: in_place_type_t<tuple_8356> =
    in_place_type_t::<tuple_8356> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_tuple_tuple_CopyableAny: in_place_type_t_tuple_tuple_CopyableAny =
    in_place_type_t_tuple_tuple_CopyableAny { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_dbc8: in_place_type_t_c315 = in_place_type_t_c315 { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_8e0e: in_place_type_t<__Cr_tuple_39ed7<tuple_fff1>> =
    in_place_type_t::<__Cr_tuple_39ed7<tuple_fff1>> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_bd7b: in_place_type_t<__Cr_tuple_39ed7<tuple_f893>> =
    in_place_type_t::<__Cr_tuple_39ed7<tuple_f893>> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_e946: in_place_type_t<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>> =
    in_place_type_t::<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>> {
        _empty: 0,
        _of: std::marker::PhantomData,
    };

pub const in_place_type_6946: in_place_type_t<tuple_7caf> =
    in_place_type_t::<tuple_7caf> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_a044: in_place_type_t<__Cr_tuple_39ed7<variant_09ab>> =
    in_place_type_t::<__Cr_tuple_39ed7<variant_09ab>> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_dcff: in_place_type_t<tuple_d73d> =
    in_place_type_t::<tuple_d73d> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_25dc: in_place_type_t<tuple_f893> =
    in_place_type_t::<tuple_f893> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_tuple_variant_Flag_Flag: in_place_type_t<__Cr_tuple_39ed7<variant_ExitCodeT_SignalT>> =
    in_place_type_t::<__Cr_tuple_39ed7<variant_ExitCodeT_SignalT>> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_tuple_vector_i32_i32: in_place_type_t<tuple_vector_i32_i32> =
    in_place_type_t::<tuple_vector_i32_i32> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_tuple_vector_Module: in_place_type_t<__Cr_tuple_39ed7<vector_Module>> =
    in_place_type_t::<__Cr_tuple_39ed7<vector_Module>> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_tuple_u8_ElementOfImplCorpusType: in_place_type_t<tuple_u8_ElementOfImplCorpusType> =
    in_place_type_t::<tuple_u8_ElementOfImplCorpusType> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_tuple_u32: in_place_type_t<__Cr_tuple_39ed7<u32>> =
    in_place_type_t::<__Cr_tuple_39ed7<u32>> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_tuple_ModuleGraphSpec: in_place_type_t<__Cr_tuple_39ed7<ModuleGraphSpec>> =
    in_place_type_t::<__Cr_tuple_39ed7<ModuleGraphSpec>> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_6f27: in_place_type_t<tuple_WasmOpcode_7741> =
    in_place_type_t::<tuple_WasmOpcode_7741> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_tuple_WasmOpcode_Float32_Float32: in_place_type_t<tuple_WasmOpcode_Float32_Float32> =
    in_place_type_t::<tuple_WasmOpcode_Float32_Float32> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_tuple_WasmOpcode_Float32: in_place_type_t<tuple_WasmOpcode_Float32> =
    in_place_type_t::<tuple_WasmOpcode_Float32> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_5913: in_place_type_t<tuple_WasmOpcode_ca5a> =
    in_place_type_t::<tuple_WasmOpcode_ca5a> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_381f: in_place_type_t<tuple_WasmOpcode_913c> =
    in_place_type_t::<tuple_WasmOpcode_913c> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_c630: in_place_type_t<tuple_WasmOpcode_25df> =
    in_place_type_t::<tuple_WasmOpcode_25df> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_b9bc: in_place_type_t<variant_i8_ElementOfImplCorpusType> =
    in_place_type_t::<variant_i8_ElementOfImplCorpusType> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_a8c9: in_place_type_t<variant_CopyableAny_dc04> =
    in_place_type_t::<variant_CopyableAny_dc04> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_392f: in_place_type_t<variant_CopyableAny_f486> =
    in_place_type_t::<variant_CopyableAny_f486> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_600c: in_place_type_t<variant_ede0> =
    in_place_type_t::<variant_ede0> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_28c6: in_place_type_t<variant_ElementOfImplCorpusType_i32> =
    in_place_type_t::<variant_ElementOfImplCorpusType_i32> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_1757: in_place_type_t<variant_d3fa> =
    in_place_type_t::<variant_d3fa> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_0ba5: in_place_type_t<variant_e1d0> =
    in_place_type_t::<variant_e1d0> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_a56a: in_place_type_t<variant_ElementOfImplCorpusType_u32> =
    in_place_type_t::<variant_ElementOfImplCorpusType_u32> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_343c: in_place_type_t<variant_09ab> =
    in_place_type_t::<variant_09ab> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_708f: in_place_type_t<variant_00fe> =
    in_place_type_t::<variant_00fe> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_157c: in_place_type_t<variant_37e9> =
    in_place_type_t::<variant_37e9> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_c718: in_place_type_t<variant_1f78> =
    in_place_type_t::<variant_1f78> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_variant_Flag_Flag: in_place_type_t<variant_ExitCodeT_SignalT> =
    in_place_type_t::<variant_ExitCodeT_SignalT> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_variant_GenericKind_u32: in_place_type_t<variant_GenericKind_u32> =
    in_place_type_t::<variant_GenericKind_u32> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_0cc5: in_place_type_t<variant_FunctionType_a37b> =
    in_place_type_t::<variant_FunctionType_a37b> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_variant_NumType_RefType: in_place_type_t<variant_NumType_RefType> =
    in_place_type_t::<variant_NumType_RefType> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_vector_Value: in_place_type_t<__Cr_vector_Value_e452e> =
    in_place_type_t::<__Cr_vector_Value_e452e> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_vector_Edge: in_place_type_t<__Cr_vector_Edge_d92ad> =
    in_place_type_t::<__Cr_vector_Edge_d92ad> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_vector_i32: in_place_type_t<vector_i32> =
    in_place_type_t::<vector_i32> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_vector_u8: in_place_type_t<vector_JsType> =
    in_place_type_t::<vector_JsType> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_vector_u16: in_place_type_t<vector_u16> =
    in_place_type_t::<vector_u16> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_vector_DriverActionSpec: in_place_type_t<vector_DriverActionSpec> =
    in_place_type_t::<vector_DriverActionSpec> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_vector_EdgeSpec: in_place_type_t<vector_EdgeSpec> =
    in_place_type_t::<vector_EdgeSpec> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_vector_SourceModuleSpec: in_place_type_t<vector_SourceModuleSpec> =
    in_place_type_t::<vector_SourceModuleSpec> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_vector_StmtSpec: in_place_type_t<vector_StmtSpec> =
    in_place_type_t::<vector_StmtSpec> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_vector_SyntheticModuleKind: in_place_type_t<vector_JsType> =
    in_place_type_t::<vector_JsType> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_vector_FuzzBinopOp: in_place_type_t<vector_FuzzBinopOp> =
    in_place_type_t::<vector_FuzzBinopOp> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_vector_FieldType: in_place_type_t<vector_FieldType> =
    in_place_type_t::<vector_FieldType> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_vector_Module: in_place_type_t<vector_Module> =
    in_place_type_t::<vector_Module> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_vector_RecursionGroup: in_place_type_t<vector_RecursionGroup> =
    in_place_type_t::<vector_RecursionGroup> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_vector_SubType: in_place_type_t<vector_SubType> =
    in_place_type_t::<vector_SubType> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_vector_ValType: in_place_type_t<vector_ValType> =
    in_place_type_t::<vector_ValType> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_u8: in_place_type_t<u8> = in_place_type_t::<u8> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_u32: in_place_type_t<u32> = in_place_type_t::<u32> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_u16: in_place_type_t<u16> = in_place_type_t::<u16> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_DefaultExportKind: in_place_type_t<u8> =
    in_place_type_t::<u8> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_DriverActionKind: in_place_type_t<u8> =
    in_place_type_t::<u8> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_DriverActionSpec: in_place_type_t<DriverActionSpec> =
    in_place_type_t::<DriverActionSpec> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_EdgeKind: in_place_type_t<u8> =
    in_place_type_t::<u8> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_EdgeSpec: in_place_type_t<EdgeSpec> =
    in_place_type_t::<EdgeSpec> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_ModuleGraphSpec: in_place_type_t<ModuleGraphSpec> =
    in_place_type_t::<ModuleGraphSpec> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_OpKind: in_place_type_t<u8> =
    in_place_type_t::<u8> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_SourceModuleSpec: in_place_type_t<SourceModuleSpec> =
    in_place_type_t::<SourceModuleSpec> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_StmtSpec: in_place_type_t<StmtSpec> =
    in_place_type_t::<StmtSpec> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_SyntheticModuleKind: in_place_type_t<u8> =
    in_place_type_t::<u8> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_ThenExportSpec: in_place_type_t<ThenExportSpec> =
    in_place_type_t::<ThenExportSpec> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_ThenSettleKind: in_place_type_t<u8> =
    in_place_type_t::<u8> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_WrapperKind: in_place_type_t<u8> =
    in_place_type_t::<u8> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_Flags: in_place_type_t<Flags<i32>> =
    in_place_type_t::<Flags<i32>> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_SharedFlag: in_place_type_t_SharedFlag =
    in_place_type_t_SharedFlag { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_Float32: in_place_type_t<Float32> =
    in_place_type_t::<Float32> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_Simd128: in_place_type_t<Simd128> =
    in_place_type_t::<Simd128> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_Flag: in_place_type_t<i32> =
    in_place_type_t::<i32> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_FuzzBinopOp: in_place_type_t<FuzzBinopOp> =
    in_place_type_t::<FuzzBinopOp> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_FuzzExtMulPairwiseTree: in_place_type_t<FuzzExtMulPairwiseTree> =
    in_place_type_t::<FuzzExtMulPairwiseTree> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_GenericKind: in_place_type_t<u32> =
    in_place_type_t::<u32> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_Nullability: in_place_type_t<bool> =
    in_place_type_t::<bool> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_ValueType: in_place_type_t<ValueType> =
    in_place_type_t::<ValueType> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_WasmOpcode: in_place_type_t<u32> =
    in_place_type_t::<u32> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_ArrayType: in_place_type_t<ArrayType> =
    in_place_type_t::<ArrayType> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_FieldType: in_place_type_t<FieldType> =
    in_place_type_t::<FieldType> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_FunctionType: in_place_type_t<FunctionType> =
    in_place_type_t::<FunctionType> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_Module: in_place_type_t<Module> =
    in_place_type_t::<Module> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_NumType: in_place_type_t<NumType> =
    in_place_type_t::<NumType> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_RecursionGroup: in_place_type_t<RecursionGroup> =
    in_place_type_t::<RecursionGroup> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_RefType: in_place_type_t<RefType> =
    in_place_type_t::<RefType> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_StructType: in_place_type_t<StructType> =
    in_place_type_t::<StructType> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_SubType: in_place_type_t<SubType> =
    in_place_type_t::<SubType> { _empty: 0, _of: std::marker::PhantomData };

pub const in_place_type_ValType: in_place_type_t<ValType> =
    in_place_type_t::<ValType> { _empty: 0, _of: std::marker::PhantomData };

pub static in_place_index_0_: rt::Const<in_place_index_t<0>> = rt::Const::new(in_place_index_0);

pub static in_place_index_1_: rt::Const<in_place_index_t<1>> = rt::Const::new(in_place_index_1);

pub static in_place_index_2_: rt::Const<in_place_index_t<2>> = rt::Const::new(in_place_index_2);

pub static in_place_index_3_: rt::Const<in_place_index_t<3>> = rt::Const::new(in_place_index_3);

pub const in_place_index_4: in_place_index_t<4> = in_place_index_t::<4> { _empty: 0 };
