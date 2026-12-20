//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/in_place.h

use crate::src::copies::lib::__utility::in_place::{
    in_place_index_0, in_place_index_1, in_place_index_2, in_place_index_3, in_place_index_t_0, in_place_index_t_1,
    in_place_index_t_2, in_place_index_t_3,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_Value {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_bool {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_i8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_Domain_Value {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_CopyableAny {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_ElementOfImplCorpusType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_ASTNode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_array_i32_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_array_u8_16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_array_Simd128_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_array_Simd128_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_array_Simd128_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_list_CopyableAny {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_list_ElementOfImplCorpusType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_list_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_list_tuple_i8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_009a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_4861 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_3ab1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_list_tuple_string_CopyableAny {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_4899 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_b588 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_9ac3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_03f1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_bbf7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_53a7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_map_string_Value {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_pair_string_Value {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_set_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_tuple_bool {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_tuple_i8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_tuple_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_14dc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_be88 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_tuple_CopyableAny_CopyableAny {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_tuple_CopyableAny {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_1f9c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_5828 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_92c8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_c425 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_ddc0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_ac16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_812b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_0f96 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_26d8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_tuple_ElementOfImplCorpusType_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_tuple_ElementOfImplCorpusType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_afbf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_tuple_i32_i32_tuple_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_tuple_i32_i32_vector_u8_bool {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_tuple_i32_i32_vector_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_tuple_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_tuple_array_i32_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_a51e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_tuple_list_CopyableAny {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_tuple_list_i32_list_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_5d7d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_f8d8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_c424 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_47f6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_173a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_606f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_3bab {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_tuple_set_i32_set_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_tuple_string_CopyableAny {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_tuple_string_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_tuple_string_Flags_vector_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_tuple_string_Flags_vector_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_tuple_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_c284 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_tuple_tuple_CopyableAny {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_c315 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_5fe3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_b38a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_8542 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_2740 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_6cb7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_29d2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_42c2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_tuple_variant_Flag_Flag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_tuple_vector_i32_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_tuple_vector_Module {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_tuple_u8_ElementOfImplCorpusType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_tuple_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_tuple_ModuleGraphSpec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_90db {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_tuple_WasmOpcode_Float32_Float32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_tuple_WasmOpcode_Float32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_df41 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_9992 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_5ef8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_ace7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_263f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_2c25 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_6a1d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_8362 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_312a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_bb12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_ad93 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_1991 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_c91b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_b6ab {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_af59 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_variant_Flag_Flag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_variant_GenericKind_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_d060 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_variant_NumType_RefType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_vector_Value {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_vector_Edge {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_vector_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_vector_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_vector_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_vector_DriverActionSpec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_vector_EdgeSpec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_vector_SourceModuleSpec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_vector_StmtSpec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_vector_SyntheticModuleKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_vector_FuzzBinopOp {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_vector_FieldType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_vector_Module {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_vector_RecursionGroup {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_vector_SubType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_vector_ValType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_DefaultExportKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_DriverActionKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_DriverActionSpec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_EdgeKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_EdgeSpec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_ModuleGraphSpec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_OpKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_SourceModuleSpec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_StmtSpec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_SyntheticModuleKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_ThenExportSpec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_ThenSettleKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_WrapperKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_Flags {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_SharedFlag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_Float32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_Simd128 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_Flag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_FuzzBinopOp {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_FuzzExtMulPairwiseTree {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_GenericKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_Nullability {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_ValueType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_WasmOpcode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_ArrayType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_FieldType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_FunctionType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_Module {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_NumType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_RecursionGroup {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_RefType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_StructType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_SubType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t_ValType {
    pub _empty: u8,
}

pub const in_place_type_Value: in_place_type_t_Value = in_place_type_t_Value { _empty: 0 };

pub const in_place_type_bool: in_place_type_t_bool = in_place_type_t_bool { _empty: 0 };

pub const in_place_type_i8: in_place_type_t_i8 = in_place_type_t_i8 { _empty: 0 };

pub const in_place_type_f64: in_place_type_t_f64 = in_place_type_t_f64 { _empty: 0 };

pub const in_place_type_Domain_Value: in_place_type_t_Domain_Value = in_place_type_t_Domain_Value { _empty: 0 };

pub const in_place_type_CopyableAny: in_place_type_t_CopyableAny = in_place_type_t_CopyableAny { _empty: 0 };

pub const in_place_type_ElementOfImplCorpusType: in_place_type_t_ElementOfImplCorpusType =
    in_place_type_t_ElementOfImplCorpusType { _empty: 0 };

pub const in_place_type_ASTNode: in_place_type_t_ASTNode = in_place_type_t_ASTNode { _empty: 0 };

pub const in_place_type_i32: in_place_type_t_i32 = in_place_type_t_i32 { _empty: 0 };

pub const in_place_type_array_i32_4: in_place_type_t_array_i32_4 = in_place_type_t_array_i32_4 { _empty: 0 };

pub const in_place_type_array_u8_16: in_place_type_t_array_u8_16 = in_place_type_t_array_u8_16 { _empty: 0 };

pub const in_place_type_array_Simd128_2: in_place_type_t_array_Simd128_2 =
    in_place_type_t_array_Simd128_2 { _empty: 0 };

pub const in_place_type_array_Simd128_3: in_place_type_t_array_Simd128_3 =
    in_place_type_t_array_Simd128_3 { _empty: 0 };

pub const in_place_type_array_Simd128_4: in_place_type_t_array_Simd128_4 =
    in_place_type_t_array_Simd128_4 { _empty: 0 };

pub const in_place_type_list_CopyableAny: in_place_type_t_list_CopyableAny =
    in_place_type_t_list_CopyableAny { _empty: 0 };

pub const in_place_type_list_ElementOfImplCorpusType: in_place_type_t_list_ElementOfImplCorpusType =
    in_place_type_t_list_ElementOfImplCorpusType { _empty: 0 };

pub const in_place_type_list_i32: in_place_type_t_list_i32 = in_place_type_t_list_i32 { _empty: 0 };

pub const in_place_type_list_tuple_i8: in_place_type_t_list_tuple_i8 = in_place_type_t_list_tuple_i8 { _empty: 0 };

pub const in_place_type_12fd: in_place_type_t_009a = in_place_type_t_009a { _empty: 0 };

pub const in_place_type_ea30: in_place_type_t_4861 = in_place_type_t_4861 { _empty: 0 };

pub const in_place_type_8b3d: in_place_type_t_3ab1 = in_place_type_t_3ab1 { _empty: 0 };

pub const in_place_type_list_tuple_string_CopyableAny: in_place_type_t_list_tuple_string_CopyableAny =
    in_place_type_t_list_tuple_string_CopyableAny { _empty: 0 };

pub const in_place_type_edb8: in_place_type_t_4899 = in_place_type_t_4899 { _empty: 0 };

pub const in_place_type_0132: in_place_type_t_b588 = in_place_type_t_b588 { _empty: 0 };

pub const in_place_type_fcc6: in_place_type_t_9ac3 = in_place_type_t_9ac3 { _empty: 0 };

pub const in_place_type_a93f: in_place_type_t_03f1 = in_place_type_t_03f1 { _empty: 0 };

pub const in_place_type_1ea2: in_place_type_t_bbf7 = in_place_type_t_bbf7 { _empty: 0 };

pub const in_place_type_5c3d: in_place_type_t_53a7 = in_place_type_t_53a7 { _empty: 0 };

pub const in_place_type_map_string_Value: in_place_type_t_map_string_Value =
    in_place_type_t_map_string_Value { _empty: 0 };

pub const in_place_type_pair_string_Value: in_place_type_t_pair_string_Value =
    in_place_type_t_pair_string_Value { _empty: 0 };

pub const in_place_type_set_i32: in_place_type_t_set_i32 = in_place_type_t_set_i32 { _empty: 0 };

pub const in_place_type_string: in_place_type_t_string = in_place_type_t_string { _empty: 0 };

pub const in_place_type_tuple_bool: in_place_type_t_tuple_bool = in_place_type_t_tuple_bool { _empty: 0 };

pub const in_place_type_tuple_i8: in_place_type_t_tuple_i8 = in_place_type_t_tuple_i8 { _empty: 0 };

pub const in_place_type_tuple_f64: in_place_type_t_tuple_f64 = in_place_type_t_tuple_f64 { _empty: 0 };

pub const in_place_type_7b90: in_place_type_t_14dc = in_place_type_t_14dc { _empty: 0 };

pub const in_place_type_c9b2: in_place_type_t_be88 = in_place_type_t_be88 { _empty: 0 };

pub const in_place_type_tuple_CopyableAny_CopyableAny: in_place_type_t_tuple_CopyableAny_CopyableAny =
    in_place_type_t_tuple_CopyableAny_CopyableAny { _empty: 0 };

pub const in_place_type_tuple_CopyableAny: in_place_type_t_tuple_CopyableAny =
    in_place_type_t_tuple_CopyableAny { _empty: 0 };

pub const in_place_type_559d: in_place_type_t_1f9c = in_place_type_t_1f9c { _empty: 0 };

pub const in_place_type_998f: in_place_type_t_5828 = in_place_type_t_5828 { _empty: 0 };

pub const in_place_type_3f23: in_place_type_t_92c8 = in_place_type_t_92c8 { _empty: 0 };

pub const in_place_type_ffa4: in_place_type_t_c425 = in_place_type_t_c425 { _empty: 0 };

pub const in_place_type_6778: in_place_type_t_ddc0 = in_place_type_t_ddc0 { _empty: 0 };

pub const in_place_type_b9e9: in_place_type_t_ac16 = in_place_type_t_ac16 { _empty: 0 };

pub const in_place_type_3706: in_place_type_t_812b = in_place_type_t_812b { _empty: 0 };

pub const in_place_type_9e58: in_place_type_t_0f96 = in_place_type_t_0f96 { _empty: 0 };

pub const in_place_type_79ab: in_place_type_t_26d8 = in_place_type_t_26d8 { _empty: 0 };

pub const in_place_type_tuple_ElementOfImplCorpusType_u8: in_place_type_t_tuple_ElementOfImplCorpusType_u8 =
    in_place_type_t_tuple_ElementOfImplCorpusType_u8 { _empty: 0 };

pub const in_place_type_tuple_ElementOfImplCorpusType: in_place_type_t_tuple_ElementOfImplCorpusType =
    in_place_type_t_tuple_ElementOfImplCorpusType { _empty: 0 };

pub const in_place_type_3d91: in_place_type_t_afbf = in_place_type_t_afbf { _empty: 0 };

pub const in_place_type_tuple_i32_i32_tuple_i32: in_place_type_t_tuple_i32_i32_tuple_i32 =
    in_place_type_t_tuple_i32_i32_tuple_i32 { _empty: 0 };

pub const in_place_type_tuple_i32_i32_vector_u8_bool: in_place_type_t_tuple_i32_i32_vector_u8_bool =
    in_place_type_t_tuple_i32_i32_vector_u8_bool { _empty: 0 };

pub const in_place_type_tuple_i32_i32_vector_u8: in_place_type_t_tuple_i32_i32_vector_u8 =
    in_place_type_t_tuple_i32_i32_vector_u8 { _empty: 0 };

pub const in_place_type_tuple_i32: in_place_type_t_tuple_i32 = in_place_type_t_tuple_i32 { _empty: 0 };

pub const in_place_type_tuple_array_i32_4: in_place_type_t_tuple_array_i32_4 =
    in_place_type_t_tuple_array_i32_4 { _empty: 0 };

pub const in_place_type_d255: in_place_type_t_a51e = in_place_type_t_a51e { _empty: 0 };

pub const in_place_type_tuple_list_CopyableAny: in_place_type_t_tuple_list_CopyableAny =
    in_place_type_t_tuple_list_CopyableAny { _empty: 0 };

pub const in_place_type_tuple_list_i32_list_i32: in_place_type_t_tuple_list_i32_list_i32 =
    in_place_type_t_tuple_list_i32_list_i32 { _empty: 0 };

pub const in_place_type_1139: in_place_type_t_5d7d = in_place_type_t_5d7d { _empty: 0 };

pub const in_place_type_9997: in_place_type_t_f8d8 = in_place_type_t_f8d8 { _empty: 0 };

pub const in_place_type_e896: in_place_type_t_c424 = in_place_type_t_c424 { _empty: 0 };

pub const in_place_type_f7b2: in_place_type_t_47f6 = in_place_type_t_47f6 { _empty: 0 };

pub const in_place_type_3cdb: in_place_type_t_173a = in_place_type_t_173a { _empty: 0 };

pub const in_place_type_7c9d: in_place_type_t_606f = in_place_type_t_606f { _empty: 0 };

pub const in_place_type_5bb1: in_place_type_t_3bab = in_place_type_t_3bab { _empty: 0 };

pub const in_place_type_tuple_set_i32_set_i32: in_place_type_t_tuple_set_i32_set_i32 =
    in_place_type_t_tuple_set_i32_set_i32 { _empty: 0 };

pub const in_place_type_tuple_string_CopyableAny: in_place_type_t_tuple_string_CopyableAny =
    in_place_type_t_tuple_string_CopyableAny { _empty: 0 };

pub const in_place_type_tuple_string_string: in_place_type_t_tuple_string_string =
    in_place_type_t_tuple_string_string { _empty: 0 };

pub const in_place_type_tuple_string_Flags_vector_u8: in_place_type_t_tuple_string_Flags_vector_u8 =
    in_place_type_t_tuple_string_Flags_vector_u8 { _empty: 0 };

pub const in_place_type_tuple_string_Flags_vector_u16: in_place_type_t_tuple_string_Flags_vector_u16 =
    in_place_type_t_tuple_string_Flags_vector_u16 { _empty: 0 };

pub const in_place_type_tuple_string: in_place_type_t_tuple_string = in_place_type_t_tuple_string { _empty: 0 };

pub const in_place_type_e386: in_place_type_t_c284 = in_place_type_t_c284 { _empty: 0 };

pub const in_place_type_tuple_tuple_CopyableAny: in_place_type_t_tuple_tuple_CopyableAny =
    in_place_type_t_tuple_tuple_CopyableAny { _empty: 0 };

pub const in_place_type_dbc8: in_place_type_t_c315 = in_place_type_t_c315 { _empty: 0 };

pub const in_place_type_8e0e: in_place_type_t_5fe3 = in_place_type_t_5fe3 { _empty: 0 };

pub const in_place_type_bd7b: in_place_type_t_b38a = in_place_type_t_b38a { _empty: 0 };

pub const in_place_type_e946: in_place_type_t_8542 = in_place_type_t_8542 { _empty: 0 };

pub const in_place_type_6946: in_place_type_t_2740 = in_place_type_t_2740 { _empty: 0 };

pub const in_place_type_a044: in_place_type_t_6cb7 = in_place_type_t_6cb7 { _empty: 0 };

pub const in_place_type_dcff: in_place_type_t_29d2 = in_place_type_t_29d2 { _empty: 0 };

pub const in_place_type_25dc: in_place_type_t_42c2 = in_place_type_t_42c2 { _empty: 0 };

pub const in_place_type_tuple_variant_Flag_Flag: in_place_type_t_tuple_variant_Flag_Flag =
    in_place_type_t_tuple_variant_Flag_Flag { _empty: 0 };

pub const in_place_type_tuple_vector_i32_i32: in_place_type_t_tuple_vector_i32_i32 =
    in_place_type_t_tuple_vector_i32_i32 { _empty: 0 };

pub const in_place_type_tuple_vector_Module: in_place_type_t_tuple_vector_Module =
    in_place_type_t_tuple_vector_Module { _empty: 0 };

pub const in_place_type_tuple_u8_ElementOfImplCorpusType: in_place_type_t_tuple_u8_ElementOfImplCorpusType =
    in_place_type_t_tuple_u8_ElementOfImplCorpusType { _empty: 0 };

pub const in_place_type_tuple_u32: in_place_type_t_tuple_u32 = in_place_type_t_tuple_u32 { _empty: 0 };

pub const in_place_type_tuple_ModuleGraphSpec: in_place_type_t_tuple_ModuleGraphSpec =
    in_place_type_t_tuple_ModuleGraphSpec { _empty: 0 };

pub const in_place_type_6f27: in_place_type_t_90db = in_place_type_t_90db { _empty: 0 };

pub const in_place_type_tuple_WasmOpcode_Float32_Float32: in_place_type_t_tuple_WasmOpcode_Float32_Float32 =
    in_place_type_t_tuple_WasmOpcode_Float32_Float32 { _empty: 0 };

pub const in_place_type_tuple_WasmOpcode_Float32: in_place_type_t_tuple_WasmOpcode_Float32 =
    in_place_type_t_tuple_WasmOpcode_Float32 { _empty: 0 };

pub const in_place_type_5913: in_place_type_t_df41 = in_place_type_t_df41 { _empty: 0 };

pub const in_place_type_381f: in_place_type_t_9992 = in_place_type_t_9992 { _empty: 0 };

pub const in_place_type_c630: in_place_type_t_5ef8 = in_place_type_t_5ef8 { _empty: 0 };

pub const in_place_type_b9bc: in_place_type_t_ace7 = in_place_type_t_ace7 { _empty: 0 };

pub const in_place_type_a8c9: in_place_type_t_263f = in_place_type_t_263f { _empty: 0 };

pub const in_place_type_392f: in_place_type_t_2c25 = in_place_type_t_2c25 { _empty: 0 };

pub const in_place_type_600c: in_place_type_t_6a1d = in_place_type_t_6a1d { _empty: 0 };

pub const in_place_type_28c6: in_place_type_t_8362 = in_place_type_t_8362 { _empty: 0 };

pub const in_place_type_1757: in_place_type_t_312a = in_place_type_t_312a { _empty: 0 };

pub const in_place_type_0ba5: in_place_type_t_bb12 = in_place_type_t_bb12 { _empty: 0 };

pub const in_place_type_a56a: in_place_type_t_ad93 = in_place_type_t_ad93 { _empty: 0 };

pub const in_place_type_343c: in_place_type_t_1991 = in_place_type_t_1991 { _empty: 0 };

pub const in_place_type_708f: in_place_type_t_c91b = in_place_type_t_c91b { _empty: 0 };

pub const in_place_type_157c: in_place_type_t_b6ab = in_place_type_t_b6ab { _empty: 0 };

pub const in_place_type_c718: in_place_type_t_af59 = in_place_type_t_af59 { _empty: 0 };

pub const in_place_type_variant_Flag_Flag: in_place_type_t_variant_Flag_Flag =
    in_place_type_t_variant_Flag_Flag { _empty: 0 };

pub const in_place_type_variant_GenericKind_u32: in_place_type_t_variant_GenericKind_u32 =
    in_place_type_t_variant_GenericKind_u32 { _empty: 0 };

pub const in_place_type_0cc5: in_place_type_t_d060 = in_place_type_t_d060 { _empty: 0 };

pub const in_place_type_variant_NumType_RefType: in_place_type_t_variant_NumType_RefType =
    in_place_type_t_variant_NumType_RefType { _empty: 0 };

pub const in_place_type_vector_Value: in_place_type_t_vector_Value = in_place_type_t_vector_Value { _empty: 0 };

pub const in_place_type_vector_Edge: in_place_type_t_vector_Edge = in_place_type_t_vector_Edge { _empty: 0 };

pub const in_place_type_vector_i32: in_place_type_t_vector_i32 = in_place_type_t_vector_i32 { _empty: 0 };

pub const in_place_type_vector_u8: in_place_type_t_vector_u8 = in_place_type_t_vector_u8 { _empty: 0 };

pub const in_place_type_vector_u16: in_place_type_t_vector_u16 = in_place_type_t_vector_u16 { _empty: 0 };

pub const in_place_type_vector_DriverActionSpec: in_place_type_t_vector_DriverActionSpec =
    in_place_type_t_vector_DriverActionSpec { _empty: 0 };

pub const in_place_type_vector_EdgeSpec: in_place_type_t_vector_EdgeSpec =
    in_place_type_t_vector_EdgeSpec { _empty: 0 };

pub const in_place_type_vector_SourceModuleSpec: in_place_type_t_vector_SourceModuleSpec =
    in_place_type_t_vector_SourceModuleSpec { _empty: 0 };

pub const in_place_type_vector_StmtSpec: in_place_type_t_vector_StmtSpec =
    in_place_type_t_vector_StmtSpec { _empty: 0 };

pub const in_place_type_vector_SyntheticModuleKind: in_place_type_t_vector_SyntheticModuleKind =
    in_place_type_t_vector_SyntheticModuleKind { _empty: 0 };

pub const in_place_type_vector_FuzzBinopOp: in_place_type_t_vector_FuzzBinopOp =
    in_place_type_t_vector_FuzzBinopOp { _empty: 0 };

pub const in_place_type_vector_FieldType: in_place_type_t_vector_FieldType =
    in_place_type_t_vector_FieldType { _empty: 0 };

pub const in_place_type_vector_Module: in_place_type_t_vector_Module = in_place_type_t_vector_Module { _empty: 0 };

pub const in_place_type_vector_RecursionGroup: in_place_type_t_vector_RecursionGroup =
    in_place_type_t_vector_RecursionGroup { _empty: 0 };

pub const in_place_type_vector_SubType: in_place_type_t_vector_SubType = in_place_type_t_vector_SubType { _empty: 0 };

pub const in_place_type_vector_ValType: in_place_type_t_vector_ValType = in_place_type_t_vector_ValType { _empty: 0 };

pub const in_place_type_u8: in_place_type_t_u8 = in_place_type_t_u8 { _empty: 0 };

pub const in_place_type_u32: in_place_type_t_u32 = in_place_type_t_u32 { _empty: 0 };

pub const in_place_type_u16: in_place_type_t_u16 = in_place_type_t_u16 { _empty: 0 };

pub const in_place_type_DefaultExportKind: in_place_type_t_DefaultExportKind =
    in_place_type_t_DefaultExportKind { _empty: 0 };

pub const in_place_type_DriverActionKind: in_place_type_t_DriverActionKind =
    in_place_type_t_DriverActionKind { _empty: 0 };

pub const in_place_type_DriverActionSpec: in_place_type_t_DriverActionSpec =
    in_place_type_t_DriverActionSpec { _empty: 0 };

pub const in_place_type_EdgeKind: in_place_type_t_EdgeKind = in_place_type_t_EdgeKind { _empty: 0 };

pub const in_place_type_EdgeSpec: in_place_type_t_EdgeSpec = in_place_type_t_EdgeSpec { _empty: 0 };

pub const in_place_type_ModuleGraphSpec: in_place_type_t_ModuleGraphSpec =
    in_place_type_t_ModuleGraphSpec { _empty: 0 };

pub const in_place_type_OpKind: in_place_type_t_OpKind = in_place_type_t_OpKind { _empty: 0 };

pub const in_place_type_SourceModuleSpec: in_place_type_t_SourceModuleSpec =
    in_place_type_t_SourceModuleSpec { _empty: 0 };

pub const in_place_type_StmtSpec: in_place_type_t_StmtSpec = in_place_type_t_StmtSpec { _empty: 0 };

pub const in_place_type_SyntheticModuleKind: in_place_type_t_SyntheticModuleKind =
    in_place_type_t_SyntheticModuleKind { _empty: 0 };

pub const in_place_type_ThenExportSpec: in_place_type_t_ThenExportSpec = in_place_type_t_ThenExportSpec { _empty: 0 };

pub const in_place_type_ThenSettleKind: in_place_type_t_ThenSettleKind = in_place_type_t_ThenSettleKind { _empty: 0 };

pub const in_place_type_WrapperKind: in_place_type_t_WrapperKind = in_place_type_t_WrapperKind { _empty: 0 };

pub const in_place_type_Flags: in_place_type_t_Flags = in_place_type_t_Flags { _empty: 0 };

pub const in_place_type_SharedFlag: in_place_type_t_SharedFlag = in_place_type_t_SharedFlag { _empty: 0 };

pub const in_place_type_Float32: in_place_type_t_Float32 = in_place_type_t_Float32 { _empty: 0 };

pub const in_place_type_Simd128: in_place_type_t_Simd128 = in_place_type_t_Simd128 { _empty: 0 };

pub const in_place_type_Flag: in_place_type_t_Flag = in_place_type_t_Flag { _empty: 0 };

pub const in_place_type_FuzzBinopOp: in_place_type_t_FuzzBinopOp = in_place_type_t_FuzzBinopOp { _empty: 0 };

pub const in_place_type_FuzzExtMulPairwiseTree: in_place_type_t_FuzzExtMulPairwiseTree =
    in_place_type_t_FuzzExtMulPairwiseTree { _empty: 0 };

pub const in_place_type_GenericKind: in_place_type_t_GenericKind = in_place_type_t_GenericKind { _empty: 0 };

pub const in_place_type_Nullability: in_place_type_t_Nullability = in_place_type_t_Nullability { _empty: 0 };

pub const in_place_type_ValueType: in_place_type_t_ValueType = in_place_type_t_ValueType { _empty: 0 };

pub const in_place_type_WasmOpcode: in_place_type_t_WasmOpcode = in_place_type_t_WasmOpcode { _empty: 0 };

pub const in_place_type_ArrayType: in_place_type_t_ArrayType = in_place_type_t_ArrayType { _empty: 0 };

pub const in_place_type_FieldType: in_place_type_t_FieldType = in_place_type_t_FieldType { _empty: 0 };

pub const in_place_type_FunctionType: in_place_type_t_FunctionType = in_place_type_t_FunctionType { _empty: 0 };

pub const in_place_type_Module: in_place_type_t_Module = in_place_type_t_Module { _empty: 0 };

pub const in_place_type_NumType: in_place_type_t_NumType = in_place_type_t_NumType { _empty: 0 };

pub const in_place_type_RecursionGroup: in_place_type_t_RecursionGroup = in_place_type_t_RecursionGroup { _empty: 0 };

pub const in_place_type_RefType: in_place_type_t_RefType = in_place_type_t_RefType { _empty: 0 };

pub const in_place_type_StructType: in_place_type_t_StructType = in_place_type_t_StructType { _empty: 0 };

pub const in_place_type_SubType: in_place_type_t_SubType = in_place_type_t_SubType { _empty: 0 };

pub const in_place_type_ValType: in_place_type_t_ValType = in_place_type_t_ValType { _empty: 0 };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_index_t_4 {
    pub _empty: u8,
}

pub static in_place_index_0_: rt::Const<in_place_index_t_0> = rt::Const::new(in_place_index_0);

pub static in_place_index_1_: rt::Const<in_place_index_t_1> = rt::Const::new(in_place_index_1);

pub static in_place_index_2_: rt::Const<in_place_index_t_2> = rt::Const::new(in_place_index_2);

pub static in_place_index_3_: rt::Const<in_place_index_t_3> = rt::Const::new(in_place_index_3);

pub const in_place_index_4: in_place_index_t_4 = in_place_index_t_4 { _empty: 0 };
