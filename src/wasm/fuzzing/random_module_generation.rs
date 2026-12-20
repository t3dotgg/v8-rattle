// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/fuzzing/random-module-generation.cc, src/wasm/fuzzing/random-module-generation.h

use crate::include::v8_maybe::{Destroy, NewWithZone};
use crate::lib::map;
use crate::lib::algorithm::{all_of_value_type, copy_n_ptr};
use crate::lib::array::array;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{ne_2, reverse_iterator};
use crate::lib::map::{MapConstIteratorU8, MapU8};
use crate::lib::memory::allocator;
use crate::lib::optional::{
    NULLOPT, OptionalGeneratorRecursionScope, OptionalMoveBaseModuleTypeIndex, optional, optional_2,
};
use crate::lib::set::SetU32Allocator;
use crate::lib::span::span;
use crate::lib::string::{add, string};
use crate::lib::string_view::string_view;
use crate::lib::tree::{TreeNodeU8, __tree_const_iterator, __tree_node_2, ne_tree_const_iterator};
use crate::lib::utility::pair;
use crate::lib::vector::{VectorValueType, vector};
use crate::src::base::enum_set::EnumSet;
use crate::src::base::iterator::reversed;
use crate::src::base::logging::{check, check_ge, cmp_eq_impl_i32_lhs, fatal, unimplemented, unreachable, v8_fatal};
use crate::src::base::macros::arraysize;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strings::sn_print_f;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::vector::{
    ConstVector, Vector, vector_of, vector_of_2, vector_of_array_2, vector_of_initializer_list, vector_of_with_size,
};
use crate::src::codegen::signature::{FixedSizeSignature, FixedSizeSignature0, FunctionSig, SignatureBuilder};
use crate::src::common::globals::{MAX_UINT32, SIMD128_SIZE};
use crate::src::copies::base::logging::cmp_eq_impl_module_type_index;
use crate::src::copies::base::small_vector::INLINE_SIZE_32;
use crate::src::copies::lib::tuple::TupleValueTypeVector;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::wasm::struct_types::{ArrayType, BuilderImpl, ComputeOffsets, StructType, StructTypeBase};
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
    ImportEncoding, WasmElemSegmentEntry, WasmElemSegmentEntryKind, WasmFunctionBuilder, WasmModuleBuilder,
    WasmModuleBuilderWasmElemSegment, ZoneBuffer,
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
    pub sig: *const FunctionSig,
    pub sig_index: ModuleTypeIndex,
    pub module_name: string,
    pub index: u32,
}

impl ExportData {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            name: string::new_move(&raw mut (*other).name),
            sig: (*other).sig,
            sig_index: (*other).sig_index,
            module_name: string::new_move(&raw mut (*other).module_name),
            index: (*other).index,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        string::destroy(&raw mut (*this).module_name);
        string::destroy(&raw mut (*this).name);
    }
}

rt::forward!(ExportData as NewWithZone<*mut ExportData, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(ExportData as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl ExportData {
    #[inline]
    pub unsafe fn new(name: *mut string, sig: *const FunctionSig, module_name: *mut string, index: u32) -> Self {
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
    unsafe fn destroy(this: *mut ExportData) { ExportData::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleGenerationOptions {
    pub base: EnumSet<WasmModuleGenerationOption>,
}

impl WasmModuleGenerationOptions {
    /// Implicitly construct from a `base::EnumSet` (this allows to use `EnumSet`'s
    /// operators on a `WasmModuleGenerationOptions` object).
    #[inline]
    pub unsafe fn new(options: EnumSet<WasmModuleGenerationOption>) -> Self { Self { base: options } }

    #[inline]
    pub unsafe fn generate_simd(self) -> bool { self.base.contains(WasmModuleGenerationOption::GenerateSIMD) }

    #[inline]
    pub unsafe fn generate_wasm_gc(self) -> bool { self.base.contains(WasmModuleGenerationOption::GenerateWasmGC) }

    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn mvp() -> Self { Self::new(<EnumSet<WasmModuleGenerationOption>>::new()) }

    #[inline]
    pub unsafe fn simd() -> Self {
        Self::new(EnumSet::<WasmModuleGenerationOption, i32> { bits: 1, _of: std::marker::PhantomData })
    }

    #[inline]
    pub unsafe fn wasm_gc() -> Self {
        Self::new(EnumSet::<WasmModuleGenerationOption, i32> { bits: 2, _of: std::marker::PhantomData })
    }

    #[inline]
    pub unsafe fn all() -> Self {
        Self::new(EnumSet::<WasmModuleGenerationOption, i32> { bits: 3, _of: std::marker::PhantomData })
    }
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
    pub data: ConstVector<u8>,
    /// The RNG is used for generating random values (i32.consts etc.) for which
    /// the quality of the input is less important.
    pub rng: RandomNumberGenerator,
}

impl DataRange {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: ConstVector<u8>, seed: isize) {
        (*this).data = data;
        RandomNumberGenerator::construct_with_seed(
            &raw mut (*this).rng,
            if seed == -1 { Self::get_isize(this) } else { seed },
        );
    }

    /// To generate wasm simd opcodes that can be merged into 256-bit in revec
    /// phase.
    #[inline]
    pub unsafe fn clone(ret: *mut Self, this: *const Self) {
        Self::construct(ret, (*this).data, RandomNumberGenerator::initial_seed(&raw const (*this).rng));
    }

    /// Don't accidentally pass DataRange by value. This will reuse bytes and might
    /// lead to OOM because the end might not be reached.
    /// Define move constructor and move assignment, disallow copy constructor and
    /// copy assignment (below).
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let this = Self { data: (*other).data, rng: (*other).rng };
        (*other).data = ConstVector::<u8>::new();
        this
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).data.size() }

    #[inline]
    pub unsafe fn split(ret: *mut Self, this: *mut Self) {
        // As we might split many times, only use 2 bytes if the data size is large.
        let random_choice =
            if (*this).data.size() > u8::MAX as usize { Self::get_u16(this) as i32 } else { Self::get_u8(this) as i32 }
                as u16;
        let num_bytes = rt::rem(random_choice as usize, (*this).data.size().max(1)) as u16;
        let new_seed = RandomNumberGenerator::initial_seed(&raw const (*this).rng)
            ^ RandomNumberGenerator::next_int64(&raw mut (*this).rng);
        Self::construct(ret, (*this).data.sub_vector(0, num_bytes as usize), new_seed);
        ConstVector::<u8>::add_assign(&raw mut (*this).data, num_bytes as usize);
    }

    #[inline]
    pub unsafe fn get_pseudo_random_f64(this: *mut Self) -> f64 {
        // Special handling for signed integers: Calling getPseudoRandom<int32_t, 1>
        // () should be equal to getPseudoRandom<int8_t>(). (The next_bytes() below
        // does not achieve that due to depending on endianness and either never
        // generating negative values or filling in the highest significant bits
        // which would be unexpected).
        let mut result: f64 = 0.0;
        RandomNumberGenerator::next_bytes(&raw mut (*this).rng, &raw mut result as *mut rt::c_void, 8);
        result
    }

    #[inline]
    pub unsafe fn get_pseudo_random_f32(this: *mut Self) -> f32 {
        // Special handling for signed integers: Calling getPseudoRandom<int32_t, 1>
        // () should be equal to getPseudoRandom<int8_t>(). (The next_bytes() below
        // does not achieve that due to depending on endianness and either never
        // generating negative values or filling in the highest significant bits
        // which would be unexpected).
        let mut result: f32 = 0.0;
        RandomNumberGenerator::next_bytes(&raw mut (*this).rng, &raw mut result as *mut rt::c_void, 4);
        result
    }

    #[inline]
    pub unsafe fn get_pseudo_random_i32<const MAX_BYTES: usize>(this: *mut Self) -> i32 {
        // Special handling for signed integers: Calling getPseudoRandom<int32_t, 1>
        // () should be equal to getPseudoRandom<int8_t>(). (The next_bytes() below
        // does not achieve that due to depending on endianness and either never
        // generating negative values or filling in the highest significant bits
        // which would be unexpected).
        match MAX_BYTES {
            1 => Self::get_pseudo_random_u8(this) as i8 as i32,
            2 => Self::get_pseudo_random_u16(this) as i16 as i32,
            4 => Self::get_pseudo_random::<4>(this) as i32,
            _ => Self::get_pseudo_random::<MAX_BYTES>(this) as i32,
        }
    }

    #[inline]
    pub unsafe fn get_pseudo_random_isize<const MAX_BYTES: usize>(this: *mut Self) -> isize {
        // Special handling for signed integers: Calling getPseudoRandom<int32_t, 1>
        // () should be equal to getPseudoRandom<int8_t>(). (The next_bytes() below
        // does not achieve that due to depending on endianness and either never
        // generating negative values or filling in the highest significant bits
        // which would be unexpected).
        match MAX_BYTES {
            1 => Self::get_pseudo_random_u8(this) as i8 as isize,
            2 => Self::get_pseudo_random_u16(this) as i16 as isize,
            4 => Self::get_pseudo_random::<4>(this) as i32 as isize,
            _ => Self::get_pseudo_random_usize::<MAX_BYTES>(this) as isize,
        }
    }

    #[inline]
    pub unsafe fn get_pseudo_random<const MAX_BYTES: usize>(this: *mut Self) -> u32 {
        // Special handling for signed integers: Calling getPseudoRandom<int32_t, 1>
        // () should be equal to getPseudoRandom<int8_t>(). (The next_bytes() below
        // does not achieve that due to depending on endianness and either never
        // generating negative values or filling in the highest significant bits
        // which would be unexpected).
        let mut result: u32 = 0;
        RandomNumberGenerator::next_bytes(&raw mut (*this).rng, &raw mut result as *mut rt::c_void, MAX_BYTES);
        result
    }

    #[inline]
    pub unsafe fn get_pseudo_random_usize<const MAX_BYTES: usize>(this: *mut Self) -> usize {
        // Special handling for signed integers: Calling getPseudoRandom<int32_t, 1>
        // () should be equal to getPseudoRandom<int8_t>(). (The next_bytes() below
        // does not achieve that due to depending on endianness and either never
        // generating negative values or filling in the highest significant bits
        // which would be unexpected).
        let mut result: usize = 0;
        RandomNumberGenerator::next_bytes(&raw mut (*this).rng, &raw mut result as *mut rt::c_void, MAX_BYTES);
        result
    }

    #[inline]
    pub unsafe fn get_pseudo_random_u8(this: *mut Self) -> u8 {
        // Special handling for signed integers: Calling getPseudoRandom<int32_t, 1>
        // () should be equal to getPseudoRandom<int8_t>(). (The next_bytes() below
        // does not achieve that due to depending on endianness and either never
        // generating negative values or filling in the highest significant bits
        // which would be unexpected).
        let mut result: u8 = 0;
        RandomNumberGenerator::next_bytes(&raw mut (*this).rng, &raw mut result as *mut rt::c_void, 1);
        result
    }

    #[inline]
    pub unsafe fn get_pseudo_random_u16(this: *mut Self) -> u16 {
        // Special handling for signed integers: Calling getPseudoRandom<int32_t, 1>
        // () should be equal to getPseudoRandom<int8_t>(). (The next_bytes() below
        // does not achieve that due to depending on endianness and either never
        // generating negative values or filling in the highest significant bits
        // which would be unexpected).
        let mut result: u16 = 0;
        RandomNumberGenerator::next_bytes(&raw mut (*this).rng, &raw mut result as *mut rt::c_void, 2);
        result
    }

    #[inline]
    pub unsafe fn get_isize(this: *mut Self) -> isize {
        // Bool needs special handling (see template specialization below).
        // We want to support the case where we have less than sizeof(T) bytes
        // remaining in the slice. We'll just use what we have, so we get a bit of
        // randomness when there are still some bytes left. If size == 0, get<T>()
        // returns the type's value-initialized value.
        let num_bytes: usize = size_of::<isize>().min((*this).data.size());
        let mut result: isize = 0;
        rt::memcpy(&raw mut result as *mut rt::c_void, (*this).data.begin() as *const rt::c_void, num_bytes);
        ConstVector::<u8>::add_assign(&raw mut (*this).data, num_bytes);
        result
    }

    #[inline]
    pub unsafe fn get_u8(this: *mut Self) -> u8 {
        // Bool needs special handling (see template specialization below).
        // We want to support the case where we have less than sizeof(T) bytes
        // remaining in the slice. We'll just use what we have, so we get a bit of
        // randomness when there are still some bytes left. If size == 0, get<T>()
        // returns the type's value-initialized value.
        let num_bytes: usize = size_of::<u8>().min((*this).data.size());
        let mut result: u8 = 0;
        rt::memcpy(&raw mut result as *mut rt::c_void, (*this).data.begin() as *const rt::c_void, num_bytes);
        ConstVector::<u8>::add_assign(&raw mut (*this).data, num_bytes);
        result
    }

    #[inline]
    pub unsafe fn get_u32(this: *mut Self) -> u32 {
        // Bool needs special handling (see template specialization below).
        // We want to support the case where we have less than sizeof(T) bytes
        // remaining in the slice. We'll just use what we have, so we get a bit of
        // randomness when there are still some bytes left. If size == 0, get<T>()
        // returns the type's value-initialized value.
        let num_bytes: usize = size_of::<u32>().min((*this).data.size());
        let mut result: u32 = 0;
        rt::memcpy(&raw mut result as *mut rt::c_void, (*this).data.begin() as *const rt::c_void, num_bytes);
        ConstVector::<u8>::add_assign(&raw mut (*this).data, num_bytes);
        result
    }

    #[inline]
    pub unsafe fn get_usize(this: *mut Self) -> usize {
        // Bool needs special handling (see template specialization below).
        // We want to support the case where we have less than sizeof(T) bytes
        // remaining in the slice. We'll just use what we have, so we get a bit of
        // randomness when there are still some bytes left. If size == 0, get<T>()
        // returns the type's value-initialized value.
        let num_bytes: usize = size_of::<usize>().min((*this).data.size());
        let mut result: usize = 0;
        rt::memcpy(&raw mut result as *mut rt::c_void, (*this).data.begin() as *const rt::c_void, num_bytes);
        ConstVector::<u8>::add_assign(&raw mut (*this).data, num_bytes);
        result
    }

    #[inline]
    pub unsafe fn get_u16(this: *mut Self) -> u16 {
        // Bool needs special handling (see template specialization below).
        // We want to support the case where we have less than sizeof(T) bytes
        // remaining in the slice. We'll just use what we have, so we get a bit of
        // randomness when there are still some bytes left. If size == 0, get<T>()
        // returns the type's value-initialized value.
        let num_bytes: usize = size_of::<u16>().min((*this).data.size());
        let mut result: u16 = 0;
        rt::memcpy(&raw mut result as *mut rt::c_void, (*this).data.begin() as *const rt::c_void, num_bytes);
        ConstVector::<u8>::add_assign(&raw mut (*this).data, num_bytes);
        result
    }

    /// Explicit specialization must be defined outside of class body.
    pub unsafe fn get_bool(this: *mut Self) -> bool {
        // The general implementation above is not instantiable for bool, as that
        // would cause undefinied behaviour when memcpy'ing random bytes to the
        // bool. This can result in different observable side effects when invoking
        // get<bool> between debug and release version, which eventually makes the
        // code output different as well as raising various unrecoverable errors on
        // runtime.
        // Hence we specialize get<bool> to consume a full byte and use the least
        // significant bit only (0 == false, 1 == true).
        Self::get_u8(this) as i32 % 2 != 0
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
    data: *mut DataRange,
    num_nullable_types: u32,
    num_non_nullable_types: u32,
    include_numeric_types: IncludeNumericTypes,
    include_packed_types: IncludePackedTypes,
    include_all_generics: IncludeAllGenerics,
    include_s128: IncludeS128,
) -> ValueType {
    // Create and fill a vector of potential types to choose from.
    rt::object!(SmallVector<ValueType, 32>, types = <SmallVector<ValueType, 32>>::construct::<{ INLINE_SIZE_32 }>());
    // Numeric non-wasmGC types.
    if !matches!(include_numeric_types, IncludeNumericTypes::ExcludeNumericTypes) {
        // Many "general-purpose" instructions return i32, so give that a higher
        // probability (such as 3x).
        <SmallVector<ValueType, 32>>::insert_initializer_list(
            types,
            <SmallVector<ValueType, 32>>::end_mut(types),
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
            <SmallVector<ValueType, 32>>::push_back(types, WASM_S128.to_value_type());
        }
    }
    // The MVP types: apart from numeric types, contains only the non-nullable
    // funcRef. We don't add externRef, because for externRef globals we generate
    // initialiser expressions where we need wasmGC types. Also, externRef is not
    // really useful for the MVP fuzzer, as there is nothing that we could
    // generate.
    <SmallVector<ValueType, 32>>::push_back(types, WASM_FUNC_REF.base.to_value_type());
    // wasm_gc types (including user-defined types).
    // Decide if the return type will be nullable or not.
    let nullable: bool = if options.generate_wasm_gc() { DataRange::get_bool(data) } else { false };
    if options.generate_wasm_gc() {
        <SmallVector<ValueType, 32>>::push_back(types, WASM_I31_REF.base.to_value_type());
        if !matches!(include_numeric_types, IncludeNumericTypes::ExcludeNumericTypes)
            && !matches!(include_packed_types, IncludePackedTypes::ExcludePackedTypes)
        {
            <SmallVector<ValueType, 32>>::insert_initializer_list(
                types,
                <SmallVector<ValueType, 32>>::end_mut(types),
                initializer_list::of(&[WASM_I8.to_value_type(), WASM_I16.to_value_type()]),
            );
        }
        if nullable {
            <SmallVector<ValueType, 32>>::insert_initializer_list(
                types,
                <SmallVector<ValueType, 32>>::end_mut(types),
                initializer_list::of(&[
                    WASM_NULL_REF.base.to_value_type(),
                    WASM_NULL_EXTERN_REF.base.to_value_type(),
                    WASM_NULL_FUNC_REF.base.to_value_type(),
                ]),
            );
        }
        if nullable || !matches!(include_all_generics, IncludeAllGenerics::ExcludeSomeGenerics) {
            <SmallVector<ValueType, 32>>::insert_initializer_list(
                types,
                <SmallVector<ValueType, 32>>::end_mut(types),
                initializer_list::of(&[
                    WASM_STRUCT_REF.base.to_value_type(),
                    WASM_ARRAY_REF.base.to_value_type(),
                    WASM_ANY_REF.base.to_value_type(),
                    WASM_EQ_REF.base.to_value_type(),
                    WASM_EXTERN_REF.base.to_value_type(),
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
    let chosen_id = rt::rem(
        DataRange::get_u8(data) as usize,
        <SmallVector<ValueType, 32>>::size(types).wrapping_add(num_user_defined_types as usize),
    ) as u32;
    let nullability: Nullability = if nullable { Nullability::Nullable } else { Nullability::NonNullable };
    if chosen_id as usize >= <SmallVector<ValueType, 32>>::size(types) {
        // Return user-defined type.
        // unknown
        return ValueType::ref_maybe_null_module_type_index(
            ModuleTypeIndex {
                base: TypeIndex { index: chosen_id.wrapping_sub(<SmallVector<ValueType, 32>>::size(types) as u32) },
            },
            nullability,
            SharedFlag::new(false),
            RefTypeKind::Other,
        );
    }
    // If returning a reference type, fix its nullability according to {nullable}.
    if (*<SmallVector<ValueType, 32>>::index_mut(types, chosen_id as usize)).base.is_ref() {
        return ValueType::ref_maybe_null(
            (*<SmallVector<ValueType, 32>>::index_mut(types, chosen_id as usize)).heap_type(),
            nullability,
        );
    }
    // Otherwise, just return the picked type.
    *<SmallVector<ValueType, 32>>::index_mut(types, chosen_id as usize)
}

pub unsafe fn get_value_type(options: WasmModuleGenerationOptions, data: *mut DataRange, num_types: u32) -> ValueType {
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

pub unsafe fn generate_passive_data_segment(range: *mut DataRange, builder: *mut WasmModuleBuilder) {
    let length = DataRange::get_u8(range) as i32 % 65;
    let mut data = ZoneVector::<u8>::with_size_u8(length as usize, WasmModuleBuilder::zone(builder));
    for i in 0..length {
        *ZoneVector::<u8>::index_mut(&raw mut data, i as usize) = DataRange::get_pseudo_random_u8(range);
    }
    WasmModuleBuilder::add_passive_data_segment(
        builder,
        ZoneVector::<u8>::data_mut(&raw mut data),
        ZoneVector::<u8>::size(&raw const data) as u32,
    );
}

pub unsafe fn generate_ref_type_element_segment(
    range: *mut DataRange,
    builder: *mut WasmModuleBuilder,
    element_type: ValueType,
) -> u32 {
    rt::local!(
        segment = WasmModuleBuilderWasmElemSegment::construct_with_declarative(
            WasmModuleBuilder::zone(builder),
            element_type,
            false,
            WasmInitExpr::ref_null_const(element_type.heap_type())
        )
    );
    let element_count = (DataRange::get_u8(range) as i32 % 11) as usize;
    for _ in 0..element_count {
        ZoneVector::<WasmElemSegmentEntry>::emplace_back_3::<WasmElemSegmentEntryKind, u32>(
            &raw mut (*segment).entries,
            &mut WasmElemSegmentEntryKind::RefNullEntry,
            &mut element_type.ref_index().base.index,
        );
    }
    {
        rt::local!(t = WasmModuleBuilderWasmElemSegment::construct_move(segment));
        WasmModuleBuilder::add_element_segment(builder, t)
    }
}

pub unsafe fn generate_types(
    ret: *mut vector<ValueType, allocator<ValueType>>,
    options: WasmModuleGenerationOptions,
    data: *mut DataRange,
    num_ref_types: u32,
) {
    *ret = vector::<ValueType, allocator<ValueType>>::new();
    let _types = rt::guard(ret);
    let num_params = DataRange::get_u8(data) as i32 % (MAX_PARAMETERS + 1);
    vector::<ValueType, allocator<ValueType>>::reserve(ret, num_params as usize);
    for _ in 0..num_params {
        vector::<ValueType, allocator<ValueType>>::push_back_move(ret, get_value_type(options, data, num_ref_types));
    }
    core::mem::forget(_types);
}

pub unsafe fn create_signature(
    zone: *mut Zone,
    param_types: ConstVector<ValueType>,
    return_types: ConstVector<ValueType>,
) -> *mut FunctionSig {
    let mut builder = SignatureBuilder::<FunctionSig, ValueType>::new(zone, return_types.size(), param_types.size());
    for type_ in rt::each(param_types.begin(), param_types.end()) {
        SignatureBuilder::<FunctionSig, ValueType>::add_param(&raw mut builder, *type_);
    }
    for type_ in rt::each(return_types.begin(), return_types.end()) {
        SignatureBuilder::<FunctionSig, ValueType>::add_return(&raw mut builder, *type_);
    }
    SignatureBuilder::<FunctionSig, ValueType>::get(&raw const builder)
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
    pub unsafe fn new() -> Self { Self { kinds: vector::<RefTypeKind, allocator<RefTypeKind>>::new() } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<RefTypeKind, allocator<RefTypeKind>>::destroy(&raw mut (*this).kinds);
    }

    #[inline]
    pub unsafe fn init(this: *mut Self, builder: *mut WasmModuleBuilder) {
        let num_types = WasmModuleBuilder::num_types(builder) as u32;
        vector::<RefTypeKind, allocator<RefTypeKind>>::resize_usize(&raw mut (*this).kinds, num_types as usize);
        const { assert!(RefTypeKind::Array as u8 == RefTypeKind::Array as u8) };
        const { assert!(RefTypeKind::Struct as u8 == RefTypeKind::Struct as u8) };
        const { assert!(RefTypeKind::Function as u8 == RefTypeKind::Function as u8) };
        const { assert!(RefTypeKind::Cont as u8 == RefTypeKind::Cont as u8) };
        for i in 0..num_types {
            *vector::<RefTypeKind, allocator<RefTypeKind>>::index_mut(&raw mut (*this).kinds, i as usize) =
                RefTypeKind::from_raw(
                    (*WasmModuleBuilder::get_type_unsafe(builder, ModuleTypeIndex { base: TypeIndex { index: i } }))
                        .kind as u8,
                );
        }
    }

    #[inline]
    pub unsafe fn fixup_value_type(this: *const Self, type_: *mut ValueType) {
        if !(*type_).base.has_index() {
            return;
        }
        if !matches!((*type_).base.ref_type_kind(), RefTypeKind::Other) {
            return;
        }
        ValueTypeBase::populate(
            type_ as *mut ValueTypeBase,
            SharedFlag::new(false),
            *vector::<RefTypeKind, allocator<RefTypeKind>>::index(
                &raw const (*this).kinds,
                (*type_).ref_index().base.index as usize,
            ),
        );
    }

    #[inline]
    pub unsafe fn fixup_typedef(this: *const Self, type_: *mut TypeDefinition) {
        match (*type_).kind {
            TypeDefinition::FUNCTION => {
                let all = FunctionSig::all((*type_).function_sig);
                let storage = all.begin() as *mut ValueType;
                let count = all.size();
                for i in 0..count {
                    Self::fixup_value_type(this, storage.add(i));
                }
            }
            TypeDefinition::STRUCT => {
                let count = StructTypeBase::field_count(*(*type_).struct_type() as *const StructTypeBase) as usize;
                let storage = StructType::fields(*(*type_).struct_type()).begin() as *mut ValueType;
                for i in 0..count {
                    Self::fixup_value_type(this, storage.add(i));
                }
            }
            TypeDefinition::ARRAY => {
                Self::fixup_value_type(
                    this,
                    ArrayType::element_type_writable_ptr(*(*type_).array_type() as *mut ArrayType),
                );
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
    unsafe fn destroy(this: *mut TypesFixer) { TypesFixer::destroy(this) }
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
    pub unsafe fn get_alternatives(
        this: *const Self,
        options: WasmModuleGenerationOptions,
    ) -> ConstVector<rt::MemberFn> {
        match options.base.to_integral() {
            // 0
            0 => {
                return vector_of_2::<
                    *const array<rt::MemberFn, NUM_MVP>,
                    ConstVector<rt::MemberFn>,
                    *const rt::MemberFn,
                    array<rt::MemberFn, NUM_MVP>,
                >(&raw const (*this).mvp);
            }
            // 1
            1 => {
                return vector_of_2::<
                    *const array<rt::MemberFn, N>,
                    ConstVector<rt::MemberFn>,
                    *const rt::MemberFn,
                    array<rt::MemberFn, N>,
                >(&raw const (*this).simd);
            }
            // 2
            2 => {
                return vector_of_2::<
                    *const array<rt::MemberFn, M>,
                    ConstVector<rt::MemberFn>,
                    *const rt::MemberFn,
                    array<rt::MemberFn, M>,
                >(&raw const (*this).wasmgc);
            }
            // 3
            3 => {
                return vector_of_2::<
                    *const array<rt::MemberFn, K>,
                    ConstVector<rt::MemberFn>,
                    *const rt::MemberFn,
                    array<rt::MemberFn, K>,
                >(&raw const (*this).all);
            }
            _ => {}
        }
        unreachable!()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BodyGen {
    pub options: WasmModuleGenerationOptions,
    pub builder: *mut WasmFunctionBuilder,
    pub blocks: VectorValueType,
    pub functions: *const vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>,
    pub function_types: vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>,
    pub locals: vector<ValueType, allocator<ValueType>>,
    pub globals: vector<ValueType, allocator<ValueType>>,
    /// indexes into {globals}.
    pub mutable_globals: vector<u8, allocator<u8>>,
    pub recursion_depth: u32,
    pub catch_blocks: vector<i32, allocator<i32>>,
    pub structs: *const vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>,
    pub arrays: *const vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>,
    pub string_imports: *const StringImports,
    pub module_imports: *mut vector<ExportData, allocator<ExportData>>,
    pub types_fixer: *const TypesFixer,
    pub locals_initialized: bool,
}

impl BodyGen {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        (*this).options = (*other).options;
        (*this).builder = (*other).builder;
        (*this).blocks = VectorValueType::new_copy_vector_vector(&raw const (*other).blocks);
        (*this).functions = (*other).functions;
        (*this).function_types =
            vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::new_copy(&raw const (*other).function_types);
        (*this).locals = vector::<ValueType, allocator<ValueType>>::new_copy(&raw const (*other).locals);
        (*this).globals = vector::<ValueType, allocator<ValueType>>::new_copy(&raw const (*other).globals);
        (*this).mutable_globals = vector::<u8, allocator<u8>>::new_copy_vector(&raw const (*other).mutable_globals);
        (*this).recursion_depth = (*other).recursion_depth;
        (*this).catch_blocks = vector::<i32, allocator<i32>>::new_copy(&raw const (*other).catch_blocks);
        (*this).structs = (*other).structs;
        (*this).arrays = (*other).arrays;
        (*this).string_imports = (*other).string_imports;
        (*this).module_imports = (*other).module_imports;
        (*this).types_fixer = (*other).types_fixer;
        (*this).locals_initialized = (*other).locals_initialized;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<i32, allocator<i32>>::destroy(&raw mut (*this).catch_blocks);
        vector::<u8, allocator<u8>>::destroy(&raw mut (*this).mutable_globals);
        vector::<ValueType, allocator<ValueType>>::destroy(&raw mut (*this).globals);
        vector::<ValueType, allocator<ValueType>>::destroy(&raw mut (*this).locals);
        vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::destroy(&raw mut (*this).function_types);
        VectorValueType::destroy_2(&raw mut (*this).blocks);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockScope {
    pub gen_: *mut BodyGen,
    pub emit_end: bool,
}

impl BlockScope {
    #[inline]
    pub unsafe fn new(
        gen_: *mut BodyGen,
        block_type: WasmOpcode,
        param_types: ConstVector<ValueType>,
        result_types: ConstVector<ValueType>,
        br_types: ConstVector<ValueType>,
        emit_end: bool,
    ) -> Self {
        let this = Self { gen_, emit_end };
        VectorValueType::emplace_back_9::<*const ValueType, *const ValueType, *const ValueType, *const ValueType>(
            &raw mut (*gen_).blocks,
            &mut br_types.begin(),
            &mut br_types.end(),
        );
        WasmFunctionBuilder::emit_byte((*gen_).builder, block_type as u8);
        if param_types.size() == 0 && result_types.size() == 0 {
            WasmFunctionBuilder::emit_value_type((*gen_).builder, WASM_VOID.base.to_value_type());
            return this;
        }
        if param_types.size() == 0 && result_types.size() == 1 {
            WasmFunctionBuilder::emit_value_type((*gen_).builder, *result_types.index(0));
            return this;
        }
        // Multi-value block.
        let zone = WasmModuleBuilder::zone(WasmFunctionBuilder::builder((*gen_).builder));
        let mut builder =
            SignatureBuilder::<FunctionSig, ValueType>::new(zone, result_types.size(), param_types.size());
        for type_ in rt::each(param_types.begin(), param_types.end()) {
            SignatureBuilder::<FunctionSig, ValueType>::add_param(&raw mut builder, *type_);
        }
        for type_ in rt::each(result_types.begin(), result_types.end()) {
            SignatureBuilder::<FunctionSig, ValueType>::add_return(&raw mut builder, *type_);
        }
        let sig = SignatureBuilder::<FunctionSig, ValueType>::get(&raw const builder);
        let is_final = true;
        let sig_id = WasmModuleBuilder::add_signature(
            WasmFunctionBuilder::builder((*gen_).builder),
            sig,
            is_final,
            NO_SUPER_TYPE,
        );
        WasmFunctionBuilder::emit_i32_v((*gen_).builder, sig_id);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*this).emit_end {
            WasmFunctionBuilder::emit((*(*this).gen_).builder, EXPR_END);
        }
        VectorValueType::pop_back_2(&raw mut (*(*this).gen_).blocks);
    }
}

impl rt::Destroy for BlockScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut BlockScope) { BlockScope::destroy(this) }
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
    pub unsafe fn new() -> Self { Self { index: 0, type_: WASM_VOID.base.to_value_type() } }

    #[inline]
    pub unsafe fn with_index(index: u32, type_: ValueType) -> Self { Self { index, type_ } }

    #[inline]
    pub unsafe fn is_valid(self) -> bool { !WASM_VOID.base.eq(self.type_) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratorRecursionScope {
    pub gen_: *mut BodyGen,
}

impl GeneratorRecursionScope {
    #[inline]
    pub unsafe fn new(gen_: *mut BodyGen) -> Self {
        let this = Self { gen_ };
        (*gen_).recursion_depth = (*gen_).recursion_depth.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*(*this).gen_).recursion_depth = (*(*this).gen_).recursion_depth.wrapping_sub(1);
    }
}

impl rt::Destroy for GeneratorRecursionScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut GeneratorRecursionScope) { GeneratorRecursionScope::destroy(this) }
}

impl BodyGen {
    #[inline]
    pub unsafe fn op_expr_f32_abs(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::F32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_F32_ABS);
    }

    #[inline]
    pub unsafe fn op_expr_f32_add(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::F32 as u8 }, { ValueKind::F32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_F32_ADD);
    }

    #[inline]
    pub unsafe fn op_expr_f32_ceil(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::F32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_F32_CEIL);
    }

    #[inline]
    pub unsafe fn op_expr_f32_convert_f64(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::F64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_F32_CONVERT_F64);
    }

    #[inline]
    pub unsafe fn op_expr_f32_copy_sign(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::F32 as u8 }, { ValueKind::F32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_F32_COPY_SIGN);
    }

    #[inline]
    pub unsafe fn op_expr_f32_div(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::F32 as u8 }, { ValueKind::F32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_F32_DIV);
    }

    #[inline]
    pub unsafe fn op_expr_f32_eq(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::F32 as u8 }, { ValueKind::F32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_F32_EQ);
    }

    #[inline]
    pub unsafe fn op_expr_f32_floor(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::F32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_F32_FLOOR);
    }

    #[inline]
    pub unsafe fn op_expr_f32_ge(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::F32 as u8 }, { ValueKind::F32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_F32_GE);
    }

    #[inline]
    pub unsafe fn op_expr_f32_lt(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::F32 as u8 }, { ValueKind::F32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_F32_LT);
    }

    #[inline]
    pub unsafe fn op_expr_f32_max(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::F32 as u8 }, { ValueKind::F32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_F32_MAX);
    }

    #[inline]
    pub unsafe fn op_expr_f32_min(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::F32 as u8 }, { ValueKind::F32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_F32_MIN);
    }

    #[inline]
    pub unsafe fn op_expr_f32_mul(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::F32 as u8 }, { ValueKind::F32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_F32_MUL);
    }

    #[inline]
    pub unsafe fn op_expr_f32_ne(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::F32 as u8 }, { ValueKind::F32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_F32_NE);
    }

    #[inline]
    pub unsafe fn op_expr_f32_nearest_int(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::F32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_F32_NEAREST_INT);
    }

    #[inline]
    pub unsafe fn op_expr_f32_neg(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::F32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_F32_NEG);
    }

    #[inline]
    pub unsafe fn op_expr_f32_reinterpret_i32(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::I32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_F32_REINTERPRET_I32);
    }

    #[inline]
    pub unsafe fn op_expr_f32_s_convert_i32(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::I32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_F32_S_CONVERT_I32);
    }

    #[inline]
    pub unsafe fn op_expr_f32_s_convert_i64(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::I64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_F32_S_CONVERT_I64);
    }

    #[inline]
    pub unsafe fn op_expr_f32_sqrt(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::F32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_F32_SQRT);
    }

    #[inline]
    pub unsafe fn op_expr_f32_sub(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::F32 as u8 }, { ValueKind::F32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_F32_SUB);
    }

    #[inline]
    pub unsafe fn op_expr_f32_trunc(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::F32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_F32_TRUNC);
    }

    #[inline]
    pub unsafe fn op_expr_f32_u_convert_i32(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::I32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_F32_U_CONVERT_I32);
    }

    #[inline]
    pub unsafe fn op_expr_f32_u_convert_i64(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::I64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_F32_U_CONVERT_I64);
    }

    #[inline]
    pub unsafe fn op_expr_f64_abs(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::F64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_F64_ABS);
    }

    #[inline]
    pub unsafe fn op_expr_f64_add(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::F64 as u8 }, { ValueKind::F64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_F64_ADD);
    }

    #[inline]
    pub unsafe fn op_expr_f64_ceil(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::F64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_F64_CEIL);
    }

    #[inline]
    pub unsafe fn op_expr_f64_convert_f32(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::F32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_F64_CONVERT_F32);
    }

    #[inline]
    pub unsafe fn op_expr_f64_copy_sign(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::F64 as u8 }, { ValueKind::F64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_F64_COPY_SIGN);
    }

    #[inline]
    pub unsafe fn op_expr_f64_div(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::F64 as u8 }, { ValueKind::F64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_F64_DIV);
    }

    #[inline]
    pub unsafe fn op_expr_f64_eq(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::F64 as u8 }, { ValueKind::F64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_F64_EQ);
    }

    #[inline]
    pub unsafe fn op_expr_f64_floor(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::F64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_F64_FLOOR);
    }

    #[inline]
    pub unsafe fn op_expr_f64_ge(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::F64 as u8 }, { ValueKind::F64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_F64_GE);
    }

    #[inline]
    pub unsafe fn op_expr_f64_lt(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::F64 as u8 }, { ValueKind::F64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_F64_LT);
    }

    #[inline]
    pub unsafe fn op_expr_f64_max(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::F64 as u8 }, { ValueKind::F64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_F64_MAX);
    }

    #[inline]
    pub unsafe fn op_expr_f64_min(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::F64 as u8 }, { ValueKind::F64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_F64_MIN);
    }

    #[inline]
    pub unsafe fn op_expr_f64_mul(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::F64 as u8 }, { ValueKind::F64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_F64_MUL);
    }

    #[inline]
    pub unsafe fn op_expr_f64_ne(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::F64 as u8 }, { ValueKind::F64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_F64_NE);
    }

    #[inline]
    pub unsafe fn op_expr_f64_nearest_int(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::F64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_F64_NEAREST_INT);
    }

    #[inline]
    pub unsafe fn op_expr_f64_neg(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::F64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_F64_NEG);
    }

    #[inline]
    pub unsafe fn op_expr_f64_reinterpret_i64(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::I64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_F64_REINTERPRET_I64);
    }

    #[inline]
    pub unsafe fn op_expr_f64_s_convert_i32(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::I32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_F64_S_CONVERT_I32);
    }

    #[inline]
    pub unsafe fn op_expr_f64_s_convert_i64(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::I64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_F64_S_CONVERT_I64);
    }

    #[inline]
    pub unsafe fn op_expr_f64_sqrt(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::F64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_F64_SQRT);
    }

    #[inline]
    pub unsafe fn op_expr_f64_sub(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::F64 as u8 }, { ValueKind::F64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_F64_SUB);
    }

    #[inline]
    pub unsafe fn op_expr_f64_trunc(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::F64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_F64_TRUNC);
    }

    #[inline]
    pub unsafe fn op_expr_f64_u_convert_i32(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::I32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_F64_U_CONVERT_I32);
    }

    #[inline]
    pub unsafe fn op_expr_f64_u_convert_i64(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::I64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_F64_U_CONVERT_I64);
    }

    #[inline]
    pub unsafe fn op_expr_i32_add(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::I32 as u8 }, { ValueKind::I32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I32_ADD);
    }

    #[inline]
    pub unsafe fn op_expr_i32_and(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::I32 as u8 }, { ValueKind::I32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I32_AND);
    }

    #[inline]
    pub unsafe fn op_expr_i32_clz(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::I32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I32_CLZ);
    }

    #[inline]
    pub unsafe fn op_expr_i32_convert_i64(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::I64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I32_CONVERT_I64);
    }

    #[inline]
    pub unsafe fn op_expr_i32_ctz(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::I32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I32_CTZ);
    }

    #[inline]
    pub unsafe fn op_expr_i32_div_s(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::I32 as u8 }, { ValueKind::I32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I32_DIV_S);
    }

    #[inline]
    pub unsafe fn op_expr_i32_div_u(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::I32 as u8 }, { ValueKind::I32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I32_DIV_U);
    }

    #[inline]
    pub unsafe fn op_expr_i32_eq(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::I32 as u8 }, { ValueKind::I32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I32_EQ);
    }

    #[inline]
    pub unsafe fn op_expr_i32_eqz(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::I32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I32_EQZ);
    }

    #[inline]
    pub unsafe fn op_expr_i32_ge_s(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::I32 as u8 }, { ValueKind::I32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I32_GE_S);
    }

    #[inline]
    pub unsafe fn op_expr_i32_ge_u(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::I32 as u8 }, { ValueKind::I32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I32_GE_U);
    }

    #[inline]
    pub unsafe fn op_expr_i32_ior(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::I32 as u8 }, { ValueKind::I32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I32_IOR);
    }

    #[inline]
    pub unsafe fn op_expr_i32_lt_s(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::I32 as u8 }, { ValueKind::I32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I32_LT_S);
    }

    #[inline]
    pub unsafe fn op_expr_i32_lt_u(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::I32 as u8 }, { ValueKind::I32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I32_LT_U);
    }

    #[inline]
    pub unsafe fn op_expr_i32_mul(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::I32 as u8 }, { ValueKind::I32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I32_MUL);
    }

    #[inline]
    pub unsafe fn op_expr_i32_ne(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::I32 as u8 }, { ValueKind::I32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I32_NE);
    }

    #[inline]
    pub unsafe fn op_expr_i32_popcnt(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::I32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I32_POPCNT);
    }

    #[inline]
    pub unsafe fn op_expr_i32_reinterpret_f32(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::F32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I32_REINTERPRET_F32);
    }

    #[inline]
    pub unsafe fn op_expr_i32_rem_s(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::I32 as u8 }, { ValueKind::I32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I32_REM_S);
    }

    #[inline]
    pub unsafe fn op_expr_i32_rem_u(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::I32 as u8 }, { ValueKind::I32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I32_REM_U);
    }

    #[inline]
    pub unsafe fn op_expr_i32_rol(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::I32 as u8 }, { ValueKind::I32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I32_ROL);
    }

    #[inline]
    pub unsafe fn op_expr_i32_ror(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::I32 as u8 }, { ValueKind::I32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I32_ROR);
    }

    #[inline]
    pub unsafe fn op_expr_i32_s_convert_f32(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::F32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I32_S_CONVERT_F32);
    }

    #[inline]
    pub unsafe fn op_expr_i32_s_convert_f64(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::F64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I32_S_CONVERT_F64);
    }

    #[inline]
    pub unsafe fn op_expr_i32_shl(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::I32 as u8 }, { ValueKind::I32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I32_SHL);
    }

    #[inline]
    pub unsafe fn op_expr_i32_shr_s(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::I32 as u8 }, { ValueKind::I32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I32_SHR_S);
    }

    #[inline]
    pub unsafe fn op_expr_i32_shr_u(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::I32 as u8 }, { ValueKind::I32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I32_SHR_U);
    }

    #[inline]
    pub unsafe fn op_expr_i32_sub(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::I32 as u8 }, { ValueKind::I32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I32_SUB);
    }

    #[inline]
    pub unsafe fn op_expr_i32_u_convert_f32(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::F32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I32_U_CONVERT_F32);
    }

    #[inline]
    pub unsafe fn op_expr_i32_u_convert_f64(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::F64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I32_U_CONVERT_F64);
    }

    #[inline]
    pub unsafe fn op_expr_i32_xor(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::I32 as u8 }, { ValueKind::I32 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I32_XOR);
    }

    #[inline]
    pub unsafe fn op_expr_i64_add(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::I64 as u8 }, { ValueKind::I64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I64_ADD);
    }

    #[inline]
    pub unsafe fn op_expr_i64_and(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::I64 as u8 }, { ValueKind::I64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I64_AND);
    }

    #[inline]
    pub unsafe fn op_expr_i64_clz(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::I64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I64_CLZ);
    }

    #[inline]
    pub unsafe fn op_expr_i64_ctz(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::I64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I64_CTZ);
    }

    #[inline]
    pub unsafe fn op_expr_i64_div_s(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::I64 as u8 }, { ValueKind::I64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I64_DIV_S);
    }

    #[inline]
    pub unsafe fn op_expr_i64_div_u(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::I64 as u8 }, { ValueKind::I64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I64_DIV_U);
    }

    #[inline]
    pub unsafe fn op_expr_i64_eq(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::I64 as u8 }, { ValueKind::I64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I64_EQ);
    }

    #[inline]
    pub unsafe fn op_expr_i64_eqz(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::I64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I64_EQZ);
    }

    #[inline]
    pub unsafe fn op_expr_i64_ge_s(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::I64 as u8 }, { ValueKind::I64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I64_GE_S);
    }

    #[inline]
    pub unsafe fn op_expr_i64_ge_u(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::I64 as u8 }, { ValueKind::I64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I64_GE_U);
    }

    #[inline]
    pub unsafe fn op_expr_i64_ior(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::I64 as u8 }, { ValueKind::I64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I64_IOR);
    }

    #[inline]
    pub unsafe fn op_expr_i64_lt_s(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::I64 as u8 }, { ValueKind::I64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I64_LT_S);
    }

    #[inline]
    pub unsafe fn op_expr_i64_lt_u(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::I64 as u8 }, { ValueKind::I64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I64_LT_U);
    }

    #[inline]
    pub unsafe fn op_expr_i64_mul(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::I64 as u8 }, { ValueKind::I64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I64_MUL);
    }

    #[inline]
    pub unsafe fn op_expr_i64_ne(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::I64 as u8 }, { ValueKind::I64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I64_NE);
    }

    #[inline]
    pub unsafe fn op_expr_i64_popcnt(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::I64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I64_POPCNT);
    }

    #[inline]
    pub unsafe fn op_expr_i64_rem_s(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::I64 as u8 }, { ValueKind::I64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I64_REM_S);
    }

    #[inline]
    pub unsafe fn op_expr_i64_rem_u(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::I64 as u8 }, { ValueKind::I64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I64_REM_U);
    }

    #[inline]
    pub unsafe fn op_expr_i64_rol(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::I64 as u8 }, { ValueKind::I64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I64_ROL);
    }

    #[inline]
    pub unsafe fn op_expr_i64_ror(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::I64 as u8 }, { ValueKind::I64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I64_ROR);
    }

    #[inline]
    pub unsafe fn op_expr_i64_shl(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::I64 as u8 }, { ValueKind::I64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I64_SHL);
    }

    #[inline]
    pub unsafe fn op_expr_i64_shr_s(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::I64 as u8 }, { ValueKind::I64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I64_SHR_S);
    }

    #[inline]
    pub unsafe fn op_expr_i64_shr_u(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::I64 as u8 }, { ValueKind::I64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I64_SHR_U);
    }

    #[inline]
    pub unsafe fn op_expr_i64_sub(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::I64 as u8 }, { ValueKind::I64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I64_SUB);
    }

    #[inline]
    pub unsafe fn op_expr_i64_xor(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::I64 as u8 }, { ValueKind::I64 as u8 }>(this, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I64_XOR);
    }

    #[inline]
    pub unsafe fn op_expr_select_f32(this: *mut Self, data: *mut DataRange) {
        Self::generate_data_range::<{ ValueKind::F32 as u8 }, { ValueKind::F32 as u8 }, { ValueKind::I32 as u8 }>(
            this, data,
        );
        WasmFunctionBuilder::emit((*this).builder, EXPR_SELECT);
    }

    #[inline]
    pub unsafe fn op_expr_select_f64(this: *mut Self, data: *mut DataRange) {
        Self::generate_data_range::<{ ValueKind::F64 as u8 }, { ValueKind::F64 as u8 }, { ValueKind::I32 as u8 }>(
            this, data,
        );
        WasmFunctionBuilder::emit((*this).builder, EXPR_SELECT);
    }

    #[inline]
    pub unsafe fn op_expr_select_i32(this: *mut Self, data: *mut DataRange) {
        Self::generate_data_range::<{ ValueKind::I32 as u8 }, { ValueKind::I32 as u8 }, { ValueKind::I32 as u8 }>(
            this, data,
        );
        WasmFunctionBuilder::emit((*this).builder, EXPR_SELECT);
    }

    #[inline]
    pub unsafe fn op_expr_select_i64(this: *mut Self, data: *mut DataRange) {
        Self::generate_data_range::<{ ValueKind::I64 as u8 }, { ValueKind::I64 as u8 }, { ValueKind::I32 as u8 }>(
            this, data,
        );
        WasmFunctionBuilder::emit((*this).builder, EXPR_SELECT);
    }

    #[inline]
    pub unsafe fn block_value_type(
        this: *mut Self,
        param_types: ConstVector<ValueType>,
        return_types: ConstVector<ValueType>,
        data: *mut DataRange,
    ) {
        let _block_scope = rt::scoped(BlockScope::new(this, EXPR_BLOCK, param_types, return_types, return_types, true));
        Self::consume_and_generate(this, param_types, return_types, data);
    }

    #[inline]
    pub unsafe fn block_f32(this: *mut Self, data: *mut DataRange) {
        Self::block_value_type(
            this,
            ConstVector::<ValueType>::new(),
            vector_of_initializer_list::<ValueType>(initializer_list::of(&[ValueType::primitive_value_kind(
                ValueKind::F32,
            )])),
            data,
        );
    }

    #[inline]
    pub unsafe fn block_f64(this: *mut Self, data: *mut DataRange) {
        Self::block_value_type(
            this,
            ConstVector::<ValueType>::new(),
            vector_of_initializer_list::<ValueType>(initializer_list::of(&[ValueType::primitive_value_kind(
                ValueKind::F64,
            )])),
            data,
        );
    }

    #[inline]
    pub unsafe fn block_i32(this: *mut Self, data: *mut DataRange) {
        Self::block_value_type(
            this,
            ConstVector::<ValueType>::new(),
            vector_of_initializer_list::<ValueType>(initializer_list::of(&[ValueType::primitive_value_kind(
                ValueKind::I32,
            )])),
            data,
        );
    }

    #[inline]
    pub unsafe fn block_i64(this: *mut Self, data: *mut DataRange) {
        Self::block_value_type(
            this,
            ConstVector::<ValueType>::new(),
            vector_of_initializer_list::<ValueType>(initializer_list::of(&[ValueType::primitive_value_kind(
                ValueKind::I64,
            )])),
            data,
        );
    }

    #[inline]
    pub unsafe fn block_void(this: *mut Self, data: *mut DataRange) {
        Self::block_value_type(this, ConstVector::<ValueType>::new(), ConstVector::<ValueType>::new(), data);
    }

    #[inline]
    pub unsafe fn loop_value_type(
        this: *mut Self,
        param_types: ConstVector<ValueType>,
        return_types: ConstVector<ValueType>,
        data: *mut DataRange,
    ) {
        let _block_scope = rt::scoped(BlockScope::new(this, EXPR_LOOP, param_types, return_types, param_types, true));
        Self::consume_and_generate(this, param_types, return_types, data);
    }

    #[inline]
    pub unsafe fn loop_f32(this: *mut Self, data: *mut DataRange) {
        Self::loop_value_type(
            this,
            ConstVector::<ValueType>::new(),
            vector_of_initializer_list::<ValueType>(initializer_list::of(&[ValueType::primitive_value_kind(
                ValueKind::F32,
            )])),
            data,
        );
    }

    #[inline]
    pub unsafe fn loop_f64(this: *mut Self, data: *mut DataRange) {
        Self::loop_value_type(
            this,
            ConstVector::<ValueType>::new(),
            vector_of_initializer_list::<ValueType>(initializer_list::of(&[ValueType::primitive_value_kind(
                ValueKind::F64,
            )])),
            data,
        );
    }

    #[inline]
    pub unsafe fn loop_i32(this: *mut Self, data: *mut DataRange) {
        Self::loop_value_type(
            this,
            ConstVector::<ValueType>::new(),
            vector_of_initializer_list::<ValueType>(initializer_list::of(&[ValueType::primitive_value_kind(
                ValueKind::I32,
            )])),
            data,
        );
    }

    #[inline]
    pub unsafe fn loop_i64(this: *mut Self, data: *mut DataRange) {
        Self::loop_value_type(
            this,
            ConstVector::<ValueType>::new(),
            vector_of_initializer_list::<ValueType>(initializer_list::of(&[ValueType::primitive_value_kind(
                ValueKind::I64,
            )])),
            data,
        );
    }

    #[inline]
    pub unsafe fn loop_void(this: *mut Self, data: *mut DataRange) {
        Self::loop_value_type(this, ConstVector::<ValueType>::new(), ConstVector::<ValueType>::new(), data);
    }

    #[inline]
    pub unsafe fn finite_loop_value_type(
        this: *mut Self,
        param_types: ConstVector<ValueType>,
        return_types: ConstVector<ValueType>,
        data: *mut DataRange,
    ) {
        // int counter = `kLoopConstant`;
        let loop_constant = DataRange::get_u8(data) as i32 % 8 + 1;
        let counter = WasmFunctionBuilder::add_local((*this).builder, WASM_I32.to_value_type());
        WasmFunctionBuilder::emit_i32_const((*this).builder, loop_constant);
        WasmFunctionBuilder::emit_set_local((*this).builder, counter);
        // begin loop {
        let _loop_scope = rt::scoped(BlockScope::new(this, EXPR_LOOP, param_types, return_types, param_types, true));
        //   Consume the parameters:
        //   Resetting locals in each iteration can create interesting loop-phis.
        // TODO(evih): Iterate through existing locals and try to reuse them instead
        // of creating new locals.
        let range =
            reversed::<ConstVector<ValueType>, reverse_iterator<*const ValueType>, ConstVector<ValueType>>(param_types);
        let mut begin = range.begin();
        let end = range.end();
        while ne_2::<ValueType>(begin, end) {
            let type_ = *begin.deref();
            let local = WasmFunctionBuilder::add_local((*this).builder, type_);
            WasmFunctionBuilder::emit_set_local((*this).builder, local);
            reverse_iterator::<*const ValueType>::inc(&raw mut begin);
        }
        //   Loop body.
        Self::generate_value_type(this, WASM_VOID.base.to_value_type(), data);
        //   Decrement the counter.
        WasmFunctionBuilder::emit_get_local((*this).builder, counter);
        WasmFunctionBuilder::emit_i32_const((*this).builder, 1);
        WasmFunctionBuilder::emit((*this).builder, EXPR_I32_SUB);
        WasmFunctionBuilder::emit_tee_local((*this).builder, counter);
        //   If there is another iteration, generate new parameters for the loop and
        //   go to the beginning of the loop.
        {
            let _if_scope = rt::scoped(BlockScope::new(
                this,
                EXPR_IF,
                ConstVector::<ValueType>::new(),
                ConstVector::<ValueType>::new(),
                ConstVector::<ValueType>::new(),
                true,
            ));
            Self::generate_value_type_vector(this, param_types, data);
            WasmFunctionBuilder::emit_with_i32_v((*this).builder, EXPR_BR, 1);
        }
        //   Otherwise, generate the return types.
        Self::generate_value_type_vector(this, return_types, data);
        // } end loop
    }

    #[inline]
    pub unsafe fn finite_loop_f32(this: *mut Self, data: *mut DataRange) {
        Self::finite_loop_value_type(
            this,
            ConstVector::<ValueType>::new(),
            vector_of_initializer_list::<ValueType>(initializer_list::of(&[ValueType::primitive_value_kind(
                ValueKind::F32,
            )])),
            data,
        );
    }

    #[inline]
    pub unsafe fn finite_loop_f64(this: *mut Self, data: *mut DataRange) {
        Self::finite_loop_value_type(
            this,
            ConstVector::<ValueType>::new(),
            vector_of_initializer_list::<ValueType>(initializer_list::of(&[ValueType::primitive_value_kind(
                ValueKind::F64,
            )])),
            data,
        );
    }

    #[inline]
    pub unsafe fn finite_loop_i32(this: *mut Self, data: *mut DataRange) {
        Self::finite_loop_value_type(
            this,
            ConstVector::<ValueType>::new(),
            vector_of_initializer_list::<ValueType>(initializer_list::of(&[ValueType::primitive_value_kind(
                ValueKind::I32,
            )])),
            data,
        );
    }

    #[inline]
    pub unsafe fn finite_loop_i64(this: *mut Self, data: *mut DataRange) {
        Self::finite_loop_value_type(
            this,
            ConstVector::<ValueType>::new(),
            vector_of_initializer_list::<ValueType>(initializer_list::of(&[ValueType::primitive_value_kind(
                ValueKind::I64,
            )])),
            data,
        );
    }

    #[inline]
    pub unsafe fn finite_loop_void(this: *mut Self, data: *mut DataRange) {
        Self::finite_loop_value_type(this, ConstVector::<ValueType>::new(), ConstVector::<ValueType>::new(), data);
    }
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
        this: *mut Self,
        param_types: ConstVector<ValueType>,
        return_types: ConstVector<ValueType>,
        type_: IfType,
        data: *mut DataRange,
    ) {
        // One-armed "if" are only valid if the input and output types are the same.
        Self::generate_value_type(this, WASM_I32.to_value_type(), data);
        let _block_scope = rt::scoped(BlockScope::new(this, EXPR_IF, param_types, return_types, return_types, true));
        Self::consume_and_generate(this, param_types, return_types, data);
        if matches!(type_, IfType::IfElse) {
            WasmFunctionBuilder::emit((*this).builder, EXPR_ELSE);
            Self::consume_and_generate(this, param_types, return_types, data);
        }
    }

    #[inline]
    pub unsafe fn if_<const T: u8, const TYPE: u32>(this: *mut Self, data: *mut DataRange) {
        {
            let mut t = rt::room!([ValueType; 1]);
            Self::if__value_type(
                this,
                ConstVector::<ValueType>::new(),
                if T == ValueKind::Void as u8 {
                    Vector::<ValueType>::new().to_value_type_vector()
                } else {
                    t = [ValueType::primitive_value_kind(ValueKind::from_raw(T))];
                    vector_of_initializer_list::<ValueType>(initializer_list::<ValueType>::of(&raw const t))
                },
                IfType::from_raw(TYPE),
                data,
            );
        }
    }

    #[inline]
    pub unsafe fn try_block<const T: u8>(this: *mut Self, data: *mut DataRange) {
        if !V8_FLAGS.wasm_legacy_eh.to_bool() {
            Self::generate_value_type(this, ValueType::primitive_value_kind(ValueKind::from_raw(T)), data);
            return;
        }
        Self::try_block_helper(this, ValueType::primitive_value_kind(ValueKind::from_raw(T)), data);
    }

    #[inline]
    pub unsafe fn br_if<const WANTED_KIND: u8>(this: *mut Self, data: *mut DataRange) {
        // There is always at least the block representing the function body.
        let target_block =
            rt::rem(DataRange::get_u8(data) as usize, VectorValueType::size(&raw const (*this).blocks)) as u32;
        let break_types = vector_of::<vector<ValueType, allocator<ValueType>>, ValueType>(VectorValueType::index_mut(
            &raw mut (*this).blocks,
            target_block as usize,
        ));
        Self::generate_value_type_vector(this, break_types.to_value_type_vector(), data);
        Self::generate_value_type(this, WASM_I32.to_value_type(), data);
        WasmFunctionBuilder::emit_with_i32_v(
            (*this).builder,
            EXPR_BR_IF,
            (VectorValueType::size(&raw const (*this).blocks) as u32).wrapping_sub(1).wrapping_sub(target_block) as i32,
        );
        {
            let mut t = rt::room!([ValueType; 1]);
            Self::consume_and_generate(
                this,
                break_types.to_value_type_vector(),
                if WANTED_KIND == ValueKind::Void as u8 {
                    Vector::<ValueType>::new().to_value_type_vector()
                } else {
                    t = [ValueType::primitive_value_kind(ValueKind::from_raw(WANTED_KIND))];
                    vector_of_initializer_list::<ValueType>(initializer_list::<ValueType>::of(&raw const t))
                },
                data,
            );
        }
    }

    #[inline]
    pub unsafe fn br_on_null<const WANTED_KIND: u8>(this: *mut Self, data: *mut DataRange) {
        let target_block =
            rt::rem(DataRange::get_u8(data) as usize, VectorValueType::size(&raw const (*this).blocks)) as u32;
        let break_types = vector_of::<vector<ValueType, allocator<ValueType>>, ValueType>(VectorValueType::index_mut(
            &raw mut (*this).blocks,
            target_block as usize,
        ));
        Self::generate_value_type_vector(this, break_types.to_value_type_vector(), data);
        Self::generate_ref(this, data);
        WasmFunctionBuilder::emit_with_i32_v(
            (*this).builder,
            EXPR_BR_ON_NULL,
            (VectorValueType::size(&raw const (*this).blocks) as u32).wrapping_sub(1).wrapping_sub(target_block) as i32,
        );
        WasmFunctionBuilder::emit((*this).builder, EXPR_DROP);
        {
            let mut t = rt::room!([ValueType; 1]);
            Self::consume_and_generate(
                this,
                break_types.to_value_type_vector(),
                if WANTED_KIND == ValueKind::Void as u8 {
                    Vector::<ValueType>::new().to_value_type_vector()
                } else {
                    t = [ValueType::primitive_value_kind(ValueKind::from_raw(WANTED_KIND))];
                    vector_of_initializer_list::<ValueType>(initializer_list::<ValueType>::of(&raw const t))
                },
                data,
            );
        }
    }

    #[inline]
    pub unsafe fn br_on_non_null<const WANTED_KIND: u8>(this: *mut Self, data: *mut DataRange) {
        let target_block =
            rt::rem(DataRange::get_u8(data) as usize, VectorValueType::size(&raw const (*this).blocks)) as u32;
        let break_types = vector_of::<vector<ValueType, allocator<ValueType>>, ValueType>(VectorValueType::index_mut(
            &raw mut (*this).blocks,
            target_block as usize,
        ));
        if break_types.empty() || !(*break_types.index(break_types.size().wrapping_sub(1))).base.is_ref() {
            // Invalid break_types for br_on_non_null.
            Self::generate::<WANTED_KIND>(this, data);
            return;
        }
        Self::generate_value_type_vector(this, break_types.to_value_type_vector(), data);
        WasmFunctionBuilder::emit_with_i32_v(
            (*this).builder,
            EXPR_BR_ON_NON_NULL,
            (VectorValueType::size(&raw const (*this).blocks) as u32).wrapping_sub(1).wrapping_sub(target_block) as i32,
        );
        {
            let mut t = rt::room!([ValueType; 1]);
            Self::consume_and_generate(
                this,
                break_types.sub_vector(0, break_types.size().wrapping_sub(1)).to_value_type_vector(),
                if WANTED_KIND == ValueKind::Void as u8 {
                    Vector::<ValueType>::new().to_value_type_vector()
                } else {
                    t = [ValueType::primitive_value_kind(ValueKind::from_raw(WANTED_KIND))];
                    vector_of_initializer_list::<ValueType>(initializer_list::<ValueType>::of(&raw const t))
                },
                data,
            );
        }
    }

    #[inline]
    pub unsafe fn memop_2<const MEMORY_OP: u32>(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = MEMORY_OP as i32 >> 8 == ATOMIC_PREFIX as i32;
        let align = if is_atomic {
            Self::max_alignment(MEMORY_OP) as i32
        } else {
            DataRange::get_pseudo_random_u8(data) as i32 % (Self::max_alignment(MEMORY_OP) as i32 + 1)
        } as u8;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::num_memories(WasmFunctionBuilder::builder((*this).builder)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::is_memory64(WasmFunctionBuilder::builder((*this).builder), memory_index as u32) {
                    DataRange::get_pseudo_random_usize::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::get_pseudo_random::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::is_memory64(WasmFunctionBuilder::builder((*this).builder), memory_index as u32) {
            Self::generate::<{ ValueKind::I64 as u8 }>(this, data);
        } else {
            Self::generate::<{ ValueKind::I32 as u8 }>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && V8_FLAGS.wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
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
            WasmFunctionBuilder::emit_with_prefix((*this).builder, MEMORY_OP);
        } else {
            WasmFunctionBuilder::emit((*this).builder, MEMORY_OP);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::emit_u32_v_u32((*this).builder, align_byte);
        WasmFunctionBuilder::emit_u32_v_u32((*this).builder, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::emit_byte((*this).builder, order_imm);
        }
        WasmFunctionBuilder::emit_u64_v((*this).builder, offset);
    }

    #[inline]
    pub unsafe fn memop_data_range<const MEMORY_OP: u32, const ARG_KINDS0: u8>(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = MEMORY_OP as i32 >> 8 == ATOMIC_PREFIX as i32;
        let align = if is_atomic {
            Self::max_alignment(MEMORY_OP) as i32
        } else {
            DataRange::get_pseudo_random_u8(data) as i32 % (Self::max_alignment(MEMORY_OP) as i32 + 1)
        } as u8;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::num_memories(WasmFunctionBuilder::builder((*this).builder)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::is_memory64(WasmFunctionBuilder::builder((*this).builder), memory_index as u32) {
                    DataRange::get_pseudo_random_usize::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::get_pseudo_random::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::is_memory64(WasmFunctionBuilder::builder((*this).builder), memory_index as u32) {
            Self::generate_2::<{ ValueKind::I64 as u8 }, ARG_KINDS0>(this, data);
        } else {
            Self::generate_2::<{ ValueKind::I32 as u8 }, ARG_KINDS0>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && V8_FLAGS.wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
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
            WasmFunctionBuilder::emit_with_prefix((*this).builder, MEMORY_OP);
        } else {
            WasmFunctionBuilder::emit((*this).builder, MEMORY_OP);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::emit_u32_v_u32((*this).builder, align_byte);
        WasmFunctionBuilder::emit_u32_v_u32((*this).builder, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::emit_byte((*this).builder, order_imm);
        }
        WasmFunctionBuilder::emit_u64_v((*this).builder, offset);
    }

    #[inline]
    pub unsafe fn memop<const MEMORY_OP: u32, const N: u8, const ARG_KINDS0: u8>(
        this: *mut Self,
        data: *mut DataRange,
    ) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = MEMORY_OP as i32 >> 8 == ATOMIC_PREFIX as i32;
        let align: u8 = N;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::num_memories(WasmFunctionBuilder::builder((*this).builder)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::is_memory64(WasmFunctionBuilder::builder((*this).builder), memory_index as u32) {
                    DataRange::get_pseudo_random_usize::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::get_pseudo_random::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::is_memory64(WasmFunctionBuilder::builder((*this).builder), memory_index as u32) {
            Self::generate_2::<{ ValueKind::I64 as u8 }, ARG_KINDS0>(this, data);
        } else {
            Self::generate_2::<{ ValueKind::I32 as u8 }, ARG_KINDS0>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && V8_FLAGS.wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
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
            WasmFunctionBuilder::emit_with_prefix((*this).builder, MEMORY_OP);
        } else {
            WasmFunctionBuilder::emit((*this).builder, MEMORY_OP);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::emit_u32_v_u32((*this).builder, align_byte);
        WasmFunctionBuilder::emit_u32_v_u32((*this).builder, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::emit_byte((*this).builder, order_imm);
        }
        WasmFunctionBuilder::emit_u64_v((*this).builder, offset);
    }

    #[inline]
    pub unsafe fn memop_4<const MEMORY_OP: u32, const N: u8, const ARG_KINDS0: u8>(
        this: *mut Self,
        data: *mut DataRange,
    ) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = MEMORY_OP as i32 >> 8 == ATOMIC_PREFIX as i32;
        let align: u8 = N;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::num_memories(WasmFunctionBuilder::builder((*this).builder)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::is_memory64(WasmFunctionBuilder::builder((*this).builder), memory_index as u32) {
                    DataRange::get_pseudo_random_usize::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::get_pseudo_random::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::is_memory64(WasmFunctionBuilder::builder((*this).builder), memory_index as u32) {
            Self::generate_data_range::<{ ValueKind::I64 as u8 }, ARG_KINDS0, ARG_KINDS0>(this, data);
        } else {
            Self::generate_data_range::<{ ValueKind::I32 as u8 }, ARG_KINDS0, ARG_KINDS0>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && V8_FLAGS.wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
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
            WasmFunctionBuilder::emit_with_prefix((*this).builder, MEMORY_OP);
        } else {
            WasmFunctionBuilder::emit((*this).builder, MEMORY_OP);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::emit_u32_v_u32((*this).builder, align_byte);
        WasmFunctionBuilder::emit_u32_v_u32((*this).builder, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::emit_byte((*this).builder, order_imm);
        }
        WasmFunctionBuilder::emit_u64_v((*this).builder, offset);
    }

    #[inline]
    pub unsafe fn memop_3<const MEMORY_OP: u32, const N: u8>(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = MEMORY_OP as i32 >> 8 == ATOMIC_PREFIX as i32;
        let align: u8 = N;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::num_memories(WasmFunctionBuilder::builder((*this).builder)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::is_memory64(WasmFunctionBuilder::builder((*this).builder), memory_index as u32) {
                    DataRange::get_pseudo_random_usize::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::get_pseudo_random::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::is_memory64(WasmFunctionBuilder::builder((*this).builder), memory_index as u32) {
            Self::generate::<{ ValueKind::I64 as u8 }>(this, data);
        } else {
            Self::generate::<{ ValueKind::I32 as u8 }>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && V8_FLAGS.wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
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
            WasmFunctionBuilder::emit_with_prefix((*this).builder, MEMORY_OP);
        } else {
            WasmFunctionBuilder::emit((*this).builder, MEMORY_OP);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::emit_u32_v_u32((*this).builder, align_byte);
        WasmFunctionBuilder::emit_u32_v_u32((*this).builder, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::emit_byte((*this).builder, order_imm);
        }
        WasmFunctionBuilder::emit_u64_v((*this).builder, offset);
    }

    #[inline]
    pub unsafe fn call<const WANTED_KIND: u8>(this: *mut Self, data: *mut DataRange) {
        let use_imported_call = !(*this).module_imports.is_null()
            && !vector::<ExportData, allocator<ExportData>>::empty((*this).module_imports)
            && DataRange::get_bool(data);
        if use_imported_call {
            Self::call_import(this, data, ValueType::primitive_value_kind(ValueKind::from_raw(WANTED_KIND)));
        } else {
            Self::call_with_wanted_kind(
                this,
                data,
                ValueType::primitive_value_kind(ValueKind::from_raw(WANTED_KIND)),
                CallKind::CallDirect,
            );
        }
    }

    #[inline]
    pub unsafe fn local_op<const WANTED_KIND: u8>(this: *mut Self, data: *mut DataRange, opcode: WasmOpcode) {
        let local = Self::get_random_local(this, data, WASM_TOP.base.to_value_type());
        // If there are no locals and no parameters, just generate any value (if a
        // value is needed), or do nothing.
        if !local.is_valid() || !Self::is_convertible_kind(local.type_.base.kind()) {
            if WANTED_KIND == ValueKind::Void as u8 {
                return;
            }
            Self::generate::<WANTED_KIND>(this, data);
            return;
        }
        if opcode != EXPR_LOCAL_GET {
            Self::generate_value_type(this, local.type_, data);
        }
        WasmFunctionBuilder::emit_with_u32_v_u32((*this).builder, opcode, local.index);
        if WANTED_KIND != ValueKind::Void as u8 && local.type_.base.kind() as u8 != WANTED_KIND {
            Self::convert(this, local.type_, ValueType::primitive_value_kind(ValueKind::from_raw(WANTED_KIND)));
        }
    }

    #[inline]
    pub unsafe fn global_op<const WANTED_KIND: u8>(this: *mut Self, data: *mut DataRange) {
        let is_set = WANTED_KIND as i32 == ValueKind::Void as i32;
        let global = Self::get_random_global(this, data, is_set);
        // If there are no globals, just generate any value (if a value is needed),
        // or do nothing.
        if !global.is_valid() || !Self::is_convertible_kind(global.type_.base.kind()) {
            if WANTED_KIND == ValueKind::Void as u8 {
                return;
            }
            Self::generate::<WANTED_KIND>(this, data);
            return;
        }
        if is_set {
            Self::generate_value_type(this, global.type_, data);
        }
        WasmFunctionBuilder::emit_with_u32_v_u32(
            (*this).builder,
            if is_set { EXPR_GLOBAL_SET } else { EXPR_GLOBAL_GET },
            global.index,
        );
        if !is_set && global.type_.base.kind() as u8 != WANTED_KIND {
            Self::convert(this, global.type_, ValueType::primitive_value_kind(ValueKind::from_raw(WANTED_KIND)));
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
        this: *mut Self,
        alternatives_per_option: *const GeneratorAlternativesPerOption<
            ALTERNATIVES_SIZES0,
            ALTERNATIVES_SIZES1,
            ALTERNATIVES_SIZES2,
            N,
            M,
            K,
        >,
        data: *mut DataRange,
    ) {
        Self::generate_one_of_vector(this, &GeneratorAlternativesPerOption::<ALTERNATIVES_SIZES0, ALTERNATIVES_SIZES1, ALTERNATIVES_SIZES2, N, M, K>::get_alternatives(alternatives_per_option, (*this).options), data);
    }

    /// Returns true if it had successfully generated a randomly chosen expression
    /// from the `alternatives`.
    #[inline]
    pub unsafe fn generate_one_of_member<const N: usize>(
        this: *mut Self,
        alternatives: *const array<rt::MemberFn, N>,
        type_: HeapType,
        data: *mut DataRange,
        nullability: Nullability,
    ) -> bool {
        let index: usize =
            rt::rem(DataRange::get_u8(data) as usize, array::<rt::MemberFn, N>::size_2(alternatives).wrapping_add(1));
        if !matches!(nullability, Nullability::NonNullable) && index == array::<rt::MemberFn, N>::size_2(alternatives) {
            Self::ref_null(this, type_, data);
            return true;
        }
        let mut i = index;
        while i < array::<rt::MemberFn, N>::size_2(alternatives) {
            if {
                let f = *array::<rt::MemberFn, N>::index(alternatives, i);
                f.get::<unsafe fn(*mut Self, u32, *mut DataRange, u8) -> bool, _>(this)(
                    f.adjust(this),
                    rt::same_bytes(type_),
                    data,
                    nullability as u8,
                )
            } {
                return true;
            }
            i += 1;
        }
        for i in 0..index {
            if {
                let f = *array::<rt::MemberFn, N>::index(alternatives, i);
                f.get::<unsafe fn(*mut Self, u32, *mut DataRange, u8) -> bool, _>(this)(
                    f.adjust(this),
                    rt::same_bytes(type_),
                    data,
                    nullability as u8,
                )
            } {
                return true;
            }
        }
        if matches!(nullability, Nullability::Nullable) {
            Self::ref_null(this, type_, data);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn generate<const KIND: u8>(this: *mut Self, data: *mut DataRange) {
        match ValueKind::from_raw(KIND) {
            ValueKind::Void => {
                Self::generate_void(this, data);
            }
            ValueKind::I32 => {
                Self::generate_i32(this, data);
            }
            ValueKind::I64 => {
                Self::generate_i64(this, data);
            }
            ValueKind::F32 => {
                Self::generate_f32(this, data);
            }
            ValueKind::F64 => {
                Self::generate_f64(this, data);
            }
            ValueKind::S128 => {
                Self::generate_s128(this, data);
            }
            _ => {
                // For RefNull and Ref we need the HeapType which we can get from the
                // ValueType.
                unreachable!();
            }
        }
    }

    #[inline]
    pub unsafe fn generate_data_range<const T1: u8, const T2: u8, const TS0: u8>(
        this: *mut Self,
        data: *mut DataRange,
    ) {
        // TODO(clemensb): Implement a more even split.
        let mut first_data = rt::room!(DataRange);
        DataRange::split(&raw mut first_data, data);
        Self::generate::<T1>(this, &raw mut first_data);
        Self::generate_2::<T2, TS0>(this, data);
    }

    #[inline]
    pub unsafe fn generate_2<const T1: u8, const T2: u8>(this: *mut Self, data: *mut DataRange) {
        // TODO(clemensb): Implement a more even split.
        let mut first_data = rt::room!(DataRange);
        DataRange::split(&raw mut first_data, data);
        Self::generate::<T1>(this, &raw mut first_data);
        Self::generate::<T2>(this, data);
    }

    #[inline]
    pub unsafe fn generate_3<const T1: u8>(this: *mut Self, data: *mut DataRange) {
        // TODO(clemensb): Implement a more even split.
        let mut first_data = rt::room!(DataRange);
        DataRange::split(&raw mut first_data, data);
        Self::generate::<T1>(this, &raw mut first_data);
        Self::generate_data_range::<T1, T1, T1>(this, data);
    }

    pub unsafe fn if__by_pointer(this: *mut Self, data: *mut DataRange) {
        Self::if_::<{ ValueKind::F32 as u8 }, { IfType::IfElse as u32 }>(this, data)
    }

    pub unsafe fn if__by_pointer_f64(this: *mut Self, data: *mut DataRange) {
        Self::if_::<{ ValueKind::F64 as u8 }, { IfType::IfElse as u32 }>(this, data)
    }

    pub unsafe fn if__by_pointer_i32(this: *mut Self, data: *mut DataRange) {
        Self::if_::<{ ValueKind::I32 as u8 }, { IfType::IfElse as u32 }>(this, data)
    }

    pub unsafe fn if__by_pointer_i64(this: *mut Self, data: *mut DataRange) {
        Self::if_::<{ ValueKind::I64 as u8 }, { IfType::IfElse as u32 }>(this, data)
    }

    pub unsafe fn if__by_pointer_void(this: *mut Self, data: *mut DataRange) {
        Self::if_::<{ ValueKind::Void as u8 }, { IfType::If as u32 }>(this, data)
    }

    pub unsafe fn if__by_pointer_void_if_else(this: *mut Self, data: *mut DataRange) {
        Self::if_::<{ ValueKind::Void as u8 }, { IfType::IfElse as u32 }>(this, data)
    }

    #[inline]
    pub unsafe fn try_block_helper(this: *mut Self, mut return_type: ValueType, data: *mut DataRange) {
        let has_catch_all = DataRange::get_bool(data);
        let num_catch = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::num_tags(WasmFunctionBuilder::builder((*this).builder)).wrapping_add(1),
        ) as u8;
        let is_delegate = num_catch == 0 && !has_catch_all && DataRange::get_bool(data);
        // Allow one more target than there are enclosing try blocks, for delegating
        // to the caller.

        let return_type_vec = (if matches!(return_type.base.kind(), ValueKind::Void) {
            Vector::<ValueType>::new()
        } else {
            vector_of_with_size::<*mut ValueType, Vector<ValueType>>(&raw mut return_type, 1)
        })
        .to_value_type_vector();
        let _block_scope = rt::scoped(BlockScope::new(
            this,
            EXPR_TRY,
            ConstVector::<ValueType>::new(),
            return_type_vec,
            return_type_vec,
            !is_delegate,
        ));
        let control_depth = (VectorValueType::size(&raw const (*this).blocks) as i32).wrapping_sub(1);
        Self::generate_value_type(this, return_type, data);
        vector::<i32, allocator<i32>>::push_back_copy(&raw mut (*this).catch_blocks, control_depth);
        for i in 0..num_catch as i32 {
            let exception_type = WasmModuleBuilder::get_tag_type(WasmFunctionBuilder::builder((*this).builder), i);
            WasmFunctionBuilder::emit_with_u32_v_u32((*this).builder, EXPR_CATCH, i as u32);
            Self::consume_and_generate(this, FunctionSig::parameters(exception_type), return_type_vec, data);
        }
        if has_catch_all {
            WasmFunctionBuilder::emit((*this).builder, EXPR_CATCH_ALL);
            Self::generate_value_type(this, return_type, data);
        }
        if is_delegate {
            // The delegate target depth does not include the current try block,
            // because 'delegate' closes this scope. However it is still in the
            // {blocks} list, so remove one to get the correct size.
            let delegate_depth = rt::rem(
                DataRange::get_u8(data) as usize,
                VectorValueType::size(&raw const (*this).blocks).wrapping_sub(1),
            ) as i32;
            WasmFunctionBuilder::emit_with_u32_v_u32((*this).builder, EXPR_DELEGATE, delegate_depth as u32);
        }
        vector::<i32, allocator<i32>>::pop_back(&raw mut (*this).catch_blocks);
    }

    pub unsafe fn try_block_by_pointer(this: *mut Self, data: *mut DataRange) {
        Self::try_block::<{ ValueKind::F32 as u8 }>(this, data)
    }

    pub unsafe fn try_block_by_pointer_f64(this: *mut Self, data: *mut DataRange) {
        Self::try_block::<{ ValueKind::F64 as u8 }>(this, data)
    }

    pub unsafe fn try_block_by_pointer_i32(this: *mut Self, data: *mut DataRange) {
        Self::try_block::<{ ValueKind::I32 as u8 }>(this, data)
    }

    pub unsafe fn try_block_by_pointer_i64(this: *mut Self, data: *mut DataRange) {
        Self::try_block::<{ ValueKind::I64 as u8 }>(this, data)
    }

    pub unsafe fn try_block_by_pointer_void(this: *mut Self, data: *mut DataRange) {
        Self::try_block::<{ ValueKind::Void as u8 }>(this, data)
    }

    /// Generates the i-th nested block for the try-table, and recursively generate
    /// the blocks inside it.
    #[inline]
    pub unsafe fn try_table_rec(
        this: *mut Self,
        param_types: ConstVector<ValueType>,
        return_types: ConstVector<ValueType>,
        catch_cases: Vector<BodyGenCatchCase>,
        i: usize,
        data: *mut DataRange,
    ) {
        if i == catch_cases.size() {
            // Base case: emit the try-table itself.
            WasmFunctionBuilder::emit((*this).builder, EXPR_TRY_TABLE);
            VectorValueType::emplace_back_9::<*const ValueType, *const ValueType, *const ValueType, *const ValueType>(
                &raw mut (*this).blocks,
                &mut return_types.begin(),
                &mut return_types.end(),
            );
            let is_final = true;
            let try_sig_index = WasmModuleBuilder::add_signature(
                WasmFunctionBuilder::builder((*this).builder),
                create_signature(
                    WasmModuleBuilder::zone(WasmFunctionBuilder::builder((*this).builder)),
                    param_types,
                    return_types,
                ),
                is_final,
                NO_SUPER_TYPE,
            );
            WasmFunctionBuilder::emit_i32_v((*this).builder, try_sig_index);
            WasmFunctionBuilder::emit_u32_v_u32((*this).builder, catch_cases.size() as u32);
            for j in 0..catch_cases.size() {
                WasmFunctionBuilder::emit_byte((*this).builder, (*catch_cases.index(j)).kind);
                if (*catch_cases.index(j)).kind == CATCH || (*catch_cases.index(j)).kind == CATCH_REF {
                    WasmFunctionBuilder::emit_byte((*this).builder, (*catch_cases.index(j)).tag_index as u8);
                }
                WasmFunctionBuilder::emit_byte(
                    (*this).builder,
                    catch_cases.size().wrapping_sub(j).wrapping_sub(1) as u8,
                );
            }
            Self::consume_and_generate(this, param_types, return_types, data);
            WasmFunctionBuilder::emit((*this).builder, EXPR_END);
            VectorValueType::pop_back_2(&raw mut (*this).blocks);
            WasmFunctionBuilder::emit_with_i32_v((*this).builder, EXPR_BR, catch_cases.size() as i32);
            return;
        }
        // Enter the i-th nested block. The signature of the block is built as
        // follows:
        // - The input types are the same for each block, the operands are forwarded
        // as-is to the inner try-table.
        // - The output types can be empty, or contain the tag types and/or an
        // exnref depending on the catch kind
        let type_ = WasmModuleBuilder::get_tag_type(
            WasmFunctionBuilder::builder((*this).builder),
            (*catch_cases.index(i)).tag_index,
        );
        let has_tag = ((*catch_cases.index(i)).kind == CATCH_REF || (*catch_cases.index(i)).kind == CATCH) as i32;
        let has_ref =
            ((*catch_cases.index(i)).kind == CATCH_ALL_REF || (*catch_cases.index(i)).kind == CATCH_REF) as i32;
        let return_count: usize = (if has_tag != 0 { FunctionSig::parameter_count(type_) } else { 0usize })
            .wrapping_add(if has_ref != 0 { 1i32 } else { 0i32 } as usize);
        let block_returns = Zone::allocate_vector::<ValueType>(
            WasmModuleBuilder::zone(WasmFunctionBuilder::builder((*this).builder)),
            return_count,
        );
        if has_tag != 0 {
            copy_n_ptr::<*const ValueType, ValueType, *const ValueType>(
                FunctionSig::parameters(type_).begin(),
                FunctionSig::parameter_count(type_),
                block_returns.begin(),
            );
        }
        if has_ref != 0 {
            *block_returns.back() = WASM_EXN_REF.base.to_value_type();
        }
        {
            let _block = rt::scoped(BlockScope::new(
                this,
                EXPR_BLOCK,
                param_types,
                block_returns.to_value_type_vector(),
                block_returns.to_value_type_vector(),
                true,
            ));
            Self::try_table_rec(this, param_types, return_types, catch_cases, i.wrapping_add(1), data);
        }
        // Catch label. Consume the unpacked values and exnref (if any), produce
        // values that match the outer scope, and branch to it.
        Self::consume_and_generate(this, block_returns.to_value_type_vector(), return_types, data);
        WasmFunctionBuilder::emit_with_u32_v_u32((*this).builder, EXPR_BR, i as u32);
    }

    #[inline]
    pub unsafe fn try_table_block_helper(
        this: *mut Self,
        param_types: ConstVector<ValueType>,
        return_types: ConstVector<ValueType>,
        data: *mut DataRange,
    ) {
        let num_catch = (DataRange::get_u8(data) as i32 % MAX_CATCH_CASES) as u8;
        let catch_cases = Zone::allocate_vector::<BodyGenCatchCase>(
            WasmModuleBuilder::zone(WasmFunctionBuilder::builder((*this).builder)),
            num_catch as usize,
        );
        for i in 0..num_catch as i32 {
            (*catch_cases.index(i as usize)).tag_index = rt::rem(
                DataRange::get_u8(data) as i32,
                WasmModuleBuilder::num_tags(WasmFunctionBuilder::builder((*this).builder)),
            );
            (*catch_cases.index(i as usize)).kind =
                (DataRange::get_u8(data) as i32 % (LAST_CATCH_KIND as i32 + 1)) as CatchKind;
        }
        let _block_scope = rt::scoped(BlockScope::new(this, EXPR_BLOCK, param_types, return_types, return_types, true));
        Self::try_table_rec(this, param_types, return_types, catch_cases, 0, data);
    }

    #[inline]
    pub unsafe fn try_table_block_f32(this: *mut Self, data: *mut DataRange) {
        let mut return_types_arr: [ValueType; 1] = [ValueType::primitive_value_kind(ValueKind::F32)];
        let return_types = vector_of_with_size::<*mut ValueType, Vector<ValueType>>(
            &raw mut return_types_arr as *mut ValueType,
            if ValueKind::F32 == ValueKind::Void { 0i32 } else { 1i32 } as usize,
        );
        Self::try_table_block_helper(this, ConstVector::<ValueType>::new(), return_types.to_value_type_vector(), data);
    }

    #[inline]
    pub unsafe fn try_table_block_f64(this: *mut Self, data: *mut DataRange) {
        let mut return_types_arr: [ValueType; 1] = [ValueType::primitive_value_kind(ValueKind::F64)];
        let return_types = vector_of_with_size::<*mut ValueType, Vector<ValueType>>(
            &raw mut return_types_arr as *mut ValueType,
            if ValueKind::F64 == ValueKind::Void { 0i32 } else { 1i32 } as usize,
        );
        Self::try_table_block_helper(this, ConstVector::<ValueType>::new(), return_types.to_value_type_vector(), data);
    }

    #[inline]
    pub unsafe fn try_table_block_i32(this: *mut Self, data: *mut DataRange) {
        let mut return_types_arr: [ValueType; 1] = [ValueType::primitive_value_kind(ValueKind::I32)];
        let return_types = vector_of_with_size::<*mut ValueType, Vector<ValueType>>(
            &raw mut return_types_arr as *mut ValueType,
            if ValueKind::I32 == ValueKind::Void { 0i32 } else { 1i32 } as usize,
        );
        Self::try_table_block_helper(this, ConstVector::<ValueType>::new(), return_types.to_value_type_vector(), data);
    }

    #[inline]
    pub unsafe fn try_table_block_i64(this: *mut Self, data: *mut DataRange) {
        let mut return_types_arr: [ValueType; 1] = [ValueType::primitive_value_kind(ValueKind::I64)];
        let return_types = vector_of_with_size::<*mut ValueType, Vector<ValueType>>(
            &raw mut return_types_arr as *mut ValueType,
            if ValueKind::I64 == ValueKind::Void { 0i32 } else { 1i32 } as usize,
        );
        Self::try_table_block_helper(this, ConstVector::<ValueType>::new(), return_types.to_value_type_vector(), data);
    }

    #[inline]
    pub unsafe fn try_table_block_void(this: *mut Self, data: *mut DataRange) {
        let mut return_types_arr: [ValueType; 1] = [ValueType::primitive_value_kind(ValueKind::Void)];
        let return_types = vector_of_with_size::<*mut ValueType, Vector<ValueType>>(
            &raw mut return_types_arr as *mut ValueType,
            if ValueKind::Void == ValueKind::Void { 0i32 } else { 1i32 } as usize,
        );
        Self::try_table_block_helper(this, ConstVector::<ValueType>::new(), return_types.to_value_type_vector(), data);
    }

    #[inline]
    pub unsafe fn any_block(
        this: *mut Self,
        param_types: ConstVector<ValueType>,
        return_types: ConstVector<ValueType>,
        data: *mut DataRange,
    ) {
        let available_cases: u8 = 6;
        let block_type = (DataRange::get_u8(data) as i32 % available_cases as i32) as u8;
        match block_type {
            0 => {
                Self::block_value_type(this, param_types, return_types, data);
            }
            1 => {
                Self::loop_value_type(this, param_types, return_types, data);
            }
            2 => {
                Self::finite_loop_value_type(this, param_types, return_types, data);
            }
            3 | 4 => {
                if block_type == 3 {
                    if param_types.eq_vector(return_types) {
                        Self::if__value_type(
                            this,
                            ConstVector::<ValueType>::new(),
                            ConstVector::<ValueType>::new(),
                            IfType::If,
                            data,
                        );
                        return;
                    }
                }
                Self::if__value_type(this, param_types, return_types, IfType::IfElse, data);
            }
            5 => {
                Self::try_table_block_helper(this, param_types, return_types, data);
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn br(this: *mut Self, data: *mut DataRange) {
        // There is always at least the block representing the function body.
        let target_block =
            rt::rem(DataRange::get_u8(data) as usize, VectorValueType::size(&raw const (*this).blocks)) as u32;
        let break_types = vector_of::<vector<ValueType, allocator<ValueType>>, ValueType>(VectorValueType::index_mut(
            &raw mut (*this).blocks,
            target_block as usize,
        ));
        Self::generate_value_type_vector(this, break_types.to_value_type_vector(), data);
        WasmFunctionBuilder::emit_with_i32_v(
            (*this).builder,
            EXPR_BR,
            (VectorValueType::size(&raw const (*this).blocks) as u32).wrapping_sub(1).wrapping_sub(target_block) as i32,
        );
    }

    pub unsafe fn br_if_by_pointer(this: *mut Self, data: *mut DataRange) {
        Self::br_if::<{ ValueKind::F32 as u8 }>(this, data)
    }

    pub unsafe fn br_if_by_pointer_f64(this: *mut Self, data: *mut DataRange) {
        Self::br_if::<{ ValueKind::F64 as u8 }>(this, data)
    }

    pub unsafe fn br_if_by_pointer_i32(this: *mut Self, data: *mut DataRange) {
        Self::br_if::<{ ValueKind::I32 as u8 }>(this, data)
    }

    pub unsafe fn br_if_by_pointer_i64(this: *mut Self, data: *mut DataRange) {
        Self::br_if::<{ ValueKind::I64 as u8 }>(this, data)
    }

    pub unsafe fn br_if_by_pointer_void(this: *mut Self, data: *mut DataRange) {
        Self::br_if::<{ ValueKind::Void as u8 }>(this, data)
    }

    pub unsafe fn br_on_null_by_pointer(this: *mut Self, data: *mut DataRange) {
        Self::br_on_null::<{ ValueKind::F32 as u8 }>(this, data)
    }

    pub unsafe fn br_on_null_by_pointer_f64(this: *mut Self, data: *mut DataRange) {
        Self::br_on_null::<{ ValueKind::F64 as u8 }>(this, data)
    }

    pub unsafe fn br_on_null_by_pointer_i32(this: *mut Self, data: *mut DataRange) {
        Self::br_on_null::<{ ValueKind::I32 as u8 }>(this, data)
    }

    pub unsafe fn br_on_null_by_pointer_i64(this: *mut Self, data: *mut DataRange) {
        Self::br_on_null::<{ ValueKind::I64 as u8 }>(this, data)
    }

    pub unsafe fn br_on_null_by_pointer_void(this: *mut Self, data: *mut DataRange) {
        Self::br_on_null::<{ ValueKind::Void as u8 }>(this, data)
    }

    pub unsafe fn br_on_non_null_by_pointer(this: *mut Self, data: *mut DataRange) {
        Self::br_on_non_null::<{ ValueKind::F32 as u8 }>(this, data)
    }

    pub unsafe fn br_on_non_null_by_pointer_f64(this: *mut Self, data: *mut DataRange) {
        Self::br_on_non_null::<{ ValueKind::F64 as u8 }>(this, data)
    }

    pub unsafe fn br_on_non_null_by_pointer_i32(this: *mut Self, data: *mut DataRange) {
        Self::br_on_non_null::<{ ValueKind::I32 as u8 }>(this, data)
    }

    pub unsafe fn br_on_non_null_by_pointer_i64(this: *mut Self, data: *mut DataRange) {
        Self::br_on_non_null::<{ ValueKind::I64 as u8 }>(this, data)
    }

    pub unsafe fn br_on_non_null_by_pointer_void(this: *mut Self, data: *mut DataRange) {
        Self::br_on_non_null::<{ ValueKind::Void as u8 }>(this, data)
    }

    #[inline]
    pub unsafe fn br_table_value_type(this: *mut Self, result_type: ValueType, data: *mut DataRange) {
        let block_count = (1 + DataRange::get_u8(data) as i32 % 8) as u8;
        // Generate the block entries.
        let mut entry_bits =
            if block_count > 4 { DataRange::get_u16(data) as i32 } else { DataRange::get_u8(data) as i32 } as u16;
        for _ in 0..block_count as usize {
            WasmFunctionBuilder::emit((*this).builder, EXPR_BLOCK);
            WasmFunctionBuilder::emit_value_type((*this).builder, result_type);
            VectorValueType::emplace_back_2(&raw mut (*this).blocks);
            if !WASM_VOID.base.eq(result_type) {
                vector::<ValueType, allocator<ValueType>>::push_back_copy(
                    VectorValueType::back_mut(&raw mut (*this).blocks),
                    result_type,
                );
            }
            // There can be additional instructions in each block.
            // Only generate it with a 25% chance as it's otherwise quite unlikely to
            // have enough random bytes left for the br_table instruction.
            if (entry_bits & 3) == 3 {
                Self::generate_value_type(this, WASM_VOID.base.to_value_type(), data);
            }
            entry_bits >>= 2;
        }
        // Generate the br_table.
        Self::generate_value_type(this, result_type, data);
        Self::generate_value_type(this, WASM_I32.to_value_type(), data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_BR_TABLE);
        let entry_count = (1 + DataRange::get_u8(data) as i32 % 8) as u32;
        WasmFunctionBuilder::emit_u32_v_u32((*this).builder, entry_count);
        for _ in 0..(entry_count + 1) as usize {
            WasmFunctionBuilder::emit_u32_v_u32(
                (*this).builder,
                (DataRange::get_u8(data) as i32 % block_count as i32) as u32,
            );
        }
        // Generate the block ends.
        let mut exit_bits = if WASM_VOID.base.eq(result_type) { 0i32 } else { DataRange::get_u8(data) as i32 } as u8;
        for _ in 0..block_count as usize {
            if (exit_bits & 1) != 0 {
                // Drop and generate new value.
                WasmFunctionBuilder::emit((*this).builder, EXPR_DROP);
                Self::generate_value_type(this, result_type, data);
            }
            exit_bits >>= 1;
            WasmFunctionBuilder::emit((*this).builder, EXPR_END);
            VectorValueType::pop_back_2(&raw mut (*this).blocks);
        }
    }

    #[inline]
    pub unsafe fn br_table_f32(this: *mut Self, data: *mut DataRange) {
        Self::br_table_value_type(
            this,
            if ValueKind::F32 == ValueKind::Void {
                WASM_VOID.base.to_value_type()
            } else {
                ValueType::primitive_value_kind(ValueKind::F32)
            },
            data,
        );
    }

    #[inline]
    pub unsafe fn br_table_f64(this: *mut Self, data: *mut DataRange) {
        Self::br_table_value_type(
            this,
            if ValueKind::F64 == ValueKind::Void {
                WASM_VOID.base.to_value_type()
            } else {
                ValueType::primitive_value_kind(ValueKind::F64)
            },
            data,
        );
    }

    #[inline]
    pub unsafe fn br_table_i32(this: *mut Self, data: *mut DataRange) {
        Self::br_table_value_type(
            this,
            if ValueKind::I32 == ValueKind::Void {
                WASM_VOID.base.to_value_type()
            } else {
                ValueType::primitive_value_kind(ValueKind::I32)
            },
            data,
        );
    }

    #[inline]
    pub unsafe fn br_table_i64(this: *mut Self, data: *mut DataRange) {
        Self::br_table_value_type(
            this,
            if ValueKind::I64 == ValueKind::Void {
                WASM_VOID.base.to_value_type()
            } else {
                ValueType::primitive_value_kind(ValueKind::I64)
            },
            data,
        );
    }

    #[inline]
    pub unsafe fn br_table_void(this: *mut Self, data: *mut DataRange) {
        Self::br_table_value_type(
            this,
            if ValueKind::Void == ValueKind::Void {
                WASM_VOID.base.to_value_type()
            } else {
                ValueType::primitive_value_kind(ValueKind::Void)
            },
            data,
        );
    }

    #[inline]
    pub unsafe fn return_op(this: *mut Self, data: *mut DataRange) {
        let returns = FunctionSig::returns(WasmFunctionBuilder::signature((*this).builder));
        Self::generate_value_type_vector(this, returns, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_RETURN);
    }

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

    pub unsafe fn memop_by_pointer(this: *mut Self, data: *mut DataRange) {
        Self::memop_2::<{ EXPR_F32_LOAD_MEM }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_f32_store_mem(this: *mut Self, data: *mut DataRange) {
        Self::memop_data_range::<{ EXPR_F32_STORE_MEM }, { ValueKind::F32 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_f64_load_mem(this: *mut Self, data: *mut DataRange) {
        Self::memop_2::<{ EXPR_F64_LOAD_MEM }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_f64_store_mem(this: *mut Self, data: *mut DataRange) {
        Self::memop_data_range::<{ EXPR_F64_STORE_MEM }, { ValueKind::F64 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i32_atomic_add(this: *mut Self, data: *mut DataRange) {
        Self::memop::<{ EXPR_I32_ATOMIC_ADD }, 2, { ValueKind::I32 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i32_atomic_add16_u(this: *mut Self, data: *mut DataRange) {
        Self::memop::<{ EXPR_I32_ATOMIC_ADD16_U }, 1, { ValueKind::I32 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i32_atomic_add8_u(this: *mut Self, data: *mut DataRange) {
        Self::memop::<{ EXPR_I32_ATOMIC_ADD8_U }, 0, { ValueKind::I32 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i32_atomic_and(this: *mut Self, data: *mut DataRange) {
        Self::memop::<{ EXPR_I32_ATOMIC_AND }, 2, { ValueKind::I32 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i32_atomic_and16_u(this: *mut Self, data: *mut DataRange) {
        Self::memop::<{ EXPR_I32_ATOMIC_AND16_U }, 1, { ValueKind::I32 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i32_atomic_and8_u(this: *mut Self, data: *mut DataRange) {
        Self::memop::<{ EXPR_I32_ATOMIC_AND8_U }, 0, { ValueKind::I32 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i32_atomic_compare_exchange(this: *mut Self, data: *mut DataRange) {
        Self::memop_4::<{ EXPR_I32_ATOMIC_COMPARE_EXCHANGE }, 2, { ValueKind::I32 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i32_atomic_compare_exchange16_u(this: *mut Self, data: *mut DataRange) {
        Self::memop_4::<{ EXPR_I32_ATOMIC_COMPARE_EXCHANGE16_U }, 1, { ValueKind::I32 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i32_atomic_compare_exchange8_u(this: *mut Self, data: *mut DataRange) {
        Self::memop_4::<{ EXPR_I32_ATOMIC_COMPARE_EXCHANGE8_U }, 0, { ValueKind::I32 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i32_atomic_exchange(this: *mut Self, data: *mut DataRange) {
        Self::memop::<{ EXPR_I32_ATOMIC_EXCHANGE }, 2, { ValueKind::I32 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i32_atomic_exchange16_u(this: *mut Self, data: *mut DataRange) {
        Self::memop::<{ EXPR_I32_ATOMIC_EXCHANGE16_U }, 1, { ValueKind::I32 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i32_atomic_exchange8_u(this: *mut Self, data: *mut DataRange) {
        Self::memop::<{ EXPR_I32_ATOMIC_EXCHANGE8_U }, 0, { ValueKind::I32 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i32_atomic_load16_u(this: *mut Self, data: *mut DataRange) {
        Self::memop_3::<{ EXPR_I32_ATOMIC_LOAD16_U }, 1>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i32_atomic_load8_u(this: *mut Self, data: *mut DataRange) {
        Self::memop_3::<{ EXPR_I32_ATOMIC_LOAD8_U }, 0>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i32_atomic_load(this: *mut Self, data: *mut DataRange) {
        Self::memop_3::<{ EXPR_I32_ATOMIC_LOAD }, 2>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i32_atomic_or(this: *mut Self, data: *mut DataRange) {
        Self::memop::<{ EXPR_I32_ATOMIC_OR }, 2, { ValueKind::I32 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i32_atomic_or16_u(this: *mut Self, data: *mut DataRange) {
        Self::memop::<{ EXPR_I32_ATOMIC_OR16_U }, 1, { ValueKind::I32 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i32_atomic_or8_u(this: *mut Self, data: *mut DataRange) {
        Self::memop::<{ EXPR_I32_ATOMIC_OR8_U }, 0, { ValueKind::I32 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i32_atomic_store(this: *mut Self, data: *mut DataRange) {
        Self::memop::<{ EXPR_I32_ATOMIC_STORE }, 2, { ValueKind::I32 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i32_atomic_store16_u(this: *mut Self, data: *mut DataRange) {
        Self::memop::<{ EXPR_I32_ATOMIC_STORE16_U }, 1, { ValueKind::I32 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i32_atomic_store8_u(this: *mut Self, data: *mut DataRange) {
        Self::memop::<{ EXPR_I32_ATOMIC_STORE8_U }, 0, { ValueKind::I32 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i32_atomic_sub(this: *mut Self, data: *mut DataRange) {
        Self::memop::<{ EXPR_I32_ATOMIC_SUB }, 2, { ValueKind::I32 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i32_atomic_sub16_u(this: *mut Self, data: *mut DataRange) {
        Self::memop::<{ EXPR_I32_ATOMIC_SUB16_U }, 1, { ValueKind::I32 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i32_atomic_sub8_u(this: *mut Self, data: *mut DataRange) {
        Self::memop::<{ EXPR_I32_ATOMIC_SUB8_U }, 0, { ValueKind::I32 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i32_atomic_xor(this: *mut Self, data: *mut DataRange) {
        Self::memop::<{ EXPR_I32_ATOMIC_XOR }, 2, { ValueKind::I32 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i32_atomic_xor16_u(this: *mut Self, data: *mut DataRange) {
        Self::memop::<{ EXPR_I32_ATOMIC_XOR16_U }, 1, { ValueKind::I32 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i32_atomic_xor8_u(this: *mut Self, data: *mut DataRange) {
        Self::memop::<{ EXPR_I32_ATOMIC_XOR8_U }, 0, { ValueKind::I32 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i32_load_mem16_s(this: *mut Self, data: *mut DataRange) {
        Self::memop_2::<{ EXPR_I32_LOAD_MEM16_S }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i32_load_mem16_u(this: *mut Self, data: *mut DataRange) {
        Self::memop_2::<{ EXPR_I32_LOAD_MEM16_U }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i32_load_mem8_s(this: *mut Self, data: *mut DataRange) {
        Self::memop_2::<{ EXPR_I32_LOAD_MEM8_S }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i32_load_mem8_u(this: *mut Self, data: *mut DataRange) {
        Self::memop_2::<{ EXPR_I32_LOAD_MEM8_U }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i32_load_mem(this: *mut Self, data: *mut DataRange) {
        Self::memop_2::<{ EXPR_I32_LOAD_MEM }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i32_store_mem(this: *mut Self, data: *mut DataRange) {
        Self::memop_data_range::<{ EXPR_I32_STORE_MEM }, { ValueKind::I32 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i32_store_mem16(this: *mut Self, data: *mut DataRange) {
        Self::memop_data_range::<{ EXPR_I32_STORE_MEM16 }, { ValueKind::I32 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i32_store_mem8(this: *mut Self, data: *mut DataRange) {
        Self::memop_data_range::<{ EXPR_I32_STORE_MEM8 }, { ValueKind::I32 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i64_atomic_add(this: *mut Self, data: *mut DataRange) {
        Self::memop::<{ EXPR_I64_ATOMIC_ADD }, 3, { ValueKind::I64 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i64_atomic_add16_u(this: *mut Self, data: *mut DataRange) {
        Self::memop::<{ EXPR_I64_ATOMIC_ADD16_U }, 1, { ValueKind::I64 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i64_atomic_add32_u(this: *mut Self, data: *mut DataRange) {
        Self::memop::<{ EXPR_I64_ATOMIC_ADD32_U }, 2, { ValueKind::I64 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i64_atomic_add8_u(this: *mut Self, data: *mut DataRange) {
        Self::memop::<{ EXPR_I64_ATOMIC_ADD8_U }, 0, { ValueKind::I64 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i64_atomic_and(this: *mut Self, data: *mut DataRange) {
        Self::memop::<{ EXPR_I64_ATOMIC_AND }, 3, { ValueKind::I64 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i64_atomic_and16_u(this: *mut Self, data: *mut DataRange) {
        Self::memop::<{ EXPR_I64_ATOMIC_AND16_U }, 1, { ValueKind::I64 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i64_atomic_and32_u(this: *mut Self, data: *mut DataRange) {
        Self::memop::<{ EXPR_I64_ATOMIC_AND32_U }, 2, { ValueKind::I64 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i64_atomic_and8_u(this: *mut Self, data: *mut DataRange) {
        Self::memop::<{ EXPR_I64_ATOMIC_AND8_U }, 0, { ValueKind::I64 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i64_atomic_compare_exchange(this: *mut Self, data: *mut DataRange) {
        Self::memop_4::<{ EXPR_I64_ATOMIC_COMPARE_EXCHANGE }, 3, { ValueKind::I64 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i64_atomic_compare_exchange16_u(this: *mut Self, data: *mut DataRange) {
        Self::memop_4::<{ EXPR_I64_ATOMIC_COMPARE_EXCHANGE16_U }, 1, { ValueKind::I64 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i64_atomic_compare_exchange32_u(this: *mut Self, data: *mut DataRange) {
        Self::memop_4::<{ EXPR_I64_ATOMIC_COMPARE_EXCHANGE32_U }, 2, { ValueKind::I64 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i64_atomic_compare_exchange8_u(this: *mut Self, data: *mut DataRange) {
        Self::memop_4::<{ EXPR_I64_ATOMIC_COMPARE_EXCHANGE8_U }, 0, { ValueKind::I64 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i64_atomic_exchange(this: *mut Self, data: *mut DataRange) {
        Self::memop::<{ EXPR_I64_ATOMIC_EXCHANGE }, 3, { ValueKind::I64 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i64_atomic_exchange16_u(this: *mut Self, data: *mut DataRange) {
        Self::memop::<{ EXPR_I64_ATOMIC_EXCHANGE16_U }, 1, { ValueKind::I64 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i64_atomic_exchange32_u(this: *mut Self, data: *mut DataRange) {
        Self::memop::<{ EXPR_I64_ATOMIC_EXCHANGE32_U }, 2, { ValueKind::I64 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i64_atomic_exchange8_u(this: *mut Self, data: *mut DataRange) {
        Self::memop::<{ EXPR_I64_ATOMIC_EXCHANGE8_U }, 0, { ValueKind::I64 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i64_atomic_load16_u(this: *mut Self, data: *mut DataRange) {
        Self::memop_3::<{ EXPR_I64_ATOMIC_LOAD16_U }, 1>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i64_atomic_load32_u(this: *mut Self, data: *mut DataRange) {
        Self::memop_3::<{ EXPR_I64_ATOMIC_LOAD32_U }, 2>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i64_atomic_load8_u(this: *mut Self, data: *mut DataRange) {
        Self::memop_3::<{ EXPR_I64_ATOMIC_LOAD8_U }, 0>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i64_atomic_load(this: *mut Self, data: *mut DataRange) {
        Self::memop_3::<{ EXPR_I64_ATOMIC_LOAD }, 3>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i64_atomic_or(this: *mut Self, data: *mut DataRange) {
        Self::memop::<{ EXPR_I64_ATOMIC_OR }, 3, { ValueKind::I64 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i64_atomic_or16_u(this: *mut Self, data: *mut DataRange) {
        Self::memop::<{ EXPR_I64_ATOMIC_OR16_U }, 1, { ValueKind::I64 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i64_atomic_or32_u(this: *mut Self, data: *mut DataRange) {
        Self::memop::<{ EXPR_I64_ATOMIC_OR32_U }, 2, { ValueKind::I64 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i64_atomic_or8_u(this: *mut Self, data: *mut DataRange) {
        Self::memop::<{ EXPR_I64_ATOMIC_OR8_U }, 0, { ValueKind::I64 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i64_atomic_store(this: *mut Self, data: *mut DataRange) {
        Self::memop::<{ EXPR_I64_ATOMIC_STORE }, 3, { ValueKind::I64 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i64_atomic_store16_u(this: *mut Self, data: *mut DataRange) {
        Self::memop::<{ EXPR_I64_ATOMIC_STORE16_U }, 1, { ValueKind::I64 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i64_atomic_store32_u(this: *mut Self, data: *mut DataRange) {
        Self::memop::<{ EXPR_I64_ATOMIC_STORE32_U }, 2, { ValueKind::I64 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i64_atomic_store8_u(this: *mut Self, data: *mut DataRange) {
        Self::memop::<{ EXPR_I64_ATOMIC_STORE8_U }, 0, { ValueKind::I64 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i64_atomic_sub(this: *mut Self, data: *mut DataRange) {
        Self::memop::<{ EXPR_I64_ATOMIC_SUB }, 3, { ValueKind::I64 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i64_atomic_sub16_u(this: *mut Self, data: *mut DataRange) {
        Self::memop::<{ EXPR_I64_ATOMIC_SUB16_U }, 1, { ValueKind::I64 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i64_atomic_sub32_u(this: *mut Self, data: *mut DataRange) {
        Self::memop::<{ EXPR_I64_ATOMIC_SUB32_U }, 2, { ValueKind::I64 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i64_atomic_sub8_u(this: *mut Self, data: *mut DataRange) {
        Self::memop::<{ EXPR_I64_ATOMIC_SUB8_U }, 0, { ValueKind::I64 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i64_atomic_xor(this: *mut Self, data: *mut DataRange) {
        Self::memop::<{ EXPR_I64_ATOMIC_XOR }, 3, { ValueKind::I64 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i64_atomic_xor16_u(this: *mut Self, data: *mut DataRange) {
        Self::memop::<{ EXPR_I64_ATOMIC_XOR16_U }, 1, { ValueKind::I64 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i64_atomic_xor32_u(this: *mut Self, data: *mut DataRange) {
        Self::memop::<{ EXPR_I64_ATOMIC_XOR32_U }, 2, { ValueKind::I64 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i64_atomic_xor8_u(this: *mut Self, data: *mut DataRange) {
        Self::memop::<{ EXPR_I64_ATOMIC_XOR8_U }, 0, { ValueKind::I64 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i64_load_mem16_s(this: *mut Self, data: *mut DataRange) {
        Self::memop_2::<{ EXPR_I64_LOAD_MEM16_S }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i64_load_mem16_u(this: *mut Self, data: *mut DataRange) {
        Self::memop_2::<{ EXPR_I64_LOAD_MEM16_U }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i64_load_mem32_s(this: *mut Self, data: *mut DataRange) {
        Self::memop_2::<{ EXPR_I64_LOAD_MEM32_S }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i64_load_mem32_u(this: *mut Self, data: *mut DataRange) {
        Self::memop_2::<{ EXPR_I64_LOAD_MEM32_U }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i64_load_mem8_s(this: *mut Self, data: *mut DataRange) {
        Self::memop_2::<{ EXPR_I64_LOAD_MEM8_S }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i64_load_mem8_u(this: *mut Self, data: *mut DataRange) {
        Self::memop_2::<{ EXPR_I64_LOAD_MEM8_U }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i64_load_mem(this: *mut Self, data: *mut DataRange) {
        Self::memop_2::<{ EXPR_I64_LOAD_MEM }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i64_store_mem(this: *mut Self, data: *mut DataRange) {
        Self::memop_data_range::<{ EXPR_I64_STORE_MEM }, { ValueKind::I64 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i64_store_mem16(this: *mut Self, data: *mut DataRange) {
        Self::memop_data_range::<{ EXPR_I64_STORE_MEM16 }, { ValueKind::I64 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i64_store_mem32(this: *mut Self, data: *mut DataRange) {
        Self::memop_data_range::<{ EXPR_I64_STORE_MEM32 }, { ValueKind::I64 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_i64_store_mem8(this: *mut Self, data: *mut DataRange) {
        Self::memop_data_range::<{ EXPR_I64_STORE_MEM8 }, { ValueKind::I64 as u8 }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_s128_load16_splat(this: *mut Self, data: *mut DataRange) {
        Self::memop_2::<{ EXPR_S128_LOAD16_SPLAT }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_s128_load16x4_s(this: *mut Self, data: *mut DataRange) {
        Self::memop_2::<{ EXPR_S128_LOAD16X4_S }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_s128_load16x4_u(this: *mut Self, data: *mut DataRange) {
        Self::memop_2::<{ EXPR_S128_LOAD16X4_U }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_s128_load32_splat(this: *mut Self, data: *mut DataRange) {
        Self::memop_2::<{ EXPR_S128_LOAD32_SPLAT }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_s128_load32_zero(this: *mut Self, data: *mut DataRange) {
        Self::memop_2::<{ EXPR_S128_LOAD32_ZERO }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_s128_load32x2_s(this: *mut Self, data: *mut DataRange) {
        Self::memop_2::<{ EXPR_S128_LOAD32X2_S }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_s128_load32x2_u(this: *mut Self, data: *mut DataRange) {
        Self::memop_2::<{ EXPR_S128_LOAD32X2_U }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_s128_load64_splat(this: *mut Self, data: *mut DataRange) {
        Self::memop_2::<{ EXPR_S128_LOAD64_SPLAT }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_s128_load64_zero(this: *mut Self, data: *mut DataRange) {
        Self::memop_2::<{ EXPR_S128_LOAD64_ZERO }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_s128_load8_splat(this: *mut Self, data: *mut DataRange) {
        Self::memop_2::<{ EXPR_S128_LOAD8_SPLAT }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_s128_load8x8_s(this: *mut Self, data: *mut DataRange) {
        Self::memop_2::<{ EXPR_S128_LOAD8X8_S }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_s128_load8x8_u(this: *mut Self, data: *mut DataRange) {
        Self::memop_2::<{ EXPR_S128_LOAD8X8_U }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_s128_load_mem(this: *mut Self, data: *mut DataRange) {
        Self::memop_2::<{ EXPR_S128_LOAD_MEM }>(this, data)
    }

    pub unsafe fn memop_by_pointer_expr_s128_store_mem(this: *mut Self, data: *mut DataRange) {
        Self::memop_data_range::<{ EXPR_S128_STORE_MEM }, { ValueKind::S128 as u8 }>(this, data)
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f32x4_abs(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F32X4_ABS);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f32x4_add(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F32X4_ADD);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f32x4_ceil(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F32X4_CEIL);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f32x4_demote_f64x2_zero(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F32X4_DEMOTE_F64X2_ZERO);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f32x4_div(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F32X4_DIV);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f32x4_eq(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F32X4_EQ);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f32x4_floor(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F32X4_FLOOR);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f32x4_ge(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F32X4_GE);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f32x4_gt(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F32X4_GT);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f32x4_le(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F32X4_LE);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f32x4_lt(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F32X4_LT);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f32x4_max(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F32X4_MAX);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f32x4_min(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F32X4_MIN);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f32x4_mul(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F32X4_MUL);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f32x4_ne(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F32X4_NE);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f32x4_nearest_int(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F32X4_NEAREST_INT);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f32x4_neg(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F32X4_NEG);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f32x4_pmax(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F32X4_PMAX);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f32x4_pmin(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F32X4_PMIN);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f32x4_qfma(this: *mut Self, data: *mut DataRange) {
        Self::generate_data_range::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(
            this, data,
        );
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F32X4_QFMA);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f32x4_qfms(this: *mut Self, data: *mut DataRange) {
        Self::generate_data_range::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(
            this, data,
        );
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F32X4_QFMS);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f32x4_relaxed_max(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F32X4_RELAXED_MAX);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f32x4_relaxed_min(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F32X4_RELAXED_MIN);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f32x4_s_convert_i32x4(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F32X4_S_CONVERT_I32X4);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f32x4_splat(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::F32 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F32X4_SPLAT);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f32x4_sqrt(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F32X4_SQRT);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f32x4_sub(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F32X4_SUB);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f32x4_trunc(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F32X4_TRUNC);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f32x4_u_convert_i32x4(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F32X4_U_CONVERT_I32X4);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f64x2_abs(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F64X2_ABS);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f64x2_add(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F64X2_ADD);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f64x2_ceil(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F64X2_CEIL);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f64x2_convert_low_i32x4_s(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F64X2_CONVERT_LOW_I32X4_S);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f64x2_convert_low_i32x4_u(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F64X2_CONVERT_LOW_I32X4_U);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f64x2_div(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F64X2_DIV);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f64x2_eq(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F64X2_EQ);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f64x2_floor(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F64X2_FLOOR);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f64x2_ge(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F64X2_GE);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f64x2_gt(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F64X2_GT);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f64x2_le(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F64X2_LE);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f64x2_lt(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F64X2_LT);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f64x2_max(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F64X2_MAX);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f64x2_min(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F64X2_MIN);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f64x2_mul(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F64X2_MUL);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f64x2_ne(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F64X2_NE);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f64x2_nearest_int(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F64X2_NEAREST_INT);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f64x2_neg(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F64X2_NEG);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f64x2_pmax(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F64X2_PMAX);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f64x2_pmin(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F64X2_PMIN);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f64x2_promote_low_f32x4(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F64X2_PROMOTE_LOW_F32X4);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f64x2_qfma(this: *mut Self, data: *mut DataRange) {
        Self::generate_data_range::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(
            this, data,
        );
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F64X2_QFMA);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f64x2_qfms(this: *mut Self, data: *mut DataRange) {
        Self::generate_data_range::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(
            this, data,
        );
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F64X2_QFMS);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f64x2_relaxed_max(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F64X2_RELAXED_MAX);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f64x2_relaxed_min(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F64X2_RELAXED_MIN);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f64x2_splat(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::F64 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F64X2_SPLAT);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f64x2_sqrt(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F64X2_SQRT);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f64x2_sub(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F64X2_SUB);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_f64x2_trunc(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F64X2_TRUNC);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i16x8_abs(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I16X8_ABS);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i16x8_add(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I16X8_ADD);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i16x8_add_sat_s(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I16X8_ADD_SAT_S);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i16x8_add_sat_u(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I16X8_ADD_SAT_U);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i16x8_all_true(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I16X8_ALL_TRUE);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i16x8_bit_mask(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I16X8_BIT_MASK);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i16x8_dot_i8x16_i7x16_s(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I16X8_DOT_I8X16_I7X16_S);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i16x8_eq(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I16X8_EQ);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i16x8_ext_add_pairwise_i8x16_s(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I16X8_EXT_ADD_PAIRWISE_I8X16_S);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i16x8_ext_add_pairwise_i8x16_u(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I16X8_EXT_ADD_PAIRWISE_I8X16_U);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i16x8_ext_mul_high_i8x16_s(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I16X8_EXT_MUL_HIGH_I8X16_S);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i16x8_ext_mul_high_i8x16_u(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I16X8_EXT_MUL_HIGH_I8X16_U);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i16x8_ext_mul_low_i8x16_s(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I16X8_EXT_MUL_LOW_I8X16_S);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i16x8_ext_mul_low_i8x16_u(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I16X8_EXT_MUL_LOW_I8X16_U);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i16x8_ge_s(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I16X8_GE_S);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i16x8_ge_u(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I16X8_GE_U);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i16x8_gt_s(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I16X8_GT_S);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i16x8_gt_u(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I16X8_GT_U);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i16x8_le_s(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I16X8_LE_S);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i16x8_le_u(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I16X8_LE_U);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i16x8_lt_s(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I16X8_LT_S);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i16x8_lt_u(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I16X8_LT_U);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i16x8_max_s(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I16X8_MAX_S);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i16x8_max_u(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I16X8_MAX_U);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i16x8_min_s(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I16X8_MIN_S);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i16x8_min_u(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I16X8_MIN_U);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i16x8_mul(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I16X8_MUL);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i16x8_ne(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I16X8_NE);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i16x8_neg(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I16X8_NEG);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i16x8_q15_mul_r_sat_s(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I16X8_Q15_MUL_R_SAT_S);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i16x8_relaxed_lane_select(this: *mut Self, data: *mut DataRange) {
        Self::generate_data_range::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(
            this, data,
        );
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I16X8_RELAXED_LANE_SELECT);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i16x8_rounding_average_u(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I16X8_ROUNDING_AVERAGE_U);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i16x8_s_convert_i32x4(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I16X8_S_CONVERT_I32X4);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i16x8_s_convert_i8x16_high(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I16X8_S_CONVERT_I8X16_HIGH);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i16x8_s_convert_i8x16_low(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I16X8_S_CONVERT_I8X16_LOW);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i16x8_shl(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::I32 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I16X8_SHL);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i16x8_shr_s(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::I32 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I16X8_SHR_S);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i16x8_shr_u(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::I32 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I16X8_SHR_U);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i16x8_splat(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::I32 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I16X8_SPLAT);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i16x8_sub(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I16X8_SUB);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i16x8_sub_sat_s(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I16X8_SUB_SAT_S);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i16x8_sub_sat_u(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I16X8_SUB_SAT_U);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i16x8_u_convert_i32x4(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I16X8_U_CONVERT_I32X4);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i16x8_u_convert_i8x16_high(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I16X8_U_CONVERT_I8X16_HIGH);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i16x8_u_convert_i8x16_low(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I16X8_U_CONVERT_I8X16_LOW);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i32_s_convert_sat_f32(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::F32 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32_S_CONVERT_SAT_F32);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i32_s_convert_sat_f64(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::F64 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32_S_CONVERT_SAT_F64);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i32_u_convert_sat_f32(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::F32 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32_U_CONVERT_SAT_F32);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i32_u_convert_sat_f64(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::F64 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32_U_CONVERT_SAT_F64);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i32x4_abs(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32X4_ABS);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i32x4_add(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32X4_ADD);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i32x4_all_true(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32X4_ALL_TRUE);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i32x4_bit_mask(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32X4_BIT_MASK);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i32x4_dot_i16x8_s(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32X4_DOT_I16X8_S);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i32x4_dot_i8x16_i7x16_add_s(this: *mut Self, data: *mut DataRange) {
        Self::generate_data_range::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(
            this, data,
        );
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32X4_DOT_I8X16_I7X16_ADD_S);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i32x4_eq(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32X4_EQ);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i32x4_ext_add_pairwise_i16x8_s(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32X4_EXT_ADD_PAIRWISE_I16X8_S);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i32x4_ext_add_pairwise_i16x8_u(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32X4_EXT_ADD_PAIRWISE_I16X8_U);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i32x4_ext_mul_high_i16x8_s(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32X4_EXT_MUL_HIGH_I16X8_S);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i32x4_ext_mul_high_i16x8_u(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32X4_EXT_MUL_HIGH_I16X8_U);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i32x4_ext_mul_low_i16x8_s(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32X4_EXT_MUL_LOW_I16X8_S);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i32x4_ext_mul_low_i16x8_u(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32X4_EXT_MUL_LOW_I16X8_U);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i32x4_ge_s(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32X4_GE_S);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i32x4_ge_u(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32X4_GE_U);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i32x4_gt_s(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32X4_GT_S);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i32x4_gt_u(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32X4_GT_U);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i32x4_le_s(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32X4_LE_S);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i32x4_le_u(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32X4_LE_U);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i32x4_lt_s(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32X4_LT_S);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i32x4_lt_u(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32X4_LT_U);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i32x4_max_s(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32X4_MAX_S);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i32x4_max_u(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32X4_MAX_U);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i32x4_min_s(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32X4_MIN_S);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i32x4_min_u(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32X4_MIN_U);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i32x4_mul(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32X4_MUL);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i32x4_ne(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32X4_NE);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i32x4_neg(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32X4_NEG);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i32x4_relaxed_lane_select(this: *mut Self, data: *mut DataRange) {
        Self::generate_data_range::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(
            this, data,
        );
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32X4_RELAXED_LANE_SELECT);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i32x4_relaxed_trunc_f32x4_s(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32X4_RELAXED_TRUNC_F32X4_S);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i32x4_relaxed_trunc_f32x4_u(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32X4_RELAXED_TRUNC_F32X4_U);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i32x4_relaxed_trunc_f64x2_s_zero(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32X4_RELAXED_TRUNC_F64X2_S_ZERO);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i32x4_relaxed_trunc_f64x2_u_zero(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32X4_RELAXED_TRUNC_F64X2_U_ZERO);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i32x4_s_convert_f32x4(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32X4_S_CONVERT_F32X4);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i32x4_s_convert_i16x8_high(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32X4_S_CONVERT_I16X8_HIGH);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i32x4_s_convert_i16x8_low(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32X4_S_CONVERT_I16X8_LOW);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i32x4_shl(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::I32 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32X4_SHL);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i32x4_shr_s(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::I32 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32X4_SHR_S);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i32x4_shr_u(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::I32 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32X4_SHR_U);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i32x4_splat(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::I32 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32X4_SPLAT);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i32x4_sub(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32X4_SUB);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i32x4_trunc_sat_f64x2_s_zero(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32X4_TRUNC_SAT_F64X2_S_ZERO);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i32x4_trunc_sat_f64x2_u_zero(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32X4_TRUNC_SAT_F64X2_U_ZERO);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i32x4_u_convert_f32x4(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32X4_U_CONVERT_F32X4);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i32x4_u_convert_i16x8_high(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32X4_U_CONVERT_I16X8_HIGH);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i32x4_u_convert_i16x8_low(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32X4_U_CONVERT_I16X8_LOW);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i64_s_convert_sat_f32(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::F32 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I64_S_CONVERT_SAT_F32);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i64_s_convert_sat_f64(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::F64 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I64_S_CONVERT_SAT_F64);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i64_u_convert_sat_f32(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::F32 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I64_U_CONVERT_SAT_F32);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i64_u_convert_sat_f64(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::F64 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I64_U_CONVERT_SAT_F64);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i64x2_abs(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I64X2_ABS);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i64x2_add(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I64X2_ADD);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i64x2_all_true(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I64X2_ALL_TRUE);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i64x2_bit_mask(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I64X2_BIT_MASK);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i64x2_eq(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I64X2_EQ);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i64x2_ext_mul_high_i32x4_s(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I64X2_EXT_MUL_HIGH_I32X4_S);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i64x2_ext_mul_high_i32x4_u(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I64X2_EXT_MUL_HIGH_I32X4_U);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i64x2_ext_mul_low_i32x4_s(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I64X2_EXT_MUL_LOW_I32X4_S);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i64x2_ext_mul_low_i32x4_u(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I64X2_EXT_MUL_LOW_I32X4_U);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i64x2_ge_s(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I64X2_GE_S);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i64x2_gt_s(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I64X2_GT_S);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i64x2_le_s(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I64X2_LE_S);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i64x2_lt_s(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I64X2_LT_S);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i64x2_mul(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I64X2_MUL);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i64x2_ne(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I64X2_NE);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i64x2_neg(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I64X2_NEG);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i64x2_relaxed_lane_select(this: *mut Self, data: *mut DataRange) {
        Self::generate_data_range::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(
            this, data,
        );
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I64X2_RELAXED_LANE_SELECT);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i64x2_s_convert_i32x4_high(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I64X2_S_CONVERT_I32X4_HIGH);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i64x2_s_convert_i32x4_low(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I64X2_S_CONVERT_I32X4_LOW);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i64x2_shl(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::I32 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I64X2_SHL);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i64x2_shr_s(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::I32 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I64X2_SHR_S);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i64x2_shr_u(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::I32 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I64X2_SHR_U);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i64x2_splat(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::I64 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I64X2_SPLAT);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i64x2_sub(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I64X2_SUB);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i64x2_u_convert_i32x4_high(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I64X2_U_CONVERT_I32X4_HIGH);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i64x2_u_convert_i32x4_low(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I64X2_U_CONVERT_I32X4_LOW);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i8x16_abs(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I8X16_ABS);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i8x16_add(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I8X16_ADD);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i8x16_add_sat_s(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I8X16_ADD_SAT_S);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i8x16_add_sat_u(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I8X16_ADD_SAT_U);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i8x16_all_true(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I8X16_ALL_TRUE);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i8x16_bit_mask(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I8X16_BIT_MASK);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i8x16_eq(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I8X16_EQ);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i8x16_ge_s(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I8X16_GE_S);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i8x16_ge_u(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I8X16_GE_U);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i8x16_gt_s(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I8X16_GT_S);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i8x16_gt_u(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I8X16_GT_U);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i8x16_le_s(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I8X16_LE_S);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i8x16_le_u(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I8X16_LE_U);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i8x16_lt_s(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I8X16_LT_S);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i8x16_lt_u(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I8X16_LT_U);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i8x16_max_s(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I8X16_MAX_S);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i8x16_max_u(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I8X16_MAX_U);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i8x16_min_s(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I8X16_MIN_S);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i8x16_min_u(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I8X16_MIN_U);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i8x16_ne(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I8X16_NE);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i8x16_neg(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I8X16_NEG);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i8x16_popcnt(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I8X16_POPCNT);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i8x16_relaxed_lane_select(this: *mut Self, data: *mut DataRange) {
        Self::generate_data_range::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(
            this, data,
        );
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I8X16_RELAXED_LANE_SELECT);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i8x16_relaxed_swizzle(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I8X16_RELAXED_SWIZZLE);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i8x16_rounding_average_u(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I8X16_ROUNDING_AVERAGE_U);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i8x16_s_convert_i16x8(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I8X16_S_CONVERT_I16X8);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i8x16_shl(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::I32 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I8X16_SHL);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i8x16_shr_s(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::I32 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I8X16_SHR_S);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i8x16_shr_u(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::I32 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I8X16_SHR_U);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i8x16_splat(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::I32 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I8X16_SPLAT);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i8x16_sub(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I8X16_SUB);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i8x16_sub_sat_s(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I8X16_SUB_SAT_S);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i8x16_sub_sat_u(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I8X16_SUB_SAT_U);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i8x16_swizzle(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I8X16_SWIZZLE);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_i8x16_u_convert_i16x8(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I8X16_U_CONVERT_I16X8);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_s128_and(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_S128_AND);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_s128_and_not(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_S128_AND_NOT);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_s128_not(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_S128_NOT);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_s128_or(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_S128_OR);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_s128_select(this: *mut Self, data: *mut DataRange) {
        Self::generate_data_range::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(
            this, data,
        );
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_S128_SELECT);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_s128_xor(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_S128_XOR);
    }

    #[inline]
    pub unsafe fn op_with_prefix_expr_v128_any_true(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_V128_ANY_TRUE);
    }

    #[inline]
    pub unsafe fn wide_arithmetic_op_expr_i64_add128(this: *mut Self, data: *mut DataRange) {
        if !V8_FLAGS.wasm_wide_arithmetic.to_bool() {
            Self::generate_i64(this, data);
            return;
        }
        Self::generate_3::<{ ValueKind::I64 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I64_ADD128);
        Self::consume_and_generate(
            this,
            vector_of_array_2::<ValueType, 2>(WIDE_ARITHMETIC_OP_RETURNS.p()),
            vector_of_array_2::<ValueType, 1>(WIDE_ARITHMETIC_OP_WANTED_EXPR_I64_ADD128.p()),
            data,
        );
    }

    #[inline]
    pub unsafe fn wide_arithmetic_op_expr_i64_mul_wide_s(this: *mut Self, data: *mut DataRange) {
        if !V8_FLAGS.wasm_wide_arithmetic.to_bool() {
            Self::generate_i64(this, data);
            return;
        }
        Self::generate_2::<{ ValueKind::I64 as u8 }, { ValueKind::I64 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I64_MUL_WIDE_S);
        Self::consume_and_generate(
            this,
            vector_of_array_2::<ValueType, 2>(WIDE_ARITHMETIC_OP_RETURNS.p()),
            vector_of_array_2::<ValueType, 1>(WIDE_ARITHMETIC_OP_WANTED_EXPR_I64_MUL_WIDE_S.p()),
            data,
        );
    }

    #[inline]
    pub unsafe fn wide_arithmetic_op_expr_i64_mul_wide_u(this: *mut Self, data: *mut DataRange) {
        if !V8_FLAGS.wasm_wide_arithmetic.to_bool() {
            Self::generate_i64(this, data);
            return;
        }
        Self::generate_2::<{ ValueKind::I64 as u8 }, { ValueKind::I64 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I64_MUL_WIDE_U);
        Self::consume_and_generate(
            this,
            vector_of_array_2::<ValueType, 2>(WIDE_ARITHMETIC_OP_RETURNS.p()),
            vector_of_array_2::<ValueType, 1>(WIDE_ARITHMETIC_OP_WANTED_EXPR_I64_MUL_WIDE_U.p()),
            data,
        );
    }

    #[inline]
    pub unsafe fn wide_arithmetic_op_expr_i64_sub128(this: *mut Self, data: *mut DataRange) {
        if !V8_FLAGS.wasm_wide_arithmetic.to_bool() {
            Self::generate_i64(this, data);
            return;
        }
        Self::generate_3::<{ ValueKind::I64 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I64_SUB128);
        Self::consume_and_generate(
            this,
            vector_of_array_2::<ValueType, 2>(WIDE_ARITHMETIC_OP_RETURNS.p()),
            vector_of_array_2::<ValueType, 1>(WIDE_ARITHMETIC_OP_WANTED_EXPR_I64_SUB128.p()),
            data,
        );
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
    pub unsafe fn simd_const(this: *mut Self, data: *mut DataRange) {
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_S128_CONST);
        for _ in 0..SIMD128_SIZE {
            WasmFunctionBuilder::emit_byte((*this).builder, DataRange::get_pseudo_random_u8(data));
        }
    }

    #[inline]
    pub unsafe fn simd_lane_op_expr_f32x4_extract_lane(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F32X4_EXTRACT_LANE);
        WasmFunctionBuilder::emit_byte((*this).builder, (DataRange::get_u8(data) as i32 % 4) as u8);
    }

    #[inline]
    pub unsafe fn simd_lane_op_expr_f32x4_replace_lane(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::F32 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F32X4_REPLACE_LANE);
        WasmFunctionBuilder::emit_byte((*this).builder, (DataRange::get_u8(data) as i32 % 4) as u8);
    }

    #[inline]
    pub unsafe fn simd_lane_op_expr_f64x2_extract_lane(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F64X2_EXTRACT_LANE);
        WasmFunctionBuilder::emit_byte((*this).builder, (DataRange::get_u8(data) as i32 % 2) as u8);
    }

    #[inline]
    pub unsafe fn simd_lane_op_expr_f64x2_replace_lane(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::F64 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_F64X2_REPLACE_LANE);
        WasmFunctionBuilder::emit_byte((*this).builder, (DataRange::get_u8(data) as i32 % 2) as u8);
    }

    #[inline]
    pub unsafe fn simd_lane_op_expr_i16x8_extract_lane_s(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I16X8_EXTRACT_LANE_S);
        WasmFunctionBuilder::emit_byte((*this).builder, (DataRange::get_u8(data) as i32 % 8) as u8);
    }

    #[inline]
    pub unsafe fn simd_lane_op_expr_i16x8_extract_lane_u(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I16X8_EXTRACT_LANE_U);
        WasmFunctionBuilder::emit_byte((*this).builder, (DataRange::get_u8(data) as i32 % 8) as u8);
    }

    #[inline]
    pub unsafe fn simd_lane_op_expr_i16x8_replace_lane(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::I32 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I16X8_REPLACE_LANE);
        WasmFunctionBuilder::emit_byte((*this).builder, (DataRange::get_u8(data) as i32 % 8) as u8);
    }

    #[inline]
    pub unsafe fn simd_lane_op_expr_i32x4_extract_lane(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32X4_EXTRACT_LANE);
        WasmFunctionBuilder::emit_byte((*this).builder, (DataRange::get_u8(data) as i32 % 4) as u8);
    }

    #[inline]
    pub unsafe fn simd_lane_op_expr_i32x4_replace_lane(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::I32 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I32X4_REPLACE_LANE);
        WasmFunctionBuilder::emit_byte((*this).builder, (DataRange::get_u8(data) as i32 % 4) as u8);
    }

    #[inline]
    pub unsafe fn simd_lane_op_expr_i64x2_extract_lane(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I64X2_EXTRACT_LANE);
        WasmFunctionBuilder::emit_byte((*this).builder, (DataRange::get_u8(data) as i32 % 2) as u8);
    }

    #[inline]
    pub unsafe fn simd_lane_op_expr_i64x2_replace_lane(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::I64 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I64X2_REPLACE_LANE);
        WasmFunctionBuilder::emit_byte((*this).builder, (DataRange::get_u8(data) as i32 % 2) as u8);
    }

    #[inline]
    pub unsafe fn simd_lane_op_expr_i8x16_extract_lane_s(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I8X16_EXTRACT_LANE_S);
        WasmFunctionBuilder::emit_byte((*this).builder, (DataRange::get_u8(data) as i32 % 16) as u8);
    }

    #[inline]
    pub unsafe fn simd_lane_op_expr_i8x16_extract_lane_u(this: *mut Self, data: *mut DataRange) {
        Self::generate::<{ ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I8X16_EXTRACT_LANE_U);
        WasmFunctionBuilder::emit_byte((*this).builder, (DataRange::get_u8(data) as i32 % 16) as u8);
    }

    #[inline]
    pub unsafe fn simd_lane_op_expr_i8x16_replace_lane(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::I32 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I8X16_REPLACE_LANE);
        WasmFunctionBuilder::emit_byte((*this).builder, (DataRange::get_u8(data) as i32 % 16) as u8);
    }

    #[inline]
    pub unsafe fn simd_lane_memop_expr_s128_load16_lane(this: *mut Self, data: *mut DataRange) {
        // Simd load/store instructions that have a lane immediate.
        Self::memop_data_range::<{ EXPR_S128_LOAD16_LANE }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_byte((*this).builder, (DataRange::get_u8(data) as i32 % 8) as u8);
    }

    #[inline]
    pub unsafe fn simd_lane_memop_expr_s128_load32_lane(this: *mut Self, data: *mut DataRange) {
        // Simd load/store instructions that have a lane immediate.
        Self::memop_data_range::<{ EXPR_S128_LOAD32_LANE }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_byte((*this).builder, (DataRange::get_u8(data) as i32 % 4) as u8);
    }

    #[inline]
    pub unsafe fn simd_lane_memop_expr_s128_load64_lane(this: *mut Self, data: *mut DataRange) {
        // Simd load/store instructions that have a lane immediate.
        Self::memop_data_range::<{ EXPR_S128_LOAD64_LANE }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_byte((*this).builder, (DataRange::get_u8(data) as i32 % 2) as u8);
    }

    #[inline]
    pub unsafe fn simd_lane_memop_expr_s128_load8_lane(this: *mut Self, data: *mut DataRange) {
        // Simd load/store instructions that have a lane immediate.
        Self::memop_data_range::<{ EXPR_S128_LOAD8_LANE }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_byte((*this).builder, (DataRange::get_u8(data) as i32 % 16) as u8);
    }

    #[inline]
    pub unsafe fn simd_lane_memop_expr_s128_store16_lane(this: *mut Self, data: *mut DataRange) {
        // Simd load/store instructions that have a lane immediate.
        Self::memop_data_range::<{ EXPR_S128_STORE16_LANE }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_byte((*this).builder, (DataRange::get_u8(data) as i32 % 8) as u8);
    }

    #[inline]
    pub unsafe fn simd_lane_memop_expr_s128_store32_lane(this: *mut Self, data: *mut DataRange) {
        // Simd load/store instructions that have a lane immediate.
        Self::memop_data_range::<{ EXPR_S128_STORE32_LANE }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_byte((*this).builder, (DataRange::get_u8(data) as i32 % 4) as u8);
    }

    #[inline]
    pub unsafe fn simd_lane_memop_expr_s128_store64_lane(this: *mut Self, data: *mut DataRange) {
        // Simd load/store instructions that have a lane immediate.
        Self::memop_data_range::<{ EXPR_S128_STORE64_LANE }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_byte((*this).builder, (DataRange::get_u8(data) as i32 % 2) as u8);
    }

    #[inline]
    pub unsafe fn simd_lane_memop_expr_s128_store8_lane(this: *mut Self, data: *mut DataRange) {
        // Simd load/store instructions that have a lane immediate.
        Self::memop_data_range::<{ EXPR_S128_STORE8_LANE }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_byte((*this).builder, (DataRange::get_u8(data) as i32 % 16) as u8);
    }

    #[inline]
    pub unsafe fn simd_shuffle(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::S128 as u8 }, { ValueKind::S128 as u8 }>(this, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I8X16_SHUFFLE);
        for _ in 0..SIMD128_SIZE {
            WasmFunctionBuilder::emit_byte((*this).builder, (DataRange::get_u8(data) as i32 % 32) as u8);
        }
    }

    #[inline]
    pub unsafe fn drop(this: *mut Self, data: *mut DataRange) {
        let mut type_ = get_value_type(
            (*this).options,
            data,
            vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size(&raw const (*this).function_types)
                .wrapping_add(vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).structs))
                .wrapping_add(vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).arrays))
                as u32,
        );
        TypesFixer::fixup_value_type((*this).types_fixer, &raw mut type_);
        Self::generate_value_type(this, type_, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_DROP);
    }

    pub unsafe fn call_by_pointer(this: *mut Self, data: *mut DataRange) {
        Self::call::<{ ValueKind::F32 as u8 }>(this, data)
    }

    pub unsafe fn call_by_pointer_f64(this: *mut Self, data: *mut DataRange) {
        Self::call::<{ ValueKind::F64 as u8 }>(this, data)
    }

    pub unsafe fn call_by_pointer_i32(this: *mut Self, data: *mut DataRange) {
        Self::call::<{ ValueKind::I32 as u8 }>(this, data)
    }

    pub unsafe fn call_by_pointer_i64(this: *mut Self, data: *mut DataRange) {
        Self::call::<{ ValueKind::I64 as u8 }>(this, data)
    }

    pub unsafe fn call_by_pointer_void(this: *mut Self, data: *mut DataRange) {
        Self::call::<{ ValueKind::Void as u8 }>(this, data)
    }

    #[inline]
    pub unsafe fn call_indirect_f32(this: *mut Self, data: *mut DataRange) {
        Self::call_with_wanted_kind(
            this,
            data,
            ValueType::primitive_value_kind(ValueKind::F32),
            CallKind::CallIndirect,
        );
    }

    #[inline]
    pub unsafe fn call_indirect_f64(this: *mut Self, data: *mut DataRange) {
        Self::call_with_wanted_kind(
            this,
            data,
            ValueType::primitive_value_kind(ValueKind::F64),
            CallKind::CallIndirect,
        );
    }

    #[inline]
    pub unsafe fn call_indirect_i32(this: *mut Self, data: *mut DataRange) {
        Self::call_with_wanted_kind(
            this,
            data,
            ValueType::primitive_value_kind(ValueKind::I32),
            CallKind::CallIndirect,
        );
    }

    #[inline]
    pub unsafe fn call_indirect_i64(this: *mut Self, data: *mut DataRange) {
        Self::call_with_wanted_kind(
            this,
            data,
            ValueType::primitive_value_kind(ValueKind::I64),
            CallKind::CallIndirect,
        );
    }

    #[inline]
    pub unsafe fn call_indirect_void(this: *mut Self, data: *mut DataRange) {
        Self::call_with_wanted_kind(
            this,
            data,
            ValueType::primitive_value_kind(ValueKind::Void),
            CallKind::CallIndirect,
        );
    }

    #[inline]
    pub unsafe fn call_ref_f32(this: *mut Self, data: *mut DataRange) {
        Self::call_with_wanted_kind(this, data, ValueType::primitive_value_kind(ValueKind::F32), CallKind::CallRef);
    }

    #[inline]
    pub unsafe fn call_ref_f64(this: *mut Self, data: *mut DataRange) {
        Self::call_with_wanted_kind(this, data, ValueType::primitive_value_kind(ValueKind::F64), CallKind::CallRef);
    }

    #[inline]
    pub unsafe fn call_ref_i32(this: *mut Self, data: *mut DataRange) {
        Self::call_with_wanted_kind(this, data, ValueType::primitive_value_kind(ValueKind::I32), CallKind::CallRef);
    }

    #[inline]
    pub unsafe fn call_ref_i64(this: *mut Self, data: *mut DataRange) {
        Self::call_with_wanted_kind(this, data, ValueType::primitive_value_kind(ValueKind::I64), CallKind::CallRef);
    }

    #[inline]
    pub unsafe fn call_ref_void(this: *mut Self, data: *mut DataRange) {
        Self::call_with_wanted_kind(this, data, ValueType::primitive_value_kind(ValueKind::Void), CallKind::CallRef);
    }

    #[inline]
    pub unsafe fn convert(this: *mut Self, src: ValueType, dst: ValueType) {
        let idx = |t: ValueType| match t.base.kind() {
            ValueKind::I32 => 0i32,
            ValueKind::I64 => 1i32,
            ValueKind::F32 => 2i32,
            ValueKind::F64 => 3i32,
            _ => unreachable!(),
        };
        let arr_idx: i32 = (idx(dst) << 2) | idx(src);
        WasmFunctionBuilder::emit(
            (*this).builder,
            *(CONVERT_OPCODES.p() as *const WasmOpcode).offset(arr_idx as isize),
        );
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
    pub unsafe fn choose_function_table_index(this: *mut Self, data: *mut DataRange) -> i32 {
        let table_count = WasmModuleBuilder::num_tables(WasmFunctionBuilder::builder((*this).builder));
        let start: i32 = rt::rem(DataRange::get_u8(data) as i32, table_count);
        for i in 0..table_count {
            let index = start.wrapping_add(i) % table_count;
            if WasmModuleBuilder::get_table_type(WasmFunctionBuilder::builder((*this).builder), index as u32)
                .base
                .is_reference_to(generic_kind::FUNC)
            {
                return index;
            }
        }
        fatal!(c"No funcref table found; table index 0 is expected to be funcref")
    }

    #[inline]
    pub unsafe fn call_import(this: *mut Self, data: *mut DataRange, mut wanted_kind: ValueType) {
        if (*this).module_imports.is_null()
            || vector::<ExportData, allocator<ExportData>>::empty((*this).module_imports)
        {
            fatal!(c"Cannot call random imported function without module imports.");
        }
        let random_byte = DataRange::get_u8(data);
        let func_index =
            rt::rem(random_byte as usize, vector::<ExportData, allocator<ExportData>>::size((*this).module_imports))
                as i32;
        let export_data =
            vector::<ExportData, allocator<ExportData>>::index_mut((*this).module_imports, func_index as usize)
                as *const ExportData;
        let sig = (*export_data).sig;
        // Generate arguments.
        let mut i: usize = 0;
        while i < FunctionSig::parameter_count(sig) {
            Self::generate_value_type(this, FunctionSig::get_param(sig, i), data);
            i += 1;
        }
        // Emit call.
        // If the return types of the callee happen to match the return types of the
        // caller, generate a tail call.
        let use_return_call = random_byte > 127;
        if use_return_call
            && FunctionSig::returns(sig)
                .eq_vector(FunctionSig::returns(WasmFunctionBuilder::signature((*this).builder)))
        {
            WasmFunctionBuilder::emit_with_u32_v_u32((*this).builder, EXPR_RETURN_CALL, (*export_data).index);
        } else {
            WasmFunctionBuilder::emit_with_u32_v_u32((*this).builder, EXPR_CALL_FUNCTION, (*export_data).index);
        }
        if FunctionSig::return_count(sig) == 0 && !WASM_VOID.base.eq(wanted_kind) {
            // The call did not generate a value. Thus just generate it here.
            Self::generate_value_type(this, wanted_kind, data);
            return;
        }
        if WASM_VOID.base.eq(wanted_kind) {
            // The call did generate values, but we did not want one.
            let mut i: usize = 0;
            while i < FunctionSig::return_count(sig) {
                WasmFunctionBuilder::emit((*this).builder, EXPR_DROP);
                i += 1;
            }
            return;
        }
        let wanted_types = vector_of_with_size::<*mut ValueType, Vector<ValueType>>(&raw mut wanted_kind, 1);
        Self::consume_and_generate(this, FunctionSig::returns(sig), wanted_types.to_value_type_vector(), data);
    }

    #[inline]
    pub unsafe fn call_with_wanted_kind(
        this: *mut Self,
        data: *mut DataRange,
        mut wanted_kind: ValueType,
        call_kind: CallKind,
    ) {
        let random_byte = DataRange::get_u8(data);
        let func_index = rt::rem(
            random_byte as usize,
            vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).functions),
        ) as i32;
        let sig_index =
            *vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::index((*this).functions, func_index as usize);
        let sig = WasmModuleBuilder::get_signature_module_type_index(
            WasmFunctionBuilder::builder((*this).builder),
            sig_index,
        );
        // Generate arguments.
        let mut i: usize = 0;
        while i < FunctionSig::parameter_count(sig) {
            Self::generate_value_type(this, FunctionSig::get_param(sig, i), data);
            i += 1;
        }
        // Emit call.
        // If the return types of the callee happen to match the return types of the
        // caller, generate a tail call.
        let use_return_call = random_byte > 127;
        if use_return_call
            && FunctionSig::returns(sig)
                .eq_vector(FunctionSig::returns(WasmFunctionBuilder::signature((*this).builder)))
        {
            if matches!(call_kind, CallKind::CallDirect) {
                WasmFunctionBuilder::emit_with_u32_v_u32(
                    (*this).builder,
                    EXPR_RETURN_CALL,
                    Self::num_imported_functions(this).wrapping_add(func_index) as u32,
                );
            } else if matches!(call_kind, CallKind::CallIndirect) {
                // This will not trap because table[func_index] always contains function
                // func_index.
                let table_index = Self::choose_function_table_index(this, data) as u32;
                if WasmModuleBuilder::is_table64(WasmFunctionBuilder::builder((*this).builder), table_index) {
                    WasmFunctionBuilder::emit_i64_const((*this).builder, func_index as isize);
                } else {
                    WasmFunctionBuilder::emit_i32_const((*this).builder, func_index);
                }
                WasmFunctionBuilder::emit_with_u32_v((*this).builder, EXPR_RETURN_CALL_INDIRECT, sig_index);
                WasmFunctionBuilder::emit_byte((*this).builder, table_index as u8);
            } else {
                Self::generate_ref_heap_type(
                    this,
                    HeapType::index(sig_index, SharedFlag::new(false), RefTypeKind::Function, Exactness::AnySubtype),
                    data,
                    Nullability::Nullable,
                );
                WasmFunctionBuilder::emit_with_u32_v((*this).builder, EXPR_RETURN_CALL_REF, sig_index);
            }
            return;
        } else if matches!(call_kind, CallKind::CallDirect) {
            WasmFunctionBuilder::emit_with_u32_v_u32(
                (*this).builder,
                EXPR_CALL_FUNCTION,
                Self::num_imported_functions(this).wrapping_add(func_index) as u32,
            );
        } else if matches!(call_kind, CallKind::CallIndirect) {
            // This will not trap because table[func_index] always contains function
            // func_index.
            let table_index = Self::choose_function_table_index(this, data) as u32;
            if WasmModuleBuilder::is_table64(WasmFunctionBuilder::builder((*this).builder), table_index) {
                WasmFunctionBuilder::emit_i64_const((*this).builder, func_index as isize);
            } else {
                WasmFunctionBuilder::emit_i32_const((*this).builder, func_index);
            }
            WasmFunctionBuilder::emit_with_u32_v((*this).builder, EXPR_CALL_INDIRECT, sig_index);
            WasmFunctionBuilder::emit_byte((*this).builder, table_index as u8);
        } else {
            Self::generate_ref_heap_type(
                this,
                HeapType::index(sig_index, SharedFlag::new(false), RefTypeKind::Function, Exactness::AnySubtype),
                data,
                Nullability::Nullable,
            );
            WasmFunctionBuilder::emit_with_u32_v((*this).builder, EXPR_CALL_REF, sig_index);
        }
        if FunctionSig::return_count(sig) == 0 && !WASM_VOID.base.eq(wanted_kind) {
            // The call did not generate a value. Thus just generate it here.
            Self::generate_value_type(this, wanted_kind, data);
            return;
        }
        if WASM_VOID.base.eq(wanted_kind) {
            // The call did generate values, but we did not want one.
            let mut i: usize = 0;
            while i < FunctionSig::return_count(sig) {
                WasmFunctionBuilder::emit((*this).builder, EXPR_DROP);
                i += 1;
            }
            return;
        }
        let wanted_types = vector_of_with_size::<*mut ValueType, Vector<ValueType>>(&raw mut wanted_kind, 1);
        Self::consume_and_generate(this, FunctionSig::returns(sig), wanted_types.to_value_type_vector(), data);
    }

    #[inline]
    pub unsafe fn as_nullable(this: *mut Self, original: ValueType) -> ValueType {
        if !original.base.is_ref() {
            return original;
        }
        original.as_nullable(Nullability::Nullable)
    }

    #[inline]
    pub unsafe fn get_random_local(this: *mut Self, data: *mut DataRange, type_: ValueType) -> BodyGenVar {
        let locals_count = Self::all_locals_count(this);
        if locals_count == 0 {
            return BodyGenVar::new();
        }
        let start_index = (DataRange::get_u8(data) as usize % locals_count) as u32;
        let mut index = start_index;
        // TODO(14034): Ideally we would check for subtyping here over type
        // equality, but we don't have a module.
        while !WASM_TOP.base.eq(type_)
            && !Self::local_type(this, index).eq(type_)
            && !Self::as_nullable(this, Self::local_type(this, index)).eq(type_)
        {
            index = (index.wrapping_add(1) as usize % locals_count) as u32;
            if index == start_index {
                return BodyGenVar::new();
            }
        }
        BodyGenVar::with_index(index, Self::local_type(this, index))
    }

    #[inline]
    pub unsafe fn is_convertible_kind(kind: ValueKind) -> bool {
        matches!(kind, ValueKind::I32 | ValueKind::I64 | ValueKind::F32 | ValueKind::F64)
    }

    #[inline]
    pub unsafe fn get_local_f32(this: *mut Self, data: *mut DataRange) {
        Self::local_op::<{ ValueKind::F32 as u8 }>(this, data, EXPR_LOCAL_GET);
    }

    #[inline]
    pub unsafe fn get_local_f64(this: *mut Self, data: *mut DataRange) {
        Self::local_op::<{ ValueKind::F64 as u8 }>(this, data, EXPR_LOCAL_GET);
    }

    #[inline]
    pub unsafe fn get_local_i32(this: *mut Self, data: *mut DataRange) {
        Self::local_op::<{ ValueKind::I32 as u8 }>(this, data, EXPR_LOCAL_GET);
    }

    #[inline]
    pub unsafe fn get_local_i64(this: *mut Self, data: *mut DataRange) {
        Self::local_op::<{ ValueKind::I64 as u8 }>(this, data, EXPR_LOCAL_GET);
    }

    #[inline]
    pub unsafe fn set_local(this: *mut Self, data: *mut DataRange) {
        Self::local_op::<{ ValueKind::Void as u8 }>(this, data, EXPR_LOCAL_SET);
    }

    #[inline]
    pub unsafe fn tee_local_f32(this: *mut Self, data: *mut DataRange) {
        Self::local_op::<{ ValueKind::F32 as u8 }>(this, data, EXPR_LOCAL_TEE);
    }

    #[inline]
    pub unsafe fn tee_local_f64(this: *mut Self, data: *mut DataRange) {
        Self::local_op::<{ ValueKind::F64 as u8 }>(this, data, EXPR_LOCAL_TEE);
    }

    #[inline]
    pub unsafe fn tee_local_i32(this: *mut Self, data: *mut DataRange) {
        Self::local_op::<{ ValueKind::I32 as u8 }>(this, data, EXPR_LOCAL_TEE);
    }

    #[inline]
    pub unsafe fn tee_local_i64(this: *mut Self, data: *mut DataRange) {
        Self::local_op::<{ ValueKind::I64 as u8 }>(this, data, EXPR_LOCAL_TEE);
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
    pub unsafe fn shift_locals_to(this: *mut Self, data: *mut DataRange, start_local: BodyGenVar) {
        let max_shift = (DataRange::get_u8(data) as i32 % 8 + 2) as u32;
        let start_index = start_local.index;
        let type_ = start_local.type_;
        let locals_count = Self::all_locals_count(this);
        let mut previous_index = start_index;
        let mut index = start_index;
        for _ in 0..max_shift {
            loop {
                index = rt::rem(index.wrapping_add(1) as usize, locals_count) as u32;
                if Self::local_type(this, index).eq(type_) {
                    break;
                }
            }
            // Never emit more than one shift over all same-typed locals.
            // (In many cases we might end up with only one local with the same type.)
            if index == start_index {
                break;
            }
            WasmFunctionBuilder::emit_get_local((*this).builder, index);
            WasmFunctionBuilder::emit_set_local((*this).builder, previous_index);
            previous_index = index;
        }
    }

    #[inline]
    pub unsafe fn shift_locals(this: *mut Self, data: *mut DataRange) {
        let local = Self::get_random_local(this, data, WASM_TOP.base.to_value_type());
        if WASM_VOID.base.eq(local.type_) || (local.type_.base.is_non_nullable() && !(*this).locals_initialized) {
            return;
        }
        Self::shift_locals_to(this, data, local);
    }

    #[inline]
    pub unsafe fn i32_const_1(this: *mut Self, data: *mut DataRange) {
        WasmFunctionBuilder::emit_i32_const((*this).builder, DataRange::get_pseudo_random_i32::<1>(data));
    }

    #[inline]
    pub unsafe fn i32_const_2(this: *mut Self, data: *mut DataRange) {
        WasmFunctionBuilder::emit_i32_const((*this).builder, DataRange::get_pseudo_random_i32::<2>(data));
    }

    #[inline]
    pub unsafe fn i32_const_3(this: *mut Self, data: *mut DataRange) {
        WasmFunctionBuilder::emit_i32_const((*this).builder, DataRange::get_pseudo_random_i32::<3>(data));
    }

    #[inline]
    pub unsafe fn i32_const_4(this: *mut Self, data: *mut DataRange) {
        WasmFunctionBuilder::emit_i32_const((*this).builder, DataRange::get_pseudo_random_i32::<4>(data));
    }

    #[inline]
    pub unsafe fn i64_const_1(this: *mut Self, data: *mut DataRange) {
        WasmFunctionBuilder::emit_i64_const((*this).builder, DataRange::get_pseudo_random_isize::<1>(data));
    }

    #[inline]
    pub unsafe fn i64_const_2(this: *mut Self, data: *mut DataRange) {
        WasmFunctionBuilder::emit_i64_const((*this).builder, DataRange::get_pseudo_random_isize::<2>(data));
    }

    #[inline]
    pub unsafe fn i64_const_3(this: *mut Self, data: *mut DataRange) {
        WasmFunctionBuilder::emit_i64_const((*this).builder, DataRange::get_pseudo_random_isize::<3>(data));
    }

    #[inline]
    pub unsafe fn i64_const_4(this: *mut Self, data: *mut DataRange) {
        WasmFunctionBuilder::emit_i64_const((*this).builder, DataRange::get_pseudo_random_isize::<4>(data));
    }

    #[inline]
    pub unsafe fn i64_const_5(this: *mut Self, data: *mut DataRange) {
        WasmFunctionBuilder::emit_i64_const((*this).builder, DataRange::get_pseudo_random_isize::<5>(data));
    }

    #[inline]
    pub unsafe fn i64_const_6(this: *mut Self, data: *mut DataRange) {
        WasmFunctionBuilder::emit_i64_const((*this).builder, DataRange::get_pseudo_random_isize::<6>(data));
    }

    #[inline]
    pub unsafe fn i64_const_7(this: *mut Self, data: *mut DataRange) {
        WasmFunctionBuilder::emit_i64_const((*this).builder, DataRange::get_pseudo_random_isize::<7>(data));
    }

    #[inline]
    pub unsafe fn i64_const_8(this: *mut Self, data: *mut DataRange) {
        WasmFunctionBuilder::emit_i64_const((*this).builder, DataRange::get_pseudo_random_isize::<8>(data));
    }

    #[inline]
    pub unsafe fn get_random_global(this: *mut Self, data: *mut DataRange, ensure_mutable: bool) -> BodyGenVar {
        let index: u32 = if ensure_mutable {
            if vector::<u8, allocator<u8>>::empty(&raw const (*this).mutable_globals) {
                return BodyGenVar::new();
            }
            *vector::<u8, allocator<u8>>::index_mut(
                &raw mut (*this).mutable_globals,
                rt::rem(
                    DataRange::get_u8(data) as usize,
                    vector::<u8, allocator<u8>>::size(&raw const (*this).mutable_globals),
                ),
            ) as u32
        } else {
            if vector::<ValueType, allocator<ValueType>>::empty(&raw const (*this).globals) {
                return BodyGenVar::new();
            }
            rt::rem(
                DataRange::get_u8(data) as usize,
                vector::<ValueType, allocator<ValueType>>::size(&raw const (*this).globals),
            ) as u32
        };
        let type_ = *vector::<ValueType, allocator<ValueType>>::index_mut(&raw mut (*this).globals, index as usize);
        BodyGenVar::with_index(index, type_)
    }

    #[inline]
    pub unsafe fn get_global_f32(this: *mut Self, data: *mut DataRange) {
        Self::global_op::<{ ValueKind::F32 as u8 }>(this, data);
    }

    #[inline]
    pub unsafe fn get_global_f64(this: *mut Self, data: *mut DataRange) {
        Self::global_op::<{ ValueKind::F64 as u8 }>(this, data);
    }

    #[inline]
    pub unsafe fn get_global_i32(this: *mut Self, data: *mut DataRange) {
        Self::global_op::<{ ValueKind::I32 as u8 }>(this, data);
    }

    #[inline]
    pub unsafe fn get_global_i64(this: *mut Self, data: *mut DataRange) {
        Self::global_op::<{ ValueKind::I64 as u8 }>(this, data);
    }

    #[inline]
    pub unsafe fn select_with_type_f32(this: *mut Self, data: *mut DataRange) {
        Self::generate_data_range::<{ ValueKind::F32 as u8 }, { ValueKind::F32 as u8 }, { ValueKind::I32 as u8 }>(
            this, data,
        );
        // num_types is always 1.
        let num_types: u8 = 1;
        WasmFunctionBuilder::emit_with_u8_u8(
            (*this).builder,
            EXPR_SELECT_WITH_TYPE,
            num_types,
            ValueTypeBase::value_type_code(&ValueType::primitive_value_kind(ValueKind::F32).base),
        );
    }

    #[inline]
    pub unsafe fn select_with_type_f64(this: *mut Self, data: *mut DataRange) {
        Self::generate_data_range::<{ ValueKind::F64 as u8 }, { ValueKind::F64 as u8 }, { ValueKind::I32 as u8 }>(
            this, data,
        );
        // num_types is always 1.
        let num_types: u8 = 1;
        WasmFunctionBuilder::emit_with_u8_u8(
            (*this).builder,
            EXPR_SELECT_WITH_TYPE,
            num_types,
            ValueTypeBase::value_type_code(&ValueType::primitive_value_kind(ValueKind::F64).base),
        );
    }

    #[inline]
    pub unsafe fn select_with_type_i32(this: *mut Self, data: *mut DataRange) {
        Self::generate_data_range::<{ ValueKind::I32 as u8 }, { ValueKind::I32 as u8 }, { ValueKind::I32 as u8 }>(
            this, data,
        );
        // num_types is always 1.
        let num_types: u8 = 1;
        WasmFunctionBuilder::emit_with_u8_u8(
            (*this).builder,
            EXPR_SELECT_WITH_TYPE,
            num_types,
            ValueTypeBase::value_type_code(&ValueType::primitive_value_kind(ValueKind::I32).base),
        );
    }

    #[inline]
    pub unsafe fn select_with_type_i64(this: *mut Self, data: *mut DataRange) {
        Self::generate_data_range::<{ ValueKind::I64 as u8 }, { ValueKind::I64 as u8 }, { ValueKind::I32 as u8 }>(
            this, data,
        );
        // num_types is always 1.
        let num_types: u8 = 1;
        WasmFunctionBuilder::emit_with_u8_u8(
            (*this).builder,
            EXPR_SELECT_WITH_TYPE,
            num_types,
            ValueTypeBase::value_type_code(&ValueType::primitive_value_kind(ValueKind::I64).base),
        );
    }

    #[inline]
    pub unsafe fn set_global(this: *mut Self, data: *mut DataRange) {
        Self::global_op::<{ ValueKind::Void as u8 }>(this, data);
    }

    #[inline]
    pub unsafe fn throw_or_rethrow(this: *mut Self, data: *mut DataRange) {
        if !V8_FLAGS.wasm_legacy_eh.to_bool() {
            return;
        }
        let rethrow = DataRange::get_bool(data);
        if rethrow && !vector::<i32, allocator<i32>>::empty(&raw const (*this).catch_blocks) {
            let control_depth = VectorValueType::size(&raw const (*this).blocks).wrapping_sub(1) as i32;
            let catch_index: i32 = rt::rem(
                DataRange::get_u8(data) as i32,
                vector::<i32, allocator<i32>>::size(&raw const (*this).catch_blocks) as i32,
            );
            WasmFunctionBuilder::emit_with_u32_v_u32(
                (*this).builder,
                EXPR_RETHROW,
                control_depth.wrapping_sub(*vector::<i32, allocator<i32>>::index_mut(
                    &raw mut (*this).catch_blocks,
                    catch_index as usize,
                )) as u32,
            );
        } else {
            let tag: i32 = rt::rem(
                DataRange::get_u8(data) as i32,
                WasmModuleBuilder::num_tags(WasmFunctionBuilder::builder((*this).builder)),
            );
            let exception_sig = WasmModuleBuilder::get_tag_type(WasmFunctionBuilder::builder((*this).builder), tag);
            Self::generate_value_type_vector(this, FunctionSig::parameters(exception_sig), data);
            WasmFunctionBuilder::emit_with_u32_v_u32((*this).builder, EXPR_THROW, tag as u32);
        }
    }

    #[inline]
    pub unsafe fn sequence_f32(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::F32 as u8 }, { ValueKind::Void as u8 }>(this, data);
    }

    #[inline]
    pub unsafe fn sequence_f64(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::F64 as u8 }, { ValueKind::Void as u8 }>(this, data);
    }

    #[inline]
    pub unsafe fn sequence_i32(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::I32 as u8 }, { ValueKind::Void as u8 }>(this, data);
    }

    #[inline]
    pub unsafe fn sequence_i64(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::I64 as u8 }, { ValueKind::Void as u8 }>(this, data);
    }

    #[inline]
    pub unsafe fn sequence_void_f32_void(this: *mut Self, data: *mut DataRange) {
        Self::generate_data_range::<{ ValueKind::Void as u8 }, { ValueKind::F32 as u8 }, { ValueKind::Void as u8 }>(
            this, data,
        );
    }

    #[inline]
    pub unsafe fn sequence_void_f32_data_range(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::Void as u8 }, { ValueKind::F32 as u8 }>(this, data);
    }

    #[inline]
    pub unsafe fn sequence_void_f64_void(this: *mut Self, data: *mut DataRange) {
        Self::generate_data_range::<{ ValueKind::Void as u8 }, { ValueKind::F64 as u8 }, { ValueKind::Void as u8 }>(
            this, data,
        );
    }

    #[inline]
    pub unsafe fn sequence_void_f64_data_range(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::Void as u8 }, { ValueKind::F64 as u8 }>(this, data);
    }

    #[inline]
    pub unsafe fn sequence_void_i32(this: *mut Self, data: *mut DataRange) {
        Self::generate_data_range::<{ ValueKind::Void as u8 }, { ValueKind::I32 as u8 }, { ValueKind::Void as u8 }>(
            this, data,
        );
    }

    #[inline]
    pub unsafe fn sequence_2(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::Void as u8 }, { ValueKind::I32 as u8 }>(this, data);
    }

    #[inline]
    pub unsafe fn sequence_void_i64_void(this: *mut Self, data: *mut DataRange) {
        Self::generate_data_range::<{ ValueKind::Void as u8 }, { ValueKind::I64 as u8 }, { ValueKind::Void as u8 }>(
            this, data,
        );
    }

    #[inline]
    pub unsafe fn sequence_void_i64_data_range(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::Void as u8 }, { ValueKind::I64 as u8 }>(this, data);
    }

    #[inline]
    pub unsafe fn sequence_void_void_void(this: *mut Self, data: *mut DataRange) {
        Self::generate_void_void_void(this, data);
    }

    #[inline]
    pub unsafe fn sequence_void_void_data_range(this: *mut Self, data: *mut DataRange) {
        Self::generate_3::<{ ValueKind::Void as u8 }>(this, data);
    }

    #[inline]
    pub unsafe fn sequence_void_void(this: *mut Self, data: *mut DataRange) {
        Self::generate_2::<{ ValueKind::Void as u8 }, { ValueKind::Void as u8 }>(this, data);
    }

    #[inline]
    pub unsafe fn memory_size(this: *mut Self, data: *mut DataRange) {
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::num_memories(WasmFunctionBuilder::builder((*this).builder)),
        ) as u8;
        WasmFunctionBuilder::emit_with_u8((*this).builder, EXPR_MEMORY_SIZE, memory_index);
        // The `memory_size` returns an I32. However, `EXPR_MEMORY_SIZE` for memory64
        // returns an I64, so we should convert it.
        if WasmModuleBuilder::is_memory64(WasmFunctionBuilder::builder((*this).builder), memory_index as u32) {
            WasmFunctionBuilder::emit((*this).builder, EXPR_I32_CONVERT_I64);
        }
    }

    #[inline]
    pub unsafe fn grow_memory(this: *mut Self, data: *mut DataRange) {
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::num_memories(WasmFunctionBuilder::builder((*this).builder)),
        ) as u8;
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::is_memory64(WasmFunctionBuilder::builder((*this).builder), memory_index as u32) {
            Self::generate::<{ ValueKind::I64 as u8 }>(this, data);
        } else {
            Self::generate::<{ ValueKind::I32 as u8 }>(this, data);
        }
        WasmFunctionBuilder::emit_with_u8((*this).builder, EXPR_MEMORY_GROW, memory_index);
        // The `grow_memory` returns an I32. However, `EXPR_MEMORY_GROW` for memory64
        // returns an I64, so we should convert it.
        if WasmModuleBuilder::is_memory64(WasmFunctionBuilder::builder((*this).builder), memory_index as u32) {
            WasmFunctionBuilder::emit((*this).builder, EXPR_I32_CONVERT_I64);
        }
    }

    #[inline]
    pub unsafe fn ref_null(this: *mut Self, type_: HeapType, data: *mut DataRange) {
        WasmFunctionBuilder::emit((*this).builder, EXPR_REF_NULL);
        WasmFunctionBuilder::emit_heap_type((*this).builder, type_);
    }

    #[inline]
    pub unsafe fn get_local_ref(this: *mut Self, type_: HeapType, data: *mut DataRange, nullable: Nullability) -> bool {
        let local = Self::get_random_local(this, data, ValueType::ref_maybe_null(type_, nullable));
        if local.is_valid() && (local.type_.base.is_nullable() || (*this).locals_initialized) {
            // With a small chance don't only get the local but first "shift" local
            // values around. This creates more interesting patterns for the typed
            // optimizations.
            if DataRange::get_u8(data) as i32 % 8 == 1 {
                Self::shift_locals_to(this, data, local);
            }
            WasmFunctionBuilder::emit_with_u32_v_u32((*this).builder, EXPR_LOCAL_GET, local.index);
            return true;
        }
        false
    }

    pub unsafe fn get_local_ref_plain(p0: *mut Self, p1: u32, p2: *mut DataRange, p3: u8) -> bool {
        Self::get_local_ref(p0, rt::same_bytes(p1), p2, Nullability::from_raw(p3))
    }

    #[inline]
    pub unsafe fn new_object(this: *mut Self, type_: HeapType, data: *mut DataRange, nullable: Nullability) -> bool {
        let index = type_.ref_index();
        let new_default = DataRange::get_bool(data);
        let mbuilder = WasmFunctionBuilder::builder((*this).builder);
        if WasmModuleBuilder::is_struct_type_module_type_index(mbuilder, index) {
            let struct_gen = WasmModuleBuilder::get_struct_type_module_type_index(mbuilder, index);
            let field_count = StructTypeBase::field_count(struct_gen as *const StructTypeBase) as i32;
            let can_be_defaultable = all_of_value_type(
                StructType::fields(struct_gen).begin(),
                StructType::fields(struct_gen).end(),
                |type_: ValueType| type_.base.is_defaultable(),
            );
            let has_descriptor = WasmModuleBuilder::has_descriptor(mbuilder, index);
            let opcode: WasmOpcode;
            if new_default && can_be_defaultable {
                opcode = if has_descriptor { EXPR_STRUCT_NEW_DEFAULT_DESC } else { EXPR_STRUCT_NEW_DEFAULT };
            } else {
                opcode = if has_descriptor { EXPR_STRUCT_NEW_DESC } else { EXPR_STRUCT_NEW };
                for i in 0..field_count {
                    Self::generate_value_type(this, StructType::field(struct_gen, i as u32).unpacked(), data);
                }
            }
            if has_descriptor {
                let descriptor = WasmModuleBuilder::get_descriptor(mbuilder, index);
                Self::generate_ref_heap_type(
                    this,
                    HeapType::index(descriptor, SharedFlag::new(false), RefTypeKind::Struct, Exactness::AnySubtype)
                        .as_exact(Exactness::Exact),
                    data,
                    Nullability::NonNullable,
                );
            }
            WasmFunctionBuilder::emit_with_prefix((*this).builder, opcode);
            WasmFunctionBuilder::emit_u32_v((*this).builder, index);
        } else if WasmModuleBuilder::is_array_type_module_type_index(mbuilder, index) {
            let element_type = (*WasmModuleBuilder::get_array_type_module_type_index(mbuilder, index)).element_type();
            let can_be_defaultable = element_type.base.is_defaultable();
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
            let on =
                *(&raw mut array_new_op as *mut WasmOpcode).add(rt::rem(DataRange::get_u8(data) as usize, op_size));
            match on {
                EXPR_ARRAY_NEW_ELEM | EXPR_ARRAY_NEW_DATA | EXPR_ARRAY_NEW => 'switch: {
                    if matches!(on, EXPR_ARRAY_NEW_ELEM | EXPR_ARRAY_NEW_DATA) {
                        // This is more restrictive than it has to be.
                        // TODO(14034): Also support nonnullable and non-index reference
                        // types.
                        if element_type.base.has_index() && element_type.base.is_nullable() {
                            // Add a new element segment with the corresponding type.
                            let element_segment = generate_ref_type_element_segment(data, mbuilder, element_type);
                            // Generate offset, length.
                            // TODO(14034): Change the distribution here to make it more likely
                            // that the numbers are in range.
                            Self::generate_value_type_base(
                                this,
                                initializer_list::of(&[WASM_I32.base, WASM_I32.base]),
                                data,
                            );
                            // Generate array.new_elem instruction.
                            WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_ARRAY_NEW_ELEM);
                            WasmFunctionBuilder::emit_u32_v((*this).builder, index);
                            WasmFunctionBuilder::emit_u32_v_u32((*this).builder, element_segment);
                            break 'switch;
                        } else if !element_type.base.is_ref() {
                            // Lazily create a data segment if the module doesn't have one yet.
                            if WasmModuleBuilder::num_data_segments(mbuilder) == 0 {
                                generate_passive_data_segment(data, mbuilder);
                            }
                            let data_index: i32 =
                                rt::rem(DataRange::get_u8(data) as i32, WasmModuleBuilder::num_data_segments(mbuilder));
                            // Generate offset, length.
                            Self::generate_value_type_base(
                                this,
                                initializer_list::of(&[WASM_I32.base, WASM_I32.base]),
                                data,
                            );
                            WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_ARRAY_NEW_DATA);
                            WasmFunctionBuilder::emit_u32_v((*this).builder, index);
                            WasmFunctionBuilder::emit_u32_v_u32((*this).builder, data_index as u32);
                            break 'switch;
                        }
                    }
                    Self::generate_value_type(this, element_type.unpacked(), data);
                    Self::generate_value_type(this, WASM_I32.to_value_type(), data);
                    WasmFunctionBuilder::emit_i32_const((*this).builder, MAX_ARRAY_SIZE);
                    WasmFunctionBuilder::emit((*this).builder, EXPR_I32_REM_S);
                    WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_ARRAY_NEW);
                    WasmFunctionBuilder::emit_u32_v((*this).builder, index);
                }
                EXPR_ARRAY_NEW_FIXED => {
                    let element_count = (DataRange::get_u8(data) as usize).min(DataRange::size(data));
                    for _ in 0..element_count {
                        Self::generate_value_type(this, element_type.unpacked(), data);
                    }
                    WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_ARRAY_NEW_FIXED);
                    WasmFunctionBuilder::emit_u32_v((*this).builder, index);
                    WasmFunctionBuilder::emit_u32_v_u32((*this).builder, element_count as u32);
                }
                EXPR_ARRAY_NEW_DEFAULT => {
                    Self::generate_value_type(this, WASM_I32.to_value_type(), data);
                    WasmFunctionBuilder::emit_i32_const((*this).builder, MAX_ARRAY_SIZE);
                    WasmFunctionBuilder::emit((*this).builder, EXPR_I32_REM_S);
                    WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_ARRAY_NEW_DEFAULT);
                    WasmFunctionBuilder::emit_u32_v((*this).builder, index);
                }
                _ => {
                    fatal!(c"Unimplemented opcode");
                }
            }
        } else {
            check!(WasmModuleBuilder::is_signature_module_type_index(mbuilder, index), c"mbuilder->IsSignature(index)");
            // Map the type index to a function index.
            // TODO(14034): Consider choosing a random function from among those
            // matching the signature (including function subtyping?).
            let mut declared_func_index = index.base.index.wrapping_sub(
                vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).arrays).wrapping_add(vector::<
                    ModuleTypeIndex,
                    allocator<ModuleTypeIndex>,
                >::size(
                    (*this).structs,
                )) as u32,
            );
            let num_functions = WasmModuleBuilder::num_declared_functions(mbuilder) as usize;
            let sig = WasmModuleBuilder::get_signature_module_type_index(mbuilder, index);
            for _ in 0..num_functions {
                if sig == WasmFunctionBuilder::signature(WasmModuleBuilder::get_function(mbuilder, declared_func_index))
                {
                    let absolute_func_index =
                        (Self::num_imported_functions(this) as u32).wrapping_add(declared_func_index);
                    WasmFunctionBuilder::emit_with_u32_v_u32((*this).builder, EXPR_REF_FUNC, absolute_func_index);
                    return true;
                }
                declared_func_index = (declared_func_index.wrapping_add(1) as usize % num_functions) as u32;
            }
            // We did not find a function matching the requested signature.
            WasmFunctionBuilder::emit_with_i32_v((*this).builder, EXPR_REF_NULL, index.base.index as i32);
            if matches!(nullable, Nullability::NonNullable) {
                WasmFunctionBuilder::emit((*this).builder, EXPR_REF_AS_NON_NULL);
            }
        }
        true
    }

    pub unsafe fn new_object_plain(p0: *mut Self, p1: u32, p2: *mut DataRange, p3: u8) -> bool {
        Self::new_object(p0, rt::same_bytes(p1), p2, Nullability::from_raw(p3))
    }

    #[inline]
    pub unsafe fn table_op(
        this: *mut Self,
        index: u32,
        types: *mut vector<ValueType, allocator<ValueType>>,
        data: *mut DataRange,
        opcode: WasmOpcode,
    ) {
        let mut i: usize = 0;
        while i < vector::<ValueType, allocator<ValueType>>::size(types) {
            // When passing the reftype by default WASM_FUNC_REF is used.
            // Then the type is changed according to its table type.
            if WASM_FUNC_REF.base.eq(*vector::<ValueType, allocator<ValueType>>::index_mut(types, i)) {
                *vector::<ValueType, allocator<ValueType>>::index_mut(types, i) =
                    WasmModuleBuilder::get_table_type(WasmFunctionBuilder::builder((*this).builder), index);
            }
            i += 1;
        }
        Self::generate_value_type_vector(
            this,
            vector_of::<vector<ValueType, allocator<ValueType>>, ValueType>(types).to_value_type_vector(),
            data,
        );
        if opcode == EXPR_TABLE_SET {
            WasmFunctionBuilder::emit((*this).builder, opcode);
        } else {
            WasmFunctionBuilder::emit_with_prefix((*this).builder, opcode);
        }
        WasmFunctionBuilder::emit_u32_v_u32((*this).builder, index);
        // The `table_size` and `table_grow` should return an I32. However, the Wasm
        // instruction for table64 returns an I64, so it should be converted.
        if (opcode == EXPR_TABLE_SIZE || opcode == EXPR_TABLE_GROW)
            && WasmModuleBuilder::is_table64(WasmFunctionBuilder::builder((*this).builder), index)
        {
            WasmFunctionBuilder::emit((*this).builder, EXPR_I32_CONVERT_I64);
        }
    }

    #[inline]
    pub unsafe fn table_address_type(this: *mut Self, table_index: i32) -> ValueType {
        (if WasmModuleBuilder::is_table64(WasmFunctionBuilder::builder((*this).builder), table_index as u32) {
            WASM_I64
        } else {
            WASM_I32
        })
        .to_value_type()
    }

    #[inline]
    pub unsafe fn select_random_table(this: *mut Self, data: *mut DataRange) -> pair<i32, ValueType> {
        let num_tables = WasmModuleBuilder::num_tables(WasmFunctionBuilder::builder((*this).builder));
        let index: i32 = rt::rem(DataRange::get_u8(data) as i32, num_tables);
        let address_type = Self::table_address_type(this, index);
        pair::with_u1(index, address_type)
    }

    #[inline]
    pub unsafe fn table_get(this: *mut Self, type_: HeapType, data: *mut DataRange, nullable: Nullability) -> bool {
        let needed_type = ValueType::ref_maybe_null(type_, nullable);
        let table_count = WasmModuleBuilder::num_tables(WasmFunctionBuilder::builder((*this).builder));
        let mut table = ZoneVector::<u32>::new(WasmModuleBuilder::zone(WasmFunctionBuilder::builder((*this).builder)));
        for i in 0..table_count {
            if WasmModuleBuilder::get_table_type(WasmFunctionBuilder::builder((*this).builder), i as u32)
                .eq(needed_type)
            {
                ZoneVector::<u32>::push_back(&raw mut table, &mut (i as u32));
            }
        }
        if ZoneVector::<u32>::empty(&raw const table) {
            return false;
        }
        let table_index = *ZoneVector::<u32>::index_mut(
            &raw mut table,
            rt::rem(DataRange::get_u8(data) as i32, ZoneVector::<u32>::size(&raw const table) as i32) as usize,
        ) as i32;
        let address_type = Self::table_address_type(this, table_index);
        Self::generate_value_type(this, address_type, data);
        WasmFunctionBuilder::emit((*this).builder, EXPR_TABLE_GET);
        WasmFunctionBuilder::emit_u32_v_u32((*this).builder, table_index as u32);
        true
    }

    pub unsafe fn table_get_plain(p0: *mut Self, p1: u32, p2: *mut DataRange, p3: u8) -> bool {
        Self::table_get(p0, rt::same_bytes(p1), p2, Nullability::from_raw(p3))
    }

    #[inline]
    pub unsafe fn table_set(this: *mut Self, data: *mut DataRange) {
        let pair { first: table_index, second: address_type } = Self::select_random_table(this, data);
        Self::table_op(
            this,
            table_index as u32,
            &mut rt::scoped(vector::<ValueType, allocator<ValueType>>::from_initializer_list(initializer_list::of(&[
                address_type,
                WASM_FUNC_REF.base.to_value_type(),
            ])))
            .0,
            data,
            EXPR_TABLE_SET,
        );
    }

    #[inline]
    pub unsafe fn table_size(this: *mut Self, data: *mut DataRange) {
        let table_index = Self::select_random_table(this, data).first;
        Self::table_op(
            this,
            table_index as u32,
            &mut rt::scoped(vector::<ValueType, allocator<ValueType>>::new()).0,
            data,
            EXPR_TABLE_SIZE,
        );
    }

    #[inline]
    pub unsafe fn table_grow(this: *mut Self, data: *mut DataRange) {
        let pair { first: table_index, second: address_type } = Self::select_random_table(this, data);
        Self::table_op(
            this,
            table_index as u32,
            &mut rt::scoped(vector::<ValueType, allocator<ValueType>>::from_initializer_list(initializer_list::of(&[
                WASM_FUNC_REF.base.to_value_type(),
                address_type,
            ])))
            .0,
            data,
            EXPR_TABLE_GROW,
        );
    }

    #[inline]
    pub unsafe fn table_fill(this: *mut Self, data: *mut DataRange) {
        let pair { first: table_index, second: address_type } = Self::select_random_table(this, data);
        Self::table_op(
            this,
            table_index as u32,
            &mut rt::scoped(vector::<ValueType, allocator<ValueType>>::from_initializer_list(initializer_list::of(&[
                address_type,
                WASM_FUNC_REF.base.to_value_type(),
                address_type,
            ])))
            .0,
            data,
            EXPR_TABLE_FILL,
        );
    }

    #[inline]
    pub unsafe fn table_copy(this: *mut Self, data: *mut DataRange) {
        let needed_type =
            (*if DataRange::get_bool(data) { WASM_FUNC_REF_STATIC.p() } else { WASM_EXTERN_REF_STATIC.p() })
                .base
                .to_value_type();
        let table_count = WasmModuleBuilder::num_tables(WasmFunctionBuilder::builder((*this).builder));
        let mut table = ZoneVector::<u32>::new(WasmModuleBuilder::zone(WasmFunctionBuilder::builder((*this).builder)));
        for i in 0..table_count {
            if WasmModuleBuilder::get_table_type(WasmFunctionBuilder::builder((*this).builder), i as u32)
                .eq(needed_type)
            {
                ZoneVector::<u32>::push_back(&raw mut table, &mut (i as u32));
            }
        }
        if ZoneVector::<u32>::empty(&raw const table) {
            return;
        }
        let first_index: i32 =
            rt::rem(DataRange::get_u8(data) as i32, ZoneVector::<u32>::size(&raw const table) as i32);
        let second_index: i32 =
            rt::rem(DataRange::get_u8(data) as i32, ZoneVector::<u32>::size(&raw const table) as i32);
        let first_addrtype =
            Self::table_address_type(this, *ZoneVector::<u32>::index_mut(&raw mut table, first_index as usize) as i32);
        let second_addrtype =
            Self::table_address_type(this, *ZoneVector::<u32>::index_mut(&raw mut table, second_index as usize) as i32);
        let result_addrtype: ValueType =
            if WASM_I32.eq(first_addrtype) { WASM_I32.to_value_type() } else { second_addrtype };
        Self::generate_value_type(this, first_addrtype, data);
        Self::generate_value_type(this, second_addrtype, data);
        Self::generate_value_type(this, result_addrtype, data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_TABLE_COPY);
        WasmFunctionBuilder::emit_u32_v_u32(
            (*this).builder,
            *ZoneVector::<u32>::index_mut(&raw mut table, first_index as usize),
        );
        WasmFunctionBuilder::emit_u32_v_u32(
            (*this).builder,
            *ZoneVector::<u32>::index_mut(&raw mut table, second_index as usize),
        );
    }

    #[inline]
    pub unsafe fn find_suitable_array(
        this: *mut Self,
        value_type: ValueType,
        allow_packed: bool,
        data: *mut DataRange,
    ) -> optional<ModuleTypeIndex> {
        let builder = WasmFunctionBuilder::builder((*this).builder);
        let mut array_indices = ZoneVector::<ModuleTypeIndex>::new(WasmModuleBuilder::zone(builder));
        for i in rt::values(
            vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::begin((*this).arrays).__i,
            vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::end((*this).arrays).__i,
        ) {
            let result_type: ValueType = if allow_packed {
                (*WasmModuleBuilder::get_array_type_module_type_index(builder, i)).element_type().unpacked()
            } else {
                (*WasmModuleBuilder::get_array_type_module_type_index(builder, i)).element_type()
            };
            if result_type.eq(value_type) {
                ZoneVector::<ModuleTypeIndex>::push_back_copy(&raw mut array_indices, &raw const i);
            }
        }
        if ZoneVector::<ModuleTypeIndex>::empty(&raw const array_indices) {
            return optional::from_nullopt_t(NULLOPT);
        }
        let index: i32 = rt::rem(
            DataRange::get_u8(data) as i32,
            ZoneVector::<ModuleTypeIndex>::size(&raw const array_indices) as i32,
        );
        optional::from_v_ref(*ZoneVector::<ModuleTypeIndex>::index_mut(&raw mut array_indices, index as usize))
    }

    #[inline]
    pub unsafe fn array_get_helper(this: *mut Self, value_type: ValueType, data: *mut DataRange) -> bool {
        let builder = WasmFunctionBuilder::builder((*this).builder);
        let mut matching_array = Self::find_suitable_array(this, value_type, true, data);
        if !matching_array.to_bool() {
            return false;
        }
        let array_index = *optional::<ModuleTypeIndex>::deref_mut(&raw mut matching_array);
        Self::generate_ref_heap_type(
            this,
            HeapType::index(array_index, SharedFlag::new(false), RefTypeKind::Array, Exactness::AnySubtype),
            data,
            Nullability::Nullable,
        );
        Self::generate_value_type(this, WASM_I32.to_value_type(), data);
        if (*WasmModuleBuilder::get_array_type_module_type_index(builder, array_index)).element_type().base.is_packed()
        {
            WasmFunctionBuilder::emit_with_prefix(
                (*this).builder,
                if DataRange::get_bool(data) { EXPR_ARRAY_GET_S } else { EXPR_ARRAY_GET_U },
            );
        } else {
            WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_ARRAY_GET);
        }
        WasmFunctionBuilder::emit_u32_v((*this).builder, array_index);
        true
    }

    #[inline]
    pub unsafe fn array_get_f32(this: *mut Self, data: *mut DataRange) {
        let got_array_value = Self::array_get_helper(this, ValueType::primitive_value_kind(ValueKind::F32), data);
        if !got_array_value {
            Self::generate::<{ ValueKind::F32 as u8 }>(this, data);
        }
    }

    #[inline]
    pub unsafe fn array_get_f64(this: *mut Self, data: *mut DataRange) {
        let got_array_value = Self::array_get_helper(this, ValueType::primitive_value_kind(ValueKind::F64), data);
        if !got_array_value {
            Self::generate::<{ ValueKind::F64 as u8 }>(this, data);
        }
    }

    #[inline]
    pub unsafe fn array_get_i32(this: *mut Self, data: *mut DataRange) {
        let got_array_value = Self::array_get_helper(this, ValueType::primitive_value_kind(ValueKind::I32), data);
        if !got_array_value {
            Self::generate::<{ ValueKind::I32 as u8 }>(this, data);
        }
    }

    #[inline]
    pub unsafe fn array_get_i64(this: *mut Self, data: *mut DataRange) {
        let got_array_value = Self::array_get_helper(this, ValueType::primitive_value_kind(ValueKind::I64), data);
        if !got_array_value {
            Self::generate::<{ ValueKind::I64 as u8 }>(this, data);
        }
    }

    #[inline]
    pub unsafe fn array_get_ref(this: *mut Self, type_: HeapType, data: *mut DataRange, nullable: Nullability) -> bool {
        let needed_type = ValueType::ref_maybe_null(type_, nullable);
        Self::array_get_helper(this, needed_type, data)
    }

    pub unsafe fn array_get_ref_plain(p0: *mut Self, p1: u32, p2: *mut DataRange, p3: u8) -> bool {
        Self::array_get_ref(p0, rt::same_bytes(p1), p2, Nullability::from_raw(p3))
    }

    #[inline]
    pub unsafe fn array_atomic_get_helper(this: *mut Self, value_type: ValueType, data: *mut DataRange) -> bool {
        if !V8_FLAGS.wasm_shared.to_bool() {
            return false;
        }
        let builder = WasmFunctionBuilder::builder((*this).builder);
        let mut matching_array = Self::find_suitable_array(this, value_type, true, data);
        if !matching_array.to_bool() {
            return false;
        }
        let array_index = *optional::<ModuleTypeIndex>::deref_mut(&raw mut matching_array);
        Self::generate_ref_heap_type(
            this,
            HeapType::index(array_index, SharedFlag::new(false), RefTypeKind::Array, Exactness::AnySubtype),
            data,
            Nullability::Nullable,
        );
        Self::generate_value_type(this, WASM_I32.to_value_type(), data);
        if (*WasmModuleBuilder::get_array_type_module_type_index(builder, array_index)).element_type().base.is_packed()
        {
            WasmFunctionBuilder::emit_with_prefix(
                (*this).builder,
                if DataRange::get_bool(data) { EXPR_ARRAY_ATOMIC_GET_S } else { EXPR_ARRAY_ATOMIC_GET_U },
            );
        } else {
            WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_ARRAY_ATOMIC_GET);
        }
        WasmFunctionBuilder::emit_byte(
            (*this).builder,
            if DataRange::get_bool(data) { MemoryOrdering::AtomicSeqCst } else { MemoryOrdering::AtomicAcqRel } as u8,
        );
        WasmFunctionBuilder::emit_u32_v((*this).builder, array_index);
        true
    }

    #[inline]
    pub unsafe fn array_atomic_get_ref(
        this: *mut Self,
        type_: HeapType,
        data: *mut DataRange,
        nullable: Nullability,
    ) -> bool {
        if !Self::top_type(this, type_).eq(WASM_ANY_REF.to_heap_type()) {
            // array.atomic.get is only valid on subtypes of anyref.
            return false;
        }
        let needed_type = ValueType::ref_maybe_null(type_, nullable);
        Self::array_atomic_get_helper(this, needed_type, data)
    }

    pub unsafe fn array_atomic_get_ref_plain(p0: *mut Self, p1: u32, p2: *mut DataRange, p3: u8) -> bool {
        Self::array_atomic_get_ref(p0, rt::same_bytes(p1), p2, Nullability::from_raw(p3))
    }

    #[inline]
    pub unsafe fn array_atomic_rmw_helper(
        this: *mut Self,
        opcode: WasmOpcode,
        value_type: ValueType,
        data: *mut DataRange,
    ) -> bool {
        if !V8_FLAGS.wasm_shared.to_bool() {
            return false;
        }
        let mut matching_array = Self::find_suitable_array(this, value_type, false, data);
        if !matching_array.to_bool() {
            return false;
        }
        let array_index = *optional::<ModuleTypeIndex>::deref_mut(&raw mut matching_array);
        Self::generate_ref_heap_type(
            this,
            HeapType::index(array_index, SharedFlag::new(false), RefTypeKind::Array, Exactness::AnySubtype),
            data,
            Nullability::Nullable,
        );
        Self::generate_value_type(this, WASM_I32.to_value_type(), data);
        Self::generate_value_type(this, value_type, data);
        if opcode == EXPR_ARRAY_ATOMIC_COMPARE_EXCHANGE {
            Self::generate_value_type(this, value_type, data);
        }
        WasmFunctionBuilder::emit_with_prefix((*this).builder, opcode);
        WasmFunctionBuilder::emit_byte(
            (*this).builder,
            if DataRange::get_bool(data) { MemoryOrdering::AtomicSeqCst } else { MemoryOrdering::AtomicAcqRel } as u8,
        );
        WasmFunctionBuilder::emit_u32_v((*this).builder, array_index);
        true
    }

    #[inline]
    pub unsafe fn array_atomic_rmw_op_expr_array_atomic_add_i32(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::array_atomic_rmw_helper(
            this,
            EXPR_ARRAY_ATOMIC_ADD,
            ValueType::primitive_value_kind(ValueKind::I32),
            data,
        );
        if !got_value {
            Self::generate::<{ ValueKind::I32 as u8 }>(this, data);
        }
    }

    #[inline]
    pub unsafe fn array_atomic_rmw_op_expr_array_atomic_add_i64(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::array_atomic_rmw_helper(
            this,
            EXPR_ARRAY_ATOMIC_ADD,
            ValueType::primitive_value_kind(ValueKind::I64),
            data,
        );
        if !got_value {
            Self::generate::<{ ValueKind::I64 as u8 }>(this, data);
        }
    }

    #[inline]
    pub unsafe fn array_atomic_rmw_op_expr_array_atomic_and_i32(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::array_atomic_rmw_helper(
            this,
            EXPR_ARRAY_ATOMIC_AND,
            ValueType::primitive_value_kind(ValueKind::I32),
            data,
        );
        if !got_value {
            Self::generate::<{ ValueKind::I32 as u8 }>(this, data);
        }
    }

    #[inline]
    pub unsafe fn array_atomic_rmw_op_expr_array_atomic_and_i64(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::array_atomic_rmw_helper(
            this,
            EXPR_ARRAY_ATOMIC_AND,
            ValueType::primitive_value_kind(ValueKind::I64),
            data,
        );
        if !got_value {
            Self::generate::<{ ValueKind::I64 as u8 }>(this, data);
        }
    }

    #[inline]
    pub unsafe fn array_atomic_rmw_op_expr_array_atomic_compare_exchange_i32(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::array_atomic_rmw_helper(
            this,
            EXPR_ARRAY_ATOMIC_COMPARE_EXCHANGE,
            ValueType::primitive_value_kind(ValueKind::I32),
            data,
        );
        if !got_value {
            Self::generate::<{ ValueKind::I32 as u8 }>(this, data);
        }
    }

    #[inline]
    pub unsafe fn array_atomic_rmw_op_expr_array_atomic_compare_exchange_i64(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::array_atomic_rmw_helper(
            this,
            EXPR_ARRAY_ATOMIC_COMPARE_EXCHANGE,
            ValueType::primitive_value_kind(ValueKind::I64),
            data,
        );
        if !got_value {
            Self::generate::<{ ValueKind::I64 as u8 }>(this, data);
        }
    }

    #[inline]
    pub unsafe fn array_atomic_rmw_op_expr_array_atomic_exchange_i32(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::array_atomic_rmw_helper(
            this,
            EXPR_ARRAY_ATOMIC_EXCHANGE,
            ValueType::primitive_value_kind(ValueKind::I32),
            data,
        );
        if !got_value {
            Self::generate::<{ ValueKind::I32 as u8 }>(this, data);
        }
    }

    #[inline]
    pub unsafe fn array_atomic_rmw_op_expr_array_atomic_exchange_i64(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::array_atomic_rmw_helper(
            this,
            EXPR_ARRAY_ATOMIC_EXCHANGE,
            ValueType::primitive_value_kind(ValueKind::I64),
            data,
        );
        if !got_value {
            Self::generate::<{ ValueKind::I64 as u8 }>(this, data);
        }
    }

    #[inline]
    pub unsafe fn array_atomic_rmw_op_expr_array_atomic_or_i32(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::array_atomic_rmw_helper(
            this,
            EXPR_ARRAY_ATOMIC_OR,
            ValueType::primitive_value_kind(ValueKind::I32),
            data,
        );
        if !got_value {
            Self::generate::<{ ValueKind::I32 as u8 }>(this, data);
        }
    }

    #[inline]
    pub unsafe fn array_atomic_rmw_op_expr_array_atomic_or_i64(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::array_atomic_rmw_helper(
            this,
            EXPR_ARRAY_ATOMIC_OR,
            ValueType::primitive_value_kind(ValueKind::I64),
            data,
        );
        if !got_value {
            Self::generate::<{ ValueKind::I64 as u8 }>(this, data);
        }
    }

    #[inline]
    pub unsafe fn array_atomic_rmw_op_expr_array_atomic_sub_i32(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::array_atomic_rmw_helper(
            this,
            EXPR_ARRAY_ATOMIC_SUB,
            ValueType::primitive_value_kind(ValueKind::I32),
            data,
        );
        if !got_value {
            Self::generate::<{ ValueKind::I32 as u8 }>(this, data);
        }
    }

    #[inline]
    pub unsafe fn array_atomic_rmw_op_expr_array_atomic_sub_i64(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::array_atomic_rmw_helper(
            this,
            EXPR_ARRAY_ATOMIC_SUB,
            ValueType::primitive_value_kind(ValueKind::I64),
            data,
        );
        if !got_value {
            Self::generate::<{ ValueKind::I64 as u8 }>(this, data);
        }
    }

    #[inline]
    pub unsafe fn array_atomic_rmw_op_expr_array_atomic_xor_i32(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::array_atomic_rmw_helper(
            this,
            EXPR_ARRAY_ATOMIC_XOR,
            ValueType::primitive_value_kind(ValueKind::I32),
            data,
        );
        if !got_value {
            Self::generate::<{ ValueKind::I32 as u8 }>(this, data);
        }
    }

    #[inline]
    pub unsafe fn array_atomic_rmw_op_expr_array_atomic_xor_i64(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::array_atomic_rmw_helper(
            this,
            EXPR_ARRAY_ATOMIC_XOR,
            ValueType::primitive_value_kind(ValueKind::I64),
            data,
        );
        if !got_value {
            Self::generate::<{ ValueKind::I64 as u8 }>(this, data);
        }
    }

    #[inline]
    pub unsafe fn array_atomic_rmw_xchg_ref(
        this: *mut Self,
        type_: HeapType,
        data: *mut DataRange,
        nullable: Nullability,
    ) -> bool {
        if !Self::top_type(this, type_).eq(WASM_ANY_REF.to_heap_type()) {
            // array.atomic.rmw.xchg is only valid on subtypes of anyref.
            return false;
        }
        let needed_type = ValueType::ref_maybe_null(type_, nullable);
        Self::array_atomic_rmw_helper(this, EXPR_ARRAY_ATOMIC_EXCHANGE, needed_type, data)
    }

    pub unsafe fn array_atomic_rmw_xchg_ref_plain(p0: *mut Self, p1: u32, p2: *mut DataRange, p3: u8) -> bool {
        Self::array_atomic_rmw_xchg_ref(p0, rt::same_bytes(p1), p2, Nullability::from_raw(p3))
    }

    #[inline]
    pub unsafe fn array_atomic_rmw_cmpxchg_ref(
        this: *mut Self,
        type_: HeapType,
        data: *mut DataRange,
        nullable: Nullability,
    ) -> bool {
        if !Self::top_type(this, type_).eq(WASM_EQ_REF.to_heap_type()) {
            // array.atomic.rmw.cmpxchg is only valid on subtypes of eqref.
            return false;
        }
        let needed_type = ValueType::ref_maybe_null(type_, nullable);
        Self::array_atomic_rmw_helper(this, EXPR_ARRAY_ATOMIC_COMPARE_EXCHANGE, needed_type, data)
    }

    pub unsafe fn array_atomic_rmw_cmpxchg_ref_plain(p0: *mut Self, p1: u32, p2: *mut DataRange, p3: u8) -> bool {
        Self::array_atomic_rmw_cmpxchg_ref(p0, rt::same_bytes(p1), p2, Nullability::from_raw(p3))
    }

    #[inline]
    pub unsafe fn i31_get(this: *mut Self, data: *mut DataRange) {
        Self::generate_ref_heap_type(this, WASM_I31_REF.to_heap_type(), data, Nullability::Nullable);
        if DataRange::get_bool(data) {
            WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I31_GET_S);
        } else {
            WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I31_GET_U);
        }
    }

    #[inline]
    pub unsafe fn array_len(this: *mut Self, data: *mut DataRange) {
        Self::generate_ref_heap_type(this, WASM_ARRAY_REF.to_heap_type(), data, Nullability::Nullable);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_ARRAY_LEN);
    }

    #[inline]
    pub unsafe fn array_copy(this: *mut Self, data: *mut DataRange) {
        // TODO(14034): The source element type only has to be a subtype of the
        // destination element type. Currently this only generates copy from same
        // typed arrays.
        let array_index = *vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::index(
            (*this).arrays,
            rt::rem(
                DataRange::get_u8(data) as usize,
                vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).arrays),
            ),
        );
        Self::generate_ref_heap_type(
            this,
            HeapType::index(array_index, SharedFlag::new(false), RefTypeKind::Array, Exactness::AnySubtype),
            data,
            Nullability::Nullable,
        ); // destination
        Self::generate_value_type(this, WASM_I32.to_value_type(), data); // destination index
        Self::generate_ref_heap_type(
            this,
            HeapType::index(array_index, SharedFlag::new(false), RefTypeKind::Array, Exactness::AnySubtype),
            data,
            Nullability::Nullable,
        ); // source
        Self::generate_value_type(this, WASM_I32.to_value_type(), data); // source index
        Self::generate_value_type(this, WASM_I32.to_value_type(), data); // length
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_ARRAY_COPY);
        WasmFunctionBuilder::emit_u32_v((*this).builder, array_index); // destination array type index
        WasmFunctionBuilder::emit_u32_v((*this).builder, array_index); // source array type index
    }

    #[inline]
    pub unsafe fn array_fill(this: *mut Self, data: *mut DataRange) {
        let array_index = *vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::index(
            (*this).arrays,
            rt::rem(
                DataRange::get_u8(data) as usize,
                vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).arrays),
            ),
        );
        let element_type = (*WasmModuleBuilder::get_array_type_module_type_index(
            WasmFunctionBuilder::builder((*this).builder),
            array_index,
        ))
        .element_type()
        .unpacked();
        Self::generate_ref_heap_type(
            this,
            HeapType::index(array_index, SharedFlag::new(false), RefTypeKind::Array, Exactness::AnySubtype),
            data,
            Nullability::Nullable,
        ); // array
        Self::generate_value_type(this, WASM_I32.to_value_type(), data); // offset
        Self::generate_value_type(this, element_type, data); // value
        Self::generate_value_type(this, WASM_I32.to_value_type(), data); // length
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_ARRAY_FILL);
        WasmFunctionBuilder::emit_u32_v((*this).builder, array_index);
    }

    #[inline]
    pub unsafe fn array_init_data(this: *mut Self, data: *mut DataRange) {
        let array_index = *vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::index(
            (*this).arrays,
            rt::rem(
                DataRange::get_u8(data) as usize,
                vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).arrays),
            ),
        );
        let array_type = WasmModuleBuilder::get_array_type_module_type_index(
            WasmFunctionBuilder::builder((*this).builder),
            array_index,
        );
        let element_type = (*array_type).element_type().unpacked();
        if element_type.base.is_ref() {
            return;
        }
        if WasmModuleBuilder::num_data_segments(WasmFunctionBuilder::builder((*this).builder)) == 0 {
            generate_passive_data_segment(data, WasmFunctionBuilder::builder((*this).builder));
        }
        let data_index: i32 = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::num_data_segments(WasmFunctionBuilder::builder((*this).builder)),
        );
        // Generate array, index, data_offset, length.
        Self::generate_value_type_base(
            this,
            initializer_list::of(&[
                ValueType::ref_null_module_type_index(array_index, SharedFlag::new(false), RefTypeKind::Array).base,
                WASM_I32.base,
                WASM_I32.base,
                WASM_I32.base,
            ]),
            data,
        );
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_ARRAY_INIT_DATA);
        WasmFunctionBuilder::emit_u32_v((*this).builder, array_index);
        WasmFunctionBuilder::emit_u32_v_u32((*this).builder, data_index as u32);
    }

    #[inline]
    pub unsafe fn array_init_elem(this: *mut Self, data: *mut DataRange) {
        let array_index = *vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::index(
            (*this).arrays,
            rt::rem(
                DataRange::get_u8(data) as usize,
                vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).arrays),
            ),
        );
        let array_type = WasmModuleBuilder::get_array_type_module_type_index(
            WasmFunctionBuilder::builder((*this).builder),
            array_index,
        );
        let element_type = (*array_type).element_type().unpacked();
        // This is more restrictive than it has to be.
        // TODO(14034): Also support nonnullable and non-index reference
        // types.
        if !element_type.base.has_index() || element_type.base.is_non_nullable() {
            return;
        }
        // Add a new element segment with the corresponding type.
        let element_segment =
            generate_ref_type_element_segment(data, WasmFunctionBuilder::builder((*this).builder), element_type);
        // Generate array, index, elem_offset, length.
        // TODO(14034): Change the distribution here to make it more likely
        // that the numbers are in range.
        Self::generate_value_type_base(
            this,
            initializer_list::of(&[
                ValueType::ref_null_module_type_index(array_index, SharedFlag::new(false), RefTypeKind::Array).base,
                WASM_I32.base,
                WASM_I32.base,
                WASM_I32.base,
            ]),
            data,
        );
        // Generate array.new_elem instruction.
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_ARRAY_INIT_ELEM);
        WasmFunctionBuilder::emit_u32_v((*this).builder, array_index);
        WasmFunctionBuilder::emit_u32_v_u32((*this).builder, element_segment);
    }

    #[inline]
    pub unsafe fn array_set(this: *mut Self, data: *mut DataRange) {
        let builder = WasmFunctionBuilder::builder((*this).builder);
        let mut array_indices = ZoneVector::<ModuleTypeIndex>::new(WasmModuleBuilder::zone(builder));
        for i in rt::values(
            vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::begin((*this).arrays).__i,
            vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::end((*this).arrays).__i,
        ) {
            if (*WasmModuleBuilder::get_array_type_module_type_index(builder, i)).base.mutability() {
                ZoneVector::<ModuleTypeIndex>::push_back_copy(&raw mut array_indices, &raw const i);
            }
        }
        if ZoneVector::<ModuleTypeIndex>::empty(&raw const array_indices) {
            return;
        }
        let index: i32 = rt::rem(
            DataRange::get_u8(data) as i32,
            ZoneVector::<ModuleTypeIndex>::size(&raw const array_indices) as i32,
        );
        Self::generate_ref_heap_type(
            this,
            HeapType::index(
                *ZoneVector::<ModuleTypeIndex>::index_mut(&raw mut array_indices, index as usize),
                SharedFlag::new(false),
                RefTypeKind::Array,
                Exactness::AnySubtype,
            ),
            data,
            Nullability::Nullable,
        );
        Self::generate_value_type(this, WASM_I32.to_value_type(), data);
        Self::generate_value_type(
            this,
            (*WasmModuleBuilder::get_array_type_module_type_index(
                builder,
                *ZoneVector::<ModuleTypeIndex>::index_mut(&raw mut array_indices, index as usize),
            ))
            .element_type()
            .unpacked(),
            data,
        );
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_ARRAY_SET);
        WasmFunctionBuilder::emit_u32_v(
            (*this).builder,
            *ZoneVector::<ModuleTypeIndex>::index_mut(&raw mut array_indices, index as usize),
        );
    }

    #[inline]
    pub unsafe fn array_atomic_set(this: *mut Self, data: *mut DataRange) {
        if !V8_FLAGS.wasm_shared.to_bool() {
            return;
        }
        let builder = WasmFunctionBuilder::builder((*this).builder);
        let mut array_indices = ZoneVector::<ModuleTypeIndex>::new(WasmModuleBuilder::zone(builder));
        for i in rt::values(
            vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::begin((*this).arrays).__i,
            vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::end((*this).arrays).__i,
        ) {
            let type_ = WasmModuleBuilder::get_array_type_module_type_index(builder, i);
            let element_type = (*type_).element_type();
            if (*type_).base.mutability() {
                match element_type.base.kind() {
                    ValueKind::I8 | ValueKind::I16 | ValueKind::I32 | ValueKind::I64 => {
                        ZoneVector::<ModuleTypeIndex>::push_back_copy(&raw mut array_indices, &raw const i);
                    }
                    ValueKind::Ref | ValueKind::RefNull => {
                        if Self::top_type(this, element_type.heap_type()).eq(WASM_ANY_REF.to_heap_type()) {
                            ZoneVector::<ModuleTypeIndex>::push_back_copy(&raw mut array_indices, &raw const i);
                        }
                    }
                    _ => {}
                }
            }
        }
        if ZoneVector::<ModuleTypeIndex>::empty(&raw const array_indices) {
            return;
        }
        let index: i32 = rt::rem(
            DataRange::get_u8(data) as i32,
            ZoneVector::<ModuleTypeIndex>::size(&raw const array_indices) as i32,
        );
        Self::generate_ref_heap_type(
            this,
            HeapType::index(
                *ZoneVector::<ModuleTypeIndex>::index_mut(&raw mut array_indices, index as usize),
                SharedFlag::new(false),
                RefTypeKind::Array,
                Exactness::AnySubtype,
            ),
            data,
            Nullability::Nullable,
        );
        Self::generate_value_type(this, WASM_I32.to_value_type(), data);
        Self::generate_value_type(
            this,
            (*WasmModuleBuilder::get_array_type_module_type_index(
                builder,
                *ZoneVector::<ModuleTypeIndex>::index_mut(&raw mut array_indices, index as usize),
            ))
            .element_type()
            .unpacked(),
            data,
        );
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_ARRAY_ATOMIC_SET);
        WasmFunctionBuilder::emit_byte(
            (*this).builder,
            if DataRange::get_bool(data) { MemoryOrdering::AtomicSeqCst } else { MemoryOrdering::AtomicAcqRel } as u8,
        );
        WasmFunctionBuilder::emit_u32_v(
            (*this).builder,
            *ZoneVector::<ModuleTypeIndex>::index_mut(&raw mut array_indices, index as usize),
        );
    }

    #[inline]
    pub unsafe fn find_suitable_struct_and_field(
        this: *mut Self,
        value_type: ValueType,
        require_mutable: bool,
        data: *mut DataRange,
    ) -> optional_2<pair<ModuleTypeIndex, u32>, OptionalMoveBaseModuleTypeIndex> {
        let builder = WasmFunctionBuilder::builder((*this).builder);
        let mut matching_fields = ZoneVector::<pair<ModuleTypeIndex, u32>>::new(WasmModuleBuilder::zone(builder));
        for mut i in rt::values(
            vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::begin((*this).structs).__i,
            vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::end((*this).structs).__i,
        ) {
            let struct_type = WasmModuleBuilder::get_struct_type_module_type_index(builder, i);
            let field_count = StructTypeBase::field_count(struct_type as *const StructTypeBase) as i32;
            let mut index: i32 = 0;
            while index < field_count {
                'next: {
                    // TODO(14034): This should be a subtype check!
                    if !StructType::field(struct_type, index as u32).eq(value_type) {
                        break 'next;
                    }
                    if require_mutable
                        && !StructTypeBase::mutability(struct_type as *const StructTypeBase, index as u32)
                    {
                        break 'next;
                    }
                    ZoneVector::<pair<ModuleTypeIndex, u32>>::emplace_back_module_type_index(
                        &raw mut matching_fields,
                        &raw mut i,
                        &raw mut index,
                    );
                }
                index = index.wrapping_add(1);
            }
        }
        if ZoneVector::<pair<ModuleTypeIndex, u32>>::empty(&raw const matching_fields) {
            return optional_2::<pair<ModuleTypeIndex, u32>, OptionalMoveBaseModuleTypeIndex>::from_nullopt_t(NULLOPT);
        }
        let mut index: i32 = rt::rem(
            DataRange::get_u8(data) as i32,
            ZoneVector::<pair<ModuleTypeIndex, u32>>::size(&raw const matching_fields) as i32,
        );
        optional_2::<pair<ModuleTypeIndex, u32>, OptionalMoveBaseModuleTypeIndex>::from_v_ref(*ZoneVector::<
            pair<ModuleTypeIndex, u32>,
        >::index_mut(
            &raw mut matching_fields,
            index as usize,
        ))
    }

    #[inline]
    pub unsafe fn struct_get_helper(this: *mut Self, value_type: ValueType, data: *mut DataRange) -> bool {
        let builder = WasmFunctionBuilder::builder((*this).builder);
        let mut field = Self::find_suitable_struct_and_field(this, value_type, false, data);
        if !field.to_bool_2() {
            return false;
        }
        let parts = optional_2::<pair<ModuleTypeIndex, u32>, OptionalMoveBaseModuleTypeIndex>::deref_mut(&raw mut field)
            as *const pair<ModuleTypeIndex, u32>;
        let struct_index = &raw const (*parts).first;
        let field_index = &raw const (*parts).second;
        Self::generate_ref_heap_type(
            this,
            HeapType::index(*struct_index, SharedFlag::new(false), RefTypeKind::Struct, Exactness::AnySubtype),
            data,
            Nullability::Nullable,
        );
        if StructType::field(WasmModuleBuilder::get_struct_type_module_type_index(builder, *struct_index), *field_index)
            .base
            .is_packed()
        {
            WasmFunctionBuilder::emit_with_prefix(
                (*this).builder,
                if DataRange::get_bool(data) { EXPR_STRUCT_GET_S } else { EXPR_STRUCT_GET_U },
            );
        } else {
            WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_STRUCT_GET);
        }
        WasmFunctionBuilder::emit_u32_v((*this).builder, *struct_index);
        WasmFunctionBuilder::emit_u32_v_u32((*this).builder, *field_index);
        true
    }

    #[inline]
    pub unsafe fn struct_get_f32(this: *mut Self, data: *mut DataRange) {
        let got_struct_value = Self::struct_get_helper(this, ValueType::primitive_value_kind(ValueKind::F32), data);
        if !got_struct_value {
            Self::generate::<{ ValueKind::F32 as u8 }>(this, data);
        }
    }

    #[inline]
    pub unsafe fn struct_get_f64(this: *mut Self, data: *mut DataRange) {
        let got_struct_value = Self::struct_get_helper(this, ValueType::primitive_value_kind(ValueKind::F64), data);
        if !got_struct_value {
            Self::generate::<{ ValueKind::F64 as u8 }>(this, data);
        }
    }

    #[inline]
    pub unsafe fn struct_get_i32(this: *mut Self, data: *mut DataRange) {
        let got_struct_value = Self::struct_get_helper(this, ValueType::primitive_value_kind(ValueKind::I32), data);
        if !got_struct_value {
            Self::generate::<{ ValueKind::I32 as u8 }>(this, data);
        }
    }

    #[inline]
    pub unsafe fn struct_get_i64(this: *mut Self, data: *mut DataRange) {
        let got_struct_value = Self::struct_get_helper(this, ValueType::primitive_value_kind(ValueKind::I64), data);
        if !got_struct_value {
            Self::generate::<{ ValueKind::I64 as u8 }>(this, data);
        }
    }

    #[inline]
    pub unsafe fn struct_get_ref(
        this: *mut Self,
        type_: HeapType,
        data: *mut DataRange,
        nullable: Nullability,
    ) -> bool {
        let needed_type = ValueType::ref_maybe_null(type_, nullable);
        Self::struct_get_helper(this, needed_type, data)
    }

    pub unsafe fn struct_get_ref_plain(p0: *mut Self, p1: u32, p2: *mut DataRange, p3: u8) -> bool {
        Self::struct_get_ref(p0, rt::same_bytes(p1), p2, Nullability::from_raw(p3))
    }

    #[inline]
    pub unsafe fn struct_atomic_get_helper(this: *mut Self, value_type: ValueType, data: *mut DataRange) -> bool {
        if !V8_FLAGS.wasm_shared.to_bool() {
            return false;
        }
        let builder = WasmFunctionBuilder::builder((*this).builder);
        let mut field = Self::find_suitable_struct_and_field(this, value_type, false, data);
        if !field.to_bool_2() {
            return false;
        }
        let parts = optional_2::<pair<ModuleTypeIndex, u32>, OptionalMoveBaseModuleTypeIndex>::deref_mut(&raw mut field)
            as *const pair<ModuleTypeIndex, u32>;
        let struct_index = &raw const (*parts).first;
        let field_index = &raw const (*parts).second;
        Self::generate_ref_heap_type(
            this,
            HeapType::index(*struct_index, SharedFlag::new(false), RefTypeKind::Struct, Exactness::AnySubtype),
            data,
            Nullability::Nullable,
        );
        if StructType::field(WasmModuleBuilder::get_struct_type_module_type_index(builder, *struct_index), *field_index)
            .base
            .is_packed()
        {
            WasmFunctionBuilder::emit_with_prefix(
                (*this).builder,
                if DataRange::get_bool(data) { EXPR_STRUCT_ATOMIC_GET_S } else { EXPR_STRUCT_ATOMIC_GET_U },
            );
        } else {
            WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_STRUCT_ATOMIC_GET);
        }
        WasmFunctionBuilder::emit_byte(
            (*this).builder,
            if DataRange::get_bool(data) { MemoryOrdering::AtomicSeqCst } else { MemoryOrdering::AtomicAcqRel } as u8,
        );
        WasmFunctionBuilder::emit_u32_v((*this).builder, *struct_index);
        WasmFunctionBuilder::emit_u32_v_u32((*this).builder, *field_index);
        true
    }

    #[inline]
    pub unsafe fn struct_atomic_get_i32(this: *mut Self, data: *mut DataRange) {
        let got_struct_value =
            Self::struct_atomic_get_helper(this, ValueType::primitive_value_kind(ValueKind::I32), data);
        if !got_struct_value {
            Self::generate::<{ ValueKind::I32 as u8 }>(this, data);
        }
    }

    #[inline]
    pub unsafe fn struct_atomic_get_i64(this: *mut Self, data: *mut DataRange) {
        let got_struct_value =
            Self::struct_atomic_get_helper(this, ValueType::primitive_value_kind(ValueKind::I64), data);
        if !got_struct_value {
            Self::generate::<{ ValueKind::I64 as u8 }>(this, data);
        }
    }

    #[inline]
    pub unsafe fn struct_atomic_get_ref(
        this: *mut Self,
        type_: HeapType,
        data: *mut DataRange,
        nullable: Nullability,
    ) -> bool {
        if !Self::top_type(this, type_).eq(WASM_ANY_REF.to_heap_type()) {
            // struct.atomic.get is only valid on subtypes of anyref.
            return false;
        }
        let needed_type = ValueType::ref_maybe_null(type_, nullable);
        Self::struct_atomic_get_helper(this, needed_type, data)
    }

    pub unsafe fn struct_atomic_get_ref_plain(p0: *mut Self, p1: u32, p2: *mut DataRange, p3: u8) -> bool {
        Self::struct_atomic_get_ref(p0, rt::same_bytes(p1), p2, Nullability::from_raw(p3))
    }

    #[inline]
    pub unsafe fn struct_atomic_rmw_helper(
        this: *mut Self,
        opcode: WasmOpcode,
        value_type: ValueType,
        data: *mut DataRange,
    ) -> bool {
        if !V8_FLAGS.wasm_shared.to_bool() {
            return false;
        }
        let mut field = Self::find_suitable_struct_and_field(this, value_type, true, data);
        if !field.to_bool_2() {
            return false;
        }
        let parts = optional_2::<pair<ModuleTypeIndex, u32>, OptionalMoveBaseModuleTypeIndex>::deref_mut(&raw mut field)
            as *const pair<ModuleTypeIndex, u32>;
        let struct_index = &raw const (*parts).first;
        let field_index = &raw const (*parts).second;
        Self::generate_ref_heap_type(
            this,
            HeapType::index(*struct_index, SharedFlag::new(false), RefTypeKind::Struct, Exactness::AnySubtype),
            data,
            Nullability::Nullable,
        );
        Self::generate_value_type(this, value_type, data);
        if opcode == EXPR_STRUCT_ATOMIC_COMPARE_EXCHANGE {
            Self::generate_value_type(this, value_type, data);
        }
        WasmFunctionBuilder::emit_with_prefix((*this).builder, opcode);
        WasmFunctionBuilder::emit_byte(
            (*this).builder,
            if DataRange::get_bool(data) { MemoryOrdering::AtomicSeqCst } else { MemoryOrdering::AtomicAcqRel } as u8,
        );
        WasmFunctionBuilder::emit_u32_v((*this).builder, *struct_index);
        WasmFunctionBuilder::emit_u32_v_u32((*this).builder, *field_index);
        true
    }

    #[inline]
    pub unsafe fn struct_atomic_rmw_op_expr_struct_atomic_add_i32(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::struct_atomic_rmw_helper(
            this,
            EXPR_STRUCT_ATOMIC_ADD,
            ValueType::primitive_value_kind(ValueKind::I32),
            data,
        );
        if !got_value {
            Self::generate::<{ ValueKind::I32 as u8 }>(this, data);
        }
    }

    #[inline]
    pub unsafe fn struct_atomic_rmw_op_expr_struct_atomic_add_i64(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::struct_atomic_rmw_helper(
            this,
            EXPR_STRUCT_ATOMIC_ADD,
            ValueType::primitive_value_kind(ValueKind::I64),
            data,
        );
        if !got_value {
            Self::generate::<{ ValueKind::I64 as u8 }>(this, data);
        }
    }

    #[inline]
    pub unsafe fn struct_atomic_rmw_op_expr_struct_atomic_and_i32(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::struct_atomic_rmw_helper(
            this,
            EXPR_STRUCT_ATOMIC_AND,
            ValueType::primitive_value_kind(ValueKind::I32),
            data,
        );
        if !got_value {
            Self::generate::<{ ValueKind::I32 as u8 }>(this, data);
        }
    }

    #[inline]
    pub unsafe fn struct_atomic_rmw_op_expr_struct_atomic_and_i64(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::struct_atomic_rmw_helper(
            this,
            EXPR_STRUCT_ATOMIC_AND,
            ValueType::primitive_value_kind(ValueKind::I64),
            data,
        );
        if !got_value {
            Self::generate::<{ ValueKind::I64 as u8 }>(this, data);
        }
    }

    #[inline]
    pub unsafe fn struct_atomic_rmw_op_expr_struct_atomic_compare_exchange_i32(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::struct_atomic_rmw_helper(
            this,
            EXPR_STRUCT_ATOMIC_COMPARE_EXCHANGE,
            ValueType::primitive_value_kind(ValueKind::I32),
            data,
        );
        if !got_value {
            Self::generate::<{ ValueKind::I32 as u8 }>(this, data);
        }
    }

    #[inline]
    pub unsafe fn struct_atomic_rmw_op_expr_struct_atomic_compare_exchange_i64(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::struct_atomic_rmw_helper(
            this,
            EXPR_STRUCT_ATOMIC_COMPARE_EXCHANGE,
            ValueType::primitive_value_kind(ValueKind::I64),
            data,
        );
        if !got_value {
            Self::generate::<{ ValueKind::I64 as u8 }>(this, data);
        }
    }

    #[inline]
    pub unsafe fn struct_atomic_rmw_op_expr_struct_atomic_exchange_i32(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::struct_atomic_rmw_helper(
            this,
            EXPR_STRUCT_ATOMIC_EXCHANGE,
            ValueType::primitive_value_kind(ValueKind::I32),
            data,
        );
        if !got_value {
            Self::generate::<{ ValueKind::I32 as u8 }>(this, data);
        }
    }

    #[inline]
    pub unsafe fn struct_atomic_rmw_op_expr_struct_atomic_exchange_i64(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::struct_atomic_rmw_helper(
            this,
            EXPR_STRUCT_ATOMIC_EXCHANGE,
            ValueType::primitive_value_kind(ValueKind::I64),
            data,
        );
        if !got_value {
            Self::generate::<{ ValueKind::I64 as u8 }>(this, data);
        }
    }

    #[inline]
    pub unsafe fn struct_atomic_rmw_op_expr_struct_atomic_or_i32(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::struct_atomic_rmw_helper(
            this,
            EXPR_STRUCT_ATOMIC_OR,
            ValueType::primitive_value_kind(ValueKind::I32),
            data,
        );
        if !got_value {
            Self::generate::<{ ValueKind::I32 as u8 }>(this, data);
        }
    }

    #[inline]
    pub unsafe fn struct_atomic_rmw_op_expr_struct_atomic_or_i64(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::struct_atomic_rmw_helper(
            this,
            EXPR_STRUCT_ATOMIC_OR,
            ValueType::primitive_value_kind(ValueKind::I64),
            data,
        );
        if !got_value {
            Self::generate::<{ ValueKind::I64 as u8 }>(this, data);
        }
    }

    #[inline]
    pub unsafe fn struct_atomic_rmw_op_expr_struct_atomic_sub_i32(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::struct_atomic_rmw_helper(
            this,
            EXPR_STRUCT_ATOMIC_SUB,
            ValueType::primitive_value_kind(ValueKind::I32),
            data,
        );
        if !got_value {
            Self::generate::<{ ValueKind::I32 as u8 }>(this, data);
        }
    }

    #[inline]
    pub unsafe fn struct_atomic_rmw_op_expr_struct_atomic_sub_i64(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::struct_atomic_rmw_helper(
            this,
            EXPR_STRUCT_ATOMIC_SUB,
            ValueType::primitive_value_kind(ValueKind::I64),
            data,
        );
        if !got_value {
            Self::generate::<{ ValueKind::I64 as u8 }>(this, data);
        }
    }

    #[inline]
    pub unsafe fn struct_atomic_rmw_op_expr_struct_atomic_xor_i32(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::struct_atomic_rmw_helper(
            this,
            EXPR_STRUCT_ATOMIC_XOR,
            ValueType::primitive_value_kind(ValueKind::I32),
            data,
        );
        if !got_value {
            Self::generate::<{ ValueKind::I32 as u8 }>(this, data);
        }
    }

    #[inline]
    pub unsafe fn struct_atomic_rmw_op_expr_struct_atomic_xor_i64(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::struct_atomic_rmw_helper(
            this,
            EXPR_STRUCT_ATOMIC_XOR,
            ValueType::primitive_value_kind(ValueKind::I64),
            data,
        );
        if !got_value {
            Self::generate::<{ ValueKind::I64 as u8 }>(this, data);
        }
    }

    #[inline]
    pub unsafe fn struct_atomic_rmw_xchg_ref(
        this: *mut Self,
        type_: HeapType,
        data: *mut DataRange,
        nullable: Nullability,
    ) -> bool {
        if !Self::top_type(this, type_).eq(WASM_ANY_REF.to_heap_type()) {
            // struct.atomic.rmw.xchg is only valid on subtypes of anyref.
            return false;
        }
        let needed_type = ValueType::ref_maybe_null(type_, nullable);
        Self::struct_atomic_rmw_helper(this, EXPR_STRUCT_ATOMIC_EXCHANGE, needed_type, data)
    }

    pub unsafe fn struct_atomic_rmw_xchg_ref_plain(p0: *mut Self, p1: u32, p2: *mut DataRange, p3: u8) -> bool {
        Self::struct_atomic_rmw_xchg_ref(p0, rt::same_bytes(p1), p2, Nullability::from_raw(p3))
    }

    #[inline]
    pub unsafe fn struct_atomic_rmw_cmpxchg_ref(
        this: *mut Self,
        type_: HeapType,
        data: *mut DataRange,
        nullable: Nullability,
    ) -> bool {
        if !Self::top_type(this, type_).eq(WASM_EQ_REF.to_heap_type()) {
            // struct.atomic.rmw.cmpxchg is only valid on subtypes of eqref.
            return false;
        }
        let needed_type = ValueType::ref_maybe_null(type_, nullable);
        Self::struct_atomic_rmw_helper(this, EXPR_STRUCT_ATOMIC_COMPARE_EXCHANGE, needed_type, data)
    }

    pub unsafe fn struct_atomic_rmw_cmpxchg_ref_plain(p0: *mut Self, p1: u32, p2: *mut DataRange, p3: u8) -> bool {
        Self::struct_atomic_rmw_cmpxchg_ref(p0, rt::same_bytes(p1), p2, Nullability::from_raw(p3))
    }

    #[inline]
    pub unsafe fn ref_cast(this: *mut Self, type_: HeapType, data: *mut DataRange, nullable: Nullability) -> bool {
        let input_type = Self::top_type(this, type_);
        Self::generate_ref_heap_type(this, input_type, data, Nullability::Nullable);
        WasmFunctionBuilder::emit_with_prefix(
            (*this).builder,
            if !matches!(nullable, Nullability::NonNullable) { EXPR_REF_CAST_NULL } else { EXPR_REF_CAST },
        );
        WasmFunctionBuilder::emit_heap_type((*this).builder, type_);
        // It always produces the desired result type.
        true
    }

    pub unsafe fn ref_cast_plain(p0: *mut Self, p1: u32, p2: *mut DataRange, p3: u8) -> bool {
        Self::ref_cast(p0, rt::same_bytes(p1), p2, Nullability::from_raw(p3))
    }

    #[inline]
    pub unsafe fn ref_cast_desc_eq(
        this: *mut Self,
        type_: HeapType,
        data: *mut DataRange,
        nullable: Nullability,
    ) -> bool {
        if !TypeDefinition::has_descriptor(WasmModuleBuilder::get_type_unsafe(
            WasmFunctionBuilder::builder((*this).builder),
            type_.ref_index(),
        )) {
            return false;
        }
        let input_type = Self::top_type(this, type_);
        Self::generate_ref_heap_type(this, input_type, data, Nullability::Nullable);
        let desc_type = HeapType::index(
            (*WasmModuleBuilder::get_type_unsafe(WasmFunctionBuilder::builder((*this).builder), type_.ref_index()))
                .descriptor,
            SharedFlag::new(false),
            RefTypeKind::Struct,
            Exactness::AnySubtype,
        )
        .as_exact(type_.base.exactness());
        Self::generate_ref_heap_type(this, desc_type, data, Nullability::NonNullable);
        WasmFunctionBuilder::emit_with_prefix(
            (*this).builder,
            if !matches!(nullable, Nullability::NonNullable) {
                EXPR_REF_CAST_DESC_EQ_NULL
            } else {
                EXPR_REF_CAST_DESC_EQ
            },
        );
        WasmFunctionBuilder::emit_heap_type((*this).builder, type_);
        true
    }

    pub unsafe fn ref_cast_desc_eq_plain(p0: *mut Self, p1: u32, p2: *mut DataRange, p3: u8) -> bool {
        Self::ref_cast_desc_eq(p0, rt::same_bytes(p1), p2, Nullability::from_raw(p3))
    }

    #[inline]
    pub unsafe fn ref_get_desc(this: *mut Self, type_: HeapType, data: *mut DataRange, nullable: Nullability) -> bool {
        let target_def =
            WasmModuleBuilder::get_type_unsafe(WasmFunctionBuilder::builder((*this).builder), type_.ref_index())
                as *const TypeDefinition;
        if !TypeDefinition::is_descriptor(target_def) {
            return false;
        }
        let source = HeapType::index(
            (*target_def).describes,
            SharedFlag::new(false),
            RefTypeKind::Struct,
            Exactness::AnySubtype,
        )
        .as_exact(type_.base.exactness());
        Self::generate_ref_heap_type(this, source, data, Nullability::Nullable);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_REF_GET_DESC);
        WasmFunctionBuilder::emit_u32_v((*this).builder, source.ref_index());
        true
    }

    pub unsafe fn ref_get_desc_plain(p0: *mut Self, p1: u32, p2: *mut DataRange, p3: u8) -> bool {
        Self::ref_get_desc(p0, rt::same_bytes(p1), p2, Nullability::from_raw(p3))
    }

    #[inline]
    pub unsafe fn top_type(this: *mut Self, type_: HeapType) -> HeapType {
        to_top_type(ValueType::ref_null(type_)).heap_type()
    }

    #[inline]
    pub unsafe fn choose_sub_type(this: *mut Self, type_: HeapType, data: *mut DataRange) -> HeapType {
        if type_.base.has_index() {
            // Collect all (direct) sub types.
            // TODO(14034): Also collect indirect sub types.
            rt::scoped!(vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>, subtypes = vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::new());
            let type_count = WasmModuleBuilder::num_types(WasmFunctionBuilder::builder((*this).builder)) as u32;
            for i in 0..type_count {
                if WasmModuleBuilder::get_super_type(WasmFunctionBuilder::builder((*this).builder), i)
                    .eq(type_.ref_index())
                {
                    vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::push_back_move(
                        &raw mut subtypes,
                        ModuleTypeIndex { base: TypeIndex { index: i } },
                    );
                }
            }
            if vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::empty(&raw const subtypes) {
                // No downcast possible.
                return type_;
            }
            return HeapType::index(
                *vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::index_mut(
                    &raw mut subtypes,
                    rt::rem(
                        DataRange::get_u8(data) as usize,
                        vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size(&raw const subtypes),
                    ),
                ),
                SharedFlag::new(false),
                type_.base.ref_type_kind(),
                Exactness::AnySubtype,
            );
        }
        match type_.base.generic_kind() {
            generic_kind::ANY => {
                let mut choice: usize = rt::rem(
                    DataRange::get_u8(data) as usize,
                    vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).arrays)
                        .wrapping_add(vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).structs))
                        .wrapping_add(rt::len(GENERIC_TYPES.p())),
                );
                if choice < vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).arrays) {
                    return HeapType::index(
                        *vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::index((*this).arrays, choice),
                        SharedFlag::new(false),
                        RefTypeKind::Array,
                        Exactness::AnySubtype,
                    );
                }
                choice =
                    choice.wrapping_sub(vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).arrays));
                if choice < vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).structs) {
                    return HeapType::index(
                        *vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::index((*this).structs, choice),
                        SharedFlag::new(false),
                        RefTypeKind::Struct,
                        Exactness::AnySubtype,
                    );
                }
                choice =
                    choice.wrapping_sub(vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).structs));
                return HeapType::generic(
                    *(GENERIC_TYPES.p() as *const GenericKind).add(choice),
                    SharedFlag::new(false),
                );
            }
            generic_kind::EQ => {
                let mut choice: usize = rt::rem(
                    DataRange::get_u8(data) as usize,
                    vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).arrays)
                        .wrapping_add(vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).structs))
                        .wrapping_add(rt::len(CHOOSE_SUB_TYPE_GENERIC_TYPES.p())),
                );
                if choice < vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).arrays) {
                    return HeapType::index(
                        *vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::index((*this).arrays, choice),
                        SharedFlag::new(false),
                        RefTypeKind::Array,
                        Exactness::AnySubtype,
                    );
                }
                choice =
                    choice.wrapping_sub(vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).arrays));
                if choice < vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).structs) {
                    return HeapType::index(
                        *vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::index((*this).structs, choice),
                        SharedFlag::new(false),
                        RefTypeKind::Struct,
                        Exactness::AnySubtype,
                    );
                }
                choice =
                    choice.wrapping_sub(vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).structs));
                return HeapType::generic(
                    *(CHOOSE_SUB_TYPE_GENERIC_TYPES.p() as *const GenericKind).add(choice),
                    SharedFlag::new(false),
                );
            }
            generic_kind::STRUCT => {
                let type_count = vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).structs);
                let mut choice: usize = rt::rem(
                    DataRange::get_u8(data) as usize,
                    type_count.wrapping_add(rt::len(BODY_GEN_CHOOSE_SUB_TYPE_GENERIC_TYPES.p())),
                );
                return if choice >= type_count {
                    HeapType::generic(
                        *(BODY_GEN_CHOOSE_SUB_TYPE_GENERIC_TYPES.p() as *const GenericKind)
                            .add(choice.wrapping_sub(type_count)),
                        SharedFlag::new(false),
                    )
                } else {
                    HeapType::index(
                        *vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::index((*this).structs, choice),
                        SharedFlag::new(false),
                        RefTypeKind::Struct,
                        Exactness::AnySubtype,
                    )
                };
            }
            generic_kind::ARRAY => {
                let type_count = vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).arrays);
                let mut choice: usize = rt::rem(
                    DataRange::get_u8(data) as usize,
                    type_count.wrapping_add(rt::len(BODY_GEN_CHOOSE_SUB_TYPE_GENERIC_TYPES_2.p())),
                );
                return if choice >= type_count {
                    HeapType::generic(
                        *(BODY_GEN_CHOOSE_SUB_TYPE_GENERIC_TYPES_2.p() as *const GenericKind)
                            .add(choice.wrapping_sub(type_count)),
                        SharedFlag::new(false),
                    )
                } else {
                    HeapType::index(
                        *vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::index((*this).arrays, choice),
                        SharedFlag::new(false),
                        RefTypeKind::Array,
                        Exactness::AnySubtype,
                    )
                };
            }
            generic_kind::FUNC => {
                let type_count = vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).functions);
                let mut choice: usize = rt::rem(
                    DataRange::get_u8(data) as usize,
                    type_count.wrapping_add(rt::len(BODY_GEN_CHOOSE_SUB_TYPE_GENERIC_TYPES_3.p())),
                );
                return if choice >= type_count {
                    HeapType::generic(
                        *(BODY_GEN_CHOOSE_SUB_TYPE_GENERIC_TYPES_3.p() as *const GenericKind)
                            .add(choice.wrapping_sub(type_count)),
                        SharedFlag::new(false),
                    )
                } else {
                    HeapType::index(
                        *vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::index((*this).functions, choice),
                        SharedFlag::new(false),
                        RefTypeKind::Function,
                        Exactness::AnySubtype,
                    )
                };
            }
            generic_kind::EXTERN => {
                // About 10% of chosen subtypes will be NO_EXTERN.
                return HeapType::generic(
                    if DataRange::get_u8(data) > 25 { generic_kind::EXTERN } else { generic_kind::NO_EXTERN },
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
    pub unsafe fn br_on_cast(this: *mut Self, type_: HeapType, data: *mut DataRange, nullable: Nullability) -> bool {
        let target_block =
            rt::rem(DataRange::get_u8(data) as usize, VectorValueType::size(&raw const (*this).blocks)) as u32;
        let block_index =
            (VectorValueType::size(&raw const (*this).blocks) as u32).wrapping_sub(1).wrapping_sub(target_block);
        let break_types = vector_of::<vector<ValueType, allocator<ValueType>>, ValueType>(VectorValueType::index_mut(
            &raw mut (*this).blocks,
            target_block as usize,
        ));
        if break_types.empty() {
            return false;
        }
        let break_type = *break_types.back();
        if !break_type.base.is_ref() {
            return false;
        }
        Self::generate_value_type_vector(
            this,
            break_types.sub_vector(0, break_types.size().wrapping_sub(1)).to_value_type_vector(),
            data,
        );
        let config = DataRange::get_u8(data);
        let br_on_success = (config & 1) != 0;
        let use_descriptor = (config & 2) != 0;
        let source_is_nullable = (config & 4) != 0;
        let mut target_is_nullable = (config & 8) != 0;
        rt::object!(SmallVector<ValueType, 32>, fallthrough_types = <SmallVector<ValueType, 32>>::construct_with_init_span::<{ INLINE_SIZE_32 }>(span::<ValueType, *const ValueType>::from_r(break_types), rt::zeroed!(allocator<ValueType>)));
        let mut opcode: WasmOpcode;
        let source_type: HeapType;
        let target_type: HeapType;
        if br_on_success {
            opcode = EXPR_BR_ON_CAST;
            source_type = Self::top_type(this, break_type.heap_type());
            target_type = break_type.heap_type();
            target_is_nullable = source_is_nullable && break_type.base.is_nullable() && target_is_nullable;
            // Fallthrough: The type has been up-cast to the source type of the
            // br_on_cast instruction! (If the type on the stack was more specific,
            // this loses type information.)
            *<SmallVector<ValueType, 32>>::back_mut(fallthrough_types) = ValueType::ref_maybe_null(
                source_type,
                if source_is_nullable { Nullability::Nullable } else { Nullability::NonNullable },
            );
        } else {
            opcode = EXPR_BR_ON_CAST_FAIL;
            source_type = break_type.heap_type();
            target_is_nullable = source_is_nullable && (!break_type.base.is_nullable() || target_is_nullable);
            target_type = Self::choose_sub_type(this, source_type, data);
            // Fallthrough: The type has been cast to the target type.
            *<SmallVector<ValueType, 32>>::back_mut(fallthrough_types) = ValueType::ref_maybe_null(
                target_type,
                if target_is_nullable { Nullability::Nullable } else { Nullability::NonNullable },
            );
        }
        Self::generate_ref_heap_type(
            this,
            source_type,
            data,
            if source_is_nullable { Nullability::Nullable } else { Nullability::NonNullable },
        );
        if use_descriptor && target_type.base.has_index() {
            let target_type_def = WasmModuleBuilder::get_type_unsafe(
                WasmFunctionBuilder::builder((*this).builder),
                target_type.ref_index(),
            ) as *const TypeDefinition;
            if TypeDefinition::has_descriptor(target_type_def) {
                let desc_type = HeapType::index(
                    (*target_type_def).descriptor,
                    SharedFlag::new(false),
                    RefTypeKind::Struct,
                    Exactness::AnySubtype,
                )
                .as_exact(target_type.base.exactness());
                Self::generate_ref_heap_type(this, desc_type, data, Nullability::NonNullable);
                if opcode == EXPR_BR_ON_CAST {
                    opcode = EXPR_BR_ON_CAST_DESC_EQ;
                }
                if opcode == EXPR_BR_ON_CAST_FAIL {
                    opcode = EXPR_BR_ON_CAST_DESC_EQ_FAIL;
                }
            }
        }
        WasmFunctionBuilder::emit_with_prefix((*this).builder, opcode);
        WasmFunctionBuilder::emit_u32_v_u32(
            (*this).builder,
            (source_is_nullable as u32).wrapping_add((target_is_nullable as u32) << 1),
        );
        WasmFunctionBuilder::emit_u32_v_u32((*this).builder, block_index);
        WasmFunctionBuilder::emit_heap_type((*this).builder, source_type);
        WasmFunctionBuilder::emit_heap_type((*this).builder, target_type);
        Self::consume_and_generate(
            this,
            vector_of::<SmallVector<ValueType, 32>, ValueType>(fallthrough_types).to_value_type_vector(),
            ConstVector::<ValueType>::new(),
            data,
        );
        // Generate the actually desired ref type.
        Self::generate_ref_heap_type(this, type_, data, nullable);
        true
    }

    pub unsafe fn br_on_cast_plain(p0: *mut Self, p1: u32, p2: *mut DataRange, p3: u8) -> bool {
        Self::br_on_cast(p0, rt::same_bytes(p1), p2, Nullability::from_raw(p3))
    }

    #[inline]
    pub unsafe fn any_convert_extern(
        this: *mut Self,
        type_: HeapType,
        data: *mut DataRange,
        nullable: Nullability,
    ) -> bool {
        if !type_.eq(WASM_ANY_REF.to_heap_type()) {
            return false;
        }
        Self::generate_ref_heap_type(this, WASM_EXTERN_REF.to_heap_type(), data, Nullability::Nullable);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_ANY_CONVERT_EXTERN);
        if matches!(nullable, Nullability::NonNullable) {
            WasmFunctionBuilder::emit((*this).builder, EXPR_REF_AS_NON_NULL);
        }
        true
    }

    pub unsafe fn any_convert_extern_plain(p0: *mut Self, p1: u32, p2: *mut DataRange, p3: u8) -> bool {
        Self::any_convert_extern(p0, rt::same_bytes(p1), p2, Nullability::from_raw(p3))
    }

    #[inline]
    pub unsafe fn ref_as_non_null(
        this: *mut Self,
        type_: HeapType,
        data: *mut DataRange,
        nullable: Nullability,
    ) -> bool {
        Self::generate_ref_heap_type(this, type_, data, Nullability::Nullable);
        WasmFunctionBuilder::emit((*this).builder, EXPR_REF_AS_NON_NULL);
        true
    }

    pub unsafe fn ref_as_non_null_plain(p0: *mut Self, p1: u32, p2: *mut DataRange, p3: u8) -> bool {
        Self::ref_as_non_null(p0, rt::same_bytes(p1), p2, Nullability::from_raw(p3))
    }

    #[inline]
    pub unsafe fn struct_set(this: *mut Self, data: *mut DataRange) {
        let builder = WasmFunctionBuilder::builder((*this).builder);
        let struct_index = *vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::index(
            (*this).structs,
            rt::rem(
                DataRange::get_u8(data) as usize,
                vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).structs),
            ),
        );
        let struct_type = WasmModuleBuilder::get_struct_type_module_type_index(builder, struct_index);
        let mut field_indices = ZoneVector::<u32>::new(WasmModuleBuilder::zone(builder));
        let mut i: u32 = 0;
        while i < StructTypeBase::field_count(struct_type as *const StructTypeBase) {
            if StructTypeBase::mutability(struct_type as *const StructTypeBase, i) {
                ZoneVector::<u32>::push_back_copy(&raw mut field_indices, &raw const i);
            }
            i = i.wrapping_add(1);
        }
        if ZoneVector::<u32>::empty(&raw const field_indices) {
            return;
        }
        let field_index = *ZoneVector::<u32>::index_mut(
            &raw mut field_indices,
            rt::rem(DataRange::get_u8(data) as usize, ZoneVector::<u32>::size(&raw const field_indices)),
        ) as i32;
        Self::generate_ref_heap_type(
            this,
            HeapType::index(struct_index, SharedFlag::new(false), RefTypeKind::Struct, Exactness::AnySubtype),
            data,
            Nullability::Nullable,
        );
        Self::generate_value_type(this, StructType::field(struct_type, field_index as u32).unpacked(), data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_STRUCT_SET);
        WasmFunctionBuilder::emit_u32_v((*this).builder, struct_index);
        WasmFunctionBuilder::emit_u32_v_u32((*this).builder, field_index as u32);
    }

    #[inline]
    pub unsafe fn struct_atomic_set(this: *mut Self, data: *mut DataRange) {
        if !V8_FLAGS.wasm_shared.to_bool() {
            return;
        }
        let builder = WasmFunctionBuilder::builder((*this).builder);
        let struct_index = *vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::index(
            (*this).structs,
            rt::rem(
                DataRange::get_u8(data) as usize,
                vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).structs),
            ),
        );
        let struct_type = WasmModuleBuilder::get_struct_type_module_type_index(builder, struct_index);
        let mut field_indices = ZoneVector::<u32>::new(WasmModuleBuilder::zone(builder));
        let mut i: u32 = 0;
        while i < StructTypeBase::field_count(struct_type as *const StructTypeBase) {
            if StructTypeBase::mutability(struct_type as *const StructTypeBase, i) {
                let field_type = StructType::field(struct_type, i);
                match field_type.base.kind() {
                    ValueKind::I8 | ValueKind::I16 | ValueKind::I32 | ValueKind::I64 => {
                        ZoneVector::<u32>::push_back_copy(&raw mut field_indices, &raw const i);
                    }
                    ValueKind::Ref | ValueKind::RefNull => {
                        if Self::top_type(this, field_type.heap_type()).eq(WASM_ANY_REF.to_heap_type()) {
                            ZoneVector::<u32>::push_back_copy(&raw mut field_indices, &raw const i);
                        }
                    }
                    _ => {}
                }
            }
            i = i.wrapping_add(1);
        }
        if ZoneVector::<u32>::empty(&raw const field_indices) {
            return;
        }
        let field_index = *ZoneVector::<u32>::index_mut(
            &raw mut field_indices,
            rt::rem(DataRange::get_u8(data) as usize, ZoneVector::<u32>::size(&raw const field_indices)),
        ) as i32;
        Self::generate_ref_heap_type(
            this,
            HeapType::index(struct_index, SharedFlag::new(false), RefTypeKind::Struct, Exactness::AnySubtype),
            data,
            Nullability::Nullable,
        );
        Self::generate_value_type(this, StructType::field(struct_type, field_index as u32).unpacked(), data);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_STRUCT_ATOMIC_SET);
        WasmFunctionBuilder::emit_byte(
            (*this).builder,
            if DataRange::get_bool(data) { MemoryOrdering::AtomicSeqCst } else { MemoryOrdering::AtomicAcqRel } as u8,
        );
        WasmFunctionBuilder::emit_u32_v((*this).builder, struct_index);
        WasmFunctionBuilder::emit_u32_v_u32((*this).builder, field_index as u32);
    }

    #[inline]
    pub unsafe fn ref_is_null(this: *mut Self, data: *mut DataRange) {
        Self::generate_ref_heap_type(this, WASM_ANY_REF.to_heap_type(), data, Nullability::Nullable);
        WasmFunctionBuilder::emit((*this).builder, EXPR_REF_IS_NULL);
    }

    #[inline]
    pub unsafe fn ref_test_expr_ref_test(this: *mut Self, data: *mut DataRange) {
        Self::generate_ref_heap_type(this, WASM_ANY_REF.to_heap_type(), data, Nullability::Nullable);
        let num_types = vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).structs)
            .wrapping_add(vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).arrays));
        let num_all_types = num_types.wrapping_add(rt::len(REF_TEST_GENERIC_TYPES.p()));
        let mut type_choice: usize = rt::rem(DataRange::get_u8(data) as usize, num_all_types);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_REF_TEST);
        if type_choice < vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).structs) {
            WasmFunctionBuilder::emit_u32_v(
                (*this).builder,
                *vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::index((*this).structs, type_choice),
            );
            return;
        }
        type_choice =
            type_choice.wrapping_sub(vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).structs));
        if type_choice < vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).arrays) {
            WasmFunctionBuilder::emit_u32_v(
                (*this).builder,
                *vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::index((*this).arrays, type_choice),
            );
            return;
        }
        type_choice =
            type_choice.wrapping_sub(vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).arrays));
        WasmFunctionBuilder::emit_u32_v_u32(
            (*this).builder,
            *(REF_TEST_GENERIC_TYPES.p() as *const i32).add(type_choice) as u32,
        );
    }

    #[inline]
    pub unsafe fn ref_test_expr_ref_test_null(this: *mut Self, data: *mut DataRange) {
        Self::generate_ref_heap_type(this, WASM_ANY_REF.to_heap_type(), data, Nullability::Nullable);
        let num_types = vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).structs)
            .wrapping_add(vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).arrays));
        let num_all_types = num_types.wrapping_add(rt::len(REF_TEST_GENERIC_TYPES.p()));
        let mut type_choice: usize = rt::rem(DataRange::get_u8(data) as usize, num_all_types);
        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_REF_TEST_NULL);
        if type_choice < vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).structs) {
            WasmFunctionBuilder::emit_u32_v(
                (*this).builder,
                *vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::index((*this).structs, type_choice),
            );
            return;
        }
        type_choice =
            type_choice.wrapping_sub(vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).structs));
        if type_choice < vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).arrays) {
            WasmFunctionBuilder::emit_u32_v(
                (*this).builder,
                *vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::index((*this).arrays, type_choice),
            );
            return;
        }
        type_choice =
            type_choice.wrapping_sub(vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).arrays));
        WasmFunctionBuilder::emit_u32_v_u32(
            (*this).builder,
            *(REF_TEST_GENERIC_TYPES.p() as *const i32).add(type_choice) as u32,
        );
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
    pub unsafe fn ref_eq(this: *mut Self, data: *mut DataRange) {
        Self::generate_ref_heap_type(this, WASM_EQ_REF.to_heap_type(), data, Nullability::Nullable);
        Self::generate_ref_heap_type(this, WASM_EQ_REF.to_heap_type(), data, Nullability::Nullable);
        WasmFunctionBuilder::emit((*this).builder, EXPR_REF_EQ);
    }

    #[inline]
    pub unsafe fn call_string_import(this: *mut Self, index: u32) {
        WasmFunctionBuilder::emit_with_u32_v_u32((*this).builder, EXPR_CALL_FUNCTION, index);
    }

    #[inline]
    pub unsafe fn string_cast(this: *mut Self, data: *mut DataRange) {
        Self::generate_ref_heap_type(this, WASM_EXTERN_REF.to_heap_type(), data, Nullability::Nullable);
        Self::call_string_import(this, (*(*this).string_imports).cast);
    }

    #[inline]
    pub unsafe fn string_test(this: *mut Self, data: *mut DataRange) {
        Self::generate_ref_heap_type(this, WASM_EXTERN_REF.to_heap_type(), data, Nullability::Nullable);
        Self::call_string_import(this, (*(*this).string_imports).test);
    }

    #[inline]
    pub unsafe fn string_fromcharcode(this: *mut Self, data: *mut DataRange) {
        Self::generate_value_type(this, WASM_I32.to_value_type(), data);
        Self::call_string_import(this, (*(*this).string_imports).from_char_code);
    }

    #[inline]
    pub unsafe fn string_fromcodepoint(this: *mut Self, data: *mut DataRange) {
        Self::generate_value_type(this, WASM_I32.to_value_type(), data);
        Self::call_string_import(this, (*(*this).string_imports).from_code_point);
    }

    #[inline]
    pub unsafe fn string_charcodeat(this: *mut Self, data: *mut DataRange) {
        Self::generate_ref_heap_type(this, WASM_EXTERN_REF.to_heap_type(), data, Nullability::Nullable);
        Self::generate_value_type(this, WASM_I32.to_value_type(), data);
        Self::call_string_import(this, (*(*this).string_imports).char_code_at);
    }

    #[inline]
    pub unsafe fn string_codepointat(this: *mut Self, data: *mut DataRange) {
        Self::generate_ref_heap_type(this, WASM_EXTERN_REF.to_heap_type(), data, Nullability::Nullable);
        Self::generate_value_type(this, WASM_I32.to_value_type(), data);
        Self::call_string_import(this, (*(*this).string_imports).code_point_at);
    }

    #[inline]
    pub unsafe fn string_length(this: *mut Self, data: *mut DataRange) {
        Self::generate_ref_heap_type(this, WASM_EXTERN_REF.to_heap_type(), data, Nullability::Nullable);
        Self::call_string_import(this, (*(*this).string_imports).length);
    }

    #[inline]
    pub unsafe fn string_concat(this: *mut Self, data: *mut DataRange) {
        Self::generate_ref_heap_type(this, WASM_EXTERN_REF.to_heap_type(), data, Nullability::Nullable);
        Self::generate_ref_heap_type(this, WASM_EXTERN_REF.to_heap_type(), data, Nullability::Nullable);
        Self::call_string_import(this, (*(*this).string_imports).concat);
    }

    #[inline]
    pub unsafe fn string_substring(this: *mut Self, data: *mut DataRange) {
        Self::generate_ref_heap_type(this, WASM_EXTERN_REF.to_heap_type(), data, Nullability::Nullable);
        Self::generate_value_type(this, WASM_I32.to_value_type(), data);
        Self::generate_value_type(this, WASM_I32.to_value_type(), data);
        Self::call_string_import(this, (*(*this).string_imports).substring);
    }

    #[inline]
    pub unsafe fn string_equals(this: *mut Self, data: *mut DataRange) {
        Self::generate_ref_heap_type(this, WASM_EXTERN_REF.to_heap_type(), data, Nullability::Nullable);
        Self::generate_ref_heap_type(this, WASM_EXTERN_REF.to_heap_type(), data, Nullability::Nullable);
        Self::call_string_import(this, (*(*this).string_imports).equals);
    }

    #[inline]
    pub unsafe fn string_compare(this: *mut Self, data: *mut DataRange) {
        Self::generate_ref_heap_type(this, WASM_EXTERN_REF.to_heap_type(), data, Nullability::Nullable);
        Self::generate_ref_heap_type(this, WASM_EXTERN_REF.to_heap_type(), data, Nullability::Nullable);
        Self::call_string_import(this, (*(*this).string_imports).compare);
    }

    #[inline]
    pub unsafe fn string_fromcharcodearray(this: *mut Self, data: *mut DataRange) {
        Self::generate_ref_heap_type(
            this,
            HeapType::index(
                (*(*this).string_imports).array_i16,
                SharedFlag::new(false),
                RefTypeKind::Array,
                Exactness::AnySubtype,
            ),
            data,
            Nullability::Nullable,
        );
        Self::generate_value_type(this, WASM_I32.to_value_type(), data);
        Self::generate_value_type(this, WASM_I32.to_value_type(), data);
        Self::call_string_import(this, (*(*this).string_imports).from_char_code_array);
    }

    #[inline]
    pub unsafe fn string_intocharcodearray(this: *mut Self, data: *mut DataRange) {
        Self::generate_ref_heap_type(this, WASM_EXTERN_REF.to_heap_type(), data, Nullability::Nullable);
        Self::generate_ref_heap_type(
            this,
            HeapType::index(
                (*(*this).string_imports).array_i16,
                SharedFlag::new(false),
                RefTypeKind::Array,
                Exactness::AnySubtype,
            ),
            data,
            Nullability::Nullable,
        );
        Self::generate_value_type(this, WASM_I32.to_value_type(), data);
        Self::call_string_import(this, (*(*this).string_imports).into_char_code_array);
    }

    #[inline]
    pub unsafe fn string_measureutf8(this: *mut Self, data: *mut DataRange) {
        Self::generate_ref_heap_type(this, WASM_EXTERN_REF.to_heap_type(), data, Nullability::Nullable);
        Self::call_string_import(this, (*(*this).string_imports).measure_string_as_utf8);
    }

    #[inline]
    pub unsafe fn string_intoutf8array(this: *mut Self, data: *mut DataRange) {
        Self::generate_ref_heap_type(this, WASM_EXTERN_REF.to_heap_type(), data, Nullability::Nullable);
        Self::generate_ref_heap_type(
            this,
            HeapType::index(
                (*(*this).string_imports).array_i8,
                SharedFlag::new(false),
                RefTypeKind::Array,
                Exactness::AnySubtype,
            ),
            data,
            Nullability::Nullable,
        );
        Self::generate_value_type(this, WASM_I32.to_value_type(), data);
        Self::call_string_import(this, (*(*this).string_imports).encode_string_into_utf8_array);
    }

    #[inline]
    pub unsafe fn string_toutf8array(this: *mut Self, data: *mut DataRange) {
        Self::generate_ref_heap_type(this, WASM_EXTERN_REF.to_heap_type(), data, Nullability::Nullable);
        Self::call_string_import(this, (*(*this).string_imports).encode_string_to_utf8_array);
    }

    #[inline]
    pub unsafe fn string_fromutf8array(this: *mut Self, data: *mut DataRange) {
        Self::generate_ref_heap_type(
            this,
            HeapType::index(
                (*(*this).string_imports).array_i8,
                SharedFlag::new(false),
                RefTypeKind::Array,
                Exactness::AnySubtype,
            ),
            data,
            Nullability::Nullable,
        );
        Self::generate_value_type(this, WASM_I32.to_value_type(), data);
        Self::generate_value_type(this, WASM_I32.to_value_type(), data);
        Self::call_string_import(this, (*(*this).string_imports).decode_string_from_utf8_array);
    }

    #[inline]
    pub unsafe fn generate_one_of_array(
        this: *mut Self,
        alternatives: *const array<rt::MemberFn, 233>,
        data: *mut DataRange,
    ) {
        let which = DataRange::get_u8(data);
        let alternate = *array::<rt::MemberFn, 233>::index(
            alternatives,
            rt::rem(which as usize, array::<rt::MemberFn, 233>::size_2(alternatives)),
        );
        alternate.get::<unsafe fn(*mut Self, *mut DataRange), _>(this)(alternate.adjust(this), data);
    }

    #[inline]
    pub unsafe fn generate_one_of_vector(
        this: *mut Self,
        alternatives: *const ConstVector<rt::MemberFn>,
        data: *mut DataRange,
    ) {
        let which = DataRange::get_u8(data);
        let alternate = *(*alternatives).index(rt::rem(which as usize, (*alternatives).size()));
        alternate.get::<unsafe fn(*mut Self, *mut DataRange), _>(this)(alternate.adjust(this), data);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        options: WasmModuleGenerationOptions,
        fn_: *mut WasmFunctionBuilder,
        functions: *const vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>,
        globals: *const vector<ValueType, allocator<ValueType>>,
        mutable_globals: *const vector<u8, allocator<u8>>,
        structs: *const vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>,
        arrays: *const vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>,
        strings: *const StringImports,
        module_imports: *mut vector<ExportData, allocator<ExportData>>,
        data: *mut DataRange,
        types_fixer: *mut TypesFixer,
    ) {
        (*this).options = options;
        (*this).builder = fn_;
        (*this).blocks = VectorValueType::new();
        (*this).functions = functions;
        (*this).function_types = vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::new();
        (*this).locals = vector::<ValueType, allocator<ValueType>>::new();
        (*this).globals = vector::<ValueType, allocator<ValueType>>::new_copy(globals);
        (*this).mutable_globals = vector::<u8, allocator<u8>>::new_copy_vector(mutable_globals);
        (*this).recursion_depth = 0;
        (*this).catch_blocks = vector::<i32, allocator<i32>>::new();
        (*this).structs = structs;
        (*this).arrays = arrays;
        (*this).string_imports = strings;
        (*this).module_imports = module_imports;
        (*this).types_fixer = types_fixer;
        (*this).locals_initialized = false;
        let sig = WasmFunctionBuilder::signature(fn_);
        VectorValueType::emplace_back_2(&raw mut (*this).blocks);
        let mut i: usize = 0;
        while i < FunctionSig::return_count(sig) {
            vector::<ValueType, allocator<ValueType>>::push_back_move(
                VectorValueType::back_mut(&raw mut (*this).blocks),
                FunctionSig::get_return(sig, i),
            );
            i += 1;
        }
        vector::<ValueType, allocator<ValueType>>::resize(
            &raw mut (*this).locals,
            (DataRange::get_u8(data) as u32 % MAX_LOCALS) as usize,
        );
        // Deduplicate function types to get an accurate count of available types.
        rt::object!(function_types = SetU32Allocator::construct());
        for type_ in rt::values(
            vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::begin((*this).functions).__i,
            vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::end((*this).functions).__i,
        ) {
            SetU32Allocator::insert_copy_u32(function_types, &raw const type_.base.index);
        }
        let mut begin = SetU32Allocator::begin_mut_2(function_types);
        let end = SetU32Allocator::end_mut_2(function_types);
        while ne_tree_const_iterator::<u32, __tree_node_2<u32>>(begin, end) {
            let type_ = *__tree_const_iterator::<u32, *mut __tree_node_2<u32>>::deref::<u32>(&raw const begin);
            vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::push_back_move(
                &raw mut (*this).function_types,
                ModuleTypeIndex { base: TypeIndex { index: type_ } },
            );
            __tree_const_iterator::<u32, *mut __tree_node_2<u32>>::inc(&raw mut begin);
        }
        let num_types = vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size(&raw const (*this).function_types)
            .wrapping_add(vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).structs))
            .wrapping_add(vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).arrays))
            as u32;
        for local in rt::each(
            vector::<ValueType, allocator<ValueType>>::begin_mut(&raw mut (*this).locals).__i,
            vector::<ValueType, allocator<ValueType>>::end_mut(&raw mut (*this).locals).__i,
        ) {
            *local = get_value_type(options, data, num_types);
            TypesFixer::fixup_value_type(types_fixer, local);
            WasmFunctionBuilder::add_local(fn_, *local);
        }
    }

    #[inline]
    pub unsafe fn num_imported_functions(this: *mut Self) -> i32 {
        WasmModuleBuilder::num_imported_functions(WasmFunctionBuilder::builder((*this).builder))
    }

    /// Returns the number of locals including parameters.
    #[inline]
    pub unsafe fn all_locals_count(this: *const Self) -> usize {
        FunctionSig::parameter_count(WasmFunctionBuilder::signature((*this).builder)).wrapping_add(vector::<
            ValueType,
            allocator<ValueType>,
        >::size(
            &raw const (*this).locals,
        ))
    }

    /// Returns the type of the local with the given index.
    #[inline]
    pub unsafe fn local_type(this: *const Self, index: u32) -> ValueType {
        let num_params = FunctionSig::parameter_count(WasmFunctionBuilder::signature((*this).builder));
        if (index as usize) < num_params {
            FunctionSig::get_param(WasmFunctionBuilder::signature((*this).builder), index as usize)
        } else {
            *vector::<ValueType, allocator<ValueType>>::index(
                &raw const (*this).locals,
                (index as usize).wrapping_sub(num_params),
            )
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
    pub unsafe fn generate_void(this: *mut Self, data: *mut DataRange) {
        let _rec_scope = rt::scoped(GeneratorRecursionScope::new(this));
        if Self::recursion_limit_reached(this) || DataRange::size(data) == 0 {
            return;
        }
        Self::generate_one_of_generator_alternatives_per_option::<43, 5, 8, 48, 51, 56>(
            this,
            ALTERNATIVES_PER_OPTIONS.p(),
            data,
        );
    }
}

pub static ALTERNATIVES_PER_OPTIONS: rt::Const<GeneratorAlternativesPerOption43> =
    rt::Const::new(GeneratorAlternativesPerOption43 {
        mvp: array::<rt::MemberFn, 43> {
            __elems: [
                rt::MemberFn::new(BodyGen::sequence_void_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_void_void_data_range as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_void_void_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::block_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if__by_pointer_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if__by_pointer_void_if_else as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_by_pointer_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_by_pointer_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_by_pointer_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::return_op as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_store_mem as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_store_mem8 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_store_mem16 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_store_mem as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_store_mem8 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_store_mem16 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_store_mem32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_f32_store_mem as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_f64_store_mem as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_store as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_store8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_store16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_store as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_store8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_store16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_store32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::drop as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_by_pointer_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::set_local as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::set_global as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::throw_or_rethrow as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_by_pointer_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::shift_locals as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_set as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_fill as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_copy as unsafe fn(*mut BodyGen, *mut DataRange)),
            ],
        },
        simd: array::<rt::MemberFn, 48> {
            __elems: [
                rt::MemberFn::new(BodyGen::sequence_void_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_void_void_data_range as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_void_void_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::block_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if__by_pointer_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if__by_pointer_void_if_else as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_by_pointer_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_by_pointer_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_by_pointer_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::return_op as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_store_mem as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_store_mem8 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_store_mem16 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_store_mem as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_store_mem8 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_store_mem16 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_store_mem32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_f32_store_mem as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_f64_store_mem as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_store as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_store8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_store16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_store as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_store8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_store16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_store32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::drop as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_by_pointer_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::set_local as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::set_global as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::throw_or_rethrow as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_by_pointer_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::shift_locals as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_set as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_fill as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_copy as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_s128_store_mem as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::simd_lane_memop_expr_s128_store8_lane as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::simd_lane_memop_expr_s128_store16_lane as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::simd_lane_memop_expr_s128_store32_lane as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::simd_lane_memop_expr_s128_store64_lane as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
            ],
        },
        wasmgc: array::<rt::MemberFn, 51> {
            __elems: [
                rt::MemberFn::new(BodyGen::sequence_void_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_void_void_data_range as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_void_void_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::block_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if__by_pointer_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if__by_pointer_void_if_else as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_by_pointer_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_by_pointer_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_by_pointer_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::return_op as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_store_mem as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_store_mem8 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_store_mem16 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_store_mem as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_store_mem8 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_store_mem16 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_store_mem32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_f32_store_mem as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_f64_store_mem as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_store as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_store8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_store16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_store as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_store8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_store16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_store32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::drop as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_by_pointer_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::set_local as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::set_global as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::throw_or_rethrow as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_by_pointer_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::shift_locals as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_set as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_fill as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_copy as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_set as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_atomic_set as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_set as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_atomic_set as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_copy as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_fill as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_init_data as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_init_elem as unsafe fn(*mut BodyGen, *mut DataRange)),
            ],
        },
        all: array::<rt::MemberFn, 56> {
            __elems: [
                rt::MemberFn::new(BodyGen::sequence_void_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_void_void_data_range as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_void_void_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::block_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if__by_pointer_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if__by_pointer_void_if_else as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_by_pointer_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_by_pointer_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_by_pointer_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::return_op as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_store_mem as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_store_mem8 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_store_mem16 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_store_mem as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_store_mem8 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_store_mem16 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_store_mem32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_f32_store_mem as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_f64_store_mem as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_store as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_store8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_store16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_store as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_store8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_store16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_store32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::drop as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_by_pointer_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::set_local as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::set_global as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::throw_or_rethrow as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_by_pointer_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::shift_locals as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_set as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_fill as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_copy as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_s128_store_mem as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::simd_lane_memop_expr_s128_store8_lane as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::simd_lane_memop_expr_s128_store16_lane as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::simd_lane_memop_expr_s128_store32_lane as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::simd_lane_memop_expr_s128_store64_lane as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::struct_set as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_atomic_set as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_set as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_atomic_set as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_copy as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_fill as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_init_data as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_init_elem as unsafe fn(*mut BodyGen, *mut DataRange)),
            ],
        },
    });

impl BodyGen {
    #[inline]
    pub unsafe fn generate_i32(this: *mut Self, data: *mut DataRange) {
        let _rec_scope = rt::scoped(GeneratorRecursionScope::new(this));
        if Self::recursion_limit_reached(this) || DataRange::size(data) <= 1 {
            // Rather than evenly distributing values across the full 32-bit range,
            // distribute them evenly over the possible bit lengths. In particular,
            // for values used as indices into something else, smaller values are
            // more likely to be useful.
            let size = (1 + (DataRange::get_pseudo_random_u8(data) & 31) as i32) as u8;
            let mask = MAX_UINT32.wrapping_shr((32 - size as i32) as u32);
            WasmFunctionBuilder::emit_i32_const(
                (*this).builder,
                (DataRange::get_pseudo_random::<4>(data) & mask) as i32,
            );
            return;
        }
        Self::generate_one_of_generator_alternatives_per_option::<108, 14, 32, 122, 140, 154>(
            this,
            GENERATE_I32_ALTERNATIVES_PER_OPTIONS.p(),
            data,
        );
    }
}

pub static GENERATE_I32_ALTERNATIVES_PER_OPTIONS: rt::Const<GeneratorAlternativesPerOption108> =
    rt::Const::new(GeneratorAlternativesPerOption108 {
        mvp: array::<rt::MemberFn, 108> {
            __elems: [
                rt::MemberFn::new(BodyGen::i32_const_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i32_const_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i32_const_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i32_const_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_void_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_eqz as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_eq as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_ne as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_lt_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_lt_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_ge_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_ge_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_eqz as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_eq as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_ne as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_lt_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_lt_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_ge_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_ge_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_eq as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_ne as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_lt as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_ge as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_eq as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_ne as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_lt as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_ge as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_add as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_mul as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_div_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_div_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_rem_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_rem_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_and as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_ior as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_xor as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_shl as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_shr_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_shr_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_ror as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_rol as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_clz as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_ctz as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_popcnt as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_convert_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_s_convert_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_u_convert_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_s_convert_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_u_convert_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_reinterpret_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_expr_i32_s_convert_sat_f32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_expr_i32_u_convert_sat_f32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_expr_i32_s_convert_sat_f64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_expr_i32_u_convert_sat_f64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::block_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if__by_pointer_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_by_pointer_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_by_pointer_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_by_pointer_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_load_mem as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_load_mem8_s as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_load_mem8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_load_mem16_s as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_load_mem16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_load as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_load8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_load16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_add as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_sub as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_and as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_or as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_xor as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_exchange as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_compare_exchange
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_add8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_sub8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_and8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_or8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_xor8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_exchange8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_compare_exchange8_u
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_add16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_sub16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_and16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_or16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_xor16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_exchange16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_compare_exchange16_u
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::memory_size as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::grow_memory as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_local_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::tee_local_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_global_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_select_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::select_with_type_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_by_pointer_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_by_pointer_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_size as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_grow as unsafe fn(*mut BodyGen, *mut DataRange)),
            ],
        },
        simd: array::<rt::MemberFn, 122> {
            __elems: [
                rt::MemberFn::new(BodyGen::i32_const_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i32_const_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i32_const_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i32_const_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_void_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_eqz as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_eq as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_ne as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_lt_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_lt_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_ge_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_ge_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_eqz as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_eq as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_ne as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_lt_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_lt_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_ge_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_ge_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_eq as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_ne as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_lt as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_ge as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_eq as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_ne as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_lt as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_ge as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_add as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_mul as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_div_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_div_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_rem_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_rem_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_and as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_ior as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_xor as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_shl as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_shr_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_shr_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_ror as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_rol as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_clz as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_ctz as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_popcnt as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_convert_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_s_convert_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_u_convert_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_s_convert_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_u_convert_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_reinterpret_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_expr_i32_s_convert_sat_f32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_expr_i32_u_convert_sat_f32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_expr_i32_s_convert_sat_f64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_expr_i32_u_convert_sat_f64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::block_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if__by_pointer_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_by_pointer_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_by_pointer_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_by_pointer_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_load_mem as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_load_mem8_s as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_load_mem8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_load_mem16_s as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_load_mem16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_load as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_load8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_load16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_add as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_sub as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_and as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_or as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_xor as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_exchange as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_compare_exchange
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_add8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_sub8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_and8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_or8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_xor8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_exchange8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_compare_exchange8_u
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_add16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_sub16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_and16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_or16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_xor16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_exchange16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_compare_exchange16_u
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::memory_size as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::grow_memory as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_local_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::tee_local_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_global_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_select_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::select_with_type_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_by_pointer_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_by_pointer_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_size as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_grow as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_expr_v128_any_true as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_expr_i8x16_all_true as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_expr_i8x16_bit_mask as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_expr_i16x8_all_true as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_expr_i16x8_bit_mask as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_expr_i32x4_all_true as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_expr_i32x4_bit_mask as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_expr_i64x2_all_true as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_expr_i64x2_bit_mask as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::simd_lane_op_expr_i8x16_extract_lane_s as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::simd_lane_op_expr_i8x16_extract_lane_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::simd_lane_op_expr_i16x8_extract_lane_s as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::simd_lane_op_expr_i16x8_extract_lane_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::simd_lane_op_expr_i32x4_extract_lane as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
            ],
        },
        wasmgc: array::<rt::MemberFn, 140> {
            __elems: [
                rt::MemberFn::new(BodyGen::i32_const_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i32_const_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i32_const_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i32_const_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_void_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_eqz as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_eq as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_ne as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_lt_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_lt_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_ge_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_ge_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_eqz as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_eq as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_ne as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_lt_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_lt_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_ge_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_ge_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_eq as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_ne as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_lt as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_ge as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_eq as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_ne as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_lt as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_ge as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_add as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_mul as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_div_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_div_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_rem_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_rem_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_and as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_ior as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_xor as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_shl as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_shr_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_shr_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_ror as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_rol as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_clz as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_ctz as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_popcnt as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_convert_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_s_convert_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_u_convert_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_s_convert_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_u_convert_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_reinterpret_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_expr_i32_s_convert_sat_f32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_expr_i32_u_convert_sat_f32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_expr_i32_s_convert_sat_f64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_expr_i32_u_convert_sat_f64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::block_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if__by_pointer_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_by_pointer_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_by_pointer_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_by_pointer_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_load_mem as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_load_mem8_s as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_load_mem8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_load_mem16_s as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_load_mem16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_load as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_load8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_load16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_add as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_sub as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_and as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_or as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_xor as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_exchange as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_compare_exchange
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_add8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_sub8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_and8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_or8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_xor8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_exchange8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_compare_exchange8_u
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_add16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_sub16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_and16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_or16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_xor16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_exchange16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_compare_exchange16_u
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::memory_size as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::grow_memory as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_local_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::tee_local_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_global_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_select_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::select_with_type_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_by_pointer_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_by_pointer_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_size as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_grow as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i31_get as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_get_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_atomic_get_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_expr_struct_atomic_add_i32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_expr_struct_atomic_sub_i32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_expr_struct_atomic_and_i32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_expr_struct_atomic_or_i32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_expr_struct_atomic_xor_i32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_expr_struct_atomic_exchange_i32
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_expr_struct_atomic_compare_exchange_i32
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::array_get_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_len as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_expr_array_atomic_add_i32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_expr_array_atomic_sub_i32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_expr_array_atomic_and_i32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_expr_array_atomic_or_i32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_expr_array_atomic_xor_i32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_expr_array_atomic_exchange_i32
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_expr_array_atomic_compare_exchange_i32
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::ref_is_null as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::ref_eq as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::ref_test_expr_ref_test as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::ref_test_expr_ref_test_null as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_test as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_charcodeat as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_codepointat as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_length as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_equals as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_compare as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_intocharcodearray as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_intoutf8array as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_measureutf8 as unsafe fn(*mut BodyGen, *mut DataRange)),
            ],
        },
        all: array::<rt::MemberFn, 154> {
            __elems: [
                rt::MemberFn::new(BodyGen::i32_const_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i32_const_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i32_const_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i32_const_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_void_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_eqz as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_eq as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_ne as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_lt_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_lt_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_ge_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_ge_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_eqz as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_eq as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_ne as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_lt_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_lt_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_ge_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_ge_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_eq as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_ne as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_lt as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_ge as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_eq as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_ne as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_lt as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_ge as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_add as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_mul as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_div_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_div_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_rem_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_rem_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_and as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_ior as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_xor as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_shl as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_shr_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_shr_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_ror as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_rol as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_clz as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_ctz as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_popcnt as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_convert_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_s_convert_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_u_convert_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_s_convert_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_u_convert_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i32_reinterpret_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_expr_i32_s_convert_sat_f32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_expr_i32_u_convert_sat_f32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_expr_i32_s_convert_sat_f64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_expr_i32_u_convert_sat_f64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::block_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if__by_pointer_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_by_pointer_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_by_pointer_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_by_pointer_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_load_mem as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_load_mem8_s as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_load_mem8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_load_mem16_s as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_load_mem16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_load as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_load8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_load16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_add as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_sub as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_and as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_or as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_xor as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_exchange as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_compare_exchange
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_add8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_sub8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_and8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_or8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_xor8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_exchange8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_compare_exchange8_u
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_add16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_sub16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_and16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_or16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_xor16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_exchange16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i32_atomic_compare_exchange16_u
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::memory_size as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::grow_memory as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_local_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::tee_local_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_global_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_select_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::select_with_type_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_by_pointer_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_by_pointer_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_size as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_grow as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_expr_v128_any_true as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_expr_i8x16_all_true as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_expr_i8x16_bit_mask as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_expr_i16x8_all_true as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_expr_i16x8_bit_mask as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_expr_i32x4_all_true as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_expr_i32x4_bit_mask as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_expr_i64x2_all_true as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_expr_i64x2_bit_mask as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::simd_lane_op_expr_i8x16_extract_lane_s as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::simd_lane_op_expr_i8x16_extract_lane_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::simd_lane_op_expr_i16x8_extract_lane_s as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::simd_lane_op_expr_i16x8_extract_lane_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::simd_lane_op_expr_i32x4_extract_lane as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::i31_get as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_get_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_atomic_get_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_expr_struct_atomic_add_i32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_expr_struct_atomic_sub_i32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_expr_struct_atomic_and_i32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_expr_struct_atomic_or_i32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_expr_struct_atomic_xor_i32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_expr_struct_atomic_exchange_i32
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_expr_struct_atomic_compare_exchange_i32
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::array_get_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_len as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_expr_array_atomic_add_i32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_expr_array_atomic_sub_i32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_expr_array_atomic_and_i32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_expr_array_atomic_or_i32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_expr_array_atomic_xor_i32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_expr_array_atomic_exchange_i32
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_expr_array_atomic_compare_exchange_i32
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::ref_is_null as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::ref_eq as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::ref_test_expr_ref_test as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::ref_test_expr_ref_test_null as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_test as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_charcodeat as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_codepointat as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_length as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_equals as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_compare as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_intocharcodearray as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_intoutf8array as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_measureutf8 as unsafe fn(*mut BodyGen, *mut DataRange)),
            ],
        },
    });

impl BodyGen {
    #[inline]
    pub unsafe fn generate_i64(this: *mut Self, data: *mut DataRange) {
        let _rec_scope = rt::scoped(GeneratorRecursionScope::new(this));
        if Self::recursion_limit_reached(this) || DataRange::size(data) <= 1 {
            WasmFunctionBuilder::emit_i64_const((*this).builder, DataRange::get_pseudo_random_isize::<8>(data));
            return;
        }
        Self::generate_one_of_generator_alternatives_per_option::<94, 1, 17, 95, 111, 112>(
            this,
            GENERATE_I64_ALTERNATIVES_PER_OPTIONS.p(),
            data,
        );
    }
}

pub static GENERATE_I64_ALTERNATIVES_PER_OPTIONS: rt::Const<GeneratorAlternativesPerOption94> =
    rt::Const::new(GeneratorAlternativesPerOption94 {
        mvp: array::<rt::MemberFn, 94> {
            __elems: [
                rt::MemberFn::new(BodyGen::i64_const_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_6 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_7 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_8 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_void_i64_data_range as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_void_i64_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_add as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_mul as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_div_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_div_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_rem_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_rem_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_and as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_ior as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_xor as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_shl as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_shr_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_shr_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_ror as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_rol as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_clz as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_ctz as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_popcnt as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_expr_i64_s_convert_sat_f32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_expr_i64_u_convert_sat_f32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_expr_i64_s_convert_sat_f64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_expr_i64_u_convert_sat_f64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::wide_arithmetic_op_expr_i64_add128 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::wide_arithmetic_op_expr_i64_sub128 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::wide_arithmetic_op_expr_i64_mul_wide_s as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::wide_arithmetic_op_expr_i64_mul_wide_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::block_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if__by_pointer_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_by_pointer_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_by_pointer_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_by_pointer_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_load_mem as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_load_mem8_s as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_load_mem8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_load_mem16_s as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_load_mem16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_load_mem32_s as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_load_mem32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_load as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_load8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_load16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_load32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_add as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_sub as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_and as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_or as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_xor as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_exchange as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_compare_exchange
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_add8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_sub8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_and8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_or8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_xor8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_exchange8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_compare_exchange8_u
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_add16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_sub16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_and16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_or16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_xor16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_exchange16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_compare_exchange16_u
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_add32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_sub32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_and32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_or32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_xor32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_exchange32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_compare_exchange32_u
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::get_local_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::tee_local_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_global_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_select_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::select_with_type_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_by_pointer_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_by_pointer_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
            ],
        },
        simd: array::<rt::MemberFn, 95> {
            __elems: [
                rt::MemberFn::new(BodyGen::i64_const_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_6 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_7 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_8 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_void_i64_data_range as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_void_i64_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_add as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_mul as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_div_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_div_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_rem_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_rem_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_and as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_ior as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_xor as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_shl as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_shr_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_shr_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_ror as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_rol as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_clz as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_ctz as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_popcnt as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_expr_i64_s_convert_sat_f32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_expr_i64_u_convert_sat_f32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_expr_i64_s_convert_sat_f64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_expr_i64_u_convert_sat_f64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::wide_arithmetic_op_expr_i64_add128 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::wide_arithmetic_op_expr_i64_sub128 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::wide_arithmetic_op_expr_i64_mul_wide_s as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::wide_arithmetic_op_expr_i64_mul_wide_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::block_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if__by_pointer_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_by_pointer_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_by_pointer_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_by_pointer_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_load_mem as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_load_mem8_s as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_load_mem8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_load_mem16_s as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_load_mem16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_load_mem32_s as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_load_mem32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_load as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_load8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_load16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_load32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_add as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_sub as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_and as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_or as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_xor as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_exchange as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_compare_exchange
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_add8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_sub8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_and8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_or8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_xor8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_exchange8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_compare_exchange8_u
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_add16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_sub16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_and16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_or16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_xor16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_exchange16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_compare_exchange16_u
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_add32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_sub32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_and32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_or32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_xor32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_exchange32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_compare_exchange32_u
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::get_local_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::tee_local_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_global_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_select_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::select_with_type_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_by_pointer_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_by_pointer_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::simd_lane_op_expr_i64x2_extract_lane as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
            ],
        },
        wasmgc: array::<rt::MemberFn, 111> {
            __elems: [
                rt::MemberFn::new(BodyGen::i64_const_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_6 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_7 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_8 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_void_i64_data_range as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_void_i64_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_add as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_mul as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_div_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_div_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_rem_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_rem_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_and as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_ior as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_xor as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_shl as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_shr_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_shr_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_ror as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_rol as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_clz as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_ctz as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_popcnt as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_expr_i64_s_convert_sat_f32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_expr_i64_u_convert_sat_f32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_expr_i64_s_convert_sat_f64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_expr_i64_u_convert_sat_f64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::wide_arithmetic_op_expr_i64_add128 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::wide_arithmetic_op_expr_i64_sub128 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::wide_arithmetic_op_expr_i64_mul_wide_s as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::wide_arithmetic_op_expr_i64_mul_wide_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::block_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if__by_pointer_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_by_pointer_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_by_pointer_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_by_pointer_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_load_mem as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_load_mem8_s as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_load_mem8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_load_mem16_s as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_load_mem16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_load_mem32_s as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_load_mem32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_load as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_load8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_load16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_load32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_add as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_sub as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_and as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_or as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_xor as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_exchange as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_compare_exchange
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_add8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_sub8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_and8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_or8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_xor8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_exchange8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_compare_exchange8_u
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_add16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_sub16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_and16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_or16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_xor16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_exchange16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_compare_exchange16_u
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_add32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_sub32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_and32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_or32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_xor32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_exchange32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_compare_exchange32_u
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::get_local_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::tee_local_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_global_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_select_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::select_with_type_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_by_pointer_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_by_pointer_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_get_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_expr_array_atomic_add_i64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_expr_array_atomic_sub_i64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_expr_array_atomic_and_i64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_expr_array_atomic_or_i64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_expr_array_atomic_xor_i64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_expr_array_atomic_exchange_i64
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_expr_array_atomic_compare_exchange_i64
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::struct_get_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_atomic_get_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_expr_struct_atomic_add_i64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_expr_struct_atomic_sub_i64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_expr_struct_atomic_and_i64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_expr_struct_atomic_or_i64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_expr_struct_atomic_xor_i64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_expr_struct_atomic_exchange_i64
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_expr_struct_atomic_compare_exchange_i64
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
            ],
        },
        all: array::<rt::MemberFn, 112> {
            __elems: [
                rt::MemberFn::new(BodyGen::i64_const_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_6 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_7 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_8 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_void_i64_data_range as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_void_i64_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_add as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_mul as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_div_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_div_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_rem_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_rem_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_and as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_ior as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_xor as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_shl as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_shr_u as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_shr_s as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_ror as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_rol as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_clz as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_ctz as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_i64_popcnt as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_expr_i64_s_convert_sat_f32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_expr_i64_u_convert_sat_f32 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_expr_i64_s_convert_sat_f64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::op_with_prefix_expr_i64_u_convert_sat_f64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::wide_arithmetic_op_expr_i64_add128 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::wide_arithmetic_op_expr_i64_sub128 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::wide_arithmetic_op_expr_i64_mul_wide_s as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::wide_arithmetic_op_expr_i64_mul_wide_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::block_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if__by_pointer_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_by_pointer_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_by_pointer_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_by_pointer_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_load_mem as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_load_mem8_s as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_load_mem8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_load_mem16_s as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_load_mem16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_load_mem32_s as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_load_mem32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_load as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_load8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_load16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_load32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_add as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_sub as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_and as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_or as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_xor as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_exchange as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_compare_exchange
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_add8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_sub8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_and8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_or8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_xor8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_exchange8_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_compare_exchange8_u
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_add16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_sub16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_and16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_or16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_xor16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_exchange16_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_compare_exchange16_u
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_add32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_sub32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_and32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_or32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_xor32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_exchange32_u as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_i64_atomic_compare_exchange32_u
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::get_local_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::tee_local_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_global_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_select_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::select_with_type_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_by_pointer_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_by_pointer_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::simd_lane_op_expr_i64x2_extract_lane as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::array_get_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_expr_array_atomic_add_i64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_expr_array_atomic_sub_i64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_expr_array_atomic_and_i64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_expr_array_atomic_or_i64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_expr_array_atomic_xor_i64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_expr_array_atomic_exchange_i64
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::array_atomic_rmw_op_expr_array_atomic_compare_exchange_i64
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::struct_get_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_atomic_get_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_expr_struct_atomic_add_i64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_expr_struct_atomic_sub_i64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_expr_struct_atomic_and_i64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_expr_struct_atomic_or_i64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_expr_struct_atomic_xor_i64 as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_expr_struct_atomic_exchange_i64
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(
                    BodyGen::struct_atomic_rmw_op_expr_struct_atomic_compare_exchange_i64
                        as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
            ],
        },
    });

impl BodyGen {
    #[inline]
    pub unsafe fn generate_f32(this: *mut Self, data: *mut DataRange) {
        let _rec_scope = rt::scoped(GeneratorRecursionScope::new(this));
        if Self::recursion_limit_reached(this) || DataRange::size(data) <= size_of::<f32>() {
            WasmFunctionBuilder::emit_f32_const((*this).builder, DataRange::get_pseudo_random_f32(data));
            return;
        }
        Self::generate_one_of_generator_alternatives_per_option::<42, 1, 2, 43, 44, 45>(
            this,
            GENERATE_F32_ALTERNATIVES_PER_OPTIONS.p(),
            data,
        );
    }
}

pub static GENERATE_F32_ALTERNATIVES_PER_OPTIONS: rt::Const<GeneratorAlternativesPerOption42> =
    rt::Const::new(GeneratorAlternativesPerOption42 {
        mvp: array::<rt::MemberFn, 42> {
            __elems: [
                rt::MemberFn::new(BodyGen::sequence_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_void_f32_data_range as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_void_f32_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_abs as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_neg as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_ceil as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_floor as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_trunc as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_nearest_int as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_sqrt as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_add as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_mul as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_div as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_min as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_max as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_copy_sign as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_s_convert_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_u_convert_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_s_convert_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_u_convert_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_convert_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_reinterpret_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::block_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if__by_pointer as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_by_pointer as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_by_pointer as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_by_pointer as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_by_pointer as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_local_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::tee_local_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_global_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_select_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::select_with_type_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_by_pointer as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_by_pointer as unsafe fn(*mut BodyGen, *mut DataRange)),
            ],
        },
        simd: array::<rt::MemberFn, 43> {
            __elems: [
                rt::MemberFn::new(BodyGen::sequence_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_void_f32_data_range as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_void_f32_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_abs as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_neg as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_ceil as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_floor as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_trunc as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_nearest_int as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_sqrt as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_add as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_mul as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_div as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_min as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_max as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_copy_sign as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_s_convert_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_u_convert_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_s_convert_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_u_convert_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_convert_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_reinterpret_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::block_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if__by_pointer as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_by_pointer as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_by_pointer as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_by_pointer as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_by_pointer as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_local_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::tee_local_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_global_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_select_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::select_with_type_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_by_pointer as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_by_pointer as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::simd_lane_op_expr_f32x4_extract_lane as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
            ],
        },
        wasmgc: array::<rt::MemberFn, 44> {
            __elems: [
                rt::MemberFn::new(BodyGen::sequence_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_void_f32_data_range as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_void_f32_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_abs as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_neg as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_ceil as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_floor as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_trunc as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_nearest_int as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_sqrt as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_add as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_mul as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_div as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_min as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_max as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_copy_sign as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_s_convert_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_u_convert_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_s_convert_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_u_convert_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_convert_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_reinterpret_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::block_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if__by_pointer as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_by_pointer as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_by_pointer as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_by_pointer as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_by_pointer as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_local_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::tee_local_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_global_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_select_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::select_with_type_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_by_pointer as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_by_pointer as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_get_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_get_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
            ],
        },
        all: array::<rt::MemberFn, 45> {
            __elems: [
                rt::MemberFn::new(BodyGen::sequence_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_void_f32_data_range as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_void_f32_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_abs as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_neg as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_ceil as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_floor as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_trunc as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_nearest_int as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_sqrt as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_add as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_mul as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_div as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_min as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_max as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_copy_sign as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_s_convert_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_u_convert_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_s_convert_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_u_convert_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_convert_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f32_reinterpret_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::block_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if__by_pointer as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_by_pointer as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_by_pointer as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_by_pointer as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_by_pointer as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_local_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::tee_local_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_global_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_select_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::select_with_type_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_by_pointer as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_by_pointer as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::simd_lane_op_expr_f32x4_extract_lane as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::struct_get_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_get_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
            ],
        },
    });

impl BodyGen {
    #[inline]
    pub unsafe fn generate_f64(this: *mut Self, data: *mut DataRange) {
        let _rec_scope = rt::scoped(GeneratorRecursionScope::new(this));
        if Self::recursion_limit_reached(this) || DataRange::size(data) <= size_of::<f64>() {
            WasmFunctionBuilder::emit_f64_const((*this).builder, DataRange::get_pseudo_random_f64(data));
            return;
        }
        Self::generate_one_of_generator_alternatives_per_option::<42, 1, 2, 43, 44, 45>(
            this,
            GENERATE_F64_ALTERNATIVES_PER_OPTIONS.p(),
            data,
        );
    }
}

pub static GENERATE_F64_ALTERNATIVES_PER_OPTIONS: rt::Const<GeneratorAlternativesPerOption42> =
    rt::Const::new(GeneratorAlternativesPerOption42 {
        mvp: array::<rt::MemberFn, 42> {
            __elems: [
                rt::MemberFn::new(BodyGen::sequence_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_void_f64_data_range as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_void_f64_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_abs as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_neg as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_ceil as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_floor as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_trunc as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_nearest_int as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_sqrt as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_add as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_mul as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_div as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_min as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_max as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_copy_sign as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_s_convert_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_u_convert_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_s_convert_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_u_convert_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_convert_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_reinterpret_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::block_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if__by_pointer_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_by_pointer_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_by_pointer_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_by_pointer_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_f64_load_mem as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::get_local_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::tee_local_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_global_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_select_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::select_with_type_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_by_pointer_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_by_pointer_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
            ],
        },
        simd: array::<rt::MemberFn, 43> {
            __elems: [
                rt::MemberFn::new(BodyGen::sequence_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_void_f64_data_range as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_void_f64_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_abs as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_neg as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_ceil as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_floor as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_trunc as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_nearest_int as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_sqrt as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_add as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_mul as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_div as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_min as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_max as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_copy_sign as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_s_convert_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_u_convert_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_s_convert_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_u_convert_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_convert_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_reinterpret_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::block_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if__by_pointer_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_by_pointer_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_by_pointer_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_by_pointer_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_f64_load_mem as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::get_local_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::tee_local_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_global_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_select_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::select_with_type_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_by_pointer_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_by_pointer_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::simd_lane_op_expr_f64x2_extract_lane as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
            ],
        },
        wasmgc: array::<rt::MemberFn, 44> {
            __elems: [
                rt::MemberFn::new(BodyGen::sequence_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_void_f64_data_range as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_void_f64_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_abs as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_neg as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_ceil as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_floor as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_trunc as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_nearest_int as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_sqrt as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_add as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_mul as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_div as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_min as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_max as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_copy_sign as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_s_convert_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_u_convert_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_s_convert_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_u_convert_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_convert_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_reinterpret_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::block_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if__by_pointer_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_by_pointer_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_by_pointer_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_by_pointer_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_f64_load_mem as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::get_local_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::tee_local_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_global_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_select_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::select_with_type_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_by_pointer_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_by_pointer_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_get_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_get_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
            ],
        },
        all: array::<rt::MemberFn, 45> {
            __elems: [
                rt::MemberFn::new(BodyGen::sequence_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_void_f64_data_range as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_void_f64_void as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_abs as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_neg as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_ceil as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_floor as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_trunc as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_nearest_int as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_sqrt as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_add as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_mul as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_div as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_min as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_max as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_copy_sign as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_s_convert_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_u_convert_i32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_s_convert_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_u_convert_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_convert_f32 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_f64_reinterpret_i64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::block_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if__by_pointer_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_by_pointer_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_by_pointer_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_by_pointer_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::memop_by_pointer_expr_f64_load_mem as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::get_local_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::tee_local_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_global_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_expr_select_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::select_with_type_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_by_pointer_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_by_pointer_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(
                    BodyGen::simd_lane_op_expr_f64x2_extract_lane as unsafe fn(*mut BodyGen, *mut DataRange),
                ),
                rt::MemberFn::new(BodyGen::struct_get_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_get_f64 as unsafe fn(*mut BodyGen, *mut DataRange)),
            ],
        },
    });

impl BodyGen {
    #[inline]
    pub unsafe fn generate_s128(this: *mut Self, data: *mut DataRange) {
        check!((*this).options.generate_simd(), c"options_.generate_simd()");
        let _rec_scope = rt::scoped(GeneratorRecursionScope::new(this));
        if Self::recursion_limit_reached(this) || DataRange::size(data) <= size_of::<i32>() {
            // TODO(v8:8460): v128.const is not implemented yet, and we need a way to
            // "bottom-out", so use a splat to generate this.
            WasmFunctionBuilder::emit_i32_const((*this).builder, 0);
            WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_I8X16_SPLAT);
            return;
        }
        Self::generate_one_of_array(this, GENERATE_S128_ALTERNATIVES.p(), data);
    }
}

pub static GENERATE_S128_ALTERNATIVES: rt::Const<array<rt::MemberFn, 233>> =
    rt::Const::new(array::<rt::MemberFn, 233> {
        __elems: [
            rt::MemberFn::new(BodyGen::simd_const as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::simd_lane_op_expr_i8x16_replace_lane as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::simd_lane_op_expr_i16x8_replace_lane as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::simd_lane_op_expr_i32x4_replace_lane as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::simd_lane_op_expr_i64x2_replace_lane as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::simd_lane_op_expr_f32x4_replace_lane as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::simd_lane_op_expr_f64x2_replace_lane as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i8x16_splat as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i8x16_eq as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i8x16_ne as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i8x16_lt_s as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i8x16_lt_u as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i8x16_gt_s as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i8x16_gt_u as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i8x16_le_s as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i8x16_le_u as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i8x16_ge_s as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i8x16_ge_u as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i8x16_abs as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i8x16_neg as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i8x16_shl as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i8x16_shr_s as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i8x16_shr_u as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i8x16_add as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i8x16_add_sat_s as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i8x16_add_sat_u as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i8x16_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i8x16_sub_sat_s as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i8x16_sub_sat_u as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i8x16_min_s as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i8x16_min_u as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i8x16_max_s as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i8x16_max_u as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_i8x16_rounding_average_u as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i8x16_popcnt as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i16x8_splat as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i16x8_eq as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i16x8_ne as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i16x8_lt_s as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i16x8_lt_u as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i16x8_gt_s as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i16x8_gt_u as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i16x8_le_s as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i16x8_le_u as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i16x8_ge_s as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i16x8_ge_u as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i16x8_abs as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i16x8_neg as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i16x8_shl as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i16x8_shr_s as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i16x8_shr_u as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i16x8_add as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i16x8_add_sat_s as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i16x8_add_sat_u as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i16x8_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i16x8_sub_sat_s as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i16x8_sub_sat_u as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i16x8_mul as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i16x8_min_s as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i16x8_min_u as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i16x8_max_s as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i16x8_max_u as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_i16x8_rounding_average_u as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_i16x8_ext_mul_low_i8x16_s as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_i16x8_ext_mul_low_i8x16_u as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_i16x8_ext_mul_high_i8x16_s as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_i16x8_ext_mul_high_i8x16_u as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_i16x8_q15_mul_r_sat_s as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_i16x8_ext_add_pairwise_i8x16_s as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_i16x8_ext_add_pairwise_i8x16_u as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i32x4_splat as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i32x4_eq as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i32x4_ne as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i32x4_lt_s as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i32x4_lt_u as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i32x4_gt_s as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i32x4_gt_u as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i32x4_le_s as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i32x4_le_u as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i32x4_ge_s as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i32x4_ge_u as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i32x4_abs as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i32x4_neg as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i32x4_shl as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i32x4_shr_s as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i32x4_shr_u as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i32x4_add as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i32x4_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i32x4_mul as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i32x4_min_s as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i32x4_min_u as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i32x4_max_s as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i32x4_max_u as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_i32x4_dot_i16x8_s as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_i32x4_ext_mul_low_i16x8_s as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_i32x4_ext_mul_low_i16x8_u as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_i32x4_ext_mul_high_i16x8_s as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_i32x4_ext_mul_high_i16x8_u as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_i32x4_ext_add_pairwise_i16x8_s as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_i32x4_ext_add_pairwise_i16x8_u as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i64x2_splat as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i64x2_eq as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i64x2_ne as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i64x2_lt_s as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i64x2_gt_s as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i64x2_le_s as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i64x2_ge_s as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i64x2_abs as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i64x2_neg as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i64x2_shl as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i64x2_shr_s as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i64x2_shr_u as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i64x2_add as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i64x2_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i64x2_mul as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_i64x2_ext_mul_low_i32x4_s as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_i64x2_ext_mul_low_i32x4_u as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_i64x2_ext_mul_high_i32x4_s as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_i64x2_ext_mul_high_i32x4_u as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_f32x4_splat as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_f32x4_eq as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_f32x4_ne as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_f32x4_lt as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_f32x4_gt as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_f32x4_le as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_f32x4_ge as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_f32x4_abs as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_f32x4_neg as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_f32x4_sqrt as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_f32x4_add as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_f32x4_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_f32x4_mul as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_f32x4_div as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_f32x4_min as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_f32x4_max as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_f32x4_pmin as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_f32x4_pmax as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_f32x4_ceil as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_f32x4_floor as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_f32x4_trunc as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_f32x4_nearest_int as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_f64x2_splat as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_f64x2_eq as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_f64x2_ne as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_f64x2_lt as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_f64x2_gt as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_f64x2_le as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_f64x2_ge as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_f64x2_abs as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_f64x2_neg as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_f64x2_sqrt as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_f64x2_add as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_f64x2_sub as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_f64x2_mul as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_f64x2_div as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_f64x2_min as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_f64x2_max as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_f64x2_pmin as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_f64x2_pmax as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_f64x2_ceil as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_f64x2_floor as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_f64x2_trunc as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_f64x2_nearest_int as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_f64x2_promote_low_f32x4 as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_f64x2_convert_low_i32x4_s as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_f64x2_convert_low_i32x4_u as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_f32x4_demote_f64x2_zero as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_i32x4_trunc_sat_f64x2_s_zero as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_i32x4_trunc_sat_f64x2_u_zero as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_i64x2_s_convert_i32x4_low as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_i64x2_s_convert_i32x4_high as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_i64x2_u_convert_i32x4_low as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_i64x2_u_convert_i32x4_high as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_i32x4_s_convert_f32x4 as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_i32x4_u_convert_f32x4 as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_f32x4_s_convert_i32x4 as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_f32x4_u_convert_i32x4 as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_i8x16_s_convert_i16x8 as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_i8x16_u_convert_i16x8 as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_i16x8_s_convert_i32x4 as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_i16x8_u_convert_i32x4 as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_i16x8_s_convert_i8x16_low as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_i16x8_s_convert_i8x16_high as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_i16x8_u_convert_i8x16_low as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_i16x8_u_convert_i8x16_high as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_i32x4_s_convert_i16x8_low as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_i32x4_s_convert_i16x8_high as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_i32x4_u_convert_i16x8_low as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_i32x4_u_convert_i16x8_high as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_s128_not as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_s128_and as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_s128_and_not as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_s128_or as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_s128_xor as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_s128_select as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::simd_shuffle as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_i8x16_swizzle as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::memop_by_pointer_expr_s128_load_mem as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::memop_by_pointer_expr_s128_load8x8_s as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::memop_by_pointer_expr_s128_load8x8_u as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(
                BodyGen::memop_by_pointer_expr_s128_load16x4_s as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::memop_by_pointer_expr_s128_load16x4_u as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::memop_by_pointer_expr_s128_load32x2_s as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::memop_by_pointer_expr_s128_load32x2_u as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::memop_by_pointer_expr_s128_load8_splat as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::memop_by_pointer_expr_s128_load16_splat as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::memop_by_pointer_expr_s128_load32_splat as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::memop_by_pointer_expr_s128_load64_splat as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::memop_by_pointer_expr_s128_load32_zero as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::memop_by_pointer_expr_s128_load64_zero as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(BodyGen::simd_lane_memop_expr_s128_load8_lane as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(
                BodyGen::simd_lane_memop_expr_s128_load16_lane as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::simd_lane_memop_expr_s128_load32_lane as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::simd_lane_memop_expr_s128_load64_lane as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_i8x16_relaxed_swizzle as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_i8x16_relaxed_lane_select as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_i16x8_relaxed_lane_select as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_i32x4_relaxed_lane_select as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_i64x2_relaxed_lane_select as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_f32x4_qfma as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_f32x4_qfms as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_f64x2_qfma as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_expr_f64x2_qfms as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_f32x4_relaxed_min as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_f32x4_relaxed_max as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_f64x2_relaxed_min as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_f64x2_relaxed_max as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_i32x4_relaxed_trunc_f32x4_s as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_i32x4_relaxed_trunc_f32x4_u as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_i32x4_relaxed_trunc_f64x2_s_zero
                    as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_i32x4_relaxed_trunc_f64x2_u_zero
                    as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_i16x8_dot_i8x16_i7x16_s as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
            rt::MemberFn::new(
                BodyGen::op_with_prefix_expr_i32x4_dot_i8x16_i7x16_add_s as unsafe fn(*mut BodyGen, *mut DataRange),
            ),
        ],
    });

impl BodyGen {
    #[inline]
    pub unsafe fn generate_value_type(this: *mut Self, type_: ValueType, data: *mut DataRange) {
        match type_.base.kind() {
            ValueKind::Void => {
                Self::generate_void(this, data);
            }
            ValueKind::I32 => {
                Self::generate_i32(this, data);
            }
            ValueKind::I64 => {
                Self::generate_i64(this, data);
            }
            ValueKind::F32 => {
                Self::generate_f32(this, data);
            }
            ValueKind::F64 => {
                Self::generate_f64(this, data);
            }
            ValueKind::S128 => {
                Self::generate_s128(this, data);
            }
            ValueKind::RefNull => {
                Self::generate_ref_heap_type(this, type_.heap_type(), data, Nullability::Nullable);
            }
            ValueKind::Ref => {
                Self::generate_ref_heap_type(this, type_.heap_type(), data, Nullability::NonNullable);
            }
            _ => {
                unreachable!();
            }
        }
    }

    #[inline]
    pub unsafe fn generate_void_void_void(this: *mut Self, data: *mut DataRange) {
        // TODO(clemensb): Implement a more even split.
        let mut first_data = rt::room!(DataRange);
        DataRange::split(&raw mut first_data, data);
        Self::generate::<{ ValueKind::Void as u8 }>(this, &raw mut first_data);
        Self::generate_void_void_data_range(this, data);
    }

    #[inline]
    pub unsafe fn generate_void_void_data_range(this: *mut Self, data: *mut DataRange) {
        // TODO(clemensb): Implement a more even split.
        let mut first_data = rt::room!(DataRange);
        DataRange::split(&raw mut first_data, data);
        Self::generate::<{ ValueKind::Void as u8 }>(this, &raw mut first_data);
        Self::generate_void_data_range(this, data);
    }

    #[inline]
    pub unsafe fn generate_void_data_range(this: *mut Self, data: *mut DataRange) {
        // TODO(clemensb): Implement a more even split.
        let mut first_data = rt::room!(DataRange);
        DataRange::split(&raw mut first_data, data);
        Self::generate::<{ ValueKind::Void as u8 }>(this, &raw mut first_data);
        Self::generate_void_(this, data);
    }

    #[inline]
    pub unsafe fn generate_void_(this: *mut Self, data: *mut DataRange) {
        // TODO(clemensb): Implement a more even split.
        let mut first_data = rt::room!(DataRange);
        DataRange::split(&raw mut first_data, data);
        Self::generate::<{ ValueKind::Void as u8 }>(this, &raw mut first_data);
        Self::generate_3::<{ ValueKind::Void as u8 }>(this, data);
    }

    #[inline]
    pub unsafe fn generate_ref_heap_type(
        this: *mut Self,
        type_: HeapType,
        data: *mut DataRange,
        nullability: Nullability,
    ) {
        rt::scoped!(OptionalGeneratorRecursionScope, rec_scope = OptionalGeneratorRecursionScope::new());
        if !matches!(nullability, Nullability::NonNullable) {
            OptionalGeneratorRecursionScope::emplace::<Self>(&raw mut rec_scope, &mut { this });
        }
        if Self::recursion_limit_reached(this) || DataRange::size(data) == 0 {
            // For defaultable types, prefer to emit *.new_default, because that
            // makes functions more interesting to execute than ref.null.
            if type_.base.has_index() {
                let index = type_.ref_index();
                let type_def = WasmModuleBuilder::get_type_unsafe(WasmFunctionBuilder::builder((*this).builder), index)
                    as *const TypeDefinition;
                if (*type_def).kind == TypeDefinition::STRUCT && !TypeDefinition::has_descriptor(type_def) {
                    let struct_type = *(*type_def).struct_type();
                    let is_defaultable = all_of_value_type(
                        StructType::fields(struct_type).begin(),
                        StructType::fields(struct_type).end(),
                        |type_: ValueType| type_.base.is_defaultable(),
                    );
                    if is_defaultable {
                        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_STRUCT_NEW_DEFAULT);
                        WasmFunctionBuilder::emit_u32_v((*this).builder, index);
                        return;
                    }
                } else if matches!(type_.base.ref_type_kind(), RefTypeKind::Array) {
                    if (*type_def).kind == TypeDefinition::ARRAY {
                        if (**(*type_def).array_type()).element_type().base.is_defaultable() {
                            WasmFunctionBuilder::emit_i32_const((*this).builder, 1); // Array length.
                            WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_ARRAY_NEW_DEFAULT);
                            WasmFunctionBuilder::emit_u32_v((*this).builder, index);
                            return;
                        }
                    }
                }
            }
            if matches!(nullability, Nullability::Nullable) {
                Self::ref_null(this, type_, data);
                return;
            }
            // It is ok not to return here because the non-nullable types are not
            // recursive by construction, so the depth is limited already.
        }
        if type_.base.has_index() {
            if (*this).options.generate_wasm_gc()
                && type_.ref_index().eq((*(*this).string_imports).array_i8)
                && DataRange::get_u8(data) < 16
            {
                // ~1/16th chance, fits the number of remaining alternatives (15)
                // quite well.
                Self::string_toutf8array(this, data);
                return;
            }
            Self::generate_one_of_member::<15>(this, ALTERNATIVES_INDEXED_TYPE.p(), type_, data, nullability);
            return;
        }
        let on = type_.base.generic_kind();
        match on {
            // For abstract types, sometimes generate one of their subtypes.
            generic_kind::ANY => {
                // Weighted according to the types in the module:
                // If there are D data types and F function types, the relative
                // frequencies for dataref is D, for funcref F, and for i31ref and
                // falling back to anyref 2.
                let num_data_types = vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).structs)
                    .wrapping_add(vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).arrays))
                    as u8;
                let emit_i31ref: u8 = 2;
                let fallback_to_anyref: u8 = 2;
                let mut random = (DataRange::get_u8(data) as i32
                    % (num_data_types as i32 + emit_i31ref as i32 + fallback_to_anyref as i32))
                    as u8;
                // We have to compute this first so in case generate_one_of fails
                // we will continue to fall back on an alternative that is guaranteed
                // to generate a value of the wanted type.
                // In order to know which alternative to fall back to in case
                // generate_one_of failed, the random variable is recomputed.
                if random as i32 >= num_data_types as i32 + emit_i31ref as i32 {
                    if Self::generate_one_of_member::<12>(this, ALTERNATIVES_FUNC_ANY.p(), type_, data, nullability) {
                        return;
                    }
                    random = (DataRange::get_u8(data) as i32 % (num_data_types as i32 + emit_i31ref as i32)) as u8;
                }
                if (random as usize) < vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).structs) {
                    Self::generate_ref_heap_type(this, WASM_STRUCT_REF.to_heap_type(), data, nullability);
                } else if random < num_data_types {
                    Self::generate_ref_heap_type(this, WASM_ARRAY_REF.to_heap_type(), data, nullability);
                } else {
                    Self::generate_ref_heap_type(this, WASM_I31_REF.to_heap_type(), data, nullability);
                }
                return;
            }
            generic_kind::ARRAY => {
                let fallback_to_dataref: u8 = 1;
                let mut random = rt::rem(
                    DataRange::get_u8(data) as usize,
                    vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).arrays)
                        .wrapping_add(fallback_to_dataref as usize),
                ) as u8;
                // Try generating one of the alternatives and continue to the rest of
                // the methods in case it fails.
                if random as usize >= vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).arrays) {
                    if Self::generate_one_of_member::<12>(this, ALTERNATIVES_OTHER.p(), type_, data, nullability) {
                        return;
                    }
                    random = rt::rem(
                        DataRange::get_u8(data) as usize,
                        vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).arrays),
                    ) as u8;
                }
                let index =
                    *vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::index((*this).arrays, random as usize);
                Self::generate_ref_heap_type(
                    this,
                    HeapType::index(index, SharedFlag::new(false), RefTypeKind::Array, Exactness::AnySubtype),
                    data,
                    nullability,
                );
                return;
            }
            generic_kind::STRUCT => {
                let fallback_to_dataref: u8 = 2;
                let mut random = rt::rem(
                    DataRange::get_u8(data) as usize,
                    vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).structs)
                        .wrapping_add(fallback_to_dataref as usize),
                ) as u8;
                // Try generating one of the alternatives
                // and continue to the rest of the methods in case it fails.
                if random as usize >= vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).structs) {
                    if Self::generate_one_of_member::<12>(this, ALTERNATIVES_OTHER.p(), type_, data, nullability) {
                        return;
                    }
                    random = rt::rem(
                        DataRange::get_u8(data) as usize,
                        vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).structs),
                    ) as u8;
                }
                let index =
                    *vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::index((*this).structs, random as usize);
                Self::generate_ref_heap_type(
                    this,
                    HeapType::index(index, SharedFlag::new(false), RefTypeKind::Struct, Exactness::AnySubtype),
                    data,
                    nullability,
                );
                return;
            }
            generic_kind::EQ => {
                let num_types = vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).arrays)
                    .wrapping_add(vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).structs))
                    as u8;
                let emit_i31ref: u8 = 2;
                let fallback_to_eqref: u8 = 1;
                let mut random = (DataRange::get_u8(data) as i32
                    % (num_types as i32 + emit_i31ref as i32 + fallback_to_eqref as i32))
                    as u8;
                // Try generating one of the alternatives
                // and continue to the rest of the methods in case it fails.
                if random as i32 >= num_types as i32 + emit_i31ref as i32 {
                    if Self::generate_one_of_member::<12>(this, ALTERNATIVES_OTHER.p(), type_, data, nullability) {
                        return;
                    }
                    random = (DataRange::get_u8(data) as i32 % (num_types as i32 + emit_i31ref as i32)) as u8;
                }
                if random < num_types {
                    // Using `HeapType(random)` here relies on the assumption that struct
                    // and array types come before signatures.
                    let kind: RefTypeKind = if WasmModuleBuilder::is_array_type(
                        WasmFunctionBuilder::builder((*this).builder),
                        random as u32,
                    ) {
                        RefTypeKind::Array
                    } else if WasmModuleBuilder::is_struct_type(
                        WasmFunctionBuilder::builder((*this).builder),
                        random as u32,
                    ) {
                        RefTypeKind::Struct
                    } else {
                        unreachable!()
                    };
                    Self::generate_ref_heap_type(
                        this,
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
                    Self::generate_ref_heap_type(this, WASM_I31_REF.to_heap_type(), data, nullability);
                }
                return;
            }
            generic_kind::FUNC => {
                let mut random = rt::rem(
                    DataRange::get_u8(data) as usize,
                    vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).functions).wrapping_add(1),
                ) as u32;
                // Try generating one of the alternatives
                // and continue to the rest of the methods in case it fails.
                if random as usize >= vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).functions) {
                    if Self::generate_one_of_member::<12>(this, ALTERNATIVES_FUNC_ANY.p(), type_, data, nullability) {
                        return;
                    }
                    random = rt::rem(
                        DataRange::get_u8(data) as usize,
                        vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).functions),
                    ) as u32;
                }
                let signature_index =
                    *vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::index((*this).functions, random as usize);
                Self::generate_ref_heap_type(
                    this,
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
                if DataRange::get_bool(data)
                    && Self::generate_one_of_member::<12>(this, ALTERNATIVES_OTHER.p(), type_, data, nullability)
                {
                    return;
                }
                Self::generate_value_type(this, WASM_I32.to_value_type(), data);
                WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_REF_I31);
                return;
            }
            generic_kind::EXN => {
                // TODO(manoskouk): Can we somehow come up with a nontrivial exnref?
                Self::ref_null(this, type_, data);
                if matches!(nullability, Nullability::NonNullable) {
                    WasmFunctionBuilder::emit((*this).builder, EXPR_REF_AS_NON_NULL);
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
                    let choice = DataRange::get_u8(data);
                    if choice < 25 {
                        // ~10% chance of extern.convert_any.
                        Self::generate_ref_heap_type(this, WASM_ANY_REF.to_heap_type(), data, Nullability::Nullable);
                        WasmFunctionBuilder::emit_with_prefix((*this).builder, EXPR_EXTERN_CONVERT_ANY);
                        if matches!(nullability, Nullability::NonNullable) {
                            WasmFunctionBuilder::emit((*this).builder, EXPR_REF_AS_NON_NULL);
                        }
                        return;
                    }
                    // ~80% chance of string.
                    if choice < 230 && (*this).options.generate_wasm_gc() {
                        let subchoice = (choice as i32 % 7) as u8;
                        match subchoice {
                            0 => {
                                Self::string_cast(this, data);
                                return;
                            }
                            1 => {
                                Self::string_fromcharcode(this, data);
                                return;
                            }
                            2 => {
                                Self::string_fromcodepoint(this, data);
                                return;
                            }
                            3 => {
                                Self::string_concat(this, data);
                                return;
                            }
                            4 => {
                                Self::string_substring(this, data);
                                return;
                            }
                            5 => {
                                Self::string_fromcharcodearray(this, data);
                                return;
                            }
                            6 => {
                                Self::string_fromutf8array(this, data);
                                return;
                            }
                            _ => {}
                        }
                    }
                    // ~10% chance of fallthrough.
                }
                Self::ref_null(this, type_, data);
                if matches!(nullability, Nullability::NonNullable) {
                    WasmFunctionBuilder::emit((*this).builder, EXPR_REF_AS_NON_NULL);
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
    pub unsafe fn generate_ref(this: *mut Self, data: *mut DataRange) {
        let type_ = *(TOP_TYPES.p() as *const HeapType).add(DataRange::get_u8(data) as usize % rt::len(TOP_TYPES.p()));
        Self::generate_ref_heap_type(this, type_, data, Nullability::Nullable);
    }
}

pub static TOP_TYPES: rt::Const<[HeapType; 3]> = rt::Const::new([
    HeapType { base: ValueTypeBase { bit_field: 5653 } },
    HeapType { base: ValueTypeBase { bit_field: 5189 } },
    HeapType { base: ValueTypeBase { bit_field: 6149 } },
]);

impl BodyGen {
    #[inline]
    pub unsafe fn generate_types(
        ret: *mut vector<ValueType, allocator<ValueType>>,
        this: *mut Self,
        data: *mut DataRange,
    ) {
        generate_types(
            ret,
            (*this).options,
            data,
            vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size(&raw const (*this).function_types)
                .wrapping_add(vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).structs))
                .wrapping_add(vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size((*this).arrays))
                as u32,
        );
    }

    #[inline]
    pub unsafe fn generate_value_type_vector(this: *mut Self, types: ConstVector<ValueType>, data: *mut DataRange) {
        // Maybe emit a multi-value block with the expected return type. Use a
        // non-default value to indicate block generation to avoid recursion when we
        // reach the end of the data.
        let generate_block = DataRange::get_u8(data) as i32 % 32 == 1;
        if generate_block {
            let _rec_scope = rt::scoped(GeneratorRecursionScope::new(this));
            if !Self::recursion_limit_reached(this) {
                let mut param_types = rt::room!(vector<ValueType, allocator<ValueType>>);
                Self::generate_types(&raw mut param_types, this, data);
                let _param_types = rt::guard(&raw mut param_types);
                let mut i: usize = 0;
                while i < vector::<ValueType, allocator<ValueType>>::size(&raw const param_types) {
                    TypesFixer::fixup_value_type(
                        (*this).types_fixer,
                        vector::<ValueType, allocator<ValueType>>::index_mut(&raw mut param_types, i),
                    );
                    i += 1;
                }
                Self::generate_value_type_vector(
                    this,
                    vector_of::<vector<ValueType, allocator<ValueType>>, ValueType>(&raw mut param_types)
                        .to_value_type_vector(),
                    data,
                );
                Self::any_block(
                    this,
                    vector_of::<vector<ValueType, allocator<ValueType>>, ValueType>(&raw mut param_types)
                        .to_value_type_vector(),
                    types,
                    data,
                );
                return;
            }
        }
        if types.size() == 0 {
            Self::generate_value_type(this, WASM_VOID.base.to_value_type(), data);
            return;
        }
        if types.size() == 1 {
            Self::generate_value_type(this, *types.index(0), data);
            return;
        }
        // Split the types in two halves and recursively generate each half.
        // Each half is non empty to ensure termination.
        let split_index = types.size() / 2;
        let lower_half = types.sub_vector(0, split_index);
        let upper_half = types.sub_vector(split_index, types.size());
        let mut first_range = rt::room!(DataRange);
        DataRange::split(&raw mut first_range, data);
        Self::generate_value_type_vector(this, lower_half, &raw mut first_range);
        Self::generate_value_type_vector(this, upper_half, data);
    }

    #[inline]
    pub unsafe fn generate_value_type_base(
        this: *mut Self,
        types: initializer_list<ValueTypeBase>,
        data: *mut DataRange,
    ) {
        let cast_types = vector_of_with_size::<*const ValueType, ConstVector<ValueType>>(
            types.begin() as *const ValueType,
            types.size(),
        );
        Self::generate_value_type_vector(this, cast_types, data);
    }

    #[inline]
    pub unsafe fn consume(this: *mut Self, type_: ValueType) {
        // Try to store the value in a local if there is a local with the same
        // type. TODO(14034): For reference types a local with a super type
        // would also be fine.
        let num_params = FunctionSig::parameter_count(WasmFunctionBuilder::signature((*this).builder));
        let mut local_offset: u32 = 0;
        while (local_offset as usize) < vector::<ValueType, allocator<ValueType>>::size(&raw const (*this).locals) {
            if (*vector::<ValueType, allocator<ValueType>>::index_mut(&raw mut (*this).locals, local_offset as usize))
                .eq(type_)
            {
                let local_index = local_offset.wrapping_add(num_params as u32);
                WasmFunctionBuilder::emit_with_u32_v_u32((*this).builder, EXPR_LOCAL_SET, local_index);
                return;
            }
            local_offset = local_offset.wrapping_add(1);
        }
        let mut param_index: u32 = 0;
        while (param_index as usize) < num_params {
            if FunctionSig::get_param(WasmFunctionBuilder::signature((*this).builder), param_index as usize).eq(type_) {
                WasmFunctionBuilder::emit_with_u32_v_u32((*this).builder, EXPR_LOCAL_SET, param_index);
                return;
            }
            param_index = param_index.wrapping_add(1);
        }
        // No opportunity found to use the value, so just drop it.
        WasmFunctionBuilder::emit((*this).builder, EXPR_DROP);
    }

    /// Emit code to match an arbitrary signature.
    /// TODO(11954): Add the missing reference type conversion/upcasting.
    #[inline]
    pub unsafe fn consume_and_generate(
        this: *mut Self,
        param_types: ConstVector<ValueType>,
        return_types: ConstVector<ValueType>,
        data: *mut DataRange,
    ) {
        // This numeric conversion logic consists of picking exactly one
        // index in the return values and dropping all the values that come
        // before that index. Then we convert the value from that index to the
        // wanted type. If we don't find any value we generate it.
        let primitive = |t: ValueType| match t.base.kind() {
            ValueKind::I32 | ValueKind::I64 | ValueKind::F32 | ValueKind::F64 => true,
            _ => false,
        };
        if return_types.size() == 0 || param_types.size() == 0 || !primitive(*return_types.index(0)) {
            let range = reversed::<ConstVector<ValueType>, reverse_iterator<*const ValueType>, ConstVector<ValueType>>(
                param_types,
            );
            let mut begin = range.begin();
            let end = range.end();
            while ne_2::<ValueType>(begin, end) {
                let type_ = *begin.deref();
                Self::consume(this, type_);
                reverse_iterator::<*const ValueType>::inc(&raw mut begin);
            }
            Self::generate_value_type_vector(this, return_types, data);
            return;
        }
        let mut bottom_primitives: i32 = 0;
        while param_types.size() as i32 > bottom_primitives && primitive(*param_types.index(bottom_primitives as usize))
        {
            bottom_primitives += 1;
        }
        let return_index: i32 =
            if bottom_primitives > 0 { DataRange::get_u8(data) as i32 % bottom_primitives } else { -1 };
        let mut i = param_types.size().wrapping_sub(1) as i32;
        while i > return_index {
            Self::consume(this, *param_types.index(i as usize));
            i -= 1;
        }
        let mut i = return_index;
        while i > 0 {
            Self::convert(this, *param_types.index(i as usize), *param_types.index((i - 1) as usize));
            WasmFunctionBuilder::emit_i32_const((*this).builder, 0);
            WasmFunctionBuilder::emit((*this).builder, EXPR_SELECT);
            i -= 1;
        }
        if return_index >= 0 {
            Self::convert(this, *param_types.index(0), *return_types.index(0));
            Self::generate_value_type_vector(this, return_types.add(1), data);
        } else {
            Self::generate_value_type_vector(this, return_types, data);
        }
    }

    #[inline]
    pub unsafe fn initialize_non_defaultable_locals(this: *mut Self, data: *mut DataRange) {
        let mut i: u32 = 0;
        while (i as usize) < vector::<ValueType, allocator<ValueType>>::size(&raw const (*this).locals) {
            if !(*vector::<ValueType, allocator<ValueType>>::index_mut(&raw mut (*this).locals, i as usize))
                .base
                .is_defaultable()
            {
                Self::generate_ref_heap_type(
                    this,
                    (*vector::<ValueType, allocator<ValueType>>::index_mut(&raw mut (*this).locals, i as usize))
                        .heap_type(),
                    data,
                    Nullability::NonNullable,
                );
                WasmFunctionBuilder::emit_with_u32_v_u32((*this).builder, EXPR_LOCAL_SET, i.wrapping_add(FunctionSig::parameter_count(WasmFunctionBuilder::signature((*this).builder)) as u32));
            }
            i = i.wrapping_add(1);
        }
        (*this).locals_initialized = true;
    }

    #[inline]
    pub unsafe fn recursion_limit_reached(this: *mut Self) -> bool { (*this).recursion_depth >= MAX_RECURSION_DEPTH }
}

impl rt::Destroy for BodyGen {
    #[inline(always)]
    unsafe fn destroy(this: *mut BodyGen) { BodyGen::destroy(this) }
}

rt::forward!(GeneratorRecursionScope as NewWithZone<*mut BodyGen, (), false, (), (), false>: new(gen_: *mut BodyGen) -> Self = Self::new);
rt::forward!(GeneratorRecursionScope as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleGen {
    pub zone: *mut Zone,
    pub options: WasmModuleGenerationOptions,
    pub builder: *mut WasmModuleBuilder,
    pub module_range: *mut DataRange,
    pub num_functions: i32,
    pub num_structs: i32,
    pub num_arrays: i32,
    /// This will be set to {num_functions + num_structs + num_arrays}, IOW
    /// it's the number of types that were generated intentionally up front.
    /// It does not include types that were added on demand later, e.g. for
    /// imports, blocks, and exceptions.
    /// Notably, all signatures up to this index are used by at least one function.
    pub num_types: i32,
    pub imports: *mut vector<ExportData, allocator<ExportData>>,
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
        zone: *mut Zone,
        options: WasmModuleGenerationOptions,
        fn_: *mut WasmModuleBuilder,
        module_range: *mut DataRange,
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
            imports: std::ptr::null_mut::<vector<ExportData, allocator<ExportData>>>(),
        }
    }

    /// Generates and adds random number of memories.
    #[inline]
    pub unsafe fn generate_random_memories(this: *mut Self) {
        let num_memories: i32 = 1 + DataRange::get_u8((*this).module_range) as i32 % MAX_MEMORIES;
        for _ in 0..num_memories {
            let random_byte = DataRange::get_u8((*this).module_range);
            let mem64 = (random_byte & 1) != 0;
            let has_maximum = (random_byte & 2) != 0;
            const { assert!(V8_MAX_WASM_MEMORY64_PAGES <= MAX_UINT32 as usize) };
            let max_supported_pages: u32 = if mem64 { max_mem64_pages() } else { max_mem32_pages() };
            let mut min_pages = DataRange::get_u8((*this).module_range) as u32;
            if min_pages >= 128 {
                // With a 50% chance, choose a very small number of pages.
                // This allows the differential fuzzing to compare the entire memory
                // ranges without decreasing the performance of the fuzzing too much.
                min_pages = min_pages % 10 + 1;
            } else if min_pages == 127 {
                // With a 1/256 chance, choose a potentially very large number of pages.
                min_pages = rt::rem(
                    DataRange::get_pseudo_random::<4>((*this).module_range),
                    max_supported_pages.wrapping_add(1),
                );
            }
            if has_maximum {
                let max_pages = min_pages
                    .max(rt::rem(DataRange::get_u32((*this).module_range), max_supported_pages.wrapping_add(1)));
                if mem64 {
                    WasmModuleBuilder::add_memory64_with_max_pages((*this).builder, min_pages, max_pages);
                } else {
                    WasmModuleBuilder::add_memory_with_max_pages((*this).builder, min_pages, max_pages);
                }
            } else if mem64 {
                WasmModuleBuilder::add_memory64((*this).builder, min_pages);
            } else {
                WasmModuleBuilder::add_memory((*this).builder, min_pages);
            }
        }
    }

    /// Puts the types into random recursive groups.
    #[inline]
    pub unsafe fn generate_random_recursive_groups(ret: *mut MapU8, this: *mut Self) {
        // (Type_index -> end of explicit rec group).
        MapU8::construct(ret);
        let _explicit_rec_groups = rt::guard(ret);
        // Exclude types that have already been defined. They should be in
        // legacy/singleton recgroups.
        let mut current_type_index = WasmModuleBuilder::num_types((*this).builder) as u8;
        while (current_type_index as i32) < (*this).num_types {
            // First, pick a random start for the next group. We allow it to be
            // beyond the end of types (i.e., we add no further recursive groups).
            // Recgroups are more interesting than non-recgroups, so in 50% of cases
            // we want a recgroup to start right away.
            let mut diceroll = DataRange::get_u8((*this).module_range);
            let group_start: u8 = if diceroll < 128 {
                current_type_index
            } else {
                (rt::rem(diceroll as i32, (*this).num_types.wrapping_sub(current_type_index as i32).wrapping_add(1))
                    as u8)
                    .wrapping_add(current_type_index)
            };
            current_type_index = group_start;
            if (group_start as i32) < (*this).num_types {
                // If we did not reach the end of the types, pick a random group size.
                // We generate rather few types, and recgroups with some number of
                // types in them are more interesting, so in 50% of cases we want the
                // recgroup to extend all the way to the end.
                diceroll = DataRange::get_u8((*this).module_range);
                let group_size: u8 = if diceroll < 128 {
                    ((*this).num_types as u8).wrapping_sub(group_start)
                } else {
                    rt::rem(diceroll as i32, (*this).num_types.wrapping_sub(group_start as i32)).wrapping_add(1) as u8
                };
                let mut i = group_start;
                while (i as i32) < group_start as i32 + group_size as i32 {
                    MapU8::emplace::<*mut u8, *mut i32, TreeNodeU8, *mut u8, i32, ()>(
                        ret,
                        &raw mut i,
                        &mut (group_start as i32 + group_size as i32 - 1),
                    );
                    i = i.wrapping_add(1);
                }
                WasmModuleBuilder::add_recursive_type_group((*this).builder, group_start as u32, group_size as u32);
                current_type_index = current_type_index.wrapping_add(group_size);
            }
        }
        core::mem::forget(_explicit_rec_groups);
    }

    /// Generates and adds random struct types.
    #[inline]
    pub unsafe fn generate_random_structs(
        this: *mut Self,
        explicit_rec_groups: *const MapU8,
        struct_types: *mut vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>,
    ) {
        let mut current_type_index = WasmModuleBuilder::num_types((*this).builder) as u8;
        let last_struct_type_index = current_type_index.wrapping_add((*this).num_structs as u8);
        let mut is_descriptor_for = NO_TYPE;
        let mut parent_descriptor = NO_TYPE;
        while current_type_index < last_struct_type_index {
            let is_descriptor = !is_descriptor_for.eq(NO_TYPE);
            let mut next_parent_descriptor = NO_TYPE;
            let rec_group = MapU8::find_2(explicit_rec_groups, &raw const current_type_index);
            let current_rec_group_end: u8 =
                if map::ne_tree_const_iterator::<u8, u8, TreeNodeU8>(rec_group, MapU8::end_3(explicit_rec_groups)) {
                    (*MapConstIteratorU8::arrow(&raw const rec_group)).second
                } else {
                    current_type_index
                };
            // Be frugal: only consume one byte of randomness for multiple decisions.
            // We only use two bits for the number of fields (so technically we
            // won't even reach 4 fields in one go, but subtypes will).
            const { assert!(MAX_STRUCT_FIELDS <= 4) };
            let config = DataRange::get_u8((*this).module_range);
            let mut is_final = (config & 3) == 0; // Bits 0-1
            let have_supertype = (config & 4) != 0; // Bit 2
            let mut have_descriptor = (config & 8) != 0; // Bit 3
            let mut num_fields = ((config as i32 >> 4) & 3) as u8; // Bits 4-5
            let mut maybe_supertype = ((config as i32 >> 6) & 3) as u8; // Bits 6-7
            let mut supertype = NO_SUPER_TYPE;
            let existing_struct_types =
                vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size(struct_types) as u32;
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
                is_final = (*WasmModuleBuilder::get_type_unsafe((*this).builder, is_descriptor_for)).is_final;
            } else if existing_struct_types > 0 && have_supertype {
                supertype = *vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::index_mut(
                    struct_types,
                    (maybe_supertype as u32 % existing_struct_types) as usize,
                );
                // A non-descriptor type can't inherit from a descriptor. Fix that
                // if necessary by going back. Due to the way we generate descriptor
                // types here, we know that there's always a non-descriptor right
                // before a descriptor.
                if TypeDefinition::is_descriptor(WasmModuleBuilder::get_type_unsafe((*this).builder, supertype)) {
                    maybe_supertype = maybe_supertype.wrapping_sub(1);
                    supertype = *vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::index_mut(
                        struct_types,
                        (maybe_supertype as u32 % existing_struct_types) as usize,
                    );
                }
                // If the chosen supertype is final, it can't be a supertype.
                if (*WasmModuleBuilder::get_type_unsafe((*this).builder, supertype)).is_final {
                    supertype = NO_SUPER_TYPE;
                }
            }
            // Can't have a descriptor if this is the last type in the recgroup or
            // the last struct type, or if the chosen supertype has no descriptor.
            let can_have_descriptor = V8_FLAGS.wasm_custom_descriptors.to_bool()
                && current_type_index != current_rec_group_end
                && (current_type_index as i32) < last_struct_type_index as i32 - 1
                && (supertype.eq(NO_SUPER_TYPE)
                    || TypeDefinition::has_descriptor(WasmModuleBuilder::get_type_unsafe((*this).builder, supertype)));
            have_descriptor = have_descriptor && can_have_descriptor;
            'once: {
                if supertype.eq(NO_SUPER_TYPE) {
                    break 'once;
                }
                let supertype_def =
                    WasmModuleBuilder::get_type_unsafe((*this).builder, supertype) as *const TypeDefinition;
                // If the chosen supertype has a descriptor, this type must have one
                // too, otherwise that can't be the supertype.
                if TypeDefinition::has_descriptor(supertype_def) {
                    if can_have_descriptor {
                        have_descriptor = true;
                        // We'll generate the descriptor in the next loop iteration.
                        next_parent_descriptor = (*supertype_def).descriptor;
                    } else {
                        supertype = NO_SUPER_TYPE;
                        break 'once;
                    }
                }
                num_fields = num_fields.wrapping_add(StructTypeBase::field_count(
                    WasmModuleBuilder::get_struct_type_module_type_index((*this).builder, supertype)
                        as *const StructTypeBase,
                ) as u8);
            }
            // TODO(42204563): Add support for shared structs.
            let mut struct_builder = BuilderImpl::<StructType, ValueType, Zone>::new(
                (*this).zone,
                num_fields as u32,
                is_descriptor,
                SharedFlag::new(false),
            );
            // Add all fields from super type.
            let mut field_index: u32 = 0;
            if !supertype.eq(NO_SUPER_TYPE) {
                let parent = WasmModuleBuilder::get_struct_type_module_type_index((*this).builder, supertype);
                while field_index < StructTypeBase::field_count(parent as *const StructTypeBase) {
                    // TODO(14034): This could also be any sub type of the supertype's
                    // element type.
                    BuilderImpl::<StructType, ValueType, Zone>::add_field(
                        &raw mut struct_builder,
                        StructType::field(parent, field_index),
                        StructTypeBase::mutability(parent as *const StructTypeBase, field_index),
                        0,
                    );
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
                    (*this).options,
                    (*this).module_range,
                    (current_rec_group_end as u32).wrapping_add(1),
                    max_non_nullable_type as u32,
                    IncludeNumericTypes::IncludeNumericTypes,
                    IncludePackedTypes::IncludePackedTypes,
                    IncludeAllGenerics::ExcludeSomeGenerics,
                    IncludeS128::IncludeS128,
                );
                let mutability = DataRange::get_bool((*this).module_range);
                BuilderImpl::<StructType, ValueType, Zone>::add_field(&raw mut struct_builder, type_, mutability, 0);
                field_index += 1;
            }
            let struct_fuz = BuilderImpl::<StructType, ValueType, Zone>::build(
                &raw mut struct_builder,
                ComputeOffsets::ComputeOffsets,
            );
            let index = WasmModuleBuilder::add_struct_type((*this).builder, struct_fuz, is_final, supertype);
            vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::push_back_copy(struct_types, index);
            if have_descriptor {
                (*WasmModuleBuilder::get_type_unsafe((*this).builder, index)).descriptor =
                    ModuleTypeIndex { base: TypeIndex { index: index.base.index.wrapping_add(1) } };
            }
            if is_descriptor {
                (*WasmModuleBuilder::get_type_unsafe((*this).builder, index)).describes = is_descriptor_for;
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
        this: *mut Self,
        explicit_rec_groups: *const MapU8,
        array_types: *mut vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>,
    ) {
        let first_array_type_index = WasmModuleBuilder::num_types((*this).builder) as u32;
        let mut current_type_index = first_array_type_index as u8;
        while (current_type_index as i32) < (*this).num_structs.wrapping_add((*this).num_arrays) {
            let rec_group = MapU8::find_2(explicit_rec_groups, &raw const current_type_index);
            let current_rec_group_end: u8 =
                if map::ne_tree_const_iterator::<u8, u8, TreeNodeU8>(rec_group, MapU8::end_3(explicit_rec_groups)) {
                    (*MapConstIteratorU8::arrow(&raw const rec_group)).second
                } else {
                    current_type_index
                };
            let mut type_ = get_value_type_helper(
                (*this).options,
                (*this).module_range,
                (current_rec_group_end as u32).wrapping_add(1),
                current_type_index as u32,
                IncludeNumericTypes::IncludeNumericTypes,
                IncludePackedTypes::IncludePackedTypes,
                IncludeAllGenerics::ExcludeSomeGenerics,
                IncludeS128::IncludeS128,
            );
            let mut supertype = NO_SUPER_TYPE;
            if current_type_index as u32 > first_array_type_index && DataRange::get_bool((*this).module_range) {
                // Do not include the default array types, because they are final.
                let existing_array_types = current_type_index.wrapping_sub(first_array_type_index as u8);
                supertype = ModuleTypeIndex {
                    base: TypeIndex {
                        index: first_array_type_index.wrapping_add(rt::rem(
                            DataRange::get_u8((*this).module_range) as i32,
                            existing_array_types as i32,
                        ) as u32),
                    },
                };
                // TODO(14034): This could also be any sub type of the supertype's
                // element type.
                type_ =
                    (*WasmModuleBuilder::get_array_type_module_type_index((*this).builder, supertype)).element_type();
            }
            let array_fuz = Zone::make::<ArrayType>((*this).zone, ArrayType::new(type_, true, SharedFlag::new(false)));
            // TODO(14034): Generate some final types too.
            let index = WasmModuleBuilder::add_array_type((*this).builder, array_fuz, false, supertype);
            vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::push_back_copy(array_types, index);
            current_type_index = current_type_index.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn generate_sig(this: *mut Self, sig_kind: SigKind, num_types: i32) -> *mut FunctionSig {
        // Generate enough parameters to spill some to the stack.
        let num_params = DataRange::get_u8((*this).module_range) as i32 % (MAX_PARAMETERS + 1);
        let num_returns: i32 = if matches!(sig_kind, SigKind::FunctionSig) {
            DataRange::get_u8((*this).module_range) as i32 % (MAX_RETURNS + 1)
        } else {
            0
        };
        let mut builder =
            SignatureBuilder::<FunctionSig, ValueType>::new((*this).zone, num_returns as usize, num_params as usize);
        for _ in 0..num_returns {
            SignatureBuilder::<FunctionSig, ValueType>::add_return(
                &raw mut builder,
                get_value_type((*this).options, (*this).module_range, num_types as u32),
            );
        }
        for _ in 0..num_params {
            SignatureBuilder::<FunctionSig, ValueType>::add_param(
                &raw mut builder,
                get_value_type((*this).options, (*this).module_range, num_types as u32),
            );
        }
        SignatureBuilder::<FunctionSig, ValueType>::get(&raw const builder)
    }

    /// Creates and adds random function signatures.
    #[inline]
    pub unsafe fn generate_random_function_sigs(
        this: *mut Self,
        explicit_rec_groups: *const MapU8,
        function_signatures: *mut vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>,
        is_final: bool,
        reference_existing_types: bool,
    ) {
        // Recursive groups consist of recursive types that came with the wasm_gc
        // proposal.
        let mut current_type_index = WasmModuleBuilder::num_types((*this).builder) as u8;
        while (current_type_index as i32) < (*this).num_types {
            let rec_group = MapU8::find_2(explicit_rec_groups, &raw const current_type_index);
            let current_rec_group_end: u8 =
                if map::ne_tree_const_iterator::<u8, u8, TreeNodeU8>(rec_group, MapU8::end_3(explicit_rec_groups)) {
                    (*MapConstIteratorU8::arrow(&raw const rec_group)).second
                } else {
                    current_type_index
                };
            let sig = Self::generate_sig(
                this,
                SigKind::FunctionSig,
                if reference_existing_types { current_rec_group_end as i32 + 1 } else { 0 },
            );
            let signature_index = WasmModuleBuilder::force_add_signature((*this).builder, sig, is_final, NO_SUPER_TYPE);
            vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::push_back_copy(function_signatures, signature_index);
            current_type_index = current_type_index.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn generate_random_exceptions(this: *mut Self, num_exceptions: i32) {
        for _ in 0..num_exceptions {
            let sig = Self::generate_sig(this, SigKind::ExceptionSig, (*this).num_types);
            WasmModuleBuilder::add_tag((*this).builder, sig);
        }
    }

    #[inline]
    pub unsafe fn add_imported_functions(this: *mut Self, imports: *mut vector<ExportData, allocator<ExportData>>) {
        let is_final = true;
        for import in rt::each(
            vector::<ExportData, allocator<ExportData>>::begin_mut(imports).__i,
            vector::<ExportData, allocator<ExportData>>::end_mut(imports).__i,
        ) {
            (*import).sig_index =
                WasmModuleBuilder::force_add_signature((*this).builder, (*import).sig, is_final, NO_SUPER_TYPE);
            let mut encoding = ImportEncoding::Regular;
            if V8_FLAGS.wasm_compact_imports.to_bool() {
                match DataRange::get_u8((*this).module_range) as i32 % 3 {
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
            let index = WasmModuleBuilder::add_import_function_sig(
                (*this).builder,
                string::to_string_view(&raw const (*import).name),
                (*import).sig,
                string::to_string_view(&raw const (*import).module_name),
                /* force_new_sig= */ false,
                encoding,
            );
            (*import).index = index;
        }
        (*this).imports = imports;
    }

    /// Adds the "wasm:js-string" imports to the module.
    #[inline]
    pub unsafe fn add_imported_string_imports(this: *mut Self) -> StringImports {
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
        let sig_e_r = WasmModuleBuilder::force_add_signature((*this).builder, SIG_E_R.p(), IS_FINAL, NO_SUPER_TYPE);
        let sig_i_r = WasmModuleBuilder::force_add_signature((*this).builder, SIG_I_R.p(), IS_FINAL, NO_SUPER_TYPE);
        let sig_e_i = WasmModuleBuilder::force_add_signature((*this).builder, SIG_E_I.p(), IS_FINAL, NO_SUPER_TYPE);
        let sig_i_ri = WasmModuleBuilder::force_add_signature((*this).builder, SIG_I_RI.p(), IS_FINAL, NO_SUPER_TYPE);
        let sig_e_rr = WasmModuleBuilder::force_add_signature((*this).builder, SIG_E_RR.p(), IS_FINAL, NO_SUPER_TYPE);
        let sig_e_rii = WasmModuleBuilder::force_add_signature((*this).builder, SIG_E_RII.p(), IS_FINAL, NO_SUPER_TYPE);
        let sig_i_rr = WasmModuleBuilder::force_add_signature((*this).builder, SIG_I_RR.p(), IS_FINAL, NO_SUPER_TYPE);
        let sig_from_a16 =
            WasmModuleBuilder::force_add_signature((*this).builder, SIG_FROM_A16.p(), IS_FINAL, NO_SUPER_TYPE);
        let sig_into_a16 =
            WasmModuleBuilder::force_add_signature((*this).builder, SIG_INTO_A16.p(), IS_FINAL, NO_SUPER_TYPE);
        let sig_into_a8 =
            WasmModuleBuilder::force_add_signature((*this).builder, SIG_INTO_A8.p(), IS_FINAL, NO_SUPER_TYPE);
        let sig_to_a8 = WasmModuleBuilder::force_add_signature((*this).builder, SIG_TO_A8.p(), IS_FINAL, NO_SUPER_TYPE);
        let sig_from_a8 =
            WasmModuleBuilder::force_add_signature((*this).builder, SIG_FROM_A8.p(), IS_FINAL, NO_SUPER_TYPE);
        let compact_mode = if V8_FLAGS.wasm_compact_imports.to_bool() {
            DataRange::get_u8((*this).module_range) as i32 % 4
        } else {
            4i32
        } as u8;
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
        strings.cast = WasmModuleBuilder::add_import(
            (*this).builder,
            string_view::of(c"cast"),
            sig_e_r,
            *JS_STRING.p(),
            pick_encoding(false),
        );
        strings.test = WasmModuleBuilder::add_import(
            (*this).builder,
            string_view::of(c"test"),
            sig_i_r,
            *JS_STRING.p(),
            pick_encoding(false),
        );
        strings.length = WasmModuleBuilder::add_import(
            (*this).builder,
            string_view::of(c"length"),
            sig_i_r,
            *JS_STRING.p(),
            pick_encoding(false),
        );
        strings.from_char_code = WasmModuleBuilder::add_import(
            (*this).builder,
            string_view::of(c"fromCharCode"),
            sig_e_i,
            *JS_STRING.p(),
            pick_encoding(true),
        );
        strings.from_code_point = WasmModuleBuilder::add_import(
            (*this).builder,
            string_view::of(c"fromCodePoint"),
            sig_e_i,
            *JS_STRING.p(),
            pick_encoding(true),
        );
        strings.char_code_at = WasmModuleBuilder::add_import(
            (*this).builder,
            string_view::of(c"charCodeAt"),
            sig_i_ri,
            *JS_STRING.p(),
            pick_encoding(true),
        );
        strings.code_point_at = WasmModuleBuilder::add_import(
            (*this).builder,
            string_view::of(c"codePointAt"),
            sig_i_ri,
            *JS_STRING.p(),
            pick_encoding(true),
        );
        strings.concat = WasmModuleBuilder::add_import(
            (*this).builder,
            string_view::of(c"concat"),
            sig_e_rr,
            *JS_STRING.p(),
            pick_encoding(false),
        );
        strings.substring = WasmModuleBuilder::add_import(
            (*this).builder,
            string_view::of(c"substring"),
            sig_e_rii,
            *JS_STRING.p(),
            pick_encoding(false),
        );
        strings.equals = WasmModuleBuilder::add_import(
            (*this).builder,
            string_view::of(c"equals"),
            sig_i_rr,
            *JS_STRING.p(),
            pick_encoding(true),
        );
        strings.compare = WasmModuleBuilder::add_import(
            (*this).builder,
            string_view::of(c"compare"),
            sig_i_rr,
            *JS_STRING.p(),
            pick_encoding(true),
        );
        strings.from_char_code_array = WasmModuleBuilder::add_import(
            (*this).builder,
            string_view::of(c"fromCharCodeArray"),
            sig_from_a16,
            *JS_STRING.p(),
            pick_encoding(false),
        );
        strings.into_char_code_array = WasmModuleBuilder::add_import(
            (*this).builder,
            string_view::of(c"intoCharCodeArray"),
            sig_into_a16,
            *JS_STRING.p(),
            pick_encoding(false),
        );
        strings.measure_string_as_utf8 = WasmModuleBuilder::add_import(
            (*this).builder,
            string_view::of(c"measureStringAsUTF8"),
            sig_i_r,
            *TEXT_ENCODER.p(),
            pick_encoding(false),
        );
        strings.encode_string_into_utf8_array = WasmModuleBuilder::add_import(
            (*this).builder,
            string_view::of(c"encodeStringIntoUTF8Array"),
            sig_into_a8,
            *TEXT_ENCODER.p(),
            pick_encoding(false),
        );
        strings.encode_string_to_utf8_array = WasmModuleBuilder::add_import(
            (*this).builder,
            string_view::of(c"encodeStringToUTF8Array"),
            sig_to_a8,
            *TEXT_ENCODER.p(),
            pick_encoding(false),
        );
        strings.decode_string_from_utf8_array = WasmModuleBuilder::add_import(
            (*this).builder,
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
    rt::Const::new(FunctionSig { return_count: 1, parameter_count: 1, reps: REPS_E_I.p() as *const ValueType });

pub static SIG_E_R: rt::Const<FunctionSig> =
    rt::Const::new(FunctionSig { return_count: 1, parameter_count: 1, reps: REPS_E_RR.p() as *const ValueType });

pub static SIG_E_RR: rt::Const<FunctionSig> =
    rt::Const::new(FunctionSig { return_count: 1, parameter_count: 2, reps: REPS_E_RR.p() as *const ValueType });

pub static SIG_E_RII: rt::Const<FunctionSig> =
    rt::Const::new(FunctionSig { return_count: 1, parameter_count: 3, reps: REPS_E_RII.p() as *const ValueType });

pub static SIG_I_R: rt::Const<FunctionSig> =
    rt::Const::new(FunctionSig { return_count: 1, parameter_count: 1, reps: REPS_I_RI.p() as *const ValueType });

pub static SIG_I_RI: rt::Const<FunctionSig> =
    rt::Const::new(FunctionSig { return_count: 1, parameter_count: 2, reps: REPS_I_RI.p() as *const ValueType });

pub static SIG_I_RR: rt::Const<FunctionSig> =
    rt::Const::new(FunctionSig { return_count: 1, parameter_count: 2, reps: REPS_I_RR.p() as *const ValueType });

pub static SIG_FROM_A16: rt::Const<FunctionSig> =
    rt::Const::new(FunctionSig { return_count: 1, parameter_count: 3, reps: REPS_FROM_A16.p() as *const ValueType });

pub static SIG_FROM_A8: rt::Const<FunctionSig> =
    rt::Const::new(FunctionSig { return_count: 1, parameter_count: 3, reps: REPS_FROM_A8.p() as *const ValueType });

pub static SIG_INTO_A16: rt::Const<FunctionSig> =
    rt::Const::new(FunctionSig { return_count: 1, parameter_count: 3, reps: REPS_INTO_A16.p() as *const ValueType });

pub static SIG_INTO_A8: rt::Const<FunctionSig> =
    rt::Const::new(FunctionSig { return_count: 1, parameter_count: 3, reps: REPS_INTO_A8.p() as *const ValueType });

pub static SIG_TO_A8: rt::Const<FunctionSig> =
    rt::Const::new(FunctionSig { return_count: 1, parameter_count: 1, reps: REPS_TO_A8.p() as *const ValueType });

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
    pub unsafe fn fixup_type_definitions(this: *mut Self, fixer: *mut TypesFixer) {
        TypesFixer::init(fixer, (*this).builder);
        let num_types = WasmModuleBuilder::num_types((*this).builder) as u32;
        for i in 0..num_types {
            TypesFixer::fixup_typedef(
                fixer,
                WasmModuleBuilder::get_type_unsafe((*this).builder, ModuleTypeIndex { base: TypeIndex { index: i } }),
            );
        }
    }

    /// Creates and adds random tables.
    #[inline]
    pub unsafe fn generate_random_tables(
        this: *mut Self,
        array_types: *const vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>,
        struct_types: *const vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>,
        types_fixer: *const TypesFixer,
    ) {
        let num_tables = DataRange::get_u8((*this).module_range) as i32 % MAX_TABLES + 1;
        let mut are_table64 = DataRange::get_u8((*this).module_range) as i32;
        const { assert!(MAX_TABLES <= 8, "Too many tables. Use more random bits to choose their address type.") };
        let max_table_size = self::max_table_size();
        for i in 0..num_tables {
            let min_size = if i == 0 {
                (*this).num_functions
            } else {
                rt::rem(DataRange::get_u8((*this).module_range) as i32, max_table_size)
            } as u32;
            let max_size: u32 =
                rt::rem(DataRange::get_u8((*this).module_range) as u32, (max_table_size as u32).wrapping_sub(min_size))
                    .wrapping_add(min_size);
            // Table 0 is always funcref. This guarantees that
            // - call_indirect has at least one funcref table to work with,
            // - we have a place to reference all functions in the program, so they
            //   count as "declared" for ref.func.
            let force_funcref = i == 0;
            let mut type_: ValueType = if force_funcref {
                WASM_FUNC_REF.base.to_value_type()
            } else {
                get_value_type_helper(
                    (*this).options,
                    (*this).module_range,
                    (*this).num_types as u32,
                    (*this).num_types as u32,
                    IncludeNumericTypes::ExcludeNumericTypes,
                    IncludePackedTypes::ExcludePackedTypes,
                    IncludeAllGenerics::IncludeAllGenerics,
                    IncludeS128::IncludeS128,
                )
            };
            TypesFixer::fixup_value_type(types_fixer, &raw mut type_);
            let use_initializer = !type_.base.is_defaultable() || DataRange::get_bool((*this).module_range);
            let use_table64 = (are_table64 & 1) != 0;
            are_table64 >>= 1;
            let address_type: AddressType = if use_table64 { AddressType::I64 } else { AddressType::I32 };
            let table_index: u32 = if use_initializer {
                WasmModuleBuilder::add_table_with_max_size_wasm_init_expr(
                    (*this).builder,
                    type_,
                    min_size,
                    max_size,
                    generate_init_expr(
                        (*this).zone,
                        (*this).module_range,
                        (*this).builder,
                        type_,
                        struct_types,
                        array_types,
                        0,
                    ),
                    address_type,
                )
            } else {
                WasmModuleBuilder::add_table_with_max_size((*this).builder, type_, min_size, max_size, address_type)
            };
            if type_.base.is_reference_to(generic_kind::FUNC) {
                // For function tables, initialize them with functions from the program.
                // Currently, the fuzzer assumes that every funcref/(ref func) table
                // contains the functions in the program in the order they are defined.
                // TODO(11954): Consider generalizing this.
                let init_expr: WasmInitExpr = if WasmModuleBuilder::is_table64((*this).builder, table_index) {
                    WasmInitExpr::from_isize(0)
                } else {
                    WasmInitExpr::new(0)
                };
                rt::local!(
                    segment = WasmModuleBuilderWasmElemSegment::construct((*this).zone, type_, table_index, init_expr)
                );
                for entry_index in 0..min_size as i32 {
                    ZoneVector::<WasmElemSegmentEntry>::emplace_back_entry_kind(
                        &raw mut (*segment).entries,
                        &mut WasmElemSegmentEntryKind::RefFuncEntry,
                        &mut WasmModuleBuilder::num_imported_functions((*this).builder)
                            .wrapping_add(rt::rem(entry_index, (*this).num_functions)),
                    );
                }
                {
                    rt::local!(t, WasmModuleBuilderWasmElemSegment);
                    WasmModuleBuilder::add_element_segment((*this).builder, {
                        WasmModuleBuilderWasmElemSegment::construct_move(t, segment);
                        t
                    });
                }
            }
        }
    }

    /// Creates and adds random globals.
    #[inline]
    pub unsafe fn generate_random_globals(
        ret: *mut TupleValueTypeVector,
        this: *mut Self,
        array_types: *const vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>,
        struct_types: *const vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>,
        types_fixer: *const TypesFixer,
    ) {
        let num_globals = DataRange::get_u8((*this).module_range) as i32 % (MAX_GLOBALS + 1);
        rt::scoped!(vector<ValueType, allocator<ValueType>>, globals = vector::<ValueType, allocator<ValueType>>::new());
        rt::scoped!(vector<u8, allocator<u8>>, mutable_globals = vector::<u8, allocator<u8>>::new());
        vector::<ValueType, allocator<ValueType>>::reserve(&raw mut globals, num_globals as usize);
        vector::<u8, allocator<u8>>::reserve_4(&raw mut mutable_globals, num_globals as usize);
        for i in 0..num_globals {
            let mut type_ = get_value_type((*this).options, (*this).module_range, (*this).num_types as u32);
            TypesFixer::fixup_value_type(types_fixer, &raw mut type_);
            // 1/8 of globals are immutable.
            let mutability = DataRange::get_u8((*this).module_range) as i32 % 8 != 0;
            WasmModuleBuilder::add_global(
                (*this).builder,
                type_,
                mutability,
                generate_init_expr(
                    (*this).zone,
                    (*this).module_range,
                    (*this).builder,
                    type_,
                    struct_types,
                    array_types,
                    0,
                ),
            );
            vector::<ValueType, allocator<ValueType>>::push_back_copy(&raw mut globals, type_);
            if mutability {
                vector::<u8, allocator<u8>>::push_back_move_3(&raw mut mutable_globals, i as u8);
            }
        }
        *ret = TupleValueTypeVector::new(&raw mut globals, &raw mut mutable_globals);
    }
}

pub unsafe fn generate_struct_new_init_expr(
    zone: *mut Zone,
    range: *mut DataRange,
    builder: *mut WasmModuleBuilder,
    index: ModuleTypeIndex,
    structs: *const vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>,
    arrays: *const vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>,
    recursion_depth: u32,
) -> WasmInitExpr {
    let struct_type = WasmModuleBuilder::get_struct_type_module_type_index(builder, index);
    let use_new_default = all_of_value_type(
        StructType::fields(struct_type).begin(),
        StructType::fields(struct_type).end(),
        |type_: ValueType| type_.base.is_defaultable(),
    ) && DataRange::get_bool(range);
    if use_new_default {
        let struct_def = WasmModuleBuilder::get_type_unsafe(builder, index) as *const TypeDefinition;
        if TypeDefinition::has_descriptor(struct_def) {
            let type_ =
                ValueType::ref_module_type_index((*struct_def).descriptor, SharedFlag::new(false), RefTypeKind::Struct)
                    .as_exact(Exactness::Exact);
            let descriptor =
                generate_init_expr(zone, range, builder, type_, structs, arrays, recursion_depth.wrapping_add(1));
            return WasmInitExpr::struct_new_default_desc(zone, index, descriptor);
        }
        WasmInitExpr::struct_new_default(index)
    } else {
        let elements = Zone::make::<ZoneVector<WasmInitExpr>>(zone, ZoneVector::<WasmInitExpr>::new(zone));
        let field_count = StructTypeBase::field_count(struct_type as *const StructTypeBase) as i32;
        for field_index in 0..field_count {
            ZoneVector::<WasmInitExpr>::push_back(
                elements,
                &mut generate_init_expr(
                    zone,
                    range,
                    builder,
                    StructType::field(struct_type, field_index as u32),
                    structs,
                    arrays,
                    recursion_depth.wrapping_add(1),
                ),
            );
        }
        let struct_def = WasmModuleBuilder::get_type_unsafe(builder, index) as *const TypeDefinition;
        if TypeDefinition::has_descriptor(struct_def) {
            let type_ =
                ValueType::ref_module_type_index((*struct_def).descriptor, SharedFlag::new(false), RefTypeKind::Struct)
                    .as_exact(Exactness::Exact);
            ZoneVector::<WasmInitExpr>::push_back(
                elements,
                &mut generate_init_expr(zone, range, builder, type_, structs, arrays, recursion_depth.wrapping_add(1)),
            );
            return WasmInitExpr::struct_new_desc(index, elements);
        }
        WasmInitExpr::struct_new(index, elements)
    }
}

pub unsafe fn generate_array_init_expr(
    zone: *mut Zone,
    range: *mut DataRange,
    builder: *mut WasmModuleBuilder,
    index: ModuleTypeIndex,
    structs: *const vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>,
    arrays: *const vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>,
    recursion_depth: u32,
) -> WasmInitExpr {
    let max_array_length: i32 = 20;
    let choice = (DataRange::get_u8(range) as i32 % 3) as u8;
    let element_type = (*WasmModuleBuilder::get_array_type_module_type_index(builder, index)).element_type();
    if choice == 0 {
        let mut element_count = (DataRange::get_u8(range) as i32 % max_array_length) as usize;
        if !element_type.base.is_defaultable() {
            // If the element type is not defaultable, limit the size to 0 or 1
            // to prevent having to create too many such elements on the value
            // stack. (With multiple non-nullable references, this can explode
            // in size very quickly.)
            element_count %= 2;
        }
        let elements = Zone::make::<ZoneVector<WasmInitExpr>>(zone, ZoneVector::<WasmInitExpr>::new(zone));
        for _ in 0..element_count {
            ZoneVector::<WasmInitExpr>::push_back(
                elements,
                &mut generate_init_expr(
                    zone,
                    range,
                    builder,
                    element_type,
                    structs,
                    arrays,
                    recursion_depth.wrapping_add(1),
                ),
            );
        }
        WasmInitExpr::array_new_fixed(index, elements)
    } else if choice == 1 || !element_type.base.is_defaultable() {
        // TODO(14034): Add other int expressions to length (same below).
        let length = WasmInitExpr::new(DataRange::get_u8(range) as i32 % max_array_length);
        let init =
            generate_init_expr(zone, range, builder, element_type, structs, arrays, recursion_depth.wrapping_add(1));
        WasmInitExpr::array_new(zone, index, init, length)
    } else {
        let length = WasmInitExpr::new(DataRange::get_u8(range) as i32 % max_array_length);
        WasmInitExpr::array_new_default(zone, index, length)
    }
}

pub unsafe fn generate_init_expr(
    zone: *mut Zone,
    range: *mut DataRange,
    builder: *mut WasmModuleBuilder,
    type_: ValueType,
    structs: *const vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>,
    arrays: *const vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>,
    recursion_depth: u32,
) -> WasmInitExpr {
    let on = type_.base.kind();
    match on {
        ValueKind::I8 | ValueKind::I16 | ValueKind::I32 => {
            if DataRange::size(range) == 0 || recursion_depth >= MAX_RECURSION_DEPTH {
                return WasmInitExpr::new(0);
            }
            // 50% to generate a constant, 50% to generate a binary operator.
            let choice = (DataRange::get_u8(range) as i32 % 6) as u8;
            match choice {
                0 | 1 | 2 => {
                    if choice as i32 % 2 == 0 && WasmModuleBuilder::num_globals(builder) != 0 {
                        // Search for a matching global to emit a global.get.
                        let num_globals = WasmModuleBuilder::num_globals(builder);
                        let start_index: i32 = rt::rem(DataRange::get_u8(range) as i32, num_globals);
                        for i in 0..num_globals {
                            let index = start_index.wrapping_add(i) % num_globals;
                            if WasmModuleBuilder::get_global_type(builder, index as u32).eq(type_)
                                && !WasmModuleBuilder::is_mutable_global(builder, index as u32)
                            {
                                return WasmInitExpr::global_get(index as u32);
                            }
                        }
                        // Fall back to constant if no matching global was found.
                    }
                    WasmInitExpr::new(DataRange::get_pseudo_random_i32::<4>(range))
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
            if DataRange::size(range) == 0 || recursion_depth >= MAX_RECURSION_DEPTH {
                return WasmInitExpr::from_isize(0);
            }
            // 50% to generate a constant, 50% to generate a binary operator.
            let choice = (DataRange::get_u8(range) as i32 % 6) as u8;
            match choice {
                0 | 1 | 2 => WasmInitExpr::from_isize(DataRange::get_isize(range)),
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
            {
                rt::local!(v = WasmInitExpr::construct(&raw mut s128_const as *mut u8));
                *v
            }
        }
        ValueKind::RefNull | ValueKind::Ref | ValueKind::Void | ValueKind::Top | ValueKind::Bottom => {
            if on == ValueKind::RefNull {
                let null_only = type_.base.is_none_type();
                if DataRange::size(range) == 0
                    || recursion_depth >= MAX_RECURSION_DEPTH
                    || null_only
                    || DataRange::get_u8(range) as i32 % 4 == 0
                {
                    return WasmInitExpr::ref_null_const(type_.heap_type());
                }
            }
            if matches!(on, ValueKind::RefNull | ValueKind::Ref) {
                if type_.base.has_index() {
                    let index = type_.ref_index();
                    if WasmModuleBuilder::is_struct_type_module_type_index(builder, index) {
                        return generate_struct_new_init_expr(
                            zone,
                            range,
                            builder,
                            index,
                            structs,
                            arrays,
                            recursion_depth,
                        );
                    } else if WasmModuleBuilder::is_array_type_module_type_index(builder, index) {
                        return generate_array_init_expr(zone, range, builder, index, structs, arrays, recursion_depth);
                    } else {
                        for i in 0..WasmModuleBuilder::num_declared_functions(builder) {
                            if WasmFunctionBuilder::sig_index(WasmModuleBuilder::get_function(builder, i as u32))
                                .eq(index)
                            {
                                return WasmInitExpr::ref_func_const(
                                    WasmModuleBuilder::num_imported_functions(builder).wrapping_add(i) as u32,
                                );
                            }
                        }
                        // There has to be at least one function per signature, otherwise
                        // the init expression is unable to generate a non-nullable
                        // reference with the correct type.
                        unreachable!();
                    }
                }
                let on_2 = type_.base.generic_kind();
                match on_2 {
                    generic_kind::STRUCT => {
                        let index = *vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::index(
                            structs,
                            rt::rem(
                                DataRange::get_u8(range) as usize,
                                vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size(structs),
                            ),
                        );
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
                                && DataRange::size(range) > 0
                                && DataRange::get_u8(range) as i32 % 4 == 3
                            {
                                return WasmInitExpr::any_convert_extern(
                                    zone,
                                    generate_init_expr(
                                        zone,
                                        range,
                                        builder,
                                        ValueType::ref_maybe_null(
                                            WASM_EXTERN_REF.to_heap_type(),
                                            type_.base.nullability(),
                                        ),
                                        structs,
                                        arrays,
                                        recursion_depth + 1,
                                    ),
                                );
                            }
                        }
                        let choice = (DataRange::get_u8(range) as i32 % 3) as u8;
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
                            ValueType::ref_maybe_null(subtype, type_.base.nullability()),
                            structs,
                            arrays,
                            recursion_depth,
                        );
                    }
                    generic_kind::FUNC => {
                        let index: u32 = rt::rem(
                            DataRange::get_u32(range),
                            WasmModuleBuilder::num_declared_functions(builder)
                                .wrapping_add(WasmModuleBuilder::num_imported_functions(builder))
                                as u32,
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
                                ValueType::ref_maybe_null(WASM_ANY_REF.to_heap_type(), type_.base.nullability()),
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
                        let index = *vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::index(
                            arrays,
                            rt::rem(
                                DataRange::get_u8(range) as usize,
                                vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::size(arrays),
                            ),
                        );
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
    zone: *mut Zone,
    options: WasmModuleGenerationOptions,
    data: ConstVector<u8>,
    module_exports: *mut vector<ExportData, allocator<ExportData>>,
    module_imports: *mut vector<ExportData, allocator<ExportData>>,
) -> Vector<u8> {
    rt::object!(builder = WasmModuleBuilder::construct(zone));
    // Split input data in two parts:
    // - One for the "module" (types, globals, ..)
    // - One for all the function bodies
    // This prevents using a too large portion on the module resulting in
    // uninteresting function bodies.
    rt::local!(module_range = DataRange::construct(data, -1));
    let mut functions_range = rt::room!(DataRange);
    DataRange::split(&raw mut functions_range, module_range);
    rt::scoped!(vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>, function_signatures = vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::new());
    // At least 1 function is needed.
    let max_num_functions = max_num_of_functions();
    check_ge!(max_num_functions, 1, c"max_num_functions >= 1");
    let num_functions: i32 = 1i32.wrapping_add(rt::rem(DataRange::get_u8(module_range) as i32, max_num_functions));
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
        num_structs = 1 + DataRange::get_u8(module_range) as i32 % MAX_STRUCTS;
        num_arrays = num_default_array_types_for_wasm_gc as i32 + DataRange::get_u8(module_range) as i32 % MAX_ARRAYS;
    }
    let num_signatures = num_functions;
    let mut gen_module =
        ModuleGen::new(zone, options, builder, module_range, num_functions, num_structs, num_arrays, num_signatures);
    // Add random number of memories.
    // TODO(v8:14674): Add a mode without declaring any memory or memory
    // instructions.
    ModuleGen::generate_random_memories(&raw mut gen_module);
    // In case of wasm_gc expressions, we create recursive groups for the recursive
    // types.
    rt::object!(explicit_rec_groups = MapU8::construct());
    if options.generate_wasm_gc() {
        // Add default array types.
        let a8 = Zone::make::<ArrayType>(zone, ArrayType::new(WASM_I8.to_value_type(), true, SharedFlag::new(false)));
        let _cmp = cmp_eq_impl_module_type_index(
            GENERATE_RANDOM_WASM_MODULE_ARRAY_I8,
            WasmModuleBuilder::add_array_type(builder, a8, true, NO_SUPER_TYPE),
        );
        rt::check!(_cmp, v8_fatal, c"kArrayI8 == builder.AddArrayType(a8, true, kNoSuperType)");
        vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::push_back_copy(
            &raw mut array_types,
            GENERATE_RANDOM_WASM_MODULE_ARRAY_I8,
        );
        let a16 = Zone::make::<ArrayType>(zone, ArrayType::new(WASM_I16.to_value_type(), true, SharedFlag::new(false)));
        let _cmp = cmp_eq_impl_module_type_index(
            GENERATE_RANDOM_WASM_MODULE_ARRAY_I16,
            WasmModuleBuilder::add_array_type(builder, a16, true, NO_SUPER_TYPE),
        );
        rt::check!(_cmp, v8_fatal, c"kArrayI16 == builder.AddArrayType(a16, true, kNoSuperType)");
        vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::push_back_copy(
            &raw mut array_types,
            GENERATE_RANDOM_WASM_MODULE_ARRAY_I16,
        );
        // Put the following types into random recursive groups.
        {
            rt::temp!(t, MapU8);
            ModuleGen::generate_random_recursive_groups(t.p(), &raw mut gen_module);
            MapU8::assign_move(explicit_rec_groups, t.live());
        }
        // Add randomly generated structs.
        ModuleGen::generate_random_structs(&raw mut gen_module, explicit_rec_groups, &raw mut struct_types);
        // Add randomly generated arrays.
        ModuleGen::generate_random_arrays(&raw mut gen_module, explicit_rec_groups, &raw mut array_types);
    }
    // We keep the signature for the first (main) function constant.
    let is_final = true;
    let main_sig = create_signature(
        zone,
        vector_of_initializer_list::<ValueType>(initializer_list::of(&[
            ValueType { base: WASM_I32.base },
            ValueType { base: WASM_I32.base },
            ValueType { base: WASM_I32.base },
        ])),
        vector_of_initializer_list::<ValueType>(initializer_list::of(&[ValueType { base: WASM_I32.base }])),
    ) as *const FunctionSig;
    vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::push_back_move(
        &raw mut function_signatures,
        WasmModuleBuilder::force_add_signature(builder, main_sig, is_final, NO_SUPER_TYPE),
    );
    // Add randomly generated signatures.
    let reference_existing_types =
        module_exports.is_null() || !vector::<ExportData, allocator<ExportData>>::empty(module_exports);
    ModuleGen::generate_random_function_sigs(
        &raw mut gen_module,
        explicit_rec_groups,
        &raw mut function_signatures,
        is_final,
        reference_existing_types,
    );
    // Add exceptions.
    let num_exceptions: i32 = 1 + DataRange::get_u8(module_range) as i32 % MAX_EXCEPTIONS;
    ModuleGen::generate_random_exceptions(&raw mut gen_module, num_exceptions);
    // In case of wasm_gc expressions:
    // Add the "wasm:js-string" imports to the module. They may or may not be
    // used later, but they'll always be available.
    let strings: StringImports = if options.generate_wasm_gc() {
        ModuleGen::add_imported_string_imports(&raw mut gen_module)
    } else {
        rt::zeroed!(StringImports)
    };
    if !module_imports.is_null() {
        ModuleGen::add_imported_functions(&raw mut gen_module, module_imports);
    }
    rt::scoped!(TypesFixer, types_fixer = TypesFixer::new());
    ModuleGen::fixup_type_definitions(&raw mut gen_module, &raw mut types_fixer);
    // Generate function declarations before tables. This will be needed once we
    // have typed-function tables.
    rt::scoped!(
        vector<*mut WasmFunctionBuilder, allocator<*mut WasmFunctionBuilder>>,
        functions = vector::<*mut WasmFunctionBuilder, allocator<*mut WasmFunctionBuilder>>::new()
    );
    vector::<*mut WasmFunctionBuilder, allocator<*mut WasmFunctionBuilder>>::reserve(
        &raw mut functions,
        num_functions as usize,
    );
    let mut i: u8 = 0;
    while (i as i32) < num_functions {
        // If we are using wasm-gc, we cannot allow signature normalization
        // performed by adding a function by {FunctionSig}, because we emit
        // everything in one recursive group which blocks signature
        // canonicalization.
        // TODO(14034): Relax this when we implement proper recursive-group
        // support.
        vector::<*mut WasmFunctionBuilder, allocator<*mut WasmFunctionBuilder>>::push_back_move(
            &raw mut functions,
            WasmModuleBuilder::add_function_module_type_index(
                builder,
                *vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::index_mut(
                    &raw mut function_signatures,
                    i as usize,
                ),
            ),
        );
        if !module_exports.is_null() {
            {
                rt::temp!(t, string);
                rt::temp!(t_3, string);
                rt::temp!(t_2, string);
                rt::temp!(t_4, string);
                rt::temp!(t_5, ExportData);
                add(
                    t_2.p(),
                    {
                        *t.p() = string::with_s(c"fuzzer_exported_".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    {
                        to_string(t_3.p(), i as i32);
                        t_3.live()
                    },
                );
                *t_5.p() = ExportData::new(
                    t_2.live(),
                    WasmFunctionBuilder::signature(*vector::<
                        *mut WasmFunctionBuilder,
                        allocator<*mut WasmFunctionBuilder>,
                    >::back_mut(&raw mut functions)),
                    {
                        *t_4.p() = string::with_s(c"fuzzer_module".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_4.live()
                    },
                    0,
                );
                vector::<ExportData, allocator<ExportData>>::push_back_move_6(module_exports, t_5.live());
            }
        }
        i = i.wrapping_add(1);
    }
    // Generate tables before function bodies, so they are available for table
    // operations. Generate tables before the globals, so tables don't
    // accidentally use globals in their initializer expressions.
    // Always generate at least one table for call_indirect.
    ModuleGen::generate_random_tables(
        &raw mut gen_module,
        &raw const array_types,
        &raw const struct_types,
        &raw const types_fixer,
    );
    // Add globals.
    let mut parts = rt::room!(TupleValueTypeVector);
    ModuleGen::generate_random_globals(
        &raw mut parts,
        &raw mut gen_module,
        &raw const array_types,
        &raw const struct_types,
        &raw const types_fixer,
    );
    let _parts = rt::guard(&raw mut parts);
    let globals = &raw mut parts.__base.base___tuple_leaf.__value;
    let mutable_globals = &raw mut parts.__base.base___tuple_leaf_.__value;
    // Add passive data segments.
    let num_data_segments = DataRange::get_u8(module_range) as i32 % MAX_PASSIVE_DATA_SEGMENTS;
    for _ in 0..num_data_segments {
        generate_passive_data_segment(module_range, builder);
    }
    // Generate function bodies.
    for i in 0..num_functions {
        let f = *vector::<*mut WasmFunctionBuilder, allocator<*mut WasmFunctionBuilder>>::index_mut(
            &raw mut functions,
            i as usize,
        );
        // On the last function don't split the DataRange but just use the
        // existing DataRange.
        let mut function_range = rt::room!(DataRange);
        if i != num_functions - 1 {
            DataRange::split(&raw mut function_range, &raw mut functions_range);
        } else {
            function_range = DataRange::new_move(&raw mut functions_range);
        }
        rt::object!(
            gen_body = BodyGen::construct(
                options,
                f,
                &raw const function_signatures,
                globals,
                mutable_globals,
                &raw const struct_types,
                &raw const array_types,
                &raw const strings,
                module_imports,
                &raw mut function_range,
                &raw mut types_fixer
            )
        );
        let sig = WasmFunctionBuilder::signature(f);
        let return_types =
            ConstVector::<ValueType>::with_data(FunctionSig::returns(sig).begin(), FunctionSig::return_count(sig));
        BodyGen::initialize_non_defaultable_locals(gen_body, &raw mut function_range);
        BodyGen::generate_value_type_vector(gen_body, return_types, &raw mut function_range);
        WasmFunctionBuilder::emit(f, EXPR_END);
        if !module_exports.is_null() {
            WasmModuleBuilder::add_export(
                builder,
                string::to_string_view(
                    &raw const (*vector::<ExportData, allocator<ExportData>>::index_mut(module_exports, i as usize))
                        .name,
                ),
                f,
            );
        } else if i == 0 {
            WasmModuleBuilder::add_export(builder, string_view::of(c"main"), f);
        }
    }
    let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
    WasmModuleBuilder::write_to(builder, &raw mut buffer);
    vector_of_with_size::<*mut u8, Vector<u8>>(ZoneBuffer::data(&raw const buffer), ZoneBuffer::size(&raw const buffer))
}

/// Add default array types.
pub const GENERATE_RANDOM_WASM_MODULE_ARRAY_I8: ModuleTypeIndex = ModuleTypeIndex { base: TypeIndex { index: 0 } };

pub const GENERATE_RANDOM_WASM_MODULE_ARRAY_I16: ModuleTypeIndex = ModuleTypeIndex { base: TypeIndex { index: 1 } };

/// Used by the initializer expression fuzzer.
pub unsafe fn generate_wasm_module_for_init_expressions(
    zone: *mut Zone,
    data: ConstVector<u8>,
    count: *mut usize,
) -> Vector<u8> {
    // Don't limit expressions for the initializer expression fuzzer.
    let options = WasmModuleGenerationOptions {
        base: EnumSet::<WasmModuleGenerationOption, i32> { bits: 3, _of: std::marker::PhantomData },
    };
    rt::object!(builder = WasmModuleBuilder::construct(zone));
    rt::local!(module_range = DataRange::construct(data, -1));
    rt::scoped!(vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>, function_signatures = vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::new());
    rt::scoped!(vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>, array_types = vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::new());
    rt::scoped!(vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>, struct_types = vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::new());
    let num_globals: i32 = 1 + DataRange::get_u8(module_range) as i32 % (MAX_GLOBALS + 1);
    let num_functions = num_globals as u8;
    *count = num_functions as usize;
    // We need at least one struct and one array in order to support
    // WasmInitExpr for abstract types.
    let num_structs = (1 + DataRange::get_u8(module_range) as i32 % MAX_STRUCTS) as u8;
    let num_arrays = (1 + DataRange::get_u8(module_range) as i32 % MAX_ARRAYS) as u8;
    let num_types = (num_functions as u16).wrapping_add(num_structs as u16).wrapping_add(num_arrays as u16);
    let mut current_type_index: u8 = 0;
    // Add random-generated types.
    let last_struct_type = current_type_index.wrapping_add(num_structs);
    while current_type_index < last_struct_type {
        let mut supertype = NO_SUPER_TYPE;
        let mut num_fields = (DataRange::get_u8(module_range) as i32 % (MAX_STRUCT_FIELDS + 1)) as u8;
        let existing_struct_types = current_type_index as u32;
        if existing_struct_types > 0 && DataRange::get_bool(module_range) {
            supertype = ModuleTypeIndex {
                base: TypeIndex { index: DataRange::get_u8(module_range) as u32 % existing_struct_types },
            };
            num_fields = num_fields.wrapping_add(StructTypeBase::field_count(
                WasmModuleBuilder::get_struct_type_module_type_index(builder, supertype) as *const StructTypeBase,
            ) as u8);
        }
        // TODO(403372470): Add support for custom descriptors.
        // TODO(42204563): Add support for shared structs.
        let mut struct_builder =
            BuilderImpl::<StructType, ValueType, Zone>::new(zone, num_fields as u32, false, SharedFlag::new(false));
        // Add all fields from super type.
        let mut field_index: u32 = 0;
        if !supertype.eq(NO_SUPER_TYPE) {
            let parent = WasmModuleBuilder::get_struct_type_module_type_index(builder, supertype);
            while field_index < StructTypeBase::field_count(parent as *const StructTypeBase) {
                BuilderImpl::<StructType, ValueType, Zone>::add_field(
                    &raw mut struct_builder,
                    StructType::field(parent, field_index),
                    StructTypeBase::mutability(parent as *const StructTypeBase, field_index),
                    0,
                );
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
            if current_type_index >= 2 && type_.base.is_non_nullable() {
                type_ = type_.as_nullable(Nullability::Nullable);
            }
            let mutability = DataRange::get_bool(module_range);
            BuilderImpl::<StructType, ValueType, Zone>::add_field(&raw mut struct_builder, type_, mutability, 0);
            field_index += 1;
        }
        let struct_fuz =
            BuilderImpl::<StructType, ValueType, Zone>::build(&raw mut struct_builder, ComputeOffsets::ComputeOffsets);
        let index = WasmModuleBuilder::add_struct_type(builder, struct_fuz, false, supertype);
        vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::push_back_copy(&raw mut struct_types, index);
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
        if current_type_index > last_struct_type && DataRange::get_bool(module_range) {
            let existing_array_types = (current_type_index as u32).wrapping_sub(last_struct_type as u32);
            supertype = ModuleTypeIndex {
                base: TypeIndex {
                    index: (last_struct_type as u32)
                        .wrapping_add(rt::rem(DataRange::get_u8(module_range) as u32, existing_array_types)),
                },
            };
            type_ = (*WasmModuleBuilder::get_array_type_module_type_index(builder, supertype)).element_type();
        }
        let array_fuz = Zone::make::<ArrayType>(zone, ArrayType::new(type_, true, SharedFlag::new(false)));
        let index = WasmModuleBuilder::add_array_type(builder, array_fuz, false, supertype);
        vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::push_back_copy(&raw mut array_types, index);
        current_type_index += 1;
    }
    rt::scoped!(TypesFixer, types_fixer = TypesFixer::new());
    TypesFixer::init(&raw mut types_fixer, builder);
    // We'll fix up structs and arrays now, and will create function signatures
    // below with correct types right away.
    let num_types_so_far = WasmModuleBuilder::num_types(builder) as u32;
    for i in 0..num_types_so_far {
        TypesFixer::fixup_typedef(
            &raw const types_fixer,
            WasmModuleBuilder::get_type_unsafe(builder, ModuleTypeIndex { base: TypeIndex { index: i } }),
        );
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
        TypesFixer::fixup_value_type(&raw const types_fixer, &raw mut return_type);
        vector::<ValueType, allocator<ValueType>>::push_back_copy(&raw mut globals, return_type);
        // Create a new function signature for each global. These functions will be
        // used to compare against the initializer value of the global.
        let mut sig_builder = SignatureBuilder::<FunctionSig, ValueType>::new(zone, 1, 0);
        SignatureBuilder::<FunctionSig, ValueType>::add_return(&raw mut sig_builder, return_type);
        let signature_index = WasmModuleBuilder::force_add_signature(
            builder,
            SignatureBuilder::<FunctionSig, ValueType>::get(&raw const sig_builder),
            is_final,
            NO_SUPER_TYPE,
        );
        vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::push_back_copy(
            &raw mut function_signatures,
            signature_index,
        );
        current_type_index += 1;
    }
    rt::scoped!(
        vector<*mut WasmFunctionBuilder, allocator<*mut WasmFunctionBuilder>>,
        functions = vector::<*mut WasmFunctionBuilder, allocator<*mut WasmFunctionBuilder>>::new()
    );
    vector::<*mut WasmFunctionBuilder, allocator<*mut WasmFunctionBuilder>>::reserve(
        &raw mut functions,
        num_functions as usize,
    );
    for i in 0..num_functions {
        vector::<*mut WasmFunctionBuilder, allocator<*mut WasmFunctionBuilder>>::push_back_move(
            &raw mut functions,
            WasmModuleBuilder::add_function_module_type_index(
                builder,
                *vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::index_mut(
                    &raw mut function_signatures,
                    i as usize,
                ),
            ),
        );
    }
    // Create globals.
    rt::scoped!(vector<u8, allocator<u8>>, mutable_globals = vector::<u8, allocator<u8>>::new());
    rt::scoped!(vector<WasmInitExpr, allocator<WasmInitExpr>>, init_exprs = vector::<WasmInitExpr, allocator<WasmInitExpr>>::new());
    vector::<WasmInitExpr, allocator<WasmInitExpr>>::reserve(&raw mut init_exprs, num_globals as usize);
    vector::<u8, allocator<u8>>::reserve_4(&raw mut mutable_globals, num_globals as usize);
    let _cmp =
        cmp_eq_impl_i32_lhs::<usize>(vector::<ValueType, allocator<ValueType>>::size(&raw const globals), num_globals);
    rt::check!(_cmp, v8_fatal, c"globals.size() == num_globals");
    let mut mutabilities = DataRange::get_usize(module_range);
    for i in 0..num_globals {
        let mut type_ = *vector::<ValueType, allocator<ValueType>>::index_mut(&raw mut globals, i as usize);
        // 50% of globals are immutable.
        let mutability = (mutabilities & 1) != 0;
        mutabilities >>= 1;
        let init_expr =
            generate_init_expr(zone, module_range, builder, type_, &raw const struct_types, &raw const array_types, 0);
        vector::<WasmInitExpr, allocator<WasmInitExpr>>::push_back_copy_6(&raw mut init_exprs, &raw const init_expr);
        let mut buffer = Zone::allocate_vector_2::<i8>(zone, 8);
        let len = sn_print_f(<span<i8>>::from_r(buffer), c"g%i".as_ptr(), rt::va!(i)) as usize;
        WasmModuleBuilder::add_exported_global(
            builder,
            type_,
            mutability,
            init_expr,
            string_view::with_s(buffer.begin(), len),
        );
        if mutability {
            vector::<u8, allocator<u8>>::push_back_move_3(&raw mut mutable_globals, i as u8);
        }
    }
    // Create functions containing the initializer of each global as its function
    // body.
    for i in 0..num_functions as i32 {
        let f = *vector::<*mut WasmFunctionBuilder, allocator<*mut WasmFunctionBuilder>>::index_mut(
            &raw mut functions,
            i as usize,
        );
        WasmFunctionBuilder::emit_from_initializer_expression(
            f,
            vector::<WasmInitExpr, allocator<WasmInitExpr>>::index_mut(&raw mut init_exprs, i as usize),
        );
        let mut buffer = Zone::allocate_vector_2::<i8>(zone, 8);
        let len = sn_print_f(<span<i8>>::from_r(buffer), c"f%i".as_ptr(), rt::va!(i)) as usize;
        WasmModuleBuilder::add_export(builder, string_view::with_s(buffer.begin(), len), f);
    }
    let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
    WasmModuleBuilder::write_to(builder, &raw mut buffer);
    vector_of_with_size::<*mut u8, Vector<u8>>(ZoneBuffer::data(&raw const buffer), ZoneBuffer::size(&raw const buffer))
}

pub unsafe fn has_same_returns(a: *const FunctionSig, b: *const FunctionSig) -> bool {
    if FunctionSig::return_count(a) != FunctionSig::return_count(b) {
        return false;
    }
    for i in 0..FunctionSig::return_count(a) {
        if !FunctionSig::get_return(a, i).eq(FunctionSig::get_return(b, i)) {
            return false;
        }
    }
    true
}

pub unsafe fn emit_deopt_and_return_values(
    gen_body: *mut BodyGen,
    f: *mut WasmFunctionBuilder,
    target_sig: *const FunctionSig,
    target_sig_index: ModuleTypeIndex,
    global_index: u32,
    table_index: u32,
    use_table64: bool,
    data: *mut DataRange,
) {
    let return_types = FunctionSig::returns(WasmFunctionBuilder::signature(f));
    // Split the return types randomly and generate some values before the
    // deopting call and some afterwards. (This makes sure that we have deopts
    // where there are values on the wasm value stack which are not used by the
    // deopting call itself.)
    let returns_split = rt::rem(DataRange::get_u8(data) as usize, return_types.size().wrapping_add(1)) as u32;
    if returns_split != 0 {
        BodyGen::generate_value_type_vector(gen_body, return_types.sub_vector(0, returns_split as usize), data);
    }
    BodyGen::generate_value_type_vector(gen_body, FunctionSig::parameters(target_sig), data);
    WasmFunctionBuilder::emit_with_u32_v_u32(f, EXPR_GLOBAL_GET, global_index);
    if use_table64 {
        WasmFunctionBuilder::emit(f, EXPR_I64_U_CONVERT_I32);
    }
    // Tail calls can only be emitted if the return types match.
    let same_returns = has_same_returns(target_sig, WasmFunctionBuilder::signature(f));
    let option_count = ((same_returns as i32 + 1) * 2) as usize;
    match DataRange::get_u8(data) as usize % option_count {
        0 => {
            // Emit call_ref.
            WasmFunctionBuilder::emit(f, EXPR_TABLE_GET);
            WasmFunctionBuilder::emit_u32_v_u32(f, table_index);
            WasmFunctionBuilder::emit_with_prefix(f, EXPR_REF_CAST);
            WasmFunctionBuilder::emit_i32_v(f, target_sig_index);
            WasmFunctionBuilder::emit_with_u32_v(f, EXPR_CALL_REF, target_sig_index);
        }
        1 => {
            // Emit call_indirect.
            WasmFunctionBuilder::emit_with_u32_v(f, EXPR_CALL_INDIRECT, target_sig_index);
            WasmFunctionBuilder::emit_byte(f, table_index as u8);
        }
        2 => {
            // Emit return_call_ref.
            WasmFunctionBuilder::emit(f, EXPR_TABLE_GET);
            WasmFunctionBuilder::emit_u32_v_u32(f, table_index);
            WasmFunctionBuilder::emit_with_prefix(f, EXPR_REF_CAST);
            WasmFunctionBuilder::emit_i32_v(f, target_sig_index);
            WasmFunctionBuilder::emit_with_u32_v(f, EXPR_RETURN_CALL_REF, target_sig_index);
        }
        3 => {
            // Emit return_call_indirect.
            WasmFunctionBuilder::emit_with_u32_v(f, EXPR_RETURN_CALL_INDIRECT, target_sig_index);
            WasmFunctionBuilder::emit_byte(f, table_index as u8);
        }
        _ => {
            unreachable!();
        }
    }
    BodyGen::consume_and_generate(
        gen_body,
        FunctionSig::returns(target_sig),
        return_types.sub_vector_from(returns_split as usize),
        data,
    );
}

pub unsafe fn emit_call_and_return_values(
    gen_body: *mut BodyGen,
    f: *mut WasmFunctionBuilder,
    callee: *mut WasmFunctionBuilder,
    table_index: u32,
    use_table64: bool,
    data: *mut DataRange,
) {
    let callee_sig = WasmFunctionBuilder::signature(callee);
    let callee_index =
        WasmFunctionBuilder::func_index(callee).wrapping_add(BodyGen::num_imported_functions(gen_body) as u32);
    let return_types = FunctionSig::returns(WasmFunctionBuilder::signature(f));
    // Split the return types randomly and generate some values before the
    // deopting call and some afterwards to create more interesting test cases.
    let returns_split = rt::rem(DataRange::get_u8(data) as usize, return_types.size().wrapping_add(1)) as u32;
    if returns_split != 0 {
        BodyGen::generate_value_type_vector(gen_body, return_types.sub_vector(0, returns_split as usize), data);
    }
    BodyGen::generate_value_type_vector(gen_body, FunctionSig::parameters(callee_sig), data);
    // Tail calls can only be emitted if the return types match.
    let same_returns = has_same_returns(callee_sig, WasmFunctionBuilder::signature(f));
    let option_count = ((same_returns as i32 + 1) * 3) as usize;
    match DataRange::get_u8(data) as usize % option_count {
        0 => {
            WasmFunctionBuilder::emit_with_u32_v_u32(f, EXPR_CALL_FUNCTION, callee_index);
        }
        1 => {
            WasmFunctionBuilder::emit_with_u32_v_u32(f, EXPR_REF_FUNC, callee_index);
            WasmFunctionBuilder::emit_with_u32_v(f, EXPR_CALL_REF, WasmFunctionBuilder::sig_index(callee));
        }
        2 => {
            // Note that this assumes that the declared function index is the same as
            // the index of the function in the table.
            if use_table64 {
                WasmFunctionBuilder::emit_i64_const(f, WasmFunctionBuilder::func_index(callee) as isize);
            } else {
                WasmFunctionBuilder::emit_i32_const(f, WasmFunctionBuilder::func_index(callee) as i32);
            }
            WasmFunctionBuilder::emit_with_u32_v(f, EXPR_CALL_INDIRECT, WasmFunctionBuilder::sig_index(callee));
            WasmFunctionBuilder::emit_byte(f, table_index as u8);
        }
        3 => {
            WasmFunctionBuilder::emit_with_u32_v_u32(f, EXPR_RETURN_CALL, callee_index);
        }
        4 => {
            WasmFunctionBuilder::emit_with_u32_v_u32(f, EXPR_REF_FUNC, callee_index);
            WasmFunctionBuilder::emit_with_u32_v(f, EXPR_RETURN_CALL_REF, WasmFunctionBuilder::sig_index(callee));
        }
        5 => {
            // Note that this assumes that the declared function index is the same as
            // the index of the function in the table.
            if use_table64 {
                WasmFunctionBuilder::emit_i64_const(f, WasmFunctionBuilder::func_index(callee) as isize);
            } else {
                WasmFunctionBuilder::emit_i32_const(f, WasmFunctionBuilder::func_index(callee) as i32);
            }
            WasmFunctionBuilder::emit_with_u32_v(f, EXPR_RETURN_CALL_INDIRECT, WasmFunctionBuilder::sig_index(callee));
            WasmFunctionBuilder::emit_byte(f, table_index as u8);
        }
        _ => {
            unreachable!();
        }
    }
    BodyGen::consume_and_generate(
        gen_body,
        FunctionSig::returns(callee_sig),
        return_types.sub_vector_from(returns_split as usize),
        data,
    );
}

pub unsafe fn generate_wasm_module_for_deopt(
    zone: *mut Zone,
    data: ConstVector<u8>,
    callees: *mut vector<string, allocator<string>>,
    inlinees: *mut vector<string, allocator<string>>,
) -> Vector<u8> {
    // Don't limit the features for the deopt fuzzer.
    let options = WasmModuleGenerationOptions {
        base: EnumSet::<WasmModuleGenerationOption, i32> { bits: 3, _of: std::marker::PhantomData },
    };
    rt::object!(builder = WasmModuleBuilder::construct(zone));
    rt::local!(range = DataRange::construct(data, -1));
    rt::scoped!(vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>, function_signatures = vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::new());
    rt::scoped!(vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>, array_types = vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::new());
    rt::scoped!(vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>, struct_types = vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::new());
    let max_call_targets: i32 = 5;
    let max_inlinees: i32 = 3;
    // We need at least 2 call targets to be able to trigger a deopt.
    let num_call_targets: i32 = 2 + DataRange::get_u8(range) as i32 % (max_call_targets - 1);
    let num_inlinees = DataRange::get_u8(range) as i32 % (max_inlinees + 1);
    // 1 main function + x inlinees + x callees.
    let num_functions = (1 + num_inlinees + num_call_targets) as u8;
    // 1 signature for all the callees, 1 signature for the main function +
    // 1 signature per inlinee.
    let num_signatures = (2 + num_inlinees) as u8;
    let num_structs = (1 + DataRange::get_u8(range) as i32 % MAX_STRUCTS) as u8;
    // In case of wasm_gc expressions:
    // We always add two default array types with mutable i8 and i16 elements,
    // respectively.
    let num_default_array_types_for_wasm_gc: u8 = 2;
    let num_arrays =
        ((DataRange::get_u8(range) as i32 % MAX_ARRAYS) as u8).wrapping_add(num_default_array_types_for_wasm_gc);
    // Just ignoring user-defined signature types in the signatures.
    let num_types = (num_structs as u16).wrapping_add(num_arrays as u16);
    let mut gen_module = ModuleGen::new(
        zone,
        options,
        builder,
        range,
        num_functions as i32,
        num_structs as i32,
        num_arrays as i32,
        num_signatures as i32,
    );
    ModuleGen::generate_random_memories(&raw mut gen_module);
    // Add default array types.
    let a8 = Zone::make::<ArrayType>(zone, ArrayType::new(WASM_I8.to_value_type(), true, SharedFlag::new(false)));
    let _cmp = cmp_eq_impl_module_type_index(
        GENERATE_WASM_MODULE_FOR_DEOPT_ARRAY_I8,
        WasmModuleBuilder::add_array_type(builder, a8, true, NO_SUPER_TYPE),
    );
    rt::check!(_cmp, v8_fatal, c"kArrayI8 == builder.AddArrayType(a8, true, kNoSuperType)");
    vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::push_back_copy(
        &raw mut array_types,
        GENERATE_WASM_MODULE_FOR_DEOPT_ARRAY_I8,
    );
    let a16 = Zone::make::<ArrayType>(zone, ArrayType::new(WASM_I16.to_value_type(), true, SharedFlag::new(false)));
    let _cmp = cmp_eq_impl_module_type_index(
        GENERATE_WASM_MODULE_FOR_DEOPT_ARRAY_I16,
        WasmModuleBuilder::add_array_type(builder, a16, true, NO_SUPER_TYPE),
    );
    rt::check!(_cmp, v8_fatal, c"kArrayI16 == builder.AddArrayType(a16, true, kNoSuperType)");
    vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::push_back_copy(
        &raw mut array_types,
        GENERATE_WASM_MODULE_FOR_DEOPT_ARRAY_I16,
    );
    let mut explicit_rec_groups = rt::room!(MapU8);
    ModuleGen::generate_random_recursive_groups(&raw mut explicit_rec_groups, &raw mut gen_module);
    let _explicit_rec_groups = rt::guard(&raw mut explicit_rec_groups);
    // Add random-generated types.
    ModuleGen::generate_random_structs(&raw mut gen_module, &raw const explicit_rec_groups, &raw mut struct_types);
    ModuleGen::generate_random_arrays(&raw mut gen_module, &raw const explicit_rec_groups, &raw mut array_types);
    // Create signature for call target.
    rt::object!(vector<ValueType, allocator<ValueType>>, return_types = generate_types(options, range, num_types as u32));
    let is_final = true;
    let target_sig: *const FunctionSig = {
        rt::temp!(t, vector<ValueType, allocator<ValueType>>);
        create_signature(
            WasmModuleBuilder::zone(builder),
            vector_of::<vector<ValueType, allocator<ValueType>>, ValueType>({
                generate_types(t.p(), options, range, num_types as u32);
                t.live()
            })
            .to_value_type_vector(),
            vector_of::<vector<ValueType, allocator<ValueType>>, ValueType>(return_types).to_value_type_vector(),
        )
    };
    let target_sig_index = WasmModuleBuilder::force_add_signature(builder, target_sig, is_final, NO_SUPER_TYPE);
    vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::reserve(
        &raw mut function_signatures,
        num_call_targets as usize,
    );
    for _ in 0..num_call_targets {
        // Simplification: All call targets of a call_ref / call_indirect have the
        // same signature.
        vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::push_back_copy(
            &raw mut function_signatures,
            target_sig_index,
        );
    }
    // Create signatures for inlinees.
    // Use the same return types with a certain chance. This increases the chance
    // to emit return calls.
    let use_same_return = DataRange::get_u8(range);
    for i in 0..num_inlinees {
        if (use_same_return as i32 & (1 << i)) == 0 {
            {
                rt::temp!(t, vector<ValueType, allocator<ValueType>>);
                generate_types(t.p(), options, range, num_types as u32);
                vector::<ValueType, allocator<ValueType>>::assign_move(return_types, t.live());
            }
        }
        let inlinee_sig: *const FunctionSig = {
            rt::temp!(t, vector<ValueType, allocator<ValueType>>);
            create_signature(
                WasmModuleBuilder::zone(builder),
                vector_of::<vector<ValueType, allocator<ValueType>>, ValueType>({
                    generate_types(t.p(), options, range, num_types as u32);
                    t.live()
                })
                .to_value_type_vector(),
                vector_of::<vector<ValueType, allocator<ValueType>>, ValueType>(return_types).to_value_type_vector(),
            )
        };
        vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::push_back_move(
            &raw mut function_signatures,
            WasmModuleBuilder::force_add_signature(builder, inlinee_sig, is_final, NO_SUPER_TYPE),
        );
    }
    // Create signature for main function.
    let main_sig = create_signature(
        WasmModuleBuilder::zone(builder),
        vector_of_initializer_list::<ValueType>(initializer_list::of(&[ValueType { base: WASM_I32.base }])),
        vector_of_initializer_list::<ValueType>(initializer_list::of(&[ValueType { base: WASM_I32.base }])),
    ) as *const FunctionSig;
    vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::push_back_move(
        &raw mut function_signatures,
        WasmModuleBuilder::force_add_signature(builder, main_sig, is_final, NO_SUPER_TYPE),
    );
    // This needs to be done after the signatures are added.
    let num_exceptions: i32 = 1 + DataRange::get_u8(range) as i32 % MAX_EXCEPTIONS;
    ModuleGen::generate_random_exceptions(&raw mut gen_module, num_exceptions);
    let strings = ModuleGen::add_imported_string_imports(&raw mut gen_module);
    rt::scoped!(TypesFixer, types_fixer = TypesFixer::new());
    ModuleGen::fixup_type_definitions(&raw mut gen_module, &raw mut types_fixer);
    // Add functions to module.
    rt::scoped!(
        vector<*mut WasmFunctionBuilder, allocator<*mut WasmFunctionBuilder>>,
        functions = vector::<*mut WasmFunctionBuilder, allocator<*mut WasmFunctionBuilder>>::new()
    );
    vector::<*mut WasmFunctionBuilder, allocator<*mut WasmFunctionBuilder>>::reserve(
        &raw mut functions,
        num_functions as usize,
    );
    for i in 0..num_functions {
        vector::<*mut WasmFunctionBuilder, allocator<*mut WasmFunctionBuilder>>::push_back_move(
            &raw mut functions,
            WasmModuleBuilder::add_function_module_type_index(
                builder,
                *vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::index_mut(
                    &raw mut function_signatures,
                    i as usize,
                ),
            ),
        );
    }
    let num_entries = (num_call_targets + num_inlinees) as u32;
    let use_table64 = DataRange::get_bool(range);
    let address_type: AddressType = if use_table64 { AddressType::I64 } else { AddressType::I32 };
    let table_index = WasmModuleBuilder::add_table_with_max_size(
        builder,
        WASM_FUNC_REF.base.to_value_type(),
        num_entries,
        num_entries,
        address_type,
    );
    rt::local!(
        segment = WasmModuleBuilderWasmElemSegment::construct(
            zone,
            WASM_FUNC_REF.base.to_value_type(),
            table_index,
            if use_table64 { WasmInitExpr::from_isize(0) } else { WasmInitExpr::new(0) }
        )
    );
    for i in 0..num_entries {
        ZoneVector::<WasmElemSegmentEntry>::emplace_back_3::<WasmElemSegmentEntryKind, u32>(
            &raw mut (*segment).entries,
            &mut WasmElemSegmentEntryKind::RefFuncEntry,
            &mut (WasmModuleBuilder::num_imported_functions(builder) as u32).wrapping_add(i),
        );
    }
    {
        rt::local!(t = WasmModuleBuilderWasmElemSegment::construct_move(segment));
        WasmModuleBuilder::add_element_segment(builder, t);
    }
    ModuleGen::generate_random_tables(
        &raw mut gen_module,
        &raw const array_types,
        &raw const struct_types,
        &raw const types_fixer,
    );
    // Create global for call target index.
    // Simplification: This global is used to specify the call target at the deopt
    // point instead of passing the call target around dynamically.
    let global_index = WasmModuleBuilder::add_exported_global(
        builder,
        WASM_I32.to_value_type(),
        true,
        WasmInitExpr::new(0),
        string_view::of(c"call_target_index"),
    );
    // Create inlinee bodies.
    for i in 0..num_inlinees {
        let declared_func_index = (i + num_call_targets) as u32;
        let f = *vector::<*mut WasmFunctionBuilder, allocator<*mut WasmFunctionBuilder>>::index_mut(
            &raw mut functions,
            declared_func_index as usize,
        );
        let mut function_range = rt::room!(DataRange);
        DataRange::split(&raw mut function_range, range);
        rt::object!(
            gen_body = BodyGen::construct(
                options,
                f,
                &raw const function_signatures,
                &rt::scoped(vector::<ValueType, allocator<ValueType>>::new()).0,
                &rt::scoped(vector::<u8, allocator<u8>>::new()).0,
                &raw const struct_types,
                &raw const array_types,
                &raw const strings,
                std::ptr::null_mut::<vector<ExportData, allocator<ExportData>>>(),
                &raw mut function_range,
                &raw mut types_fixer
            )
        );
        BodyGen::initialize_non_defaultable_locals(gen_body, &raw mut function_range);
        if i == 0 {
            // For the inner-most inlinee, emit the deopt point (e.g. a call_ref).
            {
                rt::temp!(t, BodyGen);
                BodyGen::construct_copy(t.p(), gen_body);
                emit_deopt_and_return_values(
                    t.live(),
                    f,
                    target_sig,
                    target_sig_index,
                    global_index,
                    table_index,
                    use_table64,
                    &raw mut function_range,
                );
            }
        } else {
            // All other inlinees call the previous inlinee.
            let callee_declared_index = declared_func_index - 1;
            {
                rt::temp!(t, BodyGen);
                BodyGen::construct_copy(t.p(), gen_body);
                emit_call_and_return_values(
                    t.live(),
                    f,
                    *vector::<*mut WasmFunctionBuilder, allocator<*mut WasmFunctionBuilder>>::index_mut(
                        &raw mut functions,
                        callee_declared_index as usize,
                    ),
                    table_index,
                    use_table64,
                    &raw mut function_range,
                );
            }
        }
        WasmFunctionBuilder::emit(f, EXPR_END);
        let mut buffer = Zone::allocate_vector_2::<i8>(zone, 32);
        let mut len = sn_print_f(<span<i8>>::from_r(buffer), c"inlinee_%i".as_ptr(), rt::va!(i)) as usize;
        WasmModuleBuilder::add_export(builder, string_view::with_s(buffer.begin(), len), f);
        vector::<string, allocator<string>>::emplace_back_9::<*mut i8, usize, *mut i8, *mut usize>(
            inlinees,
            &mut buffer.begin(),
            &raw mut len,
        );
    }
    // Create main function body.
    {
        let declared_func_index = (num_functions as u32).wrapping_sub(1);
        let f = *vector::<*mut WasmFunctionBuilder, allocator<*mut WasmFunctionBuilder>>::index_mut(
            &raw mut functions,
            declared_func_index as usize,
        );
        let mut function_range = rt::room!(DataRange);
        DataRange::split(&raw mut function_range, range);
        rt::object!(
            gen_body = BodyGen::construct(
                options,
                f,
                &raw const function_signatures,
                &rt::scoped(vector::<ValueType, allocator<ValueType>>::new()).0,
                &rt::scoped(vector::<u8, allocator<u8>>::new()).0,
                &raw const struct_types,
                &raw const array_types,
                &raw const strings,
                std::ptr::null_mut::<vector<ExportData, allocator<ExportData>>>(),
                &raw mut function_range,
                &raw mut types_fixer
            )
        );
        BodyGen::initialize_non_defaultable_locals(gen_body, &raw mut function_range);
        // Store the call target
        WasmFunctionBuilder::emit_with_u32_v_u32(f, EXPR_LOCAL_GET, 0);
        WasmFunctionBuilder::emit_with_u32_v_u32(f, EXPR_GLOBAL_SET, 0);
        // Call inlinee or emit deopt.
        if num_inlinees == 0 {
            // If we don't have any inlinees, directly emit the deopt point.
            {
                rt::temp!(t, BodyGen);
                BodyGen::construct_copy(t.p(), gen_body);
                emit_deopt_and_return_values(
                    t.live(),
                    f,
                    target_sig,
                    target_sig_index,
                    global_index,
                    table_index,
                    use_table64,
                    &raw mut function_range,
                );
            }
        } else {
            // Otherwise call the "outer-most" inlinee.
            let callee_declared_index = declared_func_index - 1;
            {
                rt::temp!(t, BodyGen);
                BodyGen::construct_copy(t.p(), gen_body);
                emit_call_and_return_values(
                    t.live(),
                    f,
                    *vector::<*mut WasmFunctionBuilder, allocator<*mut WasmFunctionBuilder>>::index_mut(
                        &raw mut functions,
                        callee_declared_index as usize,
                    ),
                    table_index,
                    use_table64,
                    &raw mut function_range,
                );
            }
        }
        WasmFunctionBuilder::emit(f, EXPR_END);
        WasmModuleBuilder::add_export(builder, string_view::of(c"main"), f);
    }
    // Create call target bodies.
    // This is done last as we care much less about the content of these
    // functions, so it's less of an issue if there aren't (m)any random bytes
    // left.
    for i in 0..num_call_targets {
        let f = *vector::<*mut WasmFunctionBuilder, allocator<*mut WasmFunctionBuilder>>::index_mut(
            &raw mut functions,
            i as usize,
        );
        let mut function_range = rt::room!(DataRange);
        DataRange::split(&raw mut function_range, range);
        rt::object!(
            gen_body = BodyGen::construct(
                options,
                f,
                &raw const function_signatures,
                &rt::scoped(vector::<ValueType, allocator<ValueType>>::new()).0,
                &rt::scoped(vector::<u8, allocator<u8>>::new()).0,
                &raw const struct_types,
                &raw const array_types,
                &raw const strings,
                std::ptr::null_mut::<vector<ExportData, allocator<ExportData>>>(),
                &raw mut function_range,
                &raw mut types_fixer
            )
        );
        let sig = WasmFunctionBuilder::signature(f);
        let target_return_types =
            ConstVector::<ValueType>::with_data(FunctionSig::returns(sig).begin(), FunctionSig::return_count(sig));
        BodyGen::initialize_non_defaultable_locals(gen_body, &raw mut function_range);
        BodyGen::generate_value_type_vector(gen_body, target_return_types, &raw mut function_range);
        WasmFunctionBuilder::emit(f, EXPR_END);
        let mut buffer = Zone::allocate_vector_2::<i8>(zone, 32);
        let mut len = sn_print_f(<span<i8>>::from_r(buffer), c"callee_%i".as_ptr(), rt::va!(i)) as usize;
        WasmModuleBuilder::add_export(builder, string_view::with_s(buffer.begin(), len), f);
        vector::<string, allocator<string>>::emplace_back_9::<*mut i8, usize, *mut i8, *mut usize>(
            callees,
            &mut buffer.begin(),
            &raw mut len,
        );
    }
    let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
    WasmModuleBuilder::write_to(builder, &raw mut buffer);
    vector_of_with_size::<*mut u8, Vector<u8>>(ZoneBuffer::data(&raw const buffer), ZoneBuffer::size(&raw const buffer))
}

/// Add default array types.
pub const GENERATE_WASM_MODULE_FOR_DEOPT_ARRAY_I8: ModuleTypeIndex = ModuleTypeIndex { base: TypeIndex { index: 0 } };

pub const GENERATE_WASM_MODULE_FOR_DEOPT_ARRAY_I16: ModuleTypeIndex = ModuleTypeIndex { base: TypeIndex { index: 1 } };

pub unsafe fn generate_wasm_module_for_revec(zone: *mut Zone, data: ConstVector<u8>) -> Vector<u8> {
    let options = WasmModuleGenerationOptions {
        base: EnumSet::<WasmModuleGenerationOption, i32> { bits: 1, _of: std::marker::PhantomData },
    };
    rt::object!(builder = WasmModuleBuilder::construct(zone));
    // Split input data in two parts:
    // - One for the "module" (types, globals, ..)
    // - One for all the function bodies
    // This prevents using a too large portion on the module resulting in
    // uninteresting function bodies.
    rt::local!(module_range = DataRange::construct(data, -1));
    let mut functions_range = rt::room!(DataRange);
    DataRange::split(&raw mut functions_range, module_range);
    rt::scoped!(vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>, function_signatures = vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::new());
    // At least 1 function is needed.
    let max_num_functions = max_num_of_functions();
    check_ge!(max_num_functions, 1, c"max_num_functions >= 1");
    let num_functions = 1i32.wrapping_add(rt::rem(DataRange::get_u8(module_range) as i32, max_num_functions)) as u8;
    let num_structs: u8 = 0;
    let num_arrays: u8 = 0;
    let num_types: u16 = 0;
    rt::scoped!(vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>, array_types = vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::new());
    rt::scoped!(vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>, struct_types = vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::new());
    let num_signatures = num_functions;
    let mut gen_module = ModuleGen::new(
        zone,
        options,
        builder,
        module_range,
        num_functions as i32,
        num_structs as i32,
        num_arrays as i32,
        num_signatures as i32,
    );
    ModuleGen::generate_random_memories(&raw mut gen_module);
    // We keep the signature for the first (main) function constant.
    let is_final = true;
    let mut main_fn_sig = rt::room!(FixedSizeSignature<ValueType, 1, 3, 4>);
    {
        let mut t = rt::room!(FixedSizeSignature<ValueType, 1, 0, 1>);
        FixedSizeSignature0::<ValueType>::returns_0_independent_value_type(&raw mut t, WASM_I32);
        FixedSizeSignature::<ValueType, 1, 0, 1>::params_independent_value_type(
            &raw mut main_fn_sig,
            &raw mut t,
            WASM_I32,
            WASM_I32,
            WASM_I32,
        );
    }
    vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::push_back_move(
        &raw mut function_signatures,
        WasmModuleBuilder::force_add_signature(
            builder,
            &raw mut main_fn_sig as *const FunctionSig,
            is_final,
            NO_SUPER_TYPE,
        ),
    );
    // Other function signatures: return void with random params.
    for _ in 1..num_signatures as i32 {
        let function_sig: *const FunctionSig = {
            rt::temp!(t, vector<ValueType, allocator<ValueType>>);
            create_signature(
                WasmModuleBuilder::zone(builder),
                vector_of::<vector<ValueType, allocator<ValueType>>, ValueType>({
                    generate_types(t.p(), options, module_range, num_types as u32);
                    t.live()
                })
                .to_value_type_vector(),
                *NO_RETURN_TYPE.p(),
            )
        };
        vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::push_back_move(
            &raw mut function_signatures,
            WasmModuleBuilder::force_add_signature(builder, function_sig, is_final, NO_SUPER_TYPE),
        );
    }
    // Add exceptions.
    let num_exceptions: i32 = 1 + DataRange::get_u8(module_range) as i32 % MAX_EXCEPTIONS;
    ModuleGen::generate_random_exceptions(&raw mut gen_module, num_exceptions);
    let strings: StringImports = rt::zeroed!(StringImports);
    rt::scoped!(TypesFixer, types_fixer = TypesFixer::new());
    ModuleGen::fixup_type_definitions(&raw mut gen_module, &raw mut types_fixer);
    // Generate function declarations before tables. This will be needed once we
    // have typed-function tables.
    rt::scoped!(
        vector<*mut WasmFunctionBuilder, allocator<*mut WasmFunctionBuilder>>,
        functions = vector::<*mut WasmFunctionBuilder, allocator<*mut WasmFunctionBuilder>>::new()
    );
    vector::<*mut WasmFunctionBuilder, allocator<*mut WasmFunctionBuilder>>::reserve(
        &raw mut functions,
        num_functions as usize,
    );
    for i in 0..num_functions {
        vector::<*mut WasmFunctionBuilder, allocator<*mut WasmFunctionBuilder>>::push_back_move(
            &raw mut functions,
            WasmModuleBuilder::add_function_module_type_index(
                builder,
                *vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::index_mut(
                    &raw mut function_signatures,
                    i as usize,
                ),
            ),
        );
    }
    ModuleGen::generate_random_tables(
        &raw mut gen_module,
        &raw const array_types,
        &raw const struct_types,
        &raw const types_fixer,
    );
    // Add globals.
    let mut parts = rt::room!(TupleValueTypeVector);
    ModuleGen::generate_random_globals(
        &raw mut parts,
        &raw mut gen_module,
        &raw const array_types,
        &raw const struct_types,
        &raw const types_fixer,
    );
    let _parts = rt::guard(&raw mut parts);
    let globals = &raw mut parts.__base.base___tuple_leaf.__value;
    let mutable_globals = &raw mut parts.__base.base___tuple_leaf_.__value;
    // Add passive data segments.
    let num_data_segments = DataRange::get_u8(module_range) as i32 % MAX_PASSIVE_DATA_SEGMENTS;
    for _ in 0..num_data_segments {
        generate_passive_data_segment(module_range, builder);
    }
    // Generate function bodies.
    // Revec uses two contiguous S128Store instructions as seeds, the two
    // instructions share the same memory_index/alignment/index, the values to be
    // stored should be generated from the same DataRange. The second offset is 16
    // bytes larger than the first offset.
    for i in 0..num_functions as i32 {
        let f = *vector::<*mut WasmFunctionBuilder, allocator<*mut WasmFunctionBuilder>>::index_mut(
            &raw mut functions,
            i as usize,
        );
        // On the last function don't split the DataRange but just use the
        // existing DataRange.
        let mut function_range = rt::room!(DataRange);
        if i != num_functions as i32 - 1 {
            DataRange::split(&raw mut function_range, &raw mut functions_range);
        } else {
            function_range = DataRange::new_move(&raw mut functions_range);
        }
        rt::object!(
            gen_body = BodyGen::construct(
                options,
                f,
                &raw const function_signatures,
                globals,
                mutable_globals,
                &raw const struct_types,
                &raw const array_types,
                &raw const strings,
                std::ptr::null_mut::<vector<ExportData, allocator<ExportData>>>(),
                &raw mut function_range,
                &raw mut types_fixer
            )
        );
        let sig = WasmFunctionBuilder::signature(f);
        ConstVector::<ValueType>::with_data(FunctionSig::returns(sig).begin(), FunctionSig::return_count(sig));
        BodyGen::initialize_non_defaultable_locals(gen_body, &raw mut function_range);
        // Atomic operations need to be aligned exactly to their max alignment.
        let align = (DataRange::get_pseudo_random_u8(&raw mut function_range) as i32 % (4 + 1)) as u8;
        // Only memory0 is supported in revec for now.
        let memory_index0: u8 = 0;
        let mut offset = DataRange::get_u16(&raw mut function_range) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset = if WasmModuleBuilder::is_memory64(WasmFunctionBuilder::builder(f), memory_index0 as u32) {
                DataRange::get_pseudo_random_usize::<8>(&raw mut function_range) & 0x1ffffffff
            } else {
                DataRange::get_pseudo_random::<4>(&raw mut function_range) as usize
            };
        }
        let mut first_data = rt::room!(DataRange);
        DataRange::split(&raw mut first_data, &raw mut function_range);
        // === The first store. ===
        // Generate the index.
        let index: u32;
        if WasmModuleBuilder::is_memory64(WasmFunctionBuilder::builder(f), memory_index0 as u32) {
            index = WasmFunctionBuilder::add_local(f, WASM_I64.to_value_type());
            BodyGen::generate::<{ ValueKind::I64 as u8 }>(gen_body, &raw mut first_data);
        } else {
            index = WasmFunctionBuilder::add_local(f, WASM_I32.to_value_type());
            BodyGen::generate::<{ ValueKind::I32 as u8 }>(gen_body, &raw mut first_data);
        }
        WasmFunctionBuilder::emit_tee_local(f, index);
        // Generate the S128 value to be stored.
        // With 50% chance generated from the same sequence.
        let mut store2_range = rt::room!(DataRange);
        if DataRange::get_bool(&raw mut function_range) {
            DataRange::clone(&raw mut store2_range, &raw const function_range);
        } else {
            DataRange::split(&raw mut store2_range, &raw mut function_range);
        }
        BodyGen::generate::<{ ValueKind::S128 as u8 }>(gen_body, &raw mut function_range);
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40) memory_index offset
        WasmFunctionBuilder::emit_with_prefix(f, EXPR_S128_STORE_MEM);
        WasmFunctionBuilder::emit_u32_v_u32(f, (align | 0x40) as u32);
        WasmFunctionBuilder::emit_u32_v_u32(f, memory_index0 as u32);
        WasmFunctionBuilder::emit_u64_v(f, offset);
        // === The second store. ===
        // Share the same index, value generated from same
        // DataRange and offset is 16 larger.
        WasmFunctionBuilder::emit_get_local(f, index);
        BodyGen::generate::<{ ValueKind::S128 as u8 }>(gen_body, &raw mut store2_range);
        WasmFunctionBuilder::emit_with_prefix(f, EXPR_S128_STORE_MEM);
        WasmFunctionBuilder::emit_u32_v_u32(f, (align | 0x40) as u32);
        WasmFunctionBuilder::emit_u32_v_u32(f, memory_index0 as u32);
        // offset + 16 shouldn't exceed the 32-bit range.
        let offset2: usize = if !WasmModuleBuilder::is_memory64(WasmFunctionBuilder::builder(f), memory_index0 as u32)
            && offset.wrapping_add(16) >= u32::MAX as usize
        {
            offset.wrapping_sub(16)
        } else {
            offset.wrapping_add(16)
        };
        WasmFunctionBuilder::emit_u64_v(f, offset2);
        // int32_t main(int32_t, int32_t, int32_t)
        // S128 a = load(index + offset)
        // S128 b = load(index + offset2)
        // S128 c = a ^ b
        // return lane(c, 0) ^ lane(c, 1) ^ lane(c, 2) ^ lane(c, 3)
        if i == 0 {
            // a = load(index + offset)
            WasmFunctionBuilder::emit_get_local(f, index);
            WasmFunctionBuilder::emit_with_prefix(f, EXPR_S128_LOAD_MEM);
            WasmFunctionBuilder::emit_u32_v_u32(f, (align | 0x40) as u32);
            WasmFunctionBuilder::emit_u32_v_u32(f, memory_index0 as u32);
            WasmFunctionBuilder::emit_u64_v(f, offset);
            // b = load(index + offset2)
            WasmFunctionBuilder::emit_get_local(f, index);
            WasmFunctionBuilder::emit_with_prefix(f, EXPR_S128_LOAD_MEM);
            WasmFunctionBuilder::emit_u32_v_u32(f, (align | 0x40) as u32);
            WasmFunctionBuilder::emit_u32_v_u32(f, memory_index0 as u32);
            WasmFunctionBuilder::emit_u64_v(f, offset2);
            // c = a ^ b
            WasmFunctionBuilder::emit_with_prefix(f, EXPR_S128_XOR);
            let xor_result = WasmFunctionBuilder::add_local(f, WASM_S128.to_value_type());
            WasmFunctionBuilder::emit_tee_local(f, xor_result);
            WasmFunctionBuilder::emit_with_prefix(f, EXPR_I32X4_EXTRACT_LANE);
            WasmFunctionBuilder::emit_byte(f, 0);
            WasmFunctionBuilder::emit_get_local(f, xor_result);
            WasmFunctionBuilder::emit_with_prefix(f, EXPR_I32X4_EXTRACT_LANE);
            WasmFunctionBuilder::emit_byte(f, 1);
            // lane(c, 0) ^ lane(c, 1)
            WasmFunctionBuilder::emit(f, EXPR_I32_XOR);
            WasmFunctionBuilder::emit_get_local(f, xor_result);
            WasmFunctionBuilder::emit_with_prefix(f, EXPR_I32X4_EXTRACT_LANE);
            WasmFunctionBuilder::emit_byte(f, 2);
            WasmFunctionBuilder::emit_get_local(f, xor_result);
            WasmFunctionBuilder::emit_with_prefix(f, EXPR_I32X4_EXTRACT_LANE);
            WasmFunctionBuilder::emit_byte(f, 3);
            // lane(c, 2) ^ lane(c, 3)
            WasmFunctionBuilder::emit(f, EXPR_I32_XOR);
            // lane(c, 0) ^ lane(c, 1) ^ lane(c, 2) ^ lane(c, 3)
            WasmFunctionBuilder::emit(f, EXPR_I32_XOR);
        }
        WasmFunctionBuilder::emit(f, EXPR_END);
        if i == 0 {
            WasmModuleBuilder::add_export(builder, string_view::of(c"main"), f);
        }
    }
    let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
    WasmModuleBuilder::write_to(builder, &raw mut buffer);
    vector_of_with_size::<*mut u8, Vector<u8>>(ZoneBuffer::data(&raw const buffer), ZoneBuffer::size(&raw const buffer))
}

/// Other function signatures: return void with random params.
pub static NO_RETURN_TYPE: rt::Const<ConstVector<ValueType>> = rt::Const::new(rt::zeroed());
