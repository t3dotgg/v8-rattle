//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/exchange.h

use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, DriverActionSpec, EdgeKind, EdgeSpec, OpKind, SourceModuleSpec, StmtSpec,
    SyntheticModuleKind, ThenSettleKind, WrapperKind,
};
use crate::include::v8_script::ScriptCompiler_FlexibleExternalSourceStream_Chunk;
use crate::lib::__utility::pair::pair_i32_i32;
use crate::lib::array::array_i32_4;
use crate::lib::json::value::Value;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::compiler::backend::instruction::{AllocatedOperand, ConstantOperand};
use crate::src::copies::lib::__vector::vector::{__Cr_vector_u16_afb8d, vector_i32};
use crate::src::copies::lib::array::array_u8_16;
use crate::src::copies::lib::tuple::{tuple_bool, tuple_i32, tuple_u32};
use crate::src::handles::handles::{Handle_HeapNumber, Handle_JSArray, Handle_JSObject};
use crate::src::regexp::regexp_flags::Flag;
use crate::src::wasm::value_type::{GenericKind, Nullability, ValueType};
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::unique_ptr_i32;
use crate::test_::unittests::copies::lib::__utility::pair::{
    pair_const_UseCounterFeature_i32, pair_f64_usize, pair_string_Regexp_ptr,
};
use crate::test_::unittests::copies::lib::list::{
    list_24c3, list_6dd3, list_98dd, list_CopyableAny, list_ElementOfImplCorpusType, list_c7b7, list_c801, list_db77,
    list_ff33, list_i32, list_tuple_ElementOfImplCorpusType_u8, list_tuple_i8, list_tuple_string_CopyableAny,
    list_tuple_u8_ElementOfImplCorpusType,
};
use crate::test_::unittests::copies::lib::tuple::{
    tuple_07ea, tuple_1705, tuple_225c, tuple_292b, tuple_44cc, tuple_4b37, tuple_59c5, tuple_59d1, tuple_5abf,
    tuple_5bd2, tuple_7018, tuple_7caf, tuple_8356, tuple_8365, tuple_8723, tuple_ASTNode_CopyableAny_CopyableAny,
    tuple_CopyableAny, tuple_CopyableAny_7dda, tuple_CopyableAny_CopyableAny, tuple_CopyableAny_aefe,
    tuple_ElementOfImplCorpusType, tuple_ElementOfImplCorpusType_u8, tuple_a178, tuple_array_i32_4, tuple_b38f,
    tuple_c20e, tuple_cefd, tuple_d73d, tuple_e895, tuple_f64, tuple_f893, tuple_fff1, tuple_i32_i32_tuple_i32,
    tuple_i32_i32_vector_u8, tuple_i32_i32_vector_u8_bool, tuple_i8, tuple_list_CopyableAny, tuple_list_i32_list_i32,
    tuple_list_tuple_string_CopyableAny, tuple_string, tuple_string_CopyableAny, tuple_string_string,
    tuple_tuple_CopyableAny, tuple_tuple_ElementOfImplCorpusType, tuple_u8_ElementOfImplCorpusType,
    tuple_variant_Flag_Flag, tuple_vector_i32_i32,
};
use crate::test_::unittests::copies::lib::variant::{
    variant_00fe, variant_09ab, variant_1f78, variant_37e9, variant_CopyableAny_dc04, variant_CopyableAny_f486,
    variant_ElementOfImplCorpusType_i32, variant_ElementOfImplCorpusType_u32, variant_Flag_Flag, variant_d3fa,
    variant_e1d0, variant_ede0, variant_i8_ElementOfImplCorpusType,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    Matcher_Node_ptr, Matcher_Node_ptr_ref, Matcher_TryAbortResult_ref, Matcher_i32_ref,
};
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{
    SnapshotScopeId, SnapshotSourceScopeData, VariableDefinition,
};
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{FuzzBinopOp, FuzzExtMulPairwiseTree};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{FieldType, Module, RecursionGroup, SubType, ValType};
use crate::third_party::fuzztest::src::fuzztest::internal::any::{AnyBase_VTable, CopyableAny};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::{
    RegexpDFA_Edge, RegexpDFA_State_StateTransition,
};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    DictionaryEntry_string, DictionaryEntry_vector_i32, DictionaryEntry_vector_u16, DictionaryEntry_vector_u8,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher_string_ref;
use crate::third_party::re2::src::re2::parse::Splice;
use crate::third_party::re2::src::re2::re2::RE2;

#[inline(always)]
pub unsafe fn __exchange_Value_ptr_mutrtcvoid(__obj: *mut *mut Value, __new_value: *mut *mut rt::c_void) -> *mut Value {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<Value>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_const_VTable_ptr_mutrtcvoid(
    __obj: *mut *const AnyBase_VTable,
    __new_value: *mut *mut rt::c_void,
) -> *const AnyBase_VTable {
    let old_value = *__obj;
    *__obj = std::ptr::null::<AnyBase_VTable>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_fb26(
    __obj: *mut *mut *const SnapshotSourceScopeData,
    __new_value: *mut *mut rt::c_void,
) -> *mut *const SnapshotSourceScopeData {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<*const SnapshotSourceScopeData>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_CopyableAny_ptr_mutrtcvoid(
    __obj: *mut *mut CopyableAny,
    __new_value: *mut *mut rt::c_void,
) -> *mut CopyableAny {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<CopyableAny>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_1fc9(
    __obj: *mut *mut DictionaryEntry_string,
    __new_value: *mut *mut rt::c_void,
) -> *mut DictionaryEntry_string {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<DictionaryEntry_string>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_300b(
    __obj: *mut *mut DictionaryEntry_vector_i32,
    __new_value: *mut *mut rt::c_void,
) -> *mut DictionaryEntry_vector_i32 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<DictionaryEntry_vector_i32>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_f51e(
    __obj: *mut *mut DictionaryEntry_vector_u8,
    __new_value: *mut *mut rt::c_void,
) -> *mut DictionaryEntry_vector_u8 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<DictionaryEntry_vector_u8>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_3c80(
    __obj: *mut *mut DictionaryEntry_vector_u16,
    __new_value: *mut *mut rt::c_void,
) -> *mut DictionaryEntry_vector_u16 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<DictionaryEntry_vector_u16>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_d7cb(
    __obj: *mut *mut ElementOfImplCorpusType,
    __new_value: *mut *mut rt::c_void,
) -> *mut ElementOfImplCorpusType {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<ElementOfImplCorpusType>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_Edge_ptr_mutrtcvoid(
    __obj: *mut *mut RegexpDFA_Edge,
    __new_value: *mut *mut rt::c_void,
) -> *mut RegexpDFA_Edge {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<RegexpDFA_Edge>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_StateTransition_ptr_mutrtcvoid(
    __obj: *mut *mut RegexpDFA_State_StateTransition,
    __new_value: *mut *mut rt::c_void,
) -> *mut RegexpDFA_State_StateTransition {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<RegexpDFA_State_StateTransition>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_ASTNode_ptr_ptr_mutrtcvoid(
    __obj: *mut *mut *mut ASTNode,
    __new_value: *mut *mut rt::c_void,
) -> *mut *mut ASTNode {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<*mut ASTNode>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_ASTNode_ptr_mutrtcvoid(
    __obj: *mut *mut ASTNode,
    __new_value: *mut *mut rt::c_void,
) -> *mut ASTNode {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<ASTNode>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_IRObject_ptr_mutrtcvoid(
    __obj: *mut *mut IRObject,
    __new_value: *mut *mut rt::c_void,
) -> *mut IRObject {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<IRObject>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_RE2_ptr_ptr_mutrtcvoid(
    __obj: *mut *mut *mut RE2,
    __new_value: *mut *mut rt::c_void,
) -> *mut *mut RE2 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<*mut RE2>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_Splice_ptr_mutrtcvoid(
    __obj: *mut *mut Splice,
    __new_value: *mut *mut rt::c_void,
) -> *mut Splice {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<Splice>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_i16_ptr_mutrtcvoid(__obj: *mut *mut i16, __new_value: *mut *mut rt::c_void) -> *mut i16 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<i16>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_array_i32_4_ptr_mutrtcvoid(
    __obj: *mut *mut array_i32_4,
    __new_value: *mut *mut rt::c_void,
) -> *mut array_i32_4 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<array_i32_4>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_array_u8_16_ptr_mutrtcvoid(
    __obj: *mut *mut array_u8_16,
    __new_value: *mut *mut rt::c_void,
) -> *mut array_u8_16 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<array_u8_16>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_list_CopyableAny_ptr_mutrtcvoid(
    __obj: *mut *mut list_CopyableAny,
    __new_value: *mut *mut rt::c_void,
) -> *mut list_CopyableAny {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<list_CopyableAny>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_4b31(
    __obj: *mut *mut list_ElementOfImplCorpusType,
    __new_value: *mut *mut rt::c_void,
) -> *mut list_ElementOfImplCorpusType {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<list_ElementOfImplCorpusType>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_list_i32_ptr_mutrtcvoid(
    __obj: *mut *mut list_i32,
    __new_value: *mut *mut rt::c_void,
) -> *mut list_i32 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<list_i32>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_list_tuple_i8_ptr_mutrtcvoid(
    __obj: *mut *mut list_tuple_i8,
    __new_value: *mut *mut rt::c_void,
) -> *mut list_tuple_i8 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<list_tuple_i8>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_5518(__obj: *mut *mut list_db77, __new_value: *mut *mut rt::c_void) -> *mut list_db77 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<list_db77>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_50f0(
    __obj: *mut *mut list_tuple_ElementOfImplCorpusType_u8,
    __new_value: *mut *mut rt::c_void,
) -> *mut list_tuple_ElementOfImplCorpusType_u8 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<list_tuple_ElementOfImplCorpusType_u8>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_8894(__obj: *mut *mut list_6dd3, __new_value: *mut *mut rt::c_void) -> *mut list_6dd3 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<list_6dd3>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_8121(
    __obj: *mut *mut list_tuple_string_CopyableAny,
    __new_value: *mut *mut rt::c_void,
) -> *mut list_tuple_string_CopyableAny {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<list_tuple_string_CopyableAny>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_0f0a(__obj: *mut *mut list_ff33, __new_value: *mut *mut rt::c_void) -> *mut list_ff33 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<list_ff33>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_694d(__obj: *mut *mut list_98dd, __new_value: *mut *mut rt::c_void) -> *mut list_98dd {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<list_98dd>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_b7ae(__obj: *mut *mut list_c7b7, __new_value: *mut *mut rt::c_void) -> *mut list_c7b7 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<list_c7b7>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_86f5(__obj: *mut *mut list_c801, __new_value: *mut *mut rt::c_void) -> *mut list_c801 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<list_c801>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_34dc(
    __obj: *mut *mut list_tuple_u8_ElementOfImplCorpusType,
    __new_value: *mut *mut rt::c_void,
) -> *mut list_tuple_u8_ElementOfImplCorpusType {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<list_tuple_u8_ElementOfImplCorpusType>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_3555(__obj: *mut *mut list_24c3, __new_value: *mut *mut rt::c_void) -> *mut list_24c3 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<list_24c3>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_057a(
    __obj: *mut *mut pair_const_UseCounterFeature_i32,
    __new_value: *mut *mut rt::c_void,
) -> *mut pair_const_UseCounterFeature_i32 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<pair_const_UseCounterFeature_i32>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_pair_f64_usize_ptr_mutrtcvoid(
    __obj: *mut *mut pair_f64_usize,
    __new_value: *mut *mut rt::c_void,
) -> *mut pair_f64_usize {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<pair_f64_usize>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_pair_i32_i32_ptr_mutrtcvoid(
    __obj: *mut *mut pair_i32_i32,
    __new_value: *mut *mut rt::c_void,
) -> *mut pair_i32_i32 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<pair_i32_i32>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_8dbe(
    __obj: *mut *mut pair_string_Regexp_ptr,
    __new_value: *mut *mut rt::c_void,
) -> *mut pair_string_Regexp_ptr {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<pair_string_Regexp_ptr>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_tuple_bool_ptr_mutrtcvoid(
    __obj: *mut *mut tuple_bool,
    __new_value: *mut *mut rt::c_void,
) -> *mut tuple_bool {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<tuple_bool>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_tuple_i8_ptr_mutrtcvoid(
    __obj: *mut *mut tuple_i8,
    __new_value: *mut *mut rt::c_void,
) -> *mut tuple_i8 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<tuple_i8>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_tuple_f64_ptr_mutrtcvoid(
    __obj: *mut *mut tuple_f64,
    __new_value: *mut *mut rt::c_void,
) -> *mut tuple_f64 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<tuple_f64>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_cc0f(
    __obj: *mut *mut tuple_CopyableAny_7dda,
    __new_value: *mut *mut rt::c_void,
) -> *mut tuple_CopyableAny_7dda {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<tuple_CopyableAny_7dda>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_f670(
    __obj: *mut *mut tuple_CopyableAny_aefe,
    __new_value: *mut *mut rt::c_void,
) -> *mut tuple_CopyableAny_aefe {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<tuple_CopyableAny_aefe>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_10c1(
    __obj: *mut *mut tuple_CopyableAny_CopyableAny,
    __new_value: *mut *mut rt::c_void,
) -> *mut tuple_CopyableAny_CopyableAny {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<tuple_CopyableAny_CopyableAny>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_tuple_CopyableAny_ptr_mutrtcvoid(
    __obj: *mut *mut tuple_CopyableAny,
    __new_value: *mut *mut rt::c_void,
) -> *mut tuple_CopyableAny {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<tuple_CopyableAny>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_7f09(__obj: *mut *mut tuple_b38f, __new_value: *mut *mut rt::c_void) -> *mut tuple_b38f {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<tuple_b38f>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_5ed3(__obj: *mut *mut tuple_1705, __new_value: *mut *mut rt::c_void) -> *mut tuple_1705 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<tuple_1705>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_7d08(__obj: *mut *mut tuple_c20e, __new_value: *mut *mut rt::c_void) -> *mut tuple_c20e {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<tuple_c20e>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_5c14(__obj: *mut *mut tuple_5abf, __new_value: *mut *mut rt::c_void) -> *mut tuple_5abf {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<tuple_5abf>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_928b(__obj: *mut *mut tuple_8723, __new_value: *mut *mut rt::c_void) -> *mut tuple_8723 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<tuple_8723>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_cfb7(__obj: *mut *mut tuple_59c5, __new_value: *mut *mut rt::c_void) -> *mut tuple_59c5 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<tuple_59c5>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_7ea3(__obj: *mut *mut tuple_cefd, __new_value: *mut *mut rt::c_void) -> *mut tuple_cefd {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<tuple_cefd>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_b40d(__obj: *mut *mut tuple_225c, __new_value: *mut *mut rt::c_void) -> *mut tuple_225c {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<tuple_225c>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_bdb0(__obj: *mut *mut tuple_292b, __new_value: *mut *mut rt::c_void) -> *mut tuple_292b {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<tuple_292b>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_f606(
    __obj: *mut *mut tuple_ElementOfImplCorpusType_u8,
    __new_value: *mut *mut rt::c_void,
) -> *mut tuple_ElementOfImplCorpusType_u8 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<tuple_ElementOfImplCorpusType_u8>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_331f(
    __obj: *mut *mut tuple_ElementOfImplCorpusType,
    __new_value: *mut *mut rt::c_void,
) -> *mut tuple_ElementOfImplCorpusType {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<tuple_ElementOfImplCorpusType>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_3c3f(
    __obj: *mut *mut tuple_ASTNode_CopyableAny_CopyableAny,
    __new_value: *mut *mut rt::c_void,
) -> *mut tuple_ASTNode_CopyableAny_CopyableAny {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<tuple_ASTNode_CopyableAny_CopyableAny>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_7540(
    __obj: *mut *mut tuple_i32_i32_tuple_i32,
    __new_value: *mut *mut rt::c_void,
) -> *mut tuple_i32_i32_tuple_i32 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<tuple_i32_i32_tuple_i32>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_a7f0(
    __obj: *mut *mut tuple_i32_i32_vector_u8_bool,
    __new_value: *mut *mut rt::c_void,
) -> *mut tuple_i32_i32_vector_u8_bool {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<tuple_i32_i32_vector_u8_bool>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_4c29(
    __obj: *mut *mut tuple_i32_i32_vector_u8,
    __new_value: *mut *mut rt::c_void,
) -> *mut tuple_i32_i32_vector_u8 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<tuple_i32_i32_vector_u8>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_tuple_i32_ptr_mutrtcvoid(
    __obj: *mut *mut tuple_i32,
    __new_value: *mut *mut rt::c_void,
) -> *mut tuple_i32 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<tuple_i32>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_tuple_array_i32_4_ptr_mutrtcvoid(
    __obj: *mut *mut tuple_array_i32_4,
    __new_value: *mut *mut rt::c_void,
) -> *mut tuple_array_i32_4 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<tuple_array_i32_4>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_2e55(
    __obj: *mut *mut tuple_list_CopyableAny,
    __new_value: *mut *mut rt::c_void,
) -> *mut tuple_list_CopyableAny {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<tuple_list_CopyableAny>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_99c1(
    __obj: *mut *mut tuple_list_i32_list_i32,
    __new_value: *mut *mut rt::c_void,
) -> *mut tuple_list_i32_list_i32 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<tuple_list_i32_list_i32>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_dddf(__obj: *mut *mut tuple_fff1, __new_value: *mut *mut rt::c_void) -> *mut tuple_fff1 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<tuple_fff1>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_5c09(
    __obj: *mut *mut tuple_list_tuple_string_CopyableAny,
    __new_value: *mut *mut rt::c_void,
) -> *mut tuple_list_tuple_string_CopyableAny {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<tuple_list_tuple_string_CopyableAny>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_b5ea(__obj: *mut *mut tuple_4b37, __new_value: *mut *mut rt::c_void) -> *mut tuple_4b37 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<tuple_4b37>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_4c43(__obj: *mut *mut tuple_7018, __new_value: *mut *mut rt::c_void) -> *mut tuple_7018 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<tuple_7018>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_e4d6(__obj: *mut *mut tuple_a178, __new_value: *mut *mut rt::c_void) -> *mut tuple_a178 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<tuple_a178>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_b1bb(__obj: *mut *mut tuple_5bd2, __new_value: *mut *mut rt::c_void) -> *mut tuple_5bd2 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<tuple_5bd2>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_2db2(__obj: *mut *mut tuple_44cc, __new_value: *mut *mut rt::c_void) -> *mut tuple_44cc {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<tuple_44cc>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_5aef(
    __obj: *mut *mut tuple_string_CopyableAny,
    __new_value: *mut *mut rt::c_void,
) -> *mut tuple_string_CopyableAny {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<tuple_string_CopyableAny>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_0cf3(
    __obj: *mut *mut tuple_string_string,
    __new_value: *mut *mut rt::c_void,
) -> *mut tuple_string_string {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<tuple_string_string>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_tuple_string_ptr_mutrtcvoid(
    __obj: *mut *mut tuple_string,
    __new_value: *mut *mut rt::c_void,
) -> *mut tuple_string {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<tuple_string>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_2608(__obj: *mut *mut tuple_8356, __new_value: *mut *mut rt::c_void) -> *mut tuple_8356 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<tuple_8356>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_3ba2(
    __obj: *mut *mut tuple_tuple_CopyableAny,
    __new_value: *mut *mut rt::c_void,
) -> *mut tuple_tuple_CopyableAny {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<tuple_tuple_CopyableAny>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_8263(
    __obj: *mut *mut tuple_tuple_ElementOfImplCorpusType,
    __new_value: *mut *mut rt::c_void,
) -> *mut tuple_tuple_ElementOfImplCorpusType {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<tuple_tuple_ElementOfImplCorpusType>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_de1a(__obj: *mut *mut tuple_59d1, __new_value: *mut *mut rt::c_void) -> *mut tuple_59d1 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<tuple_59d1>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_0a8c(__obj: *mut *mut tuple_07ea, __new_value: *mut *mut rt::c_void) -> *mut tuple_07ea {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<tuple_07ea>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_bd44(__obj: *mut *mut tuple_e895, __new_value: *mut *mut rt::c_void) -> *mut tuple_e895 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<tuple_e895>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_f6db(__obj: *mut *mut tuple_7caf, __new_value: *mut *mut rt::c_void) -> *mut tuple_7caf {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<tuple_7caf>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_cabf(__obj: *mut *mut tuple_8365, __new_value: *mut *mut rt::c_void) -> *mut tuple_8365 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<tuple_8365>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_2195(__obj: *mut *mut tuple_d73d, __new_value: *mut *mut rt::c_void) -> *mut tuple_d73d {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<tuple_d73d>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_c84f(__obj: *mut *mut tuple_f893, __new_value: *mut *mut rt::c_void) -> *mut tuple_f893 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<tuple_f893>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_aa77(
    __obj: *mut *mut tuple_variant_Flag_Flag,
    __new_value: *mut *mut rt::c_void,
) -> *mut tuple_variant_Flag_Flag {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<tuple_variant_Flag_Flag>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_5154(
    __obj: *mut *mut tuple_vector_i32_i32,
    __new_value: *mut *mut rt::c_void,
) -> *mut tuple_vector_i32_i32 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<tuple_vector_i32_i32>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_0adf(
    __obj: *mut *mut tuple_u8_ElementOfImplCorpusType,
    __new_value: *mut *mut rt::c_void,
) -> *mut tuple_u8_ElementOfImplCorpusType {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<tuple_u8_ElementOfImplCorpusType>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_tuple_u32_ptr_mutrtcvoid(
    __obj: *mut *mut tuple_u32,
    __new_value: *mut *mut rt::c_void,
) -> *mut tuple_u32 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<tuple_u32>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_unique_ptr_i32_ptr_mutrtcvoid(
    __obj: *mut *mut unique_ptr_i32,
    __new_value: *mut *mut rt::c_void,
) -> *mut unique_ptr_i32 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<unique_ptr_i32>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_bbeb(
    __obj: *mut *mut variant_i8_ElementOfImplCorpusType,
    __new_value: *mut *mut rt::c_void,
) -> *mut variant_i8_ElementOfImplCorpusType {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<variant_i8_ElementOfImplCorpusType>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_b3b0(
    __obj: *mut *mut variant_CopyableAny_dc04,
    __new_value: *mut *mut rt::c_void,
) -> *mut variant_CopyableAny_dc04 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<variant_CopyableAny_dc04>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_f52c(
    __obj: *mut *mut variant_CopyableAny_f486,
    __new_value: *mut *mut rt::c_void,
) -> *mut variant_CopyableAny_f486 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<variant_CopyableAny_f486>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_f0c5(__obj: *mut *mut variant_ede0, __new_value: *mut *mut rt::c_void) -> *mut variant_ede0 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<variant_ede0>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_0b4f(
    __obj: *mut *mut variant_ElementOfImplCorpusType_i32,
    __new_value: *mut *mut rt::c_void,
) -> *mut variant_ElementOfImplCorpusType_i32 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<variant_ElementOfImplCorpusType_i32>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_4a5a(__obj: *mut *mut variant_d3fa, __new_value: *mut *mut rt::c_void) -> *mut variant_d3fa {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<variant_d3fa>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_54aa(__obj: *mut *mut variant_e1d0, __new_value: *mut *mut rt::c_void) -> *mut variant_e1d0 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<variant_e1d0>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_0e41(
    __obj: *mut *mut variant_ElementOfImplCorpusType_u32,
    __new_value: *mut *mut rt::c_void,
) -> *mut variant_ElementOfImplCorpusType_u32 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<variant_ElementOfImplCorpusType_u32>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_cb83(__obj: *mut *mut variant_09ab, __new_value: *mut *mut rt::c_void) -> *mut variant_09ab {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<variant_09ab>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_a422(__obj: *mut *mut variant_00fe, __new_value: *mut *mut rt::c_void) -> *mut variant_00fe {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<variant_00fe>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_3a77(__obj: *mut *mut variant_37e9, __new_value: *mut *mut rt::c_void) -> *mut variant_37e9 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<variant_37e9>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_1d2e(__obj: *mut *mut variant_1f78, __new_value: *mut *mut rt::c_void) -> *mut variant_1f78 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<variant_1f78>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_variant_Flag_Flag_ptr_mutrtcvoid(
    __obj: *mut *mut variant_Flag_Flag,
    __new_value: *mut *mut rt::c_void,
) -> *mut variant_Flag_Flag {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<variant_Flag_Flag>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_vector_i32_ptr_mutrtcvoid(
    __obj: *mut *mut vector_i32,
    __new_value: *mut *mut rt::c_void,
) -> *mut vector_i32 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<vector_i32>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_vector_u16_ptr_mutrtcvoid(
    __obj: *mut *mut __Cr_vector_u16_afb8d,
    __new_value: *mut *mut rt::c_void,
) -> *mut __Cr_vector_u16_afb8d {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<__Cr_vector_u16_afb8d>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_Matcher_i32_ref_ptr_mutrtcvoid(
    __obj: *mut *mut Matcher_i32_ref,
    __new_value: *mut *mut rt::c_void,
) -> *mut Matcher_i32_ref {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<Matcher_i32_ref>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_54cb(
    __obj: *mut *mut Matcher_string_ref,
    __new_value: *mut *mut rt::c_void,
) -> *mut Matcher_string_ref {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<Matcher_string_ref>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_490b(
    __obj: *mut *mut Matcher_TryAbortResult_ref,
    __new_value: *mut *mut rt::c_void,
) -> *mut Matcher_TryAbortResult_ref {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<Matcher_TryAbortResult_ref>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_Matcher_Node_ptr_ptr_mutrtcvoid(
    __obj: *mut *mut Matcher_Node_ptr,
    __new_value: *mut *mut rt::c_void,
) -> *mut Matcher_Node_ptr {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<Matcher_Node_ptr>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_4d32(
    __obj: *mut *mut Matcher_Node_ptr_ref,
    __new_value: *mut *mut rt::c_void,
) -> *mut Matcher_Node_ptr_ref {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<Matcher_Node_ptr_ref>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_DefaultExportKind_ptr_mutrtcvoid(
    __obj: *mut *mut DefaultExportKind,
    __new_value: *mut *mut rt::c_void,
) -> *mut DefaultExportKind {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<DefaultExportKind>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_DriverActionKind_ptr_mutrtcvoid(
    __obj: *mut *mut DriverActionKind,
    __new_value: *mut *mut rt::c_void,
) -> *mut DriverActionKind {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<DriverActionKind>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_DriverActionSpec_ptr_mutrtcvoid(
    __obj: *mut *mut DriverActionSpec,
    __new_value: *mut *mut rt::c_void,
) -> *mut DriverActionSpec {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<DriverActionSpec>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_EdgeKind_ptr_mutrtcvoid(
    __obj: *mut *mut EdgeKind,
    __new_value: *mut *mut rt::c_void,
) -> *mut EdgeKind {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<EdgeKind>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_EdgeSpec_ptr_mutrtcvoid(
    __obj: *mut *mut EdgeSpec,
    __new_value: *mut *mut rt::c_void,
) -> *mut EdgeSpec {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<EdgeSpec>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_OpKind_ptr_mutrtcvoid(
    __obj: *mut *mut OpKind,
    __new_value: *mut *mut rt::c_void,
) -> *mut OpKind {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<OpKind>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_SourceModuleSpec_ptr_mutrtcvoid(
    __obj: *mut *mut SourceModuleSpec,
    __new_value: *mut *mut rt::c_void,
) -> *mut SourceModuleSpec {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<SourceModuleSpec>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_StmtSpec_ptr_mutrtcvoid(
    __obj: *mut *mut StmtSpec,
    __new_value: *mut *mut rt::c_void,
) -> *mut StmtSpec {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<StmtSpec>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_5233(
    __obj: *mut *mut SyntheticModuleKind,
    __new_value: *mut *mut rt::c_void,
) -> *mut SyntheticModuleKind {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<SyntheticModuleKind>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_ThenSettleKind_ptr_mutrtcvoid(
    __obj: *mut *mut ThenSettleKind,
    __new_value: *mut *mut rt::c_void,
) -> *mut ThenSettleKind {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<ThenSettleKind>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_WrapperKind_ptr_mutrtcvoid(
    __obj: *mut *mut WrapperKind,
    __new_value: *mut *mut rt::c_void,
) -> *mut WrapperKind {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<WrapperKind>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_Chunk_ptr_mutrtcvoid(
    __obj: *mut *mut ScriptCompiler_FlexibleExternalSourceStream_Chunk,
    __new_value: *mut *mut rt::c_void,
) -> *mut ScriptCompiler_FlexibleExternalSourceStream_Chunk {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<ScriptCompiler_FlexibleExternalSourceStream_Chunk>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_SharedFlag_ptr_mutrtcvoid(
    __obj: *mut *mut SharedFlag,
    __new_value: *mut *mut rt::c_void,
) -> *mut SharedFlag {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<SharedFlag>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_SnapshotScopeId_ptr_mutrtcvoid(
    __obj: *mut *mut SnapshotScopeId,
    __new_value: *mut *mut rt::c_void,
) -> *mut SnapshotScopeId {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<SnapshotScopeId>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_ff8d(
    __obj: *mut *mut VariableDefinition,
    __new_value: *mut *mut rt::c_void,
) -> *mut VariableDefinition {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<VariableDefinition>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_Handle_HeapNumber_ptr_mutrtcvoid(
    __obj: *mut *mut Handle_HeapNumber,
    __new_value: *mut *mut rt::c_void,
) -> *mut Handle_HeapNumber {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<Handle_HeapNumber>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_Handle_JSArray_ptr_mutrtcvoid(
    __obj: *mut *mut Handle_JSArray,
    __new_value: *mut *mut rt::c_void,
) -> *mut Handle_JSArray {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<Handle_JSArray>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_Handle_JSObject_ptr_mutrtcvoid(
    __obj: *mut *mut Handle_JSObject,
    __new_value: *mut *mut rt::c_void,
) -> *mut Handle_JSObject {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<Handle_JSObject>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_AllocatedOperand_ptr_mutrtcvoid(
    __obj: *mut *mut AllocatedOperand,
    __new_value: *mut *mut rt::c_void,
) -> *mut AllocatedOperand {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<AllocatedOperand>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_ConstantOperand_ptr_mutrtcvoid(
    __obj: *mut *mut ConstantOperand,
    __new_value: *mut *mut rt::c_void,
) -> *mut ConstantOperand {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<ConstantOperand>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_Flag_ptr_mutrtcvoid(__obj: *mut *mut Flag, __new_value: *mut *mut rt::c_void) -> *mut Flag {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<Flag>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_FuzzBinopOp_ptr_mutrtcvoid(
    __obj: *mut *mut FuzzBinopOp,
    __new_value: *mut *mut rt::c_void,
) -> *mut FuzzBinopOp {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<FuzzBinopOp>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_6ad7(
    __obj: *mut *mut FuzzExtMulPairwiseTree,
    __new_value: *mut *mut rt::c_void,
) -> *mut FuzzExtMulPairwiseTree {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<FuzzExtMulPairwiseTree>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_GenericKind_ptr_mutrtcvoid(
    __obj: *mut *mut GenericKind,
    __new_value: *mut *mut rt::c_void,
) -> *mut GenericKind {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<GenericKind>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_Nullability_ptr_mutrtcvoid(
    __obj: *mut *mut Nullability,
    __new_value: *mut *mut rt::c_void,
) -> *mut Nullability {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<Nullability>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_ValueType_ptr_mutrtcvoid(
    __obj: *mut *mut ValueType,
    __new_value: *mut *mut rt::c_void,
) -> *mut ValueType {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<ValueType>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_WasmOpcode_ptr_mutrtcvoid(
    __obj: *mut *mut WasmOpcode,
    __new_value: *mut *mut rt::c_void,
) -> *mut WasmOpcode {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<WasmOpcode>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_FieldType_ptr_mutrtcvoid(
    __obj: *mut *mut FieldType,
    __new_value: *mut *mut rt::c_void,
) -> *mut FieldType {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<FieldType>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_Module_ptr_mutrtcvoid(
    __obj: *mut *mut Module,
    __new_value: *mut *mut rt::c_void,
) -> *mut Module {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<Module>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_RecursionGroup_ptr_mutrtcvoid(
    __obj: *mut *mut RecursionGroup,
    __new_value: *mut *mut rt::c_void,
) -> *mut RecursionGroup {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<RecursionGroup>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_SubType_ptr_mutrtcvoid(
    __obj: *mut *mut SubType,
    __new_value: *mut *mut rt::c_void,
) -> *mut SubType {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<SubType>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_ValType_ptr_mutrtcvoid(
    __obj: *mut *mut ValType,
    __new_value: *mut *mut rt::c_void,
) -> *mut ValType {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<ValType>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_void_ptr_mutrtcvoid(
    __obj: *mut *mut rt::c_void,
    __new_value: *mut *mut rt::c_void,
) -> *mut rt::c_void {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<rt::c_void>();
    old_value
}

#[inline]
pub unsafe fn exchange_const_VTable_ptr_mutrtcvoid(
    __obj: *mut *const AnyBase_VTable,
    __new_value: *mut *mut rt::c_void,
) -> *const AnyBase_VTable {
    __exchange_const_VTable_ptr_mutrtcvoid(__obj, __new_value)
}

#[inline]
pub unsafe fn exchange_unique_ptr_i32_ptr_mutrtcvoid(
    __obj: *mut *mut unique_ptr_i32,
    __new_value: *mut *mut rt::c_void,
) -> *mut unique_ptr_i32 {
    __exchange_unique_ptr_i32_ptr_mutrtcvoid(__obj, __new_value)
}

#[inline]
pub unsafe fn exchange_void_ptr_mutrtcvoid(
    __obj: *mut *mut rt::c_void,
    __new_value: *mut *mut rt::c_void,
) -> *mut rt::c_void {
    __exchange_void_ptr_mutrtcvoid(__obj, __new_value)
}
