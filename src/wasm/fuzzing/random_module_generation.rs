// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/fuzzing/random-module-generation.cc, src/wasm/fuzzing/random-module-generation.h

use std::marker::PhantomData;
use crate::include::v8_maybe::NewWithZone;
use crate::lib::map;
use crate::lib::algorithm::{all_of, copy_n_usize};
use crate::lib::array::array;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::ne;
use crate::lib::map::MapU8;
use crate::lib::memory::allocator;
use crate::lib::optional::{
    NULLOPT, OptionalGeneratorRecursionScope, OptionalMoveBaseModuleTypeIndex, optional, optional_3,
};
use crate::lib::set::SetU32Allocator;
use crate::lib::span::span;
use crate::lib::string::{add_string_string, string};
use crate::lib::string_view::string_view;
use crate::lib::tree::{TreeNodeU8, ne_tree_const_iterator};
use crate::lib::utility::pair;
use crate::lib::vector::{VectorValueType, vector};
use crate::src::base::enum_set::EnumSet;
use crate::src::base::iterator::reversed;
use crate::src::base::logging::{check, check_eq_3, check_ge, fatal, unimplemented, unreachable, v8_fatal};
use crate::src::base::macros::arraysize;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strings::snprintf;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::vector::{Vector, vector_of, vector_of_2, vector_of_initializer_list, vector_of_with_size};
use crate::src::codegen::signature::{FixedSizeSignature, FixedSizeSignature0, FunctionSig, SignatureBuilder};
use crate::src::common::globals::{MAX_UINT32, SIMD128_SIZE};
use crate::src::copies::base::logging::cmp_eq_impl_lhs_module_type_index;
use crate::src::copies::base::small_vector::INLINE_SIZE_32;
use crate::src::copies::lib::tuple::TupleValueTypeVector;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::wasm::struct_types::{ArrayType, BuilderImpl, ComputeOffsets, StructType};
use crate::src::wasm::value_type::{
    Exactness, GenericKind, HeapType, ModuleTypeIndex, NO_SUPER_TYPE, NO_TYPE, Nullability, RefTypeKind, TypeIndex,
    ValueKind, ValueType, ValueTypeBase, WASM_ANY_REF, WASM_ARRAY_REF, WASM_EQ_REF, WASM_EXN_REF, WASM_EXTERN_REF,
    WASM_EXTERN_REF_STATIC, WASM_F32, WASM_F64, WASM_FUNC_REF, WASM_FUNC_REF_STATIC, WASM_I16, WASM_I31_REF, WASM_I32,
    WASM_I64, WASM_I8, WASM_NULL_EXTERN_REF, WASM_NULL_FUNC_REF, WASM_NULL_REF, WASM_S128, WASM_STRUCT_REF, WASM_TOP,
    WASM_VOID, generic_kind,
};
use crate::src::wasm::wasm_constants::{
    ANY_REF_CODE, ARRAY_REF_CODE, CATCH, CATCH_ALL_REF, CATCH_REF, CatchKind, EQ_REF_CODE, I31_REF_CODE,
    LAST_CATCH_KIND, MemoryOrdering, NONE_CODE, STRUCT_REF_CODE,
};
use crate::src::wasm::wasm_engine::{max_mem32_pages, max_mem64_pages};
use crate::src::wasm::wasm_init_expr::{WasmInitExpr, WasmInitExprOperator};
use crate::src::wasm::wasm_limits::V8_MAX_WASM_MEMORY64_PAGES;
use crate::src::wasm::wasm_module::{AddressType, TypeDefinition};
use crate::src::wasm::wasm_module_builder::{
    ImportEncoding, WasmElemSegmentEntryKind, WasmFunctionBuilder, WasmModuleBuilder, WasmModuleBuilderWasmElemSegment,
    ZoneBuffer,
};
use crate::src::wasm::wasm_opcodes::{
    ATOMIC_PREFIX, EXPR_ANY_CONVERT_EXTERN, EXPR_ARRAY_ATOMIC_ADD, EXPR_ARRAY_ATOMIC_AND,
    EXPR_ARRAY_ATOMIC_COMPARE_EXCHANGE, EXPR_ARRAY_ATOMIC_EXCHANGE, EXPR_ARRAY_ATOMIC_GET, EXPR_ARRAY_ATOMIC_GET_S,
    EXPR_ARRAY_ATOMIC_GET_U, EXPR_ARRAY_ATOMIC_OR, EXPR_ARRAY_ATOMIC_SET, EXPR_ARRAY_ATOMIC_SUB, EXPR_ARRAY_ATOMIC_XOR,
    EXPR_ARRAY_COPY, EXPR_ARRAY_FILL, EXPR_ARRAY_GET, EXPR_ARRAY_GET_S, EXPR_ARRAY_GET_U, EXPR_ARRAY_INIT_DATA,
    EXPR_ARRAY_INIT_ELEM, EXPR_ARRAY_LEN, EXPR_ARRAY_NEW, EXPR_ARRAY_NEW_DATA, EXPR_ARRAY_NEW_DEFAULT,
    EXPR_ARRAY_NEW_ELEM, EXPR_ARRAY_NEW_FIXED, EXPR_ARRAY_SET, EXPR_BLOCK, EXPR_BR, EXPR_BR_IF, EXPR_BR_ON_CAST,
    EXPR_BR_ON_CAST_DESC_EQ, EXPR_BR_ON_CAST_DESC_EQ_FAIL, EXPR_BR_ON_CAST_FAIL, EXPR_BR_ON_NON_NULL, EXPR_BR_ON_NULL,
    EXPR_BR_TABLE, EXPR_CALL_FUNCTION, EXPR_CALL_INDIRECT, EXPR_CALL_REF, EXPR_CATCH, EXPR_CATCH_ALL, EXPR_DELEGATE,
    EXPR_DROP, EXPR_ELSE, EXPR_END, EXPR_EXTERN_CONVERT_ANY, EXPR_F32X4_ABS, EXPR_F32X4_ADD, EXPR_F32X4_CEIL,
    EXPR_F32X4_DEMOTE_F64X2_ZERO, EXPR_F32X4_DIV, EXPR_F32X4_EQ, EXPR_F32X4_EXTRACT_LANE, EXPR_F32X4_FLOOR,
    EXPR_F32X4_GE, EXPR_F32X4_GT, EXPR_F32X4_LE, EXPR_F32X4_LT, EXPR_F32X4_MAX, EXPR_F32X4_MIN, EXPR_F32X4_MUL,
    EXPR_F32X4_NE, EXPR_F32X4_NEAREST_INT, EXPR_F32X4_NEG, EXPR_F32X4_PMAX, EXPR_F32X4_PMIN, EXPR_F32X4_QFMA,
    EXPR_F32X4_QFMS, EXPR_F32X4_RELAXED_MAX, EXPR_F32X4_RELAXED_MIN, EXPR_F32X4_REPLACE_LANE, EXPR_F32X4_SPLAT,
    EXPR_F32X4_SQRT, EXPR_F32X4_SUB, EXPR_F32X4_S_CONVERT_I32X4, EXPR_F32X4_TRUNC, EXPR_F32X4_U_CONVERT_I32X4,
    EXPR_F32_ABS, EXPR_F32_ADD, EXPR_F32_CEIL, EXPR_F32_CONVERT_F64, EXPR_F32_COPY_SIGN, EXPR_F32_DIV, EXPR_F32_EQ,
    EXPR_F32_FLOOR, EXPR_F32_GE, EXPR_F32_LOAD_MEM, EXPR_F32_LT, EXPR_F32_MAX, EXPR_F32_MIN, EXPR_F32_MUL, EXPR_F32_NE,
    EXPR_F32_NEAREST_INT, EXPR_F32_NEG, EXPR_F32_REINTERPRET_I32, EXPR_F32_SQRT, EXPR_F32_STORE_MEM, EXPR_F32_SUB,
    EXPR_F32_S_CONVERT_I32, EXPR_F32_S_CONVERT_I64, EXPR_F32_TRUNC, EXPR_F32_U_CONVERT_I32, EXPR_F32_U_CONVERT_I64,
    EXPR_F64X2_ABS, EXPR_F64X2_ADD, EXPR_F64X2_CEIL, EXPR_F64X2_CONVERT_LOW_I32X4_S, EXPR_F64X2_CONVERT_LOW_I32X4_U,
    EXPR_F64X2_DIV, EXPR_F64X2_EQ, EXPR_F64X2_EXTRACT_LANE, EXPR_F64X2_FLOOR, EXPR_F64X2_GE, EXPR_F64X2_GT,
    EXPR_F64X2_LE, EXPR_F64X2_LT, EXPR_F64X2_MAX, EXPR_F64X2_MIN, EXPR_F64X2_MUL, EXPR_F64X2_NE,
    EXPR_F64X2_NEAREST_INT, EXPR_F64X2_NEG, EXPR_F64X2_PMAX, EXPR_F64X2_PMIN, EXPR_F64X2_PROMOTE_LOW_F32X4,
    EXPR_F64X2_QFMA, EXPR_F64X2_QFMS, EXPR_F64X2_RELAXED_MAX, EXPR_F64X2_RELAXED_MIN, EXPR_F64X2_REPLACE_LANE,
    EXPR_F64X2_SPLAT, EXPR_F64X2_SQRT, EXPR_F64X2_SUB, EXPR_F64X2_TRUNC, EXPR_F64_ABS, EXPR_F64_ADD, EXPR_F64_CEIL,
    EXPR_F64_CONVERT_F32, EXPR_F64_COPY_SIGN, EXPR_F64_DIV, EXPR_F64_EQ, EXPR_F64_FLOOR, EXPR_F64_GE,
    EXPR_F64_LOAD_MEM, EXPR_F64_LT, EXPR_F64_MAX, EXPR_F64_MIN, EXPR_F64_MUL, EXPR_F64_NE, EXPR_F64_NEAREST_INT,
    EXPR_F64_NEG, EXPR_F64_REINTERPRET_I64, EXPR_F64_SQRT, EXPR_F64_STORE_MEM, EXPR_F64_SUB, EXPR_F64_S_CONVERT_I32,
    EXPR_F64_S_CONVERT_I64, EXPR_F64_TRUNC, EXPR_F64_U_CONVERT_I32, EXPR_F64_U_CONVERT_I64, EXPR_GLOBAL_GET,
    EXPR_GLOBAL_SET, EXPR_I16X8_ABS, EXPR_I16X8_ADD, EXPR_I16X8_ADD_SAT_S, EXPR_I16X8_ADD_SAT_U, EXPR_I16X8_ALL_TRUE,
    EXPR_I16X8_BIT_MASK, EXPR_I16X8_DOT_I8X16_I7X16_S, EXPR_I16X8_EQ, EXPR_I16X8_EXTRACT_LANE_S,
    EXPR_I16X8_EXTRACT_LANE_U, EXPR_I16X8_EXT_ADD_PAIRWISE_I8X16_S, EXPR_I16X8_EXT_ADD_PAIRWISE_I8X16_U,
    EXPR_I16X8_EXT_MUL_HIGH_I8X16_S, EXPR_I16X8_EXT_MUL_HIGH_I8X16_U, EXPR_I16X8_EXT_MUL_LOW_I8X16_S,
    EXPR_I16X8_EXT_MUL_LOW_I8X16_U, EXPR_I16X8_GE_S, EXPR_I16X8_GE_U, EXPR_I16X8_GT_S, EXPR_I16X8_GT_U,
    EXPR_I16X8_LE_S, EXPR_I16X8_LE_U, EXPR_I16X8_LT_S, EXPR_I16X8_LT_U, EXPR_I16X8_MAX_S, EXPR_I16X8_MAX_U,
    EXPR_I16X8_MIN_S, EXPR_I16X8_MIN_U, EXPR_I16X8_MUL, EXPR_I16X8_NE, EXPR_I16X8_NEG, EXPR_I16X8_Q15_MUL_R_SAT_S,
    EXPR_I16X8_RELAXED_LANE_SELECT, EXPR_I16X8_REPLACE_LANE, EXPR_I16X8_ROUNDING_AVERAGE_U, EXPR_I16X8_SHL,
    EXPR_I16X8_SHR_S, EXPR_I16X8_SHR_U, EXPR_I16X8_SPLAT, EXPR_I16X8_SUB, EXPR_I16X8_SUB_SAT_S, EXPR_I16X8_SUB_SAT_U,
    EXPR_I16X8_S_CONVERT_I32X4, EXPR_I16X8_S_CONVERT_I8X16_HIGH, EXPR_I16X8_S_CONVERT_I8X16_LOW,
    EXPR_I16X8_U_CONVERT_I32X4, EXPR_I16X8_U_CONVERT_I8X16_HIGH, EXPR_I16X8_U_CONVERT_I8X16_LOW, EXPR_I31_GET_S,
    EXPR_I31_GET_U, EXPR_I32X4_ABS, EXPR_I32X4_ADD, EXPR_I32X4_ALL_TRUE, EXPR_I32X4_BIT_MASK, EXPR_I32X4_DOT_I16X8_S,
    EXPR_I32X4_DOT_I8X16_I7X16_ADD_S, EXPR_I32X4_EQ, EXPR_I32X4_EXTRACT_LANE, EXPR_I32X4_EXT_ADD_PAIRWISE_I16X8_S,
    EXPR_I32X4_EXT_ADD_PAIRWISE_I16X8_U, EXPR_I32X4_EXT_MUL_HIGH_I16X8_S, EXPR_I32X4_EXT_MUL_HIGH_I16X8_U,
    EXPR_I32X4_EXT_MUL_LOW_I16X8_S, EXPR_I32X4_EXT_MUL_LOW_I16X8_U, EXPR_I32X4_GE_S, EXPR_I32X4_GE_U, EXPR_I32X4_GT_S,
    EXPR_I32X4_GT_U, EXPR_I32X4_LE_S, EXPR_I32X4_LE_U, EXPR_I32X4_LT_S, EXPR_I32X4_LT_U, EXPR_I32X4_MAX_S,
    EXPR_I32X4_MAX_U, EXPR_I32X4_MIN_S, EXPR_I32X4_MIN_U, EXPR_I32X4_MUL, EXPR_I32X4_NE, EXPR_I32X4_NEG,
    EXPR_I32X4_RELAXED_LANE_SELECT, EXPR_I32X4_RELAXED_TRUNC_F32X4_S, EXPR_I32X4_RELAXED_TRUNC_F32X4_U,
    EXPR_I32X4_RELAXED_TRUNC_F64X2_S_ZERO, EXPR_I32X4_RELAXED_TRUNC_F64X2_U_ZERO, EXPR_I32X4_REPLACE_LANE,
    EXPR_I32X4_SHL, EXPR_I32X4_SHR_S, EXPR_I32X4_SHR_U, EXPR_I32X4_SPLAT, EXPR_I32X4_SUB, EXPR_I32X4_S_CONVERT_F32X4,
    EXPR_I32X4_S_CONVERT_I16X8_HIGH, EXPR_I32X4_S_CONVERT_I16X8_LOW, EXPR_I32X4_TRUNC_SAT_F64X2_S_ZERO,
    EXPR_I32X4_TRUNC_SAT_F64X2_U_ZERO, EXPR_I32X4_U_CONVERT_F32X4, EXPR_I32X4_U_CONVERT_I16X8_HIGH,
    EXPR_I32X4_U_CONVERT_I16X8_LOW, EXPR_I32_ADD, EXPR_I32_AND, EXPR_I32_ATOMIC_ADD, EXPR_I32_ATOMIC_ADD16_U,
    EXPR_I32_ATOMIC_ADD8_U, EXPR_I32_ATOMIC_AND, EXPR_I32_ATOMIC_AND16_U, EXPR_I32_ATOMIC_AND8_U,
    EXPR_I32_ATOMIC_COMPARE_EXCHANGE, EXPR_I32_ATOMIC_COMPARE_EXCHANGE16_U, EXPR_I32_ATOMIC_COMPARE_EXCHANGE8_U,
    EXPR_I32_ATOMIC_EXCHANGE, EXPR_I32_ATOMIC_EXCHANGE16_U, EXPR_I32_ATOMIC_EXCHANGE8_U, EXPR_I32_ATOMIC_LOAD,
    EXPR_I32_ATOMIC_LOAD16_U, EXPR_I32_ATOMIC_LOAD8_U, EXPR_I32_ATOMIC_OR, EXPR_I32_ATOMIC_OR16_U,
    EXPR_I32_ATOMIC_OR8_U, EXPR_I32_ATOMIC_STORE, EXPR_I32_ATOMIC_STORE16_U, EXPR_I32_ATOMIC_STORE8_U,
    EXPR_I32_ATOMIC_SUB, EXPR_I32_ATOMIC_SUB16_U, EXPR_I32_ATOMIC_SUB8_U, EXPR_I32_ATOMIC_XOR, EXPR_I32_ATOMIC_XOR16_U,
    EXPR_I32_ATOMIC_XOR8_U, EXPR_I32_CLZ, EXPR_I32_CONVERT_I64, EXPR_I32_CTZ, EXPR_I32_DIV_S, EXPR_I32_DIV_U,
    EXPR_I32_EQ, EXPR_I32_EQZ, EXPR_I32_GE_S, EXPR_I32_GE_U, EXPR_I32_IOR, EXPR_I32_LOAD_MEM, EXPR_I32_LOAD_MEM16_S,
    EXPR_I32_LOAD_MEM16_U, EXPR_I32_LOAD_MEM8_S, EXPR_I32_LOAD_MEM8_U, EXPR_I32_LT_S, EXPR_I32_LT_U, EXPR_I32_MUL,
    EXPR_I32_NE, EXPR_I32_POPCNT, EXPR_I32_REINTERPRET_F32, EXPR_I32_REM_S, EXPR_I32_REM_U, EXPR_I32_ROL, EXPR_I32_ROR,
    EXPR_I32_SHL, EXPR_I32_SHR_S, EXPR_I32_SHR_U, EXPR_I32_STORE_MEM, EXPR_I32_STORE_MEM16, EXPR_I32_STORE_MEM8,
    EXPR_I32_SUB, EXPR_I32_S_CONVERT_F32, EXPR_I32_S_CONVERT_F64, EXPR_I32_S_CONVERT_SAT_F32,
    EXPR_I32_S_CONVERT_SAT_F64, EXPR_I32_U_CONVERT_F32, EXPR_I32_U_CONVERT_F64, EXPR_I32_U_CONVERT_SAT_F32,
    EXPR_I32_U_CONVERT_SAT_F64, EXPR_I32_XOR, EXPR_I64X2_ABS, EXPR_I64X2_ADD, EXPR_I64X2_ALL_TRUE, EXPR_I64X2_BIT_MASK,
    EXPR_I64X2_EQ, EXPR_I64X2_EXTRACT_LANE, EXPR_I64X2_EXT_MUL_HIGH_I32X4_S, EXPR_I64X2_EXT_MUL_HIGH_I32X4_U,
    EXPR_I64X2_EXT_MUL_LOW_I32X4_S, EXPR_I64X2_EXT_MUL_LOW_I32X4_U, EXPR_I64X2_GE_S, EXPR_I64X2_GT_S, EXPR_I64X2_LE_S,
    EXPR_I64X2_LT_S, EXPR_I64X2_MUL, EXPR_I64X2_NE, EXPR_I64X2_NEG, EXPR_I64X2_RELAXED_LANE_SELECT,
    EXPR_I64X2_REPLACE_LANE, EXPR_I64X2_SHL, EXPR_I64X2_SHR_S, EXPR_I64X2_SHR_U, EXPR_I64X2_SPLAT, EXPR_I64X2_SUB,
    EXPR_I64X2_S_CONVERT_I32X4_HIGH, EXPR_I64X2_S_CONVERT_I32X4_LOW, EXPR_I64X2_U_CONVERT_I32X4_HIGH,
    EXPR_I64X2_U_CONVERT_I32X4_LOW, EXPR_I64_ADD, EXPR_I64_ADD128, EXPR_I64_AND, EXPR_I64_ATOMIC_ADD,
    EXPR_I64_ATOMIC_ADD16_U, EXPR_I64_ATOMIC_ADD32_U, EXPR_I64_ATOMIC_ADD8_U, EXPR_I64_ATOMIC_AND,
    EXPR_I64_ATOMIC_AND16_U, EXPR_I64_ATOMIC_AND32_U, EXPR_I64_ATOMIC_AND8_U, EXPR_I64_ATOMIC_COMPARE_EXCHANGE,
    EXPR_I64_ATOMIC_COMPARE_EXCHANGE16_U, EXPR_I64_ATOMIC_COMPARE_EXCHANGE32_U, EXPR_I64_ATOMIC_COMPARE_EXCHANGE8_U,
    EXPR_I64_ATOMIC_EXCHANGE, EXPR_I64_ATOMIC_EXCHANGE16_U, EXPR_I64_ATOMIC_EXCHANGE32_U, EXPR_I64_ATOMIC_EXCHANGE8_U,
    EXPR_I64_ATOMIC_LOAD, EXPR_I64_ATOMIC_LOAD16_U, EXPR_I64_ATOMIC_LOAD32_U, EXPR_I64_ATOMIC_LOAD8_U,
    EXPR_I64_ATOMIC_OR, EXPR_I64_ATOMIC_OR16_U, EXPR_I64_ATOMIC_OR32_U, EXPR_I64_ATOMIC_OR8_U, EXPR_I64_ATOMIC_STORE,
    EXPR_I64_ATOMIC_STORE16_U, EXPR_I64_ATOMIC_STORE32_U, EXPR_I64_ATOMIC_STORE8_U, EXPR_I64_ATOMIC_SUB,
    EXPR_I64_ATOMIC_SUB16_U, EXPR_I64_ATOMIC_SUB32_U, EXPR_I64_ATOMIC_SUB8_U, EXPR_I64_ATOMIC_XOR,
    EXPR_I64_ATOMIC_XOR16_U, EXPR_I64_ATOMIC_XOR32_U, EXPR_I64_ATOMIC_XOR8_U, EXPR_I64_CLZ, EXPR_I64_CTZ,
    EXPR_I64_DIV_S, EXPR_I64_DIV_U, EXPR_I64_EQ, EXPR_I64_EQZ, EXPR_I64_GE_S, EXPR_I64_GE_U, EXPR_I64_IOR,
    EXPR_I64_LOAD_MEM, EXPR_I64_LOAD_MEM16_S, EXPR_I64_LOAD_MEM16_U, EXPR_I64_LOAD_MEM32_S, EXPR_I64_LOAD_MEM32_U,
    EXPR_I64_LOAD_MEM8_S, EXPR_I64_LOAD_MEM8_U, EXPR_I64_LT_S, EXPR_I64_LT_U, EXPR_I64_MUL, EXPR_I64_MUL_WIDE_S,
    EXPR_I64_MUL_WIDE_U, EXPR_I64_NE, EXPR_I64_POPCNT, EXPR_I64_REM_S, EXPR_I64_REM_U, EXPR_I64_ROL, EXPR_I64_ROR,
    EXPR_I64_SHL, EXPR_I64_SHR_S, EXPR_I64_SHR_U, EXPR_I64_STORE_MEM, EXPR_I64_STORE_MEM16, EXPR_I64_STORE_MEM32,
    EXPR_I64_STORE_MEM8, EXPR_I64_SUB, EXPR_I64_SUB128, EXPR_I64_S_CONVERT_F32, EXPR_I64_S_CONVERT_F64,
    EXPR_I64_S_CONVERT_I32, EXPR_I64_S_CONVERT_SAT_F32, EXPR_I64_S_CONVERT_SAT_F64, EXPR_I64_U_CONVERT_I32,
    EXPR_I64_U_CONVERT_SAT_F32, EXPR_I64_U_CONVERT_SAT_F64, EXPR_I64_XOR, EXPR_I8X16_ABS, EXPR_I8X16_ADD,
    EXPR_I8X16_ADD_SAT_S, EXPR_I8X16_ADD_SAT_U, EXPR_I8X16_ALL_TRUE, EXPR_I8X16_BIT_MASK, EXPR_I8X16_EQ,
    EXPR_I8X16_EXTRACT_LANE_S, EXPR_I8X16_EXTRACT_LANE_U, EXPR_I8X16_GE_S, EXPR_I8X16_GE_U, EXPR_I8X16_GT_S,
    EXPR_I8X16_GT_U, EXPR_I8X16_LE_S, EXPR_I8X16_LE_U, EXPR_I8X16_LT_S, EXPR_I8X16_LT_U, EXPR_I8X16_MAX_S,
    EXPR_I8X16_MAX_U, EXPR_I8X16_MIN_S, EXPR_I8X16_MIN_U, EXPR_I8X16_NE, EXPR_I8X16_NEG, EXPR_I8X16_POPCNT,
    EXPR_I8X16_RELAXED_LANE_SELECT, EXPR_I8X16_RELAXED_SWIZZLE, EXPR_I8X16_REPLACE_LANE, EXPR_I8X16_ROUNDING_AVERAGE_U,
    EXPR_I8X16_SHL, EXPR_I8X16_SHR_S, EXPR_I8X16_SHR_U, EXPR_I8X16_SHUFFLE, EXPR_I8X16_SPLAT, EXPR_I8X16_SUB,
    EXPR_I8X16_SUB_SAT_S, EXPR_I8X16_SUB_SAT_U, EXPR_I8X16_SWIZZLE, EXPR_I8X16_S_CONVERT_I16X8,
    EXPR_I8X16_U_CONVERT_I16X8, EXPR_IF, EXPR_LOCAL_GET, EXPR_LOCAL_SET, EXPR_LOCAL_TEE, EXPR_LOOP, EXPR_MEMORY_GROW,
    EXPR_MEMORY_SIZE, EXPR_NOP, EXPR_REF_AS_NON_NULL, EXPR_REF_CAST, EXPR_REF_CAST_DESC_EQ, EXPR_REF_CAST_DESC_EQ_NULL,
    EXPR_REF_CAST_NULL, EXPR_REF_EQ, EXPR_REF_FUNC, EXPR_REF_GET_DESC, EXPR_REF_I31, EXPR_REF_IS_NULL, EXPR_REF_NULL,
    EXPR_REF_TEST, EXPR_REF_TEST_NULL, EXPR_RETHROW, EXPR_RETURN, EXPR_RETURN_CALL, EXPR_RETURN_CALL_INDIRECT,
    EXPR_RETURN_CALL_REF, EXPR_S128_AND, EXPR_S128_AND_NOT, EXPR_S128_CONST, EXPR_S128_LOAD16X4_S,
    EXPR_S128_LOAD16X4_U, EXPR_S128_LOAD16_LANE, EXPR_S128_LOAD16_SPLAT, EXPR_S128_LOAD32X2_S, EXPR_S128_LOAD32X2_U,
    EXPR_S128_LOAD32_LANE, EXPR_S128_LOAD32_SPLAT, EXPR_S128_LOAD32_ZERO, EXPR_S128_LOAD64_LANE,
    EXPR_S128_LOAD64_SPLAT, EXPR_S128_LOAD64_ZERO, EXPR_S128_LOAD8X8_S, EXPR_S128_LOAD8X8_U, EXPR_S128_LOAD8_LANE,
    EXPR_S128_LOAD8_SPLAT, EXPR_S128_LOAD_MEM, EXPR_S128_NOT, EXPR_S128_OR, EXPR_S128_SELECT, EXPR_S128_STORE16_LANE,
    EXPR_S128_STORE32_LANE, EXPR_S128_STORE64_LANE, EXPR_S128_STORE8_LANE, EXPR_S128_STORE_MEM, EXPR_S128_XOR,
    EXPR_SELECT, EXPR_SELECT_WITH_TYPE, EXPR_STRUCT_ATOMIC_ADD, EXPR_STRUCT_ATOMIC_AND,
    EXPR_STRUCT_ATOMIC_COMPARE_EXCHANGE, EXPR_STRUCT_ATOMIC_EXCHANGE, EXPR_STRUCT_ATOMIC_GET, EXPR_STRUCT_ATOMIC_GET_S,
    EXPR_STRUCT_ATOMIC_GET_U, EXPR_STRUCT_ATOMIC_OR, EXPR_STRUCT_ATOMIC_SET, EXPR_STRUCT_ATOMIC_SUB,
    EXPR_STRUCT_ATOMIC_XOR, EXPR_STRUCT_GET, EXPR_STRUCT_GET_S, EXPR_STRUCT_GET_U, EXPR_STRUCT_NEW,
    EXPR_STRUCT_NEW_DEFAULT, EXPR_STRUCT_NEW_DEFAULT_DESC, EXPR_STRUCT_NEW_DESC, EXPR_STRUCT_SET, EXPR_TABLE_COPY,
    EXPR_TABLE_FILL, EXPR_TABLE_GET, EXPR_TABLE_GROW, EXPR_TABLE_SET, EXPR_TABLE_SIZE, EXPR_THROW, EXPR_TRY,
    EXPR_TRY_TABLE, EXPR_V128_ANY_TRUE, WasmOpcode, WasmOpcodes,
};
use crate::src::wasm::wasm_subtyping::to_top_type;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use crate::third_party::libc__::src::src::string::to_string;
use rt::{Place as _, Ptr, Text as _};

/// Defines what expressions should be generated by the fuzzer besides the MVP
/// ones.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WasmModuleGenerationOption {
    GenerateSIMD,
    GenerateWasmGC,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExportData {
    pub name: string,
    pub sig: Ptr<FunctionSig>,
    pub sig_index: ModuleTypeIndex,
    pub module_name: string,
    pub index: u32,
}

impl ExportData {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            name: string::new_move(other.name.p()),
            sig: other.sig,
            sig_index: other.sig_index,
            module_name: string::new_move(other.module_name.p()),
            index: other.index,
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.module_name.destroy();
        self.name.destroy();
    }
}

rt::forward!(ExportData as NewWithZone<Ptr<ExportData>, false, (), (), (), false>: new(other: Ptr<ExportData>) -> Self = Self::new_move);

impl ExportData {
    #[inline]
    pub unsafe fn new(name: Ptr<string>, sig: Ptr<FunctionSig>, module_name: Ptr<string>, index: u32) -> Self {
        Self {
            name: string::new_move(name),
            sig,
            sig_index: rt::room!(ModuleTypeIndex),
            module_name: string::new_move(module_name),
            index,
        }
    }
}

impl rt::Destroy for ExportData {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExportData) { ExportData::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleGenerationOptions {
    pub base: EnumSet<WasmModuleGenerationOption>,
}

rt::derives!(WasmModuleGenerationOptions, base: EnumSet<WasmModuleGenerationOption>);

impl WasmModuleGenerationOptions {
    /// Implicitly construct from a `base::EnumSet` (this allows to use `EnumSet`'s
    /// operators on a `WasmModuleGenerationOptions` object).
    #[inline]
    pub unsafe fn new(options: EnumSet<WasmModuleGenerationOption>) -> Self { Self { base: options } }

    #[inline]
    pub unsafe fn generate_simd(self) -> bool { self.contains(WasmModuleGenerationOption::GenerateSIMD) }

    #[inline]
    pub unsafe fn generate_wasm_gc(self) -> bool { self.contains(WasmModuleGenerationOption::GenerateWasmGC) }

    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn mvp() -> Self { Self::new(<EnumSet<WasmModuleGenerationOption>>::new()) }

    #[inline]
    pub unsafe fn simd() -> Self { Self::new(EnumSet::<WasmModuleGenerationOption, i32> { bits: 1, _of: PhantomData }) }

    #[inline]
    pub unsafe fn wasm_gc() -> Self {
        Self::new(EnumSet::<WasmModuleGenerationOption, i32> { bits: 2, _of: PhantomData })
    }

    #[inline]
    pub unsafe fn all() -> Self { Self::new(EnumSet::<WasmModuleGenerationOption, i32> { bits: 3, _of: PhantomData }) }
}

// This whole compilation unit should only be included in non-official builds to
// reduce binary size (it's a testing-only implementation which lives in src/ so
// that the generate_random_wasm_module runtime function can use it).  We normally
// disable V8_WASM_RANDOM_FUZZERS in official builds.

pub const MAX_ARRAYS: i32 = 3;

pub const MAX_STRUCTS: i32 = 4;

pub const MAX_STRUCT_FIELDS: i32 = 4;

pub const MAX_GLOBALS: i32 = 64;

pub const MAX_LOCALS: u32 = 32;

pub const MAX_PARAMETERS: i32 = 15;

pub const MAX_RETURNS: i32 = 15;

pub const MAX_EXCEPTIONS: i32 = 4;

pub const MAX_TABLES: i32 = 4;

pub const MAX_MEMORIES: i32 = 4;

pub const MAX_ARRAY_SIZE: i32 = 20;

pub const MAX_PASSIVE_DATA_SEGMENTS: i32 = 2;

pub const MAX_RECURSION_DEPTH: u32 = 64;

pub const MAX_CATCH_CASES: i32 = 6;

pub unsafe fn max_table_size() -> i32 { (V8_FLAGS.wasm_max_table_size.value() as i32).min(32) }

pub unsafe fn max_num_of_functions() -> i32 { V8_FLAGS.max_wasm_functions.value().min(4) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringImports {
    pub cast: u32,
    pub test: u32,
    pub from_char_code: u32,
    pub from_code_point: u32,
    pub char_code_at: u32,
    pub code_point_at: u32,
    pub length: u32,
    pub concat: u32,
    pub substring: u32,
    pub equals: u32,
    pub compare: u32,
    pub from_char_code_array: u32,
    pub into_char_code_array: u32,
    pub measure_string_as_utf8: u32,
    pub encode_string_into_utf8_array: u32,
    pub encode_string_to_utf8_array: u32,
    pub decode_string_from_utf8_array: u32,
    /// These aren't imports, but closely related, so store them here as well:
    pub array_i16: ModuleTypeIndex,
    pub array_i8: ModuleTypeIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataRange {
    /// data is used for general random values for fuzzing.
    pub data: Vector<u8>,
    /// The RNG is used for generating random values (i32.consts etc.) for which
    /// the quality of the input is less important.
    pub rng: RandomNumberGenerator,
}

impl DataRange {
    #[inline]
    pub unsafe fn construct(&self, data: Vector<u8>, seed: isize) {
        self.m().data = data;
        self.rng.construct_with_seed(if seed == -1 { self.get_isize() } else { seed });
    }

    /// To generate wasm simd opcodes that can be merged into 256-bit in revec
    /// phase.
    #[inline]
    pub unsafe fn clone(&self, ret: Ptr<Self>) { ret.construct(self.data, self.rng.initial_seed()); }

    /// Don't accidentally pass DataRange by value. This will reuse bytes and might
    /// lead to OOM because the end might not be reached.
    /// Define move constructor and move assignment, disallow copy constructor and
    /// copy assignment (below).
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let this = Self { data: other.data, rng: other.rng };
        other.m().data = Vector::<u8>::new();
        this
    }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.data.size() }

    #[inline]
    pub unsafe fn split(&self, ret: Ptr<Self>) {
        // As we might split many times, only use 2 bytes if the data size is large.
        let random_choice =
            if self.data.size() > u8::MAX as usize { self.get_u16() as i32 } else { self.get_u8() as i32 } as u16;
        let num_bytes = rt::rem(random_choice as usize, self.data.size().max(1)) as u16;
        let new_seed = self.rng.initial_seed() ^ self.rng.next_int64();
        ret.construct(self.data.sub_vector(0, num_bytes as usize), new_seed);
        self.data.add_assign(num_bytes as usize);
    }

    #[inline]
    pub unsafe fn get_pseudo_random_f64(&self) -> f64 {
        // Special handling for signed integers: Calling getPseudoRandom<int32_t, 1>
        // () should be equal to getPseudoRandom<int8_t>(). (The next_bytes() below
        // does not achieve that due to depending on endianness and either never
        // generating negative values or filling in the highest significant bits
        // which would be unexpected).
        let mut result: f64 = 0.0;
        self.rng.next_bytes(result.p().cast(), 8);
        result
    }

    #[inline]
    pub unsafe fn get_pseudo_random_f32(&self) -> f32 {
        // Special handling for signed integers: Calling getPseudoRandom<int32_t, 1>
        // () should be equal to getPseudoRandom<int8_t>(). (The next_bytes() below
        // does not achieve that due to depending on endianness and either never
        // generating negative values or filling in the highest significant bits
        // which would be unexpected).
        let mut result: f32 = 0.0;
        self.rng.next_bytes(result.p().cast(), 4);
        result
    }

    #[inline]
    pub unsafe fn get_pseudo_random_i32<const MAX_BYTES: usize>(&self) -> i32 {
        // Special handling for signed integers: Calling getPseudoRandom<int32_t, 1>
        // () should be equal to getPseudoRandom<int8_t>(). (The next_bytes() below
        // does not achieve that due to depending on endianness and either never
        // generating negative values or filling in the highest significant bits
        // which would be unexpected).
        match MAX_BYTES {
            1 => self.get_pseudo_random_u8() as i8 as i32,
            2 => self.get_pseudo_random_u16() as i16 as i32,
            4 => self.get_pseudo_random::<4>() as i32,
            _ => self.get_pseudo_random::<MAX_BYTES>() as i32,
        }
    }

    #[inline]
    pub unsafe fn get_pseudo_random_isize<const MAX_BYTES: usize>(&self) -> isize {
        // Special handling for signed integers: Calling getPseudoRandom<int32_t, 1>
        // () should be equal to getPseudoRandom<int8_t>(). (The next_bytes() below
        // does not achieve that due to depending on endianness and either never
        // generating negative values or filling in the highest significant bits
        // which would be unexpected).
        match MAX_BYTES {
            1 => self.get_pseudo_random_u8() as i8 as isize,
            2 => self.get_pseudo_random_u16() as i16 as isize,
            4 => self.get_pseudo_random::<4>() as i32 as isize,
            _ => self.get_pseudo_random_usize::<MAX_BYTES>() as isize,
        }
    }

    #[inline]
    pub unsafe fn get_pseudo_random<const MAX_BYTES: usize>(&self) -> u32 {
        // Special handling for signed integers: Calling getPseudoRandom<int32_t, 1>
        // () should be equal to getPseudoRandom<int8_t>(). (The next_bytes() below
        // does not achieve that due to depending on endianness and either never
        // generating negative values or filling in the highest significant bits
        // which would be unexpected).
        let mut result: u32 = 0;
        self.rng.next_bytes(result.p().cast(), MAX_BYTES);
        result
    }

    #[inline]
    pub unsafe fn get_pseudo_random_usize<const MAX_BYTES: usize>(&self) -> usize {
        // Special handling for signed integers: Calling getPseudoRandom<int32_t, 1>
        // () should be equal to getPseudoRandom<int8_t>(). (The next_bytes() below
        // does not achieve that due to depending on endianness and either never
        // generating negative values or filling in the highest significant bits
        // which would be unexpected).
        let mut result: usize = 0;
        self.rng.next_bytes(result.p().cast(), MAX_BYTES);
        result
    }

    #[inline]
    pub unsafe fn get_pseudo_random_u8(&self) -> u8 {
        // Special handling for signed integers: Calling getPseudoRandom<int32_t, 1>
        // () should be equal to getPseudoRandom<int8_t>(). (The next_bytes() below
        // does not achieve that due to depending on endianness and either never
        // generating negative values or filling in the highest significant bits
        // which would be unexpected).
        let mut result: u8 = 0;
        self.rng.next_bytes(result.p().cast(), 1);
        result
    }

    #[inline]
    pub unsafe fn get_pseudo_random_u16(&self) -> u16 {
        // Special handling for signed integers: Calling getPseudoRandom<int32_t, 1>
        // () should be equal to getPseudoRandom<int8_t>(). (The next_bytes() below
        // does not achieve that due to depending on endianness and either never
        // generating negative values or filling in the highest significant bits
        // which would be unexpected).
        let mut result: u16 = 0;
        self.rng.next_bytes(result.p().cast(), 2);
        result
    }

    #[inline]
    pub unsafe fn get_isize(&self) -> isize {
        // Bool needs special handling (see template specialization below).
        // We want to support the case where we have less than sizeof(T) bytes
        // remaining in the slice. We'll just use what we have, so we get a bit of
        // randomness when there are still some bytes left. If size == 0, get<T>()
        // returns the type's value-initialized value.
        let num_bytes: usize = size_of::<isize>().min(self.data.size());
        let mut result: isize = 0;
        rt::memcpy(result.p().cast::<rt::c_void>(), self.data.begin().cast::<rt::c_void>(), num_bytes);
        self.data.add_assign(num_bytes);
        result
    }

    #[inline]
    pub unsafe fn get_u8(&self) -> u8 {
        // Bool needs special handling (see template specialization below).
        // We want to support the case where we have less than sizeof(T) bytes
        // remaining in the slice. We'll just use what we have, so we get a bit of
        // randomness when there are still some bytes left. If size == 0, get<T>()
        // returns the type's value-initialized value.
        let num_bytes: usize = size_of::<u8>().min(self.data.size());
        let mut result: u8 = 0;
        rt::memcpy(result.p().cast::<rt::c_void>(), self.data.begin().cast::<rt::c_void>(), num_bytes);
        self.data.add_assign(num_bytes);
        result
    }

    #[inline]
    pub unsafe fn get_u32(&self) -> u32 {
        // Bool needs special handling (see template specialization below).
        // We want to support the case where we have less than sizeof(T) bytes
        // remaining in the slice. We'll just use what we have, so we get a bit of
        // randomness when there are still some bytes left. If size == 0, get<T>()
        // returns the type's value-initialized value.
        let num_bytes: usize = size_of::<u32>().min(self.data.size());
        let mut result: u32 = 0;
        rt::memcpy(result.p().cast::<rt::c_void>(), self.data.begin().cast::<rt::c_void>(), num_bytes);
        self.data.add_assign(num_bytes);
        result
    }

    #[inline]
    pub unsafe fn get_usize(&self) -> usize {
        // Bool needs special handling (see template specialization below).
        // We want to support the case where we have less than sizeof(T) bytes
        // remaining in the slice. We'll just use what we have, so we get a bit of
        // randomness when there are still some bytes left. If size == 0, get<T>()
        // returns the type's value-initialized value.
        let num_bytes: usize = size_of::<usize>().min(self.data.size());
        let mut result: usize = 0;
        rt::memcpy(result.p().cast::<rt::c_void>(), self.data.begin().cast::<rt::c_void>(), num_bytes);
        self.data.add_assign(num_bytes);
        result
    }

    #[inline]
    pub unsafe fn get_u16(&self) -> u16 {
        // Bool needs special handling (see template specialization below).
        // We want to support the case where we have less than sizeof(T) bytes
        // remaining in the slice. We'll just use what we have, so we get a bit of
        // randomness when there are still some bytes left. If size == 0, get<T>()
        // returns the type's value-initialized value.
        let num_bytes: usize = size_of::<u16>().min(self.data.size());
        let mut result: u16 = 0;
        rt::memcpy(result.p().cast::<rt::c_void>(), self.data.begin().cast::<rt::c_void>(), num_bytes);
        self.data.add_assign(num_bytes);
        result
    }

    /// Explicit specialization must be defined outside of class body.
    pub unsafe fn get_bool(&self) -> bool {
        // The general implementation above is not instantiable for bool, as that
        // would cause undefinied behaviour when memcpy'ing random bytes to the
        // bool. This can result in different observable side effects when invoking
        // get<bool> between debug and release version, which eventually makes the
        // code output different as well as raising various unrecoverable errors on
        // runtime.
        // Hence we specialize get<bool> to consume a full byte and use the least
        // significant bit only (0 == false, 1 == true).
        self.get_u8() as i32 % 2 != 0
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IncludeNumericTypes {
    IncludeNumericTypes = true as u32,
    ExcludeNumericTypes = false as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IncludePackedTypes {
    IncludePackedTypes = true as u32,
    ExcludePackedTypes = false as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IncludeAllGenerics {
    IncludeAllGenerics = true as u32,
    ExcludeSomeGenerics = false as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IncludeS128 {
    IncludeS128 = true as u32,
    ExcludeS128 = false as u32,
}

/// Chooses one `ValueType` randomly based on `options` and the enums specified
/// above.
pub unsafe fn get_value_type_helper(
    options: WasmModuleGenerationOptions,
    data: Ptr<DataRange>,
    num_nullable_types: u32,
    num_non_nullable_types: u32,
    include_numeric_types: IncludeNumericTypes,
    include_packed_types: IncludePackedTypes,
    include_all_generics: IncludeAllGenerics,
    include_s128: IncludeS128,
) -> ValueType {
    // Create and fill a vector of potential types to choose from.
    rt::object!(SmallVector<ValueType, 32>, types = <SmallVector<ValueType, 32>>::construct());
    // Numeric non-wasmGC types.
    if !matches!(include_numeric_types, IncludeNumericTypes::ExcludeNumericTypes) {
        // Many "general-purpose" instructions return i32, so give that a higher
        // probability (such as 3x).
        types.insert_initializer_list(
            types.end_mut(),
            initializer_list::of(&[
                WASM_I32.to_value_type(),
                WASM_I32.to_value_type(),
                WASM_I32.to_value_type(),
                WASM_I64.to_value_type(),
                WASM_F32.to_value_type(),
                WASM_F64.to_value_type(),
            ]),
        );
        // SIMD type.
        if options.generate_simd() && !matches!(include_s128, IncludeS128::ExcludeS128) {
            types.push_back(WASM_S128.to_value_type());
        }
    }
    // The MVP types: apart from numeric types, contains only the non-nullable
    // funcRef. We don't add externRef, because for externRef globals we generate
    // initialiser expressions where we need wasmGC types. Also, externRef is not
    // really useful for the MVP fuzzer, as there is nothing that we could
    // generate.
    types.push_back(WASM_FUNC_REF.to_value_type());
    // wasm_gc types (including user-defined types).
    // Decide if the return type will be nullable or not.
    let nullable: bool = if options.generate_wasm_gc() { data.get_bool() } else { false };
    if options.generate_wasm_gc() {
        types.push_back(WASM_I31_REF.to_value_type());
        if !matches!(include_numeric_types, IncludeNumericTypes::ExcludeNumericTypes)
            && !matches!(include_packed_types, IncludePackedTypes::ExcludePackedTypes)
        {
            types.insert_initializer_list(
                types.end_mut(),
                initializer_list::of(&[WASM_I8.to_value_type(), WASM_I16.to_value_type()]),
            );
        }
        if nullable {
            types.insert_initializer_list(
                types.end_mut(),
                initializer_list::of(&[
                    WASM_NULL_REF.to_value_type(),
                    WASM_NULL_EXTERN_REF.to_value_type(),
                    WASM_NULL_FUNC_REF.to_value_type(),
                ]),
            );
        }
        if nullable || !matches!(include_all_generics, IncludeAllGenerics::ExcludeSomeGenerics) {
            types.insert_initializer_list(
                types.end_mut(),
                initializer_list::of(&[
                    WASM_STRUCT_REF.to_value_type(),
                    WASM_ARRAY_REF.to_value_type(),
                    WASM_ANY_REF.to_value_type(),
                    WASM_EQ_REF.to_value_type(),
                    WASM_EXTERN_REF.to_value_type(),
                ]),
            );
        }
    }
    // The last index of user-defined types allowed is different based on the
    // nullability of the output. User-defined types are function signatures or
    // structs and arrays (in case of wasmGC).
    let num_user_defined_types: u32 = if nullable { num_nullable_types } else { num_non_nullable_types };
    // Conceptually, user-defined types are added to the end of the list. Pick a
    // random one among them.
    let chosen_id = rt::rem(data.get_u8() as usize, types.size().wrapping_add(num_user_defined_types as usize)) as u32;
    let nullability: Nullability = if nullable { Nullability::Nullable } else { Nullability::NonNullable };
    if chosen_id as usize >= types.size() {
        // Return user-defined type.
        // unknown
        return ValueType::ref_maybe_null_module_type_index(
            ModuleTypeIndex { base: TypeIndex { index: chosen_id.wrapping_sub(types.size() as u32) } },
            nullability,
            SharedFlag::new(false),
            RefTypeKind::Other,
        );
    }
    // If returning a reference type, fix its nullability according to {nullable}.
    if types.index_mut(chosen_id as usize).is_ref() {
        return ValueType::ref_maybe_null(types.index_mut(chosen_id as usize).heap_type(), nullability);
    }
    // Otherwise, just return the picked type.
    *types.index_mut(chosen_id as usize)
}

pub unsafe fn get_value_type(options: WasmModuleGenerationOptions, data: Ptr<DataRange>, num_types: u32) -> ValueType {
    get_value_type_helper(
        options,
        data,
        num_types,
        num_types,
        IncludeNumericTypes::IncludeNumericTypes,
        IncludePackedTypes::ExcludePackedTypes,
        IncludeAllGenerics::IncludeAllGenerics,
        IncludeS128::IncludeS128,
    )
}

pub unsafe fn generate_passive_data_segment(range: Ptr<DataRange>, builder: Ptr<WasmModuleBuilder>) {
    let length = range.get_u8() as i32 % 65;
    let data = ZoneVector::<u8>::with_size_u8(length as usize, builder.zone());
    for i in 0..length {
        *data.index_mut(i as usize).m() = range.get_pseudo_random_u8();
    }
    builder.add_passive_data_segment(data.data_mut(), data.size() as u32);
}

pub unsafe fn generate_ref_type_element_segment(
    range: Ptr<DataRange>,
    builder: Ptr<WasmModuleBuilder>,
    element_type: ValueType,
) -> u32 {
    rt::dcheck!(element_type.base.is_ref());
    rt::dcheck!(element_type.base.has_index());
    rt::local!(
        segment = WasmModuleBuilderWasmElemSegment::construct_with_declarative(
            builder.zone(),
            element_type,
            false,
            WasmInitExpr::ref_null_const(element_type.heap_type())
        )
    );
    let element_count = (range.get_u8() as i32 % 11) as usize;
    for _ in 0..element_count {
        segment.entries.emplace_back_4(
            Ptr::to(&mut WasmElemSegmentEntryKind::RefNullEntry),
            Ptr::to(&mut element_type.ref_index().index),
        );
    }
    rt::local!(t, WasmModuleBuilderWasmElemSegment);
    builder.add_element_segment({
        t.construct_move(segment);
        t
    })
}

pub unsafe fn generate_types(
    ret: Ptr<vector<ValueType, allocator<ValueType>>>,
    options: WasmModuleGenerationOptions,
    data: Ptr<DataRange>,
    num_ref_types: u32,
) {
    *ret.m() = vector::new();
    let _types = rt::guard(ret);
    let num_params = data.get_u8() as i32 % (MAX_PARAMETERS + 1);
    ret.reserve(num_params as usize);
    for _ in 0..num_params {
        ret.push_back_move(get_value_type(options, data, num_ref_types));
    }
    core::mem::forget(_types);
}

pub unsafe fn create_signature(
    zone: Ptr<Zone>,
    param_types: Vector<ValueType>,
    return_types: Vector<ValueType>,
) -> Ptr<FunctionSig> {
    let builder = SignatureBuilder::<FunctionSig, ValueType>::new(zone, return_types.size(), param_types.size());
    for type_ in rt::each(param_types.begin(), param_types.end()) {
        builder.add_param(*type_);
    }
    for type_ in rt::each(return_types.begin(), return_types.end()) {
        builder.add_return(*type_);
    }
    builder.get()
}

/// Updates generated ValueTypes to have the right RefTypeKind (which isn't
/// known when the types are generated).
/// See ModuleDecoderImpl::finalize_recgroup for the production code equivalent.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesFixer {
    pub kinds: vector<RefTypeKind, allocator<RefTypeKind>>,
}

impl TypesFixer {
    #[inline]
    pub unsafe fn new() -> Self { Self { kinds: vector::new() } }

    #[inline]
    pub unsafe fn destroy(&self) { self.kinds.destroy(); }

    #[inline]
    pub unsafe fn init(&self, builder: Ptr<WasmModuleBuilder>) {
        let num_types = builder.num_types() as u32;
        self.kinds.resize(num_types as usize);
        const { assert!(RefTypeKind::Array as u8 == RefTypeKind::Array as u8) };
        const { assert!(RefTypeKind::Struct as u8 == RefTypeKind::Struct as u8) };
        const { assert!(RefTypeKind::Function as u8 == RefTypeKind::Function as u8) };
        const { assert!(RefTypeKind::Cont as u8 == RefTypeKind::Cont as u8) };
        for i in 0..num_types {
            *self.kinds.index_mut(i as usize).m() = RefTypeKind::from_raw(
                builder.get_type_unsafe(ModuleTypeIndex { base: TypeIndex { index: i } }).kind as u8,
            );
        }
    }

    #[inline]
    pub unsafe fn fixup_value_type(&self, type_: Ptr<ValueType>) {
        if !type_.has_index() {
            return;
        }
        if !matches!(type_.ref_type_kind(), RefTypeKind::Other) {
            return;
        }
        // DCHECK(type->ref_index().index < kinds.size());
        type_.populate(SharedFlag::new(false), *self.kinds.index(type_.ref_index().index as usize));
    }

    #[inline]
    pub unsafe fn fixup_typedef(&self, type_: Ptr<TypeDefinition>) {
        match type_.kind {
            TypeDefinition::FUNCTION => {
                let all = type_.function_sig.all();
                let storage = all.begin();
                let count = all.size();
                for i in 0..count {
                    self.fixup_value_type(storage.add(i));
                }
            }
            TypeDefinition::STRUCT => {
                let count = (*type_.struct_type()).field_count() as usize;
                let storage = (*type_.struct_type()).fields().begin_2();
                for i in 0..count {
                    self.fixup_value_type(storage.add(i));
                }
            }
            TypeDefinition::ARRAY => {
                self.fixup_value_type((*type_.array_type()).element_type_writable_ptr());
            }
            TypeDefinition::CONT => {
                unimplemented!();
            }
            _ => {}
        }
    }
}

impl rt::Destroy for TypesFixer {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypesFixer) { TypesFixer::destroy(&*this) }
}

/// GeneratorAlternativesPerOption allows to statically precompute the generator
/// arrays for different {WasmModuleGenerationOptions}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratorAlternativesPerOption<
    const NUM_MVP: usize,
    const ADDITIONAL_SIMD: usize,
    const ADDITIONAL_WASM_GC: usize,
    const N: usize,
    const M: usize,
    const K: usize,
> {
    pub mvp: array<rt::MemberFn, NUM_MVP>,
    pub simd: array<rt::MemberFn, N>,
    pub wasmgc: array<rt::MemberFn, M>,
    pub all: array<rt::MemberFn, K>,
}

pub type GeneratorAlternativesPerOption108 = GeneratorAlternativesPerOption<108, 14, 32, 122, 140, 154>;

pub type GeneratorAlternativesPerOption42 = GeneratorAlternativesPerOption<42, 1, 2, 43, 44, 45>;

pub type GeneratorAlternativesPerOption43 = GeneratorAlternativesPerOption<43, 5, 8, 48, 51, 56>;

pub type GeneratorAlternativesPerOption94 = GeneratorAlternativesPerOption<94, 1, 17, 95, 111, 112>;

impl<
    const NUM_MVP: usize,
    const ADDITIONAL_SIMD: usize,
    const ADDITIONAL_WASM_GC: usize,
    const N: usize,
    const M: usize,
    const K: usize,
> GeneratorAlternativesPerOption<NUM_MVP, ADDITIONAL_SIMD, ADDITIONAL_WASM_GC, N, M, K>
{
    #[inline]
    pub unsafe fn get_alternatives(&self, options: WasmModuleGenerationOptions) -> Vector<rt::MemberFn> {
        match options.to_integral() {
            // 0
            0 => return vector_of(self.mvp.p()),
            // 1
            1 => return vector_of(self.simd.p()),
            // 2
            2 => return vector_of(self.wasmgc.p()),
            // 3
            3 => return vector_of(self.all.p()),
            _ => {}
        }
        unreachable!()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BodyGen {
    pub options: WasmModuleGenerationOptions,
    pub builder: Ptr<WasmFunctionBuilder>,
    pub blocks: VectorValueType,
    pub functions: Ptr<vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>>,
    pub function_types: vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>,
    pub locals: vector<ValueType, allocator<ValueType>>,
    pub globals: vector<ValueType, allocator<ValueType>>,
    /// indexes into {globals}.
    pub mutable_globals: vector<u8, allocator<u8>>,
    pub recursion_depth: u32,
    pub catch_blocks: vector<i32, allocator<i32>>,
    pub structs: Ptr<vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>>,
    pub arrays: Ptr<vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>>,
    pub string_imports: Ptr<StringImports>,
    pub module_imports: Ptr<vector<ExportData, allocator<ExportData>>>,
    pub types_fixer: Ptr<TypesFixer>,
    pub locals_initialized: bool,
}

impl BodyGen {
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        self.m().options = other.options;
        self.m().builder = other.builder;
        self.m().blocks = VectorValueType::new_copy_vector(other.blocks.p());
        self.m().functions = other.functions;
        self.m().function_types = vector::new_copy(other.function_types.p());
        self.m().locals = vector::new_copy(other.locals.p());
        self.m().globals = vector::new_copy(other.globals.p());
        self.m().mutable_globals = vector::new_copy(other.mutable_globals.p());
        self.m().recursion_depth = other.recursion_depth;
        self.m().catch_blocks = vector::new_copy(other.catch_blocks.p());
        self.m().structs = other.structs;
        self.m().arrays = other.arrays;
        self.m().string_imports = other.string_imports;
        self.m().module_imports = other.module_imports;
        self.m().types_fixer = other.types_fixer;
        self.m().locals_initialized = other.locals_initialized;
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.catch_blocks.destroy();
        self.mutable_globals.destroy();
        self.globals.destroy();
        self.locals.destroy();
        self.function_types.destroy();
        self.blocks.destroy_2();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockScope {
    pub gen_: Ptr<BodyGen>,
    pub emit_end: bool,
}

impl BlockScope {
    #[inline]
    pub unsafe fn new(
        gen_: Ptr<BodyGen>,
        block_type: WasmOpcode,
        param_types: Vector<ValueType>,
        result_types: Vector<ValueType>,
        br_types: Vector<ValueType>,
        emit_end: bool,
    ) -> Self {
        let this = Self { gen_, emit_end };
        gen_.blocks.emplace_back_5(Ptr::to(&mut br_types.begin()), Ptr::to(&mut br_types.end()));
        gen_.builder.emit_byte(block_type as u8);
        if param_types.size() == 0 && result_types.size() == 0 {
            gen_.builder.emit_value_type(WASM_VOID.to_value_type());
            return this;
        }
        if param_types.size() == 0 && result_types.size() == 1 {
            gen_.builder.emit_value_type(*result_types.index(0));
            return this;
        }
        // Multi-value block.
        let zone = gen_.builder.builder().zone();
        let builder = SignatureBuilder::<FunctionSig, ValueType>::new(zone, result_types.size(), param_types.size());
        for type_ in rt::each(param_types.begin(), param_types.end()) {
            rt::dcheck!(!WASM_VOID.base.eq(*type_));
            builder.add_param(*type_);
        }
        for type_ in rt::each(result_types.begin(), result_types.end()) {
            rt::dcheck!(!WASM_VOID.base.eq(*type_));
            builder.add_return(*type_);
        }
        let sig = builder.get();
        let is_final = true;
        let sig_id = gen_.builder.builder().add_signature(sig, is_final, NO_SUPER_TYPE);
        gen_.builder.emit_i32_v(sig_id);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if self.emit_end {
            self.gen_.builder.emit(EXPR_END);
        }
        self.gen_.blocks.pop_back_2();
    }
}

impl rt::Destroy for BlockScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut BlockScope) { BlockScope::destroy(&*this) }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IfType {
    If,
    IfElse,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BodyGenCatchCase {
    pub tag_index: i32,
    pub kind: CatchKind,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CallKind {
    CallDirect,
    CallIndirect,
    CallRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BodyGenVar {
    pub index: u32,
    pub type_: ValueType,
}

impl BodyGenVar {
    #[inline]
    pub unsafe fn new() -> Self { Self { index: 0, type_: WASM_VOID.to_value_type() } }

    #[inline]
    pub unsafe fn with_index(index: u32, type_: ValueType) -> Self { Self { index, type_ } }

    #[inline]
    pub unsafe fn is_valid(self) -> bool { !WASM_VOID.eq(self.type_) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratorRecursionScope {
    pub gen_: Ptr<BodyGen>,
}

impl GeneratorRecursionScope {
    #[inline]
    pub unsafe fn new(gen_: Ptr<BodyGen>) -> Self {
        let this = Self { gen_ };
        gen_.m().recursion_depth = gen_.recursion_depth.wrapping_add(1);
        rt::dcheck!(gen_.recursion_depth <= MAX_RECURSION_DEPTH);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        rt::dcheck!(self.gen_.recursion_depth > 0);
        self.gen_.m().recursion_depth = self.gen_.recursion_depth.wrapping_sub(1);
    }
}

impl rt::Destroy for GeneratorRecursionScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut GeneratorRecursionScope) { GeneratorRecursionScope::destroy(&*this) }
}

impl BodyGen {
    #[inline]
    pub unsafe fn op_2<const OP: u32, const ARGS0: u8>(&self, data: Ptr<DataRange>) {
        self.generate::<ARGS0>(data);
        self.builder.emit(OP);
    }

    #[inline]
    pub unsafe fn op<const OP: u32, const ARGS0: u8>(&self, data: Ptr<DataRange>) {
        self.generate_2::<ARGS0, ARGS0>(data);
        self.builder.emit(OP);
    }

    #[inline]
    pub unsafe fn op_i32<const ARGS0: u8>(&self, data: Ptr<DataRange>) {
        self.generate_data_range::<ARGS0, ARGS0, { ValueKind::I32 as u8 }>(data);
        self.builder.emit(EXPR_SELECT);
    }

    #[inline]
    pub unsafe fn block<const T: u8>(&self, data: Ptr<DataRange>) {
        self.block_value_type(
            Vector::new(),
            vector_of_initializer_list(initializer_list::of(&[ValueType::primitive_value_kind(ValueKind::from_raw(
                T,
            ))])),
            data,
        );
    }

    #[inline]
    pub unsafe fn loop_<const T: u8>(&self, data: Ptr<DataRange>) {
        self.loop_value_type(
            Vector::new(),
            vector_of_initializer_list(initializer_list::of(&[ValueType::primitive_value_kind(ValueKind::from_raw(
                T,
            ))])),
            data,
        );
    }

    #[inline]
    pub unsafe fn finite_loop<const T: u8>(&self, data: Ptr<DataRange>) {
        self.finite_loop_value_type(
            Vector::new(),
            vector_of_initializer_list(initializer_list::of(&[ValueType::primitive_value_kind(ValueKind::from_raw(
                T,
            ))])),
            data,
        );
    }

    #[inline]
    pub unsafe fn if_<const T: u8, const TYPE: u32>(&self, data: Ptr<DataRange>) {
        let mut t = rt::room!([ValueType; 1]);
        self.if__value_type(
            Vector::new(),
            if T == ValueKind::Void as u8 {
                Vector::<ValueType>::new().to_vector()
            } else {
                t = [ValueType::primitive_value_kind(ValueKind::from_raw(T))];
                vector_of_initializer_list(initializer_list::<ValueType>::of(t.p().raw()))
            },
            IfType::from_raw(TYPE),
            data,
        );
    }

    #[inline]
    pub unsafe fn try_block<const T: u8>(&self, data: Ptr<DataRange>) {
        if !V8_FLAGS.wasm_legacy_eh.to_value() {
            self.generate_value_type(ValueType::primitive_value_kind(ValueKind::from_raw(T)), data);
            return;
        }
        self.try_block_helper(ValueType::primitive_value_kind(ValueKind::from_raw(T)), data);
    }

    #[inline]
    pub unsafe fn try_table_block<const T: u8>(&self, data: Ptr<DataRange>) {
        let mut return_types_arr: [ValueType; 1] = [ValueType::primitive_value_kind(ValueKind::from_raw(T))];
        let return_types = vector_of_with_size::<ValueType>(
            return_types_arr.p().cast(),
            if T == ValueKind::Void as u8 { 0i32 } else { 1i32 } as usize,
        );
        self.try_table_block_helper(Vector::new(), return_types.to_vector(), data);
    }

    #[inline]
    pub unsafe fn br_if<const WANTED_KIND: u8>(&self, data: Ptr<DataRange>) {
        // There is always at least the block representing the function body.
        // DCHECK(!blocks.empty());
        let target_block = rt::rem(data.get_u8() as usize, self.blocks.size()) as u32;
        let break_types = vector_of(self.blocks.index_mut(target_block as usize));
        self.generate_value_type_vector(break_types.to_vector(), data);
        self.generate_value_type(WASM_I32.to_value_type(), data);
        self.builder
            .emit_with_i32_v(EXPR_BR_IF, (self.blocks.size() as u32).wrapping_sub(1).wrapping_sub(target_block) as i32);
        let mut t = rt::room!([ValueType; 1]);
        self.consume_and_generate(
            break_types.to_vector(),
            if WANTED_KIND == ValueKind::Void as u8 {
                Vector::<ValueType>::new().to_vector()
            } else {
                t = [ValueType::primitive_value_kind(ValueKind::from_raw(WANTED_KIND))];
                vector_of_initializer_list(initializer_list::<ValueType>::of(t.p().raw()))
            },
            data,
        );
    }

    #[inline]
    pub unsafe fn br_on_null<const WANTED_KIND: u8>(&self, data: Ptr<DataRange>) {
        // DCHECK(!blocks.empty());
        let target_block = rt::rem(data.get_u8() as usize, self.blocks.size()) as u32;
        let break_types = vector_of(self.blocks.index_mut(target_block as usize));
        self.generate_value_type_vector(break_types.to_vector(), data);
        self.generate_ref(data);
        self.builder.emit_with_i32_v(
            EXPR_BR_ON_NULL,
            (self.blocks.size() as u32).wrapping_sub(1).wrapping_sub(target_block) as i32,
        );
        self.builder.emit(EXPR_DROP);
        let mut t = rt::room!([ValueType; 1]);
        self.consume_and_generate(
            break_types.to_vector(),
            if WANTED_KIND == ValueKind::Void as u8 {
                Vector::<ValueType>::new().to_vector()
            } else {
                t = [ValueType::primitive_value_kind(ValueKind::from_raw(WANTED_KIND))];
                vector_of_initializer_list(initializer_list::<ValueType>::of(t.p().raw()))
            },
            data,
        );
    }

    #[inline]
    pub unsafe fn br_on_non_null<const WANTED_KIND: u8>(&self, data: Ptr<DataRange>) {
        // DCHECK(!blocks.empty());
        let target_block = rt::rem(data.get_u8() as usize, self.blocks.size()) as u32;
        let break_types = vector_of(self.blocks.index_mut(target_block as usize));
        if break_types.empty() || !break_types.index(break_types.size().wrapping_sub(1)).is_ref() {
            // Invalid break_types for br_on_non_null.
            self.generate::<WANTED_KIND>(data);
            return;
        }
        self.generate_value_type_vector(break_types.to_vector(), data);
        self.builder.emit_with_i32_v(
            EXPR_BR_ON_NON_NULL,
            (self.blocks.size() as u32).wrapping_sub(1).wrapping_sub(target_block) as i32,
        );
        let mut t = rt::room!([ValueType; 1]);
        self.consume_and_generate(
            break_types.sub_vector(0, break_types.size().wrapping_sub(1)).to_vector(),
            if WANTED_KIND == ValueKind::Void as u8 {
                Vector::<ValueType>::new().to_vector()
            } else {
                t = [ValueType::primitive_value_kind(ValueKind::from_raw(WANTED_KIND))];
                vector_of_initializer_list(initializer_list::<ValueType>::of(t.p().raw()))
            },
            data,
        );
    }

    #[inline]
    pub unsafe fn br_table<const WANTED_KIND: u8>(&self, data: Ptr<DataRange>) {
        self.br_table_value_type(
            if WANTED_KIND == ValueKind::Void as u8 {
                WASM_VOID.to_value_type()
            } else {
                ValueType::primitive_value_kind(ValueKind::from_raw(WANTED_KIND))
            },
            data,
        );
    }

    #[inline]
    pub unsafe fn memop_2<const MEMORY_OP: u32>(&self, data: Ptr<DataRange>) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = MEMORY_OP as i32 >> 8 == ATOMIC_PREFIX as i32;
        let align = if is_atomic {
            Self::max_alignment(MEMORY_OP) as i32
        } else {
            data.get_pseudo_random_u8() as i32 % (Self::max_alignment(MEMORY_OP) as i32 + 1)
        } as u8;
        let memory_index = rt::rem(data.get_u8() as i32, self.builder.builder().num_memories()) as u8;
        let mut offset = data.get_u16() as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset = if self.builder.builder().is_memory64(memory_index as u32) {
                data.get_pseudo_random_usize::<8>() & 0x1ffffffff
            } else {
                data.get_pseudo_random::<4>() as usize
            };
        }
        // Generate the index and the arguments, if any.
        if self.builder.builder().is_memory64(memory_index as u32) {
            self.generate::<{ ValueKind::I64 as u8 }>(data);
        } else {
            self.generate::<{ ValueKind::I32 as u8 }>(data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && V8_FLAGS.wasm_acquire_release.to_value() {
            let acq_rel_randomness = data.get_u8();
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order = if (acq_rel_randomness & 2) != 0 {
                    MemoryOrdering::AtomicSeqCst
                } else {
                    MemoryOrdering::AtomicAcqRel
                } as u8;
                order_imm = if WasmOpcodes::is_atomic_rmw_opcode(MEMORY_OP) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::is_prefix_opcode((MEMORY_OP as i32 >> 8) as WasmOpcode) {
            // DCHECK(memory_op >> 8 == ATOMIC_PREFIX || memory_op >> 8 == SIMD_PREFIX);
            self.builder.emit_with_prefix(MEMORY_OP);
        } else {
            self.builder.emit(MEMORY_OP);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        self.builder.emit_u32_v_u32(align_byte);
        self.builder.emit_u32_v_u32(memory_index as u32);
        if emit_acq_rel {
            self.builder.emit_byte(order_imm);
        }
        self.builder.emit_u64_v(offset);
    }

    #[inline]
    pub unsafe fn memop_data_range<const MEMORY_OP: u32, const ARG_KINDS0: u8>(&self, data: Ptr<DataRange>) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = MEMORY_OP as i32 >> 8 == ATOMIC_PREFIX as i32;
        let align = if is_atomic {
            Self::max_alignment(MEMORY_OP) as i32
        } else {
            data.get_pseudo_random_u8() as i32 % (Self::max_alignment(MEMORY_OP) as i32 + 1)
        } as u8;
        let memory_index = rt::rem(data.get_u8() as i32, self.builder.builder().num_memories()) as u8;
        let mut offset = data.get_u16() as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset = if self.builder.builder().is_memory64(memory_index as u32) {
                data.get_pseudo_random_usize::<8>() & 0x1ffffffff
            } else {
                data.get_pseudo_random::<4>() as usize
            };
        }
        // Generate the index and the arguments, if any.
        if self.builder.builder().is_memory64(memory_index as u32) {
            self.generate_2::<{ ValueKind::I64 as u8 }, ARG_KINDS0>(data);
        } else {
            self.generate_2::<{ ValueKind::I32 as u8 }, ARG_KINDS0>(data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && V8_FLAGS.wasm_acquire_release.to_value() {
            let acq_rel_randomness = data.get_u8();
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order = if (acq_rel_randomness & 2) != 0 {
                    MemoryOrdering::AtomicSeqCst
                } else {
                    MemoryOrdering::AtomicAcqRel
                } as u8;
                order_imm = if WasmOpcodes::is_atomic_rmw_opcode(MEMORY_OP) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::is_prefix_opcode((MEMORY_OP as i32 >> 8) as WasmOpcode) {
            // DCHECK(memory_op >> 8 == ATOMIC_PREFIX || memory_op >> 8 == SIMD_PREFIX);
            self.builder.emit_with_prefix(MEMORY_OP);
        } else {
            self.builder.emit(MEMORY_OP);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        self.builder.emit_u32_v_u32(align_byte);
        self.builder.emit_u32_v_u32(memory_index as u32);
        if emit_acq_rel {
            self.builder.emit_byte(order_imm);
        }
        self.builder.emit_u64_v(offset);
    }

    #[inline]
    pub unsafe fn memop<const MEMORY_OP: u32, const ARG_KINDS0: u8, const N: u8>(&self, data: Ptr<DataRange>) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = MEMORY_OP as i32 >> 8 == ATOMIC_PREFIX as i32;
        let align: u8 = N;
        let memory_index = rt::rem(data.get_u8() as i32, self.builder.builder().num_memories()) as u8;
        let mut offset = data.get_u16() as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset = if self.builder.builder().is_memory64(memory_index as u32) {
                data.get_pseudo_random_usize::<8>() & 0x1ffffffff
            } else {
                data.get_pseudo_random::<4>() as usize
            };
        }
        // Generate the index and the arguments, if any.
        if self.builder.builder().is_memory64(memory_index as u32) {
            self.generate_2::<{ ValueKind::I64 as u8 }, ARG_KINDS0>(data);
        } else {
            self.generate_2::<{ ValueKind::I32 as u8 }, ARG_KINDS0>(data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && V8_FLAGS.wasm_acquire_release.to_value() {
            let acq_rel_randomness = data.get_u8();
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order = if (acq_rel_randomness & 2) != 0 {
                    MemoryOrdering::AtomicSeqCst
                } else {
                    MemoryOrdering::AtomicAcqRel
                } as u8;
                order_imm = if WasmOpcodes::is_atomic_rmw_opcode(MEMORY_OP) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::is_prefix_opcode((MEMORY_OP as i32 >> 8) as WasmOpcode) {
            // DCHECK(memory_op >> 8 == ATOMIC_PREFIX || memory_op >> 8 == SIMD_PREFIX);
            self.builder.emit_with_prefix(MEMORY_OP);
        } else {
            self.builder.emit(MEMORY_OP);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        self.builder.emit_u32_v_u32(align_byte);
        self.builder.emit_u32_v_u32(memory_index as u32);
        if emit_acq_rel {
            self.builder.emit_byte(order_imm);
        }
        self.builder.emit_u64_v(offset);
    }

    #[inline]
    pub unsafe fn memop_4<const MEMORY_OP: u32, const ARG_KINDS0: u8, const N: u8>(&self, data: Ptr<DataRange>) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = MEMORY_OP as i32 >> 8 == ATOMIC_PREFIX as i32;
        let align: u8 = N;
        let memory_index = rt::rem(data.get_u8() as i32, self.builder.builder().num_memories()) as u8;
        let mut offset = data.get_u16() as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset = if self.builder.builder().is_memory64(memory_index as u32) {
                data.get_pseudo_random_usize::<8>() & 0x1ffffffff
            } else {
                data.get_pseudo_random::<4>() as usize
            };
        }
        // Generate the index and the arguments, if any.
        if self.builder.builder().is_memory64(memory_index as u32) {
            self.generate_data_range::<{ ValueKind::I64 as u8 }, ARG_KINDS0, ARG_KINDS0>(data);
        } else {
            self.generate_data_range::<{ ValueKind::I32 as u8 }, ARG_KINDS0, ARG_KINDS0>(data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && V8_FLAGS.wasm_acquire_release.to_value() {
            let acq_rel_randomness = data.get_u8();
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order = if (acq_rel_randomness & 2) != 0 {
                    MemoryOrdering::AtomicSeqCst
                } else {
                    MemoryOrdering::AtomicAcqRel
                } as u8;
                order_imm = if WasmOpcodes::is_atomic_rmw_opcode(MEMORY_OP) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::is_prefix_opcode((MEMORY_OP as i32 >> 8) as WasmOpcode) {
            // DCHECK(memory_op >> 8 == ATOMIC_PREFIX || memory_op >> 8 == SIMD_PREFIX);
            self.builder.emit_with_prefix(MEMORY_OP);
        } else {
            self.builder.emit(MEMORY_OP);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        self.builder.emit_u32_v_u32(align_byte);
        self.builder.emit_u32_v_u32(memory_index as u32);
        if emit_acq_rel {
            self.builder.emit_byte(order_imm);
        }
        self.builder.emit_u64_v(offset);
    }

    #[inline]
    pub unsafe fn memop_3<const MEMORY_OP: u32, const N: u8>(&self, data: Ptr<DataRange>) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = MEMORY_OP as i32 >> 8 == ATOMIC_PREFIX as i32;
        let align: u8 = N;
        let memory_index = rt::rem(data.get_u8() as i32, self.builder.builder().num_memories()) as u8;
        let mut offset = data.get_u16() as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset = if self.builder.builder().is_memory64(memory_index as u32) {
                data.get_pseudo_random_usize::<8>() & 0x1ffffffff
            } else {
                data.get_pseudo_random::<4>() as usize
            };
        }
        // Generate the index and the arguments, if any.
        if self.builder.builder().is_memory64(memory_index as u32) {
            self.generate::<{ ValueKind::I64 as u8 }>(data);
        } else {
            self.generate::<{ ValueKind::I32 as u8 }>(data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && V8_FLAGS.wasm_acquire_release.to_value() {
            let acq_rel_randomness = data.get_u8();
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order = if (acq_rel_randomness & 2) != 0 {
                    MemoryOrdering::AtomicSeqCst
                } else {
                    MemoryOrdering::AtomicAcqRel
                } as u8;
                order_imm = if WasmOpcodes::is_atomic_rmw_opcode(MEMORY_OP) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::is_prefix_opcode((MEMORY_OP as i32 >> 8) as WasmOpcode) {
            // DCHECK(memory_op >> 8 == ATOMIC_PREFIX || memory_op >> 8 == SIMD_PREFIX);
            self.builder.emit_with_prefix(MEMORY_OP);
        } else {
            self.builder.emit(MEMORY_OP);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        self.builder.emit_u32_v_u32(align_byte);
        self.builder.emit_u32_v_u32(memory_index as u32);
        if emit_acq_rel {
            self.builder.emit_byte(order_imm);
        }
        self.builder.emit_u64_v(offset);
    }

    #[inline]
    pub unsafe fn op_with_prefix<const OP: u32, const ARGS0: u8>(&self, data: Ptr<DataRange>) {
        self.generate::<ARGS0>(data);
        self.builder.emit_with_prefix(OP);
    }

    #[inline]
    pub unsafe fn op_with_prefix_2<const OP: u32, const ARGS1: u8>(&self, data: Ptr<DataRange>) {
        self.generate_2::<{ ValueKind::S128 as u8 }, ARGS1>(data);
        self.builder.emit_with_prefix(OP);
    }

    #[inline]
    pub unsafe fn op_with_prefix_s128<const OP: u32>(&self, data: Ptr<DataRange>) {
        self.generate_data_range::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(
            data,
        );
        self.builder.emit_with_prefix(OP);
    }

    #[inline]
    pub unsafe fn simd_lane_op<const OP: u32, const LANES: i32>(&self, data: Ptr<DataRange>) {
        self.generate::<{ ValueKind::S128 as u8 }>(data);
        self.builder.emit_with_prefix(OP);
        self.builder.emit_byte((data.get_u8() as i32 % LANES) as u8);
    }

    #[inline]
    pub unsafe fn simd_lane_op_2<const OP: u32, const LANES: i32, const ARGS1: u8>(&self, data: Ptr<DataRange>) {
        self.generate_2::<{ ValueKind::S128 as u8 }, ARGS1>(data);
        self.builder.emit_with_prefix(OP);
        self.builder.emit_byte((data.get_u8() as i32 % LANES) as u8);
    }

    #[inline]
    pub unsafe fn simd_lane_memop<const OP: u32, const LANES: i32>(&self, data: Ptr<DataRange>) {
        // Simd load/store instructions that have a lane immediate.
        self.memop_data_range::<OP, { ValueKind::S128 as u8 }>(data);
        self.builder.emit_byte((data.get_u8() as i32 % LANES) as u8);
    }

    #[inline]
    pub unsafe fn call<const WANTED_KIND: u8>(&self, data: Ptr<DataRange>) {
        let use_imported_call = !self.module_imports.is_null() && !self.module_imports.empty() && data.get_bool();
        if use_imported_call {
            self.call_import(data, ValueType::primitive_value_kind(ValueKind::from_raw(WANTED_KIND)));
        } else {
            self.call_with_wanted_kind(
                data,
                ValueType::primitive_value_kind(ValueKind::from_raw(WANTED_KIND)),
                CallKind::CallDirect,
            );
        }
    }

    #[inline]
    pub unsafe fn call_indirect<const WANTED_KIND: u8>(&self, data: Ptr<DataRange>) {
        self.call_with_wanted_kind(
            data,
            ValueType::primitive_value_kind(ValueKind::from_raw(WANTED_KIND)),
            CallKind::CallIndirect,
        );
    }

    #[inline]
    pub unsafe fn call_ref<const WANTED_KIND: u8>(&self, data: Ptr<DataRange>) {
        self.call_with_wanted_kind(
            data,
            ValueType::primitive_value_kind(ValueKind::from_raw(WANTED_KIND)),
            CallKind::CallRef,
        );
    }

    #[inline]
    pub unsafe fn local_op<const WANTED_KIND: u8>(&self, data: Ptr<DataRange>, opcode: WasmOpcode) {
        let local = self.get_random_local(data, WASM_TOP.to_value_type());
        // If there are no locals and no parameters, just generate any value (if a
        // value is needed), or do nothing.
        if !local.is_valid() || !Self::is_convertible_kind(local.type_.kind()) {
            if WANTED_KIND == ValueKind::Void as u8 {
                return;
            }
            self.generate::<WANTED_KIND>(data);
            return;
        }
        if opcode != EXPR_LOCAL_GET {
            self.generate_value_type(local.type_, data);
        }
        self.builder.emit_with_u32_v_u32(opcode, local.index);
        if WANTED_KIND != ValueKind::Void as u8 && local.type_.kind() as u8 != WANTED_KIND {
            self.convert(local.type_, ValueType::primitive_value_kind(ValueKind::from_raw(WANTED_KIND)));
        }
    }

    #[inline]
    pub unsafe fn get_local<const WANTED_KIND: u8>(&self, data: Ptr<DataRange>) {
        self.local_op::<WANTED_KIND>(data, EXPR_LOCAL_GET);
    }

    #[inline]
    pub unsafe fn tee_local<const WANTED_KIND: u8>(&self, data: Ptr<DataRange>) {
        self.local_op::<WANTED_KIND>(data, EXPR_LOCAL_TEE);
    }

    #[inline]
    pub unsafe fn i32_const<const NUM_BYTES: usize>(&self, data: Ptr<DataRange>) {
        self.builder.emit_i32_const(data.get_pseudo_random_i32::<NUM_BYTES>());
    }

    #[inline]
    pub unsafe fn i64_const<const NUM_BYTES: usize>(&self, data: Ptr<DataRange>) {
        self.builder.emit_i64_const(data.get_pseudo_random_isize::<NUM_BYTES>());
    }

    #[inline]
    pub unsafe fn global_op<const WANTED_KIND: u8>(&self, data: Ptr<DataRange>) {
        let is_set = WANTED_KIND as i32 == ValueKind::Void as i32;
        let global = self.get_random_global(data, is_set);
        // If there are no globals, just generate any value (if a value is needed),
        // or do nothing.
        if !global.is_valid() || !Self::is_convertible_kind(global.type_.kind()) {
            if WANTED_KIND == ValueKind::Void as u8 {
                return;
            }
            self.generate::<WANTED_KIND>(data);
            return;
        }
        if is_set {
            self.generate_value_type(global.type_, data);
        }
        self.builder.emit_with_u32_v_u32(if is_set { EXPR_GLOBAL_SET } else { EXPR_GLOBAL_GET }, global.index);
        if !is_set && global.type_.kind() as u8 != WANTED_KIND {
            self.convert(global.type_, ValueType::primitive_value_kind(ValueKind::from_raw(WANTED_KIND)));
        }
    }

    #[inline]
    pub unsafe fn get_global<const WANTED_KIND: u8>(&self, data: Ptr<DataRange>) {
        self.global_op::<WANTED_KIND>(data);
    }

    #[inline]
    pub unsafe fn select_with_type<const SELECT_KIND: u8>(&self, data: Ptr<DataRange>) {
        self.generate_data_range::<SELECT_KIND, SELECT_KIND, { ValueKind::I32 as u8 }>(data);
        // num_types is always 1.
        let num_types: u8 = 1;
        self.builder.emit_with_u8_u8(
            EXPR_SELECT_WITH_TYPE,
            num_types,
            ValueType::primitive_value_kind(ValueKind::from_raw(SELECT_KIND)).value_type_code(),
        );
    }

    #[inline]
    pub unsafe fn sequence<const TYPES0: u8, const TYPES1: u8>(&self, data: Ptr<DataRange>) {
        self.generate_2::<TYPES0, TYPES1>(data);
    }

    #[inline]
    pub unsafe fn sequence_2<const TYPES1: u8>(&self, data: Ptr<DataRange>) {
        self.generate_data_range::<{ ValueKind::Void as u8 }, TYPES1, { ValueKind::Void as u8 }>(data);
    }

    #[inline]
    pub unsafe fn array_get<const WANTED_KIND: u8>(&self, data: Ptr<DataRange>) {
        let got_array_value =
            self.array_get_helper(ValueType::primitive_value_kind(ValueKind::from_raw(WANTED_KIND)), data);
        if !got_array_value {
            self.generate::<WANTED_KIND>(data);
        }
    }

    #[inline]
    pub unsafe fn array_atomic_rmw_op<const OPCODE: u32, const WANTED_KIND: u8>(&self, data: Ptr<DataRange>) {
        let got_value = self.array_atomic_rmw_helper(
            OPCODE,
            ValueType::primitive_value_kind(ValueKind::from_raw(WANTED_KIND)),
            data,
        );
        if !got_value {
            self.generate::<WANTED_KIND>(data);
        }
    }

    #[inline]
    pub unsafe fn struct_get<const WANTED_KIND: u8>(&self, data: Ptr<DataRange>) {
        let got_struct_value =
            self.struct_get_helper(ValueType::primitive_value_kind(ValueKind::from_raw(WANTED_KIND)), data);
        if !got_struct_value {
            self.generate::<WANTED_KIND>(data);
        }
    }

    #[inline]
    pub unsafe fn struct_atomic_get<const WANTED_KIND: u8>(&self, data: Ptr<DataRange>) {
        let got_struct_value =
            self.struct_atomic_get_helper(ValueType::primitive_value_kind(ValueKind::from_raw(WANTED_KIND)), data);
        if !got_struct_value {
            self.generate::<WANTED_KIND>(data);
        }
    }

    #[inline]
    pub unsafe fn struct_atomic_rmw_op<const OPCODE: u32, const WANTED_KIND: u8>(&self, data: Ptr<DataRange>) {
        let got_value = self.struct_atomic_rmw_helper(
            OPCODE,
            ValueType::primitive_value_kind(ValueKind::from_raw(WANTED_KIND)),
            data,
        );
        if !got_value {
            self.generate::<WANTED_KIND>(data);
        }
    }

    #[inline]
    pub unsafe fn generate_one_of_generator_alternatives_per_option<
        const ALTERNATIVES_SIZES0: usize,
        const ALTERNATIVES_SIZES1: usize,
        const ALTERNATIVES_SIZES2: usize,
        const N: usize,
        const M: usize,
        const K: usize,
    >(
        &self,
        alternatives_per_option: Ptr<
            GeneratorAlternativesPerOption<ALTERNATIVES_SIZES0, ALTERNATIVES_SIZES1, ALTERNATIVES_SIZES2, N, M, K>,
        >,
        data: Ptr<DataRange>,
    ) {
        self.generate_one_of_vector(Ptr::to(&mut alternatives_per_option.get_alternatives(self.options)), data);
    }

    /// Returns true if it had successfully generated a randomly chosen expression
    /// from the `alternatives`.
    #[inline]
    pub unsafe fn generate_one_of_member<const N: usize>(
        &self,
        alternatives: Ptr<array<rt::MemberFn, N>>,
        type_: HeapType,
        data: Ptr<DataRange>,
        nullability: Nullability,
    ) -> bool {
        // DCHECK_LT(alternatives.size(), std::numeric_limits<uint8_t>::max());
        let index: usize = rt::rem(data.get_u8() as usize, alternatives.size_2().wrapping_add(1));
        if !matches!(nullability, Nullability::NonNullable) && index == alternatives.size_2() {
            self.ref_null(type_, data);
            return true;
        }
        let mut i = index;
        while i < alternatives.size_2() {
            if {
                let f = *alternatives.index(i);
                f.get::<unsafe fn(*mut Self, u32, *mut DataRange, u8) -> bool, _>(self.p())(
                    f.adjust(self.p()).raw(),
                    rt::same_bytes(type_),
                    data.raw(),
                    nullability as u8,
                )
            } {
                return true;
            }
            i += 1;
        }
        for i in 0..index {
            if {
                let f = *alternatives.index(i);
                f.get::<unsafe fn(*mut Self, u32, *mut DataRange, u8) -> bool, _>(self.p())(
                    f.adjust(self.p()).raw(),
                    rt::same_bytes(type_),
                    data.raw(),
                    nullability as u8,
                )
            } {
                return true;
            }
        }
        if matches!(nullability, Nullability::Nullable) {
            self.ref_null(type_, data);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn generate<const KIND: u8>(&self, data: Ptr<DataRange>) {
        match ValueKind::from_raw(KIND) {
            ValueKind::Void => {
                self.generate_void(data);
            }
            ValueKind::I32 => {
                self.generate_i32(data);
            }
            ValueKind::I64 => {
                self.generate_i64(data);
            }
            ValueKind::F32 => {
                self.generate_f32(data);
            }
            ValueKind::F64 => {
                self.generate_f64(data);
            }
            ValueKind::S128 => {
                self.generate_s128(data);
            }
            _ => {
                // For RefNull and Ref we need the HeapType which we can get from the
                // ValueType.
                unreachable!();
            }
        }
    }

    #[inline]
    pub unsafe fn generate_data_range<const T1: u8, const T2: u8, const TS0: u8>(&self, data: Ptr<DataRange>) {
        // TODO(clemensb): Implement a more even split.
        rt::local!(DataRange, mut first_data = data.split());
        self.generate::<T1>(first_data.p());
        self.generate_2::<T2, TS0>(data);
    }

    #[inline]
    pub unsafe fn generate_2<const T1: u8, const T2: u8>(&self, data: Ptr<DataRange>) {
        // TODO(clemensb): Implement a more even split.
        rt::local!(DataRange, mut first_data = data.split());
        self.generate::<T1>(first_data.p());
        self.generate::<T2>(data);
    }

    #[inline]
    pub unsafe fn generate_3<const T1: u8>(&self, data: Ptr<DataRange>) {
        // TODO(clemensb): Implement a more even split.
        rt::local!(DataRange, mut first_data = data.split());
        self.generate::<T1>(first_data.p());
        self.generate_data_range::<T1, T1, T1>(data);
    }

    pub unsafe fn op_plain_expr_f32_abs(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_2::<{ EXPR_F32_ABS }, { ValueKind::F32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_f32_add(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_F32_ADD }, { ValueKind::F32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_f32_ceil(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_2::<{ EXPR_F32_CEIL }, { ValueKind::F32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_f32_convert_f64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_2::<{ EXPR_F32_CONVERT_F64 }, { ValueKind::F64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_f32_copy_sign(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_F32_COPY_SIGN }, { ValueKind::F32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_f32_div(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_F32_DIV }, { ValueKind::F32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_f32_eq(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_F32_EQ }, { ValueKind::F32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_f32_floor(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_2::<{ EXPR_F32_FLOOR }, { ValueKind::F32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_f32_ge(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_F32_GE }, { ValueKind::F32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_f32_lt(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_F32_LT }, { ValueKind::F32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_f32_max(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_F32_MAX }, { ValueKind::F32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_f32_min(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_F32_MIN }, { ValueKind::F32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_f32_mul(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_F32_MUL }, { ValueKind::F32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_f32_ne(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_F32_NE }, { ValueKind::F32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_f32_nearest_int(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_2::<{ EXPR_F32_NEAREST_INT }, { ValueKind::F32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_f32_neg(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_2::<{ EXPR_F32_NEG }, { ValueKind::F32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_f32_reinterpret_i32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_2::<{ EXPR_F32_REINTERPRET_I32 }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_f32_s_convert_i32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_2::<{ EXPR_F32_S_CONVERT_I32 }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_f32_s_convert_i64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_2::<{ EXPR_F32_S_CONVERT_I64 }, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_f32_sqrt(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_2::<{ EXPR_F32_SQRT }, { ValueKind::F32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_f32_sub(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_F32_SUB }, { ValueKind::F32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_f32_trunc(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_2::<{ EXPR_F32_TRUNC }, { ValueKind::F32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_f32_u_convert_i32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_2::<{ EXPR_F32_U_CONVERT_I32 }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_f32_u_convert_i64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_2::<{ EXPR_F32_U_CONVERT_I64 }, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_f64_abs(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_2::<{ EXPR_F64_ABS }, { ValueKind::F64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_f64_add(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_F64_ADD }, { ValueKind::F64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_f64_ceil(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_2::<{ EXPR_F64_CEIL }, { ValueKind::F64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_f64_convert_f32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_2::<{ EXPR_F64_CONVERT_F32 }, { ValueKind::F32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_f64_copy_sign(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_F64_COPY_SIGN }, { ValueKind::F64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_f64_div(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_F64_DIV }, { ValueKind::F64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_f64_eq(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_F64_EQ }, { ValueKind::F64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_f64_floor(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_2::<{ EXPR_F64_FLOOR }, { ValueKind::F64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_f64_ge(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_F64_GE }, { ValueKind::F64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_f64_lt(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_F64_LT }, { ValueKind::F64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_f64_max(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_F64_MAX }, { ValueKind::F64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_f64_min(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_F64_MIN }, { ValueKind::F64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_f64_mul(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_F64_MUL }, { ValueKind::F64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_f64_ne(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_F64_NE }, { ValueKind::F64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_f64_nearest_int(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_2::<{ EXPR_F64_NEAREST_INT }, { ValueKind::F64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_f64_neg(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_2::<{ EXPR_F64_NEG }, { ValueKind::F64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_f64_reinterpret_i64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_2::<{ EXPR_F64_REINTERPRET_I64 }, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_f64_s_convert_i32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_2::<{ EXPR_F64_S_CONVERT_I32 }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_f64_s_convert_i64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_2::<{ EXPR_F64_S_CONVERT_I64 }, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_f64_sqrt(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_2::<{ EXPR_F64_SQRT }, { ValueKind::F64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_f64_sub(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_F64_SUB }, { ValueKind::F64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_f64_trunc(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_2::<{ EXPR_F64_TRUNC }, { ValueKind::F64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_f64_u_convert_i32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_2::<{ EXPR_F64_U_CONVERT_I32 }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_f64_u_convert_i64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_2::<{ EXPR_F64_U_CONVERT_I64 }, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i32_add(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_I32_ADD }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i32_and(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_I32_AND }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i32_clz(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_2::<{ EXPR_I32_CLZ }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i32_convert_i64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_2::<{ EXPR_I32_CONVERT_I64 }, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i32_ctz(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_2::<{ EXPR_I32_CTZ }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i32_div_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_I32_DIV_S }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i32_div_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_I32_DIV_U }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i32_eq(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_I32_EQ }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i32_eqz(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_2::<{ EXPR_I32_EQZ }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i32_ge_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_I32_GE_S }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i32_ge_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_I32_GE_U }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i32_ior(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_I32_IOR }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i32_lt_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_I32_LT_S }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i32_lt_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_I32_LT_U }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i32_mul(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_I32_MUL }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i32_ne(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_I32_NE }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i32_popcnt(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_2::<{ EXPR_I32_POPCNT }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i32_reinterpret_f32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_2::<{ EXPR_I32_REINTERPRET_F32 }, { ValueKind::F32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i32_rem_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_I32_REM_S }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i32_rem_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_I32_REM_U }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i32_rol(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_I32_ROL }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i32_ror(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_I32_ROR }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i32_s_convert_f32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_2::<{ EXPR_I32_S_CONVERT_F32 }, { ValueKind::F32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i32_s_convert_f64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_2::<{ EXPR_I32_S_CONVERT_F64 }, { ValueKind::F64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i32_shl(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_I32_SHL }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i32_shr_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_I32_SHR_S }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i32_shr_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_I32_SHR_U }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i32_sub(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_I32_SUB }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i32_u_convert_f32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_2::<{ EXPR_I32_U_CONVERT_F32 }, { ValueKind::F32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i32_u_convert_f64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_2::<{ EXPR_I32_U_CONVERT_F64 }, { ValueKind::F64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i32_xor(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_I32_XOR }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i64_add(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_I64_ADD }, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i64_and(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_I64_AND }, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i64_clz(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_2::<{ EXPR_I64_CLZ }, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i64_ctz(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_2::<{ EXPR_I64_CTZ }, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i64_div_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_I64_DIV_S }, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i64_div_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_I64_DIV_U }, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i64_eq(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_I64_EQ }, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i64_eqz(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_2::<{ EXPR_I64_EQZ }, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i64_ge_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_I64_GE_S }, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i64_ge_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_I64_GE_U }, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i64_ior(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_I64_IOR }, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i64_lt_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_I64_LT_S }, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i64_lt_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_I64_LT_U }, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i64_mul(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_I64_MUL }, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i64_ne(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_I64_NE }, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i64_popcnt(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_2::<{ EXPR_I64_POPCNT }, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i64_rem_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_I64_REM_S }, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i64_rem_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_I64_REM_U }, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i64_rol(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_I64_ROL }, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i64_ror(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_I64_ROR }, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i64_shl(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_I64_SHL }, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i64_shr_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_I64_SHR_S }, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i64_shr_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_I64_SHR_U }, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i64_sub(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_I64_SUB }, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_i64_xor(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op::<{ EXPR_I64_XOR }, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_select_f32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_i32::<{ ValueKind::F32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_select_f64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_i32::<{ ValueKind::F64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_select_i32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_i32::<{ ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_plain_expr_select_i64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_i32::<{ ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn block_value_type(
        &self,
        param_types: Vector<ValueType>,
        return_types: Vector<ValueType>,
        data: Ptr<DataRange>,
    ) {
        let _block_scope =
            rt::scoped(BlockScope::new(self.p(), EXPR_BLOCK, param_types, return_types, return_types, true));
        self.consume_and_generate(param_types, return_types, data);
    }

    pub unsafe fn block_plain_f32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).block::<{ ValueKind::F32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn block_plain_f64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).block::<{ ValueKind::F64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn block_plain_i32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).block::<{ ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn block_plain_i64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).block::<{ ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn block_void(&self, data: Ptr<DataRange>) { self.block_value_type(Vector::new(), Vector::new(), data); }

    pub unsafe fn block_plain_void(p0: *mut Self, p1: *mut DataRange) { (*p0).block_void(Ptr::new(p1)) }

    #[inline]
    pub unsafe fn loop_value_type(
        &self,
        param_types: Vector<ValueType>,
        return_types: Vector<ValueType>,
        data: Ptr<DataRange>,
    ) {
        let _block_scope =
            rt::scoped(BlockScope::new(self.p(), EXPR_LOOP, param_types, return_types, param_types, true));
        self.consume_and_generate(param_types, return_types, data);
    }

    pub unsafe fn loop_plain_f32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).loop_::<{ ValueKind::F32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn loop_plain_f64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).loop_::<{ ValueKind::F64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn loop_plain_i32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).loop_::<{ ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn loop_plain_i64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).loop_::<{ ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn loop_void(&self, data: Ptr<DataRange>) { self.loop_value_type(Vector::new(), Vector::new(), data); }

    pub unsafe fn loop_plain_void(p0: *mut Self, p1: *mut DataRange) { (*p0).loop_void(Ptr::new(p1)) }

    #[inline]
    pub unsafe fn finite_loop_value_type(
        &self,
        param_types: Vector<ValueType>,
        return_types: Vector<ValueType>,
        data: Ptr<DataRange>,
    ) {
        // int counter = `kLoopConstant`;
        let loop_constant = data.get_u8() as i32 % 8 + 1;
        let counter = self.builder.add_local(WASM_I32.to_value_type());
        self.builder.emit_i32_const(loop_constant);
        self.builder.emit_set_local(counter);
        // begin loop {
        let _loop_scope =
            rt::scoped(BlockScope::new(self.p(), EXPR_LOOP, param_types, return_types, param_types, true));
        //   Consume the parameters:
        //   Resetting locals in each iteration can create interesting loop-phis.
        // TODO(evih): Iterate through existing locals and try to reuse them instead
        // of creating new locals.
        let range = reversed(param_types);
        let begin = range.begin_2();
        let end = range.end_2();
        while ne(begin, end) {
            let type_ = *begin.deref();
            let local = self.builder.add_local(type_);
            self.builder.emit_set_local(local);
            begin.inc();
        }
        //   Loop body.
        self.generate_value_type(WASM_VOID.to_value_type(), data);
        //   Decrement the counter.
        self.builder.emit_get_local(counter);
        self.builder.emit_i32_const(1);
        self.builder.emit(EXPR_I32_SUB);
        self.builder.emit_tee_local(counter);
        //   If there is another iteration, generate new parameters for the loop and
        //   go to the beginning of the loop.
        {
            let _if_scope =
                rt::scoped(BlockScope::new(self.p(), EXPR_IF, Vector::new(), Vector::new(), Vector::new(), true));
            self.generate_value_type_vector(param_types, data);
            self.builder.emit_with_i32_v(EXPR_BR, 1);
        }
        //   Otherwise, generate the return types.
        self.generate_value_type_vector(return_types, data);
        // } end loop
    }

    pub unsafe fn finite_loop_plain_f32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).finite_loop::<{ ValueKind::F32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn finite_loop_plain_f64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).finite_loop::<{ ValueKind::F64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn finite_loop_plain_i32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).finite_loop::<{ ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn finite_loop_plain_i64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).finite_loop::<{ ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn finite_loop_void(&self, data: Ptr<DataRange>) {
        self.finite_loop_value_type(Vector::new(), Vector::new(), data);
    }

    pub unsafe fn finite_loop_plain_void(p0: *mut Self, p1: *mut DataRange) { (*p0).finite_loop_void(Ptr::new(p1)) }
}

impl IfType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::IfElse as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl BodyGen {
    #[inline]
    pub unsafe fn if__value_type(
        &self,
        param_types: Vector<ValueType>,
        return_types: Vector<ValueType>,
        type_: IfType,
        data: Ptr<DataRange>,
    ) {
        // One-armed "if" are only valid if the input and output types are the same.
        // DCHECK_IMPLIES(type == If, param_types == return_types);
        self.generate_value_type(WASM_I32.to_value_type(), data);
        let _block_scope =
            rt::scoped(BlockScope::new(self.p(), EXPR_IF, param_types, return_types, return_types, true));
        self.consume_and_generate(param_types, return_types, data);
        if matches!(type_, IfType::IfElse) {
            self.builder.emit(EXPR_ELSE);
            self.consume_and_generate(param_types, return_types, data);
        }
    }

    pub unsafe fn if_plain_f32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).if_::<{ ValueKind::F32 as u8 }, { IfType::IfElse as u32 }>(Ptr::new(p1))
    }

    pub unsafe fn if_plain_f64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).if_::<{ ValueKind::F64 as u8 }, { IfType::IfElse as u32 }>(Ptr::new(p1))
    }

    pub unsafe fn if_plain_i32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).if_::<{ ValueKind::I32 as u8 }, { IfType::IfElse as u32 }>(Ptr::new(p1))
    }

    pub unsafe fn if_plain_i64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).if_::<{ ValueKind::I64 as u8 }, { IfType::IfElse as u32 }>(Ptr::new(p1))
    }

    pub unsafe fn if_plain_void_if(p0: *mut Self, p1: *mut DataRange) {
        (*p0).if_::<{ ValueKind::Void as u8 }, { IfType::If as u32 }>(Ptr::new(p1))
    }

    pub unsafe fn if_plain_void_if_else(p0: *mut Self, p1: *mut DataRange) {
        (*p0).if_::<{ ValueKind::Void as u8 }, { IfType::IfElse as u32 }>(Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn try_block_helper(&self, mut return_type: ValueType, data: Ptr<DataRange>) {
        let has_catch_all = data.get_bool();
        let num_catch = rt::rem(data.get_u8() as i32, self.builder.builder().num_tags().wrapping_add(1)) as u8;
        let is_delegate = num_catch == 0 && !has_catch_all && data.get_bool();
        // Allow one more target than there are enclosing try blocks, for delegating
        // to the caller.

        let return_type_vec = (if matches!(return_type.kind(), ValueKind::Void) {
            Vector::<ValueType>::new()
        } else {
            vector_of_with_size(return_type.p(), 1)
        })
        .to_vector();
        let _block_scope = rt::scoped(BlockScope::new(
            self.p(),
            EXPR_TRY,
            Vector::new(),
            return_type_vec,
            return_type_vec,
            !is_delegate,
        ));
        let control_depth = (self.blocks.size() as i32).wrapping_sub(1);
        self.generate_value_type(return_type, data);
        self.catch_blocks.push_back_copy(control_depth);
        for i in 0..num_catch as i32 {
            let exception_type = self.builder.builder().get_tag_type(i);
            self.builder.emit_with_u32_v_u32(EXPR_CATCH, i as u32);
            self.consume_and_generate(exception_type.parameters(), return_type_vec, data);
        }
        if has_catch_all {
            self.builder.emit(EXPR_CATCH_ALL);
            self.generate_value_type(return_type, data);
        }
        if is_delegate {
            // The delegate target depth does not include the current try block,
            // because 'delegate' closes this scope. However it is still in the
            // {blocks} list, so remove one to get the correct size.
            let delegate_depth = rt::rem(data.get_u8() as usize, self.blocks.size().wrapping_sub(1)) as i32;
            self.builder.emit_with_u32_v_u32(EXPR_DELEGATE, delegate_depth as u32);
        }
        self.catch_blocks.pop_back();
    }

    pub unsafe fn try_block_plain_f32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).try_block::<{ ValueKind::F32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn try_block_plain_f64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).try_block::<{ ValueKind::F64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn try_block_plain_i32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).try_block::<{ ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn try_block_plain_i64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).try_block::<{ ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn try_block_plain_void(p0: *mut Self, p1: *mut DataRange) {
        (*p0).try_block::<{ ValueKind::Void as u8 }>(Ptr::new(p1))
    }

    /// Generates the i-th nested block for the try-table, and recursively generate
    /// the blocks inside it.
    #[inline]
    pub unsafe fn try_table_rec(
        &self,
        param_types: Vector<ValueType>,
        return_types: Vector<ValueType>,
        catch_cases: Vector<BodyGenCatchCase>,
        i: usize,
        data: Ptr<DataRange>,
    ) {
        if i == catch_cases.size() {
            // Base case: emit the try-table itself.
            self.builder.emit(EXPR_TRY_TABLE);
            self.blocks.emplace_back_5(Ptr::to(&mut return_types.begin()), Ptr::to(&mut return_types.end()));
            let is_final = true;
            let try_sig_index = self.builder.builder().add_signature(
                create_signature(self.builder.builder().zone(), param_types, return_types),
                is_final,
                NO_SUPER_TYPE,
            );
            self.builder.emit_i32_v(try_sig_index);
            self.builder.emit_u32_v_u32(catch_cases.size() as u32);
            for j in 0..catch_cases.size() {
                self.builder.emit_byte(catch_cases.index(j).kind);
                if catch_cases.index(j).kind == CATCH || catch_cases.index(j).kind == CATCH_REF {
                    self.builder.emit_byte(catch_cases.index(j).tag_index as u8);
                }
                self.builder.emit_byte(catch_cases.size().wrapping_sub(j).wrapping_sub(1) as u8);
            }
            self.consume_and_generate(param_types, return_types, data);
            self.builder.emit(EXPR_END);
            self.blocks.pop_back_2();
            self.builder.emit_with_i32_v(EXPR_BR, catch_cases.size() as i32);
            return;
        }
        // Enter the i-th nested block. The signature of the block is built as
        // follows:
        // - The input types are the same for each block, the operands are forwarded
        // as-is to the inner try-table.
        // - The output types can be empty, or contain the tag types and/or an
        // exnref depending on the catch kind
        let type_ = self.builder.builder().get_tag_type(catch_cases.index(i).tag_index);
        let has_tag = (catch_cases.index(i).kind == CATCH_REF || catch_cases.index(i).kind == CATCH) as i32;
        let has_ref = (catch_cases.index(i).kind == CATCH_ALL_REF || catch_cases.index(i).kind == CATCH_REF) as i32;
        let return_count: usize = (if has_tag != 0 { type_.parameter_count() } else { 0usize })
            .wrapping_add(if has_ref != 0 { 1i32 } else { 0i32 } as usize);
        let block_returns = self.builder.builder().zone().allocate_vector::<ValueType>(return_count);
        if has_tag != 0 {
            copy_n_usize(type_.parameters().begin(), type_.parameter_count(), block_returns.begin());
        }
        if has_ref != 0 {
            *block_returns.back().m() = WASM_EXN_REF.to_value_type();
        }
        {
            let _block = rt::scoped(BlockScope::new(
                self.p(),
                EXPR_BLOCK,
                param_types,
                block_returns.to_vector(),
                block_returns.to_vector(),
                true,
            ));
            self.try_table_rec(param_types, return_types, catch_cases, i.wrapping_add(1), data);
        }
        // Catch label. Consume the unpacked values and exnref (if any), produce
        // values that match the outer scope, and branch to it.
        self.consume_and_generate(block_returns.to_vector(), return_types, data);
        self.builder.emit_with_u32_v_u32(EXPR_BR, i as u32);
    }

    #[inline]
    pub unsafe fn try_table_block_helper(
        &self,
        param_types: Vector<ValueType>,
        return_types: Vector<ValueType>,
        data: Ptr<DataRange>,
    ) {
        let num_catch = (data.get_u8() as i32 % MAX_CATCH_CASES) as u8;
        let catch_cases = self.builder.builder().zone().allocate_vector::<BodyGenCatchCase>(num_catch as usize);
        for i in 0..num_catch as i32 {
            catch_cases.index(i as usize).m().tag_index =
                rt::rem(data.get_u8() as i32, self.builder.builder().num_tags());
            catch_cases.index(i as usize).m().kind = (data.get_u8() as i32 % (LAST_CATCH_KIND as i32 + 1)) as CatchKind;
        }
        let _block_scope =
            rt::scoped(BlockScope::new(self.p(), EXPR_BLOCK, param_types, return_types, return_types, true));
        self.try_table_rec(param_types, return_types, catch_cases, 0, data);
    }

    pub unsafe fn try_table_block_plain_f32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).try_table_block::<{ ValueKind::F32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn try_table_block_plain_f64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).try_table_block::<{ ValueKind::F64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn try_table_block_plain_i32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).try_table_block::<{ ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn try_table_block_plain_i64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).try_table_block::<{ ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn try_table_block_plain_void(p0: *mut Self, p1: *mut DataRange) {
        (*p0).try_table_block::<{ ValueKind::Void as u8 }>(Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn any_block(
        &self,
        param_types: Vector<ValueType>,
        return_types: Vector<ValueType>,
        data: Ptr<DataRange>,
    ) {
        let available_cases: u8 = 6;
        let block_type = (data.get_u8() as i32 % available_cases as i32) as u8;
        match block_type {
            0 => {
                self.block_value_type(param_types, return_types, data);
            }
            1 => {
                self.loop_value_type(param_types, return_types, data);
            }
            2 => {
                self.finite_loop_value_type(param_types, return_types, data);
            }
            3 | 4 => {
                if block_type == 3 {
                    if param_types.eq(return_types) {
                        self.if__value_type(Vector::new(), Vector::new(), IfType::If, data);
                        return;
                    }
                }
                self.if__value_type(param_types, return_types, IfType::IfElse, data);
            }
            5 => {
                self.try_table_block_helper(param_types, return_types, data);
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn br(&self, data: Ptr<DataRange>) {
        // There is always at least the block representing the function body.
        // DCHECK(!blocks.empty());
        let target_block = rt::rem(data.get_u8() as usize, self.blocks.size()) as u32;
        let break_types = vector_of(self.blocks.index_mut(target_block as usize));
        self.generate_value_type_vector(break_types.to_vector(), data);
        self.builder
            .emit_with_i32_v(EXPR_BR, (self.blocks.size() as u32).wrapping_sub(1).wrapping_sub(target_block) as i32);
    }

    pub unsafe fn br_plain(p0: *mut Self, p1: *mut DataRange) { (*p0).br(Ptr::new(p1)) }

    pub unsafe fn br_if_plain_f32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).br_if::<{ ValueKind::F32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn br_if_plain_f64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).br_if::<{ ValueKind::F64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn br_if_plain_i32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).br_if::<{ ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn br_if_plain_i64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).br_if::<{ ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn br_if_plain_void(p0: *mut Self, p1: *mut DataRange) {
        (*p0).br_if::<{ ValueKind::Void as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn br_on_null_plain_f32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).br_on_null::<{ ValueKind::F32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn br_on_null_plain_f64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).br_on_null::<{ ValueKind::F64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn br_on_null_plain_i32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).br_on_null::<{ ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn br_on_null_plain_i64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).br_on_null::<{ ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn br_on_null_plain_void(p0: *mut Self, p1: *mut DataRange) {
        (*p0).br_on_null::<{ ValueKind::Void as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn br_on_non_null_plain_f32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).br_on_non_null::<{ ValueKind::F32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn br_on_non_null_plain_f64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).br_on_non_null::<{ ValueKind::F64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn br_on_non_null_plain_i32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).br_on_non_null::<{ ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn br_on_non_null_plain_i64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).br_on_non_null::<{ ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn br_on_non_null_plain_void(p0: *mut Self, p1: *mut DataRange) {
        (*p0).br_on_non_null::<{ ValueKind::Void as u8 }>(Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn br_table_value_type(&self, result_type: ValueType, data: Ptr<DataRange>) {
        let block_count = (1 + data.get_u8() as i32 % 8) as u8;
        // Generate the block entries.
        let mut entry_bits = if block_count > 4 { data.get_u16() as i32 } else { data.get_u8() as i32 } as u16;
        for _ in 0..block_count as usize {
            self.builder.emit(EXPR_BLOCK);
            self.builder.emit_value_type(result_type);
            self.blocks.emplace_back();
            if !WASM_VOID.eq(result_type) {
                self.blocks.back_mut().push_back_copy(result_type);
            }
            // There can be additional instructions in each block.
            // Only generate it with a 25% chance as it's otherwise quite unlikely to
            // have enough random bytes left for the br_table instruction.
            if (entry_bits & 3) == 3 {
                self.generate_value_type(WASM_VOID.to_value_type(), data);
            }
            entry_bits >>= 2;
        }
        // Generate the br_table.
        self.generate_value_type(result_type, data);
        self.generate_value_type(WASM_I32.to_value_type(), data);
        self.builder.emit(EXPR_BR_TABLE);
        let entry_count = (1 + data.get_u8() as i32 % 8) as u32;
        self.builder.emit_u32_v_u32(entry_count);
        for _ in 0..(entry_count + 1) as usize {
            self.builder.emit_u32_v_u32((data.get_u8() as i32 % block_count as i32) as u32);
        }
        // Generate the block ends.
        let mut exit_bits = if WASM_VOID.eq(result_type) { 0i32 } else { data.get_u8() as i32 } as u8;
        for _ in 0..block_count as usize {
            if (exit_bits & 1) != 0 {
                // Drop and generate new value.
                self.builder.emit(EXPR_DROP);
                self.generate_value_type(result_type, data);
            }
            exit_bits >>= 1;
            self.builder.emit(EXPR_END);
            self.blocks.pop_back_2();
        }
    }

    pub unsafe fn br_table_plain_f32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).br_table::<{ ValueKind::F32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn br_table_plain_f64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).br_table::<{ ValueKind::F64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn br_table_plain_i32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).br_table::<{ ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn br_table_plain_i64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).br_table::<{ ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn br_table_plain_void(p0: *mut Self, p1: *mut DataRange) {
        (*p0).br_table::<{ ValueKind::Void as u8 }>(Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn return_op(&self, data: Ptr<DataRange>) {
        let returns = self.builder.signature().returns();
        self.generate_value_type_vector(returns, data);
        self.builder.emit(EXPR_RETURN);
    }

    pub unsafe fn return_op_plain(p0: *mut Self, p1: *mut DataRange) { (*p0).return_op(Ptr::new(p1)) }

    #[inline]
    pub unsafe fn max_alignment(memop: WasmOpcode) -> u8 {
        match memop {
            EXPR_S128_LOAD_MEM | EXPR_S128_STORE_MEM => 4,
            EXPR_I64_LOAD_MEM
            | EXPR_F64_LOAD_MEM
            | EXPR_I64_STORE_MEM
            | EXPR_F64_STORE_MEM
            | EXPR_I64_ATOMIC_STORE
            | EXPR_I64_ATOMIC_LOAD
            | EXPR_I64_ATOMIC_ADD
            | EXPR_I64_ATOMIC_SUB
            | EXPR_I64_ATOMIC_AND
            | EXPR_I64_ATOMIC_OR
            | EXPR_I64_ATOMIC_XOR
            | EXPR_I64_ATOMIC_EXCHANGE
            | EXPR_I64_ATOMIC_COMPARE_EXCHANGE
            | EXPR_S128_LOAD8X8_S
            | EXPR_S128_LOAD8X8_U
            | EXPR_S128_LOAD16X4_S
            | EXPR_S128_LOAD16X4_U
            | EXPR_S128_LOAD32X2_S
            | EXPR_S128_LOAD32X2_U
            | EXPR_S128_LOAD64_SPLAT
            | EXPR_S128_LOAD64_ZERO => 3,
            EXPR_I32_LOAD_MEM
            | EXPR_I64_LOAD_MEM32_S
            | EXPR_I64_LOAD_MEM32_U
            | EXPR_F32_LOAD_MEM
            | EXPR_I32_STORE_MEM
            | EXPR_I64_STORE_MEM32
            | EXPR_F32_STORE_MEM
            | EXPR_I32_ATOMIC_STORE
            | EXPR_I64_ATOMIC_STORE32_U
            | EXPR_I32_ATOMIC_LOAD
            | EXPR_I64_ATOMIC_LOAD32_U
            | EXPR_I32_ATOMIC_ADD
            | EXPR_I32_ATOMIC_SUB
            | EXPR_I32_ATOMIC_AND
            | EXPR_I32_ATOMIC_OR
            | EXPR_I32_ATOMIC_XOR
            | EXPR_I32_ATOMIC_EXCHANGE
            | EXPR_I32_ATOMIC_COMPARE_EXCHANGE
            | EXPR_I64_ATOMIC_ADD32_U
            | EXPR_I64_ATOMIC_SUB32_U
            | EXPR_I64_ATOMIC_AND32_U
            | EXPR_I64_ATOMIC_OR32_U
            | EXPR_I64_ATOMIC_XOR32_U
            | EXPR_I64_ATOMIC_EXCHANGE32_U
            | EXPR_I64_ATOMIC_COMPARE_EXCHANGE32_U
            | EXPR_S128_LOAD32_SPLAT
            | EXPR_S128_LOAD32_ZERO => 2,
            EXPR_I32_LOAD_MEM16_S
            | EXPR_I32_LOAD_MEM16_U
            | EXPR_I64_LOAD_MEM16_S
            | EXPR_I64_LOAD_MEM16_U
            | EXPR_I32_STORE_MEM16
            | EXPR_I64_STORE_MEM16
            | EXPR_I32_ATOMIC_STORE16_U
            | EXPR_I64_ATOMIC_STORE16_U
            | EXPR_I32_ATOMIC_LOAD16_U
            | EXPR_I64_ATOMIC_LOAD16_U
            | EXPR_I32_ATOMIC_ADD16_U
            | EXPR_I32_ATOMIC_SUB16_U
            | EXPR_I32_ATOMIC_AND16_U
            | EXPR_I32_ATOMIC_OR16_U
            | EXPR_I32_ATOMIC_XOR16_U
            | EXPR_I32_ATOMIC_EXCHANGE16_U
            | EXPR_I32_ATOMIC_COMPARE_EXCHANGE16_U
            | EXPR_I64_ATOMIC_ADD16_U
            | EXPR_I64_ATOMIC_SUB16_U
            | EXPR_I64_ATOMIC_AND16_U
            | EXPR_I64_ATOMIC_OR16_U
            | EXPR_I64_ATOMIC_XOR16_U
            | EXPR_I64_ATOMIC_EXCHANGE16_U
            | EXPR_I64_ATOMIC_COMPARE_EXCHANGE16_U
            | EXPR_S128_LOAD16_SPLAT => 1,
            EXPR_I32_LOAD_MEM8_S
            | EXPR_I32_LOAD_MEM8_U
            | EXPR_I64_LOAD_MEM8_S
            | EXPR_I64_LOAD_MEM8_U
            | EXPR_I32_STORE_MEM8
            | EXPR_I64_STORE_MEM8
            | EXPR_I32_ATOMIC_STORE8_U
            | EXPR_I64_ATOMIC_STORE8_U
            | EXPR_I32_ATOMIC_LOAD8_U
            | EXPR_I64_ATOMIC_LOAD8_U
            | EXPR_I32_ATOMIC_ADD8_U
            | EXPR_I32_ATOMIC_SUB8_U
            | EXPR_I32_ATOMIC_AND8_U
            | EXPR_I32_ATOMIC_OR8_U
            | EXPR_I32_ATOMIC_XOR8_U
            | EXPR_I32_ATOMIC_EXCHANGE8_U
            | EXPR_I32_ATOMIC_COMPARE_EXCHANGE8_U
            | EXPR_I64_ATOMIC_ADD8_U
            | EXPR_I64_ATOMIC_SUB8_U
            | EXPR_I64_ATOMIC_AND8_U
            | EXPR_I64_ATOMIC_OR8_U
            | EXPR_I64_ATOMIC_XOR8_U
            | EXPR_I64_ATOMIC_EXCHANGE8_U
            | EXPR_I64_ATOMIC_COMPARE_EXCHANGE8_U
            | EXPR_S128_LOAD8_SPLAT => 0,
            _ => 0,
        }
    }

    pub unsafe fn memop_plain_expr_f32_load_mem(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop_2::<{ EXPR_F32_LOAD_MEM }>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_f32_store_mem(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop_data_range::<{ EXPR_F32_STORE_MEM }, { ValueKind::F32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_f64_load_mem(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop_2::<{ EXPR_F64_LOAD_MEM }>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_f64_store_mem(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop_data_range::<{ EXPR_F64_STORE_MEM }, { ValueKind::F64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i32_atomic_add(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop::<{ EXPR_I32_ATOMIC_ADD }, { ValueKind::I32 as u8 }, 2>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i32_atomic_add16_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop::<{ EXPR_I32_ATOMIC_ADD16_U }, { ValueKind::I32 as u8 }, 1>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i32_atomic_add8_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop::<{ EXPR_I32_ATOMIC_ADD8_U }, { ValueKind::I32 as u8 }, 0>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i32_atomic_and(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop::<{ EXPR_I32_ATOMIC_AND }, { ValueKind::I32 as u8 }, 2>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i32_atomic_and16_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop::<{ EXPR_I32_ATOMIC_AND16_U }, { ValueKind::I32 as u8 }, 1>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i32_atomic_and8_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop::<{ EXPR_I32_ATOMIC_AND8_U }, { ValueKind::I32 as u8 }, 0>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i32_atomic_compare_exchange(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop_4::<{ EXPR_I32_ATOMIC_COMPARE_EXCHANGE }, { ValueKind::I32 as u8 }, 2>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i32_atomic_compare_exchange16_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop_4::<{ EXPR_I32_ATOMIC_COMPARE_EXCHANGE16_U }, { ValueKind::I32 as u8 }, 1>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i32_atomic_compare_exchange8_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop_4::<{ EXPR_I32_ATOMIC_COMPARE_EXCHANGE8_U }, { ValueKind::I32 as u8 }, 0>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i32_atomic_exchange(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop::<{ EXPR_I32_ATOMIC_EXCHANGE }, { ValueKind::I32 as u8 }, 2>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i32_atomic_exchange16_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop::<{ EXPR_I32_ATOMIC_EXCHANGE16_U }, { ValueKind::I32 as u8 }, 1>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i32_atomic_exchange8_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop::<{ EXPR_I32_ATOMIC_EXCHANGE8_U }, { ValueKind::I32 as u8 }, 0>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i32_atomic_load16_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop_3::<{ EXPR_I32_ATOMIC_LOAD16_U }, 1>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i32_atomic_load8_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop_3::<{ EXPR_I32_ATOMIC_LOAD8_U }, 0>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i32_atomic_load(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop_3::<{ EXPR_I32_ATOMIC_LOAD }, 2>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i32_atomic_or(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop::<{ EXPR_I32_ATOMIC_OR }, { ValueKind::I32 as u8 }, 2>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i32_atomic_or16_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop::<{ EXPR_I32_ATOMIC_OR16_U }, { ValueKind::I32 as u8 }, 1>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i32_atomic_or8_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop::<{ EXPR_I32_ATOMIC_OR8_U }, { ValueKind::I32 as u8 }, 0>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i32_atomic_store(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop::<{ EXPR_I32_ATOMIC_STORE }, { ValueKind::I32 as u8 }, 2>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i32_atomic_store16_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop::<{ EXPR_I32_ATOMIC_STORE16_U }, { ValueKind::I32 as u8 }, 1>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i32_atomic_store8_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop::<{ EXPR_I32_ATOMIC_STORE8_U }, { ValueKind::I32 as u8 }, 0>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i32_atomic_sub(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop::<{ EXPR_I32_ATOMIC_SUB }, { ValueKind::I32 as u8 }, 2>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i32_atomic_sub16_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop::<{ EXPR_I32_ATOMIC_SUB16_U }, { ValueKind::I32 as u8 }, 1>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i32_atomic_sub8_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop::<{ EXPR_I32_ATOMIC_SUB8_U }, { ValueKind::I32 as u8 }, 0>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i32_atomic_xor(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop::<{ EXPR_I32_ATOMIC_XOR }, { ValueKind::I32 as u8 }, 2>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i32_atomic_xor16_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop::<{ EXPR_I32_ATOMIC_XOR16_U }, { ValueKind::I32 as u8 }, 1>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i32_atomic_xor8_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop::<{ EXPR_I32_ATOMIC_XOR8_U }, { ValueKind::I32 as u8 }, 0>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i32_load_mem16_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop_2::<{ EXPR_I32_LOAD_MEM16_S }>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i32_load_mem16_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop_2::<{ EXPR_I32_LOAD_MEM16_U }>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i32_load_mem8_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop_2::<{ EXPR_I32_LOAD_MEM8_S }>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i32_load_mem8_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop_2::<{ EXPR_I32_LOAD_MEM8_U }>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i32_load_mem(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop_2::<{ EXPR_I32_LOAD_MEM }>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i32_store_mem(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop_data_range::<{ EXPR_I32_STORE_MEM }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i32_store_mem16(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop_data_range::<{ EXPR_I32_STORE_MEM16 }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i32_store_mem8(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop_data_range::<{ EXPR_I32_STORE_MEM8 }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i64_atomic_add(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop::<{ EXPR_I64_ATOMIC_ADD }, { ValueKind::I64 as u8 }, 3>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i64_atomic_add16_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop::<{ EXPR_I64_ATOMIC_ADD16_U }, { ValueKind::I64 as u8 }, 1>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i64_atomic_add32_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop::<{ EXPR_I64_ATOMIC_ADD32_U }, { ValueKind::I64 as u8 }, 2>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i64_atomic_add8_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop::<{ EXPR_I64_ATOMIC_ADD8_U }, { ValueKind::I64 as u8 }, 0>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i64_atomic_and(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop::<{ EXPR_I64_ATOMIC_AND }, { ValueKind::I64 as u8 }, 3>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i64_atomic_and16_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop::<{ EXPR_I64_ATOMIC_AND16_U }, { ValueKind::I64 as u8 }, 1>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i64_atomic_and32_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop::<{ EXPR_I64_ATOMIC_AND32_U }, { ValueKind::I64 as u8 }, 2>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i64_atomic_and8_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop::<{ EXPR_I64_ATOMIC_AND8_U }, { ValueKind::I64 as u8 }, 0>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i64_atomic_compare_exchange(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop_4::<{ EXPR_I64_ATOMIC_COMPARE_EXCHANGE }, { ValueKind::I64 as u8 }, 3>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i64_atomic_compare_exchange16_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop_4::<{ EXPR_I64_ATOMIC_COMPARE_EXCHANGE16_U }, { ValueKind::I64 as u8 }, 1>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i64_atomic_compare_exchange32_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop_4::<{ EXPR_I64_ATOMIC_COMPARE_EXCHANGE32_U }, { ValueKind::I64 as u8 }, 2>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i64_atomic_compare_exchange8_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop_4::<{ EXPR_I64_ATOMIC_COMPARE_EXCHANGE8_U }, { ValueKind::I64 as u8 }, 0>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i64_atomic_exchange(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop::<{ EXPR_I64_ATOMIC_EXCHANGE }, { ValueKind::I64 as u8 }, 3>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i64_atomic_exchange16_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop::<{ EXPR_I64_ATOMIC_EXCHANGE16_U }, { ValueKind::I64 as u8 }, 1>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i64_atomic_exchange32_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop::<{ EXPR_I64_ATOMIC_EXCHANGE32_U }, { ValueKind::I64 as u8 }, 2>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i64_atomic_exchange8_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop::<{ EXPR_I64_ATOMIC_EXCHANGE8_U }, { ValueKind::I64 as u8 }, 0>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i64_atomic_load16_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop_3::<{ EXPR_I64_ATOMIC_LOAD16_U }, 1>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i64_atomic_load32_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop_3::<{ EXPR_I64_ATOMIC_LOAD32_U }, 2>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i64_atomic_load8_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop_3::<{ EXPR_I64_ATOMIC_LOAD8_U }, 0>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i64_atomic_load(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop_3::<{ EXPR_I64_ATOMIC_LOAD }, 3>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i64_atomic_or(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop::<{ EXPR_I64_ATOMIC_OR }, { ValueKind::I64 as u8 }, 3>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i64_atomic_or16_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop::<{ EXPR_I64_ATOMIC_OR16_U }, { ValueKind::I64 as u8 }, 1>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i64_atomic_or32_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop::<{ EXPR_I64_ATOMIC_OR32_U }, { ValueKind::I64 as u8 }, 2>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i64_atomic_or8_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop::<{ EXPR_I64_ATOMIC_OR8_U }, { ValueKind::I64 as u8 }, 0>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i64_atomic_store(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop::<{ EXPR_I64_ATOMIC_STORE }, { ValueKind::I64 as u8 }, 3>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i64_atomic_store16_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop::<{ EXPR_I64_ATOMIC_STORE16_U }, { ValueKind::I64 as u8 }, 1>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i64_atomic_store32_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop::<{ EXPR_I64_ATOMIC_STORE32_U }, { ValueKind::I64 as u8 }, 2>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i64_atomic_store8_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop::<{ EXPR_I64_ATOMIC_STORE8_U }, { ValueKind::I64 as u8 }, 0>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i64_atomic_sub(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop::<{ EXPR_I64_ATOMIC_SUB }, { ValueKind::I64 as u8 }, 3>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i64_atomic_sub16_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop::<{ EXPR_I64_ATOMIC_SUB16_U }, { ValueKind::I64 as u8 }, 1>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i64_atomic_sub32_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop::<{ EXPR_I64_ATOMIC_SUB32_U }, { ValueKind::I64 as u8 }, 2>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i64_atomic_sub8_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop::<{ EXPR_I64_ATOMIC_SUB8_U }, { ValueKind::I64 as u8 }, 0>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i64_atomic_xor(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop::<{ EXPR_I64_ATOMIC_XOR }, { ValueKind::I64 as u8 }, 3>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i64_atomic_xor16_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop::<{ EXPR_I64_ATOMIC_XOR16_U }, { ValueKind::I64 as u8 }, 1>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i64_atomic_xor32_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop::<{ EXPR_I64_ATOMIC_XOR32_U }, { ValueKind::I64 as u8 }, 2>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i64_atomic_xor8_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop::<{ EXPR_I64_ATOMIC_XOR8_U }, { ValueKind::I64 as u8 }, 0>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i64_load_mem16_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop_2::<{ EXPR_I64_LOAD_MEM16_S }>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i64_load_mem16_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop_2::<{ EXPR_I64_LOAD_MEM16_U }>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i64_load_mem32_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop_2::<{ EXPR_I64_LOAD_MEM32_S }>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i64_load_mem32_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop_2::<{ EXPR_I64_LOAD_MEM32_U }>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i64_load_mem8_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop_2::<{ EXPR_I64_LOAD_MEM8_S }>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i64_load_mem8_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop_2::<{ EXPR_I64_LOAD_MEM8_U }>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i64_load_mem(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop_2::<{ EXPR_I64_LOAD_MEM }>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i64_store_mem(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop_data_range::<{ EXPR_I64_STORE_MEM }, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i64_store_mem16(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop_data_range::<{ EXPR_I64_STORE_MEM16 }, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i64_store_mem32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop_data_range::<{ EXPR_I64_STORE_MEM32 }, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_i64_store_mem8(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop_data_range::<{ EXPR_I64_STORE_MEM8 }, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_s128_load16_splat(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop_2::<{ EXPR_S128_LOAD16_SPLAT }>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_s128_load16x4_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop_2::<{ EXPR_S128_LOAD16X4_S }>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_s128_load16x4_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop_2::<{ EXPR_S128_LOAD16X4_U }>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_s128_load32_splat(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop_2::<{ EXPR_S128_LOAD32_SPLAT }>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_s128_load32_zero(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop_2::<{ EXPR_S128_LOAD32_ZERO }>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_s128_load32x2_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop_2::<{ EXPR_S128_LOAD32X2_S }>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_s128_load32x2_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop_2::<{ EXPR_S128_LOAD32X2_U }>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_s128_load64_splat(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop_2::<{ EXPR_S128_LOAD64_SPLAT }>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_s128_load64_zero(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop_2::<{ EXPR_S128_LOAD64_ZERO }>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_s128_load8_splat(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop_2::<{ EXPR_S128_LOAD8_SPLAT }>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_s128_load8x8_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop_2::<{ EXPR_S128_LOAD8X8_S }>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_s128_load8x8_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop_2::<{ EXPR_S128_LOAD8X8_U }>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_s128_load_mem(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop_2::<{ EXPR_S128_LOAD_MEM }>(Ptr::new(p1))
    }

    pub unsafe fn memop_plain_expr_s128_store_mem(p0: *mut Self, p1: *mut DataRange) {
        (*p0).memop_data_range::<{ EXPR_S128_STORE_MEM }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f32x4_abs(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_F32X4_ABS }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f32x4_add(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_F32X4_ADD }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f32x4_ceil(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_F32X4_CEIL }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f32x4_demote_f64x2_zero(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_F32X4_DEMOTE_F64X2_ZERO }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f32x4_div(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_F32X4_DIV }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f32x4_eq(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_F32X4_EQ }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f32x4_floor(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_F32X4_FLOOR }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f32x4_ge(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_F32X4_GE }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f32x4_gt(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_F32X4_GT }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f32x4_le(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_F32X4_LE }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f32x4_lt(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_F32X4_LT }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f32x4_max(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_F32X4_MAX }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f32x4_min(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_F32X4_MIN }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f32x4_mul(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_F32X4_MUL }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f32x4_ne(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_F32X4_NE }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f32x4_nearest_int(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_F32X4_NEAREST_INT }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f32x4_neg(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_F32X4_NEG }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f32x4_pmax(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_F32X4_PMAX }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f32x4_pmin(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_F32X4_PMIN }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f32x4_qfma(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_s128::<{ EXPR_F32X4_QFMA }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f32x4_qfms(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_s128::<{ EXPR_F32X4_QFMS }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f32x4_relaxed_max(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_F32X4_RELAXED_MAX }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f32x4_relaxed_min(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_F32X4_RELAXED_MIN }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f32x4_s_convert_i32x4(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_F32X4_S_CONVERT_I32X4 }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f32x4_splat(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_F32X4_SPLAT }, { ValueKind::F32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f32x4_sqrt(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_F32X4_SQRT }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f32x4_sub(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_F32X4_SUB }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f32x4_trunc(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_F32X4_TRUNC }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f32x4_u_convert_i32x4(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_F32X4_U_CONVERT_I32X4 }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f64x2_abs(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_F64X2_ABS }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f64x2_add(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_F64X2_ADD }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f64x2_ceil(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_F64X2_CEIL }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f64x2_convert_low_i32x4_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_F64X2_CONVERT_LOW_I32X4_S }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f64x2_convert_low_i32x4_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_F64X2_CONVERT_LOW_I32X4_U }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f64x2_div(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_F64X2_DIV }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f64x2_eq(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_F64X2_EQ }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f64x2_floor(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_F64X2_FLOOR }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f64x2_ge(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_F64X2_GE }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f64x2_gt(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_F64X2_GT }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f64x2_le(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_F64X2_LE }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f64x2_lt(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_F64X2_LT }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f64x2_max(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_F64X2_MAX }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f64x2_min(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_F64X2_MIN }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f64x2_mul(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_F64X2_MUL }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f64x2_ne(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_F64X2_NE }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f64x2_nearest_int(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_F64X2_NEAREST_INT }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f64x2_neg(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_F64X2_NEG }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f64x2_pmax(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_F64X2_PMAX }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f64x2_pmin(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_F64X2_PMIN }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f64x2_promote_low_f32x4(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_F64X2_PROMOTE_LOW_F32X4 }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f64x2_qfma(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_s128::<{ EXPR_F64X2_QFMA }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f64x2_qfms(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_s128::<{ EXPR_F64X2_QFMS }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f64x2_relaxed_max(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_F64X2_RELAXED_MAX }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f64x2_relaxed_min(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_F64X2_RELAXED_MIN }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f64x2_splat(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_F64X2_SPLAT }, { ValueKind::F64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f64x2_sqrt(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_F64X2_SQRT }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f64x2_sub(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_F64X2_SUB }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_f64x2_trunc(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_F64X2_TRUNC }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i16x8_abs(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I16X8_ABS }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i16x8_add(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I16X8_ADD }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i16x8_add_sat_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I16X8_ADD_SAT_S }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i16x8_add_sat_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I16X8_ADD_SAT_U }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i16x8_all_true(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I16X8_ALL_TRUE }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i16x8_bit_mask(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I16X8_BIT_MASK }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i16x8_dot_i8x16_i7x16_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I16X8_DOT_I8X16_I7X16_S }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i16x8_eq(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I16X8_EQ }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i16x8_ext_add_pairwise_i8x16_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I16X8_EXT_ADD_PAIRWISE_I8X16_S }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i16x8_ext_add_pairwise_i8x16_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I16X8_EXT_ADD_PAIRWISE_I8X16_U }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i16x8_ext_mul_high_i8x16_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I16X8_EXT_MUL_HIGH_I8X16_S }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i16x8_ext_mul_high_i8x16_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I16X8_EXT_MUL_HIGH_I8X16_U }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i16x8_ext_mul_low_i8x16_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I16X8_EXT_MUL_LOW_I8X16_S }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i16x8_ext_mul_low_i8x16_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I16X8_EXT_MUL_LOW_I8X16_U }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i16x8_ge_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I16X8_GE_S }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i16x8_ge_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I16X8_GE_U }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i16x8_gt_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I16X8_GT_S }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i16x8_gt_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I16X8_GT_U }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i16x8_le_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I16X8_LE_S }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i16x8_le_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I16X8_LE_U }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i16x8_lt_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I16X8_LT_S }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i16x8_lt_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I16X8_LT_U }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i16x8_max_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I16X8_MAX_S }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i16x8_max_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I16X8_MAX_U }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i16x8_min_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I16X8_MIN_S }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i16x8_min_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I16X8_MIN_U }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i16x8_mul(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I16X8_MUL }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i16x8_ne(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I16X8_NE }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i16x8_neg(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I16X8_NEG }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i16x8_q15_mul_r_sat_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I16X8_Q15_MUL_R_SAT_S }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i16x8_relaxed_lane_select(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_s128::<{ EXPR_I16X8_RELAXED_LANE_SELECT }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i16x8_rounding_average_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I16X8_ROUNDING_AVERAGE_U }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i16x8_s_convert_i32x4(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I16X8_S_CONVERT_I32X4 }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i16x8_s_convert_i8x16_high(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I16X8_S_CONVERT_I8X16_HIGH }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i16x8_s_convert_i8x16_low(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I16X8_S_CONVERT_I8X16_LOW }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i16x8_shl(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I16X8_SHL }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i16x8_shr_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I16X8_SHR_S }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i16x8_shr_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I16X8_SHR_U }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i16x8_splat(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I16X8_SPLAT }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i16x8_sub(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I16X8_SUB }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i16x8_sub_sat_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I16X8_SUB_SAT_S }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i16x8_sub_sat_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I16X8_SUB_SAT_U }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i16x8_u_convert_i32x4(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I16X8_U_CONVERT_I32X4 }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i16x8_u_convert_i8x16_high(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I16X8_U_CONVERT_I8X16_HIGH }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i16x8_u_convert_i8x16_low(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I16X8_U_CONVERT_I8X16_LOW }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i32_s_convert_sat_f32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I32_S_CONVERT_SAT_F32 }, { ValueKind::F32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i32_s_convert_sat_f64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I32_S_CONVERT_SAT_F64 }, { ValueKind::F64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i32_u_convert_sat_f32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I32_U_CONVERT_SAT_F32 }, { ValueKind::F32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i32_u_convert_sat_f64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I32_U_CONVERT_SAT_F64 }, { ValueKind::F64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i32x4_abs(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I32X4_ABS }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i32x4_add(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I32X4_ADD }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i32x4_all_true(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I32X4_ALL_TRUE }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i32x4_bit_mask(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I32X4_BIT_MASK }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i32x4_dot_i16x8_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I32X4_DOT_I16X8_S }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i32x4_dot_i8x16_i7x16_add_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_s128::<{ EXPR_I32X4_DOT_I8X16_I7X16_ADD_S }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i32x4_eq(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I32X4_EQ }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i32x4_ext_add_pairwise_i16x8_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I32X4_EXT_ADD_PAIRWISE_I16X8_S }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i32x4_ext_add_pairwise_i16x8_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I32X4_EXT_ADD_PAIRWISE_I16X8_U }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i32x4_ext_mul_high_i16x8_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I32X4_EXT_MUL_HIGH_I16X8_S }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i32x4_ext_mul_high_i16x8_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I32X4_EXT_MUL_HIGH_I16X8_U }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i32x4_ext_mul_low_i16x8_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I32X4_EXT_MUL_LOW_I16X8_S }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i32x4_ext_mul_low_i16x8_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I32X4_EXT_MUL_LOW_I16X8_U }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i32x4_ge_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I32X4_GE_S }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i32x4_ge_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I32X4_GE_U }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i32x4_gt_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I32X4_GT_S }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i32x4_gt_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I32X4_GT_U }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i32x4_le_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I32X4_LE_S }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i32x4_le_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I32X4_LE_U }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i32x4_lt_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I32X4_LT_S }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i32x4_lt_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I32X4_LT_U }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i32x4_max_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I32X4_MAX_S }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i32x4_max_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I32X4_MAX_U }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i32x4_min_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I32X4_MIN_S }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i32x4_min_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I32X4_MIN_U }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i32x4_mul(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I32X4_MUL }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i32x4_ne(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I32X4_NE }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i32x4_neg(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I32X4_NEG }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i32x4_relaxed_lane_select(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_s128::<{ EXPR_I32X4_RELAXED_LANE_SELECT }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i32x4_relaxed_trunc_f32x4_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I32X4_RELAXED_TRUNC_F32X4_S }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i32x4_relaxed_trunc_f32x4_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I32X4_RELAXED_TRUNC_F32X4_U }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i32x4_relaxed_trunc_f64x2_s_zero(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I32X4_RELAXED_TRUNC_F64X2_S_ZERO }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i32x4_relaxed_trunc_f64x2_u_zero(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I32X4_RELAXED_TRUNC_F64X2_U_ZERO }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i32x4_s_convert_f32x4(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I32X4_S_CONVERT_F32X4 }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i32x4_s_convert_i16x8_high(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I32X4_S_CONVERT_I16X8_HIGH }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i32x4_s_convert_i16x8_low(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I32X4_S_CONVERT_I16X8_LOW }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i32x4_shl(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I32X4_SHL }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i32x4_shr_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I32X4_SHR_S }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i32x4_shr_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I32X4_SHR_U }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i32x4_splat(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I32X4_SPLAT }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i32x4_sub(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I32X4_SUB }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i32x4_trunc_sat_f64x2_s_zero(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I32X4_TRUNC_SAT_F64X2_S_ZERO }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i32x4_trunc_sat_f64x2_u_zero(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I32X4_TRUNC_SAT_F64X2_U_ZERO }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i32x4_u_convert_f32x4(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I32X4_U_CONVERT_F32X4 }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i32x4_u_convert_i16x8_high(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I32X4_U_CONVERT_I16X8_HIGH }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i32x4_u_convert_i16x8_low(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I32X4_U_CONVERT_I16X8_LOW }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i64_s_convert_sat_f32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I64_S_CONVERT_SAT_F32 }, { ValueKind::F32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i64_s_convert_sat_f64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I64_S_CONVERT_SAT_F64 }, { ValueKind::F64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i64_u_convert_sat_f32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I64_U_CONVERT_SAT_F32 }, { ValueKind::F32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i64_u_convert_sat_f64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I64_U_CONVERT_SAT_F64 }, { ValueKind::F64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i64x2_abs(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I64X2_ABS }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i64x2_add(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I64X2_ADD }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i64x2_all_true(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I64X2_ALL_TRUE }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i64x2_bit_mask(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I64X2_BIT_MASK }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i64x2_eq(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I64X2_EQ }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i64x2_ext_mul_high_i32x4_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I64X2_EXT_MUL_HIGH_I32X4_S }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i64x2_ext_mul_high_i32x4_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I64X2_EXT_MUL_HIGH_I32X4_U }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i64x2_ext_mul_low_i32x4_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I64X2_EXT_MUL_LOW_I32X4_S }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i64x2_ext_mul_low_i32x4_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I64X2_EXT_MUL_LOW_I32X4_U }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i64x2_ge_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I64X2_GE_S }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i64x2_gt_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I64X2_GT_S }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i64x2_le_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I64X2_LE_S }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i64x2_lt_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I64X2_LT_S }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i64x2_mul(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I64X2_MUL }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i64x2_ne(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I64X2_NE }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i64x2_neg(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I64X2_NEG }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i64x2_relaxed_lane_select(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_s128::<{ EXPR_I64X2_RELAXED_LANE_SELECT }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i64x2_s_convert_i32x4_high(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I64X2_S_CONVERT_I32X4_HIGH }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i64x2_s_convert_i32x4_low(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I64X2_S_CONVERT_I32X4_LOW }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i64x2_shl(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I64X2_SHL }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i64x2_shr_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I64X2_SHR_S }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i64x2_shr_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I64X2_SHR_U }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i64x2_splat(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I64X2_SPLAT }, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i64x2_sub(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I64X2_SUB }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i64x2_u_convert_i32x4_high(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I64X2_U_CONVERT_I32X4_HIGH }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i64x2_u_convert_i32x4_low(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I64X2_U_CONVERT_I32X4_LOW }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i8x16_abs(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I8X16_ABS }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i8x16_add(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I8X16_ADD }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i8x16_add_sat_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I8X16_ADD_SAT_S }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i8x16_add_sat_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I8X16_ADD_SAT_U }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i8x16_all_true(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I8X16_ALL_TRUE }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i8x16_bit_mask(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I8X16_BIT_MASK }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i8x16_eq(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I8X16_EQ }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i8x16_ge_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I8X16_GE_S }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i8x16_ge_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I8X16_GE_U }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i8x16_gt_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I8X16_GT_S }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i8x16_gt_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I8X16_GT_U }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i8x16_le_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I8X16_LE_S }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i8x16_le_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I8X16_LE_U }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i8x16_lt_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I8X16_LT_S }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i8x16_lt_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I8X16_LT_U }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i8x16_max_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I8X16_MAX_S }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i8x16_max_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I8X16_MAX_U }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i8x16_min_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I8X16_MIN_S }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i8x16_min_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I8X16_MIN_U }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i8x16_ne(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I8X16_NE }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i8x16_neg(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I8X16_NEG }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i8x16_popcnt(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I8X16_POPCNT }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i8x16_relaxed_lane_select(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_s128::<{ EXPR_I8X16_RELAXED_LANE_SELECT }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i8x16_relaxed_swizzle(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I8X16_RELAXED_SWIZZLE }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i8x16_rounding_average_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I8X16_ROUNDING_AVERAGE_U }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i8x16_s_convert_i16x8(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I8X16_S_CONVERT_I16X8 }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i8x16_shl(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I8X16_SHL }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i8x16_shr_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I8X16_SHR_S }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i8x16_shr_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I8X16_SHR_U }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i8x16_splat(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_I8X16_SPLAT }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i8x16_sub(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I8X16_SUB }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i8x16_sub_sat_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I8X16_SUB_SAT_S }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i8x16_sub_sat_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I8X16_SUB_SAT_U }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i8x16_swizzle(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I8X16_SWIZZLE }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_i8x16_u_convert_i16x8(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_I8X16_U_CONVERT_I16X8 }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_s128_and(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_S128_AND }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_s128_and_not(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_S128_AND_NOT }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_s128_not(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_S128_NOT }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_s128_or(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_S128_OR }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_s128_select(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_s128::<{ EXPR_S128_SELECT }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_s128_xor(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix_2::<{ EXPR_S128_XOR }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn op_with_prefix_plain_expr_v128_any_true(p0: *mut Self, p1: *mut DataRange) {
        (*p0).op_with_prefix::<{ EXPR_V128_ANY_TRUE }, { ValueKind::S128 as u8 }>(Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn wide_arithmetic_op_expr_i64_add128(&self, data: Ptr<DataRange>) {
        if !V8_FLAGS.wasm_wide_arithmetic.to_value() {
            self.generate_i64(data);
            return;
        }
        self.generate_3::<{ ValueKind::I64 as u8 }>(data);
        self.builder.emit_with_prefix(EXPR_I64_ADD128);
        self.consume_and_generate(
            vector_of_2::<_, 2>(WIDE_ARITHMETIC_OP_RETURNS.p()),
            vector_of_2::<_, 1>(WIDE_ARITHMETIC_OP_WANTED_EXPR_I64_ADD128.p()),
            data,
        );
    }

    pub unsafe fn wide_arithmetic_op_plain_expr_i64_add128(p0: *mut Self, p1: *mut DataRange) {
        (*p0).wide_arithmetic_op_expr_i64_add128(Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn wide_arithmetic_op_expr_i64_mul_wide_s(&self, data: Ptr<DataRange>) {
        if !V8_FLAGS.wasm_wide_arithmetic.to_value() {
            self.generate_i64(data);
            return;
        }
        self.generate_2::<{ ValueKind::I64 as u8 }, { ValueKind::I64 as u8 }>(data);
        self.builder.emit_with_prefix(EXPR_I64_MUL_WIDE_S);
        self.consume_and_generate(
            vector_of_2::<_, 2>(WIDE_ARITHMETIC_OP_RETURNS.p()),
            vector_of_2::<_, 1>(WIDE_ARITHMETIC_OP_WANTED_EXPR_I64_MUL_WIDE_S.p()),
            data,
        );
    }

    pub unsafe fn wide_arithmetic_op_plain_expr_i64_mul_wide_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).wide_arithmetic_op_expr_i64_mul_wide_s(Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn wide_arithmetic_op_expr_i64_mul_wide_u(&self, data: Ptr<DataRange>) {
        if !V8_FLAGS.wasm_wide_arithmetic.to_value() {
            self.generate_i64(data);
            return;
        }
        self.generate_2::<{ ValueKind::I64 as u8 }, { ValueKind::I64 as u8 }>(data);
        self.builder.emit_with_prefix(EXPR_I64_MUL_WIDE_U);
        self.consume_and_generate(
            vector_of_2::<_, 2>(WIDE_ARITHMETIC_OP_RETURNS.p()),
            vector_of_2::<_, 1>(WIDE_ARITHMETIC_OP_WANTED_EXPR_I64_MUL_WIDE_U.p()),
            data,
        );
    }

    pub unsafe fn wide_arithmetic_op_plain_expr_i64_mul_wide_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).wide_arithmetic_op_expr_i64_mul_wide_u(Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn wide_arithmetic_op_expr_i64_sub128(&self, data: Ptr<DataRange>) {
        if !V8_FLAGS.wasm_wide_arithmetic.to_value() {
            self.generate_i64(data);
            return;
        }
        self.generate_3::<{ ValueKind::I64 as u8 }>(data);
        self.builder.emit_with_prefix(EXPR_I64_SUB128);
        self.consume_and_generate(
            vector_of_2::<_, 2>(WIDE_ARITHMETIC_OP_RETURNS.p()),
            vector_of_2::<_, 1>(WIDE_ARITHMETIC_OP_WANTED_EXPR_I64_SUB128.p()),
            data,
        );
    }

    pub unsafe fn wide_arithmetic_op_plain_expr_i64_sub128(p0: *mut Self, p1: *mut DataRange) {
        (*p0).wide_arithmetic_op_expr_i64_sub128(Ptr::new(p1))
    }
}

pub static WIDE_ARITHMETIC_OP_RETURNS: rt::Const<[ValueType; 2]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
]);

pub static WIDE_ARITHMETIC_OP_WANTED_EXPR_I64_MUL_WIDE_S: rt::Const<[ValueType; 1]> =
    rt::Const::new([ValueType { base: ValueTypeBase { bit_field: 12320 } }]);

pub static WIDE_ARITHMETIC_OP_WANTED_EXPR_I64_ADD128: rt::Const<[ValueType; 1]> =
    rt::Const::new([ValueType { base: ValueTypeBase { bit_field: 12320 } }]);

pub static WIDE_ARITHMETIC_OP_WANTED_EXPR_I64_MUL_WIDE_U: rt::Const<[ValueType; 1]> =
    rt::Const::new([ValueType { base: ValueTypeBase { bit_field: 12320 } }]);

pub static WIDE_ARITHMETIC_OP_WANTED_EXPR_I64_SUB128: rt::Const<[ValueType; 1]> =
    rt::Const::new([ValueType { base: ValueTypeBase { bit_field: 12320 } }]);

impl BodyGen {
    #[inline]
    pub unsafe fn simd_const(&self, data: Ptr<DataRange>) {
        self.builder.emit_with_prefix(EXPR_S128_CONST);
        for _ in 0..SIMD128_SIZE {
            self.builder.emit_byte(data.get_pseudo_random_u8());
        }
    }

    pub unsafe fn simd_const_plain(p0: *mut Self, p1: *mut DataRange) { (*p0).simd_const(Ptr::new(p1)) }

    pub unsafe fn simd_lane_op_plain_expr_f32x4_extract_lane(p0: *mut Self, p1: *mut DataRange) {
        (*p0).simd_lane_op::<{ EXPR_F32X4_EXTRACT_LANE }, 4>(Ptr::new(p1))
    }

    pub unsafe fn simd_lane_op_plain_expr_f32x4_replace_lane(p0: *mut Self, p1: *mut DataRange) {
        (*p0).simd_lane_op_2::<{ EXPR_F32X4_REPLACE_LANE }, 4, { ValueKind::F32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn simd_lane_op_plain_expr_f64x2_extract_lane(p0: *mut Self, p1: *mut DataRange) {
        (*p0).simd_lane_op::<{ EXPR_F64X2_EXTRACT_LANE }, 2>(Ptr::new(p1))
    }

    pub unsafe fn simd_lane_op_plain_expr_f64x2_replace_lane(p0: *mut Self, p1: *mut DataRange) {
        (*p0).simd_lane_op_2::<{ EXPR_F64X2_REPLACE_LANE }, 2, { ValueKind::F64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn simd_lane_op_plain_expr_i16x8_extract_lane_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).simd_lane_op::<{ EXPR_I16X8_EXTRACT_LANE_S }, 8>(Ptr::new(p1))
    }

    pub unsafe fn simd_lane_op_plain_expr_i16x8_extract_lane_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).simd_lane_op::<{ EXPR_I16X8_EXTRACT_LANE_U }, 8>(Ptr::new(p1))
    }

    pub unsafe fn simd_lane_op_plain_expr_i16x8_replace_lane(p0: *mut Self, p1: *mut DataRange) {
        (*p0).simd_lane_op_2::<{ EXPR_I16X8_REPLACE_LANE }, 8, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn simd_lane_op_plain_expr_i32x4_extract_lane(p0: *mut Self, p1: *mut DataRange) {
        (*p0).simd_lane_op::<{ EXPR_I32X4_EXTRACT_LANE }, 4>(Ptr::new(p1))
    }

    pub unsafe fn simd_lane_op_plain_expr_i32x4_replace_lane(p0: *mut Self, p1: *mut DataRange) {
        (*p0).simd_lane_op_2::<{ EXPR_I32X4_REPLACE_LANE }, 4, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn simd_lane_op_plain_expr_i64x2_extract_lane(p0: *mut Self, p1: *mut DataRange) {
        (*p0).simd_lane_op::<{ EXPR_I64X2_EXTRACT_LANE }, 2>(Ptr::new(p1))
    }

    pub unsafe fn simd_lane_op_plain_expr_i64x2_replace_lane(p0: *mut Self, p1: *mut DataRange) {
        (*p0).simd_lane_op_2::<{ EXPR_I64X2_REPLACE_LANE }, 2, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn simd_lane_op_plain_expr_i8x16_extract_lane_s(p0: *mut Self, p1: *mut DataRange) {
        (*p0).simd_lane_op::<{ EXPR_I8X16_EXTRACT_LANE_S }, 16>(Ptr::new(p1))
    }

    pub unsafe fn simd_lane_op_plain_expr_i8x16_extract_lane_u(p0: *mut Self, p1: *mut DataRange) {
        (*p0).simd_lane_op::<{ EXPR_I8X16_EXTRACT_LANE_U }, 16>(Ptr::new(p1))
    }

    pub unsafe fn simd_lane_op_plain_expr_i8x16_replace_lane(p0: *mut Self, p1: *mut DataRange) {
        (*p0).simd_lane_op_2::<{ EXPR_I8X16_REPLACE_LANE }, 16, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn simd_lane_memop_plain_expr_s128_load16_lane(p0: *mut Self, p1: *mut DataRange) {
        (*p0).simd_lane_memop::<{ EXPR_S128_LOAD16_LANE }, 8>(Ptr::new(p1))
    }

    pub unsafe fn simd_lane_memop_plain_expr_s128_load32_lane(p0: *mut Self, p1: *mut DataRange) {
        (*p0).simd_lane_memop::<{ EXPR_S128_LOAD32_LANE }, 4>(Ptr::new(p1))
    }

    pub unsafe fn simd_lane_memop_plain_expr_s128_load64_lane(p0: *mut Self, p1: *mut DataRange) {
        (*p0).simd_lane_memop::<{ EXPR_S128_LOAD64_LANE }, 2>(Ptr::new(p1))
    }

    pub unsafe fn simd_lane_memop_plain_expr_s128_load8_lane(p0: *mut Self, p1: *mut DataRange) {
        (*p0).simd_lane_memop::<{ EXPR_S128_LOAD8_LANE }, 16>(Ptr::new(p1))
    }

    pub unsafe fn simd_lane_memop_plain_expr_s128_store16_lane(p0: *mut Self, p1: *mut DataRange) {
        (*p0).simd_lane_memop::<{ EXPR_S128_STORE16_LANE }, 8>(Ptr::new(p1))
    }

    pub unsafe fn simd_lane_memop_plain_expr_s128_store32_lane(p0: *mut Self, p1: *mut DataRange) {
        (*p0).simd_lane_memop::<{ EXPR_S128_STORE32_LANE }, 4>(Ptr::new(p1))
    }

    pub unsafe fn simd_lane_memop_plain_expr_s128_store64_lane(p0: *mut Self, p1: *mut DataRange) {
        (*p0).simd_lane_memop::<{ EXPR_S128_STORE64_LANE }, 2>(Ptr::new(p1))
    }

    pub unsafe fn simd_lane_memop_plain_expr_s128_store8_lane(p0: *mut Self, p1: *mut DataRange) {
        (*p0).simd_lane_memop::<{ EXPR_S128_STORE8_LANE }, 16>(Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn simd_shuffle(&self, data: Ptr<DataRange>) {
        self.generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(data);
        self.builder.emit_with_prefix(EXPR_I8X16_SHUFFLE);
        for _ in 0..SIMD128_SIZE {
            self.builder.emit_byte((data.get_u8() as i32 % 32) as u8);
        }
    }

    pub unsafe fn simd_shuffle_plain(p0: *mut Self, p1: *mut DataRange) { (*p0).simd_shuffle(Ptr::new(p1)) }

    #[inline]
    pub unsafe fn drop_(&self, data: Ptr<DataRange>) {
        let mut type_ = get_value_type(
            self.options,
            data,
            self.function_types.size().wrapping_add(self.structs.size()).wrapping_add(self.arrays.size()) as u32,
        );
        self.types_fixer.fixup_value_type(type_.p());
        self.generate_value_type(type_, data);
        self.builder.emit(EXPR_DROP);
    }

    pub unsafe fn drop_plain(p0: *mut Self, p1: *mut DataRange) { (*p0).drop_(Ptr::new(p1)) }

    pub unsafe fn call_plain_f32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).call::<{ ValueKind::F32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn call_plain_f64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).call::<{ ValueKind::F64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn call_plain_i32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).call::<{ ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn call_plain_i64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).call::<{ ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn call_plain_void(p0: *mut Self, p1: *mut DataRange) {
        (*p0).call::<{ ValueKind::Void as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn call_indirect_plain_f32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).call_indirect::<{ ValueKind::F32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn call_indirect_plain_f64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).call_indirect::<{ ValueKind::F64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn call_indirect_plain_i32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).call_indirect::<{ ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn call_indirect_plain_i64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).call_indirect::<{ ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn call_indirect_plain_void(p0: *mut Self, p1: *mut DataRange) {
        (*p0).call_indirect::<{ ValueKind::Void as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn call_ref_plain_f32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).call_ref::<{ ValueKind::F32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn call_ref_plain_f64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).call_ref::<{ ValueKind::F64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn call_ref_plain_i32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).call_ref::<{ ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn call_ref_plain_i64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).call_ref::<{ ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn call_ref_plain_void(p0: *mut Self, p1: *mut DataRange) {
        (*p0).call_ref::<{ ValueKind::Void as u8 }>(Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn convert(&self, src: ValueType, dst: ValueType) {
        let idx = |t: ValueType| match t.kind() {
            ValueKind::I32 => 0i32,
            ValueKind::I64 => 1i32,
            ValueKind::F32 => 2i32,
            ValueKind::F64 => 3i32,
            _ => unreachable!(),
        };
        let arr_idx: i32 = (idx(dst) << 2) | idx(src);
        self.builder.emit(*CONVERT_OPCODES.p().cast::<WasmOpcode>().offset(arr_idx as isize));
    }
}

pub static CONVERT_OPCODES: rt::Const<[WasmOpcode; 16]> = rt::Const::new([
    EXPR_NOP,
    EXPR_I32_CONVERT_I64,
    EXPR_I32_S_CONVERT_F32,
    EXPR_I32_S_CONVERT_F64,
    EXPR_I64_S_CONVERT_I32,
    EXPR_NOP,
    EXPR_I64_S_CONVERT_F32,
    EXPR_I64_S_CONVERT_F64,
    EXPR_F32_S_CONVERT_I32,
    EXPR_F32_S_CONVERT_I64,
    EXPR_NOP,
    EXPR_F32_CONVERT_F64,
    EXPR_F64_S_CONVERT_I32,
    EXPR_F64_S_CONVERT_I64,
    EXPR_F64_CONVERT_F32,
    EXPR_NOP,
]);

impl BodyGen {
    #[inline]
    pub unsafe fn choose_function_table_index(&self, data: Ptr<DataRange>) -> i32 {
        let table_count = self.builder.builder().num_tables();
        let start: i32 = rt::rem(data.get_u8() as i32, table_count);
        for i in 0..table_count {
            let index = start.wrapping_add(i) % table_count;
            if self.builder.builder().get_table_type(index as u32).is_reference_to(generic_kind::FUNC) {
                return index;
            }
        }
        fatal!(c"No funcref table found; table index 0 is expected to be funcref")
    }

    #[inline]
    pub unsafe fn call_import(&self, data: Ptr<DataRange>, mut wanted_kind: ValueType) {
        if self.module_imports.is_null() || self.module_imports.empty() {
            fatal!(c"Cannot call random imported function without module imports.");
        }
        let random_byte = data.get_u8();
        let func_index = rt::rem(random_byte as usize, self.module_imports.size()) as i32;
        let export_data = self.module_imports.index_mut(func_index as usize);
        let sig = export_data.sig;
        // Generate arguments.
        let mut i: usize = 0;
        while i < sig.parameter_count() {
            self.generate_value_type(sig.get_param(i), data);
            i += 1;
        }
        // Emit call.
        // If the return types of the callee happen to match the return types of the
        // caller, generate a tail call.
        let use_return_call = random_byte > 127;
        if use_return_call && sig.returns().eq(self.builder.signature().returns()) {
            self.builder.emit_with_u32_v_u32(EXPR_RETURN_CALL, export_data.index);
        } else {
            self.builder.emit_with_u32_v_u32(EXPR_CALL_FUNCTION, export_data.index);
        }
        if sig.return_count() == 0 && !WASM_VOID.eq(wanted_kind) {
            // The call did not generate a value. Thus just generate it here.
            self.generate_value_type(wanted_kind, data);
            return;
        }
        if WASM_VOID.eq(wanted_kind) {
            // The call did generate values, but we did not want one.
            let mut i: usize = 0;
            while i < sig.return_count() {
                self.builder.emit(EXPR_DROP);
                i += 1;
            }
            return;
        }
        let wanted_types = vector_of_with_size(wanted_kind.p(), 1);
        self.consume_and_generate(sig.returns(), wanted_types.to_vector(), data);
    }

    #[inline]
    pub unsafe fn call_with_wanted_kind(&self, data: Ptr<DataRange>, mut wanted_kind: ValueType, call_kind: CallKind) {
        let random_byte = data.get_u8();
        let func_index = rt::rem(random_byte as usize, self.functions.size()) as i32;
        let sig_index = *self.functions.index(func_index as usize);
        let sig = self.builder.builder().get_signature_module_type_index(sig_index);
        // Generate arguments.
        let mut i: usize = 0;
        while i < sig.parameter_count() {
            self.generate_value_type(sig.get_param(i), data);
            i += 1;
        }
        // Emit call.
        // If the return types of the callee happen to match the return types of the
        // caller, generate a tail call.
        let use_return_call = random_byte > 127;
        if use_return_call && sig.returns().eq(self.builder.signature().returns()) {
            if matches!(call_kind, CallKind::CallDirect) {
                self.builder.emit_with_u32_v_u32(
                    EXPR_RETURN_CALL,
                    self.num_imported_functions().wrapping_add(func_index) as u32,
                );
            } else if matches!(call_kind, CallKind::CallIndirect) {
                // This will not trap because table[func_index] always contains function
                // func_index.
                let table_index = self.choose_function_table_index(data) as u32;
                if self.builder.builder().is_table64(table_index) {
                    self.builder.emit_i64_const(func_index as isize);
                } else {
                    self.builder.emit_i32_const(func_index);
                }
                self.builder.emit_with_u32_v(EXPR_RETURN_CALL_INDIRECT, sig_index);
                self.builder.emit_byte(table_index as u8);
            } else {
                self.generate_ref_heap_type(
                    HeapType::index(sig_index, SharedFlag::new(false), RefTypeKind::Function, Exactness::AnySubtype),
                    data,
                    Nullability::Nullable,
                );
                self.builder.emit_with_u32_v(EXPR_RETURN_CALL_REF, sig_index);
            }
            return;
        } else if matches!(call_kind, CallKind::CallDirect) {
            self.builder
                .emit_with_u32_v_u32(EXPR_CALL_FUNCTION, self.num_imported_functions().wrapping_add(func_index) as u32);
        } else if matches!(call_kind, CallKind::CallIndirect) {
            // This will not trap because table[func_index] always contains function
            // func_index.
            let table_index = self.choose_function_table_index(data) as u32;
            if self.builder.builder().is_table64(table_index) {
                self.builder.emit_i64_const(func_index as isize);
            } else {
                self.builder.emit_i32_const(func_index);
            }
            self.builder.emit_with_u32_v(EXPR_CALL_INDIRECT, sig_index);
            self.builder.emit_byte(table_index as u8);
        } else {
            self.generate_ref_heap_type(
                HeapType::index(sig_index, SharedFlag::new(false), RefTypeKind::Function, Exactness::AnySubtype),
                data,
                Nullability::Nullable,
            );
            self.builder.emit_with_u32_v(EXPR_CALL_REF, sig_index);
        }
        if sig.return_count() == 0 && !WASM_VOID.eq(wanted_kind) {
            // The call did not generate a value. Thus just generate it here.
            self.generate_value_type(wanted_kind, data);
            return;
        }
        if WASM_VOID.eq(wanted_kind) {
            // The call did generate values, but we did not want one.
            let mut i: usize = 0;
            while i < sig.return_count() {
                self.builder.emit(EXPR_DROP);
                i += 1;
            }
            return;
        }
        let wanted_types = vector_of_with_size(wanted_kind.p(), 1);
        self.consume_and_generate(sig.returns(), wanted_types.to_vector(), data);
    }

    #[inline]
    pub unsafe fn as_nullable(&self, original: ValueType) -> ValueType {
        if !original.is_ref() {
            return original;
        }
        original.as_nullable(Nullability::Nullable)
    }

    #[inline]
    pub unsafe fn get_random_local(&self, data: Ptr<DataRange>, type_: ValueType) -> BodyGenVar {
        let locals_count = self.all_locals_count();
        if locals_count == 0 {
            return BodyGenVar::new();
        }
        let start_index = (data.get_u8() as usize % locals_count) as u32;
        let mut index = start_index;
        // TODO(14034): Ideally we would check for subtyping here over type
        // equality, but we don't have a module.
        while !WASM_TOP.eq(type_)
            && !self.local_type(index).eq(type_)
            && !self.as_nullable(self.local_type(index)).eq(type_)
        {
            index = (index.wrapping_add(1) as usize % locals_count) as u32;
            if index == start_index {
                return BodyGenVar::new();
            }
        }
        BodyGenVar::with_index(index, self.local_type(index))
    }

    #[inline]
    pub unsafe fn is_convertible_kind(kind: ValueKind) -> bool {
        matches!(kind, ValueKind::I32 | ValueKind::I64 | ValueKind::F32 | ValueKind::F64)
    }

    pub unsafe fn get_local_plain_f32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).get_local::<{ ValueKind::F32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn get_local_plain_f64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).get_local::<{ ValueKind::F64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn get_local_plain_i32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).get_local::<{ ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn get_local_plain_i64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).get_local::<{ ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn set_local(&self, data: Ptr<DataRange>) {
        self.local_op::<{ ValueKind::Void as u8 }>(data, EXPR_LOCAL_SET);
    }

    pub unsafe fn set_local_plain(p0: *mut Self, p1: *mut DataRange) { (*p0).set_local(Ptr::new(p1)) }

    pub unsafe fn tee_local_plain_f32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).tee_local::<{ ValueKind::F32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn tee_local_plain_f64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).tee_local::<{ ValueKind::F64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn tee_local_plain_i32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).tee_local::<{ ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn tee_local_plain_i64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).tee_local::<{ ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    /// Shifts the assigned values of some locals towards the start_local.
    /// Assuming 4 locals with index 0-3 of the same type and start_local with
    /// index 0, this emits e.g.:
    ///   local.set 0 (local.get 1)
    ///   local.set 1 (local.get 2)
    ///   local.set 2 (local.get 3)
    /// If this is executed in a loop, the value in local 3 will eventually end up
    /// in local 0, but only after multiple iterations of the loop.
    #[inline]
    pub unsafe fn shift_locals_to(&self, data: Ptr<DataRange>, start_local: BodyGenVar) {
        let max_shift = (data.get_u8() as i32 % 8 + 2) as u32;
        let start_index = start_local.index;
        let type_ = start_local.type_;
        let locals_count = self.all_locals_count();
        let mut previous_index = start_index;
        let mut index = start_index;
        for _ in 0..max_shift {
            loop {
                index = rt::rem(index.wrapping_add(1) as usize, locals_count) as u32;
                if self.local_type(index).eq(type_) {
                    break;
                }
            }
            // Never emit more than one shift over all same-typed locals.
            // (In many cases we might end up with only one local with the same type.)
            if index == start_index {
                break;
            }
            self.builder.emit_get_local(index);
            self.builder.emit_set_local(previous_index);
            previous_index = index;
        }
    }

    #[inline]
    pub unsafe fn shift_locals(&self, data: Ptr<DataRange>) {
        let local = self.get_random_local(data, WASM_TOP.to_value_type());
        if WASM_VOID.eq(local.type_) || (local.type_.is_non_nullable() && !self.locals_initialized) {
            return;
        }
        self.shift_locals_to(data, local);
    }

    pub unsafe fn shift_locals_plain(p0: *mut Self, p1: *mut DataRange) { (*p0).shift_locals(Ptr::new(p1)) }

    pub unsafe fn i32_const_plain_1(p0: *mut Self, p1: *mut DataRange) { (*p0).i32_const::<1>(Ptr::new(p1)) }

    pub unsafe fn i32_const_plain_2(p0: *mut Self, p1: *mut DataRange) { (*p0).i32_const::<2>(Ptr::new(p1)) }

    pub unsafe fn i32_const_plain_3(p0: *mut Self, p1: *mut DataRange) { (*p0).i32_const::<3>(Ptr::new(p1)) }

    pub unsafe fn i32_const_plain_4(p0: *mut Self, p1: *mut DataRange) { (*p0).i32_const::<4>(Ptr::new(p1)) }

    pub unsafe fn i64_const_plain_1(p0: *mut Self, p1: *mut DataRange) { (*p0).i64_const::<1>(Ptr::new(p1)) }

    pub unsafe fn i64_const_plain_2(p0: *mut Self, p1: *mut DataRange) { (*p0).i64_const::<2>(Ptr::new(p1)) }

    pub unsafe fn i64_const_plain_3(p0: *mut Self, p1: *mut DataRange) { (*p0).i64_const::<3>(Ptr::new(p1)) }

    pub unsafe fn i64_const_plain_4(p0: *mut Self, p1: *mut DataRange) { (*p0).i64_const::<4>(Ptr::new(p1)) }

    pub unsafe fn i64_const_plain_5(p0: *mut Self, p1: *mut DataRange) { (*p0).i64_const::<5>(Ptr::new(p1)) }

    pub unsafe fn i64_const_plain_6(p0: *mut Self, p1: *mut DataRange) { (*p0).i64_const::<6>(Ptr::new(p1)) }

    pub unsafe fn i64_const_plain_7(p0: *mut Self, p1: *mut DataRange) { (*p0).i64_const::<7>(Ptr::new(p1)) }

    pub unsafe fn i64_const_plain_8(p0: *mut Self, p1: *mut DataRange) { (*p0).i64_const::<8>(Ptr::new(p1)) }

    #[inline]
    pub unsafe fn get_random_global(&self, data: Ptr<DataRange>, ensure_mutable: bool) -> BodyGenVar {
        let index: u32 = if ensure_mutable {
            if self.mutable_globals.empty() {
                return BodyGenVar::new();
            }
            *self.mutable_globals.index_mut(rt::rem(data.get_u8() as usize, self.mutable_globals.size())) as u32
        } else {
            if self.globals.empty() {
                return BodyGenVar::new();
            }
            rt::rem(data.get_u8() as usize, self.globals.size()) as u32
        };
        let type_ = *self.globals.index_mut(index as usize);
        BodyGenVar::with_index(index, type_)
    }

    pub unsafe fn get_global_plain_f32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).get_global::<{ ValueKind::F32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn get_global_plain_f64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).get_global::<{ ValueKind::F64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn get_global_plain_i32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).get_global::<{ ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn get_global_plain_i64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).get_global::<{ ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn select_with_type_plain_f32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).select_with_type::<{ ValueKind::F32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn select_with_type_plain_f64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).select_with_type::<{ ValueKind::F64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn select_with_type_plain_i32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).select_with_type::<{ ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn select_with_type_plain_i64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).select_with_type::<{ ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn set_global(&self, data: Ptr<DataRange>) { self.global_op::<{ ValueKind::Void as u8 }>(data); }

    pub unsafe fn set_global_plain(p0: *mut Self, p1: *mut DataRange) { (*p0).set_global(Ptr::new(p1)) }

    #[inline]
    pub unsafe fn throw_or_rethrow(&self, data: Ptr<DataRange>) {
        if !V8_FLAGS.wasm_legacy_eh.to_value() {
            return;
        }
        let rethrow = data.get_bool();
        if rethrow && !self.catch_blocks.empty() {
            let control_depth = self.blocks.size().wrapping_sub(1) as i32;
            let catch_index: i32 = rt::rem(data.get_u8() as i32, self.catch_blocks.size() as i32);
            self.builder.emit_with_u32_v_u32(
                EXPR_RETHROW,
                control_depth.wrapping_sub(*self.catch_blocks.index_mut(catch_index as usize)) as u32,
            );
        } else {
            let tag: i32 = rt::rem(data.get_u8() as i32, self.builder.builder().num_tags());
            let exception_sig = self.builder.builder().get_tag_type(tag);
            self.generate_value_type_vector(exception_sig.parameters(), data);
            self.builder.emit_with_u32_v_u32(EXPR_THROW, tag as u32);
        }
    }

    pub unsafe fn throw_or_rethrow_plain(p0: *mut Self, p1: *mut DataRange) { (*p0).throw_or_rethrow(Ptr::new(p1)) }

    pub unsafe fn sequence_plain_f32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).sequence::<{ ValueKind::F32 as u8 }, { ValueKind::Void as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn sequence_plain_f64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).sequence::<{ ValueKind::F64 as u8 }, { ValueKind::Void as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn sequence_plain_i32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).sequence::<{ ValueKind::I32 as u8 }, { ValueKind::Void as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn sequence_plain_i64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).sequence::<{ ValueKind::I64 as u8 }, { ValueKind::Void as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn sequence_plain_void_f32_void(p0: *mut Self, p1: *mut DataRange) {
        (*p0).sequence_2::<{ ValueKind::F32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn sequence_plain_void_f32_data_range(p0: *mut Self, p1: *mut DataRange) {
        (*p0).sequence::<{ ValueKind::Void as u8 }, { ValueKind::F32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn sequence_plain_void_f64_void(p0: *mut Self, p1: *mut DataRange) {
        (*p0).sequence_2::<{ ValueKind::F64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn sequence_plain_void_f64_data_range(p0: *mut Self, p1: *mut DataRange) {
        (*p0).sequence::<{ ValueKind::Void as u8 }, { ValueKind::F64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn sequence_plain_void_i32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).sequence_2::<{ ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn sequence_plain_2(p0: *mut Self, p1: *mut DataRange) {
        (*p0).sequence::<{ ValueKind::Void as u8 }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn sequence_plain_void_i64_void(p0: *mut Self, p1: *mut DataRange) {
        (*p0).sequence_2::<{ ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn sequence_plain_void_i64_data_range(p0: *mut Self, p1: *mut DataRange) {
        (*p0).sequence::<{ ValueKind::Void as u8 }, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn sequence_void_void(&self, data: Ptr<DataRange>) { self.generate_void_void_void(data); }

    pub unsafe fn sequence_plain_void_void_void(p0: *mut Self, p1: *mut DataRange) {
        (*p0).sequence_void_void(Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn sequence_void_data_range(&self, data: Ptr<DataRange>) {
        self.generate_3::<{ ValueKind::Void as u8 }>(data);
    }

    pub unsafe fn sequence_plain_void_void_data_range(p0: *mut Self, p1: *mut DataRange) {
        (*p0).sequence_void_data_range(Ptr::new(p1))
    }

    pub unsafe fn sequence_plain_void_void(p0: *mut Self, p1: *mut DataRange) {
        (*p0).sequence::<{ ValueKind::Void as u8 }, { ValueKind::Void as u8 }>(Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn memory_size(&self, data: Ptr<DataRange>) {
        let memory_index = rt::rem(data.get_u8() as i32, self.builder.builder().num_memories()) as u8;
        self.builder.emit_with_u8(EXPR_MEMORY_SIZE, memory_index);
        // The `memory_size` returns an I32. However, `EXPR_MEMORY_SIZE` for memory64
        // returns an I64, so we should convert it.
        if self.builder.builder().is_memory64(memory_index as u32) {
            self.builder.emit(EXPR_I32_CONVERT_I64);
        }
    }

    pub unsafe fn memory_size_plain(p0: *mut Self, p1: *mut DataRange) { (*p0).memory_size(Ptr::new(p1)) }

    #[inline]
    pub unsafe fn grow_memory(&self, data: Ptr<DataRange>) {
        let memory_index = rt::rem(data.get_u8() as i32, self.builder.builder().num_memories()) as u8;
        // Generate the index and the arguments, if any.
        if self.builder.builder().is_memory64(memory_index as u32) {
            self.generate::<{ ValueKind::I64 as u8 }>(data);
        } else {
            self.generate::<{ ValueKind::I32 as u8 }>(data);
        }
        self.builder.emit_with_u8(EXPR_MEMORY_GROW, memory_index);
        // The `grow_memory` returns an I32. However, `EXPR_MEMORY_GROW` for memory64
        // returns an I64, so we should convert it.
        if self.builder.builder().is_memory64(memory_index as u32) {
            self.builder.emit(EXPR_I32_CONVERT_I64);
        }
    }

    pub unsafe fn grow_memory_plain(p0: *mut Self, p1: *mut DataRange) { (*p0).grow_memory(Ptr::new(p1)) }

    #[inline]
    pub unsafe fn ref_null(&self, type_: HeapType, data: Ptr<DataRange>) {
        self.builder.emit(EXPR_REF_NULL);
        self.builder.emit_heap_type(type_);
    }

    #[inline]
    pub unsafe fn get_local_ref(&self, type_: HeapType, data: Ptr<DataRange>, nullable: Nullability) -> bool {
        let local = self.get_random_local(data, ValueType::ref_maybe_null(type_, nullable));
        if local.is_valid() && (local.type_.is_nullable() || self.locals_initialized) {
            // With a small chance don't only get the local but first "shift" local
            // values around. This creates more interesting patterns for the typed
            // optimizations.
            if data.get_u8() as i32 % 8 == 1 {
                self.shift_locals_to(data, local);
            }
            self.builder.emit_with_u32_v_u32(EXPR_LOCAL_GET, local.index);
            return true;
        }
        false
    }

    pub unsafe fn get_local_ref_plain(p0: *mut Self, p1: u32, p2: *mut DataRange, p3: u8) -> bool {
        (*p0).get_local_ref(rt::same_bytes(p1), Ptr::new(p2), Nullability::from_raw(p3))
    }

    #[inline]
    pub unsafe fn new_object(&self, type_: HeapType, data: Ptr<DataRange>, nullable: Nullability) -> bool {
        rt::dcheck!(type_.base.has_index());
        let index = type_.ref_index();
        let new_default = data.get_bool();
        let mbuilder = self.builder.builder();
        if mbuilder.is_struct_type_module_type_index(index) {
            let struct_gen = mbuilder.get_struct_type_module_type_index(index);
            let field_count = struct_gen.field_count() as i32;
            let can_be_defaultable =
                all_of(struct_gen.fields().begin_2(), struct_gen.fields().end_2(), |type_: ValueType| {
                    type_.is_defaultable()
                });
            let has_descriptor = mbuilder.has_descriptor(index);
            let opcode: WasmOpcode;
            if new_default && can_be_defaultable {
                opcode = if has_descriptor { EXPR_STRUCT_NEW_DEFAULT_DESC } else { EXPR_STRUCT_NEW_DEFAULT };
            } else {
                opcode = if has_descriptor { EXPR_STRUCT_NEW_DESC } else { EXPR_STRUCT_NEW };
                for i in 0..field_count {
                    self.generate_value_type(struct_gen.field(i as u32).unpacked(), data);
                }
            }
            if has_descriptor {
                let descriptor = mbuilder.get_descriptor(index);
                self.generate_ref_heap_type(
                    HeapType::index(descriptor, SharedFlag::new(false), RefTypeKind::Struct, Exactness::AnySubtype)
                        .as_exact(Exactness::Exact),
                    data,
                    Nullability::NonNullable,
                );
            }
            self.builder.emit_with_prefix(opcode);
            self.builder.emit_u32_v(index);
        } else if mbuilder.is_array_type_module_type_index(index) {
            let element_type = mbuilder.get_array_type_module_type_index(index).element_type();
            let can_be_defaultable = element_type.is_defaultable();
            let mut array_new_op: [WasmOpcode; 5] = [
                EXPR_ARRAY_NEW,
                EXPR_ARRAY_NEW_FIXED,
                EXPR_ARRAY_NEW_DATA,
                EXPR_ARRAY_NEW_ELEM,
                /* default op has to be at the end of the list. */ EXPR_ARRAY_NEW_DEFAULT,
            ];
            let mut op_size: usize = arraysize!(array_new_op);
            if !can_be_defaultable {
                op_size = op_size.wrapping_sub(1);
            }
            let on = *array_new_op.p().cast::<WasmOpcode>().add(rt::rem(data.get_u8() as usize, op_size));
            match on {
                EXPR_ARRAY_NEW_ELEM | EXPR_ARRAY_NEW_DATA | EXPR_ARRAY_NEW => 'switch: {
                    if matches!(on, EXPR_ARRAY_NEW_ELEM | EXPR_ARRAY_NEW_DATA) {
                        // This is more restrictive than it has to be.
                        // TODO(14034): Also support nonnullable and non-index reference
                        // types.
                        if element_type.has_index() && element_type.is_nullable() {
                            // Add a new element segment with the corresponding type.
                            let element_segment = generate_ref_type_element_segment(data, mbuilder, element_type);
                            // Generate offset, length.
                            // TODO(14034): Change the distribution here to make it more likely
                            // that the numbers are in range.
                            self.generate_value_type_base(initializer_list::of(&[WASM_I32.base, WASM_I32.base]), data);
                            // Generate array.new_elem instruction.
                            self.builder.emit_with_prefix(EXPR_ARRAY_NEW_ELEM);
                            self.builder.emit_u32_v(index);
                            self.builder.emit_u32_v_u32(element_segment);
                            break 'switch;
                        } else if !element_type.is_ref() {
                            // Lazily create a data segment if the module doesn't have one yet.
                            if mbuilder.num_data_segments() == 0 {
                                generate_passive_data_segment(data, mbuilder);
                            }
                            let data_index: i32 = rt::rem(data.get_u8() as i32, mbuilder.num_data_segments());
                            // Generate offset, length.
                            self.generate_value_type_base(initializer_list::of(&[WASM_I32.base, WASM_I32.base]), data);
                            self.builder.emit_with_prefix(EXPR_ARRAY_NEW_DATA);
                            self.builder.emit_u32_v(index);
                            self.builder.emit_u32_v_u32(data_index as u32);
                            break 'switch;
                        }
                    }
                    self.generate_value_type(element_type.unpacked(), data);
                    self.generate_value_type(WASM_I32.to_value_type(), data);
                    self.builder.emit_i32_const(MAX_ARRAY_SIZE);
                    self.builder.emit(EXPR_I32_REM_S);
                    self.builder.emit_with_prefix(EXPR_ARRAY_NEW);
                    self.builder.emit_u32_v(index);
                }
                EXPR_ARRAY_NEW_FIXED => {
                    let element_count = (data.get_u8() as usize).min(data.size());
                    for _ in 0..element_count {
                        self.generate_value_type(element_type.unpacked(), data);
                    }
                    self.builder.emit_with_prefix(EXPR_ARRAY_NEW_FIXED);
                    self.builder.emit_u32_v(index);
                    self.builder.emit_u32_v_u32(element_count as u32);
                }
                EXPR_ARRAY_NEW_DEFAULT => {
                    self.generate_value_type(WASM_I32.to_value_type(), data);
                    self.builder.emit_i32_const(MAX_ARRAY_SIZE);
                    self.builder.emit(EXPR_I32_REM_S);
                    self.builder.emit_with_prefix(EXPR_ARRAY_NEW_DEFAULT);
                    self.builder.emit_u32_v(index);
                }
                _ => {
                    fatal!(c"Unimplemented opcode");
                }
            }
        } else {
            check!(mbuilder.is_signature_module_type_index(index), c"mbuilder->IsSignature(index)");
            // Map the type index to a function index.
            // TODO(14034): Consider choosing a random function from among those
            // matching the signature (including function subtyping?).
            let mut declared_func_index =
                index.index.wrapping_sub(self.arrays.size().wrapping_add(self.structs.size()) as u32);
            let num_functions = mbuilder.num_declared_functions() as usize;
            let sig = mbuilder.get_signature_module_type_index(index);
            for _ in 0..num_functions {
                if sig == mbuilder.get_function(declared_func_index).signature() {
                    let absolute_func_index = (self.num_imported_functions() as u32).wrapping_add(declared_func_index);
                    self.builder.emit_with_u32_v_u32(EXPR_REF_FUNC, absolute_func_index);
                    return true;
                }
                declared_func_index = (declared_func_index.wrapping_add(1) as usize % num_functions) as u32;
            }
            // We did not find a function matching the requested signature.
            self.builder.emit_with_i32_v(EXPR_REF_NULL, index.index as i32);
            if matches!(nullable, Nullability::NonNullable) {
                self.builder.emit(EXPR_REF_AS_NON_NULL);
            }
        }
        true
    }

    pub unsafe fn new_object_plain(p0: *mut Self, p1: u32, p2: *mut DataRange, p3: u8) -> bool {
        (*p0).new_object(rt::same_bytes(p1), Ptr::new(p2), Nullability::from_raw(p3))
    }

    #[inline]
    pub unsafe fn table_op(
        &self,
        index: u32,
        types: Ptr<vector<ValueType, allocator<ValueType>>>,
        data: Ptr<DataRange>,
        opcode: WasmOpcode,
    ) {
        rt::dcheck!(
            opcode == EXPR_TABLE_SET
                || opcode == EXPR_TABLE_SIZE
                || opcode == EXPR_TABLE_GROW
                || opcode == EXPR_TABLE_FILL
        );
        let mut i: usize = 0;
        while i < types.size() {
            // When passing the reftype by default WASM_FUNC_REF is used.
            // Then the type is changed according to its table type.
            if WASM_FUNC_REF.eq(*types.index_mut(i)) {
                *types.index_mut(i).m() = self.builder.builder().get_table_type(index);
            }
            i += 1;
        }
        self.generate_value_type_vector(vector_of(types).to_vector(), data);
        if opcode == EXPR_TABLE_SET {
            self.builder.emit(opcode);
        } else {
            self.builder.emit_with_prefix(opcode);
        }
        self.builder.emit_u32_v_u32(index);
        // The `table_size` and `table_grow` should return an I32. However, the Wasm
        // instruction for table64 returns an I64, so it should be converted.
        if (opcode == EXPR_TABLE_SIZE || opcode == EXPR_TABLE_GROW) && self.builder.builder().is_table64(index) {
            self.builder.emit(EXPR_I32_CONVERT_I64);
        }
    }

    #[inline]
    pub unsafe fn table_address_type(&self, table_index: i32) -> ValueType {
        (if self.builder.builder().is_table64(table_index as u32) { WASM_I64 } else { WASM_I32 }).to_value_type()
    }

    #[inline]
    pub unsafe fn select_random_table(&self, data: Ptr<DataRange>) -> pair<i32, ValueType> {
        let num_tables = self.builder.builder().num_tables();
        rt::dcheck!(num_tables > 0);
        let index: i32 = rt::rem(data.get_u8() as i32, num_tables);
        let address_type = self.table_address_type(index);
        pair::with_u1(index, address_type)
    }

    #[inline]
    pub unsafe fn table_get(&self, type_: HeapType, data: Ptr<DataRange>, nullable: Nullability) -> bool {
        let needed_type = ValueType::ref_maybe_null(type_, nullable);
        let table_count = self.builder.builder().num_tables();
        rt::dcheck!(table_count > 0);
        let table = ZoneVector::<u32>::new(self.builder.builder().zone());
        for i in 0..table_count {
            if self.builder.builder().get_table_type(i as u32).eq(needed_type) {
                table.push_back(Ptr::to(&mut (i as u32)));
            }
        }
        if table.empty() {
            return false;
        }
        let table_index = *table.index_mut(rt::rem(data.get_u8() as i32, table.size() as i32) as usize) as i32;
        let address_type = self.table_address_type(table_index);
        self.generate_value_type(address_type, data);
        self.builder.emit(EXPR_TABLE_GET);
        self.builder.emit_u32_v_u32(table_index as u32);
        true
    }

    pub unsafe fn table_get_plain(p0: *mut Self, p1: u32, p2: *mut DataRange, p3: u8) -> bool {
        (*p0).table_get(rt::same_bytes(p1), Ptr::new(p2), Nullability::from_raw(p3))
    }

    #[inline]
    pub unsafe fn table_set(&self, data: Ptr<DataRange>) {
        let pair { first: table_index, second: address_type } = self.select_random_table(data);
        self.table_op(
            table_index as u32,
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                    address_type,
                    WASM_FUNC_REF.to_value_type(),
                ])))
                .0,
            ),
            data,
            EXPR_TABLE_SET,
        );
    }

    pub unsafe fn table_set_plain(p0: *mut Self, p1: *mut DataRange) { (*p0).table_set(Ptr::new(p1)) }

    #[inline]
    pub unsafe fn table_size(&self, data: Ptr<DataRange>) {
        let table_index = self.select_random_table(data).first;
        self.table_op(
            table_index as u32,
            Ptr::to(&mut rt::scoped(vector::<ValueType, allocator<ValueType>>::new()).0),
            data,
            EXPR_TABLE_SIZE,
        );
    }

    pub unsafe fn table_size_plain(p0: *mut Self, p1: *mut DataRange) { (*p0).table_size(Ptr::new(p1)) }

    #[inline]
    pub unsafe fn table_grow(&self, data: Ptr<DataRange>) {
        let pair { first: table_index, second: address_type } = self.select_random_table(data);
        self.table_op(
            table_index as u32,
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                    WASM_FUNC_REF.to_value_type(),
                    address_type,
                ])))
                .0,
            ),
            data,
            EXPR_TABLE_GROW,
        );
    }

    pub unsafe fn table_grow_plain(p0: *mut Self, p1: *mut DataRange) { (*p0).table_grow(Ptr::new(p1)) }

    #[inline]
    pub unsafe fn table_fill(&self, data: Ptr<DataRange>) {
        let pair { first: table_index, second: address_type } = self.select_random_table(data);
        self.table_op(
            table_index as u32,
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                    address_type,
                    WASM_FUNC_REF.to_value_type(),
                    address_type,
                ])))
                .0,
            ),
            data,
            EXPR_TABLE_FILL,
        );
    }

    pub unsafe fn table_fill_plain(p0: *mut Self, p1: *mut DataRange) { (*p0).table_fill(Ptr::new(p1)) }

    #[inline]
    pub unsafe fn table_copy(&self, data: Ptr<DataRange>) {
        let needed_type =
            (if data.get_bool() { WASM_FUNC_REF_STATIC.p() } else { WASM_EXTERN_REF_STATIC.p() }).to_value_type();
        let table_count = self.builder.builder().num_tables();
        let table = ZoneVector::<u32>::new(self.builder.builder().zone());
        for i in 0..table_count {
            if self.builder.builder().get_table_type(i as u32).eq(needed_type) {
                table.push_back(Ptr::to(&mut (i as u32)));
            }
        }
        if table.empty() {
            return;
        }
        let first_index: i32 = rt::rem(data.get_u8() as i32, table.size() as i32);
        let second_index: i32 = rt::rem(data.get_u8() as i32, table.size() as i32);
        let first_addrtype = self.table_address_type(*table.index_mut(first_index as usize) as i32);
        let second_addrtype = self.table_address_type(*table.index_mut(second_index as usize) as i32);
        let result_addrtype: ValueType =
            if WASM_I32.eq(first_addrtype) { WASM_I32.to_value_type() } else { second_addrtype };
        self.generate_value_type(first_addrtype, data);
        self.generate_value_type(second_addrtype, data);
        self.generate_value_type(result_addrtype, data);
        self.builder.emit_with_prefix(EXPR_TABLE_COPY);
        self.builder.emit_u32_v_u32(*table.index_mut(first_index as usize));
        self.builder.emit_u32_v_u32(*table.index_mut(second_index as usize));
    }

    pub unsafe fn table_copy_plain(p0: *mut Self, p1: *mut DataRange) { (*p0).table_copy(Ptr::new(p1)) }

    #[inline]
    pub unsafe fn find_suitable_array(
        &self,
        value_type: ValueType,
        allow_packed: bool,
        data: Ptr<DataRange>,
    ) -> optional_3<ModuleTypeIndex> {
        let builder = self.builder.builder();
        let array_indices = ZoneVector::<ModuleTypeIndex>::new(builder.zone());
        for i in rt::values(self.arrays.begin().__i, self.arrays.end().__i) {
            rt::dcheck!(builder.is_array_type_module_type_index(i));
            let result_type: ValueType = if allow_packed {
                builder.get_array_type_module_type_index(i).element_type().unpacked()
            } else {
                builder.get_array_type_module_type_index(i).element_type()
            };
            if result_type.eq(value_type) {
                array_indices.push_back_copy(i.p());
            }
        }
        if array_indices.empty() {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        let index: i32 = rt::rem(data.get_u8() as i32, array_indices.size() as i32);
        optional_3::from_value_2(*array_indices.index_mut(index as usize))
    }

    #[inline]
    pub unsafe fn array_get_helper(&self, value_type: ValueType, data: Ptr<DataRange>) -> bool {
        let builder = self.builder.builder();
        let matching_array = self.find_suitable_array(value_type, true, data);
        if !matching_array.to_bool() {
            return false;
        }
        let array_index = *matching_array.deref_mut_2();
        self.generate_ref_heap_type(
            HeapType::index(array_index, SharedFlag::new(false), RefTypeKind::Array, Exactness::AnySubtype),
            data,
            Nullability::Nullable,
        );
        self.generate_value_type(WASM_I32.to_value_type(), data);
        if builder.get_array_type_module_type_index(array_index).element_type().is_packed() {
            self.builder.emit_with_prefix(if data.get_bool() { EXPR_ARRAY_GET_S } else { EXPR_ARRAY_GET_U });
        } else {
            self.builder.emit_with_prefix(EXPR_ARRAY_GET);
        }
        self.builder.emit_u32_v(array_index);
        true
    }

    pub unsafe fn array_get_plain_f32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).array_get::<{ ValueKind::F32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn array_get_plain_f64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).array_get::<{ ValueKind::F64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn array_get_plain_i32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).array_get::<{ ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn array_get_plain_i64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).array_get::<{ ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn array_get_ref(&self, type_: HeapType, data: Ptr<DataRange>, nullable: Nullability) -> bool {
        let needed_type = ValueType::ref_maybe_null(type_, nullable);
        self.array_get_helper(needed_type, data)
    }

    pub unsafe fn array_get_ref_plain(p0: *mut Self, p1: u32, p2: *mut DataRange, p3: u8) -> bool {
        (*p0).array_get_ref(rt::same_bytes(p1), Ptr::new(p2), Nullability::from_raw(p3))
    }

    #[inline]
    pub unsafe fn array_atomic_get_helper(&self, value_type: ValueType, data: Ptr<DataRange>) -> bool {
        if !V8_FLAGS.wasm_shared.to_value() {
            return false;
        }
        let builder = self.builder.builder();
        let matching_array = self.find_suitable_array(value_type, true, data);
        if !matching_array.to_bool() {
            return false;
        }
        let array_index = *matching_array.deref_mut_2();
        self.generate_ref_heap_type(
            HeapType::index(array_index, SharedFlag::new(false), RefTypeKind::Array, Exactness::AnySubtype),
            data,
            Nullability::Nullable,
        );
        self.generate_value_type(WASM_I32.to_value_type(), data);
        if builder.get_array_type_module_type_index(array_index).element_type().is_packed() {
            self.builder.emit_with_prefix(if data.get_bool() {
                EXPR_ARRAY_ATOMIC_GET_S
            } else {
                EXPR_ARRAY_ATOMIC_GET_U
            });
        } else {
            self.builder.emit_with_prefix(EXPR_ARRAY_ATOMIC_GET);
        }
        self.builder
            .emit_byte(if data.get_bool() { MemoryOrdering::AtomicSeqCst } else { MemoryOrdering::AtomicAcqRel } as u8);
        self.builder.emit_u32_v(array_index);
        true
    }

    #[inline]
    pub unsafe fn array_atomic_get_ref(&self, type_: HeapType, data: Ptr<DataRange>, nullable: Nullability) -> bool {
        if !self.top_type(type_).eq(WASM_ANY_REF.to_heap_type()) {
            // array.atomic.get is only valid on subtypes of anyref.
            return false;
        }
        let needed_type = ValueType::ref_maybe_null(type_, nullable);
        self.array_atomic_get_helper(needed_type, data)
    }

    pub unsafe fn array_atomic_get_ref_plain(p0: *mut Self, p1: u32, p2: *mut DataRange, p3: u8) -> bool {
        (*p0).array_atomic_get_ref(rt::same_bytes(p1), Ptr::new(p2), Nullability::from_raw(p3))
    }

    #[inline]
    pub unsafe fn array_atomic_rmw_helper(
        &self,
        opcode: WasmOpcode,
        value_type: ValueType,
        data: Ptr<DataRange>,
    ) -> bool {
        if !V8_FLAGS.wasm_shared.to_value() {
            return false;
        }
        let matching_array = self.find_suitable_array(value_type, false, data);
        if !matching_array.to_bool() {
            return false;
        }
        let array_index = *matching_array.deref_mut_2();
        self.generate_ref_heap_type(
            HeapType::index(array_index, SharedFlag::new(false), RefTypeKind::Array, Exactness::AnySubtype),
            data,
            Nullability::Nullable,
        );
        self.generate_value_type(WASM_I32.to_value_type(), data);
        self.generate_value_type(value_type, data);
        if opcode == EXPR_ARRAY_ATOMIC_COMPARE_EXCHANGE {
            self.generate_value_type(value_type, data);
        }
        self.builder.emit_with_prefix(opcode);
        self.builder
            .emit_byte(if data.get_bool() { MemoryOrdering::AtomicSeqCst } else { MemoryOrdering::AtomicAcqRel } as u8);
        self.builder.emit_u32_v(array_index);
        true
    }

    pub unsafe fn array_atomic_rmw_op_plain_expr_array_atomic_add_i32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).array_atomic_rmw_op::<{ EXPR_ARRAY_ATOMIC_ADD }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn array_atomic_rmw_op_plain_expr_array_atomic_add_i64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).array_atomic_rmw_op::<{ EXPR_ARRAY_ATOMIC_ADD }, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn array_atomic_rmw_op_plain_expr_array_atomic_and_i32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).array_atomic_rmw_op::<{ EXPR_ARRAY_ATOMIC_AND }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn array_atomic_rmw_op_plain_expr_array_atomic_and_i64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).array_atomic_rmw_op::<{ EXPR_ARRAY_ATOMIC_AND }, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn array_atomic_rmw_op_plain_expr_array_atomic_compare_exchange_i32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).array_atomic_rmw_op::<{ EXPR_ARRAY_ATOMIC_COMPARE_EXCHANGE }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn array_atomic_rmw_op_plain_expr_array_atomic_compare_exchange_i64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).array_atomic_rmw_op::<{ EXPR_ARRAY_ATOMIC_COMPARE_EXCHANGE }, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn array_atomic_rmw_op_plain_expr_array_atomic_exchange_i32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).array_atomic_rmw_op::<{ EXPR_ARRAY_ATOMIC_EXCHANGE }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn array_atomic_rmw_op_plain_expr_array_atomic_exchange_i64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).array_atomic_rmw_op::<{ EXPR_ARRAY_ATOMIC_EXCHANGE }, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn array_atomic_rmw_op_plain_expr_array_atomic_or_i32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).array_atomic_rmw_op::<{ EXPR_ARRAY_ATOMIC_OR }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn array_atomic_rmw_op_plain_expr_array_atomic_or_i64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).array_atomic_rmw_op::<{ EXPR_ARRAY_ATOMIC_OR }, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn array_atomic_rmw_op_plain_expr_array_atomic_sub_i32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).array_atomic_rmw_op::<{ EXPR_ARRAY_ATOMIC_SUB }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn array_atomic_rmw_op_plain_expr_array_atomic_sub_i64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).array_atomic_rmw_op::<{ EXPR_ARRAY_ATOMIC_SUB }, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn array_atomic_rmw_op_plain_expr_array_atomic_xor_i32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).array_atomic_rmw_op::<{ EXPR_ARRAY_ATOMIC_XOR }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn array_atomic_rmw_op_plain_expr_array_atomic_xor_i64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).array_atomic_rmw_op::<{ EXPR_ARRAY_ATOMIC_XOR }, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn array_atomic_rmw_xchg_ref(
        &self,
        type_: HeapType,
        data: Ptr<DataRange>,
        nullable: Nullability,
    ) -> bool {
        if !self.top_type(type_).eq(WASM_ANY_REF.to_heap_type()) {
            // array.atomic.rmw.xchg is only valid on subtypes of anyref.
            return false;
        }
        let needed_type = ValueType::ref_maybe_null(type_, nullable);
        self.array_atomic_rmw_helper(EXPR_ARRAY_ATOMIC_EXCHANGE, needed_type, data)
    }

    pub unsafe fn array_atomic_rmw_xchg_ref_plain(p0: *mut Self, p1: u32, p2: *mut DataRange, p3: u8) -> bool {
        (*p0).array_atomic_rmw_xchg_ref(rt::same_bytes(p1), Ptr::new(p2), Nullability::from_raw(p3))
    }

    #[inline]
    pub unsafe fn array_atomic_rmw_cmpxchg_ref(
        &self,
        type_: HeapType,
        data: Ptr<DataRange>,
        nullable: Nullability,
    ) -> bool {
        if !self.top_type(type_).eq(WASM_EQ_REF.to_heap_type()) {
            // array.atomic.rmw.cmpxchg is only valid on subtypes of eqref.
            return false;
        }
        let needed_type = ValueType::ref_maybe_null(type_, nullable);
        self.array_atomic_rmw_helper(EXPR_ARRAY_ATOMIC_COMPARE_EXCHANGE, needed_type, data)
    }

    pub unsafe fn array_atomic_rmw_cmpxchg_ref_plain(p0: *mut Self, p1: u32, p2: *mut DataRange, p3: u8) -> bool {
        (*p0).array_atomic_rmw_cmpxchg_ref(rt::same_bytes(p1), Ptr::new(p2), Nullability::from_raw(p3))
    }

    #[inline]
    pub unsafe fn i31_get(&self, data: Ptr<DataRange>) {
        self.generate_ref_heap_type(WASM_I31_REF.to_heap_type(), data, Nullability::Nullable);
        if data.get_bool() {
            self.builder.emit_with_prefix(EXPR_I31_GET_S);
        } else {
            self.builder.emit_with_prefix(EXPR_I31_GET_U);
        }
    }

    pub unsafe fn i31_get_plain(p0: *mut Self, p1: *mut DataRange) { (*p0).i31_get(Ptr::new(p1)) }

    #[inline]
    pub unsafe fn array_len(&self, data: Ptr<DataRange>) {
        // DCHECK_NE(0, arrays.size());  // We always emit at least one array type.
        self.generate_ref_heap_type(WASM_ARRAY_REF.to_heap_type(), data, Nullability::Nullable);
        self.builder.emit_with_prefix(EXPR_ARRAY_LEN);
    }

    pub unsafe fn array_len_plain(p0: *mut Self, p1: *mut DataRange) { (*p0).array_len(Ptr::new(p1)) }

    #[inline]
    pub unsafe fn array_copy(&self, data: Ptr<DataRange>) {
        // DCHECK_NE(0, arrays.size());  // We always emit at least one array type.
        // TODO(14034): The source element type only has to be a subtype of the
        // destination element type. Currently this only generates copy from same
        // typed arrays.
        let array_index = *self.arrays.index(rt::rem(data.get_u8() as usize, self.arrays.size()));
        rt::dcheck!(self.builder.builder().is_array_type_module_type_index(array_index));
        self.generate_ref_heap_type(
            HeapType::index(array_index, SharedFlag::new(false), RefTypeKind::Array, Exactness::AnySubtype),
            data,
            Nullability::Nullable,
        ); // destination
        self.generate_value_type(WASM_I32.to_value_type(), data); // destination index
        self.generate_ref_heap_type(
            HeapType::index(array_index, SharedFlag::new(false), RefTypeKind::Array, Exactness::AnySubtype),
            data,
            Nullability::Nullable,
        ); // source
        self.generate_value_type(WASM_I32.to_value_type(), data); // source index
        self.generate_value_type(WASM_I32.to_value_type(), data); // length
        self.builder.emit_with_prefix(EXPR_ARRAY_COPY);
        self.builder.emit_u32_v(array_index); // destination array type index
        self.builder.emit_u32_v(array_index); // source array type index
    }

    pub unsafe fn array_copy_plain(p0: *mut Self, p1: *mut DataRange) { (*p0).array_copy(Ptr::new(p1)) }

    #[inline]
    pub unsafe fn array_fill(&self, data: Ptr<DataRange>) {
        // DCHECK_NE(0, arrays.size());  // We always emit at least one array type.
        let array_index = *self.arrays.index(rt::rem(data.get_u8() as usize, self.arrays.size()));
        rt::dcheck!(self.builder.builder().is_array_type_module_type_index(array_index));
        let element_type =
            self.builder.builder().get_array_type_module_type_index(array_index).element_type().unpacked();
        self.generate_ref_heap_type(
            HeapType::index(array_index, SharedFlag::new(false), RefTypeKind::Array, Exactness::AnySubtype),
            data,
            Nullability::Nullable,
        ); // array
        self.generate_value_type(WASM_I32.to_value_type(), data); // offset
        self.generate_value_type(element_type, data); // value
        self.generate_value_type(WASM_I32.to_value_type(), data); // length
        self.builder.emit_with_prefix(EXPR_ARRAY_FILL);
        self.builder.emit_u32_v(array_index);
    }

    pub unsafe fn array_fill_plain(p0: *mut Self, p1: *mut DataRange) { (*p0).array_fill(Ptr::new(p1)) }

    #[inline]
    pub unsafe fn array_init_data(&self, data: Ptr<DataRange>) {
        // DCHECK_NE(0, arrays.size());  // We always emit at least one array type.
        let array_index = *self.arrays.index(rt::rem(data.get_u8() as usize, self.arrays.size()));
        rt::dcheck!(self.builder.builder().is_array_type_module_type_index(array_index));
        let array_type = self.builder.builder().get_array_type_module_type_index(array_index);
        rt::dcheck!(array_type.base.mutability());
        let element_type = array_type.element_type().unpacked();
        if element_type.is_ref() {
            return;
        }
        if self.builder.builder().num_data_segments() == 0 {
            generate_passive_data_segment(data, self.builder.builder());
        }
        let data_index: i32 = rt::rem(data.get_u8() as i32, self.builder.builder().num_data_segments());
        // Generate array, index, data_offset, length.
        self.generate_value_type_base(
            initializer_list::of(&[
                ValueType::ref_null_module_type_index(array_index, SharedFlag::new(false), RefTypeKind::Array).base,
                WASM_I32.base,
                WASM_I32.base,
                WASM_I32.base,
            ]),
            data,
        );
        self.builder.emit_with_prefix(EXPR_ARRAY_INIT_DATA);
        self.builder.emit_u32_v(array_index);
        self.builder.emit_u32_v_u32(data_index as u32);
    }

    pub unsafe fn array_init_data_plain(p0: *mut Self, p1: *mut DataRange) { (*p0).array_init_data(Ptr::new(p1)) }

    #[inline]
    pub unsafe fn array_init_elem(&self, data: Ptr<DataRange>) {
        // DCHECK_NE(0, arrays.size());  // We always emit at least one array type.
        let array_index = *self.arrays.index(rt::rem(data.get_u8() as usize, self.arrays.size()));
        rt::dcheck!(self.builder.builder().is_array_type_module_type_index(array_index));
        let array_type = self.builder.builder().get_array_type_module_type_index(array_index);
        rt::dcheck!(array_type.base.mutability());
        let element_type = array_type.element_type().unpacked();
        // This is more restrictive than it has to be.
        // TODO(14034): Also support nonnullable and non-index reference
        // types.
        if !element_type.has_index() || element_type.is_non_nullable() {
            return;
        }
        // Add a new element segment with the corresponding type.
        let element_segment = generate_ref_type_element_segment(data, self.builder.builder(), element_type);
        // Generate array, index, elem_offset, length.
        // TODO(14034): Change the distribution here to make it more likely
        // that the numbers are in range.
        self.generate_value_type_base(
            initializer_list::of(&[
                ValueType::ref_null_module_type_index(array_index, SharedFlag::new(false), RefTypeKind::Array).base,
                WASM_I32.base,
                WASM_I32.base,
                WASM_I32.base,
            ]),
            data,
        );
        // Generate array.new_elem instruction.
        self.builder.emit_with_prefix(EXPR_ARRAY_INIT_ELEM);
        self.builder.emit_u32_v(array_index);
        self.builder.emit_u32_v_u32(element_segment);
    }

    pub unsafe fn array_init_elem_plain(p0: *mut Self, p1: *mut DataRange) { (*p0).array_init_elem(Ptr::new(p1)) }

    #[inline]
    pub unsafe fn array_set(&self, data: Ptr<DataRange>) {
        let builder = self.builder.builder();
        let array_indices = ZoneVector::<ModuleTypeIndex>::new(builder.zone());
        for i in rt::values(self.arrays.begin().__i, self.arrays.end().__i) {
            rt::dcheck!(builder.is_array_type_module_type_index(i));
            if builder.get_array_type_module_type_index(i).mutability() {
                array_indices.push_back_copy(i.p());
            }
        }
        if array_indices.empty() {
            return;
        }
        let index: i32 = rt::rem(data.get_u8() as i32, array_indices.size() as i32);
        self.generate_ref_heap_type(
            HeapType::index(
                *array_indices.index_mut(index as usize),
                SharedFlag::new(false),
                RefTypeKind::Array,
                Exactness::AnySubtype,
            ),
            data,
            Nullability::Nullable,
        );
        self.generate_value_type(WASM_I32.to_value_type(), data);
        self.generate_value_type(
            builder
                .get_array_type_module_type_index(*array_indices.index_mut(index as usize))
                .element_type()
                .unpacked(),
            data,
        );
        self.builder.emit_with_prefix(EXPR_ARRAY_SET);
        self.builder.emit_u32_v(*array_indices.index_mut(index as usize));
    }

    pub unsafe fn array_set_plain(p0: *mut Self, p1: *mut DataRange) { (*p0).array_set(Ptr::new(p1)) }

    #[inline]
    pub unsafe fn array_atomic_set(&self, data: Ptr<DataRange>) {
        if !V8_FLAGS.wasm_shared.to_value() {
            return;
        }
        let builder = self.builder.builder();
        let array_indices = ZoneVector::<ModuleTypeIndex>::new(builder.zone());
        for i in rt::values(self.arrays.begin().__i, self.arrays.end().__i) {
            rt::dcheck!(builder.is_array_type_module_type_index(i));
            let type_ = builder.get_array_type_module_type_index(i);
            let element_type = type_.element_type();
            if type_.mutability() {
                match element_type.kind() {
                    ValueKind::I8 | ValueKind::I16 | ValueKind::I32 | ValueKind::I64 => {
                        array_indices.push_back_copy(i.p());
                    }
                    ValueKind::Ref | ValueKind::RefNull => {
                        if self.top_type(element_type.heap_type()).eq(WASM_ANY_REF.to_heap_type()) {
                            array_indices.push_back_copy(i.p());
                        }
                    }
                    _ => {}
                }
            }
        }
        if array_indices.empty() {
            return;
        }
        let index: i32 = rt::rem(data.get_u8() as i32, array_indices.size() as i32);
        self.generate_ref_heap_type(
            HeapType::index(
                *array_indices.index_mut(index as usize),
                SharedFlag::new(false),
                RefTypeKind::Array,
                Exactness::AnySubtype,
            ),
            data,
            Nullability::Nullable,
        );
        self.generate_value_type(WASM_I32.to_value_type(), data);
        self.generate_value_type(
            builder
                .get_array_type_module_type_index(*array_indices.index_mut(index as usize))
                .element_type()
                .unpacked(),
            data,
        );
        self.builder.emit_with_prefix(EXPR_ARRAY_ATOMIC_SET);
        self.builder
            .emit_byte(if data.get_bool() { MemoryOrdering::AtomicSeqCst } else { MemoryOrdering::AtomicAcqRel } as u8);
        self.builder.emit_u32_v(*array_indices.index_mut(index as usize));
    }

    pub unsafe fn array_atomic_set_plain(p0: *mut Self, p1: *mut DataRange) { (*p0).array_atomic_set(Ptr::new(p1)) }

    #[inline]
    pub unsafe fn find_suitable_struct_and_field(
        &self,
        value_type: ValueType,
        require_mutable: bool,
        data: Ptr<DataRange>,
    ) -> optional<pair<ModuleTypeIndex, u32>, OptionalMoveBaseModuleTypeIndex> {
        let builder = self.builder.builder();
        let matching_fields = ZoneVector::<pair<ModuleTypeIndex, u32>>::new(builder.zone());
        for mut i in rt::values(self.structs.begin().__i, self.structs.end().__i) {
            rt::dcheck!(builder.is_struct_type_module_type_index(i));
            let struct_type = builder.get_struct_type_module_type_index(i);
            let field_count = struct_type.field_count() as i32;
            let mut index: i32 = 0;
            while index < field_count {
                'next: {
                    // TODO(14034): This should be a subtype check!
                    if !struct_type.field(index as u32).eq(value_type) {
                        break 'next;
                    }
                    if require_mutable && !struct_type.mutability(index as u32) {
                        break 'next;
                    }
                    matching_fields.emplace_back_3::<Ptr<ModuleTypeIndex>, Ptr<i32>, _, _>(i.p(), index.p());
                }
                index = index.wrapping_add(1);
            }
        }
        if matching_fields.empty() {
            return optional::from_nullopt_t(NULLOPT);
        }
        let mut index: i32 = rt::rem(data.get_u8() as i32, matching_fields.size() as i32);
        optional::from_value_4(*matching_fields.index_mut(index as usize))
    }

    #[inline]
    pub unsafe fn struct_get_helper(&self, value_type: ValueType, data: Ptr<DataRange>) -> bool {
        let builder = self.builder.builder();
        let field = self.find_suitable_struct_and_field(value_type, false, data);
        if !field.to_bool_2() {
            return false;
        }
        let parts = field.deref_mut();
        let struct_index = parts.first.p();
        let field_index = parts.second.p();
        self.generate_ref_heap_type(
            HeapType::index(*struct_index, SharedFlag::new(false), RefTypeKind::Struct, Exactness::AnySubtype),
            data,
            Nullability::Nullable,
        );
        if builder.get_struct_type_module_type_index(*struct_index).field(*field_index).is_packed() {
            self.builder.emit_with_prefix(if data.get_bool() { EXPR_STRUCT_GET_S } else { EXPR_STRUCT_GET_U });
        } else {
            self.builder.emit_with_prefix(EXPR_STRUCT_GET);
        }
        self.builder.emit_u32_v(*struct_index);
        self.builder.emit_u32_v_u32(*field_index);
        true
    }

    pub unsafe fn struct_get_plain_f32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).struct_get::<{ ValueKind::F32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn struct_get_plain_f64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).struct_get::<{ ValueKind::F64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn struct_get_plain_i32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).struct_get::<{ ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn struct_get_plain_i64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).struct_get::<{ ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn struct_get_ref(&self, type_: HeapType, data: Ptr<DataRange>, nullable: Nullability) -> bool {
        let needed_type = ValueType::ref_maybe_null(type_, nullable);
        self.struct_get_helper(needed_type, data)
    }

    pub unsafe fn struct_get_ref_plain(p0: *mut Self, p1: u32, p2: *mut DataRange, p3: u8) -> bool {
        (*p0).struct_get_ref(rt::same_bytes(p1), Ptr::new(p2), Nullability::from_raw(p3))
    }

    #[inline]
    pub unsafe fn struct_atomic_get_helper(&self, value_type: ValueType, data: Ptr<DataRange>) -> bool {
        if !V8_FLAGS.wasm_shared.to_value() {
            return false;
        }
        let builder = self.builder.builder();
        let field = self.find_suitable_struct_and_field(value_type, false, data);
        if !field.to_bool_2() {
            return false;
        }
        let parts = field.deref_mut();
        let struct_index = parts.first.p();
        let field_index = parts.second.p();
        self.generate_ref_heap_type(
            HeapType::index(*struct_index, SharedFlag::new(false), RefTypeKind::Struct, Exactness::AnySubtype),
            data,
            Nullability::Nullable,
        );
        if builder.get_struct_type_module_type_index(*struct_index).field(*field_index).is_packed() {
            self.builder.emit_with_prefix(if data.get_bool() {
                EXPR_STRUCT_ATOMIC_GET_S
            } else {
                EXPR_STRUCT_ATOMIC_GET_U
            });
        } else {
            self.builder.emit_with_prefix(EXPR_STRUCT_ATOMIC_GET);
        }
        self.builder
            .emit_byte(if data.get_bool() { MemoryOrdering::AtomicSeqCst } else { MemoryOrdering::AtomicAcqRel } as u8);
        self.builder.emit_u32_v(*struct_index);
        self.builder.emit_u32_v_u32(*field_index);
        true
    }

    pub unsafe fn struct_atomic_get_plain_i32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).struct_atomic_get::<{ ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn struct_atomic_get_plain_i64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).struct_atomic_get::<{ ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn struct_atomic_get_ref(&self, type_: HeapType, data: Ptr<DataRange>, nullable: Nullability) -> bool {
        if !self.top_type(type_).eq(WASM_ANY_REF.to_heap_type()) {
            // struct.atomic.get is only valid on subtypes of anyref.
            return false;
        }
        let needed_type = ValueType::ref_maybe_null(type_, nullable);
        self.struct_atomic_get_helper(needed_type, data)
    }

    pub unsafe fn struct_atomic_get_ref_plain(p0: *mut Self, p1: u32, p2: *mut DataRange, p3: u8) -> bool {
        (*p0).struct_atomic_get_ref(rt::same_bytes(p1), Ptr::new(p2), Nullability::from_raw(p3))
    }

    #[inline]
    pub unsafe fn struct_atomic_rmw_helper(
        &self,
        opcode: WasmOpcode,
        value_type: ValueType,
        data: Ptr<DataRange>,
    ) -> bool {
        if !V8_FLAGS.wasm_shared.to_value() {
            return false;
        }
        let field = self.find_suitable_struct_and_field(value_type, true, data);
        if !field.to_bool_2() {
            return false;
        }
        let parts = field.deref_mut();
        let struct_index = parts.first.p();
        let field_index = parts.second.p();
        self.generate_ref_heap_type(
            HeapType::index(*struct_index, SharedFlag::new(false), RefTypeKind::Struct, Exactness::AnySubtype),
            data,
            Nullability::Nullable,
        );
        self.generate_value_type(value_type, data);
        if opcode == EXPR_STRUCT_ATOMIC_COMPARE_EXCHANGE {
            self.generate_value_type(value_type, data);
        }
        self.builder.emit_with_prefix(opcode);
        self.builder
            .emit_byte(if data.get_bool() { MemoryOrdering::AtomicSeqCst } else { MemoryOrdering::AtomicAcqRel } as u8);
        self.builder.emit_u32_v(*struct_index);
        self.builder.emit_u32_v_u32(*field_index);
        true
    }

    pub unsafe fn struct_atomic_rmw_op_plain_expr_struct_atomic_add_i32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).struct_atomic_rmw_op::<{ EXPR_STRUCT_ATOMIC_ADD }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn struct_atomic_rmw_op_plain_expr_struct_atomic_add_i64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).struct_atomic_rmw_op::<{ EXPR_STRUCT_ATOMIC_ADD }, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn struct_atomic_rmw_op_plain_expr_struct_atomic_and_i32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).struct_atomic_rmw_op::<{ EXPR_STRUCT_ATOMIC_AND }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn struct_atomic_rmw_op_plain_expr_struct_atomic_and_i64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).struct_atomic_rmw_op::<{ EXPR_STRUCT_ATOMIC_AND }, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn struct_atomic_rmw_op_plain_expr_struct_atomic_compare_exchange_i32(
        p0: *mut Self,
        p1: *mut DataRange,
    ) {
        (*p0).struct_atomic_rmw_op::<{ EXPR_STRUCT_ATOMIC_COMPARE_EXCHANGE }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn struct_atomic_rmw_op_plain_expr_struct_atomic_compare_exchange_i64(
        p0: *mut Self,
        p1: *mut DataRange,
    ) {
        (*p0).struct_atomic_rmw_op::<{ EXPR_STRUCT_ATOMIC_COMPARE_EXCHANGE }, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn struct_atomic_rmw_op_plain_expr_struct_atomic_exchange_i32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).struct_atomic_rmw_op::<{ EXPR_STRUCT_ATOMIC_EXCHANGE }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn struct_atomic_rmw_op_plain_expr_struct_atomic_exchange_i64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).struct_atomic_rmw_op::<{ EXPR_STRUCT_ATOMIC_EXCHANGE }, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn struct_atomic_rmw_op_plain_expr_struct_atomic_or_i32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).struct_atomic_rmw_op::<{ EXPR_STRUCT_ATOMIC_OR }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn struct_atomic_rmw_op_plain_expr_struct_atomic_or_i64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).struct_atomic_rmw_op::<{ EXPR_STRUCT_ATOMIC_OR }, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn struct_atomic_rmw_op_plain_expr_struct_atomic_sub_i32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).struct_atomic_rmw_op::<{ EXPR_STRUCT_ATOMIC_SUB }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn struct_atomic_rmw_op_plain_expr_struct_atomic_sub_i64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).struct_atomic_rmw_op::<{ EXPR_STRUCT_ATOMIC_SUB }, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn struct_atomic_rmw_op_plain_expr_struct_atomic_xor_i32(p0: *mut Self, p1: *mut DataRange) {
        (*p0).struct_atomic_rmw_op::<{ EXPR_STRUCT_ATOMIC_XOR }, { ValueKind::I32 as u8 }>(Ptr::new(p1))
    }

    pub unsafe fn struct_atomic_rmw_op_plain_expr_struct_atomic_xor_i64(p0: *mut Self, p1: *mut DataRange) {
        (*p0).struct_atomic_rmw_op::<{ EXPR_STRUCT_ATOMIC_XOR }, { ValueKind::I64 as u8 }>(Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn struct_atomic_rmw_xchg_ref(
        &self,
        type_: HeapType,
        data: Ptr<DataRange>,
        nullable: Nullability,
    ) -> bool {
        if !self.top_type(type_).eq(WASM_ANY_REF.to_heap_type()) {
            // struct.atomic.rmw.xchg is only valid on subtypes of anyref.
            return false;
        }
        let needed_type = ValueType::ref_maybe_null(type_, nullable);
        self.struct_atomic_rmw_helper(EXPR_STRUCT_ATOMIC_EXCHANGE, needed_type, data)
    }

    pub unsafe fn struct_atomic_rmw_xchg_ref_plain(p0: *mut Self, p1: u32, p2: *mut DataRange, p3: u8) -> bool {
        (*p0).struct_atomic_rmw_xchg_ref(rt::same_bytes(p1), Ptr::new(p2), Nullability::from_raw(p3))
    }

    #[inline]
    pub unsafe fn struct_atomic_rmw_cmpxchg_ref(
        &self,
        type_: HeapType,
        data: Ptr<DataRange>,
        nullable: Nullability,
    ) -> bool {
        if !self.top_type(type_).eq(WASM_EQ_REF.to_heap_type()) {
            // struct.atomic.rmw.cmpxchg is only valid on subtypes of eqref.
            return false;
        }
        let needed_type = ValueType::ref_maybe_null(type_, nullable);
        self.struct_atomic_rmw_helper(EXPR_STRUCT_ATOMIC_COMPARE_EXCHANGE, needed_type, data)
    }

    pub unsafe fn struct_atomic_rmw_cmpxchg_ref_plain(p0: *mut Self, p1: u32, p2: *mut DataRange, p3: u8) -> bool {
        (*p0).struct_atomic_rmw_cmpxchg_ref(rt::same_bytes(p1), Ptr::new(p2), Nullability::from_raw(p3))
    }

    #[inline]
    pub unsafe fn ref_cast(&self, type_: HeapType, data: Ptr<DataRange>, nullable: Nullability) -> bool {
        let input_type = self.top_type(type_);
        self.generate_ref_heap_type(input_type, data, Nullability::Nullable);
        self.builder.emit_with_prefix(if !matches!(nullable, Nullability::NonNullable) {
            EXPR_REF_CAST_NULL
        } else {
            EXPR_REF_CAST
        });
        self.builder.emit_heap_type(type_);
        // It always produces the desired result type.
        true
    }

    pub unsafe fn ref_cast_plain(p0: *mut Self, p1: u32, p2: *mut DataRange, p3: u8) -> bool {
        (*p0).ref_cast(rt::same_bytes(p1), Ptr::new(p2), Nullability::from_raw(p3))
    }

    #[inline]
    pub unsafe fn ref_cast_desc_eq(&self, type_: HeapType, data: Ptr<DataRange>, nullable: Nullability) -> bool {
        if !self.builder.builder().get_type_unsafe(type_.ref_index()).has_descriptor() {
            return false;
        }
        let input_type = self.top_type(type_);
        self.generate_ref_heap_type(input_type, data, Nullability::Nullable);
        let desc_type = HeapType::index(
            self.builder.builder().get_type_unsafe(type_.ref_index()).descriptor,
            SharedFlag::new(false),
            RefTypeKind::Struct,
            Exactness::AnySubtype,
        )
        .as_exact(type_.exactness());
        self.generate_ref_heap_type(desc_type, data, Nullability::NonNullable);
        self.builder.emit_with_prefix(if !matches!(nullable, Nullability::NonNullable) {
            EXPR_REF_CAST_DESC_EQ_NULL
        } else {
            EXPR_REF_CAST_DESC_EQ
        });
        self.builder.emit_heap_type(type_);
        true
    }

    pub unsafe fn ref_cast_desc_eq_plain(p0: *mut Self, p1: u32, p2: *mut DataRange, p3: u8) -> bool {
        (*p0).ref_cast_desc_eq(rt::same_bytes(p1), Ptr::new(p2), Nullability::from_raw(p3))
    }

    #[inline]
    pub unsafe fn ref_get_desc(&self, type_: HeapType, data: Ptr<DataRange>, nullable: Nullability) -> bool {
        let target_def = self.builder.builder().get_type_unsafe(type_.ref_index());
        if !target_def.is_descriptor() {
            return false;
        }
        let source =
            HeapType::index(target_def.describes, SharedFlag::new(false), RefTypeKind::Struct, Exactness::AnySubtype)
                .as_exact(type_.exactness());
        self.generate_ref_heap_type(source, data, Nullability::Nullable);
        self.builder.emit_with_prefix(EXPR_REF_GET_DESC);
        self.builder.emit_u32_v(source.ref_index());
        true
    }

    pub unsafe fn ref_get_desc_plain(p0: *mut Self, p1: u32, p2: *mut DataRange, p3: u8) -> bool {
        (*p0).ref_get_desc(rt::same_bytes(p1), Ptr::new(p2), Nullability::from_raw(p3))
    }

    #[inline]
    pub unsafe fn top_type(&self, type_: HeapType) -> HeapType { to_top_type(ValueType::ref_null(type_)).heap_type() }

    #[inline]
    pub unsafe fn choose_sub_type(&self, type_: HeapType, data: Ptr<DataRange>) -> HeapType {
        if type_.has_index() {
            // Collect all (direct) sub types.
            // TODO(14034): Also collect indirect sub types.
            rt::scoped!(vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>, subtypes = vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::new());
            let type_count = self.builder.builder().num_types() as u32;
            for i in 0..type_count {
                if self.builder.builder().get_super_type(i).eq(type_.ref_index()) {
                    subtypes.push_back_move(ModuleTypeIndex { base: TypeIndex { index: i } });
                }
            }
            if subtypes.empty() {
                // No downcast possible.
                return type_;
            }
            return HeapType::index(
                *subtypes.index_mut(rt::rem(data.get_u8() as usize, subtypes.size())),
                SharedFlag::new(false),
                type_.ref_type_kind(),
                Exactness::AnySubtype,
            );
        }
        match type_.generic_kind() {
            generic_kind::ANY => {
                let mut choice: usize = rt::rem(
                    data.get_u8() as usize,
                    self.arrays.size().wrapping_add(self.structs.size()).wrapping_add(rt::len(GENERIC_TYPES.p())),
                );
                if choice < self.arrays.size() {
                    return HeapType::index(
                        *self.arrays.index(choice),
                        SharedFlag::new(false),
                        RefTypeKind::Array,
                        Exactness::AnySubtype,
                    );
                }
                choice = choice.wrapping_sub(self.arrays.size());
                if choice < self.structs.size() {
                    return HeapType::index(
                        *self.structs.index(choice),
                        SharedFlag::new(false),
                        RefTypeKind::Struct,
                        Exactness::AnySubtype,
                    );
                }
                choice = choice.wrapping_sub(self.structs.size());
                return HeapType::generic(*GENERIC_TYPES.p().cast::<GenericKind>().add(choice), SharedFlag::new(false));
            }
            generic_kind::EQ => {
                let mut choice: usize = rt::rem(
                    data.get_u8() as usize,
                    self.arrays
                        .size()
                        .wrapping_add(self.structs.size())
                        .wrapping_add(rt::len(CHOOSE_SUB_TYPE_GENERIC_TYPES.p())),
                );
                if choice < self.arrays.size() {
                    return HeapType::index(
                        *self.arrays.index(choice),
                        SharedFlag::new(false),
                        RefTypeKind::Array,
                        Exactness::AnySubtype,
                    );
                }
                choice = choice.wrapping_sub(self.arrays.size());
                if choice < self.structs.size() {
                    return HeapType::index(
                        *self.structs.index(choice),
                        SharedFlag::new(false),
                        RefTypeKind::Struct,
                        Exactness::AnySubtype,
                    );
                }
                choice = choice.wrapping_sub(self.structs.size());
                return HeapType::generic(
                    *CHOOSE_SUB_TYPE_GENERIC_TYPES.p().cast::<GenericKind>().add(choice),
                    SharedFlag::new(false),
                );
            }
            generic_kind::STRUCT => {
                let type_count = self.structs.size();
                let mut choice: usize = rt::rem(
                    data.get_u8() as usize,
                    type_count.wrapping_add(rt::len(BODY_GEN_CHOOSE_SUB_TYPE_GENERIC_TYPES.p())),
                );
                return if choice >= type_count {
                    HeapType::generic(
                        *BODY_GEN_CHOOSE_SUB_TYPE_GENERIC_TYPES
                            .p()
                            .cast::<GenericKind>()
                            .add(choice.wrapping_sub(type_count)),
                        SharedFlag::new(false),
                    )
                } else {
                    HeapType::index(
                        *self.structs.index(choice),
                        SharedFlag::new(false),
                        RefTypeKind::Struct,
                        Exactness::AnySubtype,
                    )
                };
            }
            generic_kind::ARRAY => {
                let type_count = self.arrays.size();
                let mut choice: usize = rt::rem(
                    data.get_u8() as usize,
                    type_count.wrapping_add(rt::len(BODY_GEN_CHOOSE_SUB_TYPE_GENERIC_TYPES_2.p())),
                );
                return if choice >= type_count {
                    HeapType::generic(
                        *BODY_GEN_CHOOSE_SUB_TYPE_GENERIC_TYPES_2
                            .p()
                            .cast::<GenericKind>()
                            .add(choice.wrapping_sub(type_count)),
                        SharedFlag::new(false),
                    )
                } else {
                    HeapType::index(
                        *self.arrays.index(choice),
                        SharedFlag::new(false),
                        RefTypeKind::Array,
                        Exactness::AnySubtype,
                    )
                };
            }
            generic_kind::FUNC => {
                let type_count = self.functions.size();
                let mut choice: usize = rt::rem(
                    data.get_u8() as usize,
                    type_count.wrapping_add(rt::len(BODY_GEN_CHOOSE_SUB_TYPE_GENERIC_TYPES_3.p())),
                );
                return if choice >= type_count {
                    HeapType::generic(
                        *BODY_GEN_CHOOSE_SUB_TYPE_GENERIC_TYPES_3
                            .p()
                            .cast::<GenericKind>()
                            .add(choice.wrapping_sub(type_count)),
                        SharedFlag::new(false),
                    )
                } else {
                    HeapType::index(
                        *self.functions.index(choice),
                        SharedFlag::new(false),
                        RefTypeKind::Function,
                        Exactness::AnySubtype,
                    )
                };
            }
            generic_kind::EXTERN => {
                // About 10% of chosen subtypes will be NO_EXTERN.
                return HeapType::generic(
                    if data.get_u8() > 25 { generic_kind::EXTERN } else { generic_kind::NO_EXTERN },
                    SharedFlag::new(false),
                );
            }
            generic_kind::VOID
            | generic_kind::TOP
            | generic_kind::BOTTOM
            | generic_kind::EXTERN_STRING
            | generic_kind::NO_CONT
            | generic_kind::NO_EXN
            | generic_kind::NO_EXTERN
            | generic_kind::NO_FUNC
            | generic_kind::NONE
            | generic_kind::EXN
            | generic_kind::CONT
            | generic_kind::I31
            | generic_kind::STRING
            | generic_kind::STRING_VIEW_WTF8
            | generic_kind::STRING_VIEW_WTF16
            | generic_kind::STRING_VIEW_ITER
            | generic_kind::WAITQUEUE
            | generic_kind::NO_WAITQUEUE => return type_,
            _ => {}
        }
        unreachable!()
    }
}

pub static GENERIC_TYPES: rt::Const<[GenericKind; 6]> = rt::Const::new([
    generic_kind::ANY,
    generic_kind::EQ,
    generic_kind::ARRAY,
    generic_kind::STRUCT,
    generic_kind::I31,
    generic_kind::NONE,
]);

pub static CHOOSE_SUB_TYPE_GENERIC_TYPES: rt::Const<[GenericKind; 5]> = rt::Const::new([
    generic_kind::EQ,
    generic_kind::ARRAY,
    generic_kind::STRUCT,
    generic_kind::I31,
    generic_kind::NONE,
]);

pub static BODY_GEN_CHOOSE_SUB_TYPE_GENERIC_TYPES: rt::Const<[GenericKind; 2]> =
    rt::Const::new([generic_kind::STRUCT, generic_kind::NONE]);

pub static BODY_GEN_CHOOSE_SUB_TYPE_GENERIC_TYPES_2: rt::Const<[GenericKind; 2]> =
    rt::Const::new([generic_kind::ARRAY, generic_kind::NONE]);

pub static BODY_GEN_CHOOSE_SUB_TYPE_GENERIC_TYPES_3: rt::Const<[GenericKind; 2]> =
    rt::Const::new([generic_kind::FUNC, generic_kind::NO_FUNC]);

impl BodyGen {
    #[inline]
    pub unsafe fn br_on_cast(&self, type_: HeapType, data: Ptr<DataRange>, nullable: Nullability) -> bool {
        // DCHECK(!blocks.empty());
        let target_block = rt::rem(data.get_u8() as usize, self.blocks.size()) as u32;
        let block_index = (self.blocks.size() as u32).wrapping_sub(1).wrapping_sub(target_block);
        let break_types = vector_of(self.blocks.index_mut(target_block as usize));
        if break_types.empty() {
            return false;
        }
        let break_type = *break_types.back();
        if !break_type.is_ref() {
            return false;
        }
        self.generate_value_type_vector(
            break_types.sub_vector(0, break_types.size().wrapping_sub(1)).to_vector(),
            data,
        );
        let config = data.get_u8();
        let br_on_success = (config & 1) != 0;
        let use_descriptor = (config & 2) != 0;
        let source_is_nullable = (config & 4) != 0;
        let mut target_is_nullable = (config & 8) != 0;
        rt::object!(SmallVector<ValueType, 32>, fallthrough_types = <SmallVector<ValueType, 32>>::construct_with_init_span_span::<{ INLINE_SIZE_32 }>(span::from_value(break_types), rt::zeroed!(allocator<ValueType>)));
        let mut opcode: WasmOpcode;
        let source_type: HeapType;
        let target_type: HeapType;
        if br_on_success {
            opcode = EXPR_BR_ON_CAST;
            source_type = self.top_type(break_type.heap_type());
            target_type = break_type.heap_type();
            target_is_nullable = source_is_nullable && break_type.is_nullable() && target_is_nullable;
            // Fallthrough: The type has been up-cast to the source type of the
            // br_on_cast instruction! (If the type on the stack was more specific,
            // this loses type information.)
            *fallthrough_types.back_mut().m() = ValueType::ref_maybe_null(
                source_type,
                if source_is_nullable { Nullability::Nullable } else { Nullability::NonNullable },
            );
        } else {
            opcode = EXPR_BR_ON_CAST_FAIL;
            source_type = break_type.heap_type();
            target_is_nullable = source_is_nullable && (!break_type.is_nullable() || target_is_nullable);
            target_type = self.choose_sub_type(source_type, data);
            // Fallthrough: The type has been cast to the target type.
            *fallthrough_types.back_mut().m() = ValueType::ref_maybe_null(
                target_type,
                if target_is_nullable { Nullability::Nullable } else { Nullability::NonNullable },
            );
        }
        self.generate_ref_heap_type(
            source_type,
            data,
            if source_is_nullable { Nullability::Nullable } else { Nullability::NonNullable },
        );
        if use_descriptor && target_type.has_index() {
            let target_type_def = self.builder.builder().get_type_unsafe(target_type.ref_index());
            if target_type_def.has_descriptor() {
                let desc_type = HeapType::index(
                    target_type_def.descriptor,
                    SharedFlag::new(false),
                    RefTypeKind::Struct,
                    Exactness::AnySubtype,
                )
                .as_exact(target_type.exactness());
                self.generate_ref_heap_type(desc_type, data, Nullability::NonNullable);
                if opcode == EXPR_BR_ON_CAST {
                    opcode = EXPR_BR_ON_CAST_DESC_EQ;
                }
                if opcode == EXPR_BR_ON_CAST_FAIL {
                    opcode = EXPR_BR_ON_CAST_DESC_EQ_FAIL;
                }
            }
        }
        self.builder.emit_with_prefix(opcode);
        self.builder.emit_u32_v_u32((source_is_nullable as u32).wrapping_add((target_is_nullable as u32) << 1));
        self.builder.emit_u32_v_u32(block_index);
        self.builder.emit_heap_type(source_type);
        self.builder.emit_heap_type(target_type);
        self.consume_and_generate(
            vector_of::<_, ValueType, SmallVector<ValueType, 32>>(fallthrough_types).to_vector(),
            Vector::new(),
            data,
        );
        // Generate the actually desired ref type.
        self.generate_ref_heap_type(type_, data, nullable);
        true
    }

    pub unsafe fn br_on_cast_plain(p0: *mut Self, p1: u32, p2: *mut DataRange, p3: u8) -> bool {
        (*p0).br_on_cast(rt::same_bytes(p1), Ptr::new(p2), Nullability::from_raw(p3))
    }

    #[inline]
    pub unsafe fn any_convert_extern(&self, type_: HeapType, data: Ptr<DataRange>, nullable: Nullability) -> bool {
        if !type_.eq(WASM_ANY_REF.to_heap_type()) {
            return false;
        }
        self.generate_ref_heap_type(WASM_EXTERN_REF.to_heap_type(), data, Nullability::Nullable);
        self.builder.emit_with_prefix(EXPR_ANY_CONVERT_EXTERN);
        if matches!(nullable, Nullability::NonNullable) {
            self.builder.emit(EXPR_REF_AS_NON_NULL);
        }
        true
    }

    pub unsafe fn any_convert_extern_plain(p0: *mut Self, p1: u32, p2: *mut DataRange, p3: u8) -> bool {
        (*p0).any_convert_extern(rt::same_bytes(p1), Ptr::new(p2), Nullability::from_raw(p3))
    }

    #[inline]
    pub unsafe fn ref_as_non_null(&self, type_: HeapType, data: Ptr<DataRange>, nullable: Nullability) -> bool {
        self.generate_ref_heap_type(type_, data, Nullability::Nullable);
        self.builder.emit(EXPR_REF_AS_NON_NULL);
        true
    }

    pub unsafe fn ref_as_non_null_plain(p0: *mut Self, p1: u32, p2: *mut DataRange, p3: u8) -> bool {
        (*p0).ref_as_non_null(rt::same_bytes(p1), Ptr::new(p2), Nullability::from_raw(p3))
    }

    #[inline]
    pub unsafe fn struct_set(&self, data: Ptr<DataRange>) {
        let builder = self.builder.builder();
        // DCHECK_NE(0, structs.size());  // We always emit at least one struct type.
        let struct_index = *self.structs.index(rt::rem(data.get_u8() as usize, self.structs.size()));
        rt::dcheck!(builder.is_struct_type_module_type_index(struct_index));
        let struct_type = builder.get_struct_type_module_type_index(struct_index);
        let field_indices = ZoneVector::<u32>::new(builder.zone());
        let mut i: u32 = 0;
        while i < struct_type.field_count() {
            if struct_type.mutability(i) {
                field_indices.push_back_copy(i.p());
            }
            i = i.wrapping_add(1);
        }
        if field_indices.empty() {
            return;
        }
        let field_index = *field_indices.index_mut(rt::rem(data.get_u8() as usize, field_indices.size())) as i32;
        self.generate_ref_heap_type(
            HeapType::index(struct_index, SharedFlag::new(false), RefTypeKind::Struct, Exactness::AnySubtype),
            data,
            Nullability::Nullable,
        );
        self.generate_value_type(struct_type.field(field_index as u32).unpacked(), data);
        self.builder.emit_with_prefix(EXPR_STRUCT_SET);
        self.builder.emit_u32_v(struct_index);
        self.builder.emit_u32_v_u32(field_index as u32);
    }

    pub unsafe fn struct_set_plain(p0: *mut Self, p1: *mut DataRange) { (*p0).struct_set(Ptr::new(p1)) }

    #[inline]
    pub unsafe fn struct_atomic_set(&self, data: Ptr<DataRange>) {
        if !V8_FLAGS.wasm_shared.to_value() {
            return;
        }
        let builder = self.builder.builder();
        // DCHECK_NE(0, structs.size());  // We always emit at least one struct type.
        let struct_index = *self.structs.index(rt::rem(data.get_u8() as usize, self.structs.size()));
        rt::dcheck!(builder.is_struct_type_module_type_index(struct_index));
        let struct_type = builder.get_struct_type_module_type_index(struct_index);
        let field_indices = ZoneVector::<u32>::new(builder.zone());
        let mut i: u32 = 0;
        while i < struct_type.field_count() {
            if struct_type.mutability(i) {
                let field_type = struct_type.field(i);
                match field_type.kind() {
                    ValueKind::I8 | ValueKind::I16 | ValueKind::I32 | ValueKind::I64 => {
                        field_indices.push_back_copy(i.p());
                    }
                    ValueKind::Ref | ValueKind::RefNull => {
                        if self.top_type(field_type.heap_type()).eq(WASM_ANY_REF.to_heap_type()) {
                            field_indices.push_back_copy(i.p());
                        }
                    }
                    _ => {}
                }
            }
            i = i.wrapping_add(1);
        }
        if field_indices.empty() {
            return;
        }
        let field_index = *field_indices.index_mut(rt::rem(data.get_u8() as usize, field_indices.size())) as i32;
        self.generate_ref_heap_type(
            HeapType::index(struct_index, SharedFlag::new(false), RefTypeKind::Struct, Exactness::AnySubtype),
            data,
            Nullability::Nullable,
        );
        self.generate_value_type(struct_type.field(field_index as u32).unpacked(), data);
        self.builder.emit_with_prefix(EXPR_STRUCT_ATOMIC_SET);
        self.builder
            .emit_byte(if data.get_bool() { MemoryOrdering::AtomicSeqCst } else { MemoryOrdering::AtomicAcqRel } as u8);
        self.builder.emit_u32_v(struct_index);
        self.builder.emit_u32_v_u32(field_index as u32);
    }

    pub unsafe fn struct_atomic_set_plain(p0: *mut Self, p1: *mut DataRange) { (*p0).struct_atomic_set(Ptr::new(p1)) }

    #[inline]
    pub unsafe fn ref_is_null(&self, data: Ptr<DataRange>) {
        self.generate_ref_heap_type(WASM_ANY_REF.to_heap_type(), data, Nullability::Nullable);
        self.builder.emit(EXPR_REF_IS_NULL);
    }

    pub unsafe fn ref_is_null_plain(p0: *mut Self, p1: *mut DataRange) { (*p0).ref_is_null(Ptr::new(p1)) }

    #[inline]
    pub unsafe fn ref_test_expr_ref_test(&self, data: Ptr<DataRange>) {
        self.generate_ref_heap_type(WASM_ANY_REF.to_heap_type(), data, Nullability::Nullable);
        let num_types = self.structs.size().wrapping_add(self.arrays.size());
        let num_all_types = num_types.wrapping_add(rt::len(REF_TEST_GENERIC_TYPES.p()));
        let mut type_choice: usize = rt::rem(data.get_u8() as usize, num_all_types);
        self.builder.emit_with_prefix(EXPR_REF_TEST);
        if type_choice < self.structs.size() {
            self.builder.emit_u32_v(*self.structs.index(type_choice));
            return;
        }
        type_choice = type_choice.wrapping_sub(self.structs.size());
        if type_choice < self.arrays.size() {
            self.builder.emit_u32_v(*self.arrays.index(type_choice));
            return;
        }
        type_choice = type_choice.wrapping_sub(self.arrays.size());
        self.builder.emit_u32_v_u32(*REF_TEST_GENERIC_TYPES.p().cast::<i32>().add(type_choice) as u32);
    }

    pub unsafe fn ref_test_plain_expr_ref_test(p0: *mut Self, p1: *mut DataRange) {
        (*p0).ref_test_expr_ref_test(Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn ref_test_expr_ref_test_null(&self, data: Ptr<DataRange>) {
        self.generate_ref_heap_type(WASM_ANY_REF.to_heap_type(), data, Nullability::Nullable);
        let num_types = self.structs.size().wrapping_add(self.arrays.size());
        let num_all_types = num_types.wrapping_add(rt::len(REF_TEST_GENERIC_TYPES.p()));
        let mut type_choice: usize = rt::rem(data.get_u8() as usize, num_all_types);
        self.builder.emit_with_prefix(EXPR_REF_TEST_NULL);
        if type_choice < self.structs.size() {
            self.builder.emit_u32_v(*self.structs.index(type_choice));
            return;
        }
        type_choice = type_choice.wrapping_sub(self.structs.size());
        if type_choice < self.arrays.size() {
            self.builder.emit_u32_v(*self.arrays.index(type_choice));
            return;
        }
        type_choice = type_choice.wrapping_sub(self.arrays.size());
        self.builder.emit_u32_v_u32(*REF_TEST_GENERIC_TYPES.p().cast::<i32>().add(type_choice) as u32);
    }

    pub unsafe fn ref_test_plain_expr_ref_test_null(p0: *mut Self, p1: *mut DataRange) {
        (*p0).ref_test_expr_ref_test_null(Ptr::new(p1))
    }
}

pub static REF_TEST_GENERIC_TYPES: rt::Const<[i32; 6]> = rt::Const::new([
    ANY_REF_CODE as i32,
    EQ_REF_CODE as i32,
    ARRAY_REF_CODE as i32,
    STRUCT_REF_CODE as i32,
    NONE_CODE as i32,
    I31_REF_CODE as i32,
]);

impl BodyGen {
    #[inline]
    pub unsafe fn ref_eq(&self, data: Ptr<DataRange>) {
        self.generate_ref_heap_type(WASM_EQ_REF.to_heap_type(), data, Nullability::Nullable);
        self.generate_ref_heap_type(WASM_EQ_REF.to_heap_type(), data, Nullability::Nullable);
        self.builder.emit(EXPR_REF_EQ);
    }

    pub unsafe fn ref_eq_plain(p0: *mut Self, p1: *mut DataRange) { (*p0).ref_eq(Ptr::new(p1)) }

    #[inline]
    pub unsafe fn call_string_import(&self, index: u32) { self.builder.emit_with_u32_v_u32(EXPR_CALL_FUNCTION, index); }

    #[inline]
    pub unsafe fn string_cast(&self, data: Ptr<DataRange>) {
        self.generate_ref_heap_type(WASM_EXTERN_REF.to_heap_type(), data, Nullability::Nullable);
        self.call_string_import(self.string_imports.cast);
    }

    #[inline]
    pub unsafe fn string_test(&self, data: Ptr<DataRange>) {
        self.generate_ref_heap_type(WASM_EXTERN_REF.to_heap_type(), data, Nullability::Nullable);
        self.call_string_import(self.string_imports.test);
    }

    pub unsafe fn string_test_plain(p0: *mut Self, p1: *mut DataRange) { (*p0).string_test(Ptr::new(p1)) }

    #[inline]
    pub unsafe fn string_fromcharcode(&self, data: Ptr<DataRange>) {
        self.generate_value_type(WASM_I32.to_value_type(), data);
        self.call_string_import(self.string_imports.from_char_code);
    }

    #[inline]
    pub unsafe fn string_fromcodepoint(&self, data: Ptr<DataRange>) {
        self.generate_value_type(WASM_I32.to_value_type(), data);
        self.call_string_import(self.string_imports.from_code_point);
    }

    #[inline]
    pub unsafe fn string_charcodeat(&self, data: Ptr<DataRange>) {
        self.generate_ref_heap_type(WASM_EXTERN_REF.to_heap_type(), data, Nullability::Nullable);
        self.generate_value_type(WASM_I32.to_value_type(), data);
        self.call_string_import(self.string_imports.char_code_at);
    }

    pub unsafe fn string_charcodeat_plain(p0: *mut Self, p1: *mut DataRange) { (*p0).string_charcodeat(Ptr::new(p1)) }

    #[inline]
    pub unsafe fn string_codepointat(&self, data: Ptr<DataRange>) {
        self.generate_ref_heap_type(WASM_EXTERN_REF.to_heap_type(), data, Nullability::Nullable);
        self.generate_value_type(WASM_I32.to_value_type(), data);
        self.call_string_import(self.string_imports.code_point_at);
    }

    pub unsafe fn string_codepointat_plain(p0: *mut Self, p1: *mut DataRange) { (*p0).string_codepointat(Ptr::new(p1)) }

    #[inline]
    pub unsafe fn string_length(&self, data: Ptr<DataRange>) {
        self.generate_ref_heap_type(WASM_EXTERN_REF.to_heap_type(), data, Nullability::Nullable);
        self.call_string_import(self.string_imports.length);
    }

    pub unsafe fn string_length_plain(p0: *mut Self, p1: *mut DataRange) { (*p0).string_length(Ptr::new(p1)) }

    #[inline]
    pub unsafe fn string_concat(&self, data: Ptr<DataRange>) {
        self.generate_ref_heap_type(WASM_EXTERN_REF.to_heap_type(), data, Nullability::Nullable);
        self.generate_ref_heap_type(WASM_EXTERN_REF.to_heap_type(), data, Nullability::Nullable);
        self.call_string_import(self.string_imports.concat);
    }

    #[inline]
    pub unsafe fn string_substring(&self, data: Ptr<DataRange>) {
        self.generate_ref_heap_type(WASM_EXTERN_REF.to_heap_type(), data, Nullability::Nullable);
        self.generate_value_type(WASM_I32.to_value_type(), data);
        self.generate_value_type(WASM_I32.to_value_type(), data);
        self.call_string_import(self.string_imports.substring);
    }

    #[inline]
    pub unsafe fn string_equals(&self, data: Ptr<DataRange>) {
        self.generate_ref_heap_type(WASM_EXTERN_REF.to_heap_type(), data, Nullability::Nullable);
        self.generate_ref_heap_type(WASM_EXTERN_REF.to_heap_type(), data, Nullability::Nullable);
        self.call_string_import(self.string_imports.equals);
    }

    pub unsafe fn string_equals_plain(p0: *mut Self, p1: *mut DataRange) { (*p0).string_equals(Ptr::new(p1)) }

    #[inline]
    pub unsafe fn string_compare(&self, data: Ptr<DataRange>) {
        self.generate_ref_heap_type(WASM_EXTERN_REF.to_heap_type(), data, Nullability::Nullable);
        self.generate_ref_heap_type(WASM_EXTERN_REF.to_heap_type(), data, Nullability::Nullable);
        self.call_string_import(self.string_imports.compare);
    }

    pub unsafe fn string_compare_plain(p0: *mut Self, p1: *mut DataRange) { (*p0).string_compare(Ptr::new(p1)) }

    #[inline]
    pub unsafe fn string_fromcharcodearray(&self, data: Ptr<DataRange>) {
        self.generate_ref_heap_type(
            HeapType::index(
                self.string_imports.array_i16,
                SharedFlag::new(false),
                RefTypeKind::Array,
                Exactness::AnySubtype,
            ),
            data,
            Nullability::Nullable,
        );
        self.generate_value_type(WASM_I32.to_value_type(), data);
        self.generate_value_type(WASM_I32.to_value_type(), data);
        self.call_string_import(self.string_imports.from_char_code_array);
    }

    #[inline]
    pub unsafe fn string_intocharcodearray(&self, data: Ptr<DataRange>) {
        self.generate_ref_heap_type(WASM_EXTERN_REF.to_heap_type(), data, Nullability::Nullable);
        self.generate_ref_heap_type(
            HeapType::index(
                self.string_imports.array_i16,
                SharedFlag::new(false),
                RefTypeKind::Array,
                Exactness::AnySubtype,
            ),
            data,
            Nullability::Nullable,
        );
        self.generate_value_type(WASM_I32.to_value_type(), data);
        self.call_string_import(self.string_imports.into_char_code_array);
    }

    pub unsafe fn string_intocharcodearray_plain(p0: *mut Self, p1: *mut DataRange) {
        (*p0).string_intocharcodearray(Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn string_measureutf8(&self, data: Ptr<DataRange>) {
        self.generate_ref_heap_type(WASM_EXTERN_REF.to_heap_type(), data, Nullability::Nullable);
        self.call_string_import(self.string_imports.measure_string_as_utf8);
    }

    pub unsafe fn string_measureutf8_plain(p0: *mut Self, p1: *mut DataRange) { (*p0).string_measureutf8(Ptr::new(p1)) }

    #[inline]
    pub unsafe fn string_intoutf8array(&self, data: Ptr<DataRange>) {
        self.generate_ref_heap_type(WASM_EXTERN_REF.to_heap_type(), data, Nullability::Nullable);
        self.generate_ref_heap_type(
            HeapType::index(
                self.string_imports.array_i8,
                SharedFlag::new(false),
                RefTypeKind::Array,
                Exactness::AnySubtype,
            ),
            data,
            Nullability::Nullable,
        );
        self.generate_value_type(WASM_I32.to_value_type(), data);
        self.call_string_import(self.string_imports.encode_string_into_utf8_array);
    }

    pub unsafe fn string_intoutf8array_plain(p0: *mut Self, p1: *mut DataRange) {
        (*p0).string_intoutf8array(Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn string_toutf8array(&self, data: Ptr<DataRange>) {
        self.generate_ref_heap_type(WASM_EXTERN_REF.to_heap_type(), data, Nullability::Nullable);
        self.call_string_import(self.string_imports.encode_string_to_utf8_array);
    }

    #[inline]
    pub unsafe fn string_fromutf8array(&self, data: Ptr<DataRange>) {
        self.generate_ref_heap_type(
            HeapType::index(
                self.string_imports.array_i8,
                SharedFlag::new(false),
                RefTypeKind::Array,
                Exactness::AnySubtype,
            ),
            data,
            Nullability::Nullable,
        );
        self.generate_value_type(WASM_I32.to_value_type(), data);
        self.generate_value_type(WASM_I32.to_value_type(), data);
        self.call_string_import(self.string_imports.decode_string_from_utf8_array);
    }

    #[inline]
    pub unsafe fn generate_one_of_array(&self, alternatives: Ptr<array<rt::MemberFn, 233>>, data: Ptr<DataRange>) {
        // DCHECK_LT(alternatives.size(), std::numeric_limits<uint8_t>::max());
        let which = data.get_u8();
        let alternate = *alternatives.index(rt::rem(which as usize, alternatives.size_2()));
        alternate.get::<unsafe fn(*mut Self, *mut DataRange), _>(self.p())(
            alternate.adjust(self.p()).raw(),
            data.raw(),
        );
    }

    #[inline]
    pub unsafe fn generate_one_of_vector(&self, alternatives: Ptr<Vector<rt::MemberFn>>, data: Ptr<DataRange>) {
        // DCHECK_LT(alternatives.size(), std::numeric_limits<uint8_t>::max());
        let which = data.get_u8();
        let alternate = *alternatives.index(rt::rem(which as usize, alternatives.size()));
        alternate.get::<unsafe fn(*mut Self, *mut DataRange), _>(self.p())(
            alternate.adjust(self.p()).raw(),
            data.raw(),
        );
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        options: WasmModuleGenerationOptions,
        fn_: Ptr<WasmFunctionBuilder>,
        functions: Ptr<vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>>,
        globals: Ptr<vector<ValueType, allocator<ValueType>>>,
        mutable_globals: Ptr<vector<u8, allocator<u8>>>,
        structs: Ptr<vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>>,
        arrays: Ptr<vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>>,
        strings: Ptr<StringImports>,
        module_imports: Ptr<vector<ExportData, allocator<ExportData>>>,
        data: Ptr<DataRange>,
        types_fixer: Ptr<TypesFixer>,
    ) {
        self.m().options = options;
        self.m().builder = fn_;
        self.m().blocks = VectorValueType::new();
        self.m().functions = functions;
        self.m().function_types = vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::new();
        self.m().locals = vector::<ValueType, allocator<ValueType>>::new();
        self.m().globals = vector::new_copy(globals);
        self.m().mutable_globals = vector::new_copy(mutable_globals);
        self.m().recursion_depth = 0;
        self.m().catch_blocks = vector::<i32, allocator<i32>>::new();
        self.m().structs = structs;
        self.m().arrays = arrays;
        self.m().string_imports = strings;
        self.m().module_imports = module_imports;
        self.m().types_fixer = types_fixer;
        self.m().locals_initialized = false;
        let sig = fn_.signature();
        self.blocks.emplace_back();
        let mut i: usize = 0;
        while i < sig.return_count() {
            self.blocks.back_mut().push_back_move(sig.get_return(i));
            i += 1;
        }
        self.locals.resize((data.get_u8() as u32 % MAX_LOCALS) as usize);
        // Deduplicate function types to get an accurate count of available types.
        rt::object!(function_types = SetU32Allocator::construct());
        for type_ in rt::values(self.functions.begin().__i, self.functions.end().__i) {
            function_types.insert_copy(type_.index.p());
        }
        let begin = function_types.begin_mut_2();
        let end = function_types.end_mut_2();
        while ne_tree_const_iterator(begin, end) {
            let type_ = *begin.deref();
            self.function_types.push_back_move(ModuleTypeIndex { base: TypeIndex { index: type_ } });
            begin.inc();
        }
        let num_types =
            self.function_types.size().wrapping_add(self.structs.size()).wrapping_add(self.arrays.size()) as u32;
        for local in rt::each(self.locals.begin_mut().__i, self.locals.end_mut().__i) {
            *local.m() = get_value_type(options, data, num_types);
            types_fixer.fixup_value_type(local);
            fn_.add_local(*local);
        }
    }

    #[inline]
    pub unsafe fn num_imported_functions(&self) -> i32 { self.builder.builder().num_imported_functions() }

    /// Returns the number of locals including parameters.
    #[inline]
    pub unsafe fn all_locals_count(&self) -> usize {
        self.builder.signature().parameter_count().wrapping_add(self.locals.size())
    }

    /// Returns the type of the local with the given index.
    #[inline]
    pub unsafe fn local_type(&self, index: u32) -> ValueType {
        let num_params = self.builder.signature().parameter_count();
        if (index as usize) < num_params {
            self.builder.signature().get_param(index as usize)
        } else {
            *self.locals.index((index as usize).wrapping_sub(num_params))
        }
    }

    // Generator functions.
    // Implementation detail: We define non-template Generate*TYPE*() functions
    // instead of templatized Generate<TYPE>(). This is because we cannot define
    // the templatized Generate<TYPE>() functions:
    //  - outside of the class body without specializing the template of the
    //  `BodyGen` (results in partial template specialization error);
    //  - inside of the class body (gcc complains about explicit specialization in
    //  non-namespace scope).

    #[inline]
    pub unsafe fn generate_void(&self, data: Ptr<DataRange>) {
        let _rec_scope = rt::scoped(GeneratorRecursionScope::new(self.p()));
        if self.recursion_limit_reached() || data.size() == 0 {
            return;
        }
        self.generate_one_of_generator_alternatives_per_option::<43, 5, 8, 48, 51, 56>(
            ALTERNATIVES_PER_OPTIONS.p(),
            data,
        );
    }
}

pub static ALTERNATIVES_PER_OPTIONS: rt::Const<GeneratorAlternativesPerOption43> =
    rt::Const::new(GeneratorAlternativesPerOption43 {
        mvp: array::<rt::MemberFn, 43> {
            __elems: [
                rt::MemberFn::new(BodyGen::sequence_plain_void_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::sequence_plain_void_void_data_range as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::sequence_plain_void_void_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::block_plain_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop_plain_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_plain_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if_plain_void_if as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if_plain_void_if_else as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_plain_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_plain_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_plain_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_plain_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_plain_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::return_op_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i32_store_mem as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i32_store_mem8 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i32_store_mem16 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_store_mem as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_store_mem8 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_store_mem16 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_store_mem32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_f32_store_mem as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_f64_store_mem as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_store as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_store8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_store16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_store as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_store8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_store16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_store32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::drop_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_plain_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_plain_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_plain_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::set_local_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::set_global_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::throw_or_rethrow_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_plain_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::shift_locals_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_set_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_fill_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_copy_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
            ],
        },
        simd: array::<rt::MemberFn, 48> {
            __elems: [
                rt::MemberFn::new(BodyGen::sequence_plain_void_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::sequence_plain_void_void_data_range as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::sequence_plain_void_void_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::block_plain_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop_plain_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_plain_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if_plain_void_if as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if_plain_void_if_else as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_plain_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_plain_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_plain_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_plain_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_plain_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::return_op_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i32_store_mem as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i32_store_mem8 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i32_store_mem16 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_store_mem as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_store_mem8 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_store_mem16 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_store_mem32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_f32_store_mem as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_f64_store_mem as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_store as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_store8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_store16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_store as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_store8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_store16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_store32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::drop_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_plain_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_plain_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_plain_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::set_local_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::set_global_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::throw_or_rethrow_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_plain_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::shift_locals_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_set_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_fill_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_copy_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_s128_store_mem as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::simd_lane_memop_plain_expr_s128_store8_lane as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::simd_lane_memop_plain_expr_s128_store16_lane as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::simd_lane_memop_plain_expr_s128_store32_lane as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::simd_lane_memop_plain_expr_s128_store64_lane as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
            ],
        },
        wasmgc: array::<rt::MemberFn, 51> {
            __elems: [
                rt::MemberFn::new(BodyGen::sequence_plain_void_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::sequence_plain_void_void_data_range as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::sequence_plain_void_void_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::block_plain_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop_plain_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_plain_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if_plain_void_if as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if_plain_void_if_else as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_plain_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_plain_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_plain_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_plain_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_plain_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::return_op_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i32_store_mem as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i32_store_mem8 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i32_store_mem16 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_store_mem as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_store_mem8 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_store_mem16 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_store_mem32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_f32_store_mem as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_f64_store_mem as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_store as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_store8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_store16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_store as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_store8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_store16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_store32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::drop_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_plain_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_plain_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_plain_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::set_local_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::set_global_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::throw_or_rethrow_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_plain_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::shift_locals_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_set_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_fill_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_copy_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_set_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_atomic_set_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_set_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_atomic_set_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_copy_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_fill_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_init_data_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_init_elem_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
            ],
        },
        all: array::<rt::MemberFn, 56> {
            __elems: [
                rt::MemberFn::new(BodyGen::sequence_plain_void_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::sequence_plain_void_void_data_range as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::sequence_plain_void_void_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::block_plain_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop_plain_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_plain_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if_plain_void_if as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if_plain_void_if_else as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_plain_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_plain_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_plain_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_plain_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_plain_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::return_op_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i32_store_mem as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i32_store_mem8 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i32_store_mem16 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_store_mem as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_store_mem8 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_store_mem16 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_store_mem32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_f32_store_mem as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_f64_store_mem as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_store as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_store8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_store16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_store as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_store8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_store16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_store32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::drop_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_plain_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_plain_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_plain_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::set_local_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::set_global_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::throw_or_rethrow_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_plain_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::shift_locals_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_set_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_fill_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_copy_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_s128_store_mem as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::simd_lane_memop_plain_expr_s128_store8_lane as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::simd_lane_memop_plain_expr_s128_store16_lane as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::simd_lane_memop_plain_expr_s128_store32_lane as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::simd_lane_memop_plain_expr_s128_store64_lane as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::struct_set_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_atomic_set_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_set_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_atomic_set_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_copy_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_fill_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_init_data_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_init_elem_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
            ],
        },
    });

impl BodyGen {
    #[inline]
    pub unsafe fn generate_i32(&self, data: Ptr<DataRange>) {
        let _rec_scope = rt::scoped(GeneratorRecursionScope::new(self.p()));
        if self.recursion_limit_reached() || data.size() <= 1 {
            // Rather than evenly distributing values across the full 32-bit range,
            // distribute them evenly over the possible bit lengths. In particular,
            // for values used as indices into something else, smaller values are
            // more likely to be useful.
            let size = (1 + (data.get_pseudo_random_u8() & 31) as i32) as u8;
            let mask = MAX_UINT32.wrapping_shr((32 - size as i32) as u32);
            self.builder.emit_i32_const((data.get_pseudo_random::<4>() & mask) as i32);
            return;
        }
        self.generate_one_of_generator_alternatives_per_option::<108, 14, 32, 122, 140, 154>(
            GENERATE_I32_ALTERNATIVES_PER_OPTIONS.p(),
            data,
        );
    }
}

pub static GENERATE_I32_ALTERNATIVES_PER_OPTIONS: rt::Const<GeneratorAlternativesPerOption108> =
    rt::Const::new(GeneratorAlternativesPerOption108 {
        mvp: array::<rt::MemberFn, 108> {
            __elems: [
                rt::MemberFn::new(BodyGen::i32_const_plain_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i32_const_plain_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i32_const_plain_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i32_const_plain_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_plain_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_plain_void_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_eqz as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_eq as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_ne as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_lt_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_lt_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_ge_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_ge_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_eqz as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_eq as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_ne as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_lt_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_lt_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_ge_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_ge_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_eq as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_ne as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_lt as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_ge as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_eq as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_ne as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_lt as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_ge as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_add as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_mul as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_div_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_div_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_rem_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_rem_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_and as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_ior as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_xor as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_shl as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_shr_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_shr_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_ror as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_rol as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_clz as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_ctz as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_popcnt as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_convert_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_s_convert_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_u_convert_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_s_convert_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_u_convert_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::op_plain_expr_i32_reinterpret_f32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_plain_expr_i32_s_convert_sat_f32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_plain_expr_i32_u_convert_sat_f32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_plain_expr_i32_s_convert_sat_f64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_plain_expr_i32_u_convert_sat_f64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::block_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i32_load_mem as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i32_load_mem8_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i32_load_mem8_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_load_mem16_s as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_load_mem16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i32_atomic_load as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_load8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_load16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i32_atomic_add as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i32_atomic_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i32_atomic_and as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i32_atomic_or as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i32_atomic_xor as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_exchange as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_compare_exchange as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_add8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_sub8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_and8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_or8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_xor8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_exchange8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_compare_exchange8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_add16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_sub16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_and16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_or16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_xor16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_exchange16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_compare_exchange16_u
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::memory_size_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::grow_memory_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_local_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::tee_local_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_global_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_select_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::select_with_type_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_size_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_grow_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
            ],
        },
        simd: array::<rt::MemberFn, 122> {
            __elems: [
                rt::MemberFn::new(BodyGen::i32_const_plain_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i32_const_plain_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i32_const_plain_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i32_const_plain_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_plain_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_plain_void_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_eqz as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_eq as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_ne as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_lt_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_lt_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_ge_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_ge_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_eqz as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_eq as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_ne as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_lt_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_lt_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_ge_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_ge_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_eq as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_ne as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_lt as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_ge as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_eq as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_ne as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_lt as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_ge as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_add as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_mul as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_div_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_div_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_rem_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_rem_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_and as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_ior as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_xor as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_shl as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_shr_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_shr_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_ror as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_rol as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_clz as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_ctz as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_popcnt as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_convert_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_s_convert_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_u_convert_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_s_convert_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_u_convert_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::op_plain_expr_i32_reinterpret_f32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_plain_expr_i32_s_convert_sat_f32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_plain_expr_i32_u_convert_sat_f32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_plain_expr_i32_s_convert_sat_f64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_plain_expr_i32_u_convert_sat_f64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::block_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i32_load_mem as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i32_load_mem8_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i32_load_mem8_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_load_mem16_s as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_load_mem16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i32_atomic_load as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_load8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_load16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i32_atomic_add as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i32_atomic_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i32_atomic_and as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i32_atomic_or as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i32_atomic_xor as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_exchange as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_compare_exchange as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_add8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_sub8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_and8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_or8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_xor8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_exchange8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_compare_exchange8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_add16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_sub16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_and16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_or16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_xor16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_exchange16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_compare_exchange16_u
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::memory_size_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::grow_memory_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_local_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::tee_local_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_global_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_select_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::select_with_type_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_size_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_grow_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_plain_expr_v128_any_true as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_plain_expr_i8x16_all_true as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_plain_expr_i8x16_bit_mask as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_plain_expr_i16x8_all_true as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_plain_expr_i16x8_bit_mask as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_plain_expr_i32x4_all_true as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_plain_expr_i32x4_bit_mask as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_plain_expr_i64x2_all_true as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_plain_expr_i64x2_bit_mask as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::simd_lane_op_plain_expr_i8x16_extract_lane_s as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::simd_lane_op_plain_expr_i8x16_extract_lane_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::simd_lane_op_plain_expr_i16x8_extract_lane_s as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::simd_lane_op_plain_expr_i16x8_extract_lane_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::simd_lane_op_plain_expr_i32x4_extract_lane as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
            ],
        },
        wasmgc: array::<rt::MemberFn, 140> {
            __elems: [
                rt::MemberFn::new(BodyGen::i32_const_plain_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i32_const_plain_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i32_const_plain_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i32_const_plain_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_plain_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_plain_void_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_eqz as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_eq as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_ne as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_lt_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_lt_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_ge_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_ge_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_eqz as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_eq as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_ne as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_lt_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_lt_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_ge_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_ge_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_eq as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_ne as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_lt as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_ge as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_eq as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_ne as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_lt as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_ge as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_add as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_mul as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_div_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_div_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_rem_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_rem_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_and as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_ior as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_xor as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_shl as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_shr_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_shr_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_ror as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_rol as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_clz as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_ctz as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_popcnt as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_convert_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_s_convert_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_u_convert_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_s_convert_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_u_convert_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::op_plain_expr_i32_reinterpret_f32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_plain_expr_i32_s_convert_sat_f32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_plain_expr_i32_u_convert_sat_f32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_plain_expr_i32_s_convert_sat_f64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_plain_expr_i32_u_convert_sat_f64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::block_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i32_load_mem as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i32_load_mem8_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i32_load_mem8_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_load_mem16_s as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_load_mem16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i32_atomic_load as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_load8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_load16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i32_atomic_add as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i32_atomic_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i32_atomic_and as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i32_atomic_or as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i32_atomic_xor as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_exchange as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_compare_exchange as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_add8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_sub8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_and8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_or8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_xor8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_exchange8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_compare_exchange8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_add16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_sub16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_and16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_or16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_xor16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_exchange16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_compare_exchange16_u
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::memory_size_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::grow_memory_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_local_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::tee_local_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_global_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_select_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::select_with_type_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_size_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_grow_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i31_get_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_get_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_atomic_get_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_plain_expr_struct_atomic_add_i32
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_plain_expr_struct_atomic_sub_i32
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_plain_expr_struct_atomic_and_i32
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_plain_expr_struct_atomic_or_i32
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_plain_expr_struct_atomic_xor_i32
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_plain_expr_struct_atomic_exchange_i32
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_plain_expr_struct_atomic_compare_exchange_i32
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::array_get_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_len_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_plain_expr_array_atomic_add_i32
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_plain_expr_array_atomic_sub_i32
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_plain_expr_array_atomic_and_i32
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_plain_expr_array_atomic_or_i32
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_plain_expr_array_atomic_xor_i32
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_plain_expr_array_atomic_exchange_i32
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_plain_expr_array_atomic_compare_exchange_i32
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::ref_is_null_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::ref_eq_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::ref_test_plain_expr_ref_test as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::ref_test_plain_expr_ref_test_null as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::string_test_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_charcodeat_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_codepointat_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_length_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_equals_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_compare_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_intocharcodearray_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_intoutf8array_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_measureutf8_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
            ],
        },
        all: array::<rt::MemberFn, 154> {
            __elems: [
                rt::MemberFn::new(BodyGen::i32_const_plain_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i32_const_plain_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i32_const_plain_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i32_const_plain_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_plain_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_plain_void_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_eqz as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_eq as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_ne as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_lt_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_lt_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_ge_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_ge_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_eqz as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_eq as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_ne as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_lt_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_lt_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_ge_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_ge_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_eq as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_ne as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_lt as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_ge as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_eq as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_ne as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_lt as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_ge as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_add as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_mul as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_div_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_div_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_rem_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_rem_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_and as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_ior as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_xor as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_shl as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_shr_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_shr_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_ror as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_rol as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_clz as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_ctz as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_popcnt as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_convert_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_s_convert_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_u_convert_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_s_convert_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i32_u_convert_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::op_plain_expr_i32_reinterpret_f32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_plain_expr_i32_s_convert_sat_f32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_plain_expr_i32_u_convert_sat_f32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_plain_expr_i32_s_convert_sat_f64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_plain_expr_i32_u_convert_sat_f64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::block_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i32_load_mem as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i32_load_mem8_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i32_load_mem8_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_load_mem16_s as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_load_mem16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i32_atomic_load as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_load8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_load16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i32_atomic_add as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i32_atomic_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i32_atomic_and as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i32_atomic_or as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i32_atomic_xor as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_exchange as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_compare_exchange as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_add8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_sub8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_and8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_or8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_xor8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_exchange8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_compare_exchange8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_add16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_sub16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_and16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_or16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_xor16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_exchange16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i32_atomic_compare_exchange16_u
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::memory_size_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::grow_memory_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_local_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::tee_local_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_global_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_select_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::select_with_type_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_size_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_grow_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_plain_expr_v128_any_true as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_plain_expr_i8x16_all_true as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_plain_expr_i8x16_bit_mask as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_plain_expr_i16x8_all_true as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_plain_expr_i16x8_bit_mask as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_plain_expr_i32x4_all_true as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_plain_expr_i32x4_bit_mask as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_plain_expr_i64x2_all_true as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_plain_expr_i64x2_bit_mask as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::simd_lane_op_plain_expr_i8x16_extract_lane_s as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::simd_lane_op_plain_expr_i8x16_extract_lane_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::simd_lane_op_plain_expr_i16x8_extract_lane_s as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::simd_lane_op_plain_expr_i16x8_extract_lane_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::simd_lane_op_plain_expr_i32x4_extract_lane as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::i31_get_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_get_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_atomic_get_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_plain_expr_struct_atomic_add_i32
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_plain_expr_struct_atomic_sub_i32
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_plain_expr_struct_atomic_and_i32
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_plain_expr_struct_atomic_or_i32
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_plain_expr_struct_atomic_xor_i32
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_plain_expr_struct_atomic_exchange_i32
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_plain_expr_struct_atomic_compare_exchange_i32
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::array_get_plain_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_len_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_plain_expr_array_atomic_add_i32
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_plain_expr_array_atomic_sub_i32
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_plain_expr_array_atomic_and_i32
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_plain_expr_array_atomic_or_i32
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_plain_expr_array_atomic_xor_i32
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_plain_expr_array_atomic_exchange_i32
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_plain_expr_array_atomic_compare_exchange_i32
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::ref_is_null_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::ref_eq_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::ref_test_plain_expr_ref_test as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::ref_test_plain_expr_ref_test_null as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::string_test_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_charcodeat_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_codepointat_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_length_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_equals_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_compare_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_intocharcodearray_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_intoutf8array_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_measureutf8_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
            ],
        },
    });

impl BodyGen {
    #[inline]
    pub unsafe fn generate_i64(&self, data: Ptr<DataRange>) {
        let _rec_scope = rt::scoped(GeneratorRecursionScope::new(self.p()));
        if self.recursion_limit_reached() || data.size() <= 1 {
            self.builder.emit_i64_const(data.get_pseudo_random_isize::<8>());
            return;
        }
        self.generate_one_of_generator_alternatives_per_option::<94, 1, 17, 95, 111, 112>(
            GENERATE_I64_ALTERNATIVES_PER_OPTIONS.p(),
            data,
        );
    }
}

pub static GENERATE_I64_ALTERNATIVES_PER_OPTIONS: rt::Const<GeneratorAlternativesPerOption94> =
    rt::Const::new(GeneratorAlternativesPerOption94 {
        mvp: array::<rt::MemberFn, 94> {
            __elems: [
                rt::MemberFn::new(BodyGen::i64_const_plain_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_plain_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_plain_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_plain_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_plain_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_plain_6 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_plain_7 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_plain_8 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::sequence_plain_void_i64_data_range as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::sequence_plain_void_i64_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_add as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_mul as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_div_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_div_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_rem_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_rem_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_and as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_ior as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_xor as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_shl as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_shr_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_shr_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_ror as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_rol as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_clz as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_ctz as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_popcnt as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_plain_expr_i64_s_convert_sat_f32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_plain_expr_i64_u_convert_sat_f32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_plain_expr_i64_s_convert_sat_f64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_plain_expr_i64_u_convert_sat_f64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::wide_arithmetic_op_plain_expr_i64_add128 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::wide_arithmetic_op_plain_expr_i64_sub128 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::wide_arithmetic_op_plain_expr_i64_mul_wide_s as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::wide_arithmetic_op_plain_expr_i64_mul_wide_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::block_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_load_mem as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_load_mem8_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_load_mem8_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_load_mem16_s as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_load_mem16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_load_mem32_s as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_load_mem32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_atomic_load as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_load8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_load16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_load32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_atomic_add as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_atomic_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_atomic_and as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_atomic_or as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_atomic_xor as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_exchange as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_compare_exchange as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_add8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_sub8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_and8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_or8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_xor8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_exchange8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_compare_exchange8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_add16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_sub16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_and16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_or16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_xor16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_exchange16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_compare_exchange16_u
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_add32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_sub32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_and32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_or32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_xor32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_exchange32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_compare_exchange32_u
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::get_local_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::tee_local_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_global_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_select_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::select_with_type_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
            ],
        },
        simd: array::<rt::MemberFn, 95> {
            __elems: [
                rt::MemberFn::new(BodyGen::i64_const_plain_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_plain_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_plain_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_plain_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_plain_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_plain_6 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_plain_7 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_plain_8 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::sequence_plain_void_i64_data_range as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::sequence_plain_void_i64_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_add as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_mul as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_div_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_div_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_rem_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_rem_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_and as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_ior as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_xor as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_shl as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_shr_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_shr_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_ror as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_rol as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_clz as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_ctz as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_popcnt as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_plain_expr_i64_s_convert_sat_f32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_plain_expr_i64_u_convert_sat_f32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_plain_expr_i64_s_convert_sat_f64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_plain_expr_i64_u_convert_sat_f64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::wide_arithmetic_op_plain_expr_i64_add128 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::wide_arithmetic_op_plain_expr_i64_sub128 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::wide_arithmetic_op_plain_expr_i64_mul_wide_s as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::wide_arithmetic_op_plain_expr_i64_mul_wide_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::block_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_load_mem as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_load_mem8_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_load_mem8_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_load_mem16_s as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_load_mem16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_load_mem32_s as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_load_mem32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_atomic_load as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_load8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_load16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_load32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_atomic_add as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_atomic_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_atomic_and as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_atomic_or as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_atomic_xor as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_exchange as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_compare_exchange as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_add8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_sub8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_and8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_or8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_xor8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_exchange8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_compare_exchange8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_add16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_sub16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_and16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_or16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_xor16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_exchange16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_compare_exchange16_u
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_add32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_sub32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_and32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_or32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_xor32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_exchange32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_compare_exchange32_u
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::get_local_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::tee_local_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_global_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_select_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::select_with_type_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::simd_lane_op_plain_expr_i64x2_extract_lane as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
            ],
        },
        wasmgc: array::<rt::MemberFn, 111> {
            __elems: [
                rt::MemberFn::new(BodyGen::i64_const_plain_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_plain_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_plain_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_plain_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_plain_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_plain_6 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_plain_7 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_plain_8 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::sequence_plain_void_i64_data_range as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::sequence_plain_void_i64_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_add as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_mul as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_div_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_div_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_rem_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_rem_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_and as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_ior as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_xor as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_shl as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_shr_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_shr_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_ror as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_rol as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_clz as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_ctz as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_popcnt as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_plain_expr_i64_s_convert_sat_f32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_plain_expr_i64_u_convert_sat_f32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_plain_expr_i64_s_convert_sat_f64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_plain_expr_i64_u_convert_sat_f64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::wide_arithmetic_op_plain_expr_i64_add128 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::wide_arithmetic_op_plain_expr_i64_sub128 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::wide_arithmetic_op_plain_expr_i64_mul_wide_s as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::wide_arithmetic_op_plain_expr_i64_mul_wide_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::block_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_load_mem as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_load_mem8_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_load_mem8_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_load_mem16_s as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_load_mem16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_load_mem32_s as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_load_mem32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_atomic_load as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_load8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_load16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_load32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_atomic_add as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_atomic_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_atomic_and as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_atomic_or as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_atomic_xor as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_exchange as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_compare_exchange as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_add8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_sub8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_and8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_or8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_xor8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_exchange8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_compare_exchange8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_add16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_sub16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_and16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_or16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_xor16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_exchange16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_compare_exchange16_u
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_add32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_sub32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_and32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_or32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_xor32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_exchange32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_compare_exchange32_u
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::get_local_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::tee_local_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_global_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_select_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::select_with_type_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_get_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_plain_expr_array_atomic_add_i64
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_plain_expr_array_atomic_sub_i64
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_plain_expr_array_atomic_and_i64
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_plain_expr_array_atomic_or_i64
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_plain_expr_array_atomic_xor_i64
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_plain_expr_array_atomic_exchange_i64
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_plain_expr_array_atomic_compare_exchange_i64
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::struct_get_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_atomic_get_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_plain_expr_struct_atomic_add_i64
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_plain_expr_struct_atomic_sub_i64
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_plain_expr_struct_atomic_and_i64
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_plain_expr_struct_atomic_or_i64
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_plain_expr_struct_atomic_xor_i64
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_plain_expr_struct_atomic_exchange_i64
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_plain_expr_struct_atomic_compare_exchange_i64
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
            ],
        },
        all: array::<rt::MemberFn, 112> {
            __elems: [
                rt::MemberFn::new(BodyGen::i64_const_plain_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_plain_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_plain_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_plain_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_plain_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_plain_6 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_plain_7 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_plain_8 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::sequence_plain_void_i64_data_range as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::sequence_plain_void_i64_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_add as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_mul as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_div_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_div_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_rem_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_rem_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_and as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_ior as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_xor as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_shl as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_shr_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_shr_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_ror as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_rol as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_clz as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_ctz as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_i64_popcnt as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_plain_expr_i64_s_convert_sat_f32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_plain_expr_i64_u_convert_sat_f32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_plain_expr_i64_s_convert_sat_f64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_plain_expr_i64_u_convert_sat_f64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::wide_arithmetic_op_plain_expr_i64_add128 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::wide_arithmetic_op_plain_expr_i64_sub128 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::wide_arithmetic_op_plain_expr_i64_mul_wide_s as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::wide_arithmetic_op_plain_expr_i64_mul_wide_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::block_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_load_mem as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_load_mem8_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_load_mem8_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_load_mem16_s as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_load_mem16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_load_mem32_s as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_load_mem32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_atomic_load as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_load8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_load16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_load32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_atomic_add as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_atomic_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_atomic_and as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_atomic_or as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_i64_atomic_xor as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_exchange as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_compare_exchange as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_add8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_sub8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_and8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_or8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_xor8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_exchange8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_compare_exchange8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_add16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_sub16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_and16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_or16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_xor16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_exchange16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_compare_exchange16_u
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_add32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_sub32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_and32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_or32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_xor32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_exchange32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_plain_expr_i64_atomic_compare_exchange32_u
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::get_local_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::tee_local_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_global_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_select_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::select_with_type_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::simd_lane_op_plain_expr_i64x2_extract_lane as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::array_get_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_plain_expr_array_atomic_add_i64
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_plain_expr_array_atomic_sub_i64
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_plain_expr_array_atomic_and_i64
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_plain_expr_array_atomic_or_i64
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_plain_expr_array_atomic_xor_i64
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_plain_expr_array_atomic_exchange_i64
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_plain_expr_array_atomic_compare_exchange_i64
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::struct_get_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_atomic_get_plain_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_plain_expr_struct_atomic_add_i64
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_plain_expr_struct_atomic_sub_i64
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_plain_expr_struct_atomic_and_i64
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_plain_expr_struct_atomic_or_i64
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_plain_expr_struct_atomic_xor_i64
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_plain_expr_struct_atomic_exchange_i64
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_plain_expr_struct_atomic_compare_exchange_i64
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
            ],
        },
    });

impl BodyGen {
    #[inline]
    pub unsafe fn generate_f32(&self, data: Ptr<DataRange>) {
        let _rec_scope = rt::scoped(GeneratorRecursionScope::new(self.p()));
        if self.recursion_limit_reached() || data.size() <= size_of::<f32>() {
            self.builder.emit_f32_const(data.get_pseudo_random_f32());
            return;
        }
        self.generate_one_of_generator_alternatives_per_option::<42, 1, 2, 43, 44, 45>(
            GENERATE_F32_ALTERNATIVES_PER_OPTIONS.p(),
            data,
        );
    }
}

pub static GENERATE_F32_ALTERNATIVES_PER_OPTIONS: rt::Const<GeneratorAlternativesPerOption42> =
    rt::Const::new(GeneratorAlternativesPerOption42 {
        mvp: array::<rt::MemberFn, 42> {
            __elems: [
                rt::MemberFn::new(BodyGen::sequence_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::sequence_plain_void_f32_data_range as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::sequence_plain_void_f32_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_abs as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_neg as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_ceil as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_floor as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_trunc as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_nearest_int as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_sqrt as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_add as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_mul as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_div as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_min as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_max as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_copy_sign as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_s_convert_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_u_convert_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_s_convert_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_u_convert_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_convert_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::op_plain_expr_f32_reinterpret_i32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::block_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_f32_load_mem as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_local_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::tee_local_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_global_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_select_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::select_with_type_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
            ],
        },
        simd: array::<rt::MemberFn, 43> {
            __elems: [
                rt::MemberFn::new(BodyGen::sequence_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::sequence_plain_void_f32_data_range as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::sequence_plain_void_f32_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_abs as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_neg as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_ceil as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_floor as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_trunc as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_nearest_int as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_sqrt as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_add as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_mul as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_div as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_min as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_max as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_copy_sign as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_s_convert_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_u_convert_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_s_convert_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_u_convert_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_convert_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::op_plain_expr_f32_reinterpret_i32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::block_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_f32_load_mem as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_local_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::tee_local_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_global_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_select_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::select_with_type_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::simd_lane_op_plain_expr_f32x4_extract_lane as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
            ],
        },
        wasmgc: array::<rt::MemberFn, 44> {
            __elems: [
                rt::MemberFn::new(BodyGen::sequence_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::sequence_plain_void_f32_data_range as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::sequence_plain_void_f32_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_abs as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_neg as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_ceil as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_floor as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_trunc as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_nearest_int as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_sqrt as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_add as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_mul as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_div as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_min as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_max as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_copy_sign as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_s_convert_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_u_convert_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_s_convert_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_u_convert_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_convert_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::op_plain_expr_f32_reinterpret_i32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::block_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_f32_load_mem as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_local_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::tee_local_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_global_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_select_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::select_with_type_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_get_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_get_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
            ],
        },
        all: array::<rt::MemberFn, 45> {
            __elems: [
                rt::MemberFn::new(BodyGen::sequence_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::sequence_plain_void_f32_data_range as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::sequence_plain_void_f32_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_abs as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_neg as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_ceil as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_floor as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_trunc as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_nearest_int as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_sqrt as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_add as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_mul as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_div as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_min as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_max as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_copy_sign as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_s_convert_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_u_convert_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_s_convert_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_u_convert_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f32_convert_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::op_plain_expr_f32_reinterpret_i32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::block_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_f32_load_mem as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_local_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::tee_local_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_global_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_select_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::select_with_type_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::simd_lane_op_plain_expr_f32x4_extract_lane as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::struct_get_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_get_plain_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
            ],
        },
    });

impl BodyGen {
    #[inline]
    pub unsafe fn generate_f64(&self, data: Ptr<DataRange>) {
        let _rec_scope = rt::scoped(GeneratorRecursionScope::new(self.p()));
        if self.recursion_limit_reached() || data.size() <= size_of::<f64>() {
            self.builder.emit_f64_const(data.get_pseudo_random_f64());
            return;
        }
        self.generate_one_of_generator_alternatives_per_option::<42, 1, 2, 43, 44, 45>(
            GENERATE_F64_ALTERNATIVES_PER_OPTIONS.p(),
            data,
        );
    }
}

pub static GENERATE_F64_ALTERNATIVES_PER_OPTIONS: rt::Const<GeneratorAlternativesPerOption42> =
    rt::Const::new(GeneratorAlternativesPerOption42 {
        mvp: array::<rt::MemberFn, 42> {
            __elems: [
                rt::MemberFn::new(BodyGen::sequence_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::sequence_plain_void_f64_data_range as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::sequence_plain_void_f64_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_abs as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_neg as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_ceil as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_floor as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_trunc as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_nearest_int as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_sqrt as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_add as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_mul as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_div as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_min as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_max as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_copy_sign as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_s_convert_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_u_convert_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_s_convert_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_u_convert_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_convert_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::op_plain_expr_f64_reinterpret_i64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::block_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_f64_load_mem as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_local_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::tee_local_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_global_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_select_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::select_with_type_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
            ],
        },
        simd: array::<rt::MemberFn, 43> {
            __elems: [
                rt::MemberFn::new(BodyGen::sequence_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::sequence_plain_void_f64_data_range as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::sequence_plain_void_f64_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_abs as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_neg as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_ceil as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_floor as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_trunc as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_nearest_int as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_sqrt as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_add as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_mul as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_div as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_min as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_max as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_copy_sign as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_s_convert_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_u_convert_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_s_convert_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_u_convert_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_convert_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::op_plain_expr_f64_reinterpret_i64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::block_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_f64_load_mem as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_local_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::tee_local_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_global_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_select_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::select_with_type_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::simd_lane_op_plain_expr_f64x2_extract_lane as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
            ],
        },
        wasmgc: array::<rt::MemberFn, 44> {
            __elems: [
                rt::MemberFn::new(BodyGen::sequence_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::sequence_plain_void_f64_data_range as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::sequence_plain_void_f64_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_abs as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_neg as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_ceil as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_floor as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_trunc as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_nearest_int as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_sqrt as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_add as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_mul as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_div as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_min as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_max as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_copy_sign as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_s_convert_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_u_convert_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_s_convert_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_u_convert_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_convert_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::op_plain_expr_f64_reinterpret_i64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::block_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_f64_load_mem as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_local_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::tee_local_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_global_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_select_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::select_with_type_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_get_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_get_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
            ],
        },
        all: array::<rt::MemberFn, 45> {
            __elems: [
                rt::MemberFn::new(BodyGen::sequence_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::sequence_plain_void_f64_data_range as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::sequence_plain_void_f64_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_abs as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_neg as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_ceil as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_floor as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_trunc as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_nearest_int as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_sqrt as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_add as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_mul as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_div as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_min as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_max as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_copy_sign as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_s_convert_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_u_convert_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_s_convert_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_u_convert_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_f64_convert_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::op_plain_expr_f64_reinterpret_i64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::block_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_plain_expr_f64_load_mem as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_local_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::tee_local_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_global_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_plain_expr_select_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::select_with_type_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::simd_lane_op_plain_expr_f64x2_extract_lane as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::struct_get_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_get_plain_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
            ],
        },
    });

impl BodyGen {
    #[inline]
    pub unsafe fn generate_s128(&self, data: Ptr<DataRange>) {
        check!(self.options.generate_simd(), c"options_.generate_simd()");
        let _rec_scope = rt::scoped(GeneratorRecursionScope::new(self.p()));
        if self.recursion_limit_reached() || data.size() <= size_of::<i32>() {
            // TODO(v8:8460): v128.const is not implemented yet, and we need a way to
            // "bottom-out", so use a splat to generate this.
            self.builder.emit_i32_const(0);
            self.builder.emit_with_prefix(EXPR_I8X16_SPLAT);
            return;
        }
        self.generate_one_of_array(GENERATE_S128_ALTERNATIVES.p(), data);
    }
}

pub static GENERATE_S128_ALTERNATIVES: rt::Const<array<rt::MemberFn, 233>> =
    rt::Const::new(array::<rt::MemberFn, 233> {
        __elems: [
            rt::MemberFn::new(BodyGen::simd_const_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(
                BodyGen::simd_lane_op_plain_expr_i8x16_replace_lane as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::simd_lane_op_plain_expr_i16x8_replace_lane as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::simd_lane_op_plain_expr_i32x4_replace_lane as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::simd_lane_op_plain_expr_i64x2_replace_lane as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::simd_lane_op_plain_expr_f32x4_replace_lane as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::simd_lane_op_plain_expr_f64x2_replace_lane as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i8x16_splat as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i8x16_eq as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i8x16_ne as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i8x16_lt_s as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i8x16_lt_u as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i8x16_gt_s as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i8x16_gt_u as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i8x16_le_s as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i8x16_le_u as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i8x16_ge_s as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i8x16_ge_u as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i8x16_abs as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i8x16_neg as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i8x16_shl as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i8x16_shr_s as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i8x16_shr_u as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i8x16_add as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i8x16_add_sat_s as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i8x16_add_sat_u as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i8x16_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i8x16_sub_sat_s as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i8x16_sub_sat_u as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i8x16_min_s as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i8x16_min_u as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i8x16_max_s as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i8x16_max_u as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i8x16_rounding_average_u as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i8x16_popcnt as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i16x8_splat as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i16x8_eq as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i16x8_ne as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i16x8_lt_s as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i16x8_lt_u as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i16x8_gt_s as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i16x8_gt_u as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i16x8_le_s as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i16x8_le_u as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i16x8_ge_s as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i16x8_ge_u as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i16x8_abs as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i16x8_neg as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i16x8_shl as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i16x8_shr_s as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i16x8_shr_u as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i16x8_add as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i16x8_add_sat_s as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i16x8_add_sat_u as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i16x8_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i16x8_sub_sat_s as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i16x8_sub_sat_u as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i16x8_mul as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i16x8_min_s as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i16x8_min_u as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i16x8_max_s as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i16x8_max_u as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i16x8_rounding_average_u as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i16x8_ext_mul_low_i8x16_s as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i16x8_ext_mul_low_i8x16_u as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i16x8_ext_mul_high_i8x16_s
                    as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i16x8_ext_mul_high_i8x16_u
                    as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i16x8_q15_mul_r_sat_s as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i16x8_ext_add_pairwise_i8x16_s
                    as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i16x8_ext_add_pairwise_i8x16_u
                    as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i32x4_splat as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i32x4_eq as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i32x4_ne as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i32x4_lt_s as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i32x4_lt_u as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i32x4_gt_s as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i32x4_gt_u as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i32x4_le_s as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i32x4_le_u as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i32x4_ge_s as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i32x4_ge_u as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i32x4_abs as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i32x4_neg as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i32x4_shl as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i32x4_shr_s as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i32x4_shr_u as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i32x4_add as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i32x4_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i32x4_mul as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i32x4_min_s as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i32x4_min_u as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i32x4_max_s as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i32x4_max_u as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i32x4_dot_i16x8_s as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i32x4_ext_mul_low_i16x8_s as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i32x4_ext_mul_low_i16x8_u as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i32x4_ext_mul_high_i16x8_s
                    as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i32x4_ext_mul_high_i16x8_u
                    as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i32x4_ext_add_pairwise_i16x8_s
                    as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i32x4_ext_add_pairwise_i16x8_u
                    as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i64x2_splat as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i64x2_eq as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i64x2_ne as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i64x2_lt_s as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i64x2_gt_s as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i64x2_le_s as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i64x2_ge_s as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i64x2_abs as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i64x2_neg as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i64x2_shl as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i64x2_shr_s as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i64x2_shr_u as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i64x2_add as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i64x2_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_i64x2_mul as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i64x2_ext_mul_low_i32x4_s as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i64x2_ext_mul_low_i32x4_u as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i64x2_ext_mul_high_i32x4_s
                    as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i64x2_ext_mul_high_i32x4_u
                    as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_f32x4_splat as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_f32x4_eq as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_f32x4_ne as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_f32x4_lt as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_f32x4_gt as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_f32x4_le as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_f32x4_ge as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_f32x4_abs as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_f32x4_neg as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_f32x4_sqrt as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_f32x4_add as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_f32x4_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_f32x4_mul as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_f32x4_div as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_f32x4_min as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_f32x4_max as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_f32x4_pmin as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_f32x4_pmax as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_f32x4_ceil as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_f32x4_floor as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_f32x4_trunc as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_f32x4_nearest_int as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_f64x2_splat as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_f64x2_eq as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_f64x2_ne as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_f64x2_lt as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_f64x2_gt as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_f64x2_le as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_f64x2_ge as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_f64x2_abs as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_f64x2_neg as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_f64x2_sqrt as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_f64x2_add as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_f64x2_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_f64x2_mul as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_f64x2_div as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_f64x2_min as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_f64x2_max as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_f64x2_pmin as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_f64x2_pmax as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_f64x2_ceil as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_f64x2_floor as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_f64x2_trunc as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_f64x2_nearest_int as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_f64x2_promote_low_f32x4 as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_f64x2_convert_low_i32x4_s as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_f64x2_convert_low_i32x4_u as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_f32x4_demote_f64x2_zero as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i32x4_trunc_sat_f64x2_s_zero
                    as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i32x4_trunc_sat_f64x2_u_zero
                    as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i64x2_s_convert_i32x4_low as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i64x2_s_convert_i32x4_high
                    as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i64x2_u_convert_i32x4_low as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i64x2_u_convert_i32x4_high
                    as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i32x4_s_convert_f32x4 as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i32x4_u_convert_f32x4 as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_f32x4_s_convert_i32x4 as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_f32x4_u_convert_i32x4 as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i8x16_s_convert_i16x8 as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i8x16_u_convert_i16x8 as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i16x8_s_convert_i32x4 as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i16x8_u_convert_i32x4 as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i16x8_s_convert_i8x16_low as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i16x8_s_convert_i8x16_high
                    as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i16x8_u_convert_i8x16_low as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i16x8_u_convert_i8x16_high
                    as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i32x4_s_convert_i16x8_low as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i32x4_s_convert_i16x8_high
                    as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i32x4_u_convert_i16x8_low as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i32x4_u_convert_i16x8_high
                    as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_s128_not as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_s128_and as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_s128_and_not as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_s128_or as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_s128_xor as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_s128_select as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(BodyGen::simd_shuffle_plain as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i8x16_swizzle as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(BodyGen::memop_plain_expr_s128_load_mem as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::memop_plain_expr_s128_load8x8_s as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::memop_plain_expr_s128_load8x8_u as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::memop_plain_expr_s128_load16x4_s as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::memop_plain_expr_s128_load16x4_u as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::memop_plain_expr_s128_load32x2_s as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::memop_plain_expr_s128_load32x2_u as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::memop_plain_expr_s128_load8_splat as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::memop_plain_expr_s128_load16_splat as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::memop_plain_expr_s128_load32_splat as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::memop_plain_expr_s128_load64_splat as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::memop_plain_expr_s128_load32_zero as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::memop_plain_expr_s128_load64_zero as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(
                BodyGen::simd_lane_memop_plain_expr_s128_load8_lane as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::simd_lane_memop_plain_expr_s128_load16_lane as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::simd_lane_memop_plain_expr_s128_load32_lane as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::simd_lane_memop_plain_expr_s128_load64_lane as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i8x16_relaxed_swizzle as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i8x16_relaxed_lane_select as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i16x8_relaxed_lane_select as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i32x4_relaxed_lane_select as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i64x2_relaxed_lane_select as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_f32x4_qfma as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_f32x4_qfms as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_f64x2_qfma as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_plain_expr_f64x2_qfms as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_f32x4_relaxed_min as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_f32x4_relaxed_max as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_f64x2_relaxed_min as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_f64x2_relaxed_max as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i32x4_relaxed_trunc_f32x4_s
                    as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i32x4_relaxed_trunc_f32x4_u
                    as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i32x4_relaxed_trunc_f64x2_s_zero
                    as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i32x4_relaxed_trunc_f64x2_u_zero
                    as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i16x8_dot_i8x16_i7x16_s as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_plain_expr_i32x4_dot_i8x16_i7x16_add_s
                    as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
        ],
    });

impl BodyGen {
    #[inline]
    pub unsafe fn generate_value_type(&self, type_: ValueType, data: Ptr<DataRange>) {
        match type_.kind() {
            ValueKind::Void => {
                self.generate_void(data);
            }
            ValueKind::I32 => {
                self.generate_i32(data);
            }
            ValueKind::I64 => {
                self.generate_i64(data);
            }
            ValueKind::F32 => {
                self.generate_f32(data);
            }
            ValueKind::F64 => {
                self.generate_f64(data);
            }
            ValueKind::S128 => {
                self.generate_s128(data);
            }
            ValueKind::RefNull => {
                self.generate_ref_heap_type(type_.heap_type(), data, Nullability::Nullable);
            }
            ValueKind::Ref => {
                self.generate_ref_heap_type(type_.heap_type(), data, Nullability::NonNullable);
            }
            _ => {
                unreachable!();
            }
        }
    }

    #[inline]
    pub unsafe fn generate_void_void_void(&self, data: Ptr<DataRange>) {
        // TODO(clemensb): Implement a more even split.
        rt::local!(DataRange, mut first_data = data.split());
        self.generate::<{ ValueKind::Void as u8 }>(first_data.p());
        self.generate_void_void_data_range(data);
    }

    #[inline]
    pub unsafe fn generate_void_void_data_range(&self, data: Ptr<DataRange>) {
        // TODO(clemensb): Implement a more even split.
        rt::local!(DataRange, mut first_data = data.split());
        self.generate::<{ ValueKind::Void as u8 }>(first_data.p());
        self.generate_void_data_range(data);
    }

    #[inline]
    pub unsafe fn generate_void_data_range(&self, data: Ptr<DataRange>) {
        // TODO(clemensb): Implement a more even split.
        rt::local!(DataRange, mut first_data = data.split());
        self.generate::<{ ValueKind::Void as u8 }>(first_data.p());
        self.generate_void_(data);
    }

    #[inline]
    pub unsafe fn generate_void_(&self, data: Ptr<DataRange>) {
        // TODO(clemensb): Implement a more even split.
        rt::local!(DataRange, mut first_data = data.split());
        self.generate::<{ ValueKind::Void as u8 }>(first_data.p());
        self.generate_3::<{ ValueKind::Void as u8 }>(data);
    }

    #[inline]
    pub unsafe fn generate_ref_heap_type(&self, type_: HeapType, data: Ptr<DataRange>, nullability: Nullability) {
        rt::scoped!(OptionalGeneratorRecursionScope, rec_scope = OptionalGeneratorRecursionScope::new());
        if !matches!(nullability, Nullability::NonNullable) {
            rec_scope.emplace_with_arg_2::<Ptr<Self>, Ptr<Self>>(Ptr::to(&mut { self.p() }));
        }
        if self.recursion_limit_reached() || data.size() == 0 {
            // For defaultable types, prefer to emit *.new_default, because that
            // makes functions more interesting to execute than ref.null.
            if type_.has_index() {
                let index = type_.ref_index();
                let type_def = self.builder.builder().get_type_unsafe(index);
                if type_def.kind == TypeDefinition::STRUCT && !type_def.has_descriptor() {
                    let struct_type = *type_def.struct_type();
                    let is_defaultable =
                        all_of(struct_type.fields().begin_2(), struct_type.fields().end_2(), |type_: ValueType| {
                            type_.is_defaultable()
                        });
                    if is_defaultable {
                        self.builder.emit_with_prefix(EXPR_STRUCT_NEW_DEFAULT);
                        self.builder.emit_u32_v(index);
                        return;
                    }
                } else if matches!(type_.ref_type_kind(), RefTypeKind::Array) {
                    if type_def.kind == TypeDefinition::ARRAY {
                        rt::dcheck!(!type_def.has_descriptor()); // Spec doesn't allow this.
                        if (*type_def.array_type()).element_type().is_defaultable() {
                            self.builder.emit_i32_const(1); // Array length.
                            self.builder.emit_with_prefix(EXPR_ARRAY_NEW_DEFAULT);
                            self.builder.emit_u32_v(index);
                            return;
                        }
                    }
                }
            }
            if matches!(nullability, Nullability::Nullable) {
                self.ref_null(type_, data);
                return;
            }
            // It is ok not to return here because the non-nullable types are not
            // recursive by construction, so the depth is limited already.
        }
        if type_.has_index() {
            if self.options.generate_wasm_gc()
                && type_.ref_index().eq(self.string_imports.array_i8)
                && data.get_u8() < 16
            {
                // ~1/16th chance, fits the number of remaining alternatives (15)
                // quite well.
                self.string_toutf8array(data);
                return;
            }
            self.generate_one_of_member::<15>(ALTERNATIVES_INDEXED_TYPE.p(), type_, data, nullability);
            return;
        }
        let on = type_.generic_kind();
        match on {
            // For abstract types, sometimes generate one of their subtypes.
            generic_kind::ANY => {
                // Weighted according to the types in the module:
                // If there are D data types and F function types, the relative
                // frequencies for dataref is D, for funcref F, and for i31ref and
                // falling back to anyref 2.
                let num_data_types = self.structs.size().wrapping_add(self.arrays.size()) as u8;
                let emit_i31ref: u8 = 2;
                let fallback_to_anyref: u8 = 2;
                let mut random = (data.get_u8() as i32
                    % (num_data_types as i32 + emit_i31ref as i32 + fallback_to_anyref as i32))
                    as u8;
                // We have to compute this first so in case generate_one_of fails
                // we will continue to fall back on an alternative that is guaranteed
                // to generate a value of the wanted type.
                // In order to know which alternative to fall back to in case
                // generate_one_of failed, the random variable is recomputed.
                if random as i32 >= num_data_types as i32 + emit_i31ref as i32 {
                    if self.generate_one_of_member::<12>(ALTERNATIVES_FUNC_ANY.p(), type_, data, nullability) {
                        return;
                    }
                    random = (data.get_u8() as i32 % (num_data_types as i32 + emit_i31ref as i32)) as u8;
                }
                if (random as usize) < self.structs.size() {
                    self.generate_ref_heap_type(WASM_STRUCT_REF.to_heap_type(), data, nullability);
                } else if random < num_data_types {
                    self.generate_ref_heap_type(WASM_ARRAY_REF.to_heap_type(), data, nullability);
                } else {
                    self.generate_ref_heap_type(WASM_I31_REF.to_heap_type(), data, nullability);
                }
                return;
            }
            generic_kind::ARRAY => {
                let fallback_to_dataref: u8 = 1;
                let mut random =
                    rt::rem(data.get_u8() as usize, self.arrays.size().wrapping_add(fallback_to_dataref as usize))
                        as u8;
                // Try generating one of the alternatives and continue to the rest of
                // the methods in case it fails.
                if random as usize >= self.arrays.size() {
                    if self.generate_one_of_member::<12>(ALTERNATIVES_OTHER.p(), type_, data, nullability) {
                        return;
                    }
                    random = rt::rem(data.get_u8() as usize, self.arrays.size()) as u8;
                }
                let index = *self.arrays.index(random as usize);
                rt::dcheck!(self.builder.builder().is_array_type_module_type_index(index));
                self.generate_ref_heap_type(
                    HeapType::index(index, SharedFlag::new(false), RefTypeKind::Array, Exactness::AnySubtype),
                    data,
                    nullability,
                );
                return;
            }
            generic_kind::STRUCT => {
                let fallback_to_dataref: u8 = 2;
                let mut random =
                    rt::rem(data.get_u8() as usize, self.structs.size().wrapping_add(fallback_to_dataref as usize))
                        as u8;
                // Try generating one of the alternatives
                // and continue to the rest of the methods in case it fails.
                if random as usize >= self.structs.size() {
                    if self.generate_one_of_member::<12>(ALTERNATIVES_OTHER.p(), type_, data, nullability) {
                        return;
                    }
                    random = rt::rem(data.get_u8() as usize, self.structs.size()) as u8;
                }
                let index = *self.structs.index(random as usize);
                rt::dcheck!(self.builder.builder().is_struct_type_module_type_index(index));
                self.generate_ref_heap_type(
                    HeapType::index(index, SharedFlag::new(false), RefTypeKind::Struct, Exactness::AnySubtype),
                    data,
                    nullability,
                );
                return;
            }
            generic_kind::EQ => {
                let num_types = self.arrays.size().wrapping_add(self.structs.size()) as u8;
                let emit_i31ref: u8 = 2;
                let fallback_to_eqref: u8 = 1;
                let mut random =
                    (data.get_u8() as i32 % (num_types as i32 + emit_i31ref as i32 + fallback_to_eqref as i32)) as u8;
                // Try generating one of the alternatives
                // and continue to the rest of the methods in case it fails.
                if random as i32 >= num_types as i32 + emit_i31ref as i32 {
                    if self.generate_one_of_member::<12>(ALTERNATIVES_OTHER.p(), type_, data, nullability) {
                        return;
                    }
                    random = (data.get_u8() as i32 % (num_types as i32 + emit_i31ref as i32)) as u8;
                }
                if random < num_types {
                    // Using `HeapType(random)` here relies on the assumption that struct
                    // and array types come before signatures.
                    let kind: RefTypeKind = if self.builder.builder().is_array_type(random as u32) {
                        RefTypeKind::Array
                    } else if self.builder.builder().is_struct_type(random as u32) {
                        RefTypeKind::Struct
                    } else {
                        unreachable!()
                    };
                    self.generate_ref_heap_type(
                        HeapType::index(
                            ModuleTypeIndex { base: TypeIndex { index: random as u32 } },
                            SharedFlag::new(false),
                            kind,
                            Exactness::AnySubtype,
                        ),
                        data,
                        nullability,
                    );
                } else {
                    self.generate_ref_heap_type(WASM_I31_REF.to_heap_type(), data, nullability);
                }
                return;
            }
            generic_kind::FUNC => {
                let mut random = rt::rem(data.get_u8() as usize, self.functions.size().wrapping_add(1)) as u32;
                // Try generating one of the alternatives
                // and continue to the rest of the methods in case it fails.
                if random as usize >= self.functions.size() {
                    if self.generate_one_of_member::<12>(ALTERNATIVES_FUNC_ANY.p(), type_, data, nullability) {
                        return;
                    }
                    random = rt::rem(data.get_u8() as usize, self.functions.size()) as u32;
                }
                let signature_index = *self.functions.index(random as usize);
                rt::dcheck!(self.builder.builder().is_signature_module_type_index(signature_index));
                self.generate_ref_heap_type(
                    HeapType::index(
                        signature_index,
                        SharedFlag::new(false),
                        RefTypeKind::Function,
                        Exactness::AnySubtype,
                    ),
                    data,
                    nullability,
                );
                return;
            }
            generic_kind::I31 => {
                // Try generating one of the alternatives
                // and continue to the rest of the methods in case it fails.
                if data.get_bool()
                    && self.generate_one_of_member::<12>(ALTERNATIVES_OTHER.p(), type_, data, nullability)
                {
                    return;
                }
                self.generate_value_type(WASM_I32.to_value_type(), data);
                self.builder.emit_with_prefix(EXPR_REF_I31);
                return;
            }
            generic_kind::EXN => {
                // TODO(manoskouk): Can we somehow come up with a nontrivial exnref?
                self.ref_null(type_, data);
                if matches!(nullability, Nullability::NonNullable) {
                    self.builder.emit(EXPR_REF_AS_NON_NULL);
                }
                return;
            }
            generic_kind::EXTERN
            | generic_kind::NO_EXTERN
            | generic_kind::NO_FUNC
            | generic_kind::NONE
            | generic_kind::NO_EXN
            | generic_kind::NO_CONT => {
                if on == generic_kind::EXTERN {
                    let choice = data.get_u8();
                    if choice < 25 {
                        // ~10% chance of extern.convert_any.
                        self.generate_ref_heap_type(WASM_ANY_REF.to_heap_type(), data, Nullability::Nullable);
                        self.builder.emit_with_prefix(EXPR_EXTERN_CONVERT_ANY);
                        if matches!(nullability, Nullability::NonNullable) {
                            self.builder.emit(EXPR_REF_AS_NON_NULL);
                        }
                        return;
                    }
                    // ~80% chance of string.
                    if choice < 230 && self.options.generate_wasm_gc() {
                        let subchoice = (choice as i32 % 7) as u8;
                        match subchoice {
                            0 => {
                                self.string_cast(data);
                                return;
                            }
                            1 => {
                                self.string_fromcharcode(data);
                                return;
                            }
                            2 => {
                                self.string_fromcodepoint(data);
                                return;
                            }
                            3 => {
                                self.string_concat(data);
                                return;
                            }
                            4 => {
                                self.string_substring(data);
                                return;
                            }
                            5 => {
                                self.string_fromcharcodearray(data);
                                return;
                            }
                            6 => {
                                self.string_fromutf8array(data);
                                return;
                            }
                            _ => {}
                        }
                    }
                    // ~10% chance of fallthrough.
                }
                self.ref_null(type_, data);
                if matches!(nullability, Nullability::NonNullable) {
                    self.builder.emit(EXPR_REF_AS_NON_NULL);
                }
                return;
            }
            generic_kind::CONT
            | generic_kind::STRING
            | generic_kind::STRING_VIEW_WTF8
            | generic_kind::STRING_VIEW_WTF16
            | generic_kind::STRING_VIEW_ITER
            | generic_kind::WAITQUEUE
            | generic_kind::NO_WAITQUEUE => {
                unimplemented!();
            }
            generic_kind::VOID | generic_kind::TOP | generic_kind::BOTTOM | generic_kind::EXTERN_STRING => {}
            _ => {}
        }
        unreachable!()
    }
}

pub static ALTERNATIVES_INDEXED_TYPE: rt::Const<array<rt::MemberFn, 15>> = rt::Const::new(array::<rt::MemberFn, 15> {
    __elems: [
        rt::MemberFn::new(BodyGen::get_local_ref_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, u8) -> bool),
        rt::MemberFn::new(BodyGen::array_get_ref_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, u8) -> bool),
        rt::MemberFn::new(
            BodyGen::array_atomic_get_ref_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, u8) -> bool,
        ),
        rt::MemberFn::new(
            BodyGen::array_atomic_rmw_xchg_ref_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, u8) -> bool,
        ),
        rt::MemberFn::new(
            BodyGen::array_atomic_rmw_cmpxchg_ref_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, u8) -> bool,
        ),
        rt::MemberFn::new(BodyGen::struct_get_ref_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, u8) -> bool),
        rt::MemberFn::new(
            BodyGen::struct_atomic_get_ref_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, u8) -> bool,
        ),
        rt::MemberFn::new(
            BodyGen::struct_atomic_rmw_xchg_ref_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, u8) -> bool,
        ),
        rt::MemberFn::new(
            BodyGen::struct_atomic_rmw_cmpxchg_ref_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, u8) -> bool,
        ),
        rt::MemberFn::new(BodyGen::ref_cast_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, u8) -> bool),
        rt::MemberFn::new(BodyGen::ref_cast_desc_eq_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, u8) -> bool),
        rt::MemberFn::new(BodyGen::ref_get_desc_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, u8) -> bool),
        rt::MemberFn::new(BodyGen::ref_as_non_null_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, u8) -> bool),
        rt::MemberFn::new(BodyGen::new_object_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, u8) -> bool),
        rt::MemberFn::new(BodyGen::br_on_cast_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, u8) -> bool),
    ],
});

pub static ALTERNATIVES_FUNC_ANY: rt::Const<array<rt::MemberFn, 12>> = rt::Const::new(array::<rt::MemberFn, 12> {
    __elems: [
        rt::MemberFn::new(BodyGen::table_get_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, u8) -> bool),
        rt::MemberFn::new(BodyGen::get_local_ref_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, u8) -> bool),
        rt::MemberFn::new(BodyGen::array_get_ref_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, u8) -> bool),
        rt::MemberFn::new(
            BodyGen::array_atomic_get_ref_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, u8) -> bool,
        ),
        rt::MemberFn::new(
            BodyGen::array_atomic_rmw_xchg_ref_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, u8) -> bool,
        ),
        rt::MemberFn::new(BodyGen::struct_get_ref_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, u8) -> bool),
        rt::MemberFn::new(
            BodyGen::struct_atomic_get_ref_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, u8) -> bool,
        ),
        rt::MemberFn::new(
            BodyGen::struct_atomic_rmw_xchg_ref_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, u8) -> bool,
        ),
        rt::MemberFn::new(BodyGen::ref_cast_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, u8) -> bool),
        rt::MemberFn::new(
            BodyGen::any_convert_extern_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, u8) -> bool,
        ),
        rt::MemberFn::new(BodyGen::ref_as_non_null_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, u8) -> bool),
        rt::MemberFn::new(BodyGen::br_on_cast_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, u8) -> bool),
    ],
});

pub static ALTERNATIVES_OTHER: rt::Const<array<rt::MemberFn, 12>> = rt::Const::new(array::<rt::MemberFn, 12> {
    __elems: [
        rt::MemberFn::new(BodyGen::array_get_ref_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, u8) -> bool),
        rt::MemberFn::new(
            BodyGen::array_atomic_get_ref_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, u8) -> bool,
        ),
        rt::MemberFn::new(
            BodyGen::array_atomic_rmw_xchg_ref_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, u8) -> bool,
        ),
        rt::MemberFn::new(
            BodyGen::array_atomic_rmw_cmpxchg_ref_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, u8) -> bool,
        ),
        rt::MemberFn::new(BodyGen::get_local_ref_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, u8) -> bool),
        rt::MemberFn::new(BodyGen::struct_get_ref_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, u8) -> bool),
        rt::MemberFn::new(
            BodyGen::struct_atomic_get_ref_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, u8) -> bool,
        ),
        rt::MemberFn::new(
            BodyGen::struct_atomic_rmw_xchg_ref_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, u8) -> bool,
        ),
        rt::MemberFn::new(
            BodyGen::struct_atomic_rmw_cmpxchg_ref_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, u8) -> bool,
        ),
        rt::MemberFn::new(BodyGen::ref_cast_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, u8) -> bool),
        rt::MemberFn::new(BodyGen::ref_as_non_null_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, u8) -> bool),
        rt::MemberFn::new(BodyGen::br_on_cast_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, u8) -> bool),
    ],
});

impl BodyGen {
    #[inline]
    pub unsafe fn generate_ref(&self, data: Ptr<DataRange>) {
        let type_ = *TOP_TYPES.p().cast::<HeapType>().add(data.get_u8() as usize % rt::len(TOP_TYPES.p()));
        self.generate_ref_heap_type(type_, data, Nullability::Nullable);
    }
}

pub static TOP_TYPES: rt::Const<[HeapType; 3]> = rt::Const::new([
    HeapType { base: ValueTypeBase { bit_field: 5653 } },
    HeapType { base: ValueTypeBase { bit_field: 5189 } },
    HeapType { base: ValueTypeBase { bit_field: 6149 } },
]);

impl BodyGen {
    #[inline]
    pub unsafe fn generate_types(&self, ret: Ptr<vector<ValueType, allocator<ValueType>>>, data: Ptr<DataRange>) {
        generate_types(
            ret,
            self.options,
            data,
            self.function_types.size().wrapping_add(self.structs.size()).wrapping_add(self.arrays.size()) as u32,
        );
    }

    #[inline]
    pub unsafe fn generate_value_type_vector(&self, types: Vector<ValueType>, data: Ptr<DataRange>) {
        // Maybe emit a multi-value block with the expected return type. Use a
        // non-default value to indicate block generation to avoid recursion when we
        // reach the end of the data.
        let generate_block = data.get_u8() as i32 % 32 == 1;
        if generate_block {
            let _rec_scope = rt::scoped(GeneratorRecursionScope::new(self.p()));
            if !self.recursion_limit_reached() {
                rt::object!(vector<ValueType, allocator<ValueType>>, mut param_types = self.generate_types(data));
                let mut i: usize = 0;
                while i < param_types.size() {
                    self.types_fixer.fixup_value_type(param_types.index_mut(i));
                    i += 1;
                }
                self.generate_value_type_vector(vector_of(param_types.p()).to_vector(), data);
                self.any_block(vector_of(param_types.p()).to_vector(), types, data);
                return;
            }
        }
        if types.size() == 0 {
            self.generate_value_type(WASM_VOID.to_value_type(), data);
            return;
        }
        if types.size() == 1 {
            self.generate_value_type(*types.index(0), data);
            return;
        }
        // Split the types in two halves and recursively generate each half.
        // Each half is non empty to ensure termination.
        let split_index = types.size() / 2;
        let lower_half = types.sub_vector(0, split_index);
        let upper_half = types.sub_vector(split_index, types.size());
        rt::local!(DataRange, mut first_range = data.split());
        self.generate_value_type_vector(lower_half, first_range.p());
        self.generate_value_type_vector(upper_half, data);
    }

    #[inline]
    pub unsafe fn generate_value_type_base(&self, types: initializer_list<ValueTypeBase>, data: Ptr<DataRange>) {
        let cast_types = vector_of_with_size::<ValueType>(types.begin().cast(), types.size());
        self.generate_value_type_vector(cast_types, data);
    }

    #[inline]
    pub unsafe fn consume(&self, type_: ValueType) {
        // Try to store the value in a local if there is a local with the same
        // type. TODO(14034): For reference types a local with a super type
        // would also be fine.
        let num_params = self.builder.signature().parameter_count();
        let mut local_offset: u32 = 0;
        while (local_offset as usize) < self.locals.size() {
            if (*self.locals.index_mut(local_offset as usize)).eq(type_) {
                let local_index = local_offset.wrapping_add(num_params as u32);
                self.builder.emit_with_u32_v_u32(EXPR_LOCAL_SET, local_index);
                return;
            }
            local_offset = local_offset.wrapping_add(1);
        }
        let mut param_index: u32 = 0;
        while (param_index as usize) < num_params {
            if self.builder.signature().get_param(param_index as usize).eq(type_) {
                self.builder.emit_with_u32_v_u32(EXPR_LOCAL_SET, param_index);
                return;
            }
            param_index = param_index.wrapping_add(1);
        }
        // No opportunity found to use the value, so just drop it.
        self.builder.emit(EXPR_DROP);
    }

    /// Emit code to match an arbitrary signature.
    /// TODO(11954): Add the missing reference type conversion/upcasting.
    #[inline]
    pub unsafe fn consume_and_generate(
        &self,
        param_types: Vector<ValueType>,
        return_types: Vector<ValueType>,
        data: Ptr<DataRange>,
    ) {
        // This numeric conversion logic consists of picking exactly one
        // index in the return values and dropping all the values that come
        // before that index. Then we convert the value from that index to the
        // wanted type. If we don't find any value we generate it.
        let primitive = |t: ValueType| match t.kind() {
            ValueKind::I32 | ValueKind::I64 | ValueKind::F32 | ValueKind::F64 => true,
            _ => false,
        };
        if return_types.size() == 0 || param_types.size() == 0 || !primitive(*return_types.index(0)) {
            let range = reversed(param_types);
            let begin = range.begin_2();
            let end = range.end_2();
            while ne(begin, end) {
                let type_ = *begin.deref();
                self.consume(type_);
                begin.inc();
            }
            self.generate_value_type_vector(return_types, data);
            return;
        }
        let mut bottom_primitives: i32 = 0;
        while param_types.size() as i32 > bottom_primitives && primitive(*param_types.index(bottom_primitives as usize))
        {
            bottom_primitives += 1;
        }
        let return_index: i32 = if bottom_primitives > 0 { data.get_u8() as i32 % bottom_primitives } else { -1 };
        let mut i = param_types.size().wrapping_sub(1) as i32;
        while i > return_index {
            self.consume(*param_types.index(i as usize));
            i -= 1;
        }
        let mut i = return_index;
        while i > 0 {
            self.convert(*param_types.index(i as usize), *param_types.index((i - 1) as usize));
            self.builder.emit_i32_const(0);
            self.builder.emit(EXPR_SELECT);
            i -= 1;
        }
        // DCHECK(!return_types.empty());
        if return_index >= 0 {
            self.convert(*param_types.index(0), *return_types.index(0));
            self.generate_value_type_vector(return_types.add(1), data);
        } else {
            self.generate_value_type_vector(return_types, data);
        }
    }

    #[inline]
    pub unsafe fn initialize_non_defaultable_locals(&self, data: Ptr<DataRange>) {
        let mut i: u32 = 0;
        while (i as usize) < self.locals.size() {
            if !self.locals.index_mut(i as usize).is_defaultable() {
                self.generate_ref_heap_type(
                    self.locals.index_mut(i as usize).heap_type(),
                    data,
                    Nullability::NonNullable,
                );
                self.builder.emit_with_u32_v_u32(
                    EXPR_LOCAL_SET,
                    i.wrapping_add(self.builder.signature().parameter_count() as u32),
                );
            }
            i = i.wrapping_add(1);
        }
        self.m().locals_initialized = true;
    }

    #[inline]
    pub unsafe fn recursion_limit_reached(&self) -> bool { self.recursion_depth >= MAX_RECURSION_DEPTH }
}

impl rt::Destroy for BodyGen {
    #[inline(always)]
    unsafe fn destroy(this: *mut BodyGen) { BodyGen::destroy(&*this) }
}

rt::forward!(GeneratorRecursionScope as NewWithZone<Ptr<BodyGen>, false, (), (), (), false>: new(gen_: Ptr<BodyGen>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleGen {
    pub zone: Ptr<Zone>,
    pub options: WasmModuleGenerationOptions,
    pub builder: Ptr<WasmModuleBuilder>,
    pub module_range: Ptr<DataRange>,
    pub num_functions: i32,
    pub num_structs: i32,
    pub num_arrays: i32,
    /// This will be set to {num_functions + num_structs + num_arrays}, IOW
    /// it's the number of types that were generated intentionally up front.
    /// It does not include types that were added on demand later, e.g. for
    /// imports, blocks, and exceptions.
    /// Notably, all signatures up to this index are used by at least one function.
    pub num_types: i32,
    pub imports: Ptr<vector<ExportData, allocator<ExportData>>>,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SigKind {
    FunctionSig,
    ExceptionSig,
}

impl ModuleGen {
    #[inline]
    pub unsafe fn new(
        zone: Ptr<Zone>,
        options: WasmModuleGenerationOptions,
        fn_: Ptr<WasmModuleBuilder>,
        module_range: Ptr<DataRange>,
        num_functions: i32,
        num_structs: i32,
        num_arrays: i32,
        num_signatures: i32,
    ) -> Self {
        Self {
            zone,
            options,
            builder: fn_,
            module_range,
            num_functions,
            num_structs,
            num_arrays,
            num_types: num_signatures.wrapping_add(num_structs).wrapping_add(num_arrays),
            imports: Ptr::null(),
        }
    }

    /// Generates and adds random number of memories.
    #[inline]
    pub unsafe fn generate_random_memories(&self) {
        let num_memories: i32 = 1 + self.module_range.get_u8() as i32 % MAX_MEMORIES;
        for _ in 0..num_memories {
            let random_byte = self.module_range.get_u8();
            let mem64 = (random_byte & 1) != 0;
            let has_maximum = (random_byte & 2) != 0;
            const { assert!(V8_MAX_WASM_MEMORY64_PAGES <= MAX_UINT32 as usize) };
            let max_supported_pages: u32 = if mem64 { max_mem64_pages() } else { max_mem32_pages() };
            let mut min_pages = self.module_range.get_u8() as u32;
            if min_pages >= 128 {
                // With a 50% chance, choose a very small number of pages.
                // This allows the differential fuzzing to compare the entire memory
                // ranges without decreasing the performance of the fuzzing too much.
                min_pages = min_pages % 10 + 1;
            } else if min_pages == 127 {
                // With a 1/256 chance, choose a potentially very large number of pages.
                min_pages = rt::rem(self.module_range.get_pseudo_random::<4>(), max_supported_pages.wrapping_add(1));
            }
            if has_maximum {
                let max_pages =
                    min_pages.max(rt::rem(self.module_range.get_u32(), max_supported_pages.wrapping_add(1)));
                if mem64 {
                    self.builder.add_memory64_with_max_pages(min_pages, max_pages);
                } else {
                    self.builder.add_memory_with_max_pages(min_pages, max_pages);
                }
            } else if mem64 {
                self.builder.add_memory64(min_pages);
            } else {
                self.builder.add_memory(min_pages);
            }
        }
    }

    /// Puts the types into random recursive groups.
    #[inline]
    pub unsafe fn generate_random_recursive_groups(&self, ret: Ptr<MapU8>) {
        // (Type_index -> end of explicit rec group).
        ret.construct();
        let _explicit_rec_groups = rt::guard(ret);
        // Exclude types that have already been defined. They should be in
        // legacy/singleton recgroups.
        let mut current_type_index = self.builder.num_types() as u8;
        while (current_type_index as i32) < self.num_types {
            // First, pick a random start for the next group. We allow it to be
            // beyond the end of types (i.e., we add no further recursive groups).
            // Recgroups are more interesting than non-recgroups, so in 50% of cases
            // we want a recgroup to start right away.
            let mut diceroll = self.module_range.get_u8();
            let group_start: u8 = if diceroll < 128 {
                current_type_index
            } else {
                (rt::rem(diceroll as i32, self.num_types.wrapping_sub(current_type_index as i32).wrapping_add(1)) as u8)
                    .wrapping_add(current_type_index)
            };
            rt::dcheck!(group_start >= current_type_index);
            current_type_index = group_start;
            if (group_start as i32) < self.num_types {
                // If we did not reach the end of the types, pick a random group size.
                // We generate rather few types, and recgroups with some number of
                // types in them are more interesting, so in 50% of cases we want the
                // recgroup to extend all the way to the end.
                diceroll = self.module_range.get_u8();
                let group_size: u8 = if diceroll < 128 {
                    (self.num_types as u8).wrapping_sub(group_start)
                } else {
                    rt::rem(diceroll as i32, self.num_types.wrapping_sub(group_start as i32)).wrapping_add(1) as u8
                };
                rt::dcheck!(group_start as i32 + group_size as i32 <= self.num_types);
                let mut i = group_start;
                while (i as i32) < group_start as i32 + group_size as i32 {
                    ret.emplace::<Ptr<u8>, i32, _, TreeNodeU8, ()>(
                        i.p(),
                        Ptr::to(&mut (group_start as i32 + group_size as i32 - 1)),
                    );
                    i = i.wrapping_add(1);
                }
                self.builder.add_recursive_type_group(group_start as u32, group_size as u32);
                current_type_index = current_type_index.wrapping_add(group_size);
            }
        }
        core::mem::forget(_explicit_rec_groups);
    }

    /// Generates and adds random struct types.
    #[inline]
    pub unsafe fn generate_random_structs(
        &self,
        explicit_rec_groups: Ptr<MapU8>,
        struct_types: Ptr<vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>>,
    ) {
        let mut current_type_index = self.builder.num_types() as u8;
        let last_struct_type_index = current_type_index.wrapping_add(self.num_structs as u8);
        let mut is_descriptor_for = NO_TYPE;
        let mut parent_descriptor = NO_TYPE;
        while current_type_index < last_struct_type_index {
            let is_descriptor = !is_descriptor_for.eq(NO_TYPE);
            let mut next_parent_descriptor = NO_TYPE;
            let rec_group = explicit_rec_groups.find_2(current_type_index.p());
            let current_rec_group_end: u8 = if map::ne_tree_const_iterator(rec_group, explicit_rec_groups.end_4()) {
                rec_group.arrow().second
            } else {
                current_type_index
            };
            // Be frugal: only consume one byte of randomness for multiple decisions.
            // We only use two bits for the number of fields (so technically we
            // won't even reach 4 fields in one go, but subtypes will).
            const { assert!(MAX_STRUCT_FIELDS <= 4) };
            let config = self.module_range.get_u8();
            let mut is_final = (config & 3) == 0; // Bits 0-1
            let have_supertype = (config & 4) != 0; // Bit 2
            let mut have_descriptor = (config & 8) != 0; // Bit 3
            let mut num_fields = ((config as i32 >> 4) & 3) as u8; // Bits 4-5
            let mut maybe_supertype = ((config as i32 >> 6) & 3) as u8; // Bits 6-7
            let mut supertype = NO_SUPER_TYPE;
            let existing_struct_types = struct_types.size() as u32;
            if is_descriptor {
                // Supertypes of descriptors must be descriptors themselves. We ensure
                // that by passing it along instead of picking it randomly.
                supertype = parent_descriptor;
                // It'd be nice to support descriptors that have descriptors themselves,
                // but this fuzzer is currently too limited for that: in particular,
                // {can_have_descriptor} would need to look more than one type ahead,
                // or the pre-selected number of structs would need to be allowed to
                // be exceeded.
                have_descriptor = false;
                // Described and descriptor types must have matching finality.
                is_final = self.builder.get_type_unsafe(is_descriptor_for).is_final;
            } else if existing_struct_types > 0 && have_supertype {
                supertype = *struct_types.index_mut((maybe_supertype as u32 % existing_struct_types) as usize);
                // A non-descriptor type can't inherit from a descriptor. Fix that
                // if necessary by going back. Due to the way we generate descriptor
                // types here, we know that there's always a non-descriptor right
                // before a descriptor.
                if self.builder.get_type_unsafe(supertype).is_descriptor() {
                    rt::dcheck!(maybe_supertype > 0);
                    maybe_supertype = maybe_supertype.wrapping_sub(1);
                    supertype = *struct_types.index_mut((maybe_supertype as u32 % existing_struct_types) as usize);
                }
                // If the chosen supertype is final, it can't be a supertype.
                if self.builder.get_type_unsafe(supertype).is_final {
                    supertype = NO_SUPER_TYPE;
                }
            }
            // Can't have a descriptor if this is the last type in the recgroup or
            // the last struct type, or if the chosen supertype has no descriptor.
            let can_have_descriptor = V8_FLAGS.wasm_custom_descriptors.to_value()
                && current_type_index != current_rec_group_end
                && (current_type_index as i32) < last_struct_type_index as i32 - 1
                && (supertype.eq(NO_SUPER_TYPE) || self.builder.get_type_unsafe(supertype).has_descriptor());
            have_descriptor = have_descriptor && can_have_descriptor;
            'once: {
                if supertype.eq(NO_SUPER_TYPE) {
                    break 'once;
                }
                let supertype_def = self.builder.get_type_unsafe(supertype);
                // If the chosen supertype has a descriptor, this type must have one
                // too, otherwise that can't be the supertype.
                if supertype_def.has_descriptor() {
                    if can_have_descriptor {
                        have_descriptor = true;
                        // We'll generate the descriptor in the next loop iteration.
                        next_parent_descriptor = supertype_def.descriptor;
                    } else {
                        supertype = NO_SUPER_TYPE;
                        break 'once;
                    }
                }
                num_fields = num_fields
                    .wrapping_add(self.builder.get_struct_type_module_type_index(supertype).field_count() as u8);
            }
            // TODO(42204563): Add support for shared structs.
            let struct_builder = BuilderImpl::<StructType, ValueType, Zone>::new(
                self.zone,
                num_fields as u32,
                is_descriptor,
                SharedFlag::new(false),
            );
            // Add all fields from super type.
            let mut field_index: u32 = 0;
            if !supertype.eq(NO_SUPER_TYPE) {
                let parent = self.builder.get_struct_type_module_type_index(supertype);
                while field_index < parent.field_count() {
                    // TODO(14034): This could also be any sub type of the supertype's
                    // element type.
                    struct_builder.add_field(parent.field(field_index), parent.mutability(field_index), 0);
                    field_index += 1;
                }
            }
            while field_index < num_fields as u32 {
                // Notes:
                // - We allow a type to only have non-nullable fields of types that
                //   are defined earlier. This way we avoid infinite non-nullable
                //   constructions. Also relevant for arrays and functions.
                //   If the current type is a descriptor, "defined earlier" means
                //   "defined before the type being described".
                // - On the other hand, nullable fields can be picked up to the end of
                //   the current recursive group.
                // - We exclude the non-nullable generic types arrayref, anyref,
                //   structref, eqref and externref from the fields of structs and
                //   arrays. This is so that generate_init_expr has a way to break a
                //   recursion between a struct/array field and those types
                //   ((ref extern) gets materialized through (ref any)).
                let mut max_non_nullable_type = current_type_index;
                if is_descriptor {
                    max_non_nullable_type = max_non_nullable_type.wrapping_sub(1);
                }
                let type_ = get_value_type_helper(
                    self.options,
                    self.module_range,
                    (current_rec_group_end as u32).wrapping_add(1),
                    max_non_nullable_type as u32,
                    IncludeNumericTypes::IncludeNumericTypes,
                    IncludePackedTypes::IncludePackedTypes,
                    IncludeAllGenerics::ExcludeSomeGenerics,
                    IncludeS128::IncludeS128,
                );
                let mutability = self.module_range.get_bool();
                struct_builder.add_field(type_, mutability, 0);
                field_index += 1;
            }
            let struct_fuz = struct_builder.build(ComputeOffsets::ComputeOffsets);
            let index = self.builder.add_struct_type(struct_fuz, is_final, supertype);
            rt::dcheck!(index.index == current_type_index as u32);
            struct_types.push_back_copy(index);
            if have_descriptor {
                self.builder.get_type_unsafe(index).m().descriptor =
                    ModuleTypeIndex { base: TypeIndex { index: index.index.wrapping_add(1) } };
            }
            if is_descriptor {
                self.builder.get_type_unsafe(index).m().describes = is_descriptor_for;
            }
            // Pass along required information to the next iteration, which will
            // generate the descriptor if we decided to have one.
            is_descriptor_for = if have_descriptor { index } else { NO_TYPE };
            parent_descriptor = next_parent_descriptor;
            current_type_index = current_type_index.wrapping_add(1);
        }
    }

    /// Creates and adds random array types.
    #[inline]
    pub unsafe fn generate_random_arrays(
        &self,
        explicit_rec_groups: Ptr<MapU8>,
        array_types: Ptr<vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>>,
    ) {
        let first_array_type_index = self.builder.num_types() as u32;
        let mut current_type_index = first_array_type_index as u8;
        while (current_type_index as i32) < self.num_structs.wrapping_add(self.num_arrays) {
            let rec_group = explicit_rec_groups.find_2(current_type_index.p());
            let current_rec_group_end: u8 = if map::ne_tree_const_iterator(rec_group, explicit_rec_groups.end_4()) {
                rec_group.arrow().second
            } else {
                current_type_index
            };
            let mut type_ = get_value_type_helper(
                self.options,
                self.module_range,
                (current_rec_group_end as u32).wrapping_add(1),
                current_type_index as u32,
                IncludeNumericTypes::IncludeNumericTypes,
                IncludePackedTypes::IncludePackedTypes,
                IncludeAllGenerics::ExcludeSomeGenerics,
                IncludeS128::IncludeS128,
            );
            let mut supertype = NO_SUPER_TYPE;
            if current_type_index as u32 > first_array_type_index && self.module_range.get_bool() {
                // Do not include the default array types, because they are final.
                let existing_array_types = current_type_index.wrapping_sub(first_array_type_index as u8);
                supertype = ModuleTypeIndex {
                    base: TypeIndex {
                        index: first_array_type_index
                            .wrapping_add(
                                rt::rem(self.module_range.get_u8() as i32, existing_array_types as i32) as u32
                            ),
                    },
                };
                // TODO(14034): This could also be any sub type of the supertype's
                // element type.
                type_ = self.builder.get_array_type_module_type_index(supertype).element_type();
            }
            let array_fuz = self.zone.make(ArrayType::new(type_, true, SharedFlag::new(false)));
            // TODO(14034): Generate some final types too.
            let index = self.builder.add_array_type(array_fuz, false, supertype);
            array_types.push_back_copy(index);
            current_type_index = current_type_index.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn generate_sig(&self, sig_kind: SigKind, num_types: i32) -> Ptr<FunctionSig> {
        // Generate enough parameters to spill some to the stack.
        let num_params = self.module_range.get_u8() as i32 % (MAX_PARAMETERS + 1);
        let num_returns: i32 = if matches!(sig_kind, SigKind::FunctionSig) {
            self.module_range.get_u8() as i32 % (MAX_RETURNS + 1)
        } else {
            0
        };
        let builder =
            SignatureBuilder::<FunctionSig, ValueType>::new(self.zone, num_returns as usize, num_params as usize);
        for _ in 0..num_returns {
            builder.add_return(get_value_type(self.options, self.module_range, num_types as u32));
        }
        for _ in 0..num_params {
            builder.add_param(get_value_type(self.options, self.module_range, num_types as u32));
        }
        builder.get()
    }

    /// Creates and adds random function signatures.
    #[inline]
    pub unsafe fn generate_random_function_sigs(
        &self,
        explicit_rec_groups: Ptr<MapU8>,
        function_signatures: Ptr<vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>>,
        is_final: bool,
        reference_existing_types: bool,
    ) {
        // Recursive groups consist of recursive types that came with the wasm_gc
        // proposal.
        // DCHECK_IMPLIES(!options.generate_wasm_gc(), explicit_rec_groups.empty());
        let mut current_type_index = self.builder.num_types() as u8;
        while (current_type_index as i32) < self.num_types {
            let rec_group = explicit_rec_groups.find_2(current_type_index.p());
            let current_rec_group_end: u8 = if map::ne_tree_const_iterator(rec_group, explicit_rec_groups.end_4()) {
                rec_group.arrow().second
            } else {
                current_type_index
            };
            let sig = self.generate_sig(
                SigKind::FunctionSig,
                if reference_existing_types { current_rec_group_end as i32 + 1 } else { 0 },
            );
            let signature_index = self.builder.force_add_signature(sig, is_final, NO_SUPER_TYPE);
            function_signatures.push_back_copy(signature_index);
            current_type_index = current_type_index.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn generate_random_exceptions(&self, num_exceptions: i32) {
        for _ in 0..num_exceptions {
            let sig = self.generate_sig(SigKind::ExceptionSig, self.num_types);
            self.builder.add_tag(sig);
        }
    }

    #[inline]
    pub unsafe fn add_imported_functions(&self, imports: Ptr<vector<ExportData, allocator<ExportData>>>) {
        let is_final = true;
        for import in rt::each(imports.begin_mut().__i, imports.end_mut().__i) {
            import.m().sig_index = self.builder.force_add_signature(import.sig, is_final, NO_SUPER_TYPE);
            let mut encoding = ImportEncoding::Regular;
            if V8_FLAGS.wasm_compact_imports.to_value() {
                match self.module_range.get_u8() as i32 % 3 {
                    0 => {
                        encoding = ImportEncoding::CompactByModule;
                    }
                    1 => {
                        encoding = ImportEncoding::CompactByModuleAndType;
                    }
                    2 => {
                        encoding = ImportEncoding::Regular;
                    }
                    _ => {}
                }
            }
            let index = self.builder.add_import_function_sig(
                import.name.to_basic_string_view(),
                import.sig,
                import.module_name.to_basic_string_view(),
                /* force_new_sig= */ false,
                encoding,
            );
            import.m().index = index;
        }
        self.m().imports = imports;
    }

    /// Adds the "wasm:js-string" imports to the module.
    #[inline]
    pub unsafe fn add_imported_string_imports(&self) -> StringImports {
        let mut strings = rt::room!(StringImports);
        strings.array_i8 = ARRAY_I8;
        strings.array_i16 = ARRAY_I16;
        // Shorthands: "r" = nullable "externref",
        // "e" = non-nullable "ref extern".
        // The signatures of compile-time imports must be defined in singleton
        // recgroups, so we can't allow them to get deduplicated against existing
        // signatures that might be in nontrivial recgroups. However, compile-time
        // imports with identical signatures can share the same singleton-recgroup
        // signature, which also enables compact imports by module and type (0x7E).
        let sig_e_r = self.builder.force_add_signature(SIG_E_R.p(), IS_FINAL, NO_SUPER_TYPE);
        let sig_i_r = self.builder.force_add_signature(SIG_I_R.p(), IS_FINAL, NO_SUPER_TYPE);
        let sig_e_i = self.builder.force_add_signature(SIG_E_I.p(), IS_FINAL, NO_SUPER_TYPE);
        let sig_i_ri = self.builder.force_add_signature(SIG_I_RI.p(), IS_FINAL, NO_SUPER_TYPE);
        let sig_e_rr = self.builder.force_add_signature(SIG_E_RR.p(), IS_FINAL, NO_SUPER_TYPE);
        let sig_e_rii = self.builder.force_add_signature(SIG_E_RII.p(), IS_FINAL, NO_SUPER_TYPE);
        let sig_i_rr = self.builder.force_add_signature(SIG_I_RR.p(), IS_FINAL, NO_SUPER_TYPE);
        let sig_from_a16 = self.builder.force_add_signature(SIG_FROM_A16.p(), IS_FINAL, NO_SUPER_TYPE);
        let sig_into_a16 = self.builder.force_add_signature(SIG_INTO_A16.p(), IS_FINAL, NO_SUPER_TYPE);
        let sig_into_a8 = self.builder.force_add_signature(SIG_INTO_A8.p(), IS_FINAL, NO_SUPER_TYPE);
        let sig_to_a8 = self.builder.force_add_signature(SIG_TO_A8.p(), IS_FINAL, NO_SUPER_TYPE);
        let sig_from_a8 = self.builder.force_add_signature(SIG_FROM_A8.p(), IS_FINAL, NO_SUPER_TYPE);
        let compact_mode =
            if V8_FLAGS.wasm_compact_imports.to_value() { self.module_range.get_u8() as i32 % 4 } else { 4i32 } as u8;
        let pick_encoding = move |shares_sig_with_neighbor: bool| match compact_mode {
            0 => {
                if shares_sig_with_neighbor {
                    ImportEncoding::CompactByModuleAndType
                } else {
                    ImportEncoding::CompactByModule
                }
            }
            1 => ImportEncoding::CompactByModule,
            2 => ImportEncoding::CompactByModuleAndType,
            3 => {
                if shares_sig_with_neighbor {
                    return ImportEncoding::CompactByModuleAndType;
                }
                ImportEncoding::Regular
            }
            _ => ImportEncoding::Regular,
        };
        strings.cast = self.builder.add_import(string_view::of(c"cast"), sig_e_r, *JS_STRING.p(), pick_encoding(false));
        strings.test = self.builder.add_import(string_view::of(c"test"), sig_i_r, *JS_STRING.p(), pick_encoding(false));
        strings.length =
            self.builder.add_import(string_view::of(c"length"), sig_i_r, *JS_STRING.p(), pick_encoding(false));
        strings.from_char_code =
            self.builder.add_import(string_view::of(c"fromCharCode"), sig_e_i, *JS_STRING.p(), pick_encoding(true));
        strings.from_code_point =
            self.builder.add_import(string_view::of(c"fromCodePoint"), sig_e_i, *JS_STRING.p(), pick_encoding(true));
        strings.char_code_at =
            self.builder.add_import(string_view::of(c"charCodeAt"), sig_i_ri, *JS_STRING.p(), pick_encoding(true));
        strings.code_point_at =
            self.builder.add_import(string_view::of(c"codePointAt"), sig_i_ri, *JS_STRING.p(), pick_encoding(true));
        strings.concat =
            self.builder.add_import(string_view::of(c"concat"), sig_e_rr, *JS_STRING.p(), pick_encoding(false));
        strings.substring =
            self.builder.add_import(string_view::of(c"substring"), sig_e_rii, *JS_STRING.p(), pick_encoding(false));
        strings.equals =
            self.builder.add_import(string_view::of(c"equals"), sig_i_rr, *JS_STRING.p(), pick_encoding(true));
        strings.compare =
            self.builder.add_import(string_view::of(c"compare"), sig_i_rr, *JS_STRING.p(), pick_encoding(true));
        strings.from_char_code_array = self.builder.add_import(
            string_view::of(c"fromCharCodeArray"),
            sig_from_a16,
            *JS_STRING.p(),
            pick_encoding(false),
        );
        strings.into_char_code_array = self.builder.add_import(
            string_view::of(c"intoCharCodeArray"),
            sig_into_a16,
            *JS_STRING.p(),
            pick_encoding(false),
        );
        strings.measure_string_as_utf8 = self.builder.add_import(
            string_view::of(c"measureStringAsUTF8"),
            sig_i_r,
            *TEXT_ENCODER.p(),
            pick_encoding(false),
        );
        strings.encode_string_into_utf8_array = self.builder.add_import(
            string_view::of(c"encodeStringIntoUTF8Array"),
            sig_into_a8,
            *TEXT_ENCODER.p(),
            pick_encoding(false),
        );
        strings.encode_string_to_utf8_array = self.builder.add_import(
            string_view::of(c"encodeStringToUTF8Array"),
            sig_to_a8,
            *TEXT_ENCODER.p(),
            pick_encoding(false),
        );
        strings.decode_string_from_utf8_array = self.builder.add_import(
            string_view::of(c"decodeStringFromUTF8Array"),
            sig_from_a8,
            *TEXT_DECODER.p(),
            pick_encoding(false),
        );
        strings
    }
}

pub const ARRAY_I8: ModuleTypeIndex = ModuleTypeIndex { base: TypeIndex { index: 0 } };

pub const ARRAY_I16: ModuleTypeIndex = ModuleTypeIndex { base: TypeIndex { index: 1 } };

pub const REF_EXTERN: ValueType = ValueType { base: ValueTypeBase { bit_field: 6145 } };

pub const EXTERN_REF: ValueType = ValueType { base: ValueTypeBase { bit_field: 6149 } };

pub const ADD_IMPORTED_STRING_IMPORTS_I32: ValueType = ValueType { base: ValueTypeBase { bit_field: 11808 } };

pub const REF_A8: ValueType = ValueType { base: ValueTypeBase { bit_field: 195 } };

pub const REF_NULL_A8: ValueType = ValueType { base: ValueTypeBase { bit_field: 199 } };

pub const REF_NULL_A16: ValueType = ValueType { base: ValueTypeBase { bit_field: 711 } };

/// Shorthands: "r" = nullable "externref",
/// "e" = non-nullable "ref extern".
pub static REPS_E_I: rt::Const<[ValueType; 2]> = rt::Const::new([REF_EXTERN, ADD_IMPORTED_STRING_IMPORTS_I32]);

pub static REPS_E_RR: rt::Const<[ValueType; 3]> = rt::Const::new([REF_EXTERN, EXTERN_REF, EXTERN_REF]);

pub static REPS_E_RII: rt::Const<[ValueType; 4]> =
    rt::Const::new([REF_EXTERN, EXTERN_REF, ADD_IMPORTED_STRING_IMPORTS_I32, ADD_IMPORTED_STRING_IMPORTS_I32]);

pub static REPS_I_RI: rt::Const<[ValueType; 3]> =
    rt::Const::new([ADD_IMPORTED_STRING_IMPORTS_I32, EXTERN_REF, ADD_IMPORTED_STRING_IMPORTS_I32]);

pub static REPS_I_RR: rt::Const<[ValueType; 3]> =
    rt::Const::new([ADD_IMPORTED_STRING_IMPORTS_I32, EXTERN_REF, EXTERN_REF]);

pub static REPS_FROM_A16: rt::Const<[ValueType; 4]> =
    rt::Const::new([REF_EXTERN, REF_NULL_A16, ADD_IMPORTED_STRING_IMPORTS_I32, ADD_IMPORTED_STRING_IMPORTS_I32]);

pub static REPS_FROM_A8: rt::Const<[ValueType; 4]> =
    rt::Const::new([REF_EXTERN, REF_NULL_A8, ADD_IMPORTED_STRING_IMPORTS_I32, ADD_IMPORTED_STRING_IMPORTS_I32]);

pub static REPS_INTO_A16: rt::Const<[ValueType; 4]> =
    rt::Const::new([ADD_IMPORTED_STRING_IMPORTS_I32, EXTERN_REF, REF_NULL_A16, ADD_IMPORTED_STRING_IMPORTS_I32]);

pub static REPS_INTO_A8: rt::Const<[ValueType; 4]> =
    rt::Const::new([ADD_IMPORTED_STRING_IMPORTS_I32, EXTERN_REF, REF_NULL_A8, ADD_IMPORTED_STRING_IMPORTS_I32]);

pub static REPS_TO_A8: rt::Const<[ValueType; 2]> = rt::Const::new([REF_A8, EXTERN_REF]);

pub static SIG_E_I: rt::Const<FunctionSig> =
    rt::Const::new(FunctionSig { return_count: 1, parameter_count: 1, reps: REPS_E_I.p().cast() });

pub static SIG_E_R: rt::Const<FunctionSig> =
    rt::Const::new(FunctionSig { return_count: 1, parameter_count: 1, reps: REPS_E_RR.p().cast() });

pub static SIG_E_RR: rt::Const<FunctionSig> =
    rt::Const::new(FunctionSig { return_count: 1, parameter_count: 2, reps: REPS_E_RR.p().cast() });

pub static SIG_E_RII: rt::Const<FunctionSig> =
    rt::Const::new(FunctionSig { return_count: 1, parameter_count: 3, reps: REPS_E_RII.p().cast() });

pub static SIG_I_R: rt::Const<FunctionSig> =
    rt::Const::new(FunctionSig { return_count: 1, parameter_count: 1, reps: REPS_I_RI.p().cast() });

pub static SIG_I_RI: rt::Const<FunctionSig> =
    rt::Const::new(FunctionSig { return_count: 1, parameter_count: 2, reps: REPS_I_RI.p().cast() });

pub static SIG_I_RR: rt::Const<FunctionSig> =
    rt::Const::new(FunctionSig { return_count: 1, parameter_count: 2, reps: REPS_I_RR.p().cast() });

pub static SIG_FROM_A16: rt::Const<FunctionSig> =
    rt::Const::new(FunctionSig { return_count: 1, parameter_count: 3, reps: REPS_FROM_A16.p().cast() });

pub static SIG_FROM_A8: rt::Const<FunctionSig> =
    rt::Const::new(FunctionSig { return_count: 1, parameter_count: 3, reps: REPS_FROM_A8.p().cast() });

pub static SIG_INTO_A16: rt::Const<FunctionSig> =
    rt::Const::new(FunctionSig { return_count: 1, parameter_count: 3, reps: REPS_INTO_A16.p().cast() });

pub static SIG_INTO_A8: rt::Const<FunctionSig> =
    rt::Const::new(FunctionSig { return_count: 1, parameter_count: 3, reps: REPS_INTO_A8.p().cast() });

pub static SIG_TO_A8: rt::Const<FunctionSig> =
    rt::Const::new(FunctionSig { return_count: 1, parameter_count: 1, reps: REPS_TO_A8.p().cast() });

pub static JS_STRING: rt::Const<string_view> = rt::Const::new(string_view::of(c"wasm:js-string"));

pub static TEXT_DECODER: rt::Const<string_view> = rt::Const::new(string_view::of(c"wasm:text-decoder"));

pub static TEXT_ENCODER: rt::Const<string_view> = rt::Const::new(string_view::of(c"wasm:text-encoder"));

/// The signatures of compile-time imports must be defined in singleton
/// recgroups, so we can't allow them to get deduplicated against existing
/// signatures that might be in nontrivial recgroups. However, compile-time
/// imports with identical signatures can share the same singleton-recgroup
/// signature, which also enables compact imports by module and type (0x7E).
pub const IS_FINAL: bool = true;

impl ModuleGen {
    #[inline]
    pub unsafe fn fixup_type_definitions(&self, fixer: Ptr<TypesFixer>) {
        fixer.init(self.builder);
        let num_types = self.builder.num_types() as u32;
        for i in 0..num_types {
            fixer.fixup_typedef(self.builder.get_type_unsafe(ModuleTypeIndex { base: TypeIndex { index: i } }));
        }
    }

    /// Creates and adds random tables.
    #[inline]
    pub unsafe fn generate_random_tables(
        &self,
        array_types: Ptr<vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>>,
        struct_types: Ptr<vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>>,
        types_fixer: Ptr<TypesFixer>,
    ) {
        let num_tables = self.module_range.get_u8() as i32 % MAX_TABLES + 1;
        let mut are_table64 = self.module_range.get_u8() as i32;
        const { assert!(MAX_TABLES <= 8, "Too many tables. Use more random bits to choose their address type.") };
        let max_table_size = self::max_table_size();
        for i in 0..num_tables {
            let min_size =
                if i == 0 { self.num_functions } else { rt::rem(self.module_range.get_u8() as i32, max_table_size) }
                    as u32;
            let max_size: u32 =
                rt::rem(self.module_range.get_u8() as u32, (max_table_size as u32).wrapping_sub(min_size))
                    .wrapping_add(min_size);
            // Table 0 is always funcref. This guarantees that
            // - call_indirect has at least one funcref table to work with,
            // - we have a place to reference all functions in the program, so they
            //   count as "declared" for ref.func.
            let force_funcref = i == 0;
            let mut type_: ValueType = if force_funcref {
                WASM_FUNC_REF.to_value_type()
            } else {
                get_value_type_helper(
                    self.options,
                    self.module_range,
                    self.num_types as u32,
                    self.num_types as u32,
                    IncludeNumericTypes::ExcludeNumericTypes,
                    IncludePackedTypes::ExcludePackedTypes,
                    IncludeAllGenerics::IncludeAllGenerics,
                    IncludeS128::IncludeS128,
                )
            };
            types_fixer.fixup_value_type(type_.p());
            let use_initializer = !type_.is_defaultable() || self.module_range.get_bool();
            let use_table64 = (are_table64 & 1) != 0;
            are_table64 >>= 1;
            let address_type: AddressType = if use_table64 { AddressType::I64 } else { AddressType::I32 };
            let table_index: u32 = if use_initializer {
                self.builder.add_table_with_max_size_wasm_init_expr(
                    type_,
                    min_size,
                    max_size,
                    generate_init_expr(self.zone, self.module_range, self.builder, type_, struct_types, array_types, 0),
                    address_type,
                )
            } else {
                self.builder.add_table_with_max_size(type_, min_size, max_size, address_type)
            };
            if type_.is_reference_to(generic_kind::FUNC) {
                // For function tables, initialize them with functions from the program.
                // Currently, the fuzzer assumes that every funcref/(ref func) table
                // contains the functions in the program in the order they are defined.
                // TODO(11954): Consider generalizing this.
                let init_expr: WasmInitExpr = if self.builder.is_table64(table_index) {
                    WasmInitExpr::from_isize(0)
                } else {
                    WasmInitExpr::new(0)
                };
                rt::local!(
                    segment = WasmModuleBuilderWasmElemSegment::construct(self.zone, type_, table_index, init_expr)
                );
                for entry_index in 0..min_size as i32 {
                    segment.entries.emplace_back_wasm_elem_segment_entry(
                        Ptr::to(&mut WasmElemSegmentEntryKind::RefFuncEntry),
                        Ptr::to(
                            &mut self
                                .builder
                                .num_imported_functions()
                                .wrapping_add(rt::rem(entry_index, self.num_functions)),
                        ),
                    );
                }
                rt::local!(t, WasmModuleBuilderWasmElemSegment);
                self.builder.add_element_segment({
                    t.construct_move(segment);
                    t
                });
            }
        }
    }

    /// Creates and adds random globals.
    #[inline]
    pub unsafe fn generate_random_globals(
        &self,
        ret: Ptr<TupleValueTypeVector>,
        array_types: Ptr<vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>>,
        struct_types: Ptr<vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>>,
        types_fixer: Ptr<TypesFixer>,
    ) {
        let num_globals = self.module_range.get_u8() as i32 % (MAX_GLOBALS + 1);
        rt::scoped!(vector<ValueType, allocator<ValueType>>, globals = vector::<ValueType, allocator<ValueType>>::new());
        rt::scoped!(vector<u8, allocator<u8>>, mutable_globals = vector::<u8, allocator<u8>>::new());
        globals.reserve(num_globals as usize);
        mutable_globals.reserve(num_globals as usize);
        for i in 0..num_globals {
            let mut type_ = get_value_type(self.options, self.module_range, self.num_types as u32);
            types_fixer.fixup_value_type(type_.p());
            // 1/8 of globals are immutable.
            let mutability = self.module_range.get_u8() as i32 % 8 != 0;
            self.builder.add_global(
                type_,
                mutability,
                generate_init_expr(self.zone, self.module_range, self.builder, type_, struct_types, array_types, 0),
            );
            globals.push_back_copy(type_);
            if mutability {
                mutable_globals.push_back_move(i as u8);
            }
        }
        *ret.m() = TupleValueTypeVector::new(globals.p(), mutable_globals.p());
    }
}

pub unsafe fn generate_struct_new_init_expr(
    zone: Ptr<Zone>,
    range: Ptr<DataRange>,
    builder: Ptr<WasmModuleBuilder>,
    index: ModuleTypeIndex,
    structs: Ptr<vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>>,
    arrays: Ptr<vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>>,
    recursion_depth: u32,
) -> WasmInitExpr {
    let struct_type = builder.get_struct_type_module_type_index(index);
    let use_new_default =
        all_of(struct_type.fields().begin_2(), struct_type.fields().end_2(), |type_: ValueType| type_.is_defaultable())
            && range.get_bool();
    if use_new_default {
        let struct_def = builder.get_type_unsafe(index);
        if struct_def.has_descriptor() {
            let type_ =
                ValueType::ref_module_type_index(struct_def.descriptor, SharedFlag::new(false), RefTypeKind::Struct)
                    .as_exact(Exactness::Exact);
            let descriptor =
                generate_init_expr(zone, range, builder, type_, structs, arrays, recursion_depth.wrapping_add(1));
            return WasmInitExpr::struct_new_default_desc(zone, index, descriptor);
        }
        WasmInitExpr::struct_new_default(index)
    } else {
        let elements = zone.make(ZoneVector::<WasmInitExpr>::new(zone));
        let field_count = struct_type.field_count() as i32;
        for field_index in 0..field_count {
            elements.push_back(Ptr::to(&mut generate_init_expr(
                zone,
                range,
                builder,
                struct_type.field(field_index as u32),
                structs,
                arrays,
                recursion_depth.wrapping_add(1),
            )));
        }
        let struct_def = builder.get_type_unsafe(index);
        if struct_def.has_descriptor() {
            let type_ =
                ValueType::ref_module_type_index(struct_def.descriptor, SharedFlag::new(false), RefTypeKind::Struct)
                    .as_exact(Exactness::Exact);
            elements.push_back(Ptr::to(&mut generate_init_expr(
                zone,
                range,
                builder,
                type_,
                structs,
                arrays,
                recursion_depth.wrapping_add(1),
            )));
            return WasmInitExpr::struct_new_desc(index, elements);
        }
        WasmInitExpr::struct_new(index, elements)
    }
}

pub unsafe fn generate_array_init_expr(
    zone: Ptr<Zone>,
    range: Ptr<DataRange>,
    builder: Ptr<WasmModuleBuilder>,
    index: ModuleTypeIndex,
    structs: Ptr<vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>>,
    arrays: Ptr<vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>>,
    recursion_depth: u32,
) -> WasmInitExpr {
    let max_array_length: i32 = 20;
    let choice = (range.get_u8() as i32 % 3) as u8;
    let element_type = builder.get_array_type_module_type_index(index).element_type();
    if choice == 0 {
        let mut element_count = (range.get_u8() as i32 % max_array_length) as usize;
        if !element_type.is_defaultable() {
            // If the element type is not defaultable, limit the size to 0 or 1
            // to prevent having to create too many such elements on the value
            // stack. (With multiple non-nullable references, this can explode
            // in size very quickly.)
            element_count %= 2;
        }
        let elements = zone.make(ZoneVector::<WasmInitExpr>::new(zone));
        for _ in 0..element_count {
            elements.push_back(Ptr::to(&mut generate_init_expr(
                zone,
                range,
                builder,
                element_type,
                structs,
                arrays,
                recursion_depth.wrapping_add(1),
            )));
        }
        WasmInitExpr::array_new_fixed(index, elements)
    } else if choice == 1 || !element_type.is_defaultable() {
        // TODO(14034): Add other int expressions to length (same below).
        let length = WasmInitExpr::new(range.get_u8() as i32 % max_array_length);
        let init =
            generate_init_expr(zone, range, builder, element_type, structs, arrays, recursion_depth.wrapping_add(1));
        WasmInitExpr::array_new(zone, index, init, length)
    } else {
        let length = WasmInitExpr::new(range.get_u8() as i32 % max_array_length);
        WasmInitExpr::array_new_default(zone, index, length)
    }
}

pub unsafe fn generate_init_expr(
    zone: Ptr<Zone>,
    range: Ptr<DataRange>,
    builder: Ptr<WasmModuleBuilder>,
    type_: ValueType,
    structs: Ptr<vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>>,
    arrays: Ptr<vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>>,
    recursion_depth: u32,
) -> WasmInitExpr {
    let on = type_.kind();
    match on {
        ValueKind::I8 | ValueKind::I16 | ValueKind::I32 => {
            if range.size() == 0 || recursion_depth >= MAX_RECURSION_DEPTH {
                return WasmInitExpr::new(0);
            }
            // 50% to generate a constant, 50% to generate a binary operator.
            let choice = (range.get_u8() as i32 % 6) as u8;
            match choice {
                0 | 1 | 2 => {
                    if choice as i32 % 2 == 0 && builder.num_globals() != 0 {
                        // Search for a matching global to emit a global.get.
                        let num_globals = builder.num_globals();
                        let start_index: i32 = rt::rem(range.get_u8() as i32, num_globals);
                        for i in 0..num_globals {
                            let index = start_index.wrapping_add(i) % num_globals;
                            if builder.get_global_type(index as u32).eq(type_)
                                && !builder.is_mutable_global(index as u32)
                            {
                                return WasmInitExpr::global_get(index as u32);
                            }
                        }
                        // Fall back to constant if no matching global was found.
                    }
                    WasmInitExpr::new(range.get_pseudo_random_i32::<4>())
                }
                _ => {
                    let op: WasmInitExprOperator = if choice == 3 {
                        WasmInitExprOperator::I32Add
                    } else if choice == 4 {
                        WasmInitExprOperator::I32Sub
                    } else {
                        WasmInitExprOperator::I32Mul
                    };
                    WasmInitExpr::binop(
                        zone,
                        op,
                        generate_init_expr(
                            zone,
                            range,
                            builder,
                            WASM_I32.to_value_type(),
                            structs,
                            arrays,
                            recursion_depth + 1,
                        ),
                        generate_init_expr(
                            zone,
                            range,
                            builder,
                            WASM_I32.to_value_type(),
                            structs,
                            arrays,
                            recursion_depth + 1,
                        ),
                    )
                }
            }
        }
        ValueKind::I64 => {
            if range.size() == 0 || recursion_depth >= MAX_RECURSION_DEPTH {
                return WasmInitExpr::from_isize(0);
            }
            // 50% to generate a constant, 50% to generate a binary operator.
            let choice = (range.get_u8() as i32 % 6) as u8;
            match choice {
                0 | 1 | 2 => WasmInitExpr::from_isize(range.get_isize()),
                _ => {
                    let op: WasmInitExprOperator = if choice == 3 {
                        WasmInitExprOperator::I64Add
                    } else if choice == 4 {
                        WasmInitExprOperator::I64Sub
                    } else {
                        WasmInitExprOperator::I64Mul
                    };
                    WasmInitExpr::binop(
                        zone,
                        op,
                        generate_init_expr(
                            zone,
                            range,
                            builder,
                            WASM_I64.to_value_type(),
                            structs,
                            arrays,
                            recursion_depth + 1,
                        ),
                        generate_init_expr(
                            zone,
                            range,
                            builder,
                            WASM_I64.to_value_type(),
                            structs,
                            arrays,
                            recursion_depth + 1,
                        ),
                    )
                }
            }
        }
        ValueKind::F16 | ValueKind::F32 => WasmInitExpr::from_f32(0.0),
        ValueKind::F64 => WasmInitExpr::from_f64(0.0),
        ValueKind::S128 => {
            let mut s128_const: [u8; SIMD128_SIZE as usize] = [0; SIMD128_SIZE as usize];
            rt::local!(v = WasmInitExpr::construct(s128_const.p().cast()));
            *v
        }
        ValueKind::RefNull | ValueKind::Ref | ValueKind::Void | ValueKind::Top | ValueKind::Bottom => {
            if on == ValueKind::RefNull {
                let null_only = type_.is_none_type();
                if range.size() == 0
                    || recursion_depth >= MAX_RECURSION_DEPTH
                    || null_only
                    || range.get_u8() as i32 % 4 == 0
                {
                    return WasmInitExpr::ref_null_const(type_.heap_type());
                }
            }
            if matches!(on, ValueKind::RefNull | ValueKind::Ref) {
                if type_.has_index() {
                    let index = type_.ref_index();
                    if builder.is_struct_type_module_type_index(index) {
                        return generate_struct_new_init_expr(
                            zone,
                            range,
                            builder,
                            index,
                            structs,
                            arrays,
                            recursion_depth,
                        );
                    } else if builder.is_array_type_module_type_index(index) {
                        return generate_array_init_expr(zone, range, builder, index, structs, arrays, recursion_depth);
                    } else {
                        rt::dcheck!(builder.is_signature_module_type_index(index));
                        for i in 0..builder.num_declared_functions() {
                            if builder.get_function(i as u32).sig_index().eq(index) {
                                return WasmInitExpr::ref_func_const(
                                    builder.num_imported_functions().wrapping_add(i) as u32
                                );
                            }
                        }
                        // There has to be at least one function per signature, otherwise
                        // the init expression is unable to generate a non-nullable
                        // reference with the correct type.
                        unreachable!();
                    }
                }
                let on_2 = type_.generic_kind();
                match on_2 {
                    generic_kind::STRUCT => {
                        let index = *structs.index(rt::rem(range.get_u8() as usize, structs.size()));
                        return generate_struct_new_init_expr(
                            zone,
                            range,
                            builder,
                            index,
                            structs,
                            arrays,
                            recursion_depth,
                        );
                    }
                    generic_kind::ANY | generic_kind::EQ => {
                        if on_2 == generic_kind::ANY {
                            // Do not use 0 as the determining value here, otherwise an exhausted
                            // {range} will generate an infinite recursion with the {EXTERN}
                            // case.
                            if recursion_depth < MAX_RECURSION_DEPTH
                                && range.size() > 0
                                && range.get_u8() as i32 % 4 == 3
                            {
                                return WasmInitExpr::any_convert_extern(
                                    zone,
                                    generate_init_expr(
                                        zone,
                                        range,
                                        builder,
                                        ValueType::ref_maybe_null(WASM_EXTERN_REF.to_heap_type(), type_.nullability()),
                                        structs,
                                        arrays,
                                        recursion_depth + 1,
                                    ),
                                );
                            }
                        }
                        let choice = (range.get_u8() as i32 % 3) as u8;
                        let subtype = (if choice == 0 {
                            WASM_I31_REF
                        } else if choice == 1 {
                            WASM_ARRAY_REF
                        } else {
                            WASM_STRUCT_REF
                        })
                        .to_heap_type();
                        return generate_init_expr(
                            zone,
                            range,
                            builder,
                            ValueType::ref_maybe_null(subtype, type_.nullability()),
                            structs,
                            arrays,
                            recursion_depth,
                        );
                    }
                    generic_kind::FUNC => {
                        let index: u32 = rt::rem(
                            range.get_u32(),
                            builder.num_declared_functions().wrapping_add(builder.num_imported_functions()) as u32,
                        );
                        return WasmInitExpr::ref_func_const(index);
                    }
                    generic_kind::EXTERN => {
                        return WasmInitExpr::extern_convert_any(
                            zone,
                            generate_init_expr(
                                zone,
                                range,
                                builder,
                                ValueType::ref_maybe_null(WASM_ANY_REF.to_heap_type(), type_.nullability()),
                                structs,
                                arrays,
                                recursion_depth.wrapping_add(1),
                            ),
                        );
                    }
                    generic_kind::I31 => {
                        return WasmInitExpr::ref_i31(
                            zone,
                            generate_init_expr(
                                zone,
                                range,
                                builder,
                                WASM_I32.to_value_type(),
                                structs,
                                arrays,
                                recursion_depth.wrapping_add(1),
                            ),
                        );
                    }
                    generic_kind::ARRAY => {
                        let index = *arrays.index(rt::rem(range.get_u8() as usize, arrays.size()));
                        return generate_array_init_expr(zone, range, builder, index, structs, arrays, recursion_depth);
                    }
                    // Handled above.
                    generic_kind::NONE
                    | generic_kind::NO_FUNC
                    | generic_kind::NO_EXTERN
                    | generic_kind::NO_CONT
                    | generic_kind::NO_EXN
                    | generic_kind::VOID
                    | generic_kind::TOP
                    | generic_kind::BOTTOM
                    | generic_kind::EXTERN_STRING => {
                        // Internal sentinels.
                        unreachable!();
                    }
                    generic_kind::EXN
                    | generic_kind::CONT
                    | generic_kind::STRING
                    | generic_kind::WAITQUEUE
                    | generic_kind::NO_WAITQUEUE
                    | generic_kind::STRING_VIEW_WTF8
                    | generic_kind::STRING_VIEW_WTF16
                    | generic_kind::STRING_VIEW_ITER => {
                        unimplemented!();
                    }
                    _ => {}
                }
            }
            unreachable!()
        }
    }
}

pub unsafe fn generate_random_wasm_module(
    zone: Ptr<Zone>,
    options: WasmModuleGenerationOptions,
    data: Vector<u8>,
    module_exports: Ptr<vector<ExportData, allocator<ExportData>>>,
    module_imports: Ptr<vector<ExportData, allocator<ExportData>>>,
) -> Vector<u8> {
    rt::object!(builder = WasmModuleBuilder::construct(zone));
    // Split input data in two parts:
    // - One for the "module" (types, globals, ..)
    // - One for all the function bodies
    // This prevents using a too large portion on the module resulting in
    // uninteresting function bodies.
    rt::local!(module_range = DataRange::construct(data, -1));
    rt::local!(DataRange, mut functions_range = module_range.split());
    rt::scoped!(vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>, function_signatures = vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::new());
    // At least 1 function is needed.
    let max_num_functions = max_num_of_functions();
    check_ge!(max_num_functions, 1, c"max_num_functions >= 1");
    let num_functions: i32 = 1i32.wrapping_add(rt::rem(module_range.get_u8() as i32, max_num_functions));
    // In case of wasm_gc expressions:
    // Add struct and array types first so that we get a chance to generate
    // these types in function signatures.
    // Currently, `BodyGen` assumes this order for struct/array/signature
    // definitions.
    // Otherwise, for non-WasmGC we can't use structs/arrays.
    let mut num_structs: i32 = 0;
    let mut num_arrays: i32 = 0;
    rt::scoped!(vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>, array_types = vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::new());
    rt::scoped!(vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>, struct_types = vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::new());
    // In case of wasm_gc expressions:
    // We always add two default array types with mutable i8 and i16 elements,
    // respectively.
    let num_default_array_types_for_wasm_gc: u8 = 2;
    if options.generate_wasm_gc() {
        // We need at least one struct and one array in order to support
        // WasmInitExpr for abstract types.
        num_structs = 1 + module_range.get_u8() as i32 % MAX_STRUCTS;
        num_arrays = num_default_array_types_for_wasm_gc as i32 + module_range.get_u8() as i32 % MAX_ARRAYS;
    }
    let num_signatures = num_functions;
    let gen_module =
        ModuleGen::new(zone, options, builder, module_range, num_functions, num_structs, num_arrays, num_signatures);
    // Add random number of memories.
    // TODO(v8:14674): Add a mode without declaring any memory or memory
    // instructions.
    gen_module.generate_random_memories();
    // In case of wasm_gc expressions, we create recursive groups for the recursive
    // types.
    rt::object!(explicit_rec_groups = MapU8::construct());
    if options.generate_wasm_gc() {
        // Add default array types.
        let a8 = zone.make(ArrayType::new(WASM_I8.to_value_type(), true, SharedFlag::new(false)));
        let _cmp = cmp_eq_impl_lhs_module_type_index(
            GENERATE_RANDOM_WASM_MODULE_ARRAY_I8,
            builder.add_array_type(a8, true, NO_SUPER_TYPE),
        );
        rt::check!(_cmp, v8_fatal, c"kArrayI8 == builder.AddArrayType(a8, true, kNoSuperType)");
        array_types.push_back_copy(GENERATE_RANDOM_WASM_MODULE_ARRAY_I8);
        let a16 = zone.make(ArrayType::new(WASM_I16.to_value_type(), true, SharedFlag::new(false)));
        let _cmp = cmp_eq_impl_lhs_module_type_index(
            GENERATE_RANDOM_WASM_MODULE_ARRAY_I16,
            builder.add_array_type(a16, true, NO_SUPER_TYPE),
        );
        rt::check!(_cmp, v8_fatal, c"kArrayI16 == builder.AddArrayType(a16, true, kNoSuperType)");
        array_types.push_back_copy(GENERATE_RANDOM_WASM_MODULE_ARRAY_I16);
        // Put the following types into random recursive groups.
        {
            rt::object!(MapU8, t = gen_module.generate_random_recursive_groups());
            explicit_rec_groups.assign_move::<()>(t);
        }
        // Add randomly generated structs.
        gen_module.generate_random_structs(explicit_rec_groups, struct_types.p());
        // Add randomly generated arrays.
        gen_module.generate_random_arrays(explicit_rec_groups, array_types.p());
    }
    // We keep the signature for the first (main) function constant.
    let is_final = true;
    let main_sig = create_signature(
        zone,
        vector_of_initializer_list(initializer_list::of(&[
            ValueType { base: WASM_I32.base },
            ValueType { base: WASM_I32.base },
            ValueType { base: WASM_I32.base },
        ])),
        vector_of_initializer_list(initializer_list::of(&[ValueType { base: WASM_I32.base }])),
    );
    function_signatures.push_back_move(builder.force_add_signature(main_sig, is_final, NO_SUPER_TYPE));
    // Add randomly generated signatures.
    let reference_existing_types = module_exports.is_null() || !module_exports.empty();
    gen_module.generate_random_function_sigs(
        explicit_rec_groups,
        function_signatures.p(),
        is_final,
        reference_existing_types,
    );
    // Add exceptions.
    let num_exceptions: i32 = 1 + module_range.get_u8() as i32 % MAX_EXCEPTIONS;
    gen_module.generate_random_exceptions(num_exceptions);
    // In case of wasm_gc expressions:
    // Add the "wasm:js-string" imports to the module. They may or may not be
    // used later, but they'll always be available.
    let strings: StringImports =
        if options.generate_wasm_gc() { gen_module.add_imported_string_imports() } else { rt::zeroed!(StringImports) };
    if !module_imports.is_null() {
        gen_module.add_imported_functions(module_imports);
    }
    rt::scoped!(TypesFixer, types_fixer = TypesFixer::new());
    gen_module.fixup_type_definitions(types_fixer.p());
    // Generate function declarations before tables. This will be needed once we
    // have typed-function tables.
    // DCHECK_EQ(num_functions, function_signatures.size());
    rt::scoped!(
        vector<Ptr<WasmFunctionBuilder>, allocator<Ptr<WasmFunctionBuilder>>>,
        functions = vector::<Ptr<WasmFunctionBuilder>, allocator<Ptr<WasmFunctionBuilder>>>::new()
    );
    functions.reserve(num_functions as usize);
    let mut i: u8 = 0;
    while (i as i32) < num_functions {
        // If we are using wasm-gc, we cannot allow signature normalization
        // performed by adding a function by {FunctionSig}, because we emit
        // everything in one recursive group which blocks signature
        // canonicalization.
        // TODO(14034): Relax this when we implement proper recursive-group
        // support.
        functions.push_back_move(builder.add_function_module_type_index(*function_signatures.index_mut(i as usize)));
        if !module_exports.is_null() {
            rt::scoped!(string, t = string::with_value(c"fuzzer_exported_".p(), rt::zeroed!(allocator<i8>)));
            rt::temp!(t_3, string);
            rt::object!(
                string,
                t_2 = add_string_string(t.p(), {
                    to_string(t_3.p().raw(), i as i32);
                    t_3.live()
                })
            );
            let a = (*functions.back_mut()).signature();
            rt::scoped!(string, t_4 = string::with_value(c"fuzzer_module".p(), rt::zeroed!(allocator<i8>)));
            rt::scoped!(ExportData, t_5 = ExportData::new(t_2, a, t_4.p(), 0));
            module_exports.push_back_move_2(t_5.p());
        }
        i = i.wrapping_add(1);
    }
    // Generate tables before function bodies, so they are available for table
    // operations. Generate tables before the globals, so tables don't
    // accidentally use globals in their initializer expressions.
    // Always generate at least one table for call_indirect.
    gen_module.generate_random_tables(array_types.p(), struct_types.p(), types_fixer.p());
    // Add globals.
    rt::object!(TupleValueTypeVector, mut parts = gen_module.generate_random_globals(array_types.p(), struct_types.p(), types_fixer.p()));
    let globals = parts.__base.__value.p();
    let mutable_globals = parts.__base.base___tuple_leaf_.__value.p();
    // Add passive data segments.
    let num_data_segments = module_range.get_u8() as i32 % MAX_PASSIVE_DATA_SEGMENTS;
    for _ in 0..num_data_segments {
        generate_passive_data_segment(module_range, builder);
    }
    // Generate function bodies.
    for i in 0..num_functions {
        let f = *functions.index_mut(i as usize);
        // On the last function don't split the DataRange but just use the
        // existing DataRange.
        let mut function_range = rt::room!(DataRange);
        if i != num_functions - 1 {
            functions_range.split(function_range.p());
        } else {
            function_range = DataRange::new_move(functions_range.p());
        }
        rt::object!(
            gen_body = BodyGen::construct(
                options,
                f,
                function_signatures.p(),
                globals,
                mutable_globals,
                struct_types.p(),
                array_types.p(),
                strings.p(),
                module_imports,
                function_range.p(),
                types_fixer.p()
            )
        );
        let sig = f.signature();
        let return_types = Vector::with_data(sig.returns().begin(), sig.return_count());
        gen_body.initialize_non_defaultable_locals(function_range.p());
        gen_body.generate_value_type_vector(return_types, function_range.p());
        f.emit(EXPR_END);
        if !module_exports.is_null() {
            builder.add_export(module_exports.index_mut(i as usize).name.to_basic_string_view(), f);
        } else if i == 0 {
            builder.add_export(string_view::of(c"main"), f);
        }
    }
    let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
    builder.write_to(buffer.p());
    vector_of_with_size(buffer.data(), buffer.size())
}

/// Add default array types.
pub const GENERATE_RANDOM_WASM_MODULE_ARRAY_I8: ModuleTypeIndex = ModuleTypeIndex { base: TypeIndex { index: 0 } };

pub const GENERATE_RANDOM_WASM_MODULE_ARRAY_I16: ModuleTypeIndex = ModuleTypeIndex { base: TypeIndex { index: 1 } };

/// Used by the initializer expression fuzzer.
pub unsafe fn generate_wasm_module_for_init_expressions(
    zone: Ptr<Zone>,
    data: Vector<u8>,
    count: Ptr<usize>,
) -> Vector<u8> {
    // Don't limit expressions for the initializer expression fuzzer.
    let options =
        WasmModuleGenerationOptions { base: EnumSet::<WasmModuleGenerationOption, i32> { bits: 3, _of: PhantomData } };
    rt::object!(builder = WasmModuleBuilder::construct(zone));
    rt::local!(module_range = DataRange::construct(data, -1));
    rt::scoped!(vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>, function_signatures = vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::new());
    rt::scoped!(vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>, array_types = vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::new());
    rt::scoped!(vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>, struct_types = vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::new());
    let num_globals: i32 = 1 + module_range.get_u8() as i32 % (MAX_GLOBALS + 1);
    let num_functions = num_globals as u8;
    *count.m() = num_functions as usize;
    // We need at least one struct and one array in order to support
    // WasmInitExpr for abstract types.
    let num_structs = (1 + module_range.get_u8() as i32 % MAX_STRUCTS) as u8;
    let num_arrays = (1 + module_range.get_u8() as i32 % MAX_ARRAYS) as u8;
    let num_types = (num_functions as u16).wrapping_add(num_structs as u16).wrapping_add(num_arrays as u16);
    let mut current_type_index: u8 = 0;
    // Add random-generated types.
    let last_struct_type = current_type_index.wrapping_add(num_structs);
    while current_type_index < last_struct_type {
        let mut supertype = NO_SUPER_TYPE;
        let mut num_fields = (module_range.get_u8() as i32 % (MAX_STRUCT_FIELDS + 1)) as u8;
        let existing_struct_types = current_type_index as u32;
        if existing_struct_types > 0 && module_range.get_bool() {
            supertype =
                ModuleTypeIndex { base: TypeIndex { index: module_range.get_u8() as u32 % existing_struct_types } };
            num_fields =
                num_fields.wrapping_add(builder.get_struct_type_module_type_index(supertype).field_count() as u8);
        }
        // TODO(403372470): Add support for custom descriptors.
        // TODO(42204563): Add support for shared structs.
        let struct_builder =
            BuilderImpl::<StructType, ValueType, Zone>::new(zone, num_fields as u32, false, SharedFlag::new(false));
        // Add all fields from super type.
        let mut field_index: u32 = 0;
        if !supertype.eq(NO_SUPER_TYPE) {
            let parent = builder.get_struct_type_module_type_index(supertype);
            while field_index < parent.field_count() {
                struct_builder.add_field(parent.field(field_index), parent.mutability(field_index), 0);
                field_index += 1;
            }
        }
        while field_index < num_fields as u32 {
            let mut type_ = get_value_type_helper(
                options,
                module_range,
                current_type_index as u32,
                current_type_index as u32,
                IncludeNumericTypes::IncludeNumericTypes,
                IncludePackedTypes::IncludePackedTypes,
                IncludeAllGenerics::ExcludeSomeGenerics,
                IncludeS128::IncludeS128,
            );
            // To prevent huge initializer expressions, limit the existence of
            // non-nullable references to the first 2 struct types (for non-inherited
            // fields).
            if current_type_index >= 2 && type_.is_non_nullable() {
                type_ = type_.as_nullable(Nullability::Nullable);
            }
            let mutability = module_range.get_bool();
            struct_builder.add_field(type_, mutability, 0);
            field_index += 1;
        }
        let struct_fuz = struct_builder.build(ComputeOffsets::ComputeOffsets);
        let index = builder.add_struct_type(struct_fuz, false, supertype);
        struct_types.push_back_copy(index);
        current_type_index += 1;
    }
    while (current_type_index as i32) < num_structs as i32 + num_arrays as i32 {
        let mut type_ = get_value_type_helper(
            options,
            module_range,
            current_type_index as u32,
            current_type_index as u32,
            IncludeNumericTypes::IncludeNumericTypes,
            IncludePackedTypes::IncludePackedTypes,
            IncludeAllGenerics::ExcludeSomeGenerics,
            IncludeS128::IncludeS128,
        );
        let mut supertype = NO_SUPER_TYPE;
        if current_type_index > last_struct_type && module_range.get_bool() {
            let existing_array_types = (current_type_index as u32).wrapping_sub(last_struct_type as u32);
            supertype = ModuleTypeIndex {
                base: TypeIndex {
                    index: (last_struct_type as u32)
                        .wrapping_add(rt::rem(module_range.get_u8() as u32, existing_array_types)),
                },
            };
            type_ = builder.get_array_type_module_type_index(supertype).element_type();
        }
        let array_fuz = zone.make(ArrayType::new(type_, true, SharedFlag::new(false)));
        let index = builder.add_array_type(array_fuz, false, supertype);
        array_types.push_back_copy(index);
        current_type_index += 1;
    }
    rt::scoped!(TypesFixer, types_fixer = TypesFixer::new());
    types_fixer.init(builder);
    // We'll fix up structs and arrays now, and will create function signatures
    // below with correct types right away.
    let num_types_so_far = builder.num_types() as u32;
    for i in 0..num_types_so_far {
        types_fixer.fixup_typedef(builder.get_type_unsafe(ModuleTypeIndex { base: TypeIndex { index: i } }));
    }
    // Choose global types and create function signatures.
    let is_final = true;
    rt::scoped!(vector<ValueType, allocator<ValueType>>, globals = vector::<ValueType, allocator<ValueType>>::new());
    while (current_type_index as i32) < num_types as i32 {
        let mut return_type = get_value_type_helper(
            options,
            module_range,
            (num_types as i32 - num_globals) as u32,
            (num_types as i32 - num_globals) as u32,
            IncludeNumericTypes::IncludeNumericTypes,
            IncludePackedTypes::ExcludePackedTypes,
            IncludeAllGenerics::IncludeAllGenerics,
            IncludeS128::ExcludeS128,
        );
        types_fixer.fixup_value_type(return_type.p());
        globals.push_back_copy(return_type);
        // Create a new function signature for each global. These functions will be
        // used to compare against the initializer value of the global.
        let sig_builder = SignatureBuilder::<FunctionSig, ValueType>::new(zone, 1, 0);
        sig_builder.add_return(return_type);
        let signature_index = builder.force_add_signature(sig_builder.get(), is_final, NO_SUPER_TYPE);
        function_signatures.push_back_copy(signature_index);
        current_type_index += 1;
    }
    rt::scoped!(
        vector<Ptr<WasmFunctionBuilder>, allocator<Ptr<WasmFunctionBuilder>>>,
        functions = vector::<Ptr<WasmFunctionBuilder>, allocator<Ptr<WasmFunctionBuilder>>>::new()
    );
    functions.reserve(num_functions as usize);
    for i in 0..num_functions {
        functions.push_back_move(builder.add_function_module_type_index(*function_signatures.index_mut(i as usize)));
    }
    // Create globals.
    rt::scoped!(vector<u8, allocator<u8>>, mutable_globals = vector::<u8, allocator<u8>>::new());
    rt::scoped!(vector<WasmInitExpr, allocator<WasmInitExpr>>, init_exprs = vector::<WasmInitExpr, allocator<WasmInitExpr>>::new());
    init_exprs.reserve(num_globals as usize);
    mutable_globals.reserve(num_globals as usize);
    check_eq_3!(globals.size(), num_globals, c"globals.size() == num_globals");
    let mut mutabilities = module_range.get_usize();
    for i in 0..num_globals {
        let mut type_ = *globals.index_mut(i as usize);
        // 50% of globals are immutable.
        let mutability = (mutabilities & 1) != 0;
        mutabilities >>= 1;
        let init_expr = generate_init_expr(zone, module_range, builder, type_, struct_types.p(), array_types.p(), 0);
        init_exprs.push_back_copy_3(init_expr.p());
        let mut buffer = zone.allocate_vector::<i8>(8);
        let len = snprintf(span::from_value(buffer), c"g%i".p(), rt::va!(i)) as usize;
        builder.add_exported_global(type_, mutability, init_expr, string_view::with_value(buffer.begin(), len));
        if mutability {
            mutable_globals.push_back_move(i as u8);
        }
    }
    // Create functions containing the initializer of each global as its function
    // body.
    for i in 0..num_functions as i32 {
        let f = *functions.index_mut(i as usize);
        f.emit_from_initializer_expression(init_exprs.index_mut(i as usize));
        let mut buffer = zone.allocate_vector::<i8>(8);
        let len = snprintf(span::from_value(buffer), c"f%i".p(), rt::va!(i)) as usize;
        builder.add_export(string_view::with_value(buffer.begin(), len), f);
    }
    let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
    builder.write_to(buffer.p());
    vector_of_with_size(buffer.data(), buffer.size())
}

pub unsafe fn has_same_returns(a: Ptr<FunctionSig>, b: Ptr<FunctionSig>) -> bool {
    if a.return_count() != b.return_count() {
        return false;
    }
    for i in 0..a.return_count() {
        if !a.get_return(i).eq(b.get_return(i)) {
            return false;
        }
    }
    true
}

pub unsafe fn emit_deopt_and_return_values(
    gen_body: Ptr<BodyGen>,
    f: Ptr<WasmFunctionBuilder>,
    target_sig: Ptr<FunctionSig>,
    target_sig_index: ModuleTypeIndex,
    global_index: u32,
    table_index: u32,
    use_table64: bool,
    data: Ptr<DataRange>,
) {
    let return_types = f.signature().returns();
    // Split the return types randomly and generate some values before the
    // deopting call and some afterwards. (This makes sure that we have deopts
    // where there are values on the wasm value stack which are not used by the
    // deopting call itself.)
    let returns_split = rt::rem(data.get_u8() as usize, return_types.size().wrapping_add(1)) as u32;
    if returns_split != 0 {
        gen_body.generate_value_type_vector(return_types.sub_vector(0, returns_split as usize), data);
    }
    gen_body.generate_value_type_vector(target_sig.parameters(), data);
    f.emit_with_u32_v_u32(EXPR_GLOBAL_GET, global_index);
    if use_table64 {
        f.emit(EXPR_I64_U_CONVERT_I32);
    }
    // Tail calls can only be emitted if the return types match.
    let same_returns = has_same_returns(target_sig, f.signature());
    let option_count = ((same_returns as i32 + 1) * 2) as usize;
    match data.get_u8() as usize % option_count {
        0 => {
            // Emit call_ref.
            f.emit(EXPR_TABLE_GET);
            f.emit_u32_v_u32(table_index);
            f.emit_with_prefix(EXPR_REF_CAST);
            f.emit_i32_v(target_sig_index);
            f.emit_with_u32_v(EXPR_CALL_REF, target_sig_index);
        }
        1 => {
            // Emit call_indirect.
            f.emit_with_u32_v(EXPR_CALL_INDIRECT, target_sig_index);
            f.emit_byte(table_index as u8);
        }
        2 => {
            // Emit return_call_ref.
            f.emit(EXPR_TABLE_GET);
            f.emit_u32_v_u32(table_index);
            f.emit_with_prefix(EXPR_REF_CAST);
            f.emit_i32_v(target_sig_index);
            f.emit_with_u32_v(EXPR_RETURN_CALL_REF, target_sig_index);
        }
        3 => {
            // Emit return_call_indirect.
            f.emit_with_u32_v(EXPR_RETURN_CALL_INDIRECT, target_sig_index);
            f.emit_byte(table_index as u8);
        }
        _ => {
            unreachable!();
        }
    }
    gen_body.consume_and_generate(target_sig.returns(), return_types.sub_vector_from(returns_split as usize), data);
}

pub unsafe fn emit_call_and_return_values(
    gen_body: Ptr<BodyGen>,
    f: Ptr<WasmFunctionBuilder>,
    callee: Ptr<WasmFunctionBuilder>,
    table_index: u32,
    use_table64: bool,
    data: Ptr<DataRange>,
) {
    let callee_sig = callee.signature();
    let callee_index = callee.func_index().wrapping_add(gen_body.num_imported_functions() as u32);
    let return_types = f.signature().returns();
    // Split the return types randomly and generate some values before the
    // deopting call and some afterwards to create more interesting test cases.
    let returns_split = rt::rem(data.get_u8() as usize, return_types.size().wrapping_add(1)) as u32;
    if returns_split != 0 {
        gen_body.generate_value_type_vector(return_types.sub_vector(0, returns_split as usize), data);
    }
    gen_body.generate_value_type_vector(callee_sig.parameters(), data);
    // Tail calls can only be emitted if the return types match.
    let same_returns = has_same_returns(callee_sig, f.signature());
    let option_count = ((same_returns as i32 + 1) * 3) as usize;
    match data.get_u8() as usize % option_count {
        0 => {
            f.emit_with_u32_v_u32(EXPR_CALL_FUNCTION, callee_index);
        }
        1 => {
            f.emit_with_u32_v_u32(EXPR_REF_FUNC, callee_index);
            f.emit_with_u32_v(EXPR_CALL_REF, callee.sig_index());
        }
        2 => {
            // Note that this assumes that the declared function index is the same as
            // the index of the function in the table.
            if use_table64 {
                f.emit_i64_const(callee.func_index() as isize);
            } else {
                f.emit_i32_const(callee.func_index() as i32);
            }
            f.emit_with_u32_v(EXPR_CALL_INDIRECT, callee.sig_index());
            f.emit_byte(table_index as u8);
        }
        3 => {
            f.emit_with_u32_v_u32(EXPR_RETURN_CALL, callee_index);
        }
        4 => {
            f.emit_with_u32_v_u32(EXPR_REF_FUNC, callee_index);
            f.emit_with_u32_v(EXPR_RETURN_CALL_REF, callee.sig_index());
        }
        5 => {
            // Note that this assumes that the declared function index is the same as
            // the index of the function in the table.
            if use_table64 {
                f.emit_i64_const(callee.func_index() as isize);
            } else {
                f.emit_i32_const(callee.func_index() as i32);
            }
            f.emit_with_u32_v(EXPR_RETURN_CALL_INDIRECT, callee.sig_index());
            f.emit_byte(table_index as u8);
        }
        _ => {
            unreachable!();
        }
    }
    gen_body.consume_and_generate(callee_sig.returns(), return_types.sub_vector_from(returns_split as usize), data);
}

pub unsafe fn generate_wasm_module_for_deopt(
    zone: Ptr<Zone>,
    data: Vector<u8>,
    callees: Ptr<vector<string, allocator<string>>>,
    inlinees: Ptr<vector<string, allocator<string>>>,
) -> Vector<u8> {
    // Don't limit the features for the deopt fuzzer.
    let options =
        WasmModuleGenerationOptions { base: EnumSet::<WasmModuleGenerationOption, i32> { bits: 3, _of: PhantomData } };
    rt::object!(builder = WasmModuleBuilder::construct(zone));
    rt::local!(range = DataRange::construct(data, -1));
    rt::scoped!(vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>, function_signatures = vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::new());
    rt::scoped!(vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>, array_types = vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::new());
    rt::scoped!(vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>, struct_types = vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::new());
    let max_call_targets: i32 = 5;
    let max_inlinees: i32 = 3;
    // We need at least 2 call targets to be able to trigger a deopt.
    let num_call_targets: i32 = 2 + range.get_u8() as i32 % (max_call_targets - 1);
    let num_inlinees = range.get_u8() as i32 % (max_inlinees + 1);
    // 1 main function + x inlinees + x callees.
    let num_functions = (1 + num_inlinees + num_call_targets) as u8;
    // 1 signature for all the callees, 1 signature for the main function +
    // 1 signature per inlinee.
    let num_signatures = (2 + num_inlinees) as u8;
    let num_structs = (1 + range.get_u8() as i32 % MAX_STRUCTS) as u8;
    // In case of wasm_gc expressions:
    // We always add two default array types with mutable i8 and i16 elements,
    // respectively.
    let num_default_array_types_for_wasm_gc: u8 = 2;
    let num_arrays = ((range.get_u8() as i32 % MAX_ARRAYS) as u8).wrapping_add(num_default_array_types_for_wasm_gc);
    // Just ignoring user-defined signature types in the signatures.
    let num_types = (num_structs as u16).wrapping_add(num_arrays as u16);
    let gen_module = ModuleGen::new(
        zone,
        options,
        builder,
        range,
        num_functions as i32,
        num_structs as i32,
        num_arrays as i32,
        num_signatures as i32,
    );
    gen_module.generate_random_memories();
    // Add default array types.
    let a8 = zone.make(ArrayType::new(WASM_I8.to_value_type(), true, SharedFlag::new(false)));
    let _cmp = cmp_eq_impl_lhs_module_type_index(
        GENERATE_WASM_MODULE_FOR_DEOPT_ARRAY_I8,
        builder.add_array_type(a8, true, NO_SUPER_TYPE),
    );
    rt::check!(_cmp, v8_fatal, c"kArrayI8 == builder.AddArrayType(a8, true, kNoSuperType)");
    array_types.push_back_copy(GENERATE_WASM_MODULE_FOR_DEOPT_ARRAY_I8);
    let a16 = zone.make(ArrayType::new(WASM_I16.to_value_type(), true, SharedFlag::new(false)));
    let _cmp = cmp_eq_impl_lhs_module_type_index(
        GENERATE_WASM_MODULE_FOR_DEOPT_ARRAY_I16,
        builder.add_array_type(a16, true, NO_SUPER_TYPE),
    );
    rt::check!(_cmp, v8_fatal, c"kArrayI16 == builder.AddArrayType(a16, true, kNoSuperType)");
    array_types.push_back_copy(GENERATE_WASM_MODULE_FOR_DEOPT_ARRAY_I16);
    rt::object!(MapU8, mut explicit_rec_groups = gen_module.generate_random_recursive_groups());
    // Add random-generated types.
    gen_module.generate_random_structs(explicit_rec_groups.p(), struct_types.p());
    gen_module.generate_random_arrays(explicit_rec_groups.p(), array_types.p());
    // Create signature for call target.
    rt::object!(vector<ValueType, allocator<ValueType>>, return_types = generate_types(options, range, num_types as u32));
    let is_final = true;
    let target_sig: Ptr<FunctionSig> = {
        let a = builder.zone();
        rt::object!(vector<ValueType, allocator<ValueType>>, t = generate_types(options, range, num_types as u32));
        create_signature(a, vector_of(t).to_vector(), vector_of(return_types).to_vector())
    };
    let target_sig_index = builder.force_add_signature(target_sig, is_final, NO_SUPER_TYPE);
    function_signatures.reserve(num_call_targets as usize);
    for _ in 0..num_call_targets {
        // Simplification: All call targets of a call_ref / call_indirect have the
        // same signature.
        function_signatures.push_back_copy(target_sig_index);
    }
    // Create signatures for inlinees.
    // Use the same return types with a certain chance. This increases the chance
    // to emit return calls.
    let use_same_return = range.get_u8();
    for i in 0..num_inlinees {
        if (use_same_return as i32 & (1 << i)) == 0 {
            rt::object!(vector<ValueType, allocator<ValueType>>, t = generate_types(options, range, num_types as u32));
            return_types.assign_move(t);
        }
        let inlinee_sig: Ptr<FunctionSig> = {
            let a = builder.zone();
            rt::object!(vector<ValueType, allocator<ValueType>>, t = generate_types(options, range, num_types as u32));
            create_signature(a, vector_of(t).to_vector(), vector_of(return_types).to_vector())
        };
        function_signatures.push_back_move(builder.force_add_signature(inlinee_sig, is_final, NO_SUPER_TYPE));
    }
    // Create signature for main function.
    let main_sig = create_signature(
        builder.zone(),
        vector_of_initializer_list(initializer_list::of(&[ValueType { base: WASM_I32.base }])),
        vector_of_initializer_list(initializer_list::of(&[ValueType { base: WASM_I32.base }])),
    );
    function_signatures.push_back_move(builder.force_add_signature(main_sig, is_final, NO_SUPER_TYPE));
    // DCHECK_EQ(function_signatures.back().index, num_structs + num_arrays + num_signatures - 1);
    // This needs to be done after the signatures are added.
    let num_exceptions: i32 = 1 + range.get_u8() as i32 % MAX_EXCEPTIONS;
    gen_module.generate_random_exceptions(num_exceptions);
    let strings = gen_module.add_imported_string_imports();
    rt::scoped!(TypesFixer, types_fixer = TypesFixer::new());
    gen_module.fixup_type_definitions(types_fixer.p());
    // Add functions to module.
    rt::scoped!(
        vector<Ptr<WasmFunctionBuilder>, allocator<Ptr<WasmFunctionBuilder>>>,
        functions = vector::<Ptr<WasmFunctionBuilder>, allocator<Ptr<WasmFunctionBuilder>>>::new()
    );
    // DCHECK_EQ(num_functions, function_signatures.size());
    functions.reserve(num_functions as usize);
    for i in 0..num_functions {
        functions.push_back_move(builder.add_function_module_type_index(*function_signatures.index_mut(i as usize)));
    }
    let num_entries = (num_call_targets + num_inlinees) as u32;
    let use_table64 = range.get_bool();
    let address_type: AddressType = if use_table64 { AddressType::I64 } else { AddressType::I32 };
    let table_index =
        builder.add_table_with_max_size(WASM_FUNC_REF.to_value_type(), num_entries, num_entries, address_type);
    rt::local!(
        segment = WasmModuleBuilderWasmElemSegment::construct(
            zone,
            WASM_FUNC_REF.to_value_type(),
            table_index,
            if use_table64 { WasmInitExpr::from_isize(0) } else { WasmInitExpr::new(0) }
        )
    );
    for i in 0..num_entries {
        segment.entries.emplace_back_4(
            Ptr::to(&mut WasmElemSegmentEntryKind::RefFuncEntry),
            Ptr::to(&mut (builder.num_imported_functions() as u32).wrapping_add(i)),
        );
    }
    {
        rt::local!(t, WasmModuleBuilderWasmElemSegment);
        builder.add_element_segment({
            t.construct_move(segment);
            t
        });
    }
    gen_module.generate_random_tables(array_types.p(), struct_types.p(), types_fixer.p());
    // Create global for call target index.
    // Simplification: This global is used to specify the call target at the deopt
    // point instead of passing the call target around dynamically.
    let global_index = builder.add_exported_global(
        WASM_I32.to_value_type(),
        true,
        WasmInitExpr::new(0),
        string_view::of(c"call_target_index"),
    );
    // Create inlinee bodies.
    for i in 0..num_inlinees {
        let declared_func_index = (i + num_call_targets) as u32;
        let f = *functions.index_mut(declared_func_index as usize);
        rt::local!(DataRange, mut function_range = range.split());
        rt::object!(
            gen_body = BodyGen::construct(
                options,
                f,
                function_signatures.p(),
                Ptr::to(&mut rt::scoped(vector::<ValueType, allocator<ValueType>>::new()).0),
                Ptr::to(&mut rt::scoped(vector::<u8, allocator<u8>>::new()).0),
                struct_types.p(),
                array_types.p(),
                strings.p(),
                Ptr::null(),
                function_range.p(),
                types_fixer.p()
            )
        );
        gen_body.initialize_non_defaultable_locals(function_range.p());
        if i == 0 {
            // For the inner-most inlinee, emit the deopt point (e.g. a call_ref).
            rt::object!(t = BodyGen::construct_copy(gen_body));
            emit_deopt_and_return_values(
                t,
                f,
                target_sig,
                target_sig_index,
                global_index,
                table_index,
                use_table64,
                function_range.p(),
            );
        } else {
            // All other inlinees call the previous inlinee.
            let callee_declared_index = declared_func_index - 1;
            rt::object!(t = BodyGen::construct_copy(gen_body));
            emit_call_and_return_values(
                t,
                f,
                *functions.index_mut(callee_declared_index as usize),
                table_index,
                use_table64,
                function_range.p(),
            );
        }
        f.emit(EXPR_END);
        let mut buffer = zone.allocate_vector::<i8>(32);
        let mut len = snprintf(span::from_value(buffer), c"inlinee_%i".p(), rt::va!(i)) as usize;
        builder.add_export(string_view::with_value(buffer.begin(), len), f);
        inlinees.emplace_back_move(Ptr::to(&mut buffer.begin()), len.p());
    }
    // Create main function body.
    {
        let declared_func_index = (num_functions as u32).wrapping_sub(1);
        let f = *functions.index_mut(declared_func_index as usize);
        rt::local!(DataRange, mut function_range = range.split());
        rt::object!(
            gen_body = BodyGen::construct(
                options,
                f,
                function_signatures.p(),
                Ptr::to(&mut rt::scoped(vector::<ValueType, allocator<ValueType>>::new()).0),
                Ptr::to(&mut rt::scoped(vector::<u8, allocator<u8>>::new()).0),
                struct_types.p(),
                array_types.p(),
                strings.p(),
                Ptr::null(),
                function_range.p(),
                types_fixer.p()
            )
        );
        gen_body.initialize_non_defaultable_locals(function_range.p());
        // Store the call target
        f.emit_with_u32_v_u32(EXPR_LOCAL_GET, 0);
        f.emit_with_u32_v_u32(EXPR_GLOBAL_SET, 0);
        // Call inlinee or emit deopt.
        if num_inlinees == 0 {
            // If we don't have any inlinees, directly emit the deopt point.
            rt::object!(t = BodyGen::construct_copy(gen_body));
            emit_deopt_and_return_values(
                t,
                f,
                target_sig,
                target_sig_index,
                global_index,
                table_index,
                use_table64,
                function_range.p(),
            );
        } else {
            // Otherwise call the "outer-most" inlinee.
            let callee_declared_index = declared_func_index - 1;
            rt::object!(t = BodyGen::construct_copy(gen_body));
            emit_call_and_return_values(
                t,
                f,
                *functions.index_mut(callee_declared_index as usize),
                table_index,
                use_table64,
                function_range.p(),
            );
        }
        f.emit(EXPR_END);
        builder.add_export(string_view::of(c"main"), f);
    }
    // Create call target bodies.
    // This is done last as we care much less about the content of these
    // functions, so it's less of an issue if there aren't (m)any random bytes
    // left.
    for i in 0..num_call_targets {
        let f = *functions.index_mut(i as usize);
        rt::local!(DataRange, mut function_range = range.split());
        rt::object!(
            gen_body = BodyGen::construct(
                options,
                f,
                function_signatures.p(),
                Ptr::to(&mut rt::scoped(vector::<ValueType, allocator<ValueType>>::new()).0),
                Ptr::to(&mut rt::scoped(vector::<u8, allocator<u8>>::new()).0),
                struct_types.p(),
                array_types.p(),
                strings.p(),
                Ptr::null(),
                function_range.p(),
                types_fixer.p()
            )
        );
        let sig = f.signature();
        let target_return_types = Vector::with_data(sig.returns().begin(), sig.return_count());
        gen_body.initialize_non_defaultable_locals(function_range.p());
        gen_body.generate_value_type_vector(target_return_types, function_range.p());
        f.emit(EXPR_END);
        let mut buffer = zone.allocate_vector::<i8>(32);
        let mut len = snprintf(span::from_value(buffer), c"callee_%i".p(), rt::va!(i)) as usize;
        builder.add_export(string_view::with_value(buffer.begin(), len), f);
        callees.emplace_back_move(Ptr::to(&mut buffer.begin()), len.p());
    }
    let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
    builder.write_to(buffer.p());
    vector_of_with_size(buffer.data(), buffer.size())
}

/// Add default array types.
pub const GENERATE_WASM_MODULE_FOR_DEOPT_ARRAY_I8: ModuleTypeIndex = ModuleTypeIndex { base: TypeIndex { index: 0 } };

pub const GENERATE_WASM_MODULE_FOR_DEOPT_ARRAY_I16: ModuleTypeIndex = ModuleTypeIndex { base: TypeIndex { index: 1 } };

pub unsafe fn generate_wasm_module_for_revec(zone: Ptr<Zone>, data: Vector<u8>) -> Vector<u8> {
    let options =
        WasmModuleGenerationOptions { base: EnumSet::<WasmModuleGenerationOption, i32> { bits: 1, _of: PhantomData } };
    rt::object!(builder = WasmModuleBuilder::construct(zone));
    // Split input data in two parts:
    // - One for the "module" (types, globals, ..)
    // - One for all the function bodies
    // This prevents using a too large portion on the module resulting in
    // uninteresting function bodies.
    rt::local!(module_range = DataRange::construct(data, -1));
    rt::local!(DataRange, mut functions_range = module_range.split());
    rt::scoped!(vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>, function_signatures = vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::new());
    // At least 1 function is needed.
    let max_num_functions = max_num_of_functions();
    check_ge!(max_num_functions, 1, c"max_num_functions >= 1");
    let num_functions = 1i32.wrapping_add(rt::rem(module_range.get_u8() as i32, max_num_functions)) as u8;
    let num_structs: u8 = 0;
    let num_arrays: u8 = 0;
    let num_types: u16 = 0;
    rt::scoped!(vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>, array_types = vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::new());
    rt::scoped!(vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>, struct_types = vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::new());
    let num_signatures = num_functions;
    let gen_module = ModuleGen::new(
        zone,
        options,
        builder,
        module_range,
        num_functions as i32,
        num_structs as i32,
        num_arrays as i32,
        num_signatures as i32,
    );
    gen_module.generate_random_memories();
    // We keep the signature for the first (main) function constant.
    let is_final = true;
    let mut main_fn_sig = rt::room!(FixedSizeSignature<ValueType, 1, 3, 4>);
    {
        rt::local!(FixedSizeSignature<ValueType, 1, 0, 1>, mut t = FixedSizeSignature0::<ValueType>::returns_with_return_type(WASM_I32));
        t.params_with_3_param_types(main_fn_sig.p(), WASM_I32, WASM_I32, WASM_I32);
    }
    function_signatures.push_back_move(builder.force_add_signature(main_fn_sig.p().cast(), is_final, NO_SUPER_TYPE));
    // Other function signatures: return void with random params.
    for _ in 1..num_signatures as i32 {
        let function_sig: Ptr<FunctionSig> = {
            let a = builder.zone();
            rt::object!(vector<ValueType, allocator<ValueType>>, t = generate_types(options, module_range, num_types as u32));
            create_signature(a, vector_of(t).to_vector(), *NO_RETURN_TYPE.p())
        };
        function_signatures.push_back_move(builder.force_add_signature(function_sig, is_final, NO_SUPER_TYPE));
    }
    // Add exceptions.
    let num_exceptions: i32 = 1 + module_range.get_u8() as i32 % MAX_EXCEPTIONS;
    gen_module.generate_random_exceptions(num_exceptions);
    let strings: StringImports = rt::zeroed!(StringImports);
    rt::scoped!(TypesFixer, types_fixer = TypesFixer::new());
    gen_module.fixup_type_definitions(types_fixer.p());
    // Generate function declarations before tables. This will be needed once we
    // have typed-function tables.
    rt::scoped!(
        vector<Ptr<WasmFunctionBuilder>, allocator<Ptr<WasmFunctionBuilder>>>,
        functions = vector::<Ptr<WasmFunctionBuilder>, allocator<Ptr<WasmFunctionBuilder>>>::new()
    );
    functions.reserve(num_functions as usize);
    for i in 0..num_functions {
        functions.push_back_move(builder.add_function_module_type_index(*function_signatures.index_mut(i as usize)));
    }
    gen_module.generate_random_tables(array_types.p(), struct_types.p(), types_fixer.p());
    // Add globals.
    rt::object!(TupleValueTypeVector, mut parts = gen_module.generate_random_globals(array_types.p(), struct_types.p(), types_fixer.p()));
    let globals = parts.__base.__value.p();
    let mutable_globals = parts.__base.base___tuple_leaf_.__value.p();
    // Add passive data segments.
    let num_data_segments = module_range.get_u8() as i32 % MAX_PASSIVE_DATA_SEGMENTS;
    for _ in 0..num_data_segments {
        generate_passive_data_segment(module_range, builder);
    }
    // Generate function bodies.
    // Revec uses two contiguous S128Store instructions as seeds, the two
    // instructions share the same memory_index/alignment/index, the values to be
    // stored should be generated from the same DataRange. The second offset is 16
    // bytes larger than the first offset.
    for i in 0..num_functions as i32 {
        let f = *functions.index_mut(i as usize);
        // On the last function don't split the DataRange but just use the
        // existing DataRange.
        let mut function_range = rt::room!(DataRange);
        if i != num_functions as i32 - 1 {
            functions_range.split(function_range.p());
        } else {
            function_range = DataRange::new_move(functions_range.p());
        }
        rt::object!(
            gen_body = BodyGen::construct(
                options,
                f,
                function_signatures.p(),
                globals,
                mutable_globals,
                struct_types.p(),
                array_types.p(),
                strings.p(),
                Ptr::null(),
                function_range.p(),
                types_fixer.p()
            )
        );
        let sig = f.signature();
        Vector::with_data(sig.returns().begin(), sig.return_count());
        gen_body.initialize_non_defaultable_locals(function_range.p());
        // Atomic operations need to be aligned exactly to their max alignment.
        let align = (function_range.get_pseudo_random_u8() as i32 % (4 + 1)) as u8;
        // Only memory0 is supported in revec for now.
        let memory_index0: u8 = 0;
        let mut offset = function_range.get_u16() as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset = if f.builder().is_memory64(memory_index0 as u32) {
                function_range.get_pseudo_random_usize::<8>() & 0x1ffffffff
            } else {
                function_range.get_pseudo_random::<4>() as usize
            };
        }
        rt::local!(DataRange, mut first_data = function_range.split());
        // === The first store. ===
        // Generate the index.
        let index: u32;
        if f.builder().is_memory64(memory_index0 as u32) {
            index = f.add_local(WASM_I64.to_value_type());
            gen_body.generate::<{ ValueKind::I64 as u8 }>(first_data.p());
        } else {
            index = f.add_local(WASM_I32.to_value_type());
            gen_body.generate::<{ ValueKind::I32 as u8 }>(first_data.p());
        }
        f.emit_tee_local(index);
        // Generate the S128 value to be stored.
        // With 50% chance generated from the same sequence.
        let mut store2_range = rt::room!(DataRange);
        if function_range.get_bool() {
            function_range.clone(store2_range.p());
        } else {
            function_range.split(store2_range.p());
        }
        gen_body.generate::<{ ValueKind::S128 as u8 }>(function_range.p());
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40) memory_index offset
        f.emit_with_prefix(EXPR_S128_STORE_MEM);
        f.emit_u32_v_u32((align | 0x40) as u32);
        f.emit_u32_v_u32(memory_index0 as u32);
        f.emit_u64_v(offset);
        // === The second store. ===
        // Share the same index, value generated from same
        // DataRange and offset is 16 larger.
        f.emit_get_local(index);
        gen_body.generate::<{ ValueKind::S128 as u8 }>(store2_range.p());
        f.emit_with_prefix(EXPR_S128_STORE_MEM);
        f.emit_u32_v_u32((align | 0x40) as u32);
        f.emit_u32_v_u32(memory_index0 as u32);
        // offset + 16 shouldn't exceed the 32-bit range.
        let offset2: usize =
            if !f.builder().is_memory64(memory_index0 as u32) && offset.wrapping_add(16) >= u32::MAX as usize {
                offset.wrapping_sub(16)
            } else {
                offset.wrapping_add(16)
            };
        f.emit_u64_v(offset2);
        // int32_t main(int32_t, int32_t, int32_t)
        // S128 a = load(index + offset)
        // S128 b = load(index + offset2)
        // S128 c = a ^ b
        // return lane(c, 0) ^ lane(c, 1) ^ lane(c, 2) ^ lane(c, 3)
        if i == 0 {
            // a = load(index + offset)
            f.emit_get_local(index);
            f.emit_with_prefix(EXPR_S128_LOAD_MEM);
            f.emit_u32_v_u32((align | 0x40) as u32);
            f.emit_u32_v_u32(memory_index0 as u32);
            f.emit_u64_v(offset);
            // b = load(index + offset2)
            f.emit_get_local(index);
            f.emit_with_prefix(EXPR_S128_LOAD_MEM);
            f.emit_u32_v_u32((align | 0x40) as u32);
            f.emit_u32_v_u32(memory_index0 as u32);
            f.emit_u64_v(offset2);
            // c = a ^ b
            f.emit_with_prefix(EXPR_S128_XOR);
            let xor_result = f.add_local(WASM_S128.to_value_type());
            f.emit_tee_local(xor_result);
            f.emit_with_prefix(EXPR_I32X4_EXTRACT_LANE);
            f.emit_byte(0);
            f.emit_get_local(xor_result);
            f.emit_with_prefix(EXPR_I32X4_EXTRACT_LANE);
            f.emit_byte(1);
            // lane(c, 0) ^ lane(c, 1)
            f.emit(EXPR_I32_XOR);
            f.emit_get_local(xor_result);
            f.emit_with_prefix(EXPR_I32X4_EXTRACT_LANE);
            f.emit_byte(2);
            f.emit_get_local(xor_result);
            f.emit_with_prefix(EXPR_I32X4_EXTRACT_LANE);
            f.emit_byte(3);
            // lane(c, 2) ^ lane(c, 3)
            f.emit(EXPR_I32_XOR);
            // lane(c, 0) ^ lane(c, 1) ^ lane(c, 2) ^ lane(c, 3)
            f.emit(EXPR_I32_XOR);
        }
        f.emit(EXPR_END);
        if i == 0 {
            builder.add_export(string_view::of(c"main"), f);
        }
    }
    let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
    builder.write_to(buffer.p());
    vector_of_with_size(buffer.data(), buffer.size())
}

/// Other function signatures: return void with random params.
pub static NO_RETURN_TYPE: rt::Const<Vector<ValueType>> = rt::Const::new(rt::zeroed());
